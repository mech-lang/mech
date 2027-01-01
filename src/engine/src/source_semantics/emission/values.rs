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

pub(super) struct Emitter<'g> {
    pub(super) depth: usize,
    pub(super) scope: &'g Scope<'g>,
    pub(super) builder: &'g mut SemanticBuilder,
    pub(super) program: &'g crate::draft16::Verified<'g>,
    pub(super) syntax: &'g SyntaxNode,
    pub(super) emission: &'g mut Emission,
}

impl<'g> Emitter<'g> {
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
            CastPlan::TupleRows(columns) => {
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
                    .table_from_tuple_rows(raw, &table, columns, syntax)?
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

    /// Consume the exact checked inventory in arm order. No callback state
    /// or external replacement authority is created for a lexical choice.
    pub(super) fn selected_callback<'a>(
        &mut self,
        module: &Module,
        expr: &'a Expr,
        signature: &Signature,
    ) -> Result<Operand<'a>> {
        let Expr::Match(_, _, site) = expr else {
            return Err(self.error("missing checked callback alternatives"));
        };
        #[cfg(test)]
        let trace = crate::draft16::callback_probes::consuming(site);
        let choice = site
            .get()
            .and_then(|plan| plan.callback.as_ref())
            .ok_or_else(|| self.error("missing checked callback alternatives"))?;
        self.emission
            .budget
            .charge(Expansion::Sites(choice.targets.len()))
            .ok_or_else(|| self.error("excessive callback specialization"))?;
        let targets = choice
            .targets
            .iter()
            .map(|target| Target::Source(&target.origin, Some(&target.signature)))
            .collect::<Arc<[_]>>();
        #[cfg(test)]
        trace.finish_lookup();
        let (selected, _) = self.expression_match(module, expr, Some(signature))?;
        #[cfg(test)]
        if let PendingValue::Node(node) = selected {
            trace.emitted(node, targets.iter().map(|target| match target {
                Target::Source(origin, Some(signature)) => (*origin, *signature),
                _ => panic!("lexical callback lost its specialization"),
            }));
        }
        Ok(Operand::Selector(Slot {
            selected,
            targets,
            replacements: None,
        }))
    }

    fn expression_match<'a>(
        &mut self,
        module: &Module,
        expr: &'a Expr,
        target: Option<&Signature>,
    ) -> Result<(PendingValue, &'a Kind)> {
        let Expr::Match(input, arms, site) = expr else {
            return Err(self.error("missing match expression"));
        };
        let checked = site
            .get()
            .ok_or_else(|| self.error("missing match decision"))?;
        let output = match (target, &checked.result) {
            (Some(slot), Kind::Function(actual)) if !checked.activation && slot.accepts(actual) => {
                invocation::MatchYield::Target
            }
            (Some(_), _) | (None, Kind::Function(_)) => {
                return Err(self.error("missing checked callback selection"));
            }
            (None, kind) => invocation::MatchYield::Value(kind, checked.destination),
        };
        let subject = self.value(module, input, &checked.subject, Destination::Operand)?;
        let inputs = checked.inputs(arms).iter().enumerate().collect::<Vec<_>>();
        let edge = Emitter {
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
            output,
            false,
            checked.effectful,
            checked.activation,
        )?;
        Ok((edge, &checked.result))
    }

    /// These expressions already have a checked source kind. Resolve the
    /// producer once, independently of the type or presence of its receiver.
    fn producer<'a>(&mut self, module: &Module, expr: &'a Expr) -> Result<Option<Operand<'a>>>
    where
        'g: 'a,
    {
        self.emission
            .budget
            .charge(Expansion::Operand)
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
            Expr::Match(..) => self.expression_match(module, expr, None)?,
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
                #[cfg(test)]
                crate::draft16::decision_probes::operation(site, value.test_emission());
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
            (Expr::Kind(site), _) if site.get().is_some_and(|literal| literal.kind() == kind) => {
                let literal = site
                    .get()
                    .ok_or_else(|| self.error("missing checked type literal"))?;
                self.builder.emit_type_literal(literal, self.syntax)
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
            _ => Emitter {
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

    pub(super) fn receive_edge(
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
}
