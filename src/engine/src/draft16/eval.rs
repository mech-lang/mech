use super::CheckResult as Result;
use super::module::Closed;
use super::*;

/// Exact nonnumeric lanes never acquire a numeric promotion plan.
pub(super) fn direct_comparison(
    kind: &Kind,
    op: &str,
) -> Option<mech_syntax::document::CanonicalOperator> {
    match kind {
        Kind::Bool => CheckedOperation::equality(op),
        Kind::String | Kind::Index => CheckedOperation::comparison(op),
        _ => None,
    }
}

/// Numeric, index, Boolean and string matrices are compared lane by lane.
/// Structural values use the catalog's scalar equality result.
pub(super) fn whole_equality(kind: &Kind) -> bool {
    let element = match kind {
        Kind::Matrix(element, _) => element.as_ref(),
        kind => kind,
    };
    matches!(
        element,
        Kind::Atom(_)
            | Kind::Tuple(_)
            | Kind::Record(_)
            | Kind::Table(..)
            | Kind::Map(..)
            | Kind::Set(_)
            | Kind::ExactSet(..)
            | Kind::Option(_)
    )
}

pub(super) fn numeric(kind: &Kind) -> Option<&NumericKind> {
    match kind {
        Kind::Numeric(k) => Some(k),
        Kind::Refinement(base, ..) => numeric(base),
        _ => None,
    }
}

// A wildcard size can describe a live extent. A wildcard value kind has
// no storage contract and must never replace a concrete field or owner.
fn unresolved_storage(k: &Kind) -> bool {
    match k {
        Kind::Any => true,
        Kind::Nominal { repr, .. }
        | Kind::Matrix(repr, _)
        | Kind::Set(repr)
        | Kind::ExactSet(repr, _)
        | Kind::Option(repr)
        | Kind::Refinement(repr, ..) => unresolved_storage(repr),
        Kind::Map(key, value) => unresolved_storage(key) || unresolved_storage(value),
        Kind::Tuple(items) => items.iter().any(unresolved_storage),
        Kind::Record(fields) | Kind::Table(fields, _) => {
            fields.iter().any(|(_, kind)| unresolved_storage(kind))
        }
        Kind::Function(sig) => {
            sig.inputs.iter().any(|p| unresolved_storage(&p.kind))
                || unresolved_storage(&sig.result)
        }
        Kind::Context(clauses) => clauses
            .iter()
            .filter_map(|a| a.payload.as_ref())
            .any(unresolved_storage),
        _ => false,
    }
}

/// Provider tag of a declared path. For matrices with open axes the
/// concrete sample width is validated separately at the read boundary.
#[cfg(test)]
pub fn schema(kind: &Kind) -> String {
    match kind {
        Kind::String => "string".into(),
        Kind::Bool => "bool".into(),
        Kind::Index => "index".into(),
        Kind::Id => "id".into(),
        Kind::Numeric(n) if n.unit.is_scalar() && n.interval.is_none() => n.repr.name().into(),
        _ => format!("{kind:?}"),
    }
}

impl<'a> Frame<'a> {
    pub(super) fn checking(&self) -> bool {
        #[cfg(test)]
        if self.program.is_some() {
            return false;
        }
        true
    }

