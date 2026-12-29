//! Scalar specialization in the retained graph. A literal has no storage
//! until its receiving boundary is known. A stored value always has an edge,
//! even if its initializer is a constant.
use super::*;
use crate::draft16::Number;

type Result<T> = std::result::Result<T, SourceSemanticError>;

#[derive(Clone)]
pub(super) struct Scalar {
    pub(super) number: Number,
    edge: Option<PendingValue>,
    // A nominal wrapper has the same storage width but remains distinct
    // through specialization. No operation may inspect its numeric payload.
    nominal: Option<Box<Kind>>,
}

impl Scalar {
    pub(super) fn stored(edge: PendingValue, kind: &NumericKind) -> Self {
        Self {
            number: Number::unknown(kind.clone()),
            edge: Some(edge),
            nominal: None,
        }
    }

    fn binding(value: &Operand<'_>) -> Option<Self> {
        let Operand::Value(edge, kind, known) = value else {
            return None;
        };
        let mut scalar = Self::declared(*edge, kind)?;
        if let Some(number) = *known {
            scalar.number = number.clone();
        }
        Some(scalar)
    }

    fn representation(kind: &Kind) -> Option<&NumericKind> {
        let storage = match kind {
            Kind::Nominal { repr, .. } => repr.as_ref(),
            _ => kind,
        };
        if let Kind::Numeric(k) = storage {
            Some(k)
        } else {
            None
        }
    }

    pub(super) fn declared(edge: PendingValue, kind: &Kind) -> Option<Self> {
        let mut scalar = Self::stored(edge, Self::representation(kind)?);
        if matches!(kind, Kind::Nominal { .. }) {
            scalar.nominal = Some(Box::new(kind.clone()));
        }
        Some(scalar)
    }

    pub(super) fn edge(&self) -> PendingValue {
        self.edge.expect("converted scalar has an artifact edge")
    }
}

/// Lexical arguments and the data edges supplying their read obligations.
/// Authority never becomes a resident value.
#[derive(Clone, Copy)]
struct CallInputs<'a> {
    values: &'a [Operand<'a>],
    reads: &'a [(&'a crate::draft16::Requirement, PendingValue)],
}

pub(super) struct Scalars<'g> {
    pub(super) depth: usize,
    pub(super) scope: &'g Scope<'g>,
    pub(super) builder: &'g mut SemanticBuilder,
    pub(super) program: &'g crate::draft16::Verified<'g>,
    pub(super) syntax: &'g SyntaxNode,
    pub(super) emission: &'g mut Emission,
}

impl<'g> Scalars<'g> {
    pub(super) fn error(&self, reason: impl Into<String>) -> SourceSemanticError {
        SourceSemanticError {
            code: "source-semantics/unsupported-checked-call",
            message: reason.into(),
            anchor: SourceSemanticAnchor::for_node(self.syntax),
        }
    }

