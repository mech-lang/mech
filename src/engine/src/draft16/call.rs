use super::CheckResult as Result;
#[cfg(test)]
use super::eval::schema;
use super::module::Closed;
use super::*;

/// Context operands retain @ in the binding environment. Named calls
/// spell only the identifier, as in relay(sensor: @clock).
pub(super) fn parameter_label(p: &Param) -> Option<&str> {
    let name = p.name.as_deref()?;
    Some(if matches!(p.kind, Kind::Context(_)) {
        name.strip_prefix('@').unwrap_or(name)
    } else {
        name
    })
}

impl Dispatch {
    pub(super) fn collection_result(&self, inputs: &[Kind]) -> Result<Kind> {
        match (self, inputs) {
            (Self::Enumerate, [source]) => {
                let element = match source {
                    Kind::Matrix(cell, _) => cell.as_ref().clone(),
                    Kind::String => Kind::String,
                    _ => {
                        return Err(CheckError::new(
                            "source-semantics/incompatible-enumerate-kind",
                            "enumerate requires a sequence or String".to_owned(),
                        ));
                    }
                };
                let position = Kind::Numeric(NumericKind::scalar(Repr::U64));
                let count = aggregate::selector_extent(source).map_or(Size::Any, Size::Fixed);
                Ok(Kind::Matrix(
                    Box::new(Kind::Tuple(vec![position, element])),
                    vec![Size::Fixed(1), count],
                ))
            }
            (Self::Replace, [map @ Kind::Map(key, value), k, v])
                if key.as_ref() == k && value.as_ref() == v && !map.affine() =>
            {
                Ok(map.clone())
            }
            _ => Err("invalid checked collection arguments".into()),
        }
    }
}

impl CheckedCall {
    /// The loop calls a two-argument function with the previous result and
    /// one cell. A forwarded function keeps its checked slot signature.
    pub(super) fn fold_step(signature: &Signature) -> Result<Self> {
        let invalid = || {
            CheckError::new(
                "source-semantics/incompatible-fold-step",
                "fold requires a step from (accumulator, item) to accumulator",
            )
        };
        let [state, item] = signature.inputs.as_slice() else {
            return Err(invalid());
        };
        if state.kind != *signature.result
            || signature.inputs.iter().any(|p| {
                !p.temporal.unrestricted()
                    || p.consume
                    || p.kind.affine()
                    || p.kind.has_parameters()
                    || stores_context(&p.kind)
            })
        {
            return Err(invalid());
        }
        let summary = Summary::open(signature)?;
        if summary.writes != Bound::ZERO || !summary.requires.is_empty() {
            return Err(invalid());
        }
        Ok(Self {
            temporal: Default::default(),
            order: Default::default(),
            target: Dispatch::Slot(Box::new(signature.clone())),
            collection_lift: None,
            functions: vec![None; 2],
            summary,
            observations: Box::default(),
            signature: signature.clone(),
            sizes: Default::default(),
            inputs: vec![state.kind.clone(), item.kind.clone()],
            conversions: vec![Destination::Argument; 2],
        })
    }

    pub(crate) fn lift_element(kind: &Kind) -> Option<&Kind> {
        match kind {
            Kind::Matrix(cell, _) | Kind::Set(cell) | Kind::ExactSet(cell, _) => Some(cell),
            _ => None,
        }
    }

    /// Whole collection parameters take priority. Only one actual may
    /// supply a generator and only a unary call can iterate a set.
    pub(super) fn lifted_result(
        signature: &Signature,
        inputs: &[Kind],
    ) -> Result<Option<(usize, Box<Kind>)>> {
        fn element(kind: &Kind) -> bool {
            match kind {
                Kind::Bool | Kind::String | Kind::Index | Kind::Numeric(_) => true,
                Kind::Tuple(fields) => fields.iter().all(element),
                _ => false,
            }
        }
        if !element(&signature.result)
            || signature
                .inputs
                .iter()
                .any(|p| p.consume || !element(&p.kind))
        {
            return Ok(None);
        }
        let mut result = None;
        for (i, kind) in inputs.iter().enumerate() {
            if !Self::lift_element(kind).is_some_and(element) {
                continue;
            }
            let output = match kind {
                Kind::Matrix(_, axes) => Kind::Matrix(signature.result.clone(), axes.clone()),
                Kind::Set(_) | Kind::ExactSet(..) if inputs.len() == 1 => {
                    Kind::Set(signature.result.clone())
                }
                _ => continue,
            };
            if result.is_some() {
                return Err(CheckError::new(
                    "source-semantics/incompatible-function-argument",
                    "cannot implicitly combine multiple matrix arguments",
                ));
            }
            result = Some((i, Box::new(output)));
        }
        Ok(result)
    }

    pub(super) fn check_lift_effects(summary: &Summary) -> Result<()> {
        if summary.writes != Bound::ZERO
            || !summary.requires.is_empty()
            || summary.checks_before_return
        {
            return Err(CheckError::new(
                "source-semantics/incompatible-function-argument",
                "collection lifting requires a pure function",
            ));
        }
        Ok(())
    }
}

impl Module {
    // Release the read lease before visiting nested calls. Both a symbolic
    // cache hit and folding a closed invocation need the same checked sites.
    fn instance(&self, name: &str, sig: &Signature) -> Result<Option<Arc<CheckedInstance>>> {
        Ok(self
            .instances
            .read()
            .map_err(|_| "unavailable checked instances")?
            .get(name)
            .and_then(|entries| entries.resolve(sig))
            .cloned())
    }
}

