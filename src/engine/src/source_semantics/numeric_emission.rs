//! Physical emission of numeric decisions. A missing edge is an immediate
//! whose representation was fixed at this occurrence. A present edge is
//! always consumed, including when its initial magnitude happens to be known.
use super::*;
use mech_core::type_system::quantity::{
    Number, NumericKind, OperandStep, Repr, ResolvedBinary, Unit,
};

type Result<T> = core::result::Result<T, SourceSemanticError>;

fn failure(syntax: &SyntaxNode, message: impl Into<String>) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/numeric-boundary",
        message: message.into(),
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

fn scalar(repr: Repr, syntax: &SyntaxNode) -> Result<BuiltinSchema> {
    repr.builtin()
        .and_then(builtin_schema)
        .ok_or_else(|| failure(syntax, "unsupported scalar representation"))
}

impl SemanticBuilder {
    pub(super) fn numeric_schema(repr: Repr) -> SchemaDraft {
        SchemaDraft {
            body: crate::numeric_storage::schema(repr),
            dimension_parameters: Box::new([]),
        }
    }

    pub(super) fn numeric_constant(
        &mut self,
        n: &Number,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let k = n
            .kind()
            .ok_or_else(|| failure(syntax, "undetermined literal representation"))?;
        let data = crate::numeric_storage::data(n)
            .ok_or_else(|| failure(syntax, "magnitude outside the scalar representation"))?;
        Ok(self.constant_exact(crate::numeric_storage::schema(k.repr), data))
    }

    pub(super) fn numeric_scale(
        &mut self,
        from: &Unit,
        to: &Unit,
        syntax: &SyntaxNode,
    ) -> Result<[PendingValue; 2]> {
        let scale = from.scale() / to.scale();
        let port = |i| {
            u64::try_from(i)
                .map_err(|_| failure(syntax, "unit scale exceeds the portable u64 ratio"))
        };
        let (n, d) = (port(scale.numer())?, port(scale.denom())?);
        Ok([n, d].map(|x| self.constant(BuiltinSchema::U64, ValueDataDraft::U64(x))))
    }