    pub(super) fn numeric<'a>(&self, kind: &'a Kind) -> Result<&'a NumericKind> {
        match kind {
            Kind::Numeric(k) => Ok(k),
            _ => Err(self.error("expected a numeric scalar kind")),
        }
    }

    fn constant(&mut self, n: &Number) -> Result<PendingValue> {
        self.builder.numeric_constant(n, self.syntax)
    }

    pub(super) fn representation<'k>(&self, kind: &'k Kind) -> Result<&'k NumericKind> {
        Scalar::representation(kind).ok_or_else(|| self.error("expected a numeric scalar kind"))
    }

    pub(super) fn convert_kind(
        &mut self,
        module: &Module,
        mut value: Scalar,
        target: &Kind,
        site: Destination,
    ) -> Result<Scalar> {
        if value.nominal.is_some() || matches!(target, Kind::Nominal { .. }) {
            let source = value.nominal.as_deref().unwrap_or(&Kind::Any);
            module
                .nominal_boundary(source, target, site, value.number.is_open())
                .map_err(|e| self.error(e))?;
            if value.nominal.is_some()
                && matches!(target, Kind::Nominal { .. })
                && !target.accepts(source)
            {
                return Err(self.error("nominal identity mismatch"));
            }
            value.nominal = None;
        }
        let mut result = self.convert(value, self.representation(target)?, site)?;
        if matches!(target, Kind::Nominal { .. }) {
            result.nominal = Some(Box::new(target.clone()));
        }
        Ok(result)
    }

    pub(super) fn convert(
        &mut self,
        value: Scalar,
        target: &NumericKind,
        site: Destination,
    ) -> Result<Scalar> {
        if value.nominal.is_some() {
            return Err(self.error("a nominal value requires an explicit representation boundary"));
        }
        let converted = value
            .number
            .convert(target, site)
            .map_err(|e| self.error(e))?;
        let Some(edge) = value.edge else {
            let edge = self.constant(&converted)?;
            return Ok(Scalar::stored(edge, target));
        };
        let src = value
            .number
            .kind()
            .ok_or_else(|| self.error("untyped scalar edge"))?;
        let edge = self
            .builder
            .numeric_conversion(edge, src, target, self.syntax)?;
        Ok(Scalar::stored(edge, target))
    }

    /// A binding, result, or parameter consumes its checked destination. The
    /// shape of the expression only determines which graph nodes to emit.
    pub(super) fn checked_value(
        &mut self,
        module: &Module,
        expr: &Expr,
        checked: &crate::draft16::CheckedValue,
    ) -> Result<PendingValue> {
        let edge = self.value(module, expr, &checked.kind, checked.site)?;
        self.require_receiver(edge, &checked.witnesses)
    }

    pub(super) fn require_receiver(
        &mut self,
        edge: PendingValue,
        plan: &crate::draft16::ReceiverSizes,
    ) -> Result<PendingValue> {
        if plan.is_empty() {
            return Ok(edge);
        }
        self.ordered_value(|frame| {
            frame.check_receiver(edge, plan)?;
            Ok(edge)
        })
    }

    fn check_receiver(
        &mut self,
        edge: PendingValue,
        plan: &crate::draft16::ReceiverSizes,
    ) -> Result<Option<PendingValue>> {
        let scope = self.scope;
        self.builder.require_extents(
            &plan.checks,
            |i| {
                let name = plan.sources.get(i)?.0.as_str();
                match scope.get(name) {
                    Some(Operand::Value(edge, ..)) => Some(*edge),
                    _ => None,
                }
            },
            Some(edge),
            self.syntax,
        )
    }

    /// Migration can combine a restored value with a reset witness without
    /// running a handler. Register the same ordered check as a publication
    /// constraint so projection refresh observes the complete candidate.
    pub(super) fn retain_interval(
        &mut self,
        name: &str,
        edge: PendingValue,
        plan: &crate::draft16::ReceiverSizes,
    ) -> Result<()> {
        let value = self.ordered_value(|frame| {
            frame
                .check_receiver(edge, plan)?
                .ok_or_else(|| frame.error("missing retained interval predicate"))
        })?;
        self.builder.constraints.push(PendingConstraint {
            name: format!("integer-interval/{name}"),
            value,
        });
        Ok(())
    }

    /// Changing a bound invalidates the previous check. A plain replacement
    /// need not observe the old value. Check the current version at its first
    /// read, or before it can leave the activation if there was no read.
    pub(super) fn read_retained(&mut self, key: &str, edge: PendingValue) -> Result<PendingValue> {
        if self.depth == 0
            && let Some(plan) = self.emission.pending.get(key).cloned()
        {
            let edge = self.require_receiver(edge, &plan)?;
            // A check inside a nested arm may be skipped. Only an
            // unconditional read in the document or handler discharges it.
            let block_depth = usize::from(self.emission.trigger.is_some());
            if self.emission.guard.is_none() && self.builder.control_depth == block_depth {
                self.emission.pending.remove(key);
            }
            return Ok(edge);
        }
        Ok(edge)
    }

    /// These expressions already have a checked source kind. Resolve the
    /// producer once, independently of the type or presence of its receiver.
    fn producer<'a>(&mut self, module: &Module, expr: &'a Expr) -> Result<Option<Operand<'a>>>
    where
        'g: 'a,
    {
        let (edge, kind) = match expr {
            Expr::Name(key) => {
                let Some(Operand::Value(edge, kind, known)) = self.scope.get(key.as_str()) else {
                    return Err(self.error(format!("missing checked value {key}")));
                };
                return Ok(Some(Operand::Value(
                    self.read_retained(key, *edge)?,
                    kind,
                    *known,
                )));
            }
            Expr::Port(path, site) => self.port_value(module, path, site.get().map(Box::as_ref))?,
            Expr::Field(..) => self.select_cell(module, expr)?,
            Expr::Index(_, _, site) if site.get().is_some_and(|s| s.indices.is_none()) => {
                self.select_cell(module, expr)?
            }
            _ if expr.is_invocation() => self.invocation(module, expr)?,
            _ => return Ok(None),
        };
        Ok(Some(Operand::Value(edge, kind, None)))
    }

    pub(super) fn value(
        &mut self,
        module: &Module,
        expr: &Expr,
        kind: &Kind,
        site: Destination,
    ) -> Result<PendingValue> {
        if let Some(source @ Operand::Value(_, from, _)) = self.producer(module, expr)? {
            if let Kind::Option(payload) = kind
                && !matches!(from, Kind::Option(_))
            {
                let edge = self.receive_edge(module, source, payload, site)?;
                return self.conform_optional(edge, payload);
            }
            return self.receive_edge(module, source, kind, site);
        }
        match (expr, kind) {
            (Expr::Text(text), Kind::String) => Ok(self
                .builder
                .constant(BuiltinSchema::String, ValueDataDraft::String(text.clone()))),
            (Expr::Bool(b), Kind::Bool) => Ok(self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(*b))),
            (Expr::Kind(value), Kind::Meta(inner)) if inner == value => {
                self.builder.checked_kind_value(value, self.syntax)
            }
            (_, Kind::Bool) => self.comparison(module, expr),
            (_, Kind::Option(payload)) => {
                let edge = if matches!(expr, Expr::Empty) {
                    PendingValue::UnresolvedEmpty(SourceSemanticAnchor::for_node(self.syntax))
                } else {
                    self.value(module, expr, payload, site)?
                };
                self.conform_optional(edge, payload)
            }
            _ if Scalar::representation(kind).is_some() => {
                let raw = self.expression_in(module, expr)?;
                Ok(self.convert_kind(module, raw, kind, site)?.edge())
            }
            _ => self.aggregate(module, expr, kind),
        }
    }

    fn receive_edge(
        &mut self,
        module: &Module,
        value: Operand<'_>,
        kind: &Kind,
        site: Destination,
    ) -> Result<PendingValue> {
        if let Some(raw) = Scalar::binding(&value) {
            return Ok(self.convert_kind(module, raw, kind, site)?.edge());
        }
        let Operand::Value(edge, from, _) = value else {
            return Err(self.error("missing stored value"));
        };
        self.store_member(module, edge, from, kind, site)
    }

    fn comparison(&mut self, module: &Module, expr: &Expr) -> Result<PendingValue> {
        let Expr::Binary(lhs, _, rhs, site) = expr else {
            return Err(self.error("missing comparison operands"));
        };
        let checked = site
            .get()
            .ok_or_else(|| self.error("missing comparison site"))?;
        if let Some(CheckedOperation::Equality(op)) = &checked.operation {
            let a = self.value(module, lhs, &checked.left, Destination::Operand)?;
            let b = self.value(module, rhs, &checked.right, Destination::Operand)?;
            return self
                .builder
                .emit_resolved_comparison(*op, [a, b], self.syntax);
        }
        let left = self.expression_in(module, lhs)?;
        let right = self.expression_in(module, rhs)?;
        let Some(CheckedOperation::Comparison(op, comparison)) = &checked.operation else {
            return Err(self.error("missing numeric comparison plan"));
        };
        self.lower_comparison(left, right, *op, comparison)
    }

    fn numeric_ports(&self, a: Scalar, b: Scalar) -> Result<[Option<PendingValue>; 2]> {
        if a.nominal.is_some() || b.nominal.is_some() {
            return Err(self.error("a nominal value cannot be used as a numeric operand"));
        }
        Ok([a.edge, b.edge])
    }

    pub(super) fn lower_comparison(
        &mut self,
        left: Scalar,
        right: Scalar,
        operator: CanonicalOperator,
        plan: &mech_core::type_system::quantity::ResolvedBinary<Option<bool>>,
    ) -> Result<PendingValue> {
        let edges = self.numeric_ports(left, right)?;
        self.builder
            .numeric_comparison(operator, edges, plan, self.syntax)
    }

    pub(super) fn lower_negation<'a>(
        &mut self,
        module: &Module,
        inner: &Expr,
        site: &'a crate::draft16::UnarySite,
    ) -> Result<(PendingValue, &'a Kind)> {
        let plan = site
            .get()
            .ok_or_else(|| self.error("missing checked negation"))?;
        let operand = self.value(module, inner, &plan.operand, Destination::Operand)?;
        let syntax = site.source.as_ref().unwrap_or(self.syntax);
        let edge = match &plan.result {
            Kind::Numeric(k) => self.builder.emit_resolved_negation(operand, k, syntax)?,
            _ => self.builder.emit_negation(operand, syntax)?,
        };
        Ok((edge, &plan.result))
    }

    pub(super) fn lower_binary(
        &mut self,
        left: Scalar,
        right: Scalar,
        operator: CanonicalOperator,
        plan: &mech_core::type_system::quantity::ResolvedBinary<Number>,
    ) -> Result<Scalar> {
        let k = plan
            .result
            .kind()
            .ok_or_else(|| self.error("unresolved arithmetic result"))?;
        let edges = self.numeric_ports(left, right)?;
        let edge = self
            .builder
            .numeric_arithmetic(operator, edges, plan, self.syntax)?;
        Ok(Scalar::stored(edge, k))
    }

    pub(super) fn expression_in(&mut self, module: &Module, expr: &Expr) -> Result<Scalar> {
        self.emission.remaining = self
            .emission
            .remaining
            .checked_sub(1)
            .ok_or_else(|| self.error("excessive scalar specialization"))?;
        if let Some(number) = expr.numeric_literal().map_err(|e| self.error(e))? {
            return Ok(Scalar {
                number,
                edge: None,
                nominal: None,
            });
        }
        match expr {
            Expr::Number(n, Some(suffix)) if matches!(suffix.as_ref(), Kind::Nominal { .. }) => {
                let raw = Scalar {
                    number: (**n).clone(),
                    edge: None,
                    nominal: None,
                };
                self.convert_kind(module, raw, suffix, Destination::Initializer)
            }
            Expr::Negate(inner, site) => {
                let (edge, result) = self.lower_negation(module, inner, site)?;
                Ok(Scalar::stored(edge, self.numeric(result)?))
            }
            Expr::Binary(x, op, y, checked) => {
                let a = self.expression_in(module, x)?;
                let b = self.expression_in(module, y)?;
                if let Some(CheckedOperation::Arithmetic(operator, plan)) =
                    checked.get().and_then(|s| s.operation.as_ref())
                {
                    return self.lower_binary(a, b, *operator, plan);
                }
                Err(self.error(format!("missing checked arithmetic plan for {op}")))
            }
            _ => self
                .producer(module, expr)?
                .as_ref()
                .and_then(Scalar::binding)
                .ok_or_else(|| self.error("missing checked arithmetic operand")),
        }
    }

    /// Native kernels receive no provider handles. Their sends are ordinary
    /// guarded graph sites with the same grants, ordinals and failure order
    /// as a source implementation. The result edge is evaluated only once.
    fn host_call(&mut self, host: &HostCallback, args: &[Operand<'_>]) -> Result<PendingValue> {
        let mut values = Vec::new();
        for arg in args {
            match arg {
                Operand::Value(edge, ..) => values.push(*edge),
                Operand::Context { .. } => {}
                _ => return Err(self.error("invalid host callback input")),
            }
        }
        let result = host.callable.signature.result.as_ref();
        let schema = self.cell_schema(result)?;
        let contract = mech_core::elementwise_operation_contract(
            values.len(),
            mech_core::ChangeDetectionPolicy::KernelReported,
        );
        let raw = self.builder.emit_bound_operation(
            &host.operation,
            values,
            schema.into(),
            Some(contract),
            self.syntax,
            "call",
            Some(host.callable.origin.clone()),
        );
        let output = self.builder.require_finite(raw, self.syntax)?;
        for send in &host.sends {
            let req = &host.callable.summary.requires[send.requirement];
            let Some(Operand::Context { provider, name }) = args.get(req.input) else {
                return Err(self.error("missing host callback context"));
            };
            let (edge, kind) = match send.payload {
                crate::draft16::HostPayload::Result => (output, result),
                crate::draft16::HostPayload::Argument(index) => {
                    let Some(Operand::Value(edge, kind, _)) = args.get(index) else {
                        return Err(self.error("missing host payload argument"));
                    };
                    (*edge, *kind)
                }
            };
            self.stage_write(
                provider,
                name,
                &req.access.path,
                ResourceIntent::Send,
                kind,
                edge,
            )?;
        }
        Ok(output)
    }

    /// Alternatives share the caller's already converted argument edges.
    /// Only the chosen target may evaluate a fallible instruction or stage
    /// a send. The declared limit is unchanged by the linked inventory.
    fn selected_call(
        &mut self,
        slot: &Slot<'_>,
        call: &crate::draft16::CheckedCall,
        args: CallInputs<'_>,
    ) -> Result<PendingValue> {
        let program = self.program;
        let depth = self.depth;
        let syntax = self.syntax;
        let emission = &mut *self.emission;
        let body = |builder: &mut SemanticBuilder, emission: &mut Emission, target: Target<'_>| {
            let mut frame = Scalars {
                builder,
                program,
                depth,
                syntax,
                scope: &Scope::new(),
                emission,
            };
            match target {
                Target::Source(origin) => {
                    frame.invoke_body(Operand::Function(origin, None), call, args)
                }
                Target::Host(host) => frame.host_call(host, args.values),
            }
        };
        if call.summary.writes == Bound::ZERO {
            return self.builder.select_cases(
                slot.selected,
                slot.targets.len(),
                syntax,
                |builder, i| body(builder, emission, slot.targets[i]),
            );
        }
        let prior = emission.writes;
        let parent = emission.guard;
        let mut maximum = Bound::ZERO;
        let mut results = Vec::with_capacity(slot.targets.len());
        for (index, &target) in slot.targets.iter().enumerate() {
            let guard = self
                .builder
                .selector_guard(slot.selected, index, parent, syntax)?;
            emission.guard = Some(guard);
            emission.writes = Bound::ZERO;
            let result = self
                .builder
                .ordered_region(Region::Guard(guard), syntax, |builder| {
                    body(builder, emission, target)
                })?;
            maximum = maximum.max(emission.writes);
            results.push(result);
        }
        emission.guard = parent;
        if maximum > call.summary.writes {
            return Err(self.error("a linked alternative exceeds the checked call bound"));
        }
        emission.writes = prior.sequence(maximum);
        self.builder
            .select_cases(slot.selected, results.len(), syntax, |_, i| Ok(results[i]))
    }

    /// A projection has exactly the same checked call as its explicit form.
    /// Result indexing and receiver conversion happen after that call.
    pub(super) fn invocation<'a>(
        &mut self,
        module: &Module,
        expr: &'a Expr,
    ) -> Result<(PendingValue, &'a Kind)> {
        let receiver;
        let (name, args, site) = match expr {
            Expr::Pipe {
                initial,
                count,
                step,
                checked,
            } => {
                let repeat = checked
                    .get()
                    .ok_or_else(|| self.error("missing counted call"))?;
                let seed = self.value(module, initial, &repeat.seed, Destination::Operand)?;
                let count = count.as_ref().try_map(|x| {
                    let kind = repeat
                        .counts
                        .as_ref()
                        .ok_or_else(|| self.error("missing count kind"))?;
                    self.value(module, x, kind, Destination::Operand)
                })?;
                let carrier = repeat.carrier();
                let parameter = if matches!(count, ApplicationCount::Literal(_))
                    && matches!(
                        self.builder.schema_draft_of(seed)?.body,
                        SchemaBody::Matrix { .. }
                    ) {
                    Some(self.frame_schema(carrier)?)
                } else {
                    None
                };
                let syntax = checked.source.as_ref().unwrap_or(self.syntax);
                let Expr::Call(name, ..) = step.as_ref() else {
                    return Err(self.error("missing iteration step"));
                };
                // The selector is an input to the entire stage. Read it
                // once, before the control block, even for a pure step.
                let mut scope = self.scope.clone();
                if let Some(Operand::Selector(slot)) = scope.get_mut(name.as_str()) {
                    slot.selected = self
                        .builder
                        .read_document_binding(PendingBinding::Value(slot.selected), syntax)?;
                }
                let result = self.builder.counted_application(
                    seed,
                    count,
                    parameter,
                    repeat.ordered.then_some(self.emission.remaining),
                    syntax,
                    |builder, edge| {
                        scope.insert(
                            crate::draft16::CheckedRepeat::CARRIER,
                            Operand::Value(edge, carrier, None),
                        );
                        let mut body = Scalars {
                            builder,
                            program: self.program,
                            depth: self.depth,
                            syntax,
                            scope: &scope,
                            emission: self.emission,
                        };
                        body.value(module, step, carrier, Destination::Return)
                    },
                )?;
                return Ok((result, &repeat.seed));
            }
            Expr::Call(name, args, _, site) => (name, args.as_slice(), site),
            Expr::Project(key, member, site) => {
                receiver = [Expr::Name(key.clone())];
                (member, receiver.as_slice(), site)
            }
            _ => return Err(self.error("missing invocation")),
        };
        let call = site
            .get()
            .ok_or_else(|| self.error(format!("missing checked call {name}")))?;
        let edge = self.checked_call(
            module,
            name,
            args,
            call,
            site.source.as_ref().unwrap_or(self.syntax),
        )?;
        Ok((edge, call.sizes.returns.storage(&call.signature.result)))
    }

    /// Lower each actual once in caller order. Only its converted edge
    /// crosses the boundary to the concrete checked body.
    pub(super) fn checked_call(
        &mut self,
        caller: &Module,
        name: &str,
        args: &[Expr],
        plan: &crate::draft16::CheckedCall,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let mut values = Vec::with_capacity(args.len());
        for (source, arg) in args.iter().enumerate() {
            let i = plan.order.parameter(source);
            let param = plan
                .sizes
                .interval(i)
                .map_or(&plan.signature.inputs[i].kind, |p| &p.storage);
            if matches!(param, Kind::Context(_)) {
                let Expr::Name(key) = arg else {
                    return Err(self.error("expected a context argument"));
                };
                values.push(self.context(caller, key)?);
                continue;
            }
            if matches!(param, Kind::Function(..)) {
                let target = match arg {
                    Expr::Lambda(_, _, site) => Operand::lambda(
                        caller,
                        site.get()
                            .ok_or_else(|| self.error("missing checked lambda"))?,
                        self.scope,
                        self.syntax,
                    )?,
                    _ => plan.functions[i]
                        .as_deref()
                        .map(Operand::function)
                        .or_else(|| {
                            let Expr::Name(key) = arg else { return None };
                            self.scope.get(key.as_str()).cloned()
                        })
                        .ok_or_else(|| self.error("missing checked function argument"))?,
                };
                values.push(target);
                continue;
            }
            let from = &plan.inputs[i];
            let site = plan.conversions[i];
            let edge = if matches!(param, Kind::Matrix(..)) {
                let raw = self.value(caller, arg, from, site)?;
                self.store_matrix(raw, from, param)?
            } else {
                self.value(caller, arg, param, site)?
            };
            values.push(Operand::Value(edge, param, None));
        }
        let values = plan.order.bind(values);
        if plan.target == Dispatch::Machine {
            let (machine, _) = caller
                .machines
                .get(name)
                .ok_or_else(|| self.error("missing machine declaration"))?;
            self.check_arguments(&plan.sizes.inputs, &values, None)?;
            let arguments = values
                .iter()
                .map(|v| match v {
                    Operand::Value(edge, ..) => Ok(*edge),
                    _ => Err(self.error("invalid machine argument")),
                })
                .collect::<Result<Vec<_>>>()?;
            let (program, emission, depth) = (self.program, &mut *self.emission, self.depth + 1);
            let result =
                self.builder
                    .checked_machine(machine, arguments, syntax, |builder, node| {
                        let anchor = SourceSemanticAnchor::for_node(node);
                        let checked = caller.machine_values.get(&anchor).ok_or_else(|| {
                            internal(anchor, "missing checked machine operand".into())
                        })?;
                        let mut scope = Scope::new();
                        for (name, kind) in checked.bindings.iter() {
                            let Some(PendingBinding::Value(edge)) = builder.bindings.get(name)
                            else {
                                return Err(internal(
                                    anchor,
                                    format!("missing machine input {name}"),
                                ));
                            };
                            scope.insert(name, Operand::Value(*edge, kind, None));
                        }
                        let mut child = Scalars {
                            depth,
                            scope: &scope,
                            builder,
                            program,
                            syntax: node,
                            emission,
                        };
                        let (binding, result) =
                            child.lexical_statement(caller, &checked.statement, &scope)?;
                        let Operand::Value(edge, ..) = result else {
                            return Err(child.error("a machine payload requires a stored value"));
                        };
                        if let Some(name) = binding {
                            child
                                .builder
                                .bindings
                                .insert(name.to_owned(), PendingBinding::Value(edge));
                        }
                        Ok(edge)
                    })?;
            self.check_arguments(&plan.sizes.returns, &values, Some(result))?;
            return Ok(result);
        }
        let target = Self::call_target(name, plan, self.scope);
        self.invoke(name, plan, values, target)
    }

    /// Function bodies and machine arms share one receiver and one
    /// implementation of local updates. Only the enclosing control block
    /// decides where a binding lives and which edge becomes its result.
    fn lexical_statement<'a>(
        &mut self,
        module: &'a Module,
        stmt: &'a Statement,
        scope: &Scope<'a>,
    ) -> Result<(Option<&'a str>, Operand<'a>)> {
        let (expr, binding) = match &stmt.form {
            Form::Function(function, site) => {
                let literal = site
                    .get()
                    .ok_or_else(|| self.error("unchecked local function"))?;
                let target = Operand::lambda(module, literal, scope, self.syntax)?;
                return Ok((Some(&function.name), target));
            }
            Form::Evaluate(expr) => (expr, None),
            Form::Define { name, value, .. } => (value, Some(name.as_str())),
            Form::Update {
                target,
                operator,
                value,
                checked,
            } => {
                let name = target
                    .place_root()
                    .ok_or_else(|| self.error("missing local place"))?;
                let Some(Operand::Value(current, kind, _)) = scope.get(name) else {
                    return Err(self.error("invalid local update"));
                };
                let edge = self.updated_value(
                    module,
                    target,
                    operator,
                    value,
                    *current,
                    kind,
                    checked.get().map(Box::as_ref),
                )?;
                return Ok((Some(name), Operand::Value(edge, kind, None)));
            }
            Form::Assert(label, expr) => {
                let edge = self.value(module, expr, &Kind::Bool, Destination::Operand)?;
                self.builder
                    .lexical_assertion(edge, label.clone(), self.syntax)?;
                return Ok((None, Operand::Value(edge, &Kind::Bool, None)));
            }
        };
        let checked = stmt
            .checked
            .get()
            .ok_or_else(|| self.error("missing checked local value"))?;
        if binding.is_some()
            && let Some(target) = Operand::declared(module, stmt, expr, scope, self.syntax)?
        {
            return Ok((binding, target));
        }
        let edge = self.checked_value(module, expr, checked)?;
        Ok((binding, Operand::binding(edge, checked)))
    }

    fn call_target<'a>(
        name: &str,
        plan: &'a crate::draft16::CheckedCall,
        scope: &Scope<'a>,
    ) -> Option<Operand<'a>> {
        match &plan.target {
            Dispatch::Linked(id) => Some(Operand::Function(id, None)),
            Dispatch::Slot(_) => scope.get(name).cloned(),
            _ => None,
        }
    }

    fn invoke(
        &mut self,
        name: &str,
        plan: &crate::draft16::CheckedCall,
        values: Vec<Operand<'_>>,
        target: Option<Operand<'_>>,
    ) -> Result<PendingValue> {
        if matches!(
            plan.target,
            Dispatch::Catalog(_) | Dispatch::Length | Dispatch::Component(_)
        ) {
            let inputs = values
                .iter()
                .map(|value| match value {
                    Operand::Value(edge, ..) => Ok(*edge),
                    _ => Err(self.error("invalid catalog argument")),
                })
                .collect::<Result<Vec<_>>>()?;
            match &plan.target {
                Dispatch::Length if inputs.len() == 1 => {
                    return self.builder.sequence_length(inputs[0], self.syntax);
                }
                Dispatch::Component(operation) => {
                    return self.builder.emit_component(
                        *operation,
                        inputs,
                        Some(self.cell_schema(&plan.signature.result)?.into()),
                        self.syntax,
                    );
                }
                Dispatch::Catalog(call) => {
                    let name = call.export.canonical_name.as_str();
                    let catalog = self
                        .builder
                        .function_catalog
                        .as_ref()
                        .filter(|c| {
                            c.exports_for_operation(call.export.operation)
                                .contains(&call.export)
                        })
                        .ok_or_else(|| SemanticBuilder::missing_export(name, self.syntax))?;
                    let output = self.builder.checked_call_schema(
                        name,
                        &inputs,
                        &call.overload,
                        &call.rule,
                        None,
                        self.syntax,
                    )?;
                    if catalog.source_type_declaration(name) != Some(&call.declaration)
                        || catalog.source_operation_contract(
                            name,
                            inputs.len(),
                            matches!(output.body, SchemaBody::Matrix { .. }),
                        ) != Some(&call.contract)
                    {
                        return Err(self.error(format!(
                            "incompatible catalog declaration or contract for {name}"
                        )));
                    }
                    return self.builder.emit_checked_operation(
                        name,
                        inputs,
                        output,
                        self.syntax,
                        "call",
                        None,
                    );
                }
                _ => return Err(self.error("unsupported collection intrinsic")),
            }
        }
        if plan.target == Dispatch::Constructor {
            let [Operand::Value(edge, ..)] = values.as_slice() else {
                return Err(self.error("invalid constructor input"));
            };
            self.check_arguments(&plan.sizes.inputs, &values, None)?;
            self.check_arguments(&plan.sizes.returns, &values, Some(*edge))?;
            return Ok(*edge);
        }
        let target = target.ok_or_else(|| self.error(format!("missing target {name}")))?;
        let mut reads = Vec::with_capacity(plan.observations.len());
        for (req, path) in plan.summary.observations().zip(&plan.observations) {
            // Prefer the caller's current formal. A recursive edge may
            // exchange two arguments of the same kind between visits.
            let edge = match self.scope.get(path.as_str()) {
                Some(Operand::Value(edge, ..)) => *edge,
                None if self.depth == 0 => *self
                    .emission
                    .samples
                    .get(path)
                    .ok_or_else(|| self.error(format!("unbound checked observation {path}")))?,
                _ => return Err(self.error(format!("missing caller observation {path}"))),
            };
            let Some(Operand::Context { provider, .. }) = values.get(req.input) else {
                return Err(self.error("missing context for a checked observation"));
            };
            let edge = self.observed_value(provider, &req.access.path, edge)?;
            reads.push((req, edge));
        }
        let inputs = CallInputs {
            values: &values,
            reads: &reads,
        };
        let invoke = |frame: &mut Scalars<'_>| {
            frame.check_arguments(&plan.sizes.inputs, &values, None)?;
            match target {
                Operand::Selector(slot) => {
                    // Preserve the call's checked parameter domains. The same
                    // literal can be safe in one target and fail in another.
                    let start = frame.builder.conditional_inputs.len();
                    frame
                        .builder
                        .conditional_inputs
                        .extend(values.iter().filter_map(|v| match v {
                            Operand::Value(edge, ..) => Some(*edge),
                            _ => None,
                        }));
                    let result = frame.selected_call(&slot, plan, inputs);
                    frame.builder.conditional_inputs.truncate(start);
                    result
                }
                _ => frame.invoke_body(target, plan, inputs),
            }
        };
        if !plan.sizes.inputs.is_empty() || !plan.sizes.returns.is_empty() {
            self.ordered_value(invoke)
        } else {
            invoke(self)
        }
    }

    /// Static, forwarded and selector-chosen calls enter the same checked
    /// body. The caller has evaluated and checked the arguments once.
    fn invoke_body(
        &mut self,
        target: Operand<'_>,
        plan: &crate::draft16::CheckedCall,
        inputs: CallInputs<'_>,
    ) -> Result<PendingValue> {
        let values = inputs.values;
        let (home, body, captures, summary) = match target {
            Operand::Function(id, _) if self.builder.in_call_frame(id) => {
                // An active frame may accept a new width. Bind its runtime
                // arguments directly after checking the original formals.
                let arguments = self.argument_edges(inputs)?;
                let edge = self
                    .builder
                    .emit_recursive_call(id, arguments, self.syntax)?;
                self.check_arguments(&plan.sizes.returns, values, Some(edge))?;
                return Ok(edge);
            }
            Operand::Function(id, selected) => {
                let (home, body, summary) = self
                    .program
                    .resolve(id, Some(plan), selected)
                    .map_err(|e| self.error(e))?;
                if home.is_recursive(&body.name) {
                    if summary.writes != Bound::ZERO {
                        return Err(
                            self.error("recursive provider writes require a dynamic effect frame")
                        );
                    }
                    // Use the specialization's read order at entry, even if
                    // an open slot admits additional paths. Direct back edges
                    // carry the same order in their checked summaries.
                    let reads = summary
                        .observations()
                        .map(|req| {
                            let (_, edge) = inputs
                                .reads
                                .iter()
                                .find(|(r, _)| *r == req)
                                .ok_or_else(|| self.error("missing recursive observation"))?;
                            Ok((req, *edge))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    let output = self.recursive_body(
                        id,
                        home,
                        body,
                        CallInputs {
                            values,
                            reads: &reads,
                        },
                    )?;
                    self.check_arguments(&plan.sizes.returns, values, Some(output))?;
                    return Ok(output);
                }
                (home, body, None, summary)
            }
            Operand::Lambda(home, literal, closure) => {
                if !plan.signature.accepts(&literal.body.signature)
                    || !plan.summary.permits(&literal.summary)
                {
                    return Err(self.error("incompatible checked lambda"));
                }
                (home, &literal.body, Some(*closure), &literal.summary)
            }
            _ => return Err(self.error("missing callable body")),
        };
        let invoke = |frame: &mut Scalars<'_>| {
            frame.inline_body(home, body, inputs, frame.depth + 1, Some(plan), captures)
        };
        if summary.checks_before_return {
            self.ordered_value(invoke)
        } else {
            invoke(self)
        }
    }

    fn argument_edges(&self, inputs: CallInputs<'_>) -> Result<Vec<PendingValue>> {
        inputs
            .values
            .iter()
            .filter(|value| !matches!(value, Operand::Context { .. }))
            .map(|value| match value {
                Operand::Value(edge, ..) => Ok(*edge),
                _ => Err(self.error("recursive argument needs a runtime value")),
            })
            .chain(inputs.reads.iter().map(|(_, edge)| Ok(*edge)))
            .collect()
    }

    // Formal axes are dimension witnesses. Equality obligations remain on
    // the caller and on the back edge, including after artifact decoding.
    pub(super) fn frame_schema(&self, kind: &Kind) -> Result<SchemaDraft> {
        match kind {
            Kind::Tuple(fields) => function_argument_shape::tuple(
                fields
                    .iter()
                    .map(|field| self.frame_schema(field))
                    .collect::<Result<Vec<_>>>()?,
                SourceSemanticAnchor::for_node(self.syntax),
            ),
            Kind::Matrix(element, axes) if !axes.is_empty() => {
                let extents = axes
                    .iter()
                    .map(|axis| match axis {
                        Size::Fixed(n) => Some(*n),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                comprehension::matrix_schema(&self.cell_schema(element)?, &extents, self.syntax)
            }
            Kind::Nominal { repr, .. } => self.frame_schema(repr),
            _ => self.cell_schema(kind),
        }
    }

    fn recursive_body(
        &mut self,
        id: &str,
        home: &Module,
        body: &crate::draft16::Function,
        inputs: CallInputs<'_>,
    ) -> Result<PendingValue> {
        let params = &body.signature.inputs;
        let mut fields = params
            .iter()
            .filter(|p| !matches!(p.kind, Kind::Context(_)))
            .map(|p| {
                let name = p
                    .name
                    .clone()
                    .ok_or_else(|| self.error("unnamed recursive input"))?;
                Ok((name, self.frame_schema(&p.kind)?))
            })
            .collect::<Result<Vec<_>>>()?;
        let data_count = fields.len();
        for &(req, _) in inputs.reads {
            let kind = req
                .access
                .payload
                .as_ref()
                .ok_or_else(|| self.error("missing observation kind"))?;
            let formal = params[req.input]
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed context input"))?;
            fields.push((
                format!("{formal}/{}", req.access.path),
                self.frame_schema(kind)?,
            ));
        }
        let arguments = self.argument_edges(inputs)?;
        let result = self.frame_schema(&body.signature.result)?;
        let syntax = self.syntax;
        let error = |code, message| SourceSemanticError {
            code,
            message,
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        self.builder.inline_function_body_frame(
            id,
            syntax,
            &fields,
            &arguments,
            syntax,
            result,
            &error,
            true,
            |builder, bound| {
                // Restore the original parameter positions for selectors,
                // dependent sizes and the match subject. Only data edges
                // occupy slots in the resident recursion frame.
                let (data, observed) = bound.split_at(data_count);
                let reads = inputs
                    .reads
                    .iter()
                    .zip(observed)
                    .map(|((req, _), edge)| (*req, *edge))
                    .collect::<Vec<_>>();
                let mut data = data.iter();
                let args = params
                    .iter()
                    .zip(inputs.values)
                    .map(|(p, argument)| match argument {
                        Operand::Context { .. } => Ok(argument.clone()),
                        _ => data
                            .next()
                            .map(|edge| Operand::Value(*edge, &p.kind, None))
                            .ok_or_else(|| {
                                error(
                                    "source-semantics/recursive-input",
                                    "missing recursive argument".into(),
                                )
                            }),
                    })
                    .collect::<Result<Vec<_>>>()?;
                let mut frame = Scalars {
                    builder,
                    program: self.program,
                    syntax,
                    depth: self.depth,
                    scope: &Scope::new(),
                    emission: self.emission,
                };
                frame.inline_body(
                    home,
                    body,
                    CallInputs {
                        values: &args,
                        reads: &reads,
                    },
                    self.depth + 1,
                    None,
                    None,
                )
            },
        )
    }

    /// An invocation or store with assertions must yield its value only
    /// after those checks. Reuse a surrounding tick or match block where
    /// possible. A root publication constraint would run too late.
    pub(super) fn ordered_value(
        &mut self,
        build: impl FnOnce(&mut Scalars<'_>) -> Result<PendingValue>,
    ) -> Result<PendingValue> {
        if self.builder.control_depth != 0 {
            return build(self);
        }
        self.builder
            .ordered_region(Region::Sequence, self.syntax, |builder| {
                build(&mut Scalars {
                    builder,
                    depth: self.depth,
                    syntax: self.syntax,
                    program: self.program,
                    emission: self.emission,
                    scope: self.scope,
                })
            })
    }

    fn inline_body(
        &mut self,
        module: &Module,
        f: &crate::draft16::Function,
        inputs: CallInputs<'_>,
        depth: usize,
        call: Option<&crate::draft16::CheckedCall>,
        captures: Option<Closure<'_>>,
    ) -> Result<PendingValue> {
        if depth > 32 {
            return Err(self.error("excessive function specialization depth"));
        }
        self.emission.remaining = self
            .emission
            .remaining
            .checked_sub(1)
            .ok_or_else(|| self.error("excessive call specialization"))?;
        let args = inputs.values;
        let empty = crate::draft16::SizeChecks::default();
        let returns = call.map_or(&empty, |c| &c.sizes.returns);
        // Emit only the closed declarations selected by this specialization.
        // Neither a caller's bindings nor a nested formal can shadow an input
        // of the defining module while its initializer is being emitted.
        let mut scope = Scope::new();
        for index in &f.module_inputs {
            let stmt = module
                .globals
                .get(*index)
                .ok_or_else(|| self.error("invalid constant source"))?;
            let Form::Define {
                name,
                value,
                mutable: false,
                ..
            } = &stmt.form
            else {
                return Err(self.error("invalid constant binding"));
            };
            let checked = stmt
                .checked
                .get()
                .ok_or_else(|| self.error("missing constant receiver"))?;
            let mut declaration = Scalars {
                depth,
                builder: self.builder,
                scope: &scope,
                program: self.program,
                syntax: stmt.checked.source.as_ref().unwrap_or(self.syntax),
                emission: self.emission,
            };
            let edge = declaration.checked_value(module, value, checked)?;
            scope.insert(name.as_str(), Operand::binding(edge, checked));
        }
        if let Some(closure) = captures {
            scope.extend(closure);
        }
        for (param, argument) in f.signature.inputs.iter().zip(args) {
            let key = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed function input"))?;
            let value = match argument {
                // The implementation can accept a wider interval. Do not
                // leak a caller's constant or a narrower selector contract.
                Operand::Value(edge, storage, _) if matches!(param.kind, Kind::Refinement(..)) => {
                    Operand::Value(*edge, storage, None)
                }
                Operand::Value(edge, ..) => Operand::Value(*edge, &param.kind, None),
                other => other.clone(),
            };
            scope.insert(key, value);
        }
        // A helper reads its formal view from the same checked observation
        // as its caller. Bind only the exact paths in this call's summary.
        let mut samples = Vec::with_capacity(inputs.reads.len());
        for &(req, edge) in inputs.reads {
            let formal = f.signature.inputs[req.input]
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed context parameter"))?;
            let kind = req
                .access
                .payload
                .as_ref()
                .ok_or_else(|| self.error("untyped checked observation"))?;
            samples.push((format!("{formal}/{}", req.access.path), edge, kind));
        }
        for (name, edge, kind) in &samples {
            scope.insert(name, Operand::Value(*edge, kind, None));
        }
        let mut last = None;
        let statements = match &f.body {
            Body::Block(statements) => statements,
            Body::Match(arms) => {
                let result = self.match_result(
                    module,
                    &f.signature,
                    returns.storage(&f.signature.result),
                    &scope,
                    arms,
                    depth,
                    call.is_some_and(|c| c.summary.writes != Bound::ZERO),
                )?;
                self.check_arguments(returns, args, Some(result))?;
                return Ok(result);
            }
        };
        for (ordinal, stmt) in statements.iter().enumerate() {
            let mut callee = Scalars {
                depth,
                builder: self.builder,
                scope: &scope,
                program: self.program,
                syntax: stmt.checked.source.as_ref().unwrap_or(self.syntax),
                emission: self.emission,
            };
            if callee.provider_update(module, stmt)? {
                continue;
            }
            let (binding, result) = callee.lexical_statement(module, stmt, &scope)?;
            if f.output.as_deref() == binding
                && (binding.is_some() || ordinal + 1 == statements.len())
                && let Operand::Value(edge, ..) = &result
            {
                // A named result can be consumed by a subsequent statement.
                callee.check_arguments(returns, args, Some(*edge))?;
                last = Some(*edge);
            }
            if let Some(name) = binding {
                scope.insert(name, result);
            }
        }
        last.ok_or_else(|| self.error("missing checked function result"))
    }
}

impl Scalars<'_> {
    /// The subject is built once from the converted arguments, in declaration
    /// order. Pattern literals have their input kinds. Only the selected body
    /// executes its return conversion and any checks nested in that conversion.
    fn match_result(
        &mut self,
        module: &Module,
        signature: &crate::draft16::Signature,
        result: &Kind,
        scope: &Scope<'_>,
        alternatives: &[crate::draft16::Arm],
        depth: usize,
        effectful: bool,
    ) -> Result<PendingValue> {
        use crate::{CollectionPattern, MatchPattern, MatchPatternValue};
        let mut arguments = Vec::new();
        let mut positions = Vec::new();
        for (i, param) in signature.inputs.iter().enumerate() {
            let name = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("missing match input"))?;
            // Contexts and function targets are lexical bindings. Their
            // wildcard positions consume no storage in the scrutinee.
            if matches!(param.kind, Kind::Context(_) | Kind::Function(_)) {
                if alternatives
                    .iter()
                    .any(|a| a.patterns.get(i).is_none_or(Option::is_some))
                {
                    return Err(self.error("expected a wildcard in a non-value position"));
                }
                continue;
            }
            let Some(Operand::Value(edge, ..)) = scope.get(name) else {
                return Err(self.error("missing checked match input"));
            };
            positions.push(i);
            arguments.push(*edge);
        }
        let subject = self.builder.pack_tuple(arguments, self.syntax)?;
        let mut patterns = Vec::with_capacity(alternatives.len());
        for arm in alternatives {
            if arm.patterns.len() != signature.inputs.len() {
                return Err(self.error("a match pattern must cover every input"));
            }
            let mut items = Vec::new();
            for &i in &positions {
                let param = &signature.inputs[i];
                let Some(literal) = &arm.patterns[i] else {
                    items.push(CollectionPattern::Wildcard);
                    continue;
                };
                let PendingValue::Constant(index) =
                    self.value(module, literal, &param.kind, Destination::Argument)?
                else {
                    return Err(self.error("a scalar pattern must be constant"));
                };
                items.push(CollectionPattern::Equal(MatchPatternValue::Literal(index)));
            }
            let pattern = match items.as_slice() {
                _ if items
                    .iter()
                    .all(|item| matches!(item, CollectionPattern::Wildcard)) =>
                {
                    MatchPattern::Wildcard
                }
                [CollectionPattern::Equal(MatchPatternValue::Literal(index))] => {
                    MatchPattern::Literal(*index)
                }
                _ => MatchPattern::Structural(CollectionPattern::Tuple(items.into_boxed_slice())),
            };
            patterns.push(pattern);
        }
        let syntax = self.syntax;
        let program = self.program;
        let evaluate =
            |builder: &mut SemanticBuilder, emission: &mut Emission, expr: &Expr, guard: bool| {
                let mut frame = Scalars {
                    depth,
                    builder,
                    scope,
                    program,
                    syntax,
                    emission,
                };
                if guard {
                    frame.value(module, expr, &Kind::Bool, Destination::Operand)
                } else {
                    frame.value(module, expr, result, Destination::Return)
                }
            };
        // A pure match can remain a single control node. Ordered provider
        // sites must be graph nodes. Thread a live predicate through their
        // original arms and reuse the same guard and result emitter.
        let mut selected = Vec::new();
        if effectful {
            let yes = self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true));
            let no = self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(false));
            let PendingValue::Constant(id) = yes else {
                unreachable!()
            };
            let parent = self.emission.guard;
            let mut pending = parent.unwrap_or(yes);
            let mut prefix = self.emission.writes;
            let mut longest = prefix;
            for (arm, pattern) in alternatives.iter().zip(&patterns) {
                let matched =
                    self.builder
                        .conditional_edge(subject, pattern.clone(), pending, no, syntax)?;
                let mut guarded = |on, expr: &Expr, guard| {
                    self.emission.guard = Some(on);
                    self.builder.ordered_region(Region::Guard(on), syntax, |b| {
                        evaluate(b, self.emission, expr, guard)
                    })
                };
                let taken = if let Some(condition) = &arm.guard {
                    let test = guarded(matched, condition, true)?;
                    // Even a guard that returns a literal can have a prefix.
                    self.builder.conditional_edge(
                        matched,
                        MatchPattern::Literal(id),
                        test,
                        no,
                        syntax,
                    )?
                } else {
                    matched
                };
                // Only guard effects survive into a later arm. Result
                // effects are exclusive even for an open caller.
                prefix = self.emission.writes;
                self.emission.guard = Some(taken);
                let value = self
                    .builder
                    .ordered_region(Region::Guard(taken), syntax, |b| {
                        evaluate(b, self.emission, &arm.value, false)
                    })?;
                longest = longest.max(self.emission.writes);
                self.emission.writes = prefix;
                selected.push((taken, value));
                pending = self.builder.conditional_edge(
                    taken,
                    MatchPattern::Literal(id),
                    no,
                    pending,
                    syntax,
                )?;
            }
            self.emission.guard = parent;
            self.emission.writes = longest;
        }
        self.builder.begin_control_tree();
        let mut inputs = vec![subject];
        let mut captures = Vec::new();
        let mut arms = Vec::new();
        let mut output = None;
        for (i, (arm, pattern)) in alternatives.iter().zip(patterns).enumerate() {
            let pair = selected.get(i);
            // Retain the checked patterns and their exhaustiveness proof.
            // All guards and result expressions already have edges.
            let mut block = |guard: bool| {
                self.builder.control_block_with(
                    syntax,
                    &pattern,
                    &BTreeMap::new(),
                    subject,
                    &mut inputs,
                    &mut captures,
                    |builder| {
                        if let Some(&(taken, value)) = pair {
                            return Ok(if guard { taken } else { value });
                        }
                        let expr = if guard {
                            arm.guard.as_ref().unwrap()
                        } else {
                            &arm.value
                        };
                        evaluate(builder, self.emission, expr, guard)
                    },
                )
            };
            let guard = if arm.guard.is_some() {
                Some(block(true)?.0)
            } else {
                None
            };
            let (body, schema) = block(false)?;
            output = Some(schema);
            arms.push(PendingMatchArm {
                pattern,
                guard,
                body,
            });
        }
        let output = output.ok_or_else(|| self.error("empty function match"))?;
        let edge = self
            .builder
            .push_selected(None, inputs, captures, arms, output, self.syntax);
        Ok(edge)
    }
}
