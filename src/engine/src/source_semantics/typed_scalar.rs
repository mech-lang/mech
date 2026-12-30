//! Scalar specialization in the retained graph. A literal has no storage
//! until its receiving boundary is known. A stored value always has an edge,
//! even if its initializer is a constant.
use super::*;
use crate::draft16::Number;
use document_lowering::document_functions::RecursiveBindings;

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
        let edge = if src != target
            && src.interval.is_some()
            && (site != Destination::Argument || src.repr != target.repr)
        {
            self.builder.checked_numeric_edge(edge, src, self.syntax)?
        } else {
            edge
        };
        let edge = self
            .builder
            .numeric_conversion(edge, src, target, self.syntax)?;
        Ok(Scalar::stored(edge, target))
    }

    pub(super) fn checked_cast(
        &mut self,
        raw: PendingValue,
        cast: &crate::draft16::CheckedCast,
        explicit: bool,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        use crate::draft16::CastPlan;
        let plan = match &cast.plan {
            CastPlan::Convert(plan) => plan,
            CastPlan::PresentDynamic => return self.conform_optional(raw, &Kind::Dynamic),
            CastPlan::TupleRows => {
                let anchor = SourceSemanticAnchor::for_node(syntax);
                let target = crate::draft16::declared_type(&cast.result)
                    .map_err(|message| internal(anchor, message))?;
                let mut table = schema_draft_from_resolved::<SchemaDraft>(&target, anchor, &[])?;
                // Only the row count can be open. The projection builder
                // takes its actual extent from the checked tuple vector.
                if let SchemaBody::Table { rows, .. } = &mut table.body
                    && matches!(rows, CardinalitySpec::Exact(DimensionExpr::Parameter(_)))
                {
                    *rows = CardinalitySpec::Dynamic { upper_bound: None };
                    table.dimension_parameters = Box::new([]);
                }
                return self
                    .builder
                    .table_from_tuple_rows(raw, &table, syntax)?
                    .ok_or_else(|| self.error("missing tuple row vector"));
            }
            CastPlan::CollectSet => {
                // The ordinary set_row builder owns the iteration order and
                // creates the result-width witness for this execution.
                let target = SemanticBuilder::checked_payload_schema(&cast.result, syntax)?;
                return self.builder.conform_schema_draft(
                    raw,
                    &target,
                    syntax,
                    "source-semantics/incompatible-set-element-kind",
                    "cannot collect the set elements into the declared row",
                );
            }
        };
        let raw = if matches!(cast.result, Kind::String | Kind::Numeric(_))
            && matches!(&cast.source, Kind::Numeric(n) if n.repr.is_integer()
                && (n.interval.is_some() || cast.result == Kind::String))
        {
            self.builder.integer_storage(raw, syntax)?
        } else {
            raw
        };
        let declared = if matches!(cast.result, Kind::Map(..)) {
            Some(materialize_source_output_draft::<SchemaDraft>(
                &plan.target,
                &ResolvedOutputSchemaRule::DynamicMap,
                &[],
                SourceSemanticAnchor::for_node(syntax),
            )?)
        } else if explicit {
            Some(SemanticBuilder::checked_payload_schema(
                &cast.result,
                syntax,
            )?)
        } else {
            None
        };
        self.builder
            .apply_resolved_conversion(raw, plan, declared.as_ref(), syntax)
    }

    /// A binding, result, or parameter consumes its checked destination. The
    /// shape of the expression only determines which graph nodes to emit.
    pub(super) fn checked_value(
        &mut self,
        module: &Module,
        expr: &Expr,
        checked: &crate::draft16::CheckedValue,
    ) -> Result<PendingValue> {
        let mut edge = if let Some(cast) = checked.conversion.as_deref() {
            #[cfg(all(
                feature = "resident-artifact",
                feature = "convert",
                feature = "pure_text"
            ))]
            let start = self.builder.nodes.len();
            let raw = self.value(module, expr, &cast.source, checked.site)?;
            let stored = self.checked_cast(raw, cast, false, self.syntax)?;
            #[cfg(all(
                feature = "resident-artifact",
                feature = "convert",
                feature = "pure_text"
            ))]
            let stored = self.builder.fuse_private_grapheme_set(start, raw, stored);
            stored
        } else {
            self.value(module, expr, &checked.kind, checked.site)?
        };
        // Direct literal bindings declare the public domain used by later
        // arithmetic. Do not retag a live edge or a quantity with units.
        if matches!(edge, PendingValue::Constant(_))
            && let Kind::Numeric(k) = &checked.kind
            && k.unit.is_scalar()
            && let Some(bounds) = &k.interval
            && let Some(interval) = bounds.as_interval(&self.builder.schema_draft(edge)?.body)
        {
            edge = self.builder.integer_view(
                edge,
                &SchemaDraft {
                    body: SchemaBody::IntegerInterval(interval),
                    dimension_parameters: Box::new([]),
                },
                self.syntax,
            )?;
        }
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
        self.emission.remaining = self
            .emission
            .remaining
            .checked_sub(1)
            .ok_or_else(|| self.error("excessive expression specialization"))?;
        let (edge, kind) = match expr {
            Expr::Tag {
                name,
                checked,
                value,
                ..
            } => {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("missing tag constructor"))?;
                let payload = value
                    .as_deref()
                    .zip(plan.payload.as_ref())
                    .map(|(x, k)| self.value(module, x, k, Destination::Initializer))
                    .transpose()?;
                let edge = self.builder.pack_tag(
                    &plan.tag,
                    payload,
                    checked.source.as_ref().unwrap_or(self.syntax),
                    name,
                )?;
                let edge = if let Kind::Option(inner) = &plan.result {
                    self.conform_optional(edge, inner)?
                } else {
                    edge
                };
                (edge, &plan.result)
            }
            Expr::Literal(literal, site) => {
                let kind = site
                    .get()
                    .ok_or_else(|| self.error("missing scalar literal kind"))?;
                let syntax = site.source.as_ref().unwrap_or(self.syntax);
                (
                    self.builder.emit_scalar_literal(literal, syntax)?,
                    kind.as_ref(),
                )
            }
            Expr::Cast(key, _, site) => {
                let cast = site
                    .get()
                    .ok_or_else(|| self.error("missing checked local conversion"))?;
                let Some(Operand::Value(edge, source, _)) = self.scope.get(key.as_str()) else {
                    return Err(self.error(format!("missing checked value {key}")));
                };
                if *source != &cast.source {
                    return Err(self.error("local conversion source changed"));
                }
                let edge = self.read_retained(key, *edge)?;
                let syntax = site.source.as_ref().unwrap_or(self.syntax);
                let converted = self.checked_cast(edge, cast, true, syntax)?;
                (converted, &cast.result)
            }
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
            Expr::Field(..) | Expr::Index(..) | Expr::Axis(..) => self.select_cell(module, expr)?,
            Expr::Negate(inner, site) if !matches!(inner.as_ref(), Expr::Number(..)) => {
                self.lower_negation(module, inner, site)?
            }
            Expr::Match(input, arms, site) => {
                let checked = site
                    .get()
                    .ok_or_else(|| self.error("missing match decision"))?;
                let subject = self.value(module, input, &checked.subject, Destination::Operand)?;
                let inputs = checked.inputs(arms).iter().enumerate().collect::<Vec<_>>();
                let edge = Scalars {
                    depth: self.depth,
                    builder: self.builder,
                    scope: self.scope,
                    program: self.program,
                    syntax: site.source.as_ref().unwrap_or(self.syntax),
                    emission: self.emission,
                }
                .match_result(
                    module,
                    subject,
                    &inputs,
                    arms,
                    &checked.result,
                    checked.destination,
                    false,
                    checked.effectful,
                    checked.activation,
                )?;
                (edge, &checked.result)
            }
            Expr::Range(bounds, _, site) => {
                let checked = site
                    .get()
                    .ok_or_else(|| self.error("missing range decision"))?;
                let syntax = site.source.as_ref().unwrap_or(self.syntax);
                let Kind::Matrix(element, _) = &checked.result else {
                    return Err(self.error("a range must produce a matrix"));
                };
                let schema = builtin_schema_for_body(&self.cell_schema(element)?.body)
                    .ok_or_else(|| self.error("missing range element representation"))?;
                let bounds = bounds
                    .iter()
                    .map(|x| self.value(module, x, element, Destination::Initializer))
                    .collect::<Result<Vec<_>>>()?;
                let value =
                    self.builder
                        .emit_resolved_range(syntax, bounds, checked.terminal, schema)?;
                (value, &checked.result)
            }
            Expr::Binary(left, _, right, site) => {
                let checked = site
                    .get()
                    .ok_or_else(|| self.error("missing binary decision"))?;
                let operation = checked
                    .operation
                    .as_ref()
                    .ok_or_else(|| self.error("missing checked operation"))?;
                let syntax = site.source.as_ref().unwrap_or(self.syntax);
                let value = match operation {
                    CheckedOperation::WholeEquality(op, call) => self.checked_call(
                        module,
                        checked_operator_name(*op),
                        [left.as_ref(), right.as_ref()],
                        call,
                        None,
                        syntax,
                    )?,
                    CheckedOperation::DirectComparison(_) | CheckedOperation::Concatenate => {
                        let a = self.value(module, left, &checked.left, Destination::Operand)?;
                        let b = self.value(module, right, &checked.right, Destination::Operand)?;
                        if let CheckedOperation::DirectComparison(op) = operation {
                            self.builder.emit_resolved_comparison(*op, [a, b], syntax)?
                        } else {
                            self.builder.emit_string_concatenation(a, b, syntax)?
                        }
                    }
                    CheckedOperation::Arithmetic(..) | CheckedOperation::Comparison(..) => {
                        let a = self.arithmetic_operand(module, left, &checked.left)?;
                        let b = self.arithmetic_operand(module, right, &checked.right)?;
                        self.builder
                            .emit_numeric_pair(operation, [a.edge, b.edge], syntax)?
                    }
                };
                (value, &checked.result)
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
            (Expr::Fsm(layout, inputs, site), Kind::Dynamic) => {
                let kinds = site
                    .get()
                    .filter(|k| k.len() == inputs.len())
                    .ok_or_else(|| self.error("missing checked FSM operands"))?;
                let edges = inputs
                    .iter()
                    .zip(kinds.iter())
                    .map(|(expr, kind)| self.value(module, expr, kind, Destination::Argument))
                    .collect::<Result<Vec<_>>>()?;
                self.builder.emit_fsm(layout, edges)
            }
            (Expr::Key(name), Kind::Id) => Ok(self.builder.field_key(name)),
            (Expr::IndexLiteral(value), Kind::Index) => Ok(self
                .builder
                .constant(BuiltinSchema::Index, ValueDataDraft::Index(value.get()))),
            (Expr::Kind(value, data), _) if value.as_ref() == kind => {
                self.builder.emit_type_literal(kind, data, self.syntax)
            }
            (_, Kind::Option(payload)) => {
                let edge = if let Expr::Empty(checked, _) = expr {
                    // An absent value cannot witness a size, but its sibling
                    // can close an axis of the enclosing checked result.
                    if !checked
                        .get()
                        .is_some_and(|declared| declared.matches_size_specialization(kind))
                    {
                        return Err(self.error("empty literal destination changed"));
                    }
                    PendingValue::UnresolvedEmpty(SourceSemanticAnchor::for_node(
                        checked.source.as_ref().unwrap_or(self.syntax),
                    ))
                } else {
                    self.value(module, expr, payload, site)?
                };
                self.conform_optional(edge, payload)
            }
            _ if Scalar::representation(kind).is_some() => {
                let raw = self.numeric_literal(module, expr)?;
                Ok(self.convert_kind(module, raw, kind, site)?.edge())
            }
            _ => Scalars {
                depth: self.depth,
                scope: self.scope,
                builder: self.builder,
                program: self.program,
                syntax: expr.occurrence().unwrap_or(self.syntax),
                emission: self.emission,
            }
            .aggregate(module, expr, kind, site),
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

    /// A numeric occurrence has one producer, regardless of rank. A literal
    /// alone may be left open for the plan's contextual representation.
    pub(super) fn arithmetic_operand(
        &mut self,
        module: &Module,
        expr: &Expr,
        kind: &Kind,
    ) -> Result<Scalar> {
        if let Kind::Matrix(element, _) = kind {
            let edge = self.value(module, expr, kind, Destination::Operand)?;
            return Ok(Scalar::stored(edge, self.numeric(element)?));
        }
        let operand = match self.producer(module, expr)? {
            Some(value) => Scalar::binding(&value)
                .ok_or_else(|| self.error("missing checked arithmetic operand"))?,
            None => self.numeric_literal(module, expr)?,
        };
        if operand.nominal.is_some() {
            return Err(self.error("a nominal value cannot be used as a numeric operand"));
        }
        Ok(operand)
    }

    pub(super) fn compound_result(
        &mut self,
        left: PendingValue,
        right: Scalar,
        operation: &CheckedOperation,
    ) -> Result<Scalar> {
        let CheckedOperation::Arithmetic(_, plan) = operation else {
            return Err(self.error("missing checked compound operation"));
        };
        let kind = plan
            .result
            .kind()
            .ok_or_else(|| self.error("unresolved arithmetic result"))?;
        let edge =
            self.builder
                .emit_numeric_pair(operation, [Some(left), right.edge], self.syntax)?;
        Ok(Scalar::stored(edge, kind))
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

    fn numeric_literal(&mut self, module: &Module, expr: &Expr) -> Result<Scalar> {
        if let Some(literal) = expr
            .numeric_literal()
            .map_err(|e| e.into_source(self.syntax))?
        {
            let number = literal.number;
            let edge = if let Some(interval) = literal.interval {
                let value = crate::numeric_storage::data(&number)
                    .ok_or_else(|| self.error("missing integer literal"))?;
                Some(
                    self.builder
                        .constant_exact(SchemaBody::IntegerInterval(interval), value),
                )
            } else {
                None
            };
            return Ok(Scalar {
                number,
                edge,
                nominal: None,
            });
        }
        match expr {
            Expr::Number(n, Some(suffix), _) if matches!(suffix.as_ref(), Kind::Nominal { .. }) => {
                let raw = Scalar {
                    number: (**n).clone(),
                    edge: None,
                    nominal: None,
                };
                self.convert_kind(module, raw, suffix, Destination::Initializer)
            }
            _ => Err(self.error("missing numeric literal")),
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
                &req.access.operation,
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
        let (name, args, labels, site) = match expr {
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
            Expr::Call(name, args, layout, site) => (name, args.as_slice(), &layout.names, site),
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
            Some(labels),
            site.source.as_ref().unwrap_or(self.syntax),
        )?;
        let kind = call.collection_lift.as_ref().map_or_else(
            || call.sizes.returns.storage(&call.signature.result),
            |(_, output)| output.as_ref(),
        );
        Ok((edge, kind))
    }

    /// Lower each actual once in caller order. Only its converted edge
    /// crosses the boundary to the concrete checked body.
    pub(super) fn checked_call<'e>(
        &mut self,
        caller: &Module,
        name: &str,
        args: impl IntoIterator<Item = &'e Expr>,
        plan: &crate::draft16::CheckedCall,
        labels: Option<&[String]>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let target = Self::call_target(name, plan, self.scope);
        let values = plan.order.evaluate(args, |i, arg| {
            let param = plan
                .sizes
                .interval(i)
                .map_or(&plan.signature.inputs[i].kind, |p| &p.storage);
            if matches!(param, Kind::Context(_)) {
                let Expr::Name(key) = arg else {
                    return Err(self.error("expected a context argument"));
                };
                return self.context(caller, key);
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
                return Ok(target);
            }
            let from = &plan.inputs[i];
            let site = plan.conversions[i];
            if plan
                .collection_lift
                .as_ref()
                .is_some_and(|(input, _)| *input == i)
            {
                return Ok(Operand::Value(
                    self.value(caller, arg, from, site)?,
                    from,
                    None,
                ));
            }
            let edge = if matches!(param, Kind::Matrix(..)) {
                let raw = self.value(caller, arg, from, site)?;
                self.store_matrix(raw, from, param)?
            } else {
                self.value(caller, arg, param, site)?
            };
            // The checked argument has discharged the source refinement.
            // A plain integer formal (including a size witness or callback
            // parameter) must see the same physical lane on every branch.
            // Catalog operations compute their own output domains before
            // choosing a lane. Only source callees bind these formals.
            let edge = if matches!(plan.target, Dispatch::Linked(_) | Dispatch::Slot(_))
                && matches!(param, Kind::Numeric(n) if n.repr.is_integer() && n.interval.is_none())
            {
                self.builder.integer_storage(edge, syntax)?
            } else {
                edge
            };
            Ok(Operand::Value(edge, param, None))
        })?;
        if let Some((index, _)) = &plan.collection_lift {
            let i = *index;
            let Operand::Value(source, ..) = values[i] else {
                return Err(self.error("missing lifted collection edge"));
            };
            let cell = crate::draft16::CheckedCall::lift_element(&plan.inputs[i])
                .ok_or_else(|| self.error("missing lifted collection element"))?;
            let mut values = values;
            // Only the selected lane conversion and the scalar body belong
            // inside the generator. Other actuals are already captured.
            return self
                .builder
                .lift_collection(source, name, syntax, |builder, item| {
                    let mut body = Scalars {
                        builder,
                        program: self.program,
                        depth: self.depth,
                        syntax,
                        scope: self.scope,
                        emission: self.emission,
                    };
                    let param = &plan.signature.inputs[i].kind;
                    let item = body.receive_edge(
                        caller,
                        Operand::Value(item, cell, None),
                        param,
                        plan.conversions[i],
                    )?;
                    values[i] = Operand::Value(item, param, None);
                    body.invoke(name, plan, values, target, labels, syntax)
                });
        }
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
                        for name in &checked.inputs {
                            let kind = caller.declared_inputs.get(name).ok_or_else(|| {
                                internal(anchor, format!("missing declared machine port {name}"))
                            })?;
                            let schema = SemanticBuilder::checked_payload_schema(kind, node)?;
                            builder.input_schema_overrides.insert(name.clone(), schema);
                            let input = builder.input_for_name(name.clone(), node)?;
                            scope.insert(name.as_str(), Operand::Value(input, kind, None));
                        }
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
                        let members = child.tuple_bindings(caller, &checked.statement, &result)?;
                        for (name, member) in members {
                            let Operand::Value(selected, ..) = member else {
                                return Err(child.error("missing machine tuple member"));
                            };
                            child
                                .builder
                                .bindings
                                .insert(name.to_owned(), PendingBinding::Value(selected));
                        }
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
        self.invoke(name, plan, values, target, labels, syntax)
    }

    /// Projections are consumers of the statement result, never a second
    /// evaluation of the producer or a binding in the source namespace.
    pub(super) fn tuple_bindings<'a>(
        &mut self,
        module: &'a Module,
        statement: &'a Statement,
        tuple: &Operand<'a>,
    ) -> Result<Vec<(&'a str, Operand<'a>)>> {
        let Form::Destructure { names, .. } = &statement.form else {
            return Ok(Vec::new());
        };
        let Operand::Value(edge, kind, _) = tuple else {
            return Err(self.error("missing tuple producer"));
        };
        let kind = match *kind {
            Kind::Nominal { repr, .. } => repr.as_ref(),
            kind => kind,
        };
        let Kind::Tuple(fields) = kind else {
            return Err(self.error("missing tuple fields"));
        };
        self.emission.remaining = self
            .emission
            .remaining
            .checked_sub(names.len())
            .ok_or_else(|| self.error("excessive tuple specialization"))?;
        let mut bindings = Vec::with_capacity(names.len());
        for (ordinal, (name, site)) in names.iter().enumerate() {
            let checked = site
                .get()
                .ok_or_else(|| self.error("missing checked tuple binding"))?;
            let syntax = site.source.as_ref().unwrap_or(self.syntax);
            let external = (self.depth == 0 && module.external_definitions.contains(name))
                .then_some(name.as_str());
            let mut member = self
                .builder
                .destructured_member(*edge, ordinal, syntax, external)?;
            if checked.site == Destination::Return {
                member = self.receive_edge(
                    module,
                    Operand::Value(member, &fields[ordinal], None),
                    &checked.kind,
                    checked.site,
                )?;
            }
            bindings.push((name.as_str(), Operand::binding(member, checked)));
        }
        Ok(bindings)
    }

    /// Function bodies and machine arms share one receiver and one
    /// implementation of local updates. Only the enclosing control block
    /// decides where a binding lives and which edge becomes its result.
    pub(super) fn lexical_statement<'a>(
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
            Form::Evaluate(expr) | Form::Destructure { value: expr, .. } => (expr, None),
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
                    stmt.checked.get().map(|receiver| &receiver.kind),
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

    pub(super) fn invoke(
        &mut self,
        name: &str,
        plan: &crate::draft16::CheckedCall,
        values: Vec<Operand<'_>>,
        target: Option<Operand<'_>>,
        labels: Option<&[String]>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let inputs = || {
            values
                .iter()
                .map(|value| match value {
                    Operand::Value(edge, ..) => Ok(*edge),
                    _ => Err(self.error("invalid catalog argument")),
                })
                .collect::<Result<Vec<_>>>()
        };
        match &plan.target {
            Dispatch::IntervalMembership(test) => {
                return self.builder.checked_interval_membership(
                    &inputs()?,
                    &plan.inputs[0],
                    **test,
                    syntax,
                );
            }
            Dispatch::Fold(step) => {
                let [
                    Operand::Value(sequence, ..),
                    Operand::Value(seed, ..),
                    function,
                ] = values.as_slice()
                else {
                    return Err(self.error("missing fold input"));
                };
                let schema = self.builder.schema_draft_of(*seed)?;
                return self.builder.ordered_fold(
                    *sequence,
                    *seed,
                    &schema,
                    syntax,
                    |builder, state, index| {
                        let cell = builder.select_values(*sequence, vec![Some(index)], syntax)?;
                        let mut frame = Scalars {
                            builder,
                            depth: self.depth,
                            syntax,
                            scope: self.scope,
                            program: self.program,
                            emission: self.emission,
                        };
                        frame.invoke(
                            "sequence/fold",
                            step,
                            vec![
                                Operand::Value(state, &step.inputs[0], None),
                                Operand::Value(cell, &step.inputs[1], None),
                            ],
                            Some(function.clone()),
                            None,
                            syntax,
                        )
                    },
                );
            }
            Dispatch::Enumerate => {
                let [source] = inputs()?[..] else {
                    return Err(self.error("missing enumerate operand"));
                };
                return self.builder.enumerate_value(source, syntax);
            }
            Dispatch::Replace => {
                let [map, key, value] = inputs()?[..] else {
                    return Err(self.error("missing replacement operand"));
                };
                let (_, _, place) = self.builder.document_assignment_selection(
                    map,
                    vec![Some(key)],
                    syntax,
                    false,
                )?;
                return self.builder.emit_addressed_update(place, value, syntax);
            }
            Dispatch::Length => {
                let inputs = inputs()?;
                let [input] = inputs.as_slice() else {
                    return Err(self.error("unsupported collection intrinsic"));
                };
                return self.builder.sequence_length(*input, self.syntax);
            }
            Dispatch::Component(operation) => {
                let inputs = inputs()?;
                return self.builder.emit_component(
                    *operation,
                    inputs,
                    Some(self.cell_schema(&plan.signature.result)?.into()),
                    self.syntax,
                );
            }
            Dispatch::Catalog(call) => {
                let inputs = inputs()?;
                let name = call.binding.name();
                if !call
                    .binding
                    .available(self.builder.function_catalog.as_deref())
                {
                    return Err(SemanticBuilder::missing_export(name, syntax));
                }
                use mech_syntax::document::{NotOperationSyntax, OperatorSyntax, FactorSyntax};
                let (role, origin, detail) = if NotOperationSyntax::cast(syntax.clone()).is_some() {
                    ("unary", self.syntax, None)
                } else if OperatorSyntax::cast(syntax.clone()).is_some() {
                    ("operator", self.syntax, None)
                } else if FactorSyntax::cast(syntax.clone()).is_some() && name == TRANSPOSE_OPERATOR
                {
                    ("postfix", syntax, None)
                } else if labels.is_none() && matches!(name, HORIZONTAL_CONCAT | VERTICAL_CONCAT) {
                    ("matrix-row", syntax, None)
                } else {
                    let detail = labels.map(|names| {
                        let slots = if names.is_empty() {
                            ",".repeat(values.len().saturating_sub(1))
                        } else {
                            names.join(",")
                        };
                        format!("{name}({slots})")
                    });
                    ("call", syntax, detail)
                };
                return self.builder.emit_resolved_catalog_call(
                    name,
                    inputs,
                    &call.declaration,
                    &call.overload,
                    &call.rule,
                    &call.contract,
                    origin,
                    role,
                    detail,
                );
            }
            _ => {}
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
                let (bindings, arguments) = self.recursive_arguments(inputs)?;
                let edge =
                    self.builder
                        .emit_recursive_call(id, bindings, arguments, self.syntax)?;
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
            frame.inline_body(
                home,
                body,
                inputs,
                frame.depth + 1,
                Some(plan),
                captures,
                None,
            )
        };
        if summary.checks_before_return {
            self.ordered_value(invoke)
        } else {
            invoke(self)
        }
    }

    fn recursive_arguments(
        &self,
        inputs: CallInputs<'_>,
    ) -> Result<(RecursiveBindings, Vec<PendingValue>)> {
        let mut bindings = RecursiveBindings::default();
        let mut arguments = Vec::new();
        for (position, value) in inputs.values.iter().enumerate() {
            match value {
                Operand::Value(edge, ..) => arguments.push(*edge),
                Operand::Context { provider, name } => bindings.context(position, name, provider),
                Operand::Function(origin, Some(signature)) => {
                    bindings.callback(position, origin, signature);
                }
                _ => return Err(self.error("recursive callback needs a fixed function target")),
            }
        }
        arguments.extend(inputs.reads.iter().map(|(_, edge)| *edge));
        Ok((bindings, arguments))
    }

    // Formal axes are dimension witnesses. Equality obligations remain on
    // the caller and on the back edge, including after artifact decoding.
    pub(super) fn frame_schema(&self, kind: &Kind) -> Result<SchemaDraft> {
        SemanticBuilder::checked_frame_schema(kind, self.syntax)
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
            .filter(|p| !matches!(p.kind, Kind::Context(_) | Kind::Function(_)))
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
        let (bindings, arguments) = self.recursive_arguments(inputs)?;
        if arguments.len() != fields.len() || inputs.values.len() != params.len() {
            return Err(self.error("inconsistent recursive arguments"));
        }
        let result = self.frame_schema(&body.signature.result)?;
        let syntax = self.syntax;
        let error = |code, message| SourceSemanticError {
            code,
            message,
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        // A closed match re-enters at its subject, so only the current
        // arm's bindings are available. Only data parameters occupy subject
        // positions. Context and callback bindings stay outside the payload,
        // so a mixed signature needs the separate argument frame refreshed
        // on every visit, just like sampled reads and varying shapes.
        if let Body::Match(arms) = &body.body
            && inputs.reads.is_empty()
            && fields.len() == params.len()
            && !fields
                .iter()
                .any(|(_, schema)| function_argument_shape::keeps_recursive_declaration(schema))
        {
            for arm in arms {
                if let Some(parameter) = &arm.capture {
                    return Err(SourceSemanticError::recursive_capture(
                        &body.name,
                        parameter,
                        arm.parameters.source.as_ref().unwrap_or(syntax),
                    ));
                }
                if arm.parameters.get().is_none() {
                    return Err(self.error("missing recursive pattern bindings"));
                }
            }
            let packed = arguments.len() != 1;
            let subject = self.builder.pack_tuple(arguments, syntax)?;
            return self.builder.with_pattern_frame(
                id,
                result,
                subject,
                packed,
                Some(bindings),
                |builder, partial| {
                    Scalars {
                        builder,
                        program: self.program,
                        syntax,
                        depth: self.depth,
                        scope: &Scope::new(),
                        emission: self.emission,
                    }
                    .inline_body(
                        home,
                        body,
                        inputs,
                        self.depth + 1,
                        None,
                        None,
                        Some((subject, partial)),
                    )
                },
            );
        }
        self.builder.inline_function_body_frame(
            id,
            syntax,
            &fields,
            &arguments,
            syntax,
            result,
            &error,
            Some(bindings),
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
                        Operand::Context { .. } | Operand::Function(..) => Ok(argument.clone()),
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
        pattern_frame: Option<(PendingValue, bool)>,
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
        for source in &f.module_inputs {
            let (owner, stmt) = self
                .program
                .constant_source(module, *source)
                .map_err(|e| self.error(e))?;
            let mut declaration = Scalars {
                depth,
                builder: self.builder,
                scope: &scope,
                program: self.program,
                syntax: stmt.checked.source.as_ref().unwrap_or(self.syntax),
                emission: self.emission,
            };
            let (binding, result) = declaration.lexical_statement(owner, stmt, &scope)?;
            let members = declaration.tuple_bindings(owner, stmt, &result)?;
            scope.extend(members);
            if let Some(name) = binding {
                scope.insert(name, result);
            }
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
                let mut frame = Scalars {
                    depth,
                    builder: self.builder,
                    scope: &scope,
                    program: self.program,
                    syntax: self.syntax,
                    emission: self.emission,
                };
                let result = frame.function_match(
                    module,
                    &f.signature,
                    returns.storage(&f.signature.result),
                    arms,
                    call.is_some_and(|c| c.summary.writes != Bound::ZERO),
                    pattern_frame,
                )?;
                self.check_arguments(returns, args, Some(result))?;
                return Ok(result);
            }
        };
        let output = match f.outputs.as_slice() {
            [name] => Some(name.as_str()),
            _ => None, // Expression body, including a declared tuple of results.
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
            if callee.provider_update(module, stmt)?.is_some() {
                continue;
            }
            let (binding, result) = callee.lexical_statement(module, stmt, &scope)?;
            if (ordinal + 1 == statements.len() || binding.is_some() && output == binding)
                && let Operand::Value(edge, ..) = &result
            {
                // Check a named value before later statements use it. The
                // final expression can read the same edge without rechecking.
                if last != Some(*edge) {
                    callee.check_arguments(returns, args, Some(*edge))?;
                }
                last = Some(*edge);
            }
            let members = callee.tuple_bindings(module, stmt, &result)?;
            for (name, value) in &members {
                if output == Some(*name)
                    && let Operand::Value(edge, ..) = value
                {
                    callee.check_arguments(returns, args, Some(*edge))?;
                    last = Some(*edge);
                }
            }
            scope.extend(members);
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
    fn function_match(
        &mut self,
        module: &Module,
        signature: &crate::draft16::Signature,
        result: &Kind,
        alternatives: &[crate::draft16::Arm],
        effectful: bool,
        pattern_frame: Option<(PendingValue, bool)>,
    ) -> Result<PendingValue> {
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
                    .any(|a| a.fields().get(i).is_some_and(Option::is_some))
                {
                    return Err(self.error("expected a wildcard in a non-value position"));
                }
                continue;
            }
            let Some(Operand::Value(edge, ..)) = self.scope.get(name) else {
                return Err(self.error("missing checked match input"));
            };
            positions.push((i, &param.kind));
            arguments.push(*edge);
        }
        let (subject, partial) = match pattern_frame {
            Some(pair) => pair,
            None => {
                let subject = self.builder.pack_tuple(arguments, self.syntax)?;
                (subject, self.builder.partial_function_match(subject)?)
            }
        };
        self.match_result(
            module,
            subject,
            &positions,
            alternatives,
            result,
            Destination::Return,
            partial,
            effectful,
            false,
        )
    }

    /// Expression and function matches share pattern conversion, guard
    /// ordering and the graph's lazy arm blocks.
    fn match_result(
        &mut self,
        module: &Module,
        subject: PendingValue,
        positions: &[(usize, &Kind)],
        alternatives: &[crate::draft16::Arm],
        result: &Kind,
        destination: Destination,
        partial: bool,
        effectful: bool,
        activation: bool,
    ) -> Result<PendingValue> {
        use crate::{CollectionPattern, MatchPattern, MatchPatternValue};
        let mut inputs = ordered_effects::MatchInputs::new(subject);
        if activation {
            let trigger = self
                .emission
                .trigger
                .as_ref()
                .filter(|t| t.edge == subject)
                .ok_or_else(|| self.error("missing activation match trigger"))?;
            inputs.event = Some(trigger.name.clone());
        }
        let mut patterns = Vec::with_capacity(alternatives.len());
        for arm in alternatives {
            if let Some(plan) = arm.structural() {
                if effectful && !plan.bindings().is_empty() {
                    return Err(self.error("provider effects cannot capture structural bindings"));
                }
                let samples = plan
                    .samples()
                    .iter()
                    .map(|(expr, kind)| self.value(module, expr, kind, Destination::Argument))
                    .collect::<Result<Vec<_>>>()?;
                patterns.push(self.builder.emit_checked_pattern(
                    plan,
                    subject,
                    &samples,
                    &mut inputs,
                )?);
                continue;
            }
            if arm.binding().is_some() {
                let pattern = if effectful {
                    // A guarded provider region has the original selector
                    // in scope. Pure arms receive a local block parameter.
                    MatchPattern::Wildcard
                } else {
                    MatchPattern::Structural(CollectionPattern::Bind {
                        local: 0,
                        schema: self.builder.schema_draft_of(subject)?.as_ref().clone(),
                    })
                };
                patterns.push(pattern);
                continue;
            }
            let mut items = Vec::new();
            let mut bindings = arm
                .parameters
                .get()
                .into_iter()
                .flat_map(|p| p.iter())
                .enumerate()
                .peekable();
            for &(i, kind) in positions {
                if let Some((local, (_, name))) = bindings.next_if(|(_, (index, _))| *index == i) {
                    let schema = if matches!(arm.fields()[i], Some(Expr::Name(_))) {
                        let schema = self.builder.schema_draft_of(subject)?;
                        let SchemaBody::Tuple(fields) = &schema.body else {
                            return Err(self.error("missing tuple match subject"));
                        };
                        let field = fields
                            .get(i)
                            .ok_or_else(|| self.error("missing tuple field"))?;
                        schema_component(&schema, field)
                    } else {
                        let Some(Operand::Value(edge, ..)) = self.scope.get(name.as_str()) else {
                            return Err(self.error("missing checked arm input"));
                        };
                        self.builder.schema_draft_of(*edge)?.into_owned()
                    };
                    items.push(CollectionPattern::Bind {
                        local: local as u32,
                        schema,
                    });
                    continue;
                }
                let Some(literal) = arm.fields().get(i).and_then(Option::as_ref) else {
                    items.push(CollectionPattern::Wildcard);
                    continue;
                };
                let PendingValue::Constant(index) =
                    self.value(module, literal, kind, Destination::Argument)?
                else {
                    return Err(self.error("a scalar pattern must be constant"));
                };
                items.push(CollectionPattern::Equal(MatchPatternValue::Literal(index)));
            }
            if bindings.next().is_some() {
                return Err(self.error("unmatched parameter binding"));
            }
            let pattern = match items.as_slice() {
                [binding @ CollectionPattern::Bind { .. }] => {
                    MatchPattern::Structural(binding.clone())
                }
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
        let depth = self.depth;
        let scope = self.scope;
        let evaluate = |builder: &mut SemanticBuilder,
                        emission: &mut Emission,
                        arm: &crate::draft16::Arm,
                        payload: &[PendingValue],
                        expr: &Expr,
                        guard: bool| {
            let mut bound;
            let scope = if let Some(pattern) = arm.structural() {
                if payload.len() != pattern.bindings().len() {
                    return Err(internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "missing structural match bindings".into(),
                    ));
                }
                bound = scope.clone();
                for ((name, kind), edge) in pattern.bindings().iter().zip(payload) {
                    bound.insert(name, Operand::Value(*edge, kind, None));
                }
                &bound
            } else if let Some(name) = arm.binding() {
                let [(_, kind)] = positions else {
                    return Err(internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "missing match subject".into(),
                    ));
                };
                bound = scope.clone();
                let edge = if effectful {
                    subject
                } else {
                    payload.first().copied().ok_or_else(|| {
                        internal(
                            SourceSemanticAnchor::for_node(syntax),
                            "missing match arm binding".into(),
                        )
                    })?
                };
                bound.insert(name, Operand::Value(edge, kind, None));
                &bound
            } else if let Some(parameters) = arm.parameters.get().filter(|p| !p.is_empty()) {
                if payload.len() != parameters.len() {
                    return Err(internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "missing arm parameters".into(),
                    ));
                }
                bound = scope.clone();
                for ((i, name), edge) in parameters.iter().zip(payload) {
                    let Some((_, kind)) = positions.iter().find(|(slot, _)| slot == i) else {
                        return Err(internal(
                            SourceSemanticAnchor::for_node(syntax),
                            "missing arm input".into(),
                        ));
                    };
                    bound.insert(name, Operand::Value(*edge, kind, None));
                }
                &bound
            } else {
                scope
            };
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
                frame.value(module, expr, result, destination)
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
                        evaluate(b, self.emission, arm, &[], expr, guard)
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
                        evaluate(b, self.emission, arm, &[], &arm.value, false)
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
        let declared = match result {
            Kind::Set(_) => Some(self.frame_schema(result)?),
            Kind::Matrix(_, axes) if axes.iter().any(|axis| !matches!(axis, Size::Fixed(_))) => {
                Some(self.frame_schema(result)?)
            }
            _ => None,
        };
        self.builder.guarded_case_values(
            inputs,
            patterns
                .into_iter()
                .zip(alternatives.iter().map(|arm| arm.guard.is_some())),
            declared.as_ref(),
            partial,
            syntax,
            |builder, i, guard, payload, _| {
                // Effectful alternatives already have guarded graph edges.
                if let Some(&(taken, value)) = selected.get(i) {
                    return Ok(if guard { taken } else { value });
                }
                let arm = &alternatives[i];
                let expr = if guard {
                    arm.guard.as_ref().expect("guarded case")
                } else {
                    &arm.value
                };
                evaluate(builder, self.emission, arm, payload, expr, guard)
            },
        )
    }
}
