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

/// An already open row can grow without forgetting its single row axis.
/// Keep the declared shape for concrete seeds, shared axes and constrained
/// dimensions. Apply the same rule to the initial pack and recursive edges.
pub(super) fn recursive_field<'a>(
    declared: &'a SchemaDraft,
    actual: &'a SchemaDraft,
) -> &'a SchemaDraft {
    if !keeps_recursive_declaration(declared) {
        return actual;
    }
    let free = |p: &DimensionParameterDeclaration| {
        p.lifetime == DimensionLifetime::Turn
            && p.lower_bound == DimensionExpr::Constant(0)
            && p.upper_bound.is_none()
    };
    if let (
        SchemaBody::Matrix { element: expected, dimensions: axes },
        SchemaBody::Matrix { element, dimensions },
    ) = (&declared.body, &actual.body)
        && expected == element
        && let [DimensionExpr::Parameter(a), DimensionExpr::Parameter(b)] = axes.as_ref()
        && a != b
        && declared.dimension_parameters.len() == 2
        && declared.dimension_parameters.iter().all(free)
        && let [DimensionExpr::Constant(1), DimensionExpr::Parameter(width)] = dimensions.as_ref()
        && let [parameter] = actual.dimension_parameters.as_ref()
        && parameter.id == *width && free(parameter)
    {
        return actual;
    }
    declared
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
    #[test]
    fn recursive_open_rows_keep_their_axis_without_freezing_fixed_seeds() {
        use DimensionParameterOrigin::Inferred;
        use DimensionExpr::{Constant, Parameter};
        let declared = buffer(Inferred, false);
        let mut row = declared.clone();
        row.dimension_parameters = row.dimension_parameters[..1].to_vec().into_boxed_slice();
        let SchemaBody::Matrix { dimensions, .. } = &mut row.body else { unreachable!() };
        *dimensions = Box::new([Constant(1), Parameter(DimensionParameterId::new(0))]);
        assert_eq!(recursive_field(&declared, &row), &row);
        let repeated = buffer(Inferred, true);
        assert_eq!(recursive_field(&repeated, &row), &repeated);

        let mut constrained = declared.clone();
        constrained.dimension_parameters[1].upper_bound = Some(Constant(10));
        assert_eq!(recursive_field(&constrained, &row), &constrained);
        let mut bounded = row.clone();
        bounded.dimension_parameters[0].lower_bound = Constant(2);
        assert_eq!(recursive_field(&declared, &bounded), &declared);
        let mut persistent = row.clone();
        persistent.dimension_parameters[0].lifetime = DimensionLifetime::Activation;
        assert_eq!(recursive_field(&declared, &persistent), &declared);

        let mut concrete = row.clone();
        concrete.dimension_parameters = Box::new([]);
        let SchemaBody::Matrix { dimensions, .. } = &mut concrete.body else { unreachable!() };
        dimensions[1] = Constant(4);
        assert_eq!(recursive_field(&declared, &concrete), &declared);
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