impl Frame<'_> {
    pub fn parameters(&mut self, sig: &Signature, values: Option<&[Value]>) -> Result<()> {
        for (i, p) in sig.inputs.iter().enumerate() {
            let key = p.name.as_deref().ok_or("missing parameter name")?;
            let value = if let Some(args) = values {
                args[i].clone()
            } else if matches!(p.kind, Kind::Context(_)) {
                Value {
                    kind: p.kind.clone(),
                    data: Data::Context(key.into()),
                }
            } else {
                Value::unknown(&p.kind)
            };
            self.bind(key, value, false, !p.consume)?;
            self.formals.push(Signal::contract(&p.temporal));
            self.locals.bindings.get_mut(key).unwrap().signal = Box::new(Signal::formal(i));
        }
        Ok(())
    }

    fn returned(&mut self, e: &Expr, sig: &Signature, stmt: Option<&Statement>) -> Result<Value> {
        let result = self.expr(e, Some(&sig.result), Destination::Return)?;
        let kind = sig.result_for(&result.size_evidence(&sig.result))?;
        let converted = self.convert_from(result, &kind, Destination::Return, Some(e))?;
        if self.recording && self.checking() {
            let output = self.signal(e);
            self.flow.output = Some(Box::new(output));
        }
        self.transfer(e, &converted, "return")?;
        if let Some(stmt) = stmt {
            self.record_value(stmt, &kind, Destination::Return, None);
        }
        Ok(converted)
    }

    /// Always check the full body with symbolic inputs, including guards
    /// and skipped arms. Folding a particular invocation never writes here.
    pub(super) fn check_instance(
        &mut self,
        template: &Function,
        sig: &Signature,
    ) -> Result<Arc<CheckedInstance>> {
        #[cfg(test)]
        super::decision_probes::checking(self.module, template, sig);
        if let Some(instance) = self.module.instance(&template.name, sig)? {
            return Ok(instance);
        }
        let mut instance = template.clone();
        instance.signature = sig.clone();
        // Local annotations refer to the declared witnesses. Substitution
        // may have replaced their names with the caller's fresh extents.
        self.size_axes.clear();
        for (param, resolved) in template.signature.inputs.iter().zip(&sig.inputs) {
            let Some(input) = &param.name else { continue };
            param
                .kind
                .visit_extent_pairs(&resolved.kind, |path, axis, size, _| {
                    if let Size::Bind(name) = size {
                        self.size_axes
                            .entry(name.clone())
                            .or_insert_with(|| (input.clone(), MatrixAxis::new(path, axis)));
                    }
                });
        }
        // Materialize the proven domain for arithmetic inside the body.
        // The exposed signature and the cache key keep their binders.
        // A scalar argument can acquire a static value at a call site
        // without becoming a constant in the checked body.
        for (param, resolved) in template.signature.inputs.iter().zip(&sig.inputs) {
            let Some(key) = &param.name else { continue };
            let Kind::Refinement(_, lo, hi, closed) = &param.kind else {
                continue;
            };
            let mut plan = ReceiverSizes::default();
            let base = match &resolved.kind {
                Kind::Refinement(base, ..) => base.clone(),
                Kind::Numeric(k) => Box::new(Kind::Numeric(k.clone())),
                _ => return Err("invalid interval parameter".into()),
            };
            let domain = self.interval_receiver(
                &Kind::Refinement(base, lo.clone(), hi.clone(), *closed),
                &mut plan,
            )?;
            self.locals
                .bindings
                .get_mut(key)
                .ok_or("missing interval input")?
                .value = Value::unknown(&domain);
            self.facts.checked_interval(key, &plan)?;
        }
        self.recording = true;
        self.reads = Some(Default::default());
        // The call boundary checks the selected output against the
        // actual scalar and axis arguments. Its body supplies the static
        // receiver conversion, even for a result from a match arm.
        let mut storage = std::borrow::Cow::Borrowed(sig);
        if let Kind::Refinement(base, ..) = sig.result.as_ref()
            && let Kind::Refinement(_, lo, hi, closed) = template.signature.result.as_ref()
        {
            let declared = Kind::Refinement(base.clone(), lo.clone(), hi.clone(), *closed);
            *storage.to_mut().result =
                declared.interval_receiver(|k| self.immutable_size(k), |_, _| Ok(()))?;
            self.flow.may_fail = true;
        }
        self.body(&instance, &storage)?;
        if !self.module.solving && !sig.guarantees.is_empty() {
            let output = self
                .flow
                .output
                .as_deref()
                .ok_or("missing temporal return decision")?;
            let output = self.actual_signal(output);
            for (i, guarantee) in sig.guarantees.iter().enumerate() {
                let component = if sig.guarantees.len() == 1 {
                    output.clone()
                } else {
                    output.part(i)
                };
                let label = instance.outputs.get(i).map_or("result", String::as_str);
                component.check(guarantee, label)?;
            }
        }
        let used = self.reads.take().unwrap().into_inner();
        instance.module_inputs = self.module.constant_inputs(used.module.into_iter());
        self.recording = false;
        let checked = Arc::new(CheckedInstance {
            body: instance,
            summary: self.flow.summary(sig)?,
            writes: std::mem::take(&mut self.flow.sites).into_boxed_slice(),
            calls: std::mem::take(&mut self.flow.calls),
            requests: std::mem::take(&mut self.specializations),
        });
        let mut cache = self
            .module
            .instances
            .write()
            .map_err(|_| "unavailable checked instances")?;
        let versions = &mut cache.entry(template.name.clone()).or_default().bodies;
        // Linked clones can request the same implementation concurrently.
        if let Some(existing) = versions.iter().find(|i| i.body.signature == *sig) {
            return Ok(existing.clone());
        }
        #[cfg(test)]
        if !self.module.solving {
            super::decision_probes::specialized(self.module, &checked.body, &checked.summary);
        }
        versions.push(checked.clone());
        Ok(checked)
    }

    pub fn body(&mut self, f: &Function, sig: &Signature) -> Result<Value> {
        match &f.body {
            Body::Block(block) => {
                let Some((last, statements)) = block.split_last() else {
                    return Err("missing return".into());
                };
                let Form::Evaluate(e) = &last.form else {
                    return Err("expected a result expression".into());
                };
                self.block(statements, Some((&f.outputs, &sig.result)))?;
                for name in &f.outputs {
                    if !self.locals.bindings.contains_key(name) {
                        return Err(CheckError::new(
                            "source-semantics/undefined-function-output",
                            format!("function {} does not define output {name}", f.name),
                        ));
                    }
                }
                self.line = last.line;
                self.returned(e, sig, Some(last))
            }
            Body::Match(arms) => {
                let kinds = sig.inputs.iter().map(|p| &p.kind).collect::<Vec<_>>();
                let mut results = self.match_arms(
                    arms,
                    &kinds,
                    false,
                    &(0..kinds.len()).map(Signal::formal).collect::<Vec<_>>(),
                    |frame, i| {
                        frame.read(sig.inputs[i].name.as_deref().ok_or("unnamed match input")?)
                    },
                    |frame, arm| {
                        let result = frame.returned(&arm.value, sig, None)?;
                        if frame.recording && frame.checking() {
                            let guard = arm.condition().map(|e| frame.signal(e));
                            let output = frame.flow.output.as_mut().ok_or("missing arm output")?;
                            if let Some(guard) = guard {
                                output.select(&guard);
                            }
                            if arm.structural().is_some() {
                                output.select(&Signal::formal(0));
                            }
                            for (i, pattern) in arm.fields().iter().enumerate() {
                                if pattern.is_some() && !arm.tuple_names().any(|(j, _)| i == j) {
                                    output.select(&Signal::formal(if sig.inputs.len() == 1 {
                                        0
                                    } else {
                                        i
                                    }));
                                }
                            }
                        }
                        Ok(result)
                    },
                    Some(&sig.result),
                    &f.name,
                )?;
                if self.recording
                    && self.checking()
                    && !self.selecting
                    && let [kind @ Kind::Enum { .. }] = kinds.as_slice()
                {
                    Arm::check_coverage(arms, std::slice::from_ref(*kind), false)?;
                }
                results.pop().ok_or("missing match result".into())
            }
        }
    }

    pub(super) fn match_expression(
        &mut self,
        subject: &Expr,
        arms: &[Arm],
        checked: &instruction::Site<instruction::CheckedMatch>,
        expected: Option<&Kind>,
        site: Destination,
    ) -> Result<Value> {
        let activation = checked.is_activation();
        // A discarded scrutinee still owns an input edge, but no pattern
        // can constrain the representation of a wildcard-only selection.
        if !activation
            && self.module.open_document
            && arms.iter().all(|arm| matches!(arm.fields(), [None]))
            && let Some(name) = self.free_operand(subject)
        {
            self.bind(name, Value::unknown(&Kind::Dynamic), false, false)?;
        }
        let value = self.receive(subject, None, Destination::Operand)?;
        if value.kind == Kind::Dynamic && arms.iter().any(|arm| arm.binding().is_some()) {
            return Err(CheckError::new(
                "source-semantics/unsupported-match",
                "a dynamic match subject cannot supply a typed binding",
            ));
        }
        let kinds = instruction::CheckedMatch::subjects(&value.kind, activation, arms)
            .iter()
            .collect::<Vec<_>>();
        let mut exits = Vec::with_capacity(arms.len());
        let mut callback: Option<instruction::CheckedChoice> = None;
        // Track each arm before the flow join. An unbounded writer in
        // the prefix may already have saturated the enclosing summary.
        let prefix = std::mem::take(&mut self.flow);
        let selected = checked.get().filter(|_| self.selecting).map(|p| &p.result);
        let selector = self.signal(subject);
        let fields = if kinds.len() == 1 {
            vec![selector.clone()]
        } else {
            (0..kinds.len()).map(|i| selector.part(i)).collect()
        };
        let mut joined: Option<Signal> = None;
        let mut results = self.match_arms(
            arms,
            &kinds,
            activation,
            &fields,
            |_, i| {
                if kinds.len() > 1 {
                    Ok(value
                        .items()
                        .and_then(|items| items.get(i))
                        .cloned()
                        .unwrap_or_else(|| Value::unknown(kinds[i])))
                } else {
                    Ok(value.clone())
                }
            },
            |frame, arm| {
                let e = &arm.value;
                // Match the ordinary frontend's bare-decimal rule. Delay
                // fixing the magnitude until every peer has been checked.
                let result = if expected.is_none() && selected.is_none() && arm.bare_integer {
                    frame.expr(e, None, site)?
                } else {
                    frame.receive(e, selected.or(expected), site)?
                };
                if frame.recording && frame.checking() {
                    // Resolve each name while its arm still owns the lexical
                    // scope. A mutable slot's current value is not a closed target.
                    if arm.block.is_empty()
                        && let Data::Function(target) = &result.data
                        && let Some(known) = frame.lexical_callback(e, &result)
                    {
                        if let Some(choice) = &mut callback {
                            choice.targets.push(target.clone());
                            match (&mut choice.output, &known.output) {
                                (Some(joined), Some(next)) => joined.join(next),
                                _ => choice.output = None,
                            }
                        } else {
                            callback = Some(instruction::CheckedChoice {
                                targets: vec![target.clone()],
                                output: known.output.clone(),
                            });
                        }
                    }
                    let mut signal = frame.signal(e);
                    if let Some(guard) = arm.condition() {
                        signal.select(&frame.signal(guard));
                    }
                    if let Some(prior) = &mut joined {
                        prior.join(&signal);
                    } else {
                        joined = Some(signal);
                    }
                }
                frame.transfer(e, &result, "match result")?;
                exits.push(instruction::ArmExit {
                    function: match &result.data {
                        Data::Function(target) => Some(target.clone()),
                        _ => None,
                    },
                    guarded: arm.condition().is_some(),
                    result: result.kind.clone(),
                    destination: site,
                    writes: frame.flow.writes() != Bound::ZERO,
                });
                Ok(result)
            },
            selected.or(expected),
            "expression",
        )?;
        let branches = std::mem::replace(&mut self.flow, prefix);
        self.flow.sequence(branches);
        if self.selecting {
            return results.pop().ok_or("missing match result".into());
        }
        let peer = results.iter().find_map(|v| match &v.kind {
            Kind::Numeric(n) if n.unit.is_scalar() => Some(n.clone()),
            _ => None,
        });
        for (exit, v) in exits.iter_mut().zip(&mut results) {
            if v.kind == Kind::Any
                && let Some(n) = v.number()
            {
                *v = Value::numeric(n.resolve(peer.as_ref())?);
                exit.result = v.kind.clone();
            }
        }
        // A declared open row receives each selected arm's actual width.
        // The declaration never proves a fixed extent for a live source.
        let result = match expected {
            Some(k @ Kind::Matrix(_, axes))
                if axes.iter().any(|a| !matches!(a, Size::Fixed(_)))
                    && results.iter().all(|v| k.accepts(&v.kind)) =>
            {
                k.clone()
            }
            _ => aggregate::alternative_result(&results)
                .map_err(|e| e.receiver("source-semantics/incompatible-match-result-kind"))?,
        };
        let mut output = joined.unwrap_or_default();
        if activation
            || arms.len() != 1
            || arms[0].guard.is_some()
            || arms[0].structural().is_some()
        {
            output.select(&selector);
        }
        let plan = instruction::CheckedMatch {
            callback: callback
                .filter(|c| c.targets.len() == arms.len())
                .map(Arc::new),
            signal: Box::new(output),
            activation,
            subject: value.kind,
            result: result.clone(),
            destination: site,
            effectful: exits.iter().any(|exit| exit.writes),
            exits,
        };
        plan.validate(arms)?;
        if self.recording && self.checking() {
            #[cfg(test)]
            if plan.callback.is_some() && checked.get().is_none() {
                super::callback_probes::selected(checked, &plan);
            }
            let _ = checked.set(Box::new(plan));
        }
        Ok(Value::unknown(&result))
    }

    /// Symbolic checking visits every arm. A constant invocation or the
    /// test interpreter may evaluate only the first successful alternative.
    fn match_arms(
        &mut self,
        arms: &[Arm],
        kinds: &[&Kind],
        activation: bool,
        fields: &[Signal],
        actual: impl Fn(&Self, usize) -> Result<Value>,
        mut result: impl FnMut(&mut Self, &Arm) -> Result<Value>,
        unknown: Option<&Kind>,
        name: &str,
    ) -> Result<Vec<Value>> {
        let mut flow = Flow::default();
        let mut results = Vec::new();
        let mut moves = BTreeMap::new();
        let symbolic = || {
            unknown
                .map(|k| vec![Value::unknown(k)])
                .ok_or_else(|| "unresolved match selector".into())
        };
        for arm in arms {
            // A pattern hides outer names only for this guard and value.
            // Restore the bindings and the proofs that belonged to them.
            let mut scope = aggregate::BindingScope::default();
            let prior = self.facts.clone();
            let resolved;
            let mut condition = arm.guard.as_ref();
            let mut condition_source = arm.guard_source.as_ref();
            if let instruction::ArmPattern::Structural(site) = &arm.pattern {
                let [subject] = kinds else {
                    return Err(CheckError::new(
                        "source-semantics/incompatible-match-pattern",
                        "a structural pattern requires one subject",
                    ));
                };
                // A symbolic selector has no ordinal or materialized fields.
                if self.selecting {
                    return symbolic();
                }
                let syntax = site.source.as_ref().ok_or("missing structural pattern")?;
                let plan = if let Some(plan) = site.get() {
                    if !plan.belongs_to(syntax, subject) {
                        return Err(CheckError::from("inconsistent structural pattern").at(syntax));
                    }
                    plan.as_ref()
                } else {
                    resolved = crate::source_semantics::CheckedPattern::resolve(
                        self.module,
                        syntax,
                        subject,
                        activation,
                        arm.guard.as_ref(),
                        |node, kind| {
                            let expr = self.module.resolve_operand(node)?;
                            let prefix = std::mem::take(&mut self.flow);
                            self.receive(&expr, Some(kind), Destination::Argument)?;
                            let sample = std::mem::replace(&mut self.flow, prefix);
                            if sample.writes() != Bound::ZERO || !sample.actions.is_empty() {
                                return Err(CheckError::new(
                                    "source-semantics/unsupported-match",
                                    "activation patterns can only sample pure expressions",
                                )
                                .at(node));
                            }
                            self.flow.sequence(sample);
                            Ok(expr)
                        },
                    )?;
                    if self.recording && self.checking() {
                        site.get_or_init(|| Box::new(resolved)).as_ref()
                    } else {
                        &resolved
                    }
                };
                if let Some(test) = plan.condition() {
                    condition = Some(test);
                    condition_source = Some(syntax);
                }
                for (local, (name, kind)) in plan.bindings().iter().enumerate() {
                    if !Arm::can_bind(kind) {
                        return Err(
                            CheckError::from("a pattern needs a copyable payload").at(syntax)
                        );
                    }
                    scope.enter(&mut self.locals, name)?;
                    self.bind(name, Value::unknown(kind), false, false)?;
                    if let [subject] = fields {
                        let projection = plan.binding_path(local).map(|path| {
                            path.into_iter()
                                .fold(subject.clone(), |signal, index| signal.part(index))
                        });
                        *self.locals.bindings.get_mut(name).unwrap().signal =
                            projection.unwrap_or_else(|| subject.project_unknown());
                    }
                }
            } else if arm.fields().len() != kinds.len() && !matches!(arm.fields(), [None]) {
                return Err(CheckError::new(
                    "source-semantics/incompatible-match-pattern",
                    "match all inputs together in a tuple",
                ));
            }
            let binding = arm.binding();
            let mut matched = true;
            for (i, pattern) in arm.fields().iter().enumerate() {
                let Some(expr) = pattern else { continue };
                if let Some(name) = binding {
                    if !Arm::can_bind(kinds[i]) {
                        return Err("a pattern needs a copyable subject".into());
                    }
                    let value = actual(self, i)?;
                    scope.enter(&mut self.locals, name)?;
                    self.bind_input(name, value)?;
                    *self.locals.bindings.get_mut(name).unwrap().signal = fields[i].clone();
                    continue;
                }
                if let Expr::Name(name) = expr
                    && arm.parameters.get().is_some_and(|fields| {
                        fields.iter().any(|(slot, n)| *slot == i && name == n)
                    })
                {
                    if !Arm::can_bind(kinds[i]) {
                        return Err("a pattern needs a copyable subject".into());
                    }
                    continue;
                }
                if !matches!(expr, Expr::IndexLiteral(_) | Expr::Literal(..))
                    && expr.numeric_literal()?.is_none()
                {
                    return Err(CheckError::new(
                        "source-semantics/unsupported-match",
                        "expected a literal pattern or *",
                    ));
                }
                let pattern = self.receive(expr, Some(kinds[i]), Destination::Argument)?;
                if self.selecting {
                    let input = actual(self, i)?;
                    if !input.materialized() {
                        return symbolic();
                    }
                    if !aggregate::equal(&pattern, &input)? {
                        matched = false;
                        break;
                    }
                }
            }
            if !matched {
                continue;
            }
            // Read all fields before a tuple pattern can hide an input.
            let values = arm
                .tuple_names()
                .map(|(i, name)| Ok((i, name, actual(self, i)?)))
                .collect::<Result<Vec<_>>>()?;
            for (i, name, value) in values {
                scope.enter(&mut self.locals, name)?;
                self.bind(name, value, false, false)?;
                *self.locals.bindings.get_mut(name).unwrap().signal = fields[i].clone();
            }
            if let Some(guard) = condition {
                let source = condition_source.ok_or("missing guard occurrence")?;
                let operand = self
                    .expr(guard, Some(&Kind::Bool), Destination::Operand)
                    .map_err(|error| error.occurrence(source))?;
                let test = self
                    .finish_receiver(guard, operand, Some(&Kind::Bool), Destination::Operand)
                    .map_err(|e| {
                        e.receiver("source-semantics/non-boolean-operator-kind")
                            .occurrence(source)
                    })?;
                if self.selecting {
                    match test.boolean() {
                        Some(true) => {}
                        other => {
                            scope.restore(&mut self.locals);
                            self.facts = prior;
                            if other.is_none() {
                                return symbolic();
                            }
                            continue;
                        }
                    }
                }
            }
            // A later arm inherits all failed guard effects and moves,
            // but none of an exclusive arm's result evaluation.
            let prefix = self.flow.clone();
            let mut saved = self.locals.clone();
            let first_input = self.free_inputs.as_ref().map(|(_, inputs)| inputs.len());
            if let Some(guard) = condition {
                self.enter_guard(guard)?;
            }
            self.block(&arm.block, None)?;
            results.push(result(self, arm)?);
            if self.selecting {
                scope.restore(&mut self.locals);
                self.facts = prior;
                return Ok(results);
            }
            scope.restore(&mut saved);
            // A move on any successful exit makes the old place unavailable
            // to the continuation, but cannot poison an exclusive sibling.
            for (key, binding) in &self.locals.bindings {
                if let Some(cause) = &binding.moved {
                    moves.entry(key.clone()).or_insert_with(|| cause.clone());
                }
            }
            flow.join(std::mem::replace(&mut self.flow, prefix));
            // Source inputs are global declarations even when only a
            // single branch reads them. Restore all other local state.
            if let (Some(first), Some((_, inputs))) = (first_input, &self.free_inputs) {
                for key in &inputs[first..] {
                    if let Some(binding) = self.locals.bindings.get(key) {
                        saved.bindings.insert(key.clone(), binding.clone());
                    }
                }
            }
            self.locals = saved;
            self.facts = prior;
        }
        if self.selecting {
            return Err(format!(
                "{:?} (no matching arm for {name})",
                mech_core::ResidentKernelError::InvalidInput,
            )
            .into());
        }
        for (key, reason) in moves {
            if let Some(binding) = self.locals.bindings.get_mut(&key) {
                binding.moved = Some(reason);
            }
        }
        self.flow.join(flow);
        Ok(results)
    }

    pub fn lambda(
        &mut self,
        inputs: &[(String, Option<Param>)],
        body: &Expr,
        expected: Option<&Kind>,
        site: &instruction::Site<CheckedLambda>,
    ) -> Result<Value> {
        let Some(Kind::Function(slot)) = expected else {
            return Err("a lambda needs an expected function signature".into());
        };
        if slot.inputs.len() != inputs.len() {
            return Err("incorrect lambda arity".into());
        }
        let mut signature = slot.clone();
        for (param, (name, annotation)) in signature.inputs.iter_mut().zip(inputs) {
            if let Some(k) = annotation {
                *param = k.clone();
            } else {
                param.name = Some(name.clone());
                param.consume = false;
            }
            if name.starts_with('@') != matches!(param.kind, Kind::Context(_)) {
                return Err("context inputs must use @ and a context view".into());
            }
        }
        let function = Function {
            name: "<inline>".into(),
            module_inputs: Default::default(),
            signature: signature.clone(),
            outputs: Vec::new(),
            body: Body::Block(vec![Statement {
                line: self.line,
                form: Form::Evaluate(body.clone()),
                checked: site
                    .source
                    .as_ref()
                    .map(instruction::Site::at)
                    .unwrap_or_default(),
            }]),
        };
        self.inline(function, signature, site)
    }

    pub(super) fn inline(
        &mut self,
        function: Function,
        mut signature: Signature,
        site: &instruction::Site<CheckedLambda>,
    ) -> Result<Value> {
        let mut captures = self.captures.clone();
        for (name, binding) in &self.locals.bindings {
            captures.insert(
                name.clone(),
                binding.constant.then(|| binding.value.clone()),
            );
        }
        let mut inner = Frame::new(self.module, self.depth + 1);
        inner.captures = captures.clone();
        inner.active = self.active.clone();
        inner.parameters(&signature, None)?;
        inner.recording = self.recording && self.checking();
        if inner.recording {
            inner.reads = Some(Default::default());
        }
        inner.body(&function, &signature)?;
        self.specializations.extend(inner.specializations);
        let summary = inner.flow.summary(&signature)?;
        summary.check_slot_protocol()?;
        signature.writes = summary.writes.limit();
        if let Some(reads) = inner.reads {
            let Reads {
                captures: constants,
                module: module_inputs,
                ..
            } = reads.into_inner();
            // A nested literal may be the only reader. Relay its free names
            // up to the frame that owns each declaration.
            if let Some(parent) = &self.reads {
                let mut parent = parent.borrow_mut();
                for name in &constants {
                    if self.locals.bindings.contains_key(name) {
                        parent.locals.insert(name.clone());
                    } else {
                        parent.captures.insert(name.clone());
                    }
                }
            }
            site.get_or_init(|| {
                let mut body = function.clone();
                body.signature = signature.clone();
                body.module_inputs = self.module.constant_inputs(module_inputs.into_iter());
                Box::new(CheckedLambda {
                    body,
                    constants,
                    summary,
                })
            });
        }
        let inline = Inline {
            captures,
            module: self.module.name.clone(),
            signature: signature.clone(),
            body: function,
        };
        Ok(Value {
            kind: Kind::Function(signature),
            data: Data::Lambda(Arc::new(inline)),
        })
    }

    pub(super) fn check_specialization(
        &mut self,
        id: &str,
        sig: &Signature,
    ) -> Result<Option<Summary>> {
        let Some((module, name)) = id.rsplit_once('/') else {
            return Err("invalid function identity".into());
        };
        if module != self.module.name {
            // A client has only the public signature. The producer must
            // validate every borrowed parameter in its own lexical scope
            // before linking, even when this request came from a cache hit.
            self.specializations.push((id.into(), sig.clone()));
            return Ok(None);
        }
        let name = self
            .module
            .implementation_name(name)
            .ok_or("missing generic body")?;
        let function = &self.module.functions[name];
        let Some(Export::Function(declared)) = self.module.symbols.get(name) else {
            return Err("missing generic declaration".into());
        };
        let body = if self.module.is_recursive(name) {
            let symbolic = declared.signature.recursive_signature(sig)?;
            // Register the edge even if the body is still being checked. A
            // different caller can enter a mutual cycle through either member.
            if &symbolic != sig {
                self.module
                    .instances
                    .write()
                    .map_err(|_| "unavailable checked instances")?
                    .entry(name.to_owned())
                    .or_default()
                    .bind_entry(sig, &symbolic)?;
            }
            symbolic
        } else {
            sig.clone()
        };
        if let Some(active) = self.active.get(id) {
            if active != &body {
                return Err(format!("changed specialization on recursive entry to {name}").into());
            }
            return Ok(None);
        }
        let mut frame = Frame::new(self.module, self.depth + 1);
        frame.active = self.active.clone();
        frame.active.insert(id.into(), body.clone());
        frame.parameters(&body, None)?;
        let instance = frame.check_instance(function, &body)?;
        self.specializations
            .extend(instance.requests.iter().cloned());
        Ok(Some(instance.summary.clone()))
    }

    fn construct(
        &mut self,
        decl: &KindDeclaration,
        args: &[Expr],
        site: Option<&instruction::Site<CheckedCall>>,
    ) -> Result<Value> {
        let [arg] = args else {
            return Err("a constructor takes exactly one input".into());
        };
        let Kind::Nominal { repr, .. } = &decl.kind else {
            return Err("not a constructor".into());
        };
        let actual = self.expr(arg, Some(repr), Destination::Argument)?;
        let sig = Signature {
            guarantees: Vec::new(),
            inputs: vec![Param {
                temporal: Default::default(),
                name: None,
                kind: *repr.clone(),
                consume: repr.affine(),
            }],
            result: Box::new(decl.kind.clone()),
            writes: Some(0),
        };
        let fixed = sig.specialize(std::slice::from_ref(&actual.kind), &BTreeMap::new())?;
        if stores_context(&fixed.result) {
            return Err("cannot store a context inside a constructor".into());
        }
        let input = actual.kind.clone();
        let mut v = self.convert(actual, &fixed.inputs[0].kind, Destination::Argument)?;
        self.transfer(arg, &v, decl.origin())?;
        if self.recording
            && self.checking()
            && let Some(site) = site
        {
            let plan = CheckedCall {
                temporal: Default::default(),
                order: Default::default(),
                target: Dispatch::Constructor,
                collection_lift: None,
                summary: Summary::local(&fixed, false)?,
                observations: Box::default(),
                functions: vec![None],
                inputs: vec![input],
                conversions: vec![Destination::Argument],
                sizes: instruction::CallSizes::collect(&sig, &fixed, &BTreeMap::new())?,
                signature: fixed.clone(),
            };
            site.get_or_init(|| Box::new(plan));
        }
        v.kind = *fixed.result;
        Ok(v)
    }

    fn authorize(&mut self, summary: &Summary, values: &[Value], _open: bool) -> Result<()> {
        self.flow.may_fail |= summary.may_fail;
        self.flow.checks_before_return |= summary.checks_before_return;
        for (req, action) in summary.accesses() {
            let Some(Value {
                kind: Kind::Context(view),
                data: Data::Context(id),
            }) = values.get(req.input)
            else {
                return Err("missing required context".into());
            };
            let a = &req.access;
            if !view.iter().any(|clause| clause.covers(a)) {
                return Err(format!("context does not permit {}", a.path).into());
            }
            effects::check_protocol(id, action)?;
            self.flow.access(id, a.clone(), action);
            #[cfg(test)]
            if _open && let Some(tx) = self.tx.as_mut() {
                let op = match req.recovery {
                    Recovery::Observe => Operation::Read,
                    Recovery::Deferred => Operation::Write,
                    Recovery::Prepared => Operation::Consume,
                };
                tx.check(
                    id,
                    op,
                    &a.path,
                    &schema(a.payload.as_ref().ok_or("unresolved payload")?),
                    true,
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn call_with_receiver(
        &mut self,
        name: &str,
        args: &[Expr],
        layout: &instruction::CallLayout,
        site: Option<&instruction::Site<CheckedCall>>,
        receiver: Option<(Value, Option<super::catalog::Selection>)>,
        expected: Option<&Kind>,
    ) -> Result<Value> {
        #[cfg(test)]
        if let Some(site) = site {
            super::decision_probes::request_call(site);
        }
        let labels = &layout.names;
        let mut order = crate::source_semantics::ArgumentOrder::default();
        // Machines have their own declaration namespace. A same-named
        // function, parameter or catalog entry cannot shadow an FSM call.
        let machine = if let Some(pipe) = site.filter(|site| site.is_machine()) {
            let syntax = pipe.source.as_ref().ok_or("missing FSM occurrence")?;
            let (machine, signature) = self.module.machines.get(name).ok_or_else(|| {
                use mech_syntax::document::{AstNode, FsmPipeSyntax};
                let instance = FsmPipeSyntax::cast(syntax.clone()).and_then(|pipe| pipe.instance());
                crate::SourceSemanticError::unknown_machine(
                    name,
                    instance.as_ref().map_or(syntax, AstNode::syntax),
                )
            })?;
            machine.admit_call(
                syntax,
                self.enclosing_machine,
                self.depth > 0 && self.enclosing_machine.is_none(),
                self.enclosing_machine.is_some(),
            )?;
            Some(signature)
        } else {
            None
        };
        let symbol = site.and_then(instruction::Site::catalog_operator);
        let catalog_candidate = machine.is_none()
            && symbol.is_none()
            && !self.module.symbols.contains_key(name)
            && !self.locals.bindings.contains_key(name)
            && !self.captures.contains_key(name);
        let export = if catalog_candidate {
            crate::source_semantics::admit_catalog_call(
                &self.module.catalog.resolved_source_modules,
                name,
                site.and_then(|site| site.source.as_ref())
                    .unwrap_or(&self.module.source),
            )?;
            self.module.catalog_operation(name)?
        } else {
            None
        };
        if catalog_candidate && export.is_none() {
            match name {
                "enumerate" | "sequence/enumerate" => {
                    if args.len() != 1 || labels.iter().any(|s| !s.is_empty() && s != "values") {
                        return Err(CheckError::new(
                            "source-semantics/invalid-call-argument",
                            "enumerate takes one argument called values".to_owned(),
                        ));
                    }
                    let input = match receiver {
                        Some((value, _)) => value,
                        None => self.receive(&args[0], None, Destination::Operand)?,
                    };
                    return self.record_intrinsic(Dispatch::Enumerate, vec![input], site);
                }
                "fold" | "sequence/fold" => {
                    return self.sequence_fold(args, layout, site, receiver.map(|(v, _)| v));
                }
                "map/replace" => {
                    let [map, key, value] = args else {
                        return Err("map replacement takes three arguments".into());
                    };
                    if !labels.is_empty() {
                        return Err("map replacement takes positional arguments".into());
                    }
                    let source = match receiver {
                        Some((value, _)) => value,
                        None => self.receive(map, None, Destination::Operand)?,
                    };
                    let Kind::Map(k, v) = &source.kind else {
                        return Err("map replacement requires a map".into());
                    };
                    let key = self.receive(key, Some(k), Destination::Argument)?;
                    let value = self.receive(value, Some(v), Destination::Argument)?;
                    return self.record_intrinsic(
                        Dispatch::Replace,
                        vec![source, key, value],
                        site,
                    );
                }
                _ => {}
            }
        }
        if machine.is_none()
            && !labels.is_empty()
            && (self.module.symbols.contains_key(name) || export.is_none())
            && !self.locals.bindings.contains_key(name)
            && !self.captures.contains_key(name)
            && !matches!(self.module.symbols.get(name), Some(Export::Function(_)))
        {
            return Err(CheckError::new(
                "source-semantics/invalid-call-argument",
                format!("{name} has no named parameters"),
            ));
        }
        if machine.is_none()
            && symbol.is_none()
            && let Some(Export::Constructor(decl)) = self.module.symbols.get(name)
        {
            return self.construct(decl, args, site);
        }
        let operation = if catalog_candidate {
            if let Some(export) = export {
                Some(export)
            } else if let Some((_, component)) = crate::numeric_storage::Component::resolve(name) {
                return self.intrinsic(Dispatch::Component(component), args, site);
            } else {
                use mech_syntax::document::{AstNode, FunctionCallSyntax};
                let mut error = CheckError::new(
                    "source-semantics/unknown-function",
                    format!("unknown function or inaccessible constructor {name}"),
                );
                // Report an unresolved lexical name at the identifier. A
                // missing module operation without a catalog entry still
                // diagnoses the complete qualified invocation.
                if (self.module.open_document
                    || self
                        .module
                        .catalog
                        .distribution
                        .as_deref()
                        .is_some_and(|host| {
                            !host
                                .exports_for_operation(mech_core::OperationId::from_name(name))
                                .is_empty()
                        }))
                    && let Some(call) = site
                        .and_then(|s| s.source.clone())
                        .and_then(FunctionCallSyntax::cast)
                    && let Some(callee) = call.function()
                {
                    error = error.at(callee.syntax());
                }
                return Err(error);
            }
        } else {
            None
        };
        // Source functions supply declared formals. Catalog overloads first
        // need the argument kinds. In either case visit each argument once.
        let mut raw = Vec::with_capacity(args.len());
        let mut catalog = None;
        let mut ordinal_input = None;
        // The receiver was evaluated to select the operation. Only a
        // projection also supplies a complete overload and conversions.
        let selected = receiver.and_then(|(value, selection)| {
            raw.push(value);
            selection
        });
        let target = if operation.is_some() || symbol.is_some() {
            // Unconstrained logical inputs default to Bool. A declared
            // word operand still determines the existing bitwise overload.
            if let Some(catalog::CatalogOperator::Symbol(symbol)) = symbol
                && crate::source_semantics::logic_operator(symbol, false).is_some()
                && self.free_inputs.is_some()
            {
                let names = args
                    .iter()
                    .filter_map(|arg| self.free_operand(arg))
                    .collect::<Vec<_>>();
                if names.len() == args.len() {
                    for name in names {
                        if !self.locals.bindings.contains_key(name) {
                            self.bind(name, Value::unknown(&Kind::Bool), false, false)?;
                        }
                    }
                } else if names.len() == 1
                    && let [x, y] = args
                {
                    let pair = self.operand_pair(
                        [x, y],
                        true,
                        raw.pop(),
                        |frame| frame.expr(x, None, Destination::Argument),
                        |frame| frame.expr(y, None, Destination::Argument),
                    )?;
                    raw.extend(pair);
                }
            }
            // Source order already includes the piped argument or receiver.
            // The declaration relates the two inputs in either formal order.
            if self.free_inputs.is_some()
                && let [x, y] = args
                && let Some(op) = &operation
                && crate::source_semantics::infers_peer_input(op.binding.name())
            {
                let pair = self.operand_pair(
                    [x, y],
                    true,
                    raw.pop(),
                    |frame| frame.expr(x, x.ordinal_range().as_ref(), Destination::Argument),
                    |frame| frame.expr(y, y.ordinal_range().as_ref(), Destination::Argument),
                )?;
                if pair.iter().any(|value| value.kind == Kind::Dynamic) {
                    return Err(CheckError::new(
                        "source-semantics/unsupported-dynamic-conversion",
                        "a dynamic argument cannot supply a concrete operand kind",
                    ));
                }
                raw.extend(pair);
            }
            // Resolve the sort direction before checking a bare tag, and
            // the criterion element before checking an empty key row. The
            // formal position can differ from the written position.
            let sort_hint = if let Some(op) = &operation
                && args.len() == 2
                && matches!(
                    op.declaration.template,
                    Some(
                        mech_core::SourceSchemeTemplate::TableSortIndices
                            | mech_core::SourceSchemeTemplate::SequenceSortIndices
                    )
                ) {
                let (order, _) = crate::source_semantics::ArgumentOrder::catalog(
                    op.binding.name(),
                    &op.declaration,
                    labels,
                )
                .map_err(|(code, message)| CheckError::new(code, message))?;
                let anchor = crate::SourceSemanticAnchor::for_node(
                    site.and_then(|s| s.source.as_ref())
                        .unwrap_or(&self.module.source),
                );
                let contexts = crate::source_semantics::declared_call_argument_contexts(
                    &op.declaration,
                    args.len(),
                    anchor,
                );
                Some((order, contexts))
            } else {
                None
            };
            for (i, arg) in args.iter().enumerate().skip(raw.len()) {
                let hint = if let Some((order, contexts)) = &sort_hint
                    && let Some(schema) = &contexts[order.parameter(i)]
                {
                    Some(catalog::input_kind(schema, true)?)
                } else if matches!(symbol, Some(catalog::CatalogOperator::Transpose)) {
                    // Transposition changes the axes. It is not an ordinal
                    // receiver and cannot select unsigned range elements.
                    None
                } else {
                    arg.ordinal_range()
                };
                raw.push(self.expr(arg, hint.as_ref(), Destination::Argument)?);
            }
            // Symbolic operators cannot be shadowed by call aliases. Choose
            // the catalog operation after checking both operands in order.
            let map_membership = match (symbol, raw.as_slice()) {
                (Some(operator), [_, rhs]) => operator.map_membership(&rhs.kind),
                _ => None,
            };
            let op = if let Some(operator) = symbol {
                if let [left, right] = raw.as_mut_slice()
                    && let Some(test) = operator.membership(&right.kind)
                {
                    // A bare integer may take the interval's storage kind,
                    // never its refinement. A value outside the storage
                    // domain is a nonmember, not a failing narrowing cast.
                    if let Some(number) = left.number()
                        && number.is_open()
                    {
                        let hint = test.literal_context(number);
                        *left = Value::numeric(number.resolve(hint.as_ref())?);
                    }
                    return self.record_intrinsic(
                        Dispatch::IntervalMembership(Box::new(test)),
                        raw,
                        site,
                    );
                }
                let word = Kind::Numeric(NumericKind::scalar(Repr::U64));
                if let catalog::CatalogOperator::Symbol(symbol) = operator
                    && crate::source_semantics::logic_operator(symbol, true).is_some()
                    && raw.len() == 2
                    && raw.iter().any(|v| v.kind == word)
                {
                    for v in &mut raw {
                        if v.kind == Kind::Any {
                            *v = self.convert(v.clone(), &word, Destination::Operand)?;
                        }
                    }
                }
                let target = if map_membership.is_some() {
                    "map/contains-key"
                } else {
                    super::catalog::operator_name(operator, raw.iter().map(Value::kind))
                };
                self.module
                    .declared_operation(catalog::CatalogBinding::operator(
                        target,
                        self.module.catalog.distribution.as_deref(),
                    )?)?
            } else {
                operation.expect("catalog operation")
            };
            if op.binding.name() == "sequence/length"
                && labels.is_empty()
                && let [value] = raw.as_slice()
                && (matches!(value.kind, Kind::Set(_) | Kind::ExactSet(..))
                    || (matches!(value.kind, Kind::Matrix(..))
                        && selected.is_none()
                        && super::catalog::argument(value).is_err()))
            {
                return self.record_intrinsic(Dispatch::Length, raw, site);
            }
            // Catalog overloads see arguments in parameter order. Keep the
            // evaluated values in source order for conversions and failures.
            let map_layout = instruction::CallLayout {
                first: 1,
                ..Default::default()
            };
            let layout = if map_membership.is_some() {
                &map_layout
            } else {
                layout
            };
            let (signature, mut checked, selected_order, ordinal) = self
                .module
                .select_catalog_call(
                    op,
                    &raw,
                    selected,
                    expected,
                    site.and_then(|site| site.source.as_ref()),
                    layout,
                    |index| args[index].constant(self),
                    |index| self.integer_grid(&args[index]),
                )
                .map_err(|error| error.operator(symbol))?;
            if map_membership == Some(catalog::MapMembership::Absent) {
                let op = catalog::CatalogBinding::operator(
                    "logic/not",
                    self.module.catalog.distribution.as_deref(),
                )?;
                let (_, negation) = self.module.select_call(
                    op,
                    &[Value::unknown(&signature.result)],
                    None,
                    site.and_then(|site| site.source.as_ref()),
                )?;
                Arc::make_mut(&mut checked).negation = Some(negation);
            }
            order = selected_order;
            ordinal_input = ordinal;
            catalog = Some(checked);
            Value::unknown(&Kind::Function(signature))
        } else {
            let target = match machine {
                Some(sig) => Value::unknown(&Kind::Function(sig.clone())),
                None => self.read(name)?,
            };
            let Kind::Function(signature) = &target.kind else {
                return Err(format!("{name} is not callable").into());
            };
            if machine.is_some() || !labels.is_empty() {
                use crate::source_semantics::ArgumentOrder;
                let params = signature.inputs.iter().map(parameter_label);
                order = if machine.is_some() {
                    ArgumentOrder::machine(name, params, labels)
                } else {
                    ArgumentOrder::resolve(name, params, labels)
                }
                .map_err(|(code, message)| CheckError::new(code, message))?;
            } else if signature.inputs.len() != args.len() {
                return Err(format!("incorrect arity for {name}").into());
            }
            order.evaluate_first(args.len(), layout.first);
            for (i, arg) in args.iter().enumerate().skip(raw.len()) {
                let param = &signature.inputs[order.parameter(i)];
                raw.push(self.expr(arg, Some(&param.kind), Destination::Argument)?);
            }
            target
        };
        let Kind::Function(signature) = &target.kind else {
            unreachable!("validated callable")
        };
        let mut kinds = vec![];
        let mut sizes = BTreeMap::new();
        for (i, v) in raw.iter().enumerate() {
            let p = &signature.inputs[order.parameter(i)];
            if let Some(n) = v.number().and_then(Number::as_u64)
                && let Some(key) = &p.name
            {
                sizes.insert(key.clone(), n);
            }
            let k = if v.kind == Kind::Any && p.kind.has_parameters() {
                v.clone().fixed()?.kind
            } else {
                v.kind.clone()
            };
            kinds.push(k);
        }
        let kinds = order.bind(kinds);
        let closed =
            if machine.is_some() || catalog.is_some() || self.locals.bindings.contains_key(name) {
                None
            } else {
                match self.module.symbols.get(name) {
                    Some(Export::Function(f)) => Some(f),
                    _ => None,
                }
            };
        // Catalog selection already resolved each conversion and output.
        // Re-inferring axes from the Platform spelling of [T] would compare
        // its absent axis list with the catalog's two independent open axes.
        // The argument stores below still check the actual producer shapes.
        let specialized = if catalog.is_some() {
            signature.clone()
        } else {
            // A tuple parameter cannot consume a whole matrix or set.
            // Infer its field variables from one cell, retaining the actual
            // collection kinds for the lift decision and verification.
            let mut evidence = std::borrow::Cow::Borrowed(kinds.as_slice());
            if closed.is_some() {
                for (i, (p, actual)) in signature.inputs.iter().zip(&kinds).enumerate() {
                    if matches!(p.kind, Kind::Tuple(_))
                        && p.kind.has_parameters()
                        && let Some(cell @ Kind::Tuple(_)) = CheckedCall::lift_element(actual)
                    {
                        evidence.to_mut()[i] = cell.clone();
                    }
                }
            }
            signature.specialize(&evidence, &sizes).map_err(|message| {
                let code = if machine.is_some() {
                    "source-semantics/incompatible-fsm-argument"
                } else {
                    "source-semantics/incompatible-function-argument"
                };
                CheckError::new(code, message)
            })?
        };
        if stores_context(&specialized.result)
            || signature
                .inputs
                .iter()
                .zip(&specialized.inputs)
                .any(|(formal, actual)| {
                    stores_context(&actual.kind) && !matches!(formal.kind, Kind::Context(_))
                })
        {
            return Err(
                "a context requires an explicit context parameter and cannot escape a call".into(),
            );
        }
        let collection_lift = if closed.is_some() {
            CheckedCall::lifted_result(&specialized, &kinds)?
        } else {
            None
        };
        #[cfg(test)]
        let mut lifted_source = None;
        let obligations = CallSizes::collect(signature, &specialized, &sizes)?;
        let positions = (!obligations.intervals.is_empty())
            .then(|| order.bind(args.iter().collect::<Vec<_>>()));
        let mut conversions = Vec::with_capacity(args.len());
        let mut values = Vec::with_capacity(args.len());
        let argument_error = |index, error: CheckError| match site {
            Some(call) => call.argument_error(index, error),
            None => error,
        };
        let mut failures = Vec::new();
        for (index, (v, expr)) in raw.into_iter().zip(args).enumerate() {
            let position = order.parameter(index);
            let v = if collection_lift
                .as_ref()
                .is_some_and(|(i, _)| *i == position)
            {
                let cell = CheckedCall::lift_element(&v.kind).ok_or("missing lifted collection")?;
                let item = Value::unknown(cell);
                #[cfg(test)]
                if !self.checking() {
                    lifted_source = Some(v);
                }
                item
            } else {
                v
            };
            let destination = if let Some(interval) = obligations.interval(position) {
                if !self.facts.admits_interval(
                    expr,
                    &v.kind,
                    interval,
                    positions.as_deref().unwrap_or_default(),
                ) {
                    failures.push(argument_error(index, CheckError::new("source-semantics/incompatible-function-argument", format!("argument {} of {name}: unproved interval for this size witness. Use a checked binding before the call", index + 1))));
                    continue;
                }
                &interval.storage
            } else {
                &specialized.inputs[position].kind
            };
            let site = if ordinal_input == Some(index) {
                // Only this occurrence has an integral-lane proof. Keep
                // the same checked conversion as a matrix selector.
                Destination::Operand
            } else {
                self.facts.argument_site(expr, &v.kind, destination)
            };
            let exact = matches!((&v.kind, destination), (Kind::Numeric(from), Kind::Numeric(to))
                if (from.unit != to.unit || to.interval.is_some())
                && (to.repr.is_integer() || to.repr == Repr::R64)
                && v.number().is_some_and(Number::is_known)
                && expr.constant(self));
            // The expressions have all been visited and specialization is
            // fixed. Independent receiver failures can be reported together
            // without evaluating an argument again or entering the callee.
            let value = match self.convert_from(v, destination, site, Some(expr)) {
                Ok(value) => value,
                Err(why) => {
                    let why = if machine.is_some() {
                        why.receiver("source-semantics/incompatible-fsm-argument")
                    } else {
                        why
                    };
                    let reason = argument_error(index, expr.diagnostic(why))
                        .context(format_args!("argument {} of {name}", index + 1));
                    if !self.checking() {
                        return Err(reason);
                    }
                    failures.push(reason);
                    continue;
                }
            };
            // A closed magnitude just passed the actual argument checks,
            // including lossless representation and exact scaling. A named
            // edge no longer carries that magnitude. As for a guard proof,
            // keep the checked store without requiring a second proof.
            conversions.push(if exact { Destination::Assignment } else { site });
            #[cfg(test)]
            if let (Kind::Context(view), Data::Context(id), Some(tx)) =
                (&value.kind, &value.data, self.tx.as_mut())
            {
                for a in view {
                    let op = match a.operation.as_str() {
                        ":write" => Operation::Write,
                        ":read" => Operation::Read,
                        ":consume" => Operation::Consume,
                        _ => return Err("unsupported provider protocol".into()),
                    };
                    tx.check(
                        id,
                        op,
                        &a.path,
                        &schema(a.payload.as_ref().ok_or("unresolved context path schema")?),
                        false,
                    )?;
                }
            }
            values.push(value);
        }
        if !failures.is_empty() {
            return Err(CheckError::combined(failures));
        }
        // Size binders are independent of kind and unit parameters. A
        // concrete width changes the body even for a fixed element type.
        let specialization = if self.checking()
            && let Some(declared) = closed
            && (target.kind.has_parameters() || signature != &specialized)
        {
            self.check_specialization(&declared.origin, &specialized)?
        } else {
            None
        };
        let summary = if machine.is_some() || catalog.is_some() {
            Summary::local(&specialized, true)?
        } else if let Some(f) = closed {
            if self.module.functions.contains_key(name) {
                self.flow.calls.insert(name.into());
            }
            match specialization {
                Some(actual) => actual,
                // An imported generic advertises the open contract. Rebind
                // its ports and ownership to this particular substitution.
                None if target.kind.has_parameters() => {
                    let mut summary = Summary::open(&specialized)?;
                    summary.output = f.summary.output.clone();
                    summary
                }
                None => f.summary.clone(),
            }
        } else {
            Summary::open(&specialized)?
        };
        if collection_lift.is_some() {
            CheckedCall::check_lift_effects(&summary)?;
        }
        let mut temporal = Vec::new();
        if self.checking() && self.recording && !self.module.solving {
            for (i, arg) in args.iter().enumerate() {
                let param = &specialized.inputs[order.parameter(i)];
                if param.temporal.unrestricted() {
                    continue;
                }
                let actual = self.actual_signal(&self.signal(arg));
                if let Err(error) =
                    actual.check(&param.temporal, param.name.as_deref().unwrap_or(name))
                {
                    return Err(if let Some(site) = site {
                        site.argument_error(i, error)
                    } else {
                        error
                    });
                }
                self.flow
                    .fresh_inputs
                    .extend(param.temporal.fresh_inputs().iter().cloned());
                temporal.push(temporal::Decision::new(
                    site.and_then(|s| s.source.as_ref()),
                    Some(i),
                    actual,
                ));
            }
        }
        // All argument expressions have run. An earlier affine argument
        // still observes its owner at entry, unlike a computed scalar.
        // A nested call may have consumed that owner in the meantime.
        let mut owners = BTreeMap::new();
        for (i, (arg, v)) in args.iter().zip(&values).enumerate() {
            let consumes = summary.consumes(order.parameter(i));
            if v.kind.affine()
                && let Some(root) = arg.place_root()
            {
                self.ensure_live_place(arg)?;
                if let Some(consumed) = owners.insert(root, consumes)
                    && (consumed || consumes)
                {
                    return Err(format!("conflicting uses of owner {root} in {name}").into());
                }
            }
        }
        let values = order.bind(values);
        self.authorize(&summary, &values, closed.is_none())?;
        self.flow.add_write(
            summary.writes,
            "call",
            name,
            self.line,
            site.and_then(|s| s.source.as_ref()),
        );
        // Preserve the caller's binding as well as the provider identity.
        // Two views of the same provider may authorize different paths.
        let mut observations = Vec::new();
        for req in summary.observations() {
            let alias = args
                .iter()
                .enumerate()
                .find_map(|(i, arg)| match arg {
                    Expr::Name(name) if order.parameter(i) == req.input => Some(name),
                    _ => None,
                })
                .ok_or("a read requires a named context input")?;
            let key = format!("{alias}/{}", req.access.path);
            self.flow.observe(&key);
            observations.push(key);
        }
        // All argument observations and failing checks precede any transfer.
        for (i, arg) in args.iter().enumerate() {
            let index = order.parameter(i);
            let v = &values[index];
            if summary.consumes(index) {
                self.transfer(arg, v, name)?;
            }
        }

        let result_kind = obligations.returns.storage(&specialized.result).clone();
        if self.recording
            && self.checking()
            && let Some(record) = site
        {
            let sizes = obligations;
            self.flow.may_fail |= !sizes.inputs.is_empty() || !sizes.returns.is_empty();
            let origin = |value: &Value| match &value.data {
                Data::Function(key) => Some(key.clone()),
                _ => None,
            };
            let checked = CheckedCall {
                temporal:temporal.into_boxed_slice(),
                collection_lift: collection_lift.clone(),
                target: match &catalog {
                    Some(operation) => Dispatch::Catalog(Arc::clone(operation)),
                    None if machine.is_some() => Dispatch::Machine,
                    // A current slot value can be known after an assignment.
                    // Its selector and guard still belong to this invocation.
                    None => closed.map_or_else(
                        || Dispatch::Slot(Box::new(signature.clone())),
                        |f| Dispatch::Linked(f.origin.clone()),
                    ),
                },
                summary: summary.clone(),
                observations: observations.into_boxed_slice(),
                functions: order.bind(args.iter().enumerate().map(|(i,arg)| {
                    if matches!(arg,Expr::Name(key) if self.locals.bindings.get(key).is_some_and(|b|b.mutable)){
                        None
                    } else {
                        origin(&values[order.parameter(i)])
                    }
                }).collect()),
                conversions: order.bind(conversions),
                order,
                sizes,
                signature: specialized.clone(),
                inputs: kinds,
            };
            if let Err(attempt) = record.set(Box::new(checked))
                && record.get() != Some(&attempt)
            {
                return Err("conflicting monomorphic call specializations".into());
            }
            #[cfg(test)]
            if !self.module.solving {
                super::decision_probes::called(record, super::decision_probes::Phase::Check);
            }
        }
        if let Some(call) = catalog {
            let mut result = Value::unknown(&result_kind);
            // These facts do not select a signature. In particular a keys
            // projection has the catalog's ordered row kind up to the store.
            match (call.binding.name(), values.as_slice()) {
                (op @ ("map/keys" | "map/values"), [v]) if v.materialized() => {
                    if let Some(items) = v.items() {
                        let (keys, values) = items.split_at(items.len() / 2);
                        result.data =
                            Data::Items(if op == "map/keys" { keys } else { values }.to_vec());
                    }
                }
                ("sequence/length", [v]) if v.items().is_some() => {
                    result = Self::known_length(v)?;
                }
                (op @ ("set/not-equals" | "set/proper-subset"), [a, b]) => {
                    result = self.set_relation(op, a, b)?;
                }
                _ => {}
            }
            return Ok(result);
        }
        if let Some((_i, result)) = collection_lift {
            #[cfg(test)]
            if let Some(source) = lifted_source {
                let mut lanes = Vec::new();
                let mut captures = values;
                for item in source.items().ok_or("missing lifted collection elements")? {
                    captures[_i] = self.convert(
                        item.clone(),
                        &specialized.inputs[_i].kind,
                        Destination::Argument,
                    )?;
                    lanes.push(self.enter_call(
                        name,
                        &target,
                        &specialized,
                        &result_kind,
                        &captures,
                    )?);
                }
                let data = match result.as_ref() {
                    Kind::Set(key) => aggregate::set_data(lanes, key)?,
                    _ => Data::Items(lanes),
                };
                return Ok(Value {
                    kind: *result,
                    data,
                });
            }
            return Ok(Value::unknown(&result));
        }
        if self.checking()
            && (closed.is_none()
                || self.depth != 0
                || !summary.requires.is_empty()
                || summary.writes != Bound::ZERO
                || values.iter().any(|v| !v.materialized()))
        {
            return Ok(Value::unknown(&result_kind));
        }
        self.enter_call(name, &target, &specialized, &result_kind, &values)
    }

    fn enter_call(
        &mut self,
        name: &str,
        target: &Value,
        specialized: &Signature,
        result_kind: &Kind,
        values: &[Value],
    ) -> Result<Value> {
        #[cfg(test)]
        if let Some(env) = self.environment {
            env.charge(1)?;
        }
        if self.depth >= 32 {
            return Err("call depth exceeds this turn's execution budget".into());
        }
        let (module, body) = match &target.data {
            #[cfg(test)]
            Data::Host(foreign) => return self.foreign(foreign, values, specialized),
            Data::Function(target) => {
                let id = &target.origin;
                let (module, key) = id.rsplit_once('/').ok_or("invalid callable origin")?;
                let Some(module) = self.defining_module(module) else {
                    return Ok(Value::unknown(result_kind));
                };
                let name = module
                    .implementation_name(key)
                    .ok_or_else(|| format!("missing implementation {id}"))?;
                (module, &module.functions[name])
            }
            Data::Lambda(inline) => {
                let home = self
                    .defining_module(&inline.module)
                    .ok_or("unlinked inline function")?;
                (home, &inline.body)
            }
            _ => return Err(format!("unresolved target {name}").into()),
        };
        // Names on the public slot need not be those of the implementation.
        let implementation = if let Data::Lambda(inline) = &target.data {
            inline.signature.clone()
        } else if let Some(Export::Function(f)) = module.symbols.get(&body.name) {
            let mut given = BTreeMap::new();
            for (p, v) in f.signature.inputs.iter().zip(values) {
                if let (Some(name), Some(n)) = (&p.name, v.number().and_then(Number::as_u64)) {
                    given.insert(name.clone(), n);
                }
            }
            f.signature.specialize(
                &values.iter().map(|v| v.kind.clone()).collect::<Vec<_>>(),
                &given,
            )?
        } else {
            specialized.clone()
        };
        let mut frame = Frame::new(module, self.depth + 1);
        // Every arm has already been checked with symbolic parameters.
        // Constant evaluation, like execution, checks only the selected path.
        frame.selecting = true;
        #[cfg(test)]
        {
            frame.program = self.program;
            frame.optimized = self.optimized;
            frame.environment = self.environment;
            if let Some(tx) = self.tx.as_mut() {
                frame.tx = Some(&mut **tx);
            }
        }
        if let Data::Lambda(inline) = &target.data {
            frame.captures = inline.captures.clone();
        }
        frame.parameters(&implementation, Some(values))?;
        // The template carries no per-occurrence resolution. In particular
        // the identity of a projected length belongs to its specialization.
        let checked = if matches!(&target.data, Data::Function(_)) {
            module.instance(&body.name, &implementation)?
        } else {
            None
        };
        let selected = checked.as_deref().map_or(body, |instance| &instance.body);
        let result = frame.body(selected, &implementation)?;
        let expected = specialized.result_for(&result.size_evidence(&specialized.result))?;
        self.convert(result, &expected, Destination::Return)
    }

    fn sequence_fold(
        &mut self,
        args: &[Expr],
        layout: &instruction::CallLayout,
        site: Option<&instruction::Site<CheckedCall>>,
        receiver: Option<Value>,
    ) -> Result<Value> {
        use crate::source_semantics::{ArgumentOrder, FOLD_PARAMETERS};
        if args.len() != 3 {
            return Err("fold requires values, seed and step".into());
        }
        let mut order = if layout.names.is_empty() {
            ArgumentOrder::default()
        } else {
            ArgumentOrder::resolve(
                "sequence/fold",
                FOLD_PARAMETERS.into_iter().map(Some),
                &layout.names,
            )
            .map_err(|(code, msg)| CheckError::new(code, msg))?
        };
        order.evaluate_first(args.len(), layout.first);
        let [_, _, step] = order
            .bind(args.iter().collect())
            .try_into()
            .map_err(|_: Vec<&Expr>| "expected three fold arguments")?;
        let Expr::Name(name) = step else {
            return Err("fold needs a named step".into());
        };
        let function = self.read(name)?;
        let Kind::Function(sig) = &function.kind else {
            return Err("fold step must be callable".into());
        };
        let callback = CheckedCall::fold_step(sig)?;
        let acc = &callback.inputs[0];
        let item = &callback.inputs[1];
        let expected = Kind::Matrix(Box::new(item.clone()), Vec::new());
        let mut receiver = receiver;
        let values = order.evaluate(args, |i, expr| -> Result<Value> {
            match i {
                0 => match receiver.take() {
                    Some(v) => Ok(v),
                    None => self.receive(expr, Some(&expected), Destination::Argument),
                },
                1 => self.receive(expr, Some(acc), Destination::Argument),
                _ => Ok(function.clone()),
            }
        })?;
        if !matches!(&values[0].kind, Kind::Matrix(cell, _) if cell.as_ref() == item) {
            return Err(CheckError::new(
                "source-semantics/incompatible-fold-items",
                "sequence elements do not satisfy the fold step's item kind",
            ));
        }
        if &values[1].kind != acc {
            return Err(CheckError::new(
                "source-semantics/incompatible-fold-seed",
                "fold seed must satisfy the accumulator kind",
            ));
        }
        self.flow.may_fail |= callback.summary.may_fail;
        self.flow.checks_before_return |= callback.summary.checks_before_return;
        let result = Value::unknown(acc);
        if self.recording
            && self.checking()
            && let Some(record) = site
        {
            let kinds = values.iter().map(|v| v.kind.clone()).collect::<Vec<_>>();
            let signature = Signature {
                guarantees: Vec::new(),
                inputs: FOLD_PARAMETERS
                    .into_iter()
                    .zip(&kinds)
                    .map(|(name, kind)| Param {
                        temporal: Default::default(),
                        name: Some(name.into()),
                        kind: kind.clone(),
                        consume: false,
                    })
                    .collect(),
                result: Box::new(acc.clone()),
                writes: Some(0),
            };
            let selected = match &function.data {
                Data::Function(key)
                    if !self.locals.bindings.get(name).is_some_and(|b| b.mutable) =>
                {
                    Some(key.clone())
                }
                _ => None,
            };
            let call = CheckedCall {
                temporal: Default::default(),
                order,
                target: Dispatch::Fold(Box::new(callback)),
                collection_lift: None,
                functions: vec![None, None, selected],
                summary: Summary::open(&signature)?,
                observations: Box::default(),
                signature,
                sizes: Default::default(),
                inputs: kinds,
                conversions: vec![Destination::Argument; 3],
            };
            if let Err(attempt) = record.set(Box::new(call))
                && record.get() != Some(&attempt)
            {
                return Err("conflicting fold specializations".into());
            }
        }
        Ok(result)
    }

    pub(super) fn intrinsic(
        &mut self,
        target: Dispatch,
        args: &[Expr],
        site: Option<&instruction::Site<CheckedCall>>,
    ) -> Result<Value> {
        // Projections and explicit applications select the same operation.
        // Capture input kinds before consuming the values for constant evidence.
        let values = args
            .iter()
            .map(|x| self.receive(x, None, Destination::Operand))
            .collect::<Result<Vec<_>>>()?;
        self.record_intrinsic(target, values, site)
    }

    fn record_intrinsic(
        &mut self,
        target: Dispatch,
        values: Vec<Value>,
        site: Option<&instruction::Site<CheckedCall>>,
    ) -> Result<Value> {
        let inputs = values.iter().map(|v| v.kind.clone()).collect::<Vec<_>>();
        let result = match target {
            Dispatch::Length => Self::known_length(&values[0])?,
            Dispatch::Enumerate | Dispatch::Replace => {
                Value::unknown(&target.collection_result(&inputs)?)
            }
            Dispatch::IntervalMembership(_) => Value::unknown(&Kind::Bool),
            Dispatch::Component(op) => {
                let [value] = values.as_slice() else {
                    return Err(format!("{} requires one numeric value", op.operation()).into());
                };
                if !matches!(value.kind, Kind::Numeric(_)) {
                    return Err(format!("{} requires a numeric value", op.operation()).into());
                }
                Value::numeric(op.apply(value.number().ok_or("expected a numeric value")?)?)
            }
            _ => return Err("missing resolved intrinsic".into()),
        };
        if self.recording
            && self.checking()
            && let Some(record) = site
        {
            let signature = Signature {
                guarantees: Vec::new(),
                inputs: inputs
                    .iter()
                    .cloned()
                    .map(|kind| Param {
                        temporal: Default::default(),
                        name: matches!(target, Dispatch::Enumerate).then(|| "values".into()),
                        kind,
                        consume: false,
                    })
                    .collect(),
                result: Box::new(result.kind.clone()),
                writes: Some(0),
            };
            let call = CheckedCall {
                temporal: Default::default(),
                order: Default::default(),
                target,
                collection_lift: None,
                functions: vec![None; values.len()],
                summary: Summary::local(&signature, false)?,
                observations: Box::default(),
                signature,
                sizes: Default::default(),
                inputs,
                conversions: vec![Destination::Operand; values.len()],
            };
            if let Err(attempt) = record.set(Box::new(call))
                && record.get() != Some(&attempt)
            {
                return Err("conflicting intrinsic specializations".into());
            }
        }
        Ok(result)
    }

    fn known_length(value: &Value) -> Result<Value> {
        let k = NumericKind::scalar(Repr::U64);
        match value.items() {
            Some(xs) => Ok(Value::numeric(
                Number::literal(&xs.len().to_string(), None)?.convert(&k, Destination::Return)?,
            )),
            None => Ok(Value::numeric(Number::unknown(k))),
        }
    }
}

impl Value {
    /// Only inspect the kinds of observable components for result inference.
    /// An empty option carries the declared kind for storage, but its payload
    /// cannot supply an axis. The wildcard is local to evidence collection and
    /// is never used for conversion, storage, access or ownership.
    fn size_evidence(&self, destination: &Kind) -> std::borrow::Cow<'_, Kind> {
        use std::borrow::Cow;
        match (destination, &self.kind, &self.data) {
            (Kind::Option(_), Kind::Option(_), Data::Items(items)) if items.is_empty() => {
                Cow::Borrowed(&Kind::Any)
            }
            (Kind::Option(payload), Kind::Option(_), Data::Items(items)) if items.len() == 1 => {
                Cow::Owned(Kind::Option(Box::new(
                    items[0].size_evidence(payload).into_owned(),
                )))
            }
            (Kind::Option(_), Kind::Option(_), _) => Cow::Borrowed(&self.kind),
            // Lifting a plain row provides exactly its actual dimensions.
            (Kind::Option(payload), _, _) => Cow::Owned(Kind::Option(Box::new(
                self.size_evidence(payload).into_owned(),
            ))),
            (Kind::Tuple(fields), Kind::Tuple(_), Data::Items(items))
                if fields.len() == items.len() =>
            {
                Cow::Owned(Kind::Tuple(
                    items
                        .iter()
                        .zip(fields)
                        .map(|(v, k)| v.size_evidence(k).into_owned())
                        .collect(),
                ))
            }
            _ => Cow::Borrowed(&self.kind),
        }
    }
}
