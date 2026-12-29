//! Scalar specialization in the retained graph. A literal has no storage
//! until its receiving boundary is known. A stored value always has an edge,
//! even if its initializer is a constant.
use super::*;
use crate::draft16::Number;

type Result<T> = std::result::Result<T, SourceSemanticError>;
pub(super) type Locals<'a> = BTreeMap<&'a str, Scalar>;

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

    pub(super) fn binding(
        edge: PendingValue,
        checked: &crate::draft16::CheckedValue,
    ) -> Option<Self> {
        let mut scalar = Self::declared(edge, &checked.kind)?;
        if let Some(number) = &checked.constant {
            scalar.number = *number.clone();
        }
        Some(scalar)
    }

    pub(super) fn declared(edge: PendingValue, kind: &Kind) -> Option<Self> {
        match kind {
            Kind::Numeric(k) => Some(Self::stored(edge, k)),
            Kind::Nominal { repr, .. } => {
                let Kind::Numeric(k) = repr.as_ref() else {
                    return None;
                };
                let mut scalar = Self::stored(edge, k);
                scalar.nominal = Some(Box::new(kind.clone()));
                Some(scalar)
            }
            _ => None,
        }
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
    pub(super) aggregates: Option<&'g Scope<'g>>,
    pub(super) builder: &'g mut SemanticBuilder,
    pub(super) program: &'g crate::draft16::Verified<'g>,
    pub(super) syntax: &'g SyntaxNode,
    pub(super) emission: &'g mut Emission,
}