    pub(super) fn defining_module(&self, name: &str) -> Option<&'a Module> {
        if name == self.module.name {
            return Some(self.module);
        }
        #[cfg(test)]
        if let Some(program) = self.program {
            return program.modules.get(name);
        }
        None
    }

    pub fn new(module: &'a Module, depth: usize) -> Self {
        Self {
            module,
            #[cfg(test)]
            program: None,
            #[cfg(test)]
            environment: None,
            #[cfg(test)]
            tx: None,
            depth,
            enclosing_machine: None,
            selecting: false,
            recording: depth == 0,
            reads: None,
            free_inputs: None,
            size_axes: BTreeMap::new(),
            #[cfg(test)]
            optimized: false,
            line: 0,
            facts: guards::Facts::default(),
            captures: Captures::new(),
            activation: None,
            formals: Vec::new(),
            specializations: vec![],
            active: BTreeMap::new(),
            locals: State::default(),
            flow: Flow::default(),
        }
    }
    pub fn finish(self) -> Result<State> {
        for (name, b) in &self.locals.bindings {
            if b.mutable && b.value.kind.affine() && b.moved.is_some() {
                return Err(
                    format!("retained owner {name} needs a successor before commit").into(),
                );
            }
        }
        Ok(self.locals)
    }
    pub fn bind(&mut self, name: &str, value: Value, mutable: bool, borrowed: bool) -> Result<()> {
        if let Some(b) = self.locals.bindings.get(name) {
            return Err(
                format!("duplicate binding {name} first defined on line {}", b.line).into(),
            );
        }
        self.facts.update(name);
        self.locals.bindings.insert(
            name.into(),
            Binding {
                selector: None,
                signal: Default::default(),
                callback: None,
                value,
                initial: None,
                candidate: None,
                dynamic_matrix: None,
                mutable,
                borrowed,
                constant: false,
                integer_grid: false,
                rounded_position: false,
                input_parameter: false,
                moved: None,
                line: self.line,
            },
        );
        Ok(())
    }

    pub(super) fn bind_input(&mut self, name: &str, value: Value) -> Result<()> {
        self.bind(name, value, false, false)?;
        self.locals.bindings.get_mut(name).unwrap().input_parameter = true;
        Ok(())
    }

    fn stale_owner(&self, name: &str, taken: &OwnerMove) -> String {
        let mut reason = format!(
            "stale owner {name}, transferred on line {} to {}",
            taken.line, taken.receiver
        );
        if let Some(next) = &taken.successor
            && self.locals.get(next).is_some()
        {
            reason.push_str(&format!(". Use {next} instead"));
        }
        reason
    }

    // A name can be offered as a correction only for an unambiguous
    // whole-owner move. Never guess from the callee name, argument order
    // or a projected field. This is a hint, never evidence of ownership.
    fn note_successor(&mut self, value: &Expr, kind: &Kind, next: &str) {
        if !kind.affine() {
            return;
        }
        let input = match value {
            Expr::Name(input) => input,
            Expr::Call(_, args, _, site) if let Some(call) = site.get() => {
                let mut taken = args
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| call.summary.consumes(call.order.parameter(*i)));
                let (Some((_, Expr::Name(input))), None) = (taken.next(), taken.next()) else {
                    return;
                };
                input
            }
            _ => return,
        };
        if let Some(binding) = self.locals.bindings.get_mut(input)
            && &binding.value.kind == kind
            && let Some(taken) = &mut binding.moved
        {
            taken.successor = Some(next.to_owned());
        }
    }

    /// Borrowing an aggregate for selection has exactly the same lexical
    /// dependencies and move checks as reading the whole binding.
    pub(super) fn borrow_value(&self, name: &str) -> Result<Option<&Value>> {
        let mut used = self.reads.as_ref().map(|reads| reads.borrow_mut());
        let value = if let Some(b) = self.locals.bindings.get(name) {
            if let Some(reads) = &mut used {
                reads.locals.insert(name.to_owned());
            }
            if let Some(reason) = &b.moved {
                return Err(self.stale_owner(name, reason).into());
            }
            &b.value
        } else if let Some(capture) = self.captures.get(name) {
            if let Some(reads) = &mut used {
                reads.captures.insert(name.to_owned());
            }
            capture.as_ref().ok_or_else(|| {
                format!("cannot capture {name}. Pass live values and contexts explicitly")
            })?
        } else if self.depth == 0 {
            return Ok(self.module.contexts.get(name));
        } else if let Some(value) = self.module.constants.get(name) {
            if let Some(reads) = &mut used {
                reads.module.insert(name.to_owned());
            }
            value
        } else {
            return Ok(None);
        };
        Ok(Some(value))
    }

    pub fn read(&self, name: &str) -> Result<Value> {
        if let Some(value) = self.borrow_value(name)? {
            return Ok(value.clone());
        }
        if let Some(Export::Function(f)) = self.module.symbols.get(name) {
            return Ok(Value {
                kind: Kind::Function(f.signature.clone()),
                data: Data::Function(Arc::new(f.into())),
            });
        }
        // A caller's local or a free input port is not a declaration in
        // this function. Keep the capture diagnostic for live globals.
        if self.depth > 0
            && !name.starts_with('@')
            && !self.module.checked.bindings.contains_key(name)
            && !self
                .module
                .globals
                .iter()
                .any(|stmt| stmt.definitions().any(|(key, ..)| key == name))
        {
            return Err(format!(
                "undeclared local {name}. Pass live values and contexts explicitly"
            )
            .into());
        }
        Err(format!("unknown name {name}. Pass live values and contexts explicitly").into())
    }
    // An indexed target or outstanding observation needs the original
    // owner until its use, even if evaluation retained a copy of its data.
    pub(super) fn ensure_live_place(&self, expr: &Expr) -> Result<()> {
        if let Some(name) = expr.place_root()
            && let Some(b) = self.locals.bindings.get(name)
            && let Some(reason) = &b.moved
        {
            return Err(self.stale_owner(name, reason).into());
        }
        Ok(())
    }

    pub fn transfer(&mut self, expr: &Expr, value: &Value, successor: &str) -> Result<()> {
        if !value.kind.affine() {
            return Ok(());
        }
        if let Some(name) = expr.place_root() {
            self.transfer_root(name, successor)?;
        }
        Ok(())
    }

    pub(super) fn transfer_root(&mut self, name: &str, successor: &str) -> Result<()> {
        if let Some(cause) = self
            .locals
            .bindings
            .get(name)
            .and_then(|b| b.moved.as_deref())
        {
            return Err(self.stale_owner(name, cause).into());
        }
        let b = self
            .locals
            .bindings
            .get_mut(name)
            .ok_or_else(|| format!("cannot transfer {name}"))?;
        if b.borrowed {
            let mut message =
                format!("cannot transfer observed {name}. Mark its input kind with !");
            if let Kind::Nominal { origin, .. } = &b.value.kind
                && let Some((_, local)) = origin.rsplit_once('/')
                && self.module.kinds.lookup(local).as_ref() == Ok(&b.value.kind)
            {
                message.push_str(&format!(" as {name}<{local}!>"));
            }
            return Err(message.into());
        }
        b.moved = Some(Box::new(OwnerMove {
            line: self.line,
            receiver: successor.to_owned(),
            successor: None,
        }));
        Ok(())
    }

    pub fn block(
        &mut self,
        statements: &[Statement],
        output: Option<(&[String], &Kind)>,
    ) -> Result<()> {
        for stmt in statements {
            self.statement(stmt, output)
                .map_err(|e| e.context(format_args!("line {}", stmt.line)))?;
        }
        Ok(())
    }
    fn record_selector(
        &self,
        statement: &Statement,
        slot: Arc<SelectorId>,
        value: &Value,
    ) -> Result<Box<CheckedSelector>> {
        let (Kind::Function(signature), Data::Function(target)) = (&value.kind, &value.data) else {
            return Err("a mutable callback requires a concrete function".into());
        };
        let source = statement.checked.source.as_ref().ok_or("missing callback occurrence")?;
        Ok(Box::new(CheckedSelector {
            slot,
            occurrence: source.id(),
            signature: signature.clone(),
            target: target.clone(),
        }))
    }

    pub(super) fn record_value(
        &self,
        stmt: &Statement,
        kind: &Kind,
        site: Destination,
        write: Option<Box<instruction::CheckedWrite>>,
    ) {
        if self.recording && self.checking() {
            stmt.checked.get_or_init(|| {
                Box::new(instruction::CheckedValue {
                    selector: None,
                    temporal: None,
                    kind: kind.clone(),
                    site,
                    write,
                    conversion: None,
                    witnesses: Default::default(),
                    function: None,
                    constant: None,
                })
            });
        }
    }

    pub(super) fn immutable_size(&self, name: &str) -> Option<u64> {
        if let Some(n) = self.facts.fixed_size(name) {
            return Some(n);
        }
        if let Some((input, location)) = self.size_axes.get(name) {
            // The resolved formal can have replaced a lexical binder by
            // a fixed axis. Only its declared extent is evidence here.
            let kind = &self.locals.bindings.get(input)?.value.kind;
            let mut fixed = None;
            kind.visit_extent_pairs(kind, |path, axis, _, observed| {
                if axis == location.axis
                    && location.members.as_ref() == path
                    && let Size::Fixed(n) = observed
                {
                    fixed = Some(*n);
                }
            });
            return fixed;
        }
        let binding = self.locals.bindings.get(name)?;
        if binding.constant
            && matches!(&binding.value.kind, Kind::Numeric(k)
            if k.repr == Repr::U64 && k.unit.is_scalar())
        {
            if let Some(uses) = &self.reads {
                uses.borrow_mut().locals.insert(name.to_owned());
            }
            binding.value.number().and_then(Number::as_u64)
        } else {
            None
        }
    }

    /// Static bounds travel with the numeric kind. Resolve live checks
    /// against the same argument/axis environment as dependent shapes.
    pub(super) fn interval_receiver(
        &self,
        declaration: &Kind,
        plan: &mut instruction::ReceiverSizes,
    ) -> Result<Kind> {
        let interval = instruction::CheckedInterval::resolve(
            declaration,
            |key| self.immutable_size(key),
            |term| self.receiver_witness(term, None, plan),
        )?;
        let receiver = interval.storage.clone();
        if !interval.bounds.is_empty() {
            plan.checks.interval = Some(Box::new(interval));
        }
        Ok(receiver)
    }

    fn receiver_witness(
        &self,
        size: &Size,
        actual: Option<&Size>,
        plan: &mut instruction::ReceiverSizes,
    ) -> super::Result<Extent> {
        let size = size.fold_known(|key| self.immutable_size(key))?;
        if let Some(Size::Fixed(width)) = actual {
            size.require_possible_width(*width, |name| {
                match &self.locals.bindings.get(name)?.value.kind {
                    Kind::Numeric(k) if k.repr == Repr::U64 && k.unit.is_scalar() => k.bounds(),
                    _ => None,
                }
            })?;
        }
        Extent::resolve(&size, &mut |key| {
            let i = plan.sources.len();
            if let Some(binding) = self.locals.bindings.get(key) {
                if !matches!(&binding.value.kind, Kind::Numeric(k)
                    if k.repr == Repr::U64 && k.unit.is_scalar())
                {
                    return Err(format!("expected a u64 size witness '{key}'"));
                }
                plan.sources.push((key.clone(), binding.value.kind.clone()));
                Ok(Extent::Scalar(i))
            } else if let Some((input, axis)) = self.size_axes.get(key) {
                let source = self
                    .locals
                    .bindings
                    .get(input)
                    .ok_or_else(|| format!("missing source for size witness '{key}'"))?;
                plan.sources
                    .push((input.clone(), source.value.kind.clone()));
                Ok(Extent::InputAxis(i, axis.clone()))
            } else {
                Err(format!("missing size witness '{key}'"))
            }
        })
    }

    fn receiver_sizes(
        &self,
        target: &mut Kind,
        source: &Kind,
        annotated: bool,
        path: &mut Vec<usize>,
        plan: &mut instruction::ReceiverSizes,
    ) -> Result<()> {
        let (axes, actual) = match (target, source) {
            (Kind::Tuple(fields), Kind::Tuple(items)) => {
                for (index, (field, item)) in fields.iter_mut().zip(items).enumerate() {
                    path.push(index);
                    self.receiver_sizes(field, item, annotated, path, plan)?;
                    path.pop();
                }
                return Ok(());
            }
            (nominal @ Kind::Nominal { .. }, origin @ Kind::Nominal { .. }) if annotated => {
                // The represented matrix is private. Only dimensions exposed
                // by the family are valid witnesses in the receiver's scope.
                let mut checked = Ok(());
                nominal.visit_extent_pairs(origin, |members, axis, size, actual| {
                    if checked.is_err()
                        || matches!(size, Size::Fixed(_) | Size::Bind(_) | Size::Any)
                    {
                        return;
                    }
                    checked =
                        self.receiver_witness(size, Some(actual), plan)
                            .and_then(|expected| {
                                if let (Extent::Constant(n), Size::Fixed(m)) = (&expected, actual) {
                                    if n != m {
                                        return Err(format!(
                                            "shape mismatch: expected {n}, found {m}"
                                        )
                                        .into());
                                    }
                                } else {
                                    let location =
                                        MatrixAxis::new(&[path.as_slice(), members].concat(), axis);
                                    plan.checks.require(Extent::ResultAxis(location), expected);
                                }
                                Ok(())
                            });
                });
                return checked.map_err(Into::into);
            }
            (Kind::Matrix(_, axes), Kind::Matrix(_, actual)) => (axes, actual),
            _ => return Ok(()),
        };
        if axes.is_empty() {
            axes.clone_from(actual);
            return Ok(());
        }
        for (axis, size) in axes.iter_mut().enumerate() {
            // Only an explicitly declared expression refers to the caller's
            // names. Wildcards keep the producer axis, even inside a tuple.
            if *size == Size::Any {
                if let Some(from) = actual.get(axis) {
                    size.clone_from(from);
                }
                continue;
            }
            if !annotated || matches!(size, Size::Fixed(_) | Size::Bind(_)) {
                continue;
            }
            let expected = self.receiver_witness(size, actual.get(axis), plan)?;
            if let Extent::Constant(n) = expected {
                *size = Size::Fixed(n);
            } else {
                plan.checks
                    .require(Extent::ResultAxis(MatrixAxis::new(path, axis)), expected);
            }
        }
        Ok(())
    }

    /// A document constraint guards publication of a complete candidate.
    /// Its truth is checked by the resident even when statically known.
    pub(super) fn check_document_statement(&mut self, stmt: &Statement) -> Result<()> {
        // A bare input passed straight through to the result or a new
        // alias has no typed peer. Keep its dynamic envelope. This never
        // supplies a missing operand inside a call or a nested scope.
        if let Some(expr) = stmt.passthrough()
            && matches!(expr, Expr::Name(name) if name != "ans")
        {
            self.open_input(expr)?;
        }
        self.statement_in(stmt, None, true, None).map_err(|e| {
            stmt.diagnostic(e)
                .context(format_args!("line {}", stmt.line))
        })
    }

    pub fn statement(
        &mut self,
        stmt: &Statement,
        output: Option<(&[String], &Kind)>,
    ) -> Result<()> {
        self.statement_in(stmt, output, false, None)
            .map_err(|e| stmt.diagnostic(e))
    }

    pub(super) fn qualifier_statement(
        &mut self,
        stmt: &Statement,
        scope: &mut aggregate::BindingScope,
    ) -> Result<()> {
        self.statement_in(stmt, None, false, Some(scope))
            .map_err(|e| stmt.diagnostic(e))
    }

    // Preserve only facts established by the checked conversion. A live
    // collection has no known count until the resident finalizes its keys.
    pub(super) fn initializer_value(
        &mut self,
        source: Value,
        cast: &instruction::CheckedCast,
    ) -> Result<Value> {
        let target = &cast.result;
        let CastPlan::Convert(plan) = &cast.plan else {
            self.flow.may_fail |= matches!(cast.plan, CastPlan::TupleRows(_));
            return Ok(Value::unknown(target));
        };
        match target {
            Kind::Option(_) => instruction::CheckedCast::text_number(&source, target, &plan.step),
            Kind::Matrix(..) => cast.text_row(&source),
            Kind::Set(_) | Kind::ExactSet(..) => {
                self.flow.may_fail = true;
                if let (Kind::Matrix(cell, _), Kind::Set(key)) = (&source.kind, target)
                    && cell == key
                    && !matches!(key.as_ref(), Kind::Matrix(..))
                {
                    return self.convert(source, target, Destination::Initializer);
                }
                Ok(Value::unknown(target))
            }
            Kind::Map(..) => {
                // A checked narrowing can fail even for closed pairs.
                self.flow.may_fail = true;
                #[cfg(test)]
                if !self.checking() {
                    return self.store_pairs(&source, target);
                }
                Ok(Value::unknown(target))
            }
            Kind::String => {
                let data = match &source.data {
                    Data::Bool(b) => Some(mech_core::ValueDataDraft::Bool(*b)),
                    Data::Number(n) => crate::numeric_storage::data(n),
                    _ => None,
                };
                let Some(data) = data else {
                    return Ok(Value::unknown(target));
                };
                let mech_core::ValueDataDraft::String(text) =
                    mech_core::execute_conversion_draft(data, &plan.step)
                        .map_err(|error| error.to_string())?
                else {
                    return Err("expected a string result from the checked store".into());
                };
                Ok(Value::string(text))
            }
            _ => Err("unsupported initializer conversion".into()),
        }
    }

    fn statement_in(
        &mut self,
        stmt: &Statement,
        output: Option<(&[String], &Kind)>,
        published: bool,
        scope: Option<&mut aggregate::BindingScope>,
    ) -> Result<()> {
        #[cfg(test)]
        if let Some(env) = self.environment {
            env.charge(1)?;
        }
        self.line = stmt.line;
        let receiver = |name: &str| {
            let (names, result) = output?;
            let i = names.iter().position(|key| key == name)?;
            match (names, result) {
                ([_], kind) => Some(kind),
                (_, Kind::Tuple(fields)) => fields.get(i),
                _ => None,
            }
        };
        match &stmt.form {
            Form::Define {
                name,
                annotation,
                mutable,
                value,
                timing,
            } => {
                #[cfg(test)]
                super::decision_probes::request_receiver(&stmt.checked);
                let annotated = annotation.as_deref();
                let declared = receiver(name);
                let mut witnesses = instruction::ReceiverSizes::default();
                // A direct wildcard binds the producer's concrete kind. It
                // cannot erase an owner or become the binding's storage.
                let infer = declared.is_none() && annotated == Some(&Kind::Any);
                let receiver = declared.or(annotated.filter(|_| !infer));
                let resolved = receiver
                    .filter(|k| matches!(k, Kind::Refinement(..)))
                    .map(|k| self.interval_receiver(k, &mut witnesses))
                    .transpose()?;
                let dest = resolved.as_ref().or(receiver);
                if witnesses.checks.interval.is_some() {
                    self.flow.may_fail = true;
                }
                let site = if declared.is_some() {
                    Destination::Return
                } else {
                    Destination::Initializer
                };
                let mut conversion = None;
                let v = self
                    .expr(value, dest, site)
                    .and_then(|raw| {
                        let Some(target) = dest.filter(|_| site == Destination::Initializer) else {
                            return self.finish_receiver(value, raw, dest, site);
                        };
                        let source = if *target == Kind::String
                            || matches!(target, Kind::Option(item) if **item == Kind::Dynamic)
                        {
                            raw.fixed()?
                        } else {
                            raw
                        };
                        let Some(cast) =
                            instruction::CheckedCast::initializer(&source.kind, target)?
                        else {
                            return self.finish_receiver(value, source, dest, site);
                        };
                        let result = self.initializer_value(source, &cast)?;
                        conversion = Some(Box::new(cast));
                        Ok(result)
                    })
                    .map_err(|e| e.context(format_args!("binding {name}")))?;
                if infer && !v.kind.can_embed_dynamic() {
                    return Err("a wildcard requires a concrete data value".into());
                }
                if stores_context(&v.kind) {
                    return Err("cannot store a context".into());
                }
                if v.kind.has_parameters() {
                    return Err(format!("missing specialization for {name}").into());
                }
                self.transfer(value, &v, name)?;
                self.note_successor(value, &v.kind, name);
                // Check the initializer normally, then expose only its kind.
                // Never capture the default in a function or a later proof.
                let external = self.depth == 0 && self.module.external_definitions.contains(name);
                let mut v = if external {
                    if *mutable || v.kind.affine() || v.kind.has_nominal_payload() {
                        return Err(format!("invalid host input definition {name}").into());
                    }
                    Value::unknown(&v.kind)
                } else {
                    v
                };
                if !*mutable && let Data::Function(target) = &mut v.data {
                    Arc::make_mut(target).binding = stmt.checked.source.as_ref().map(crate::SourceSemanticAnchor::for_node);
                }
                // A mutable callable is also a public replacement point.
                // A host can select another compatible target between
                // turns even when no source statement assigns the slot.
                let replaceable = *mutable && matches!(&v.kind, Kind::Function(_));
                let signal = self.definition_signal(name, value, *mutable, external || replaceable);
                if self.recording
                    && self.checking()
                    && !self.module.solving
                    && !timing.unrestricted()
                {
                    self.actual_signal(&signal)
                        .check(timing, name)
                        .map_err(|e| {
                            if let Some(node) = &stmt.checked.source {
                                e.at(node)
                            } else {
                                e
                            }
                        })?;
                }
                self.flow
                    .fresh_inputs
                    .extend(timing.fresh_inputs().iter().cloned());
                let constant = witnesses.checks.interval.is_none()
                    && !*mutable
                    && !v.kind.affine()
                    && v.materialized()
                    && value.constant(self);
                let proof = (witnesses.checks.interval.is_some()).then(|| witnesses.clone());
                if self.recording && self.checking() {
                    // A checked conversion owns its specialized result,
                    // including any inferred axes inside a set key.
                    let mut kind = conversion
                        .as_deref()
                        .map(|c| &c.result)
                        // A tuple wildcard names the producer's member. An
                        // unresolved wildcard is never a concrete store.
                        .or(dest.filter(|kind| !unresolved_storage(kind)))
                        .unwrap_or(&v.kind)
                        .clone();
                    self.receiver_sizes(
                        &mut kind,
                        &v.kind,
                        annotated.is_some() && declared.is_none(),
                        &mut Vec::new(),
                        &mut witnesses,
                    )?;
                    let selector = if replaceable && published {
                        let slot = Arc::new(SelectorId {
                            module: self.module.name.clone(),
                            name: name.clone(),
                            declaration: stmt.checked.source.as_ref().ok_or("missing selector site")?.id(),
                        });
                        Some(self.record_selector(stmt, slot, &v)?)
                    } else {
                        None
                    };
                    stmt.checked.get_or_init(|| {
                        Box::new(instruction::CheckedValue {
                            selector,
                            temporal: (!timing.unrestricted()).then(|| {
                                Box::new(temporal::Decision::new(
                                    stmt.checked.source.as_ref(),
                                    None,
                                    self.actual_signal(&signal),
                                ))
                            }),
                            kind,
                            site,
                            write: None,
                            conversion,
                            witnesses,
                            function: match &v.data {
                                Data::Function(f) if !*mutable => Some(f.clone()),
                                _ => None,
                            },
                            constant: v
                                .number()
                                .filter(|_| constant && matches!(v.kind, Kind::Numeric(_)))
                                .cloned()
                                .map(Box::new),
                        })
                    });
                    #[cfg(test)]
                    if !self.module.solving {
                        super::decision_probes::received(&stmt.checked, super::decision_probes::Phase::Check);
                    }
                }
                #[cfg(test)]
                let v = self.snapshot_value(v, *mutable);
                let mut callback = if !external && !*mutable {
                    self.lexical_callback(value, &v)
                } else {
                    None
                };
                if dest.is_some()
                    && let Some(choice) = &mut callback
                {
                    Arc::make_mut(choice).output = None;
                }
                let integer_grid =
                    !external && !*mutable && dest.is_none() && self.integer_grid(value);
                let rounded_position = !external
                    && !*mutable
                    && dest.is_none()
                    && matches!(&v.kind, Kind::Numeric(k) if k.unit.is_scalar())
                    && self.rounded_position(value);
                if let Some(scope) = scope {
                    scope.enter(&mut self.locals, name)?;
                }
                self.bind(name, v.clone(), *mutable, false)?;
                if let Some(plan) = proof {
                    self.facts.checked_interval(name, &plan)?;
                    if *mutable && self.depth == 0 {
                        self.locals
                            .retained_intervals
                            .insert(name.clone(), Arc::new(plan));
                    }
                } else if !external && !*mutable && dest.is_none() {
                    self.facts.derived(name, value, &v.kind)?;
                }
                let binding = self.locals.bindings.get_mut(name).unwrap();
                binding.constant = constant;
                binding.callback = callback;
                binding.selector = stmt.checked.get().and_then(|c|
                    c.selector.as_ref().map(|proof| proof.slot.clone())
                );
                binding.signal = Box::new(signal);
                binding.integer_grid = integer_grid;
                binding.rounded_position = rounded_position;
                if *mutable
                    && matches!(dest, Some(Kind::Matrix(_, axes))
                    if axes.is_empty() || axes.contains(&Size::Any))
                {
                    binding.dynamic_matrix = dest.cloned();
                }
                self.locals.result_name = Some(name.clone());
                self.locals.last = Some(v);
            }
            Form::Destructure { names, value } => {
                let tuple = self.receive(value, None, Destination::Operand)?;
                let Kind::Tuple(fields) = self.repr(&tuple.kind)? else {
                    return Err("tuple destructuring requires a tuple value".into());
                };
                if names.len() > fields.len() {
                    return Err("tuple destructuring has more names than tuple elements".into());
                }
                if stores_context(&tuple.kind) || tuple.kind.has_parameters() {
                    return Err("tuple destructuring requires a concrete stored value".into());
                }
                let closed = !tuple.kind.affine() && value.constant(self);
                // Copyable fields only observe the source. Moving any number
                // of disjoint affine members consumes its owner exactly once.
                if fields.iter().take(names.len()).any(Kind::affine) {
                    self.transfer(value, &tuple, "tuple destructuring")?;
                }
                self.record_value(stmt, &tuple.kind, Destination::Operand, None);
                for (index, (name, site)) in names.iter().enumerate() {
                    let mut member = self.element(&tuple, Some(index))?;
                    let destination = if let Some(result) = receiver(name) {
                        member = self.convert(member, result, Destination::Return)?;
                        Destination::Return
                    } else {
                        Destination::Initializer
                    };
                    let external =
                        self.depth == 0 && self.module.external_definitions.contains(name);
                    if external {
                        if member.kind.affine() || member.kind.has_nominal_payload() {
                            return Err(format!("invalid host input definition {name}").into());
                        }
                        member = Value::unknown(&member.kind);
                    }
                    let constant = closed && !external && member.materialized();
                    if self.recording && self.checking() {
                        site.get_or_init(|| {
                            Box::new(CheckedValue {
                                selector: None,
                                temporal: None,
                                kind: member.kind.clone(),
                                site: destination,
                                write: None,
                                conversion: None,
                                witnesses: Default::default(),
                                function: None,
                                constant: member
                                    .number()
                                    .filter(|_| constant && matches!(member.kind, Kind::Numeric(_)))
                                    .cloned()
                                    .map(Box::new),
                            })
                        });
                    }
                    let part = if external {
                        Signal::default()
                    } else {
                        self.signal(value).part(index)
                    };
                    self.bind(name, member, false, false)?;
                    self.locals.bindings.get_mut(name).unwrap().signal = Box::new(part);
                    self.locals.bindings.get_mut(name).unwrap().constant = constant;
                }
                self.locals.result_name = None;
                self.locals.last = Some(tuple);
            }
            Form::Update {
                target,
                operator,
                value,
                checked,
            } => {
                if let Expr::Name(path) = target
                    && path.starts_with('@')
                {
                    let action = match operator.as_str() {
                        "=" => ProviderAction::Assign,
                        "<-" => ProviderAction::Send,
                        _ => return Err("unsupported provider update".into()),
                    };
                    #[cfg(test)]
                    super::decision_probes::request_write(&stmt.checked);
                    let assignment = action == ProviderAction::Assign;
                    let intent = action.intent();
                    let (resource, mut access, _) = self.access(path, Some(action))?;
                    let payload =
                        self.receive(value, access.payload.as_ref(), Destination::Argument)?;
                    if payload.kind.affine() {
                        return Err(
                            "external ownership transfer requires isolated preparation".into()
                        );
                    }
                    access.payload.get_or_insert_with(|| payload.kind.clone());
                    self.flow.access(&resource, access.clone(), action);
                    let (context, _) = path.split_once('/').ok_or("missing provider path")?;
                    let write = instruction::CheckedWrite {
                        context: context.into(),
                        path: access.path.clone(),
                        operation: access.operation.clone(),
                        intent,
                    };
                    self.record_value(
                        stmt,
                        &payload.kind,
                        Destination::Argument,
                        Some(Box::new(write)),
                    );
                    #[cfg(test)]
                    if self.recording && self.checking() && !self.module.solving {
                        super::decision_probes::received(
                            &stmt.checked,
                            super::decision_probes::Phase::Check,
                        );
                    }
                    self.flow.add_write(
                        Bound::Finite(1),
                        if assignment { "assign" } else { "send" },
                        path,
                        stmt.line,
                        stmt.checked.source.as_ref(),
                    );
                    #[cfg(test)]
                    if let Some(env) = self.environment {
                        env.before_write(assignment)?;
                    }
                    #[cfg(test)]
                    if let Some(tx) = self.tx.as_mut() {
                        let tag = schema(&payload.kind);
                        tx.write(&resource, &access.path, &tag, payload, assignment)?;
                    }
                    return Ok(());
                }
                let (name, path) = target.place_path().ok_or("invalid assignment target")?;
                // Resolve the owner before evaluating any selector or value.
                let binding = self.locals.bindings.get(name);
                if !binding.is_some_and(|b| b.mutable) {
                    use mech_syntax::document::{AstNode, SliceRefSyntax};
                    let node = stmt.checked.source.as_ref().unwrap_or(&self.module.source);
                    let stem = node
                        .children()
                        .find_map(SliceRefSyntax::cast)
                        .and_then(|target| target.stem());
                    return Err(crate::SourceSemanticError::assignment_target(
                        stem.as_ref().map_or(node, AstNode::syntax),
                        name,
                        binding.is_some(),
                    )
                    .into());
                }
                if operator == "="
                    && path
                        .windows(2)
                        .any(|pair| pair.iter().all(|stage| !matches!(stage, Expr::Field(..))))
                {
                    return Err("nested replacement requires an addressed store".into());
                }
                // An indexed root update runs again on each turn. Its
                // declared lane type survives, its initializer value does
                // not. Keep a first-turn sample out of the proof scope.
                let live_matrix = published
                    && !path.is_empty()
                    && matches!(self.locals.bindings[name].value.kind, Kind::Matrix(..));
                let sample =
                    live_matrix.then(|| self.locals.bindings.get_mut(name).unwrap().begin_edit());
                let index = (!path.is_empty())
                    .then(|| self.indexed_place(name, &path))
                    .transpose()?;
                let b = &self.locals.bindings[name];
                // A replacement needs the declared kind, not a copy of
                // the previous row. Preserve the target for indexed edits.
                let indexed = sample.or_else(|| index.as_ref().map(|_| b.value.clone()));
                let destination = match &index {
                    Some(place) => place.selected.kind.clone(),
                    None => b.dynamic_matrix.as_ref().unwrap_or(&b.value.kind).clone(),
                };
                let mut scatter_rhs = None;
                let next = if operator == "=" {
                    let raw = self.expr(value, Some(&destination), Destination::Assignment)?;
                    // A selected assignment broadcasts a scalar over the
                    // addressed cells. Record the receiver after observing
                    // the producer rank, without re-evaluating either side.
                    let receiver = if index.as_ref().is_some_and(aggregate::IndexedPlace::scatter)
                        && let Kind::Matrix(element, _) = &destination
                    {
                        if matches!(raw.kind, Kind::Matrix(..)) {
                            &destination
                        } else {
                            element.as_ref()
                        }
                    } else {
                        &destination
                    };
                    if index.is_some() {
                        self.record_value(stmt, receiver, Destination::Assignment, None);
                    }
                    let v =
                        self.finish_receiver(value, raw, Some(receiver), Destination::Assignment)?;
                    if self.recording && self.checking()
                        && let Some(slot) = self.locals.bindings[name].selector.clone()
                    {
                        let selector = self.record_selector(stmt, slot, &v)?;
                        stmt.checked.get_or_init(|| Box::new(CheckedValue {
                            selector: Some(selector),
                            kind: destination.clone(),
                            site: Destination::Assignment,
                            temporal: None,
                            write: None,
                            conversion: None,
                            witnesses: Default::default(),
                            function: None,
                            constant: None,
                        }));
                    }
                    self.transfer(value, &v, name)?;
                    v
                } else {
                    if b.moved.is_some() {
                        return Err(format!("stale owner {name}").into());
                    }
                    let old = match &index {
                        Some(place) if place.scatter() => None,
                        Some(place) => Some(&place.selected),
                        None => Some(&b.value),
                    }
                    .cloned();
                    let op = operator.trim_end_matches('=');
                    let rhs = self.right_operand(value, op)?;
                    let arithmetic = match &index {
                        Some(place) if place.scatter() => place.arithmetic_target(&rhs.kind),
                        _ => destination.clone(),
                    };
                    // Each occurrence reads its predecessor's converted result.
                    let old = old.unwrap_or_else(|| Value::unknown(&arithmetic));
                    if index.is_some() {
                        self.record_value(stmt, &destination, Destination::Compound, None);
                    }
                    let result = self
                        .check_binary(checked, &old, op, &rhs, Some(&arithmetic), [target, value])
                        .map_err(|error| {
                            if index.as_ref().is_some_and(aggregate::IndexedPlace::scatter)
                                && let Kind::Matrix(cell, _) = &arithmetic
                                && matches!(cell.as_ref(), Kind::Numeric(k) if k.repr.is_integer())
                                && let Some(n) = rhs.number()
                                && n.is_open()
                                && n.as_integer().is_none()
                                && let Some(expr) = stmt.checked.source.as_ref().and_then(|node| {
                                    node.first_child(mech_syntax::document::SyntaxKind::Expression)
                                })
                            {
                                return error
                                    .receiver("source-semantics/invalid-number-literal")
                                    .context(expr.text().unwrap_or_else(|_| n.to_string()))
                                    .at(&expr);
                            }
                            error
                        })?;
                    if index.as_ref().is_some_and(aggregate::IndexedPlace::scatter) {
                        scatter_rhs = Some(rhs);
                    }
                    self.convert(result, &arithmetic, Destination::Compound)?
                };
                // A whole-slot assignment can install a successor. An edit
                // cannot revive the old container after its owner moved.
                if index.is_some() || operator != "=" {
                    self.ensure_live_place(target)?;
                }
                let next = if let (Some(ix), Some(mut before)) = (index, indexed) {
                    let (source, op) = match scatter_rhs.as_ref() {
                        Some(rhs) => (rhs, operator.as_str()),
                        None => (&next, "="),
                    };
                    self.apply_indices(&mut before.data, &ix, source, op, live_matrix)?;
                    before
                } else {
                    next
                };
                #[cfg(test)]
                let next = self.snapshot_value(next, true);
                let b = self.locals.bindings.get_mut(name).unwrap();
                let next = if live_matrix {
                    b.candidate = next.materialized().then(|| Box::new(next));
                    b.value.clone()
                } else {
                    b.candidate = None;
                    b.value = next.clone();
                    next
                };
                b.moved = None;
                self.facts.update(name);
                // Only retained slots have a standing contract. A changed
                // dependency schedules a check on the first read (or on
                // publication), so the value passed to a call still satisfies
                // its declared interval. Never refresh copies or guards.
                for (slot, plan) in &self.locals.retained_intervals {
                    if slot == name || plan.depends_on(name) {
                        self.facts.checked_interval(slot, plan)?;
                        self.flow.may_fail = true;
                    }
                }
                self.locals.result_name = Some(name.to_owned());
                self.locals.last = Some(next);
            }
            Form::Function(function, site) => {
                let signature = function.signature.clone();
                if Kind::Function(signature.clone()).has_parameters() {
                    return Err("a nested function needs concrete parameter kinds".into());
                }
                let value = self.inline(function.clone(), signature, site)?;
                self.bind(&function.name, value, false, false)?;
            }
            Form::Assert(label, condition) => {
                let raw = self.expr(condition, Some(&Kind::Bool), Destination::Operand)?;
                let checked = self
                    .finish_receiver(condition, raw, Some(&Kind::Bool), Destination::Operand)
                    .map_err(|error| {
                        let Some(site) = stmt.checked.source.as_ref() else {
                            return error;
                        };
                        let expression = site
                            .children()
                            .find(|n| n.kind() == mech_syntax::document::SyntaxKind::Expression);
                        crate::SourceSemanticError::non_boolean_invariant(
                            expression.as_ref().unwrap_or(site),
                        )
                        .into()
                    })?;
                if !published && matches!(checked.data, Data::Bool(false)) {
                    return Err(format!("invariant {label} failed").into());
                }
                self.flow.may_fail |= !matches!(checked.data, Data::Bool(true));
                self.flow.checks_before_return = true;
            }
            Form::Evaluate(e) => {
                let v = if let Expr::Field(base, keys, site) = e {
                    let raw = self
                        .field(base, keys, site, FieldUse::Output)
                        .map_err(|error| e.diagnostic(error))?;
                    self.finish_receiver(e, raw, None, Destination::Operand)?
                } else {
                    self.receive(e, None, Destination::Operand)?
                };
                self.record_value(stmt, &v.kind, Destination::Operand, None);
                self.locals.result_name = match e {
                    Expr::Name(name) => Some(name.clone()),
                    _ => None,
                };
                self.locals.last = Some(v);
            }
        }
        Ok(())
    }

    fn access(
        &mut self,
        path: &str,
        update: Option<ProviderAction>,
    ) -> Result<(String, Access, ProviderAction)> {
        let (name, key) = path.split_once('/').ok_or("missing provider path")?;
        let Value {
            kind: Kind::Context(view),
            data: Data::Context(resource),
        } = self.read(name)?
        else {
            return Err(format!("expected context {name}").into());
        };
        // Reading a path selects the protocol of the caller's lexical view.
        // Never upgrade an observational grant to a destructive read. When
        // both protocols are present, require the programmer to narrow it.
        let clause = |op| Access::for_path(&view, op, key);
        let action = if let Some(action) = update {
            action
        } else {
            match (clause(":read"), clause(":consume")) {
                (Some(_), Some(_)) => {
                    return Err(
                        format!("ambiguous access at {path}, narrow the context view").into(),
                    );
                }
                (None, Some(_)) => ProviderAction::Take,
                _ => ProviderAction::Sample,
            }
        };
        // Only a concrete send can name a provider-specific operation.
        // A callable's open view still needs its declared recovery protocol.
        let op = if self.depth == 0 && action == ProviderAction::Send {
            let clauses = view.iter().map(|a| (a.operation.as_str(), a.path.as_str()));
            mech_core::type_system::context_path::select_operation(action.intent(), key, clauses)
                .map_err(|(a, b)| format!("resource send {path} resolves to both {a} and {b}"))?
                .unwrap_or(action.operation())
        } else {
            action.operation()
        };
        let mut actual = if let Some(access) = clause(op) {
            access.clone()
        } else if self.depth == 0
            && matches!(update, Some(ProviderAction::Send | ProviderAction::Assign))
            && view.is_empty()
            && resource.contains("://")
            && self.module.context_provider(name) == Some(resource.as_str())
        {
            // A bare provider URI has no source restriction. Infer only
            // this concrete write, never a wildcard view or a transferable
            // capability. The host must still grant the exact request.
            mech_core::type_system::context_path::validate_path(key, false)?;
            Access {
                operation: op.into(),
                path: key.into(),
                payload: effects::cli_output_payload(&resource, key),
            }
        } else {
            return Err(format!("{name} does not permit {op} at {key}").into());
        };
        actual.path = key.into();
        if effects::cli_endpoint(&resource) == Some("args")
            && action == ProviderAction::Sample
            && key == "count"
        {
            actual.payload = Some(Kind::Numeric(NumericKind::scalar(Repr::U64)));
        }
        if actual.payload.is_none() && (update.is_none() || self.depth != 0) {
            if action == ProviderAction::Sample {
                return Err(format!("no schema for observation {path}").into());
            }
            return Err(format!("no schema for {path}").into());
        }
        effects::check_protocol(&resource, action)?;
        self.flow.may_fail = true;
        Ok((resource, actual, action))
    }

    pub fn receive(
        &mut self,
        expr: &Expr,
        expected: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        let v = self.expr(expr, expected, site)?;
        self.finish_receiver(expr, v, expected, site)
    }

    pub(super) fn finish_receiver(
        &mut self,
        expr: &Expr,
        v: Value,
        expected: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        if let Some(k) = expected {
            self.convert_from(v, k, site, Some(expr))
        } else {
            v.fixed()
        }
        .map_err(|e| expr.diagnostic(e))
    }

    pub fn convert(&mut self, v: Value, target: &Kind, site: Destination) -> Result<Value> {
        self.convert_from(v, target, site, None)
    }

    pub(super) fn convert_from(
        &mut self,
        mut v: Value,
        target: &Kind,
        site: Destination,
        source: Option<&Expr>,
    ) -> Result<Value> {
        if unresolved_storage(target) {
            if site == Destination::Initializer {
                match (target, &v.kind) {
                    (Kind::Any, _) => {
                        let value = v.fixed()?;
                        if value.kind.can_embed_dynamic() {
                            return Ok(value);
                        }
                    }
                    (Kind::Tuple(to), Kind::Tuple(from)) if to.len() == from.len() => {
                        return self.convert_aggregate(v, target, site);
                    }
                    _ => (),
                }
            }
            return Err("unresolved wildcard in a value destination".into());
        }
        if let Kind::Option(payload) = target {
            if v.kind == *target {
                return Ok(v);
            }
            // Map the destination conversion over the payload. An existing
            // option is never unwrapped for arithmetic or wrapped twice.
            let data = if let Kind::Option(source) = &v.kind {
                match v.data {
                    Data::Items(mut items) if items.len() == 1 => {
                        Data::Items(vec![self.convert(items.remove(0), payload, site)?])
                    }
                    Data::Items(items) if items.is_empty() => {
                        // Even a known absence cannot erase the source unit.
                        self.convert(Value::unknown(source), payload, site)?;
                        Data::Items(items)
                    }
                    Data::Unknown => {
                        self.convert(Value::unknown(source), payload, site)?;
                        Data::Unknown
                    }
                    _ => return Err("invalid optional value".into()),
                }
            } else {
                // Resolve a literal before wrapping it so it does not
                // acquire the default floating representation.
                Data::Items(vec![self.convert(v, payload, site)?])
            };
            return Ok(Value {
                kind: target.clone(),
                data,
            });
        }
        let boundary = self.module.nominal_boundary(
            &v.kind,
            target,
            site,
            v.number().is_some_and(Number::is_open),
        )?;
        if let Some(repr) = boundary {
            let mut wrapped = self.convert(v, repr, site)?;
            wrapped.kind = target.clone();
            return Ok(wrapped);
        }
        if matches!(v.kind, Kind::Nominal { .. }) && !matches!(target, Kind::Nominal { .. }) {
            if matches!(v.data, Data::Unknown) {
                return Ok(Value::unknown(target));
            }
            v.kind = target.clone();
            return Ok(v);
        }
        if let (Kind::Numeric(k), Data::Number(n)) = (target, &v.data) {
            self.flow.may_fail |= !n.is_known() && n.kind() != Some(k);
            return n
                .convert(k, site)
                .map(Value::numeric)
                .map_err(|reason| Value::numeric_failure(n, Some(k), reason));
        }
        if let (Kind::Function(slot), Kind::Function(candidate)) = (target, &v.kind) {
            let mut candidate = candidate.clone();
            if v.kind.has_parameters() {
                let actual = slot
                    .inputs
                    .iter()
                    .map(|p| p.kind.clone())
                    .collect::<Vec<_>>();
                candidate = candidate.specialize(&actual, &BTreeMap::new())?;
                if let Data::Function(target) = &mut v.data {
                    Arc::make_mut(target).signature = candidate.clone();
                    if let Some(summary) = self.check_specialization(&target.origin, &candidate)? {
                        summary.check_slot_protocol()?;
                        candidate.writes = summary.writes.limit();
                    }
                }
            }
            if !slot.accepts(&candidate) {
                if let Some(limit) = slot.writes
                    && candidate.writes.is_none_or(|count| count > limit)
                {
                    return Err(self.write_limit_error(limit, &candidate, &v, source).into());
                }
                return Err(CheckError::new(
                    "source-semantics/incompatible-function-kind",
                    "incompatible callback parameters, transfer modes or result",
                ));
            }
            // A replaceable binding retains only its advertised signature.
            v.kind = target.clone();
            return Ok(v);
        }
        if matches!(
            target,
            Kind::Matrix(..) | Kind::Tuple(..) | Kind::Record(..) | Kind::Table(..) | Kind::Set(_)
        ) {
            return self.convert_aggregate(v, target, site);
        }
        if !target.accepts(&v.kind) {
            if !target.can_check_nominal_sizes(&v.kind) {
                let message = self.module.kind_mismatch(target, &v.kind);
                let code = match site {
                    Destination::Assignment | Destination::Compound => {
                        "source-semantics/incompatible-assignment-kind"
                    }
                    Destination::Initializer | Destination::Column => {
                        "source-semantics/incompatible-definition-kind"
                    }
                    Destination::Argument if matches!(source, Some(Expr::Name(name)) if name == CheckedRepeat::CARRIER) => {
                        "source-semantics/invalid-application-carrier"
                    }
                    Destination::Argument => "source-semantics/incompatible-function-argument",
                    _ => return Err(message.into()),
                };
                return Err(CheckError::new(code, message));
            }
            // Keep the producer axes until the receiving boundary has
            // checked them. Retagging now would manufacture size evidence.
            self.flow.may_fail = true;
            return Ok(v);
        }
        v.kind = target.clone();
        Ok(v)
    }

    pub fn owns(&self, origin: &str) -> bool {
        self.module.owns_origin(origin)
    }

    pub(super) fn free_operand<'e>(&mut self, expr: &'e Expr) -> Option<&'e str> {
        let (declared, inputs) = self.free_inputs.as_mut()?;
        let Expr::Name(name) = expr else { return None };
        if ((name.contains('@') || name.contains('/'))
            && !(name.starts_with('@')
                && name.contains('/')
                && self.module.isolated_root().is_some())
            && !(self.module.open_document
                && self.module.catalog.distribution.is_none()
                && crate::source_semantics::source_module_owns(
                    &self.module.catalog.resolved_source_modules,
                    name,
                )))
            || declared.declares_value(name)
            || self.locals.bindings.contains_key(name)
            || self.captures.contains_key(name)
            || self.module.symbols.contains_key(name)
        {
            return None;
        }
        inputs.push(name.clone());
        Some(name)
    }

    /// Register the first occurrence before checking its peer. A free
    /// name has no effects. Only its value read can wait for the peer.
    pub(super) fn operand_pair(
        &mut self,
        [x, y]: [&Expr; 2],
        infer: bool,
        first: Option<Value>,
        left: impl FnOnce(&mut Self) -> Result<Value>,
        right: impl FnOnce(&mut Self) -> Result<Value>,
    ) -> Result<[Value; 2]> {
        if infer
            && first.is_none()
            && let Some(name) = self.free_operand(x)
        {
            if self.free_operand(y).is_some() {
                return Err(CheckError::new(
                    "source-semantics/unresolved-call-kind",
                    "two untyped inputs need a concrete operand kind",
                ));
            }
            let second = right(self)?;
            // The right expression can itself bind the first input.
            if !self.locals.bindings.contains_key(name) {
                self.bind_peer_input(name, &second)?;
            }
            return Ok([left(self)?, second]);
        }
        let first = match first {
            Some(value) => value,
            None => left(self)?,
        };
        if infer && let Some(name) = self.free_operand(y) {
            self.bind_peer_input(name, &first)?;
        }
        Ok([first, right(self)?])
    }

    pub(super) fn bind_peer_input(&mut self, name: &str, peer: &Value) -> Result<()> {
        // The host supplies a live representation, never authority, units,
        // a refinement or a singleton bound from this turn's literal.
        let kind = if let Some(n) = peer.number() {
            let k = n.resolved_kind(None)?;
            (k.unit.is_scalar() && k.repr.builtin().is_some())
                .then(|| Kind::Numeric(NumericKind::scalar(k.repr)))
        } else {
            match &peer.kind {
                Kind::Bool | Kind::String => Some(peer.kind.clone()),
                // A set relation shares the key representation. Its two
                // operands have independent cardinalities on every turn.
                Kind::Set(key) | Kind::ExactSet(key, _) => match key.as_ref() {
                    Kind::Bool | Kind::String => Some(Kind::Set(key.clone())),
                    Kind::Numeric(n) if n.unit.is_scalar() && n.repr.builtin().is_some() => Some(
                        Kind::Set(Box::new(Kind::Numeric(NumericKind::scalar(n.repr)))),
                    ),
                    _ => None,
                },
                _ => None,
            }
        }
        .ok_or_else(|| format!("cannot infer a host input kind for {name}"))?;
        self.bind(name, Value::unknown(&kind), false, false)
    }

    /// Only an immutable expression can determine a unit exponent.
    /// A retained cell's initializer is evidence for that version alone.
    pub(super) fn right_operand(&mut self, expr: &Expr, op: &str) -> Result<Value> {
        let value = self.arithmetic_operand(expr, op)?;
        if op == "^"
            && self.checking()
            && value.number().is_some_and(Number::is_known)
            && !expr.constant(self)
        {
            return Ok(Value::unknown(&value.kind));
        }
        Ok(value)
    }

    fn arithmetic_operand(&mut self, expr: &Expr, op: &str) -> Result<Value> {
        let value = self.expr(expr, None, Destination::Operand)?;
        Ok(Self::operand_bounds(expr, op, value))
    }

    fn operand_bounds(expr: &Expr, op: &str, value: Value) -> Value {
        // An observed integer may have a known magnitude on this turn.
        // Only literal syntax contributes a new singleton to the inferred
        // result kind. A tighter declared interval is already in the kind.
        if matches!(op, "+" | "-" | "*" | "/" | "%")
            && !matches!(expr, Expr::Number(..))
            && !matches!(expr, Expr::Negate(e, _) if matches!(e.as_ref(), Expr::Number(..)))
            && matches!(&value.kind, Kind::Numeric(k) if k.repr.is_integer() && k.interval.is_none())
            && let Data::Number(n) = value.data
        {
            return Value::numeric(n.with_storage_bounds());
        }
        value
    }

    pub fn expr(
        &mut self,
        expr: &Expr,
        expected: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        self.expression_value(expr, expected, site)
            .map_err(|e| expr.diagnostic(e))
    }

    fn expression_value(
        &mut self,
        expr: &Expr,
        expected: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        if let Some(literal) = expr.numeric_literal()? {
            let value = Value::numeric(literal.number);
            return match literal.optional {
                Some(target) => self.convert(value, target, Destination::Initializer),
                None => Ok(value),
            };
        }
        let value = match expr {
            Expr::Match(subject, arms, checked) => {
                self.match_expression(subject, arms, checked, expected, site)
            }
            Expr::Binary(..) => self.binary_chain(expr, expected, site),
            Expr::Comprehension { .. } => self.comprehension(expr, expected),
            _ => self.other_expression(expr, expected, site),
        }?;
        // Initialization can disprove a store immediately. At an argument
        // boundary only a closed magnitude can prove an implicit conversion
        // or supply a static size. Use the expression's declared domain for
        // all other versions, before specialization or argument checking.
        if self.checking()
            && site == Destination::Argument
            && matches!(value.kind, Kind::Numeric(_))
            && value.number().is_some_and(Number::is_known)
            && !expr.constant(self)
        {
            return Ok(Value::unknown(&value.kind));
        }
        Ok(value)
    }

    /// A flat expression is stored as a left fold. Evaluate the left
    /// spine in source order without a stack frame per preceding operator.
    fn binary_chain(
        &mut self,
        root: &Expr,
        expected: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        let mut previous = None;
        for node in root.binary_prefix().into_iter().rev() {
            previous = Some(
                self.binary_step(node, previous, None, Destination::Operand)
                    .map_err(|error| node.diagnostic(error))?,
            );
        }
        self.binary_step(root, previous, expected, site)
    }

    fn binary_step(
        &mut self,
        expr: &Expr,
        previous: Option<Value>,
        expected: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        let Expr::Binary(x, op, y, resolved) = expr else {
            unreachable!()
        };
        let peers = self.free_inputs.is_some() && crate::source_semantics::infers_peer_operand(op);
        let [left, right] = self.operand_pair(
            [x, y],
            peers,
            previous.map(|value| Self::operand_bounds(x, op, value)),
            |frame| frame.arithmetic_operand(x, op),
            |frame| frame.right_operand(y, op),
        )?;
        // A call may fix the representation of two open operands.
        // It cannot select a scale for their mixed-unit sum.
        // The operation produces a payload. Only its direct receiver
        // supplies a hint. Never unwrap an operand to make it numeric.
        let expected = expected.map(|k| match k {
            Kind::Option(inner) => inner.as_ref(),
            _ => k,
        });
        let base = expected
            .and_then(numeric)
            .map(|n| Kind::Numeric(NumericKind::scalar(n.repr)));
        let dest = if site.arithmetic_unit() {
            expected
        } else {
            base.as_ref()
        };
        self.check_binary(resolved, &left, op, &right, dest, [x, y])
    }

    fn other_expression(
        &mut self,
        expr: &Expr,
        expected: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        match expr {
            Expr::Port(name, site) => {
                let (resource, access, action) = self.access(name, None)?;
                if action == ProviderAction::Sample {
                    self.flow.observe(name);
                }
                self.flow.access(&resource, access.clone(), action);
                let kind = access.payload.as_ref().unwrap();
                if action == ProviderAction::Take {
                    self.flow.add_write(
                        Bound::Finite(1),
                        "consume",
                        name,
                        self.line,
                        site.source.as_ref(),
                    );
                }
                if self.recording && self.checking() {
                    let _ = site.set(Box::new(CheckedRead::new(action, kind)));
                }
                #[cfg(test)]
                if let Some(tx) = self.tx.as_mut() {
                    if action != ProviderAction::Sample {
                        return Err("a consuming provider needs a resident participant".into());
                    }
                    let value =
                        tx.sample(&resource, &access.path, &schema(kind), self.environment)?;
                    if !kind.accepts(&value.kind) || !value.materialized() {
                        return Err(format!("invalid provider value at {name}").into());
                    }
                    return Ok(value);
                }
                Ok(Value::unknown(kind))
            }
            Expr::Cast(name, target, checked) => {
                // Free input annotations have already been classified by
                // the document scope walk. A cast must read a local value
                // and cannot resolve an import, host port or ambient symbol.
                if !self.locals.bindings.contains_key(name)
                    || (self.depth == 0
                        && (self.module.host_inputs.iter().any(|(port, _)| port == name)
                            || self.module.external_definitions.contains(name)
                            || self.module.value_imports.contains_key(name)))
                {
                    return Err(format!(
                        "a local conversion requires a lexical binding for {name}"
                    )
                    .into());
                }
                let value = self.read(name)?;
                let plan = instruction::CheckedCast::new(value.kind(), target)
                    .map_err(|e| CheckError::new("source-semantics/incompatible-local-kind", e))?;
                let result = Value::unknown(&plan.result);
                self.flow.may_fail |= plan.source != plan.result;
                if self.recording && self.checking() {
                    let _ = checked.set(Box::new(plan));
                }
                Ok(result)
            }
            Expr::Name(name) => {
                let value = self.read(name)?;
                // A direct call uses the complete declaration summary. A
                // first-class reference must fit the open callback protocol,
                // including when its binding has no explicit annotation.
                if let Data::Function(id) = &value.data
                    && let Some(Export::Function(f)) = self.module.symbols.get(name)
                    && f.origin == id.origin
                {
                    f.summary.check_slot_protocol()?;
                }
                Ok(value)
            }
            Expr::Empty(site, declared) => {
                let Some(kind @ Kind::Option(_)) = declared.as_deref().or(expected) else {
                    let node = site.source.as_ref().ok_or("missing empty literal")?;
                    return Err(crate::source_semantics::unresolved_empty(
                        crate::SourceSemanticAnchor::for_node(node),
                    )
                    .into());
                };
                if self.recording && self.checking() {
                    site.get_or_init(|| Box::new(kind.clone()));
                }
                Ok(Value {
                    kind: kind.clone(),
                    data: Data::Items(Vec::new()),
                })
            }
            Expr::Tag {
                name,
                annotation,
                value,
                checked,
            } => {
                let syntax = checked
                    .source
                    .as_ref()
                    .ok_or("missing constructor location")?;
                let context = match annotation.as_deref().or(expected) {
                    Some(Kind::Option(k)) => k.tag_schema(),
                    Some(k) => k.tag_schema(),
                    None => None,
                };
                let tag = self.module.types.resolve_tag(
                    &self.module.imported_enum_qualifiers,
                    name,
                    context.as_ref(),
                    syntax,
                    value.is_some(),
                )?;
                let payload = match (value, tag.payload()) {
                    (None, None) => None,
                    (Some(x), Some(body)) => {
                        let receiver = instruction::CheckedTag::payload_context(body)?;
                        let value = self.member(x, receiver.as_ref(), Destination::Initializer)?;
                        Some(receiver.unwrap_or(value.kind))
                    }
                    (Some(x), None)
                        if matches!(tag, crate::source_semantics::ResolvedTag::Atom(_)) =>
                    {
                        let target = match expected {
                            Some(Kind::Tuple(fields)) if fields.len() == 2 => fields.get(1),
                            _ => None,
                        };
                        Some(self.member(x, target, Destination::Initializer)?.kind)
                    }
                    _ => return Err(format!("unknown enum constructor {name}").into()),
                };
                let plan =
                    instruction::CheckedTag::resolve(syntax, tag, payload, annotation.as_deref())
                        .map_err(|why| {
                        if annotation.is_some() {
                            CheckError::new("source-semantics/incompatible-literal-kind", why)
                                .at(syntax)
                        } else {
                            CheckError::from(why)
                        }
                    })?;
                let result = Value::unknown(&plan.result);
                if self.recording && self.checking() {
                    checked.get_or_init(|| Box::new(plan));
                }
                Ok(result)
            }
            Expr::Literal(literal, site) => {
                use crate::source_semantics::LiteralPayload;
                let kind = site.get().ok_or("missing scalar literal kind")?;
                let value = match &literal.value {
                    LiteralPayload::Text(s) => Value::string(s),
                    LiteralPayload::Bool(b) => Value::bool(*b),
                    LiteralPayload::Number(_) => return Ok(Value::unknown(kind)),
                };
                if value.kind == **kind {
                    return Ok(value);
                }
                if let Kind::Option(payload) = kind.as_ref()
                    && matches!(payload.as_ref(), Kind::Numeric(_))
                {
                    // Text parsing remains a graph conversion and can produce absence.
                    return Ok(Value::unknown(kind));
                }
                self.convert(value, kind, Destination::Initializer)
            }
            Expr::Key(name) => Ok(Value {
                kind: Kind::Id,
                data: Data::Id(mech_core::hash_str(name)),
            }),
            Expr::IndexLiteral(index) => Ok(Value::index(*index)),
            Expr::Kind(site) => {
                let kind = site.get().ok_or("missing type literal")?.kind();
                Ok(Value {
                    kind: kind.clone(),
                    data: if matches!(kind, Kind::Meta(_)) {
                        Data::Kind
                    } else {
                        Data::Unknown
                    },
                })
            }
            Expr::Number(number, suffix, _) => {
                let v = Value::numeric((**number).clone());
                match suffix {
                    None => Ok(v),
                    Some(k) => self.convert(v, k, Destination::Initializer),
                }
            }
            Expr::Negate(e, checked) => {
                // Signed literals were handled before this match. A computed
                // operand owns its rounding point, independently of the store.
                let input = self.expr(e, None, Destination::Operand)?.fixed()?;
                let lane = |v: &Value| -> Result<Value> {
                    if matches!(v.kind, Kind::Nominal { .. }) {
                        return Err("nominal arithmetic requires explicit unwrapping".into());
                    }
                    Ok(Value::numeric(
                        v.number()
                            .ok_or_else(|| {
                                CheckError::new(
                                    "source-semantics/non-negatable-kind",
                                    "expected numeric operand",
                                )
                            })?
                            .negate()?,
                    ))
                };
                let result = if let Kind::Matrix(element, axes) = &input.kind {
                    let element = lane(&Value::unknown(element))?.kind;
                    let data = match input.items() {
                        Some(items) => Data::Items(items.iter().map(lane).collect::<Result<_>>()?),
                        None => Data::Unknown,
                    };
                    Value {
                        kind: Kind::Matrix(Box::new(element), axes.clone()),
                        data,
                    }
                } else {
                    lane(&input)?
                };
                let element = match &result.kind {
                    Kind::Matrix(k, _) => k.as_ref(),
                    k => k,
                };
                self.flow.may_fail |= numeric(element)
                    .is_some_and(|k| !k.repr.component().is_float())
                    && !input.materialized();
                if self.recording && self.checking() {
                    checked.get_or_init(|| {
                        Box::new(CheckedUnary {
                            operand: input.kind,
                            result: result.kind.clone(),
                        })
                    });
                }
                Ok(result)
            }
            Expr::Range(bounds, terminal, checked) => {
                self.range(bounds, *terminal, checked, expected, None)
            }
            Expr::Call(name, args, labels, plan) => {
                if let Some(node) = &plan.source
                    && node.kind() == mech_syntax::document::SyntaxKind::ReceiverMember
                {
                    self.project(name, args, labels, plan, node)
                } else {
                    self.call_with_receiver(name, args, labels, Some(plan), None, expected)
                        .map_err(|error| {
                            if name == "logic/not" {
                                error.negation()
                            } else {
                                error
                            }
                        })
                }
            }
            Expr::Lambda(inputs, body, site) => self.lambda(inputs, body, expected, site),
            Expr::Axis(base, selectors, checked) => self.axis_value(base, selectors, checked),
            Expr::Index(base, index, checked) => self.indexed_value(base, index, checked),
            Expr::Field(base, key, site) => self.field(base, key, site, FieldUse::Member),
            Expr::Fsm(_, inputs, checked) => {
                let mut kinds = Vec::with_capacity(inputs.len());
                for input in inputs {
                    let value = self.member(input, None, Destination::Argument)?;
                    if value.kind.affine()
                        || matches!(value.kind, Kind::Context(_) | Kind::Function(..))
                    {
                        return Err("FSM operands require ordinary copyable data".into());
                    }
                    kinds.push(value.kind);
                }
                if self.recording && self.checking() {
                    checked.get_or_init(|| Box::new(kinds));
                }
                self.flow.may_fail = true;
                Ok(Value::unknown(&Kind::Dynamic))
            }
            Expr::Pipe {
                initial,
                count,
                step,
                checked,
            } => self.iterate(initial, count, step, checked),
            // Only the literal receives payload guidance. A name or call
            // producing an option keeps its tag until the receiving edge.
            Expr::Matrix(_, _) if let Some(Kind::Option(payload)) = expected => {
                self.aggregate(expr, Some(payload), site)
            }
            _ => self.aggregate(expr, expected, site),
        }
    }

    /// A binary expression and the arithmetic part of an update use the
    /// same operation decision. Only the symbolic visit owns this record.
    pub(super) fn check_binary(
        &mut self,
        site: &instruction::Site<CheckedBinary>,
        left: &Value,
        op: &str,
        right: &Value,
        dest: Option<&Kind>,
        sources: [&Expr; 2],
    ) -> Result<Value> {
        #[cfg(test)]
        super::decision_probes::request_operation(site);
        let mut operation = None;
        let record = self.recording && self.checking() && site.get().is_none();
        let result = self.binary_with_plan(
            left,
            op,
            right,
            dest,
            record.then_some(&mut operation),
            Some(sources),
        )?;
        if record {
            site.get_or_init(|| {
                // A literal's placeholder cannot survive the occurrence.
                // Save the chosen representation independently of the plan,
                // just as for an existing binding or a matrix input.
                let operands = operation.as_ref().and_then(CheckedOperation::inputs);
                let input = |kind: &Kind, index: usize| match (kind, operands) {
                    (Kind::Any, Some(pair)) if pair[index].is_known() => pair[index]
                        .kind()
                        .cloned()
                        .map(Kind::Numeric)
                        .unwrap_or(Kind::Any),
                    _ => kind.clone(),
                };
                Box::new(CheckedBinary {
                    left: input(&left.kind, 0),
                    right: input(&right.kind, 1),
                    result: result.kind.clone(),
                    operation,
                })
            });
            #[cfg(test)]
            if !self.module.solving {
                super::decision_probes::operation(site, super::decision_probes::Phase::Check);
            }
        }
        Ok(result)
    }

    pub fn binary(&mut self, x: &Value, op: &str, y: &Value, dest: Option<&Kind>) -> Result<Value> {
        self.binary_with_plan(x, op, y, dest, None, None)
    }
    pub(super) fn binary_with_plan(
        &mut self,
        x: &Value,
        op: &str,
        y: &Value,
        dest: Option<&Kind>,
        record: Option<&mut Option<CheckedOperation>>,
        sources: Option<[&Expr; 2]>,
    ) -> Result<Value> {
        if matches!(x.kind, Kind::Nominal { .. }) || matches!(y.kind, Kind::Nominal { .. }) {
            return Err("nominal arithmetic requires explicit unwrapping".into());
        }
        if x.kind == y.kind
            && let Some(operator) = direct_comparison(&x.kind, op)
        {
            use mech_syntax::document::CanonicalOperator::*;
            if let Some(cell) = record {
                *cell = Some(CheckedOperation::DirectComparison(operator));
            }
            if !x.materialized() || !y.materialized() {
                return Ok(Value::unknown(&Kind::Bool));
            }
            let result = match (operator, &x.data, &y.data) {
                (EqualTo, _, _) => aggregate::equal(x, y)?,
                (NotEqual, _, _) => !aggregate::equal(x, y)?,
                (LessThan, Data::Text(a), Data::Text(b)) => a < b,
                (LessThanEqual, Data::Text(a), Data::Text(b)) => a <= b,
                (GreaterThan, Data::Text(a), Data::Text(b)) => a > b,
                (GreaterThanEqual, Data::Text(a), Data::Text(b)) => a >= b,
                (LessThan, Data::Index(a), Data::Index(b)) => a < b,
                (LessThanEqual, Data::Index(a), Data::Index(b)) => a <= b,
                (GreaterThan, Data::Index(a), Data::Index(b)) => a > b,
                (GreaterThanEqual, Data::Index(a), Data::Index(b)) => a >= b,
                _ => return Err("invalid comparison inputs".into()),
            };
            return Ok(Value::bool(result));
        }
        if let Some(operator) = CheckedOperation::equality(op)
            && x.kind == y.kind
            && whole_equality(&x.kind)
        {
            let call = self.operator_call(
                catalog::CatalogOperator::Symbol(operator),
                &[Value::unknown(&x.kind), Value::unknown(&y.kind)],
                None,
            )?;
            if *call.signature.result != Kind::Bool
                || call
                    .signature
                    .inputs
                    .iter()
                    .any(|param| param.kind != x.kind)
            {
                return Err("expected an exact whole-value comparison".into());
            }
            if let Some(cell) = record {
                *cell = Some(CheckedOperation::WholeEquality(operator, Box::new(call)));
            }
            // Only the resident equality kernel owns aggregate identity.
            return Ok(Value::unknown(&Kind::Bool));
        }
        if let (Some(a), Some(b)) = (x.number(), y.number()) {
            // Constant evaluation and specialization can visit the same site
            // without owning its record. Both need the full operand decision.
            let operator = CheckedOperation::comparison(op).or_else(|| {
                if self.checking() {
                    CheckedOperation::arithmetic(op)
                } else {
                    None
                }
            });
            if let Some(operator) = operator {
                let plan = CheckedOperation::resolve(
                    operator,
                    a,
                    b,
                    dest.and_then(numeric),
                    self.module.ieee_intermediates,
                )
                .ok_or_else(|| format!("unsupported numeric operation {op}"))?
                .map_err(|error| {
                    let message =
                        CheckedOperation::diagnostic(error, |index| match sources?[index] {
                            Expr::Name(name) => Some(name.clone()),
                            _ => None,
                        });
                    let (code, message) = CheckedOperation::failure(operator, a, b, message);
                    CheckError::new(code, message)
                })?;
                let result = match &plan {
                    CheckedOperation::Comparison(_, p) => p
                        .result
                        .map_or_else(|| Value::unknown(&Kind::Bool), Value::bool),
                    CheckedOperation::Arithmetic(_, p) => {
                        self.flow.may_fail |= !a.is_known() || !b.is_known();
                        Value::numeric(p.result.clone())
                    }
                    CheckedOperation::DirectComparison(_)
                    | CheckedOperation::WholeEquality(..)
                    | CheckedOperation::Concatenate => unreachable!(),
                };
                if let Some(cell) = record {
                    *cell = Some(plan);
                }
                return Ok(result);
            }
            self.flow.may_fail |= !a.is_known() || !b.is_known();
            let target = dest.and_then(numeric);
            #[cfg(test)]
            if let Some(program) = self.program
                && a.is_known()
                && b.is_known()
            {
                if program.optimizations.tagging
                    && op == "*"
                    && let Some(product) = a.unit_product(b)
                {
                    program.record(|s| s.tagged_products += 1);
                    return Ok(Value::numeric(product));
                }
                if program.backend.is_some() {
                    return Ok(program.scalar(op, a, b, target, self.optimized)?);
                }
                program.record(|s| s.host_lanes += 1);
            }
            return Ok(Value::numeric(a.binary(op, b, target)?));
        }
        if op == "+" && x.kind == Kind::String && y.kind == Kind::String {
            if let Some(cell) = record {
                *cell = Some(CheckedOperation::Concatenate);
            }
            return Ok(match (x.text(), y.text()) {
                (Some(a), Some(b)) => Value::string(format!("{a}{b}")),
                _ => Value::unknown(&Kind::String),
            });
        }
        if matches!(x.kind, Kind::Matrix(..)) || matches!(y.kind, Kind::Matrix(..)) {
            return self.matrix_binary(x, op, y, dest, record, sources);
        }
        Err(CheckError::new(
            if CheckedOperation::comparison(op).is_some() {
                "source-semantics/incompatible-comparison-kinds"
            } else {
                "source-semantics/non-numeric-arithmetic-kind"
            },
            format!("no {op} operation for these operands"),
        ))
    }
}