    /// The semantic checker has already admitted this conversion. Preserve
    /// its scale, rounding point and any live integer range obligation.
    pub(super) fn numeric_conversion(
        &mut self,
        mut edge: PendingValue,
        src: &NumericKind,
        target: &NumericKind,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        if (src.repr.is_complex() || target.repr.is_complex())
            && (src.repr != target.repr || src.unit != target.unit)
        {
            let [n, d] = self.numeric_scale(&src.unit, &target.unit, syntax)?;
            let schema = Self::numeric_schema(target.repr);
            edge = self.emit_with_schema_draft(
                "core/complex-convert",
                vec![edge, n, d],
                schema,
                syntax,
                "conversion",
                None,
            );
            return Ok(edge);
        }
        let checked_bounds = target.interval.is_some()
            && !target
                .bounds()
                .zip(src.bounds())
                .is_some_and(|(t, s)| s.is_subset_of(&t) && src.unit == target.unit);
        if target.repr.is_integer() && (checked_bounds || src.unit != target.unit) {
            let schema = scalar(target.repr, syntax)?;
            let bounds = target
                .bounds()
                .ok_or_else(|| failure(syntax, "missing integer domain"))?;
            let [n, d] = self.numeric_scale(&src.unit, &target.unit, syntax)?;
            edge = self.checked_integer_edge(
                edge,
                builtin_schema_draft(schema),
                bounds,
                [n, d],
                syntax,
            )?;
            return Ok(edge);
        }
        if src.unit != target.unit {
            let [n, d] = self.numeric_scale(&src.unit, &target.unit, syntax)?;
            edge = match (src.repr, target.repr) {
                (Repr::F64, Repr::F64) => {
                    let schema = self.schema_draft_of(edge)?;
                    self.emit_with_schema_draft(
                        "core/rescale-f64",
                        vec![edge, n, d],
                        schema,
                        syntax,
                        "conversion",
                        None,
                    )
                }
                (_, to) if to.is_float() || to == Repr::R64 => {
                    let one = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(1));
                    self.emit(
                        "core/quantity-ratio",
                        vec![edge, one, n, d],
                        scalar(target.repr, syntax)?,
                        syntax,
                        "conversion",
                        None,
                    )
                }
                _ => return Err(failure(syntax, "unsupported live quantity conversion")),
            };
        } else if src.repr != target.repr {
            let schema = scalar(target.repr, syntax)?;
            edge = self.require_whole_store(edge, &schema_body(schema), syntax)?;
            edge = self.emit(
                "convert/kind",
                vec![edge],
                schema,
                syntax,
                "implicit-conversion",
                Some(format!("target={}", target.repr.name())),
            );
            edge = self.require_finite(edge, syntax)?;
        }
        Ok(edge)
    }

    pub(super) fn checked_port(
        &mut self,
        edge: Option<PendingValue>,
        magnitude: &Number,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let Some(edge) = edge else {
            return self.numeric_constant(magnitude, syntax);
        };
        let kind = magnitude
            .kind()
            .ok_or_else(|| failure(syntax, "missing checked operand kind"))?;
        let schema = self.schema_draft_of(edge)?;
        let body = match &schema.body {
            SchemaBody::IntegerInterval(i) => &i.base_body(),
            SchemaBody::Matrix { element, .. } => element.as_ref(),
            other => other,
        };
        if *body != crate::numeric_storage::schema(kind.repr) {
            return Err(failure(
                syntax,
                format!(
                    "operand storage {body:?} does not match {}",
                    kind.repr.name()
                ),
            ));
        }
        if let SchemaBody::IntegerInterval(interval) = schema.body {
            // A refinement constrains values, not the physical lane ABI.
            // The view is free for a literal. Live reads retain their edge.
            return self.integer_view(
                edge,
                &SchemaDraft {
                    body: interval.base_body(),
                    dimension_parameters: Box::new([]),
                },
                syntax,
            );
        }
        Ok(edge)
    }

    pub(super) fn numeric_operand(
        &mut self,
        edge: Option<PendingValue>,
        magnitude: &Number,
        step: OperandStep,
        result: &NumericKind,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let source = magnitude
            .kind()
            .ok_or_else(|| failure(syntax, "missing checked arithmetic input"))?;
        if step == OperandStep::Keep {
            return self.checked_port(edge, magnitude, syntax);
        }
        let target = step
            .target(source, result)
            .map_err(|e| failure(syntax, e))?;
        // Constant-pool promotion must keep a constant port. A known
        // result of an earlier operation must still consume that edge.
        if edge.is_none()
            || (matches!(step, OperandStep::Promote(_))
                && matches!(edge, Some(PendingValue::Constant(_)))
                && magnitude.is_known())
        {
            let converted = magnitude
                .convert(
                    &target,
                    mech_core::type_system::quantity::Destination::Operand,
                )
                .map_err(|e| failure(syntax, e))?;
            return self.numeric_constant(&converted, syntax);
        }
        let input = self.checked_port(edge, magnitude, syntax)?;
        self.numeric_conversion(input, source, &target, syntax)
    }

    pub(super) fn numeric_comparison(
        &mut self,
        op: CanonicalOperator,
        edges: [Option<PendingValue>; 2],
        plan: &ResolvedBinary<Option<bool>>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let x = self.checked_port(edges[0], &plan.left, syntax)?;
        let y = self.checked_port(edges[1], &plan.right, syntax)?;
        let (a, b) = (&plan.left, &plan.right);
        if let (Some(a), Some(b)) = (a.kind(), b.kind())
            && a.unit == b.unit
            && a.repr == b.repr
            && !a.repr.is_complex()
        {
            return self.emit_resolved_comparison(op, [x, y], syntax);
        }
        self.verify_resolved_operator(operator_name(op).0, syntax)?;
        let [n, d] =
            self.numeric_scale(&a.kind().unwrap().unit, &b.kind().unwrap().unit, syntax)?;
        if a.kind().unwrap().repr.is_complex() || b.kind().unwrap().repr.is_complex() {
            let op = match op {
                CanonicalOperator::EqualTo => "core/complex-equal",
                CanonicalOperator::NotEqual => "core/complex-not-equal",
                _ => {
                    return Err(failure(
                        syntax,
                        "unsupported ordering on complex components",
                    ));
                }
            };
            return Ok(self.emit(
                op,
                vec![x, y, n, d],
                BuiltinSchema::Bool,
                syntax,
                "operator",
                None,
            ));
        }
        let mask = match op {
            CanonicalOperator::LessThan => 1,
            CanonicalOperator::EqualTo => 2,
            CanonicalOperator::LessThanEqual => 3,
            CanonicalOperator::GreaterThan => 4,
            CanonicalOperator::NotEqual => 5,
            CanonicalOperator::GreaterThanEqual => 6,
            _ => return Err(failure(syntax, "unknown comparison")),
        };
        let mask = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(mask));
        Ok(self.emit(
            "core/quantity-compare",
            vec![x, y, mask, n, d],
            BuiltinSchema::Bool,
            syntax,
            "operator",
            None,
        ))
    }

    /// Matrix mapping (if required) has happened before this point. The
    /// same primitive accepts a single represented lane or a dense kernel.
    pub(super) fn numeric_result(
        &mut self,
        operator: CanonicalOperator,
        operands: [PendingValue; 2],
        plan: &ResolvedBinary<Number>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let result = plan
            .result
            .kind()
            .ok_or_else(|| failure(syntax, "unresolved arithmetic result"))?;
        if !needs_lane_kernel(operator, plan) {
            return self.emit_resolved_arithmetic(operator, operands, result, syntax);
        }
        self.verify_resolved_operator(operator_name(operator).0, syntax)?;
        let scale = self.numeric_scale(&plan.residual, &Unit::one(), syntax)?;
        if result.repr.is_complex() {
            return self.emit_complex_operation(
                operator_name(operator).0,
                operands,
                Some(scale),
                Self::numeric_schema(result.repr).into(),
                syntax,
                "operator",
                None,
            );
        }
        let operation = if operator == CanonicalOperator::Multiply {
            "core/quantity-product"
        } else {
            "core/quantity-ratio"
        };
        Ok(self.emit(
            operation,
            vec![operands[0], operands[1], scale[0], scale[1]],
            scalar(result.repr, syntax)?,
            syntax,
            "operator",
            None,
        ))
    }
}

pub(super) fn needs_lane_kernel(
    operator: CanonicalOperator,
    plan: &ResolvedBinary<Number>,
) -> bool {
    plan.result.kind().is_some_and(|k| {
        k.repr.is_complex() || (operator == CanonicalOperator::Divide && k.repr == Repr::R64)
    }) || !plan.residual.is_scalar()
}
