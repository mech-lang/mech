//! Scalar specialization in the retained graph. A literal has no storage
//! until its receiving boundary is known. A stored value always has an edge,
//! even if its initializer is a constant.
use super::*;
use crate::draft16::{Number, Unit};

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

    pub(super) fn set_edge(&mut self, edge: PendingValue) {
        self.edge = Some(edge);
    }

    pub(super) fn edge(&self) -> PendingValue {
        self.edge.expect("converted scalar has an artifact edge")
    }
}

pub(super) struct Scalars<'g> {
    pub(super) depth: usize,
    pub(super) aggregates: Option<&'g Scope<'g>>,
    pub(super) builder: &'g mut SemanticBuilder,
    pub(super) program: &'g crate::draft16::Verified<'g>,
    pub(super) syntax: &'g SyntaxNode,
    pub(super) remaining: &'g mut usize,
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

    pub(super) fn schema(&self, repr: Repr) -> Result<BuiltinSchema> {
        repr.builtin()
            .and_then(builtin_schema)
            .ok_or_else(|| self.error("unsupported scalar representation"))
    }

    pub(super) fn scalar_schema(&self, repr: Repr) -> SchemaDraft {
        SchemaDraft {
            body: crate::numeric_storage::schema(repr),
            dimension_parameters: Box::new([]),
        }
    }

    fn constant(&mut self, n: &Number) -> Result<PendingValue> {
        let k = n
            .kind()
            .ok_or_else(|| self.error("undetermined literal representation"))?;
        let data = crate::numeric_storage::data(n)
            .ok_or_else(|| self.error("magnitude outside the scalar representation"))?;
        Ok(self
            .builder
            .constant_exact(crate::numeric_storage::schema(k.repr), data))
    }

    pub(super) fn scale(&mut self, from: &Unit, to: &Unit) -> Result<[PendingValue; 2]> {
        let scale = from.scale() / to.scale();
        let port = |i| {
            u64::try_from(i).map_err(|_| self.error("unit scale exceeds the portable u64 ratio"))
        };
        let (n, d) = (port(scale.numer())?, port(scale.denom())?);
        Ok([n, d].map(|x| {
            self.builder
                .constant(BuiltinSchema::U64, ValueDataDraft::U64(x))
        }))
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

    pub(super) fn rescale_f64(
        &mut self,
        edge: PendingValue,
        [n, d]: [PendingValue; 2],
    ) -> Result<PendingValue> {
        let schema = self.builder.schema_draft_of(edge)?;
        Ok(self.builder.emit_with_schema_draft(
            "core/rescale-f64",
            vec![edge, n, d],
            schema,
            self.syntax,
            "conversion",
            None,
        ))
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
        let Some(mut edge) = value.edge else {
            let edge = self.constant(&converted)?;
            return Ok(Scalar::stored(edge, target));
        };
        let src = value
            .number
            .kind()
            .ok_or_else(|| self.error("untyped scalar edge"))?;
        if (src.repr.is_complex() || target.repr.is_complex())
            && (src.repr != target.repr || src.unit != target.unit)
        {
            let [n, d] = self.scale(&src.unit, &target.unit)?;
            let schema = self.scalar_schema(target.repr);
            edge = self.builder.emit_with_schema_draft(
                "core/complex-convert",
                vec![edge, n, d],
                schema,
                self.syntax,
                "conversion",
                None,
            );
            return Ok(Scalar::stored(edge, target));
        }
        let checked_bounds = target.interval.is_some()
            && !target
                .bounds()
                .zip(src.bounds())
                .is_some_and(|(t, s)| s.is_subset_of(&t) && src.unit == target.unit);
        if target.repr.is_integer() && (checked_bounds || src.unit != target.unit) {
            if !(src.repr.is_integer() || src.repr == Repr::R64) {
                return Err(self.error("unsupported live floating scale to refined integer"));
            }
            let schema = self.schema(target.repr)?;
            let bounds = target
                .bounds()
                .ok_or_else(|| self.error("missing integer domain"))?;
            let [n, d] = self.scale(&src.unit, &target.unit)?;
            edge = self.builder.checked_integer_edge(
                edge,
                builtin_schema_draft(schema),
                bounds,
                [n, d],
                self.syntax,
            )?;
            return Ok(Scalar::stored(edge, target));
        }
        if src.unit != target.unit {
            let [n, d] = self.scale(&src.unit, &target.unit)?;
            edge = match (src.repr, target.repr) {
                (Repr::F64, Repr::F64) => self.rescale_f64(edge, [n, d])?,
                (from, to)
                    if to.is_float()
                        || (to == Repr::R64 && (from.is_integer() || from == Repr::R64)) =>
                {
                    let one = self
                        .builder
                        .constant(BuiltinSchema::U64, ValueDataDraft::U64(1));
                    self.builder.emit(
                        "core/quantity-ratio",
                        vec![edge, one, n, d],
                        self.schema(target.repr)?,
                        self.syntax,
                        "conversion",
                        None,
                    )
                }
                _ => return Err(self.error("unsupported live quantity conversion")),
            };
        } else if src.repr != target.repr {
            let schema = self.schema(target.repr)?;
            edge = self
                .builder
                .require_whole_store(edge, &schema_body(schema), self.syntax)?;
            edge = self.builder.emit(
                "convert/kind",
                vec![edge],
                schema,
                self.syntax,
                "implicit-conversion",
                Some(format!("target={}", target.repr.name())),
            );
            edge = self.builder.require_finite(edge, self.syntax)?;
        }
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
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let edge = self.value(module, locals, expr, &checked.kind, checked.site, slots)?;
        let plan = &checked.witnesses;
        if plan.checks.is_empty() {
            return Ok(edge);
        }
        let inputs = plan
            .sources
            .iter()
            .map(|name| {
                if let Some(Operand::Numeric(edge, _)) =
                    self.aggregates.and_then(|scope| scope.get(name.as_str()))
                {
                    Ok(*edge)
                } else {
                    locals
                        .get(name.as_str())
                        .map(|v| v.edge())
                        .ok_or_else(|| self.error("missing checked size witness"))
                }
            })
            .collect::<Result<Vec<_>>>()?;
        self.ordered_value(|frame| {
            frame.check_extents(&plan.checks, &inputs, Some(edge))?;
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
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        match kind {
            Kind::Nominal { repr, .. }
                if matches!(
                    repr.as_ref(),
                    Kind::Matrix(..) | Kind::Record(_) | Kind::Table(..)
                ) =>
            {
                self.aggregate(module, locals, expr, kind, slots)
            }
            Kind::Bool => self.boolean(module, locals, expr, self.depth, slots),
            Kind::Option(_) => self.optional_store(module, locals, expr, kind, site, slots),
            Kind::Matrix(..) | Kind::Table(..) | Kind::Record(_) => {
                self.aggregate(module, locals, expr, kind, slots)
            }
            _ => {
                let raw = self.expression_in(module, locals, expr, self.depth, slots)?;
                Ok(self.convert_kind(module, raw, kind, site)?.edge())
            }
        }
    }

    pub(super) fn boolean(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        depth: usize,
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let (lhs, op, rhs, site) = match expr {
            Expr::Bool(b) => {
                return Ok(self
                    .builder
                    .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(*b)));
            }
            Expr::Name(key) => {
                if let Some(Operand::Numeric(edge, Kind::Bool)) =
                    self.aggregates.and_then(|scope| scope.get(key.as_str()))
                {
                    return Ok(*edge);
                }
                if let Some(b) = module.capture(key).and_then(|v| v.boolean()) {
                    return Ok(self
                        .builder
                        .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(b)));
                }
                return Err(self.error(format!("unknown Boolean {key}")));
            }
            Expr::Call(name, args, checked) => {
                let plan = checked
                    .get()
                    .ok_or_else(|| self.error("missing Boolean call plan"))?;
                return self.checked_call(module, name, args, plan, locals, slots);
            }
            Expr::Index(..) | Expr::Field(..) => {
                let (edge, kind) = self.select_cell(module, locals, expr, slots)?;
                if *kind != Kind::Bool {
                    return Err(self.error("expected a Boolean cell"));
                }
                return Ok(edge);
            }
            Expr::Binary(lhs, op, rhs, site) => (lhs, op, rhs, site),
            _ => return Err(self.error("unsupported Boolean expression")),
        };
        if let Some(checked) = site.get()
            && matches!(checked.left, Kind::Bool | Kind::String)
            && matches!(op.as_str(), "==" | "!=")
        {
            let mut operand = |value: &Expr| match &checked.left {
                Kind::Bool => self.boolean(module, locals, value, depth, slots),
                _ => match value {
                    Expr::Text(s) => Ok(self
                        .builder
                        .constant(BuiltinSchema::String, ValueDataDraft::String(s.clone()))),
                    Expr::Name(key) if let Some(s) = module.capture(key).and_then(|v| v.text()) => {
                        Ok(self
                            .builder
                            .constant(BuiltinSchema::String, ValueDataDraft::String(s.into())))
                    }
                    _ => Err(self.error("unavailable text comparison input")),
                },
            };
            let a = operand(lhs)?;
            let b = operand(rhs)?;
            let op = if op == "==" {
                CanonicalOperator::EqualTo
            } else {
                CanonicalOperator::NotEqual
            };
            return self.builder.emit_operator(op, a, b, self.syntax);
        }
        let left = self.expression_in(module, locals, lhs, depth, slots)?;
        let right = self.expression_in(module, locals, rhs, depth, slots)?;
        if left.nominal.is_some() || right.nominal.is_some() {
            return Err(self.error("a nominal value cannot be compared as a number"));
        }
        let Some(CheckedOperation::Comparison(comparison)) =
            site.get().and_then(|p| p.operation.as_ref())
        else {
            return Err(self.error("missing numeric comparison plan"));
        };
        let (a, b) = (&comparison.left, &comparison.right);
        let x = match left.edge {
            Some(edge) => edge,
            None => self.constant(a)?,
        };
        let y = match right.edge {
            Some(edge) => edge,
            None => self.constant(b)?,
        };
        if let (Some(a), Some(b)) = (a.kind(), b.kind())
            && a.unit == b.unit
            && a.repr == b.repr
            && a.repr.is_integer()
        {
            let operation = match op.as_str() {
                "<" => CanonicalOperator::LessThan,
                ">" => CanonicalOperator::GreaterThan,
                "<=" | "≤" => CanonicalOperator::LessThanEqual,
                ">=" | "≥" => CanonicalOperator::GreaterThanEqual,
                "==" | "=" => CanonicalOperator::EqualTo,
                "!=" | "≠" => CanonicalOperator::NotEqual,
                _ => return Err(self.error("unknown comparison")),
            };
            return self.builder.emit_operator(operation, x, y, self.syntax);
        }
        let [n, d] = self.scale(&a.kind().unwrap().unit, &b.kind().unwrap().unit)?;
        if a.kind().unwrap().repr.is_complex() || b.kind().unwrap().repr.is_complex() {
            let op = match op.as_str() {
                "==" | "=" => "core/complex-equal",
                "!=" | "≠" => "core/complex-not-equal",
                _ => return Err(self.error("unsupported ordering on complex components")),
            };
            return Ok(self.builder.emit(
                op,
                vec![x, y, n, d],
                BuiltinSchema::Bool,
                self.syntax,
                "operator",
                None,
            ));
        }
        let mask = match op.as_str() {
            "<" => 1,
            "==" | "=" => 2,
            "<=" | "≤" => 3,
            ">" => 4,
            "!=" | "≠" => 5,
            ">=" | "≥" => 6,
            _ => return Err(self.error("unknown comparison")),
        };
        let mask = self
            .builder
            .constant(BuiltinSchema::U64, ValueDataDraft::U64(mask));
        Ok(self.builder.emit(
            "core/quantity-compare",
            vec![x, y, mask, n, d],
            BuiltinSchema::Bool,
            self.syntax,
            "operator",
            None,
        ))
    }

    pub(super) fn verify_catalog(&self, op: &str) -> Result<()> {
        let declared = self.builder.export_declaration(op, self.syntax)?;
        self.builder
            .verify_checked_declaration(op, &declared, self.syntax)
    }

    /// Traverse either one magnitude or a whole edge with the conversions
    /// already chosen at this occurrence. A scatter can reuse the right step
    /// without ever gathering (and freezing) its left-hand side.
    pub(super) fn planned_operand(
        &mut self,
        input: Scalar,
        resolved: &Number,
        step: mech_core::type_system::quantity::OperandStep,
        result: &NumericKind,
    ) -> Result<PendingValue> {
        use mech_core::type_system::quantity::OperandStep;
        let kind = resolved
            .kind()
            .ok_or_else(|| self.error("unresolved arithmetic input"))?;
        if input.nominal.is_some() {
            return Err(self.error("a nominal value cannot be used as a numeric operand"));
        }
        let target = match step {
            OperandStep::Keep => {
                return match input.edge {
                    Some(edge) => Ok(edge),
                    None => self.constant(resolved),
                };
            }
            OperandStep::Scale => result.clone(),
            OperandStep::Promote(repr) => {
                NumericKind::new(repr, kind.unit.clone()).map_err(|e| self.error(e))?
            }
        };
        let Some(edge) = input.edge else {
            let n = resolved
                .convert(&target, Destination::Operand)
                .map_err(|e| self.error(e))?;
            return self.constant(&n);
        };
        if matches!(
            self.builder.schema_draft_of(edge)?.body,
            SchemaBody::Matrix { .. }
        ) {
            return self.convert_lanes(edge, kind, &target, Destination::Operand);
        }
        Ok(self.convert(input, &target, Destination::Operand)?.edge())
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
        let l = self.planned_operand(left, &plan.left, plan.steps[0], k)?;
        let r = self.planned_operand(right, &plan.right, plan.steps[1], k)?;
        if k.repr.is_complex()
            || (operator == CanonicalOperator::Divide && k.repr == Repr::R64)
            || !plan.residual.is_scalar()
        {
            let scale = self.scale(&plan.residual, &Unit::one())?;
            for edge in [l, r] {
                if matches!(
                    self.builder.schema_draft_of(edge)?.body,
                    SchemaBody::Matrix { .. }
                ) {
                    let axes = self.matrix_axes(edge)?;
                    if matches!(
                        self.builder.schema_draft_of(r)?.body,
                        SchemaBody::Matrix { .. }
                    ) && self.matrix_axes(r)? != axes
                    {
                        return Err(self.error("matrix shape mismatch"));
                    }
                    let result = self.map_fixed(&axes, k.repr, |frame, i| {
                        let a = frame.lane_edge(l, i)?;
                        let b = frame.lane_edge(r, i)?;
                        frame.emit_quantity_lane(operator, [a, b], k, scale)
                    })?;
                    return Ok(Scalar::stored(result, k));
                }
            }
            let edge = self.emit_quantity_lane(operator, [l, r], k, scale)?;
            return Ok(Scalar::stored(edge, k));
        }
        let edge = self.builder.emit_resolved_arithmetic(
            operator,
            [l, r],
            self.schema(k.repr)?,
            self.syntax,
        )?;
        Ok(Scalar::stored(edge, k))
    }

    /// Both ports already have their arithmetic representations and scales.
    /// A lane can apply only the operation's residual scale. It has no access
    /// to the operand conversion steps, which may have rounded their inputs.
    fn emit_quantity_lane(
        &mut self,
        operator: CanonicalOperator,
        operands: [PendingValue; 2],
        result: &NumericKind,
        scale: [PendingValue; 2],
    ) -> Result<PendingValue> {
        if result.repr.is_complex() {
            return self.builder.emit_complex_operation(
                operator_name(operator).0,
                operands,
                Some(scale),
                self.scalar_schema(result.repr).into(),
                self.syntax,
                "operator",
                None,
            );
        }
        let operation = if operator == CanonicalOperator::Multiply {
            "core/quantity-product"
        } else {
            "core/quantity-ratio"
        };
        Ok(self.builder.emit(
            operation,
            vec![operands[0], operands[1], scale[0], scale[1]],
            self.schema(result.repr)?,
            self.syntax,
            "operator",
            None,
        ))
    }

    pub(super) fn expression_in(
        &mut self,
        module: &Module,
        locals: &Locals<'_>,
        expr: &Expr,
        depth: usize,
        slots: &super::tick::Slots<'_>,
    ) -> Result<Scalar> {
        let depth = depth.max(self.depth);
        *self.remaining = self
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
            Expr::Project(name, member, site) => {
                let plan = site
                    .get()
                    .ok_or_else(|| self.error("missing checked projection"))?;
                let args = [Expr::Name(name.clone())];
                let edge = self.checked_call(module, member, &args, plan, locals, slots)?;
                Scalar::declared(edge, &plan.signature.result)
                    .ok_or_else(|| self.error("a non-numeric projection used as a scalar"))
            }
            Expr::Name(name) => {
                if let Some(value) = locals.get(name.as_str()) {
                    return Ok(value.clone());
                }
                if let Some((ctx, path)) = name.split_once('/')
                    && let Some(provider) = module.context_provider(ctx)
                    && let Some(canonical) = module.context_for_provider(provider)
                    && let Some(sample) = locals.get(format!("{canonical}/{path}").as_str())
                {
                    return Ok(sample.clone());
                }
                if depth > 0
                    && let Some(capture) = module.capture(name)
                    && let Kind::Numeric(_) = capture.kind()
                    && let Some(number) = capture.number()
                {
                    return Ok(Scalar {
                        number: number.clone(),
                        edge: Some(self.constant(number)?),
                        nominal: None,
                    });
                }
                Err(self.error(format!("unknown scalar {name}")))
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
            Expr::Call(name, args, plan) if depth < 32 => {
                if let Some(slot) = slots.get(name.as_str()) {
                    let call = plan
                        .get()
                        .ok_or_else(|| self.error("an unchecked callback"))?;
                    return slot.call(self, module, locals, args, depth + 1, slots, call);
                }
                let plan = plan
                    .get()
                    .ok_or_else(|| self.error(format!("missing checked call {name}")))?;
                let edge = self.checked_call(module, name, args, plan, locals, slots)?;
                Scalar::declared(edge, &plan.signature.result)
                    .ok_or_else(|| self.error("a non-numeric call result used as a scalar"))
            }
            _ => Err(self.error("unsupported scalar expression or recursive call")),
        }
    }

    /// Replaceable slots have already admitted each concrete target. Their
    /// argument edges belong to the caller, outside the selected arm.
    pub(super) fn slot_target(
        &mut self,
        caller: &Module,
        origin: &str,
        args: &[Scalar],
        depth: usize,
    ) -> Result<Scalar> {
        let (module, f) = self
            .program
            .resolve(origin, None)
            .map_err(|e| self.error(e))?;
        let mut values = Vec::with_capacity(args.len());
        for (param, arg) in f.signature.inputs.iter().zip(args) {
            values.push(Operand::Numeric(
                self.convert_kind(caller, arg.clone(), &param.kind, Destination::Argument)?
                    .edge(),
                &param.kind,
            ));
        }
        let edge = self.inline_body(module, f, &values, depth, &[], None)?;
        Scalar::declared(edge, &f.signature.result)
            .ok_or_else(|| self.error("non-numeric callback result"))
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
        slots: &super::tick::Slots<'_>,
    ) -> Result<PendingValue> {
        let mut values = Vec::with_capacity(args.len());
        for (i, arg) in args.iter().enumerate() {
            let param = &plan.signature.inputs[i].kind;
            if matches!(param, Kind::Function(..)) {
                let target = match arg {
                    Expr::Lambda(_, _, site) => Operand::Lambda(
                        caller,
                        site.get()
                            .ok_or_else(|| self.error("missing checked lambda"))?,
                    ),
                    _ => plan.functions[i]
                        .as_deref()
                        .map(Operand::Function)
                        .or_else(|| {
                            let Expr::Name(key) = arg else { return None };
                            self.aggregates?.get(key.as_str()).copied()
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
        if matches!(plan.target, Dispatch::Catalog(_) | Dispatch::Component(_)) {
            let inputs = values
                .iter()
                .map(|value| match value {
                    Operand::Numeric(edge, _) => Ok(*edge),
                    _ => Err(self.error("invalid catalog argument")),
                })
                .collect::<Result<Vec<_>>>()?;
            if let (Dispatch::Catalog("sequence/length"), [row]) = (&plan.target, inputs.as_slice())
            {
                return self.builder.sequence_length(*row, self.syntax);
            }
            let result = self.numeric(&plan.signature.result)?;
            let output = self.scalar_schema(result.repr);
            let op = match plan.target {
                Dispatch::Component(operation) => {
                    return self.builder.emit_component(
                        operation,
                        inputs,
                        Some(output.into()),
                        self.syntax,
                    );
                }
                Dispatch::Catalog(op) => op,
                _ => unreachable!(),
            };
            self.verify_catalog(op)?;
            return self.builder.emit_checked_operation(
                op,
                inputs,
                output,
                self.syntax,
                "call",
                None,
            );
        }
        if plan.target == Dispatch::Constructor {
            let [Operand::Numeric(edge, _)] = values.as_slice() else {
                return Err(self.error("invalid constructor input"));
            };
            self.check_arguments(&plan.sizes.inputs, &values, None)?;
            self.check_arguments(&plan.sizes.returns, &values, Some(*edge))?;
            return Ok(*edge);
        }
        let target = match &plan.target {
            Dispatch::Linked(id) => Some(Operand::Function(id)),
            Dispatch::Slot => self.aggregates.and_then(|s| s.get(name)).copied(),
            _ => None,
        };
        let (home, body, captures) = match target {
            Some(Operand::Function(id)) => {
                let (home, body) = self
                    .program
                    .resolve(id, Some(plan))
                    .map_err(|e| self.error(e))?;
                (home, body, None)
            }
            Some(Operand::Lambda(home, literal)) => {
                if !plan.signature.accepts(&literal.body.signature) {
                    return Err(self.error("incompatible checked lambda"));
                }
                (home, &literal.body, Some(&literal.constants))
            }
            _ => return Err(self.error(format!("missing target {name}"))),
        };
        let invoke = |frame: &mut Scalars<'_>| {
            frame.check_arguments(&plan.sizes.inputs, &values, None)?;
            frame.inline_body(
                home,
                body,
                &values,
                frame.depth + 1,
                &plan.sizes.returns,
                captures,
            )
        };
        if !plan.sizes.inputs.is_empty()
            || !plan.sizes.returns.is_empty()
            || matches!(&body.body, Body::Block(stmts) if stmts.iter().any(|s|matches!(s.form,Form::Assert(..))))
        {
            self.ordered_value(invoke)
        } else {
            invoke(self)
        }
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
        let pattern = crate::MatchPattern::Wildcard;
        let trigger = self
            .builder
            .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true));
        let mut inputs = vec![trigger];
        let mut captures = Vec::new();
        let syntax = self.syntax;
        self.builder.next_control_block = 0;
        let (block, schema) = self.builder.control_block_with(
            syntax,
            &pattern,
            &BTreeMap::new(),
            trigger,
            &mut inputs,
            &mut captures,
            |builder| {
                build(&mut Scalars {
                    builder,
                    depth: self.depth,
                    syntax,
                    program: self.program,
                    remaining: self.remaining,
                    aggregates: None,
                })
            },
        )?;
        let arm = PendingMatchArm {
            pattern,
            guard: None,
            body: block,
        };
        Ok(self
            .builder
            .push_selected(false, inputs, captures, vec![arm], schema, syntax))
    }

    fn inline_body(
        &mut self,
        module: &Module,
        f: &crate::draft16::Function,
        args: &[Operand<'_>],
        depth: usize,
        returns: &[(crate::draft16::Extent, crate::draft16::Extent)],
        captures: Option<&BTreeMap<String, Number>>,
    ) -> Result<PendingValue> {
        if depth > 32 {
            return Err(self.error("excessive function specialization depth"));
        }
        *self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or_else(|| self.error("excessive call specialization"))?;
        let mut scope = Scope::new();
        let mut locals = Locals::new();
        // Bind lexical constants first. A formal with the same name shadows
        // its outer binding, including when called through another module.
        if let Some(captures) = captures {
            for (name, number) in captures {
                locals.insert(
                    name.as_str(),
                    Scalar {
                        number: number.clone(),
                        edge: None,
                        nominal: None,
                    },
                );
            }
        }
        for (param, &argument) in f.signature.inputs.iter().zip(args) {
            let key = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed function input"))?;
            scope.insert(key, argument);
            if let Operand::Numeric(edge, _) = argument
                && let Some(value) = Scalar::declared(edge, &param.kind)
            {
                locals.insert(key, value);
            }
        }
        let mut last = None;
        let slots = BTreeMap::new();
        let statements = match &f.body {
            Body::Block(statements) => statements,
            Body::Match(arms) => {
                let result =
                    self.match_result(module, &f.signature, &locals, &scope, arms, depth)?;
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
                remaining: self.remaining,
            };
            let (expr, binding) = match &stmt.form {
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
                _ => return Err(callee.error("function requires a pure expression body")),
            };
            let checked = stmt
                .checked
                .get()
                .ok_or_else(|| callee.error("missing checked function value"))?;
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
    ) -> Result<PendingValue> {
        use crate::{CollectionPattern, MatchPattern, MatchPatternValue};
        let mut arguments = Vec::new();
        for param in &signature.inputs {
            let name = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("missing match input"))?;
            let Some(Operand::Numeric(edge, _)) = scope.get(name) else {
                return Err(self.error("missing checked match input"));
            };
            arguments.push(*edge);
        }
        let subject = self.builder.pack_tuple(arguments, self.syntax)?;
        let mut inputs = vec![subject];
        let mut captures = Vec::new();
        let mut arms = Vec::new();
        let mut output = None;
        for arm in alternatives {
            if arm.patterns.len() != signature.inputs.len() {
                return Err(self.error("a match pattern must cover every input"));
            }
            let mut items = Vec::new();
            for (literal, param) in arm.patterns.iter().zip(&signature.inputs) {
                let Some(literal) = literal else {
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
            let mut block = |expr: &Expr, guard: bool| {
                self.builder.control_block_with(
                    self.syntax,
                    &pattern,
                    &BTreeMap::new(),
                    subject,
                    &mut inputs,
                    &mut captures,
                    |builder| {
                        let mut graph = Scalars {
                            depth,
                            builder,
                            aggregates: Some(scope),
                            program: self.program,
                            syntax: self.syntax,
                            remaining: self.remaining,
                        };
                        if guard {
                            return graph.boolean(module, locals, expr, depth, &BTreeMap::new());
                        }
                        graph.value(
                            module,
                            locals,
                            expr,
                            &signature.result,
                            Destination::Return,
                            &BTreeMap::new(),
                        )
                    },
                )
            };
            let guard = arm
                .guard
                .as_ref()
                .map(|g| block(g, true).map(|(b, _)| b))
                .transpose()?;
            let (body, schema) = block(&arm.value, false)?;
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
            .push_selected(false, inputs, captures, arms, output, self.syntax);
        Ok(edge)
    }
}