impl Module {
    /// Validate crossings of a nominal boundary in the lexical scope that
    /// owns the expression. A returned representation is the destination
    /// of a permitted implicit literal construction. Explicit constructor
    /// calls resolve in the value namespace instead.
    pub(crate) fn nominal_boundary<'k>(
        &self,
        source: &Kind,
        target: &'k Kind,
        site: Destination,
        literal: bool,
    ) -> super::Result<Option<&'k Kind>> {
        if let Kind::Nominal { origin, repr, .. } = target
            && !matches!(source, Kind::Nominal { .. })
        {
            if !self
                .symbols
                .values()
                .any(|s| matches!(s,Export::Constructor(d) if d.origin()==origin))
            {
                return Err(format!("private constructor {origin}").into());
            }
            if !literal {
                return Err(format!("use the explicit constructor {origin}").into());
            }
            return Ok(Some(repr));
        }
        if let Kind::Nominal { origin, repr, .. } = source
            && !matches!(target, Kind::Nominal { .. })
            && (site != Destination::Initializer
                || !self.owns_origin(origin)
                || source.affine()
                || repr.as_ref() != target
                || !matches!(target, Kind::Numeric(_) | Kind::Bool | Kind::String))
        {
            return Err(format!("cannot unwrap {origin} into this destination").into());
        }
        Ok(None)
    }

    pub(super) fn owns_origin(&self, origin: &str) -> bool {
        origin
            .rsplit_once('/')
            .is_some_and(|(home, _)| home == self.name)
    }
}
