//! Function carriers give free axes local, first-use identities on every visit.
use super::*;

pub(super) fn embed(
    draft: &SchemaDraft,
    output: &mut Vec<DimensionParameterDeclaration>,
    anchor: SourceSemanticAnchor,
) -> Result<SchemaBody, SourceSemanticError> {
    // Fresh embedding keeps a per-use parameter map; only free Turn axes
    // receive first-use ordering. Bounded/persistent axes keep their policy.
    let local = draft
        .clone()
        .with_dimension_origin_policy(mech_core::DimensionOriginPolicy::InferFreeTurnAxes);
    embed_schema_draft(&local, output, anchor)
}

/// A recursive statement body keeps its declared varying shape across visits.
/// The seed's row extent or set cardinality must not become the frame's kind.
pub(super) fn keeps_recursive_declaration(schema: &SchemaDraft) -> bool {
    schema.dimension_parameters.iter().any(|axis| axis.lifetime == DimensionLifetime::Turn)
        || matches!(schema.body, SchemaBody::Set {
            cardinality: CardinalitySpec::Dynamic { upper_bound: None }, ..
        })
}

pub(super) fn tuple(
    fields: impl IntoIterator<Item = SchemaDraft>,
    anchor: SourceSemanticAnchor,
) -> Result<SchemaDraft, SourceSemanticError> {
    let mut dimensions = Vec::new();
    let fields = fields
        .into_iter()
        .map(|schema| embed(&schema, &mut dimensions, anchor))
        .collect::<Result<Box<[_]>, _>>()?;
    Ok(SchemaDraft {
        dimension_parameters: dimensions.into_boxed_slice(),
        body: SchemaBody::Tuple(fields),
    })
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
use crate::draft16::{CheckedOperation, Extent, MatrixAxis, Size, SizeChecks};

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
type ShapeResult<T> = Result<T, SourceSemanticError>;

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
fn shape_error(syntax: &SyntaxNode, message: impl Into<String>) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/shape-mismatch",
        message: message.into(),
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
impl SemanticBuilder {
    pub(super) fn matrix_axes(
        &self,
        edge: PendingValue,
        syntax: &SyntaxNode,
    ) -> ShapeResult<Vec<Size>> {
        let schema = self.schema_draft_of(edge)?;
        let SchemaBody::Matrix { dimensions, .. } = &schema.body else {
            return Err(shape_error(syntax, "missing matrix extent"));
        };
        Ok(dimensions
            .iter()
            .map(|d| {
                numeric_emission::fixed_axis(d, schema.dimension_parameters.len())
                    .map_or(Size::Any, Size::Fixed)
            })
            .collect())
    }

    /// Read an axis from its producer. A sequence length is an axis only
    /// when every other dimension is one.
    fn axis_extent(
        &mut self,
        mut row: PendingValue,
        position: &MatrixAxis,
        syntax: &SyntaxNode,
    ) -> ShapeResult<PendingValue> {
        for &member in &position.members {
            row = self.tuple_member(row, member, syntax)?;
        }
        let axis = position.axis;
        let axes = self.matrix_axes(row, syntax)?;
        let n = axes
            .get(axis)
            .ok_or_else(|| shape_error(syntax, "missing matrix axis"))?;
        if let Size::Fixed(n) = n {
            return Ok(self.constant(BuiltinSchema::U64, ValueDataDraft::U64(*n)));
        }
        if axes
            .iter()
            .enumerate()
            .any(|(i, n)| i != axis && *n != Size::Fixed(1))
        {
            let ordinal = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(axis as u64 + 1));
            return self.emit_checked_operation(
                "core/matrix-extent",
                vec![row, ordinal],
                builtin_schema_draft(BuiltinSchema::U64),
                syntax,
                "extent",
                None,
            );
        }
        self.sequence_length(row, syntax)
    }

    fn extent_value(
        &mut self,
        extent: &Extent,
        get: &impl Fn(usize) -> ShapeResult<PendingValue>,
        result: Option<PendingValue>,
        syntax: &SyntaxNode,
    ) -> ShapeResult<PendingValue> {
        match extent {
            Extent::Scalar(i) => get(*i),
            Extent::InputAxis(i, axis) => self.axis_extent(get(*i)?, axis, syntax),
            Extent::ResultAxis(axis) => self.axis_extent(
                result.ok_or_else(|| shape_error(syntax, "missing result extent"))?,
                axis,
                syntax,
            ),
            Extent::Constant(n) => Ok(self.constant(BuiltinSchema::U64, ValueDataDraft::U64(*n))),
            Extent::Computed(operation, terms) => {
                let operation = operation.name();
                let left = self.extent_value(&terms[0], get, result, syntax)?;
                let right = self.extent_value(&terms[1], get, result, syntax)?;
                let (args, schema) = self
                    .resolve_maintained_call(operation, vec![left, right], syntax)?
                    .ok_or_else(|| {
                        shape_error(syntax, format!("missing extent operation {operation}"))
                    })?;
                self.emit_checked_operation(operation, args, schema, syntax, "extent", None)
            }
        }
    }

    pub(super) fn tuple_member(
        &mut self,
        tuple: PendingValue,
        member: usize,
        syntax: &SyntaxNode,
    ) -> ShapeResult<PendingValue> {
        let ordinal = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(member as u64 + 1));
        self.select_values(tuple, vec![Some(ordinal)], syntax)
    }

    /// Recompute both the shape and integer bounds from the same lexical
    /// frame. An endpoint may change without a change to the stored operand.
    pub(super) fn require_receiver(
        &mut self,
        plan: &crate::draft16::ReceiverSizes,
        input: impl Fn(usize) -> Option<PendingValue> + Copy,
        edge: PendingValue,
        syntax: &SyntaxNode,
    ) -> ShapeResult<()> {
        self.require_extents(&plan.checks, input, Some(edge), syntax)?;
        for (extent, check) in &plan.intervals {
            let CheckedOperation::Comparison(op, decision) = check else {
                return Err(shape_error(syntax, "missing interval comparison plan"));
            };
            let bound = self.extent_value(
                extent,
                &|i| input(i).ok_or_else(|| shape_error(syntax, "missing interval witness edge")),
                None,
                syntax,
            )?;
            let valid =
                self.numeric_comparison(*op, [Some(edge), Some(bound)], decision, syntax)?;
            self.lexical_assertion(valid, "integer-interval".into(), syntax)?;
        }
        Ok(())
    }

    /// Resolve each witness against the values at this one call, store
    /// or scatter. Identity is local to a control block and occurrence,
    /// never to an axis spelling, a sample value, or the previous turn.
    pub(super) fn require_extents(
        &mut self,
        checks: &SizeChecks,
        input: impl Fn(usize) -> Option<PendingValue>,
        result: Option<PendingValue>,
        syntax: &SyntaxNode,
    ) -> ShapeResult<()> {
        let get = |i| input(i).ok_or_else(|| shape_error(syntax, "missing size witness edge"));
        for (a, b) in checks.pairs().map_err(|e| shape_error(syntax, e))? {
            // Compare the original edges before materializing a length
            // or tuple projection. A new node would hide this identity.
            // Computed sizes can overflow and always need evaluation.
            if let (Extent::InputAxis(i, x), Extent::InputAxis(j, y)) = (a, b)
                && x == y
                && get(*i)? == get(*j)?
            {
                continue;
            }
            let left = self.extent_value(a, &get, result, syntax)?;
            let right = self.extent_value(b, &get, result, syntax)?;
            if left != right {
                let equal = self.emit_resolved_comparison(
                    CanonicalOperator::EqualTo,
                    [left, right],
                    syntax,
                )?;
                self.lexical_assertion(equal, "row-width".to_owned(), syntax)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor() -> SourceSemanticAnchor {
        SourceSemanticAnchor {
            document: DocumentId(1),
            revision: Revision(1),
            range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
        }
    }
    fn buffer(origin: DimensionParameterOrigin, repeated: bool) -> SchemaDraft {
        SchemaDraft {
            dimension_parameters: (0..2)
                .map(|id| DimensionParameterDeclaration {
                    id: DimensionParameterId::new(id),
                    origin,
                    lifetime: DimensionLifetime::Turn,
                    lower_bound: DimensionExpr::Constant(0),
                    upper_bound: None,
                })
                .collect(),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W8)),
                dimensions: Box::new([
                    DimensionExpr::Parameter(DimensionParameterId::new(0)),
                    DimensionExpr::Parameter(DimensionParameterId::new(if repeated {
                        0
                    } else {
                        1
                    })),
                ]),
            },
        }
    }
    fn carrier(
        second: DimensionParameterOrigin,
        repeated: bool,
        normalized: bool,
    ) -> mech_core::Schema {
        let mut dimensions = Vec::new();
        let fields = [
            buffer(DimensionParameterOrigin::Inferred, false),
            buffer(second, repeated),
        ]
        .iter()
        .map(|schema| {
            if normalized {
                embed(schema, &mut dimensions, anchor()).unwrap()
            } else {
                embed_schema_draft(schema, &mut dimensions, anchor()).unwrap()
            }
        })
        .collect();
        SchemaDraft {
            dimension_parameters: dimensions.into_boxed_slice(),
            body: SchemaBody::Tuple(fields),
        }
        .finalize()
        .unwrap()
    }
    #[test]
    fn fresh_and_projected_arguments_have_the_same_free_axis_order() {
        use DimensionParameterOrigin::{Explicit, Inferred};
        assert_ne!(
            carrier(Inferred, false, false),
            carrier(Explicit, false, false)
        );
        assert_eq!(
            carrier(Inferred, false, true),
            carrier(Explicit, false, true)
        );
        assert_eq!(carrier(Inferred, true, true), carrier(Explicit, true, true));
        assert_ne!(
            carrier(Explicit, true, true),
            carrier(Explicit, false, true)
        );
    }
    #[test]
    fn constrained_or_persistent_arguments_keep_their_declarations() {
        for kind in 0..3 {
            let mut schema = buffer(DimensionParameterOrigin::Explicit, false);
            match kind {
                0 => schema.dimension_parameters[0].lower_bound = DimensionExpr::Constant(1),
                1 => {
                    schema.dimension_parameters[1].upper_bound = Some(DimensionExpr::Constant(320))
                }
                _ => schema.dimension_parameters[1].lifetime = DimensionLifetime::Activation,
            }
            let mut dimensions = Vec::new();
            assert_eq!(
                embed(&schema, &mut dimensions, anchor()).unwrap(),
                schema.body
            );
            assert_eq!(dimensions.as_slice(), schema.dimension_parameters.as_ref());
        }
    }
}