impl Scalars<'_> {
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
        match kind {
            Kind::Nominal { repr, .. } => self.numeric(repr),
            _ => self.numeric(kind),
        }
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
        locals: &Locals<'_>,
        expr: &Expr,
        checked: &crate::draft16::CheckedValue,
        slots: &super::Slots<'_>,
    ) -> Result<PendingValue> {
        let edge = self.value(module, locals, expr, &checked.kind, checked.site, slots)?;
        let plan = &checked.witnesses;
        if plan.checks.is_empty() {
            return Ok(edge);
        }
        self.ordered_value(|frame| {
            let scope = frame.aggregates;
            frame.builder.require_extents(
                &plan.checks,
                |i| {
                    let name = plan.sources.get(i)?.0.as_str();
                    match scope.and_then(|scope| scope.get(name)) {
                        Some(Operand::Numeric(edge, _)) => Some(*edge),
                        _ => locals.get(name).map(|v| v.edge()),
                    }
                },
                Some(edge),
                frame.syntax,
            )?;
            Ok(edge)
        })
    }

    pub(super) fn value(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        kind: &Kind,
        site: Destination,
        slots: &super::Slots<'_>,
    ) -> Result<PendingValue> {
        match kind {
            Kind::Nominal { repr, .. }
                if matches!(
                    repr.as_ref(),
                    Kind::Matrix(..) | Kind::Record(_) | Kind::Table(..) | Kind::Tuple(_)
                ) =>
            {
                self.aggregate(module, locals, expr, kind, slots)
            }
            Kind::Bool => self.boolean(module, locals, expr, self.depth, slots),
            Kind::String => self.text(module, locals, expr, slots),
            Kind::Option(_) => self.optional_store(module, locals, expr, kind, site, slots),
            Kind::Atom(_)
            | Kind::Enum { .. }
            | Kind::Set(_)
            | Kind::Map(..)
            | Kind::Matrix(..)
            | Kind::Table(..)
            | Kind::Record(_)
            | Kind::Tuple(_) => self.aggregate(module, locals, expr, kind, slots),
            _ => {
                let raw = self.expression_in(module, locals, expr, self.depth, slots)?;
                Ok(self.convert_kind(module, raw, kind, site)?.edge())
            }
        }
    }

    fn text(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        slots: &super::Slots<'_>,
    ) -> Result<PendingValue> {
        let text = match expr {
            Expr::Text(text) => text.as_str(),
            Expr::Name(key) => {
                let Some(Operand::Numeric(edge, Kind::String)) =
                    self.aggregates.and_then(|scope| scope.get(key.as_str()))
                else {
                    return Err(self.error(format!("unknown text value {key}")));
                };
                return self.read_edge(module, key, *edge);
            }
            _ if expr.is_invocation() => {
                return Ok(self.invocation(module, locals, expr, slots)?.0);
            }
            Expr::Index(..) | Expr::Field(..) => {
                return Ok(self.select_cell(module, locals, expr, slots)?.0);
            }
            _ => return Err(self.error("unavailable text input")),
        };
        Ok(self.builder.constant(
            BuiltinSchema::String,
            ValueDataDraft::String(text.to_owned()),
        ))
    }

    pub(super) fn boolean(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        depth: usize,
        slots: &super::Slots<'_>,
    ) -> Result<PendingValue> {
        let (lhs, rhs, site) = match expr {
            Expr::Bool(b) => {
                return Ok(self
                    .builder
                    .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(*b)));
            }
            Expr::Name(key) => {
                if let Some(Operand::Numeric(edge, Kind::Bool)) =
                    self.aggregates.and_then(|scope| scope.get(key.as_str()))
                {
                    return self.read_edge(module, key, *edge);
                }
                return Err(self.error(format!("unknown Boolean {key}")));
            }
            _ if expr.is_invocation() => {
                return Ok(self.invocation(module, locals, expr, slots)?.0);
            }
            Expr::Index(..) | Expr::Field(..) => {
                let (edge, kind) = self.select_cell(module, locals, expr, slots)?;
                if *kind != Kind::Bool {
                    return Err(self.error("expected a Boolean cell"));
                }
                return Ok(edge);
            }
            Expr::Binary(lhs, _, rhs, site) => (lhs, rhs, site),
            _ => return Err(self.error("unsupported Boolean expression")),
        };
        let checked = site
            .get()
            .ok_or_else(|| self.error("missing comparison site"))?;
        if let Some(CheckedOperation::Equality(op)) = &checked.operation {
            let mut operand = |value: &Expr| match &checked.left {
                Kind::Bool => self.boolean(module, locals, value, depth, slots),
                _ => self.text(module, locals, value, slots),
            };
            let a = operand(lhs)?;
            let b = operand(rhs)?;
            return self
                .builder
                .emit_resolved_comparison(*op, [a, b], self.syntax);
        }
        let left = self.expression_in(module, locals, lhs, depth, slots)?;
        let right = self.expression_in(module, locals, rhs, depth, slots)?;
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
        locals: &Locals<'_>,
        inner: &Expr,
        site: &'a crate::draft16::UnarySite,
        slots: &super::Slots<'_>,
    ) -> Result<(PendingValue, &'a Kind)> {
        let plan = site
            .get()
            .ok_or_else(|| self.error("missing checked negation"))?;
        let operand = self.value(
            module,
            locals,
            inner,
            &plan.operand,
            Destination::Operand,
            slots,
        )?;
        let edge = self
            .builder
            .emit_negation(operand, site.source.as_ref().unwrap_or(self.syntax))?;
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

    pub(super) fn expression_in(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        depth: usize,
        slots: &super::Slots<'_>,
    ) -> Result<Scalar> {
        let depth = depth.max(self.depth);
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
            Expr::Index(..) | Expr::Field(..) => {
                let (cell, kind) = self.select_cell(module, locals, expr, slots)?;
                Scalar::declared(cell, kind).ok_or_else(|| self.error("a nonnumeric cell"))
            }
            Expr::Name(name) => {
                if let Some(value) = locals.get(name.as_str()) {
                    let mut value = value.clone();
                    if let Some(edge) = value.edge {
                        value.edge = Some(self.read_edge(module, name, edge)?);
                    }
                    return Ok(value);
                }
                if let Some((ctx, path)) = name.split_once('/')
                    && let Some(provider) = module.context_provider(ctx)
                    && let Some(canonical) = module.context_for_provider(provider)
                    && let Some(sample) = locals.get(format!("{canonical}/{path}").as_str())
                {
                    let mut current = sample.clone();
                    current.edge = Some(self.read_edge(module, name, sample.edge())?);
                    return Ok(current);
                }
                Err(self.error(format!("unknown scalar {name}")))
            }
            Expr::Negate(inner, site) => {
                let (edge, result) = self.lower_negation(module, locals, inner, site, slots)?;
                Ok(Scalar::stored(edge, self.numeric(result)?))
            }
            Expr::Binary(x, op, y, checked) => {
                let a = self.expression_in(module, locals, x, depth, slots)?;
                let b = self.expression_in(module, locals, y, depth, slots)?;
                if let Some(CheckedOperation::Arithmetic(operator, plan)) =
                    checked.get().and_then(|s| s.operation.as_ref())
                {
                    return self.lower_binary(a, b, *operator, plan);
                }
                Err(self.error(format!("missing checked arithmetic plan for {op}")))
            }
            _ if expr.is_invocation() && depth < 32 => {
                let (edge, result) = self.invocation(module, locals, expr, slots)?;
                Scalar::declared(edge, result)
                    .ok_or_else(|| self.error("a non-numeric call result used as a scalar"))
            }
            _ => Err(self.error("unsupported scalar expression or recursive call")),
        }
    }

    /// Native kernels receive no provider handles. Their sends are ordinary
    /// guarded graph sites with the same grants, ordinals and failure order
    /// as a source implementation. The result edge is evaluated only once.
    fn host_call(&mut self, host: &HostCallback, args: &[Operand<'_>]) -> Result<PendingValue> {
        let mut values = Vec::new();
        for arg in args {
            match arg {
                Operand::Numeric(edge, _) => values.push(*edge),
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
                    let Some(Operand::Numeric(edge, kind)) = args.get(index) else {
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
                aggregates: None,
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
        locals: &Locals<'_>,
        expr: &'a Expr,
        slots: &super::Slots<'_>,
    ) -> Result<(PendingValue, &'a Kind)> {
        let receiver;
        let (name, args, site) = match expr {
            Expr::Pipe {
                initial,
                count,
                callback,
                checked,
            } => {
                let repeat = checked
                    .get()
                    .ok_or_else(|| self.error("missing counted call"))?;
                let seed = self.value(
                    module,
                    locals,
                    initial,
                    &repeat.seed,
                    Destination::Operand,
                    slots,
                )?;
                let count = count.as_ref().try_map(|x| {
                    let kind = repeat
                        .counts
                        .as_ref()
                        .ok_or_else(|| self.error("missing count kind"))?;
                    self.value(module, locals, x, kind, Destination::Operand, slots)
                })?;
                let carrier = repeat.carrier();
                let schema = self.frame_schema(carrier)?;
                let syntax = checked.source.as_ref().unwrap_or(self.syntax);
                // A replaceable callee is an explicit argument of this
                // iteration. Freeze its current version outside the block,
                // just like a seed. No carrier can capture mutable state.
                let target = Self::call_target(callback, &repeat.step, slots, self.aggregates);
                let frozen;
                let target = match target {
                    Some(Operand::Selector(slot)) => {
                        frozen = Slot {
                            selected: self.builder.read_document_binding(
                                PendingBinding::Value(slot.selected),
                                syntax,
                            )?,
                            targets: slot.targets.clone(),
                        };
                        Some(Operand::Selector(&frozen))
                    }
                    other => other,
                };
                let result = self.builder.counted_application(
                    seed,
                    count,
                    Some(schema),
                    syntax,
                    |builder, edge| {
                        let mut body = Scalars {
                            builder,
                            program: self.program,
                            depth: self.depth,
                            syntax,
                            aggregates: self.aggregates,
                            emission: self.emission,
                        };
                        let step = &repeat.step;
                        let parameter = &step.signature.inputs[0].kind;
                        let argument = if let Some(raw) = Scalar::declared(edge, carrier) {
                            body.convert_kind(module, raw, parameter, step.conversions[0])?
                                .edge()
                        } else {
                            body.store_member(edge, carrier, parameter)?
                        };
                        let result = body.invoke(
                            callback,
                            step,
                            vec![Operand::Numeric(argument, parameter)],
                            target,
                        )?;
                        body.store_member(result, &step.signature.result, carrier)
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
        let edge = self.checked_call(module, name, args, call, locals, slots)?;
        Ok((edge, &call.signature.result))
    }

    /// Lower each actual once in caller order. Only its converted edge
    /// crosses the boundary to the concrete checked body.
    pub(super) fn checked_call(
        &mut self,
        caller: &Module,
        name: &str,
        args: &[Expr],
        plan: &crate::draft16::CheckedCall,
        locals: &Locals<'_>,
        slots: &super::Slots<'_>,
    ) -> Result<PendingValue> {
        let mut values = Vec::with_capacity(args.len());
        for (source, arg) in args.iter().enumerate() {
            let i = plan.order.parameter(source);
            let param = &plan.signature.inputs[i].kind;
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
                        self.aggregates,
                        locals,
                        self.syntax,
                    )?,
                    _ => plan.functions[i]
                        .as_deref()
                        .map(Operand::function)
                        .or_else(|| {
                            let Expr::Name(key) = arg else { return None };
                            slots
                                .get(key.as_str())
                                .map(Operand::Selector)
                                .or_else(|| self.aggregates?.get(key.as_str()).cloned())
                        })
                        .ok_or_else(|| self.error("missing checked function argument"))?,
                };
                values.push(target);
                continue;
            }
            let from = &plan.inputs[i];
            let site = plan.conversions[i];
            let edge = if matches!(param, Kind::Matrix(..)) {
                let raw = self.value(caller, locals, arg, from, site, slots)?;
                self.store_matrix(raw, from, param)?
            } else {
                self.value(caller, locals, arg, param, site, slots)?
            };
            values.push(Operand::Numeric(edge, param));
        }
        let target = Self::call_target(name, plan, slots, self.aggregates);
        self.invoke(name, plan, plan.order.bind(values), target)
    }

    fn call_target<'a>(
        name: &str,
        plan: &'a crate::draft16::CheckedCall,
        slots: &'a super::Slots<'a>,
        scope: Option<&'a Scope<'a>>,
    ) -> Option<Operand<'a>> {
        match &plan.target {
            Dispatch::Linked(id) => Some(Operand::Function(id, None)),
            Dispatch::Slot(_) => slots
                .get(name)
                .map(Operand::Selector)
                .or_else(|| scope.and_then(|s| s.get(name)).cloned()),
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
                    Operand::Numeric(edge, _) => Ok(*edge),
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
            let [Operand::Numeric(edge, _)] = values.as_slice() else {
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
            let edge = match self.aggregates.and_then(|scope| scope.get(path.as_str())) {
                Some(Operand::Numeric(edge, _)) => *edge,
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
                Operand::Selector(slot) => frame.selected_call(slot, plan, inputs),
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
        let (home, body, captures) = match target {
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
                (home, body, None)
            }
            Operand::Lambda(home, literal, closure) => {
                if !plan.signature.accepts(&literal.body.signature) {
                    return Err(self.error("incompatible checked lambda"));
                }
                (home, &literal.body, Some(*closure))
            }
            _ => return Err(self.error("missing callable body")),
        };
        let invoke = |frame: &mut Scalars<'_>| {
            frame.inline_body(home, body, inputs, frame.depth + 1, Some(plan), captures)
        };
        if matches!(&body.body, Body::Block(stmts) if stmts.iter().any(|s|matches!(s.form,Form::Assert(..))))
        {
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
                Operand::Numeric(edge, _) => Ok(*edge),
                _ => Err(self.error("recursive argument needs a runtime value")),
            })
            .chain(inputs.reads.iter().map(|(_, edge)| Ok(*edge)))
            .collect()
    }

    // Formal axes are dimension witnesses. Equality obligations remain on
    // the caller and on the back edge, including after artifact decoding.
    fn frame_schema(&self, kind: &Kind) -> Result<SchemaDraft> {
        match kind {
            Kind::Matrix(element, axes) => {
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
                            .map(|edge| Operand::Numeric(*edge, &p.kind))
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
                    aggregates: None,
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
                    aggregates: self.aggregates,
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
        let mut locals = Locals::new();
        let slots = Slots::new();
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
                aggregates: Some(&scope),
                program: self.program,
                syntax: stmt.checked.source.as_ref().unwrap_or(self.syntax),
                emission: self.emission,
            };
            let edge = declaration.checked_value(module, &locals, value, checked, &slots)?;
            scope.insert(name.as_str(), Operand::Numeric(edge, &checked.kind));
            if let Some(scalar) = Scalar::binding(edge, checked) {
                locals.insert(name.as_str(), scalar);
            }
        }
        if let Some(closure) = captures {
            scope.extend(closure.values);
            locals.extend(closure.numbers);
        }
        for (param, argument) in f.signature.inputs.iter().zip(args) {
            let key = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed function input"))?;
            scope.insert(key, argument.clone());
            if let Operand::Numeric(edge, _) = argument
                && let Some(value) = Scalar::declared(*edge, &param.kind)
            {
                locals.insert(key, value);
            }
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
            scope.insert(name, Operand::Numeric(*edge, kind));
            if let Some(value) = Scalar::declared(*edge, kind) {
                locals.insert(name, value);
            }
        }
        let mut last = None;
        let statements = match &f.body {
            Body::Block(statements) => statements,
            Body::Match(arms) => {
                let result = self.match_result(
                    module,
                    &f.signature,
                    &locals,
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
                aggregates: Some(&scope),
                program: self.program,
                syntax: stmt.checked.source.as_ref().unwrap_or(self.syntax),
                emission: self.emission,
            };
            if callee.provider_update(module, &locals, stmt, &slots)? {
                continue;
            }
            let (expr, binding) = match &stmt.form {
                Form::Function(function, site) => {
                    let literal = site
                        .get()
                        .ok_or_else(|| callee.error("unchecked local function"))?;
                    let target =
                        Operand::lambda(module, literal, Some(&scope), &locals, callee.syntax)?;
                    scope.insert(&function.name, target);
                    continue;
                }
                Form::Evaluate(expr) => (expr, None),
                Form::Define {
                    name,
                    mutable: false,
                    value,
                    ..
                } => (value, Some(name.as_str())),
                Form::Assert(label, condition) => {
                    let edge = callee.boolean(module, &locals, condition, depth, &slots)?;
                    callee
                        .builder
                        .lexical_assertion(edge, label.clone(), callee.syntax)?;
                    continue;
                }
                _ => return Err(callee.error("unsupported function-local update")),
            };
            let checked = stmt
                .checked
                .get()
                .ok_or_else(|| callee.error("missing checked function value"))?;
            if let Some(name) = binding
                && let Some(target) =
                    Operand::declared(module, stmt, expr, Some(&scope), &locals, callee.syntax)?
            {
                scope.insert(name, target);
                continue;
            }
            let edge = callee.checked_value(module, &locals, expr, checked, &slots)?;
            if f.output.as_deref() == binding
                && (binding.is_some() || ordinal + 1 == statements.len())
            {
                // A named result can be consumed by a subsequent statement.
                callee.check_arguments(returns, args, Some(edge))?;
                last = Some(edge);
            }
            if let Some(name) = binding {
                scope.insert(name, Operand::Numeric(edge, &checked.kind));
                if let Some(value) = Scalar::binding(edge, checked) {
                    locals.insert(name, value);
                }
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
        locals: &Locals<'_>,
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
            let Some(Operand::Numeric(edge, _)) = scope.get(name) else {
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
                let PendingValue::Constant(index) = self.value(
                    module,
                    locals,
                    literal,
                    &param.kind,
                    Destination::Argument,
                    &BTreeMap::new(),
                )?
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
                    aggregates: Some(scope),
                    program,
                    syntax,
                    emission,
                };
                if guard {
                    frame.boolean(module, locals, expr, depth, &BTreeMap::new())
                } else {
                    frame.value(
                        module,
                        locals,
                        expr,
                        &signature.result,
                        Destination::Return,
                        &BTreeMap::new(),
                    )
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
