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

    /// Scalar expansion preserves the axes of the producer, including a
    /// single-element matrix. Equal element counts do not imply equal shapes.
    pub(super) fn numeric_output_shape<const N: usize>(
        &self,
        edges: [PendingValue; N],
        mut output: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<SchemaDraft> {
        for edge in edges {
            let schema = self.schema_draft_of(edge)?;
            let SchemaBody::Matrix { dimensions, .. } = &schema.body else {
                continue;
            };
            if let SchemaBody::Matrix {
                dimensions: first, ..
            } = &mut output.body
            {
                let mismatch = || SourceSemanticError {
                    code: "source-semantics/shape-mismatch",
                    message: "different matrix shapes".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                };
                if let (Some(a),Some(b))=(lanes(first),lanes(dimensions)){
                    let result=a.broadcast(b).ok_or_else(mismatch)?;
                    first[0]=DimensionExpr::Constant(result.rows);
                    first[1]=DimensionExpr::Constant(result.cols);
                } else if first.len()!=dimensions.len() || first.iter().zip(dimensions.iter()).any(|(l,r)|
                    matches!((l,r),(DimensionExpr::Constant(a),DimensionExpr::Constant(b)) if a!=b)) {
                    return Err(mismatch());
                }
            } else {
                output = SchemaDraft {
                    body: SchemaBody::Matrix {
                        element: Box::new(output.body),
                        dimensions: dimensions.clone(),
                    },
                    dimension_parameters: schema.dimension_parameters.clone(),
                };
            }
        }
        Ok(output)
    }

    /// Materialize only kernels with a scalar ABI. Inputs are already
    /// evaluated. Select them in physical order and keep scalar broadcasts
    /// on their original edges.
    fn map_numeric<const N: usize>(
        &mut self,
        inputs: [PendingValue; N],
        element: SchemaDraft,
        syntax: &SyntaxNode,
        remaining: &mut usize,
        mut apply: impl FnMut(&mut Self, [PendingValue; N]) -> Result<PendingValue>,
    ) -> Result<PendingValue> {
        let output = self.numeric_output_shape(inputs, element.clone(), syntax)?;
        let SchemaBody::Matrix { dimensions, .. } = &output.body else {
            return apply(self, inputs);
        };
        // A one-row producer with only scalar peers can stream through
        // the ordinary generator. Its result uses the current width, even
        // when zero. The scalar operation is emitted once, inside the body.
        if matches!(dimensions.as_ref(), [DimensionExpr::Constant(1), _]) {
            let mut matrices = inputs.iter().enumerate().filter(|(_, edge)| {
                self.schema_draft_of(**edge)
                    .is_ok_and(|s| matches!(s.body, SchemaBody::Matrix { .. }))
            });
            if let Some((index, &source)) = matrices.next()
                && matrices.next().is_none()
            {
                return self.resolved_row(source, syntax, |builder, lane| {
                    let mut operands = inputs;
                    operands[index] = lane;
                    Ok((None, apply(builder, operands)?))
                });
            }
        }
        let mut matrices = [None; N];
        for (matrix, input) in matrices.iter_mut().zip(inputs) {
            if let SchemaBody::Matrix { dimensions, .. } = &self.schema_draft_of(input)?.body {
                *matrix = Some(lanes(dimensions).ok_or_else(|| {
                    failure(syntax, "scalar-only operation on a live matrix extent")
                })?);
            }
        }
        let shape = lanes(dimensions)
            .ok_or_else(|| failure(syntax, "scalar kernel requires two matrix axes"))?;
        let count = shape
            .count()
            .ok_or_else(|| failure(syntax, "matrix extent overflow"))?;
        *remaining = remaining
            .checked_sub(count)
            .ok_or_else(|| failure(syntax, "excessive matrix specialization"))?;
        if count == 0 {
            return Ok(self.constant_draft(output, ValueDataDraft::Matrix(Box::new([]))));
        }
        let height = shape.rows as usize;
        let mut cells = vec![vec![None; shape.cols as usize]; height];
        for i in 0..count {
            let mut args = inputs;
            for (arg, matrix) in args.iter_mut().zip(matrices) {
                if let Some(matrix) = matrix {
                    let index = matrix.offset(shape, i);
                    let ordinal =
                        self.constant(BuiltinSchema::U64, ValueDataDraft::U64(index as u64 + 1));
                    *arg = self.select_values(*arg, vec![Some(ordinal)], syntax)?;
                }
            }
            cells[i % height][i / height] = Some(apply(self, args)?);
        }
        self.assemble_matrix(cells, Some(&element), false, syntax)
    }

    pub(super) fn numeric_matrix_conversion(
        &mut self,
        edge: PendingValue,
        from: &NumericKind,
        to: &NumericKind,
        syntax: &SyntaxNode,
        remaining: &mut usize,
    ) -> Result<PendingValue> {
        if from.unit == to.unit
            && !from.repr.is_complex()
            && !to.repr.is_complex()
            && (to.interval.is_none() || from.interval == to.interval)
        {
            let result =
                self.conform_matrix_block(edge, &Self::numeric_schema(to.repr), syntax, true)?;
            return if from.repr != to.repr {
                self.require_finite(result, syntax)
            } else {
                Ok(result)
            };
        }
        if from.repr == to.repr && to.interval.is_none() {
            if from.repr == Repr::F64 {
                return self.numeric_conversion(edge, from, to, syntax);
            }
            if from.repr == Repr::U16 {
                let [n, d] = self.numeric_scale(&from.unit, &to.unit, syntax)?;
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
        }
        self.map_numeric(
            [edge],
            Self::numeric_schema(to.repr),
            syntax,
            remaining,
            |builder, [lane]| builder.numeric_conversion(lane, from, to, syntax),
        )
    }

    fn numeric_operand(
        &mut self,
        edge: Option<PendingValue>,
        magnitude: &Number,
        step: OperandStep,
        result: &NumericKind,
        syntax: &SyntaxNode,
        remaining: &mut usize,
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
        if matches!(self.schema_draft_of(input)?.body, SchemaBody::Matrix { .. }) {
            return self.numeric_matrix_conversion(input, source, &target, syntax, remaining);
        }
        self.numeric_conversion(input, source, &target, syntax)
    }

    pub(super) fn numeric_arithmetic(
        &mut self,
        op: CanonicalOperator,
        edges: [Option<PendingValue>; 2],
        plan: &ResolvedBinary<Number>,
        syntax: &SyntaxNode,
        remaining: &mut usize,
    ) -> Result<PendingValue> {
        let k = plan
            .result
            .kind()
            .ok_or_else(|| failure(syntax, "unresolved arithmetic result"))?;
        let x = self.numeric_operand(edges[0], &plan.left, plan.steps[0], k, syntax, remaining)?;
        let y = self.numeric_operand(edges[1], &plan.right, plan.steps[1], k, syntax, remaining)?;
        if !needs_lane_kernel(op, plan) {
            return self.emit_resolved_arithmetic(op, [x, y], k, syntax);
        }
        self.verify_resolved_operator(operator_name(op).0, syntax)?;
        self.map_numeric(
            [x, y],
            Self::numeric_schema(k.repr),
            syntax,
            remaining,
            |builder, inputs| builder.numeric_result(op, inputs, plan, syntax),
        )
    }

    pub(super) fn numeric_comparison(
        &mut self,
        op: CanonicalOperator,
        edges: [Option<PendingValue>; 2],
        plan: &ResolvedBinary<Option<bool>>,
        syntax: &SyntaxNode,
        remaining: &mut usize,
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
        let a = a
            .kind()
            .ok_or_else(|| failure(syntax, "unresolved left comparison kind"))?;
        let b = b
            .kind()
            .ok_or_else(|| failure(syntax, "unresolved right comparison kind"))?;
        let [n, d] = self.numeric_scale(&a.unit, &b.unit, syntax)?;
        let element = builtin_schema_draft(BuiltinSchema::Bool);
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
            return self.map_numeric([x, y], element, syntax, remaining, |builder, [x, y]| {
                Ok(builder.emit(
                    op,
                    vec![x, y, n, d],
                    BuiltinSchema::Bool,
                    syntax,
                    "operator",
                    None,
                ))
            });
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
        self.map_numeric([x, y], element, syntax, remaining, |builder, [x, y]| {
            Ok(builder.emit(
                "core/quantity-compare",
                vec![x, y, mask, n, d],
                BuiltinSchema::Bool,
                syntax,
                "operator",
                None,
            ))
        })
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

fn needs_lane_kernel(operator: CanonicalOperator, plan: &ResolvedBinary<Number>) -> bool {
    plan.result.kind().is_some_and(|k| {
        k.repr.is_complex() || (operator == CanonicalOperator::Divide && k.repr == Repr::R64)
    }) || !plan.residual.is_scalar()
}
