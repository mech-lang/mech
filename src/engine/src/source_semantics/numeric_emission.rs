//! Physical emission of numeric decisions. A missing edge is an immediate
//! whose representation was fixed at this occurrence. A present edge is
//! always consumed, including when its initial magnitude happens to be known.
use super::*;
use crate::source_semantics::MatrixLanes;
use mech_core::type_system::quantity::{
    Number, NumericKind, OperandStep, Repr, ResolvedBinary, Unit,
};

pub(super) const SPECIALIZATION_BUDGET: usize = 4096;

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

/// A selector can leave a closed product (for example 1 × n) in a
/// draft. Resolve it in its own parameter environment before broadcasting.
pub(super) fn fixed_axis(axis: &DimensionExpr, parameters: usize) -> Option<u64> {
    match mech_core::normalize_dimension(axis, parameters) {
        Ok(DimensionExpr::Constant(n)) => Some(n),
        _ => None,
    }
}

pub(super) fn lanes(dims: &[DimensionExpr]) -> Option<MatrixLanes> {
    match dims {
        [DimensionExpr::Constant(rows), DimensionExpr::Constant(cols)] => Some(MatrixLanes {
            rows: *rows,
            cols: *cols,
        }),
        _ => None,
    }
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
            let schema =
                self.numeric_output_shape([edge], Self::numeric_schema(target.repr), syntax)?;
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
        // The packed u16 operation implements an exact, unrefined scale
        // change. A narrower interval still needs the checked integer path.
        if src.unit != target.unit
            && src.repr == Repr::U16
            && target.repr == Repr::U16
            && target.interval.is_none()
            && matches!(self.schema_draft_of(edge)?.body, SchemaBody::Matrix { .. })
        {
            let [n, d] = self.numeric_scale(&src.unit, &target.unit, syntax)?;
            let schema = self.schema_draft_of(edge)?;
            return Ok(self.emit_with_schema_draft(
                "core/rescale-u16",
                vec![edge, n, d],
                schema,
                syntax,
                "conversion",
                None,
            ));
        }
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
                    let result = self.numeric_output_shape(
                        [edge],
                        Self::numeric_schema(target.repr),
                        syntax,
                    )?;
                    self.emit_with_schema_draft(
                        "core/quantity-ratio",
                        vec![edge, one, n, d],
                        result,
                        syntax,
                        "conversion",
                        None,
                    )
                }
                _ => return Err(failure(syntax, "unsupported live quantity conversion")),
            };
        } else if src.repr != target.repr {
            // A proven interval can still require a representation
            // change. Preserve the producer axes even on this proven path.
            if matches!(self.schema_draft_of(edge)?.body, SchemaBody::Matrix { .. }) {
                let converted = self.conform_matrix_block(
                    edge,
                    &Self::numeric_schema(target.repr),
                    syntax,
                    true,
                )?;
                return self.require_finite(converted, syntax);
            }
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
        self.checked_numeric_edge(edge, kind, syntax)
    }

    pub(super) fn checked_numeric_edge(
        &mut self,
        edge: PendingValue,
        kind: &NumericKind,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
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

    /// Scalar expansion preserves the axes of the producer, including a
    /// single-element matrix. Equal element counts do not imply equal shapes.
    pub(super) fn numeric_output_shape<const N: usize>(
        &self,
        edges: [PendingValue; N],
        mut output: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<SchemaDraft> {
        let mut matrix = None;
        for edge in edges {
            let schema = self.schema_draft_of(edge)?;
            let SchemaBody::Matrix { dimensions, .. } = &schema.body else {
                continue;
            };
            let Some((first, parameters)) = &matrix else {
                matrix = Some((dimensions.clone(), schema.dimension_parameters.clone()));
                continue;
            };
            let mismatch = || SourceSemanticError {
                code: "source-semantics/shape-mismatch",
                message: "different matrix shapes".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            };
            if first.len() != dimensions.len() {
                return Err(mismatch());
            }
            // Parameter IDs are local to each operand. Give unresolved
            // result axes their own turn-local parameters.
            let axes = first
                .iter()
                .zip(dimensions.iter())
                .map(|(l, r)| {
                    MatrixLanes::broadcast_axis(
                        fixed_axis(l, parameters.len()),
                        fixed_axis(r, schema.dimension_parameters.len()),
                    )
                    .map_err(|_| mismatch())
                })
                .collect::<Result<Vec<_>>>()?;
            let schema = comprehension::matrix_schema(&output, &axes, syntax)?;
            let SchemaBody::Matrix { dimensions, .. } = schema.body else {
                return Err(mismatch());
            };
            matrix = Some((dimensions, schema.dimension_parameters));
        }
        if let Some((dimensions, parameters)) = matrix {
            output.body = SchemaBody::Matrix {
                element: Box::new(output.body),
                dimensions,
            };
            output.dimension_parameters = parameters;
        }
        Ok(output)
    }

    fn numeric_operand(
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
        if matches!(step, OperandStep::Keep | OperandStep::FixedExponent(_)) {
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

    pub(super) fn numeric_arithmetic(
        &mut self,
        op: CanonicalOperator,
        edges: [Option<PendingValue>; 2],
        plan: &ResolvedBinary<Number>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let k = plan
            .result
            .kind()
            .ok_or_else(|| failure(syntax, "unresolved arithmetic result"))?;
        let x = self.numeric_operand(edges[0], &plan.left, plan.steps[0], k, syntax)?;
        let y = self.numeric_operand(edges[1], &plan.right, plan.steps[1], k, syntax)?;
        if let OperandStep::FixedExponent(n) = plan.steps[1] {
            let name = operator_name(op).0;
            self.verify_resolved_operator(name, syntax)?;
            let output = self.numeric_output_shape([x], Self::numeric_schema(k.repr), syntax)?;
            // The catalog already has an exact scalar (r64, i32) kernel
            // shared with activation-time shape evaluation. No result unit
            // or representation depends on the exponent in that signature.
            if plan.left.unit().is_some_and(Unit::is_scalar)
                && matches!(self.schema_draft_of(x)?.body, SchemaBody::Rational64)
                && matches!(
                    self.schema_draft_of(y)?.body,
                    SchemaBody::SignedInteger(mech_core::IntegerWidth::W32)
                )
            {
                return Ok(self.emit_with_schema_draft(
                    name,
                    vec![x, y],
                    output,
                    syntax,
                    "operator",
                    None,
                ));
            }
            // Keep the real exponent edge so previous checks cannot be
            // erased. The immutable third port is the compiler's proof.
            let exponent = self.constant(BuiltinSchema::I32, ValueDataDraft::I32(n));
            return Ok(self.emit_with_schema_draft(
                "core/quantity-power",
                vec![x, y, exponent],
                output,
                syntax,
                "operator",
                None,
            ));
        }
        if !needs_lane_kernel(op, plan) {
            return self.emit_resolved_arithmetic(op, [x, y], k, syntax);
        }
        self.verify_resolved_operator(operator_name(op).0, syntax)?;
        self.numeric_result(op, [x, y], plan, syntax)
    }

    pub(super) fn numeric_comparison(
        &mut self,
        op: CanonicalOperator,
        edges: [Option<PendingValue>; 2],
        plan: &ResolvedBinary<Option<bool>>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        // The snapshot ordering kernel consumes the declared interval on
        // both ports, including a scalar broadcast. A scalar integer view
        // would drop that identity and cannot serve as a matrix conversion.
        if numeric_boundaries::is_ordering(op) {
            let lane = |edge: Option<PendingValue>| -> Result<_> {
                let Some(edge) = edge else {
                    return Ok((None, false));
                };
                let schema = self.schema_draft_of(edge)?;
                let (cell, matrix) = match &schema.body {
                    SchemaBody::Matrix { element, .. } => (element.as_ref(), true),
                    body => (body, false),
                };
                Ok(match cell {
                    SchemaBody::IntegerInterval(i) => (Some(*i), matrix),
                    _ => (None, false),
                })
            };
            let (left, left_matrix) = lane(edges[0])?;
            let (right, right_matrix) = lane(edges[1])?;
            if left_matrix || right_matrix {
                let compatible = left == right
                    && left.is_some_and(|interval| {
                        [&plan.left, &plan.right].into_iter().all(|n| {
                            n.kind().is_some_and(|kind| {
                                kind.unit.is_scalar()
                                    && crate::numeric_storage::schema(kind.repr)
                                        == interval.base_body()
                            })
                        })
                    });
                if let [Some(a), Some(b)] = edges
                    && compatible
                {
                    return self.emit_resolved_comparison(op, [a, b], syntax);
                }
                return Err(SourceSemanticError {
                    code: "source-semantics/incompatible-comparison-kinds",
                    message:
                        "ordering interval matrices requires the same interval on both operands"
                            .to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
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
        let a = a
            .kind()
            .ok_or_else(|| failure(syntax, "unresolved left comparison kind"))?;
        let b = b
            .kind()
            .ok_or_else(|| failure(syntax, "unresolved right comparison kind"))?;
        let [n, d] = self.numeric_scale(&a.unit, &b.unit, syntax)?;
        let result =
            self.numeric_output_shape([x, y], builtin_schema_draft(BuiltinSchema::Bool), syntax)?;
        if a.repr.is_complex() || b.repr.is_complex() {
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
            return Ok(self.emit_with_schema_draft(
                op,
                vec![x, y, n, d],
                result,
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
        Ok(self.emit_with_schema_draft(
            "core/quantity-compare",
            vec![x, y, mask, n, d],
            result,
            syntax,
            "operator",
            None,
        ))
    }

    fn numeric_result(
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
        let scale = self.numeric_scale(&plan.residual, &Unit::one(), syntax)?;
        let output =
            self.numeric_output_shape(operands, Self::numeric_schema(result.repr), syntax)?;
        if result.repr.is_complex() {
            return self.emit_complex_operation(
                operator_name(operator).0,
                operands,
                Some(scale),
                output.into(),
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
        Ok(self.emit_with_schema_draft(
            operation,
            vec![operands[0], operands[1], scale[0], scale[1]],
            output,
            syntax,
            "operator",
            None,
        ))
    }
}

fn needs_lane_kernel(operator: CanonicalOperator, plan: &ResolvedBinary<Number>) -> bool {
    // A fixed power already consumed its witness above. The remaining
    // power operation belongs to the catalog, including complex bases.
    if operator == CanonicalOperator::Power {
        return false;
    }
    plan.result.kind().is_some_and(|k| {
        k.repr.is_complex() || (operator == CanonicalOperator::Divide && k.repr == Repr::R64)
    }) || !plan.residual.is_scalar()
}
