//! Selected results generalize computed axes, separately from identity renaming.
use super::*;

pub(super) fn selected_matrix_result_schema(source: &SchemaDraft) -> Option<SchemaDraft> {
    mech_core::generalize_computed_matrix_axes(source)
}

/// An append can refine a matrix with two independent axes to a
/// variable-length row. When a tuple boundary requests the original
/// open matrix, make that exact opening visible to every consumer.
pub(super) fn row_opening(
    source: &SchemaBody,
    tuple: &SchemaDraft,
    field: &SchemaBody,
) -> Option<SchemaDraft> {
    use DimensionExpr::{Constant, Parameter};
    let (
        SchemaBody::Matrix { element: a, dimensions: actual },
        SchemaBody::Matrix { element: b, dimensions: target },
    ) = (source, field) else { return None };
    if a != b || !matches!(actual.as_ref(), [Constant(1), Parameter(_)])
        || !matches!(target.as_ref(), [Parameter(x), Parameter(y)] if x != y)
    {
        return None;
    }
    let draft = structural_component_schema_draft(tuple, field)?
        .with_dimension_origin_policy(mech_core::DimensionOriginPolicy::InferFreeTurnAxes);
    draft.dimension_parameters.iter().all(|p| {
        p.origin == DimensionParameterOrigin::Inferred
            && p.lifetime == DimensionLifetime::Turn
            && p.lower_bound == Constant(0)
            && p.upper_bound.is_none()
    }).then_some(draft)
}

/// A declared wildcard can forget a producer's concrete extent. Keep
/// the rank, element kind, fixed axes and any shared dimension identities.
pub(super) fn admits(source: &SchemaDraft, declared: &SchemaDraft) -> bool {
    if declared.dimension_parameters.is_empty() {
        return false;
    }
    fn visit<'a>(
        source: &'a SchemaBody,
        target_body: &SchemaBody,
        declared: &SchemaDraft,
        bindings: &mut BTreeMap<DimensionParameterId, &'a DimensionExpr>,
    ) -> bool {
        let (a, axes, b, target) = match (source, target_body) {
            (SchemaBody::Tuple(actual), SchemaBody::Tuple(fields)) => {
                return actual.len() == fields.len()
                    && actual
                        .iter()
                        .zip(fields)
                        .all(|(a, t)| visit(a, t, declared, bindings));
            }
            (SchemaBody::Record(actual), SchemaBody::Record(fields)) => {
                return actual.len() == fields.len()
                    && actual.iter().zip(fields).all(|(a, t)| {
                        a.name == t.name && visit(&a.schema, &t.schema, declared, bindings)
                    });
            }
            (
                SchemaBody::Matrix {
                    element: a,
                    dimensions: axes,
                },
                SchemaBody::Matrix {
                    element: b,
                    dimensions: target,
                },
            ) => (a, axes, b, target),
            _ => return source == target_body,
        };
        if a != b || axes.len() != target.len() {
            return false;
        }
        axes.iter()
            .zip(target)
            .all(|(axis, constraint)| match constraint {
                DimensionExpr::Parameter(id) => {
                    declared
                        .dimension_parameters
                        .get(id.get() as usize)
                        .is_some_and(|p| {
                            p.id == *id
                                && p.origin == DimensionParameterOrigin::Inferred
                                && p.lifetime == DimensionLifetime::Turn
                                && p.lower_bound == DimensionExpr::Constant(0)
                                && p.upper_bound.is_none()
                        })
                        && bindings.insert(*id, axis).is_none_or(|bound| bound == axis)
                }
                DimensionExpr::Constant(_) => axis == constraint,
                _ => false,
            })
    }
    let mut bindings = BTreeMap::new();
    visit(&source.body, &declared.body, declared, &mut bindings)
        && bindings.len() == declared.dimension_parameters.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn draft(dimensions: Vec<DimensionExpr>) -> SchemaDraft {
        SchemaDraft {
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)),
                dimensions: dimensions.into_boxed_slice(),
            },
            dimension_parameters: vec![DimensionParameterDeclaration {
                id: DimensionParameterId::new(0),
                origin: DimensionParameterOrigin::Inferred,
                lifetime: DimensionLifetime::Turn,
                lower_bound: DimensionExpr::Constant(0),
                upper_bound: None,
            }]
            .into_boxed_slice(),
        }
    }
    #[test]
    fn tuple_row_openings_require_independent_unconstrained_axes() {
        use DimensionExpr::{Constant, Parameter};
        let (m, n) = (DimensionParameterId::new(0), DimensionParameterId::new(1));
        let row = draft(vec![Constant(1), Parameter(m)]);
        let mut open = draft(vec![Parameter(m), Parameter(n)]);
        let mut second = open.dimension_parameters[0].clone();
        second.id = n;
        open.dimension_parameters = vec![open.dimension_parameters[0].clone(), second].into();
        assert!(row_opening(&row.body, &open, &open.body).is_some());
        let square = draft(vec![Parameter(m), Parameter(m)]);
        assert!(row_opening(&row.body, &square, &square.body).is_none());
        assert!(row_opening(&open.body, &row, &row.body).is_none());
        open.dimension_parameters[1].upper_bound = Some(Constant(4));
        assert!(row_opening(&row.body, &open, &open.body).is_none());
    }

    fn sum() -> DimensionExpr {
        DimensionExpr::Add(
            vec![
                DimensionExpr::Parameter(DimensionParameterId::new(0)),
                DimensionExpr::Constant(1),
            ]
            .into_boxed_slice(),
        )
    }
    #[test]
    fn open_results_keep_fixed_shared_and_bounded_dimensions() {
        use DimensionExpr::{Constant, Parameter};
        let n = Parameter(DimensionParameterId::new(0));
        let pair = draft(vec![Constant(1), Constant(2)]);
        let mut open = draft(vec![Constant(1), n.clone()]);
        assert!(admits(&pair, &open));
        assert!(!admits(&draft(vec![Constant(2), Constant(1)]), &open));
        assert!(!admits(&draft(vec![Constant(2)]), &open));
        let square = draft(vec![n.clone(), n]);
        assert!(admits(&draft(vec![Constant(2), Constant(2)]), &square));
        assert!(!admits(&pair, &square));
        let mut changed = pair.clone();
        let SchemaBody::Matrix { element, .. } = &mut changed.body else {
            unreachable!()
        };
        **element = SchemaBody::Bool;
        assert!(!admits(&changed, &open));
        open.dimension_parameters[0].upper_bound = Some(Constant(5));
        assert!(!admits(&pair, &open));
        open.dimension_parameters[0].upper_bound = None;
        open.dimension_parameters[0].lifetime = DimensionLifetime::Activation;
        assert!(!admits(&pair, &open));
    }

    #[test]
    fn a_shared_axis_still_binds_across_distinct_tuple_fields() {
        use DimensionExpr::{Constant, Parameter};
        let rows = |a: DimensionExpr, b: DimensionExpr| {
            let mut draft_pair = draft(vec![]);
            draft_pair.body = SchemaBody::Tuple(
                vec![
                    draft(vec![Constant(1), a]).body,
                    draft(vec![Constant(1), b]).body,
                ]
                .into_boxed_slice(),
            );
            draft_pair
        };
        let n = Parameter(DimensionParameterId::new(0));
        let pair = rows(n.clone(), n);
        assert!(admits(&rows(Constant(2), Constant(2)), &pair));
        assert!(!admits(&rows(Constant(2), Constant(3)), &pair));
    }

    #[test]
    fn equal_computed_axes_remain_equal_and_constant_axes_remain_fixed() {
        let selected = selected_matrix_result_schema(&draft(vec![sum(), sum()])).unwrap();
        let SchemaBody::Matrix { dimensions, .. } = selected.body else {
            panic!()
        };
        assert_eq!(dimensions[0], dimensions[1]);
        let selected =
            selected_matrix_result_schema(&draft(vec![DimensionExpr::Constant(1), sum()])).unwrap();
        let SchemaBody::Matrix { dimensions, .. } = selected.body else {
            panic!()
        };
        assert_eq!(dimensions[0], DimensionExpr::Constant(1));
        assert!(matches!(dimensions[1], DimensionExpr::Parameter(_)));
    }
    #[test]
    fn fixed_bounded_and_persistent_axes_are_not_generalized() {
        assert!(
            selected_matrix_result_schema(&draft(vec![
                DimensionExpr::Constant(1),
                DimensionExpr::Add(
                    vec![DimensionExpr::Constant(1), DimensionExpr::Constant(2)].into_boxed_slice()
                )
            ]))
            .is_none()
        );
        for variant in 0..3 {
            let mut schema = draft(vec![DimensionExpr::Constant(1), sum()]);
            match variant {
                0 => schema.dimension_parameters[0].lower_bound = DimensionExpr::Constant(1),
                1 => schema.dimension_parameters[0].upper_bound = Some(DimensionExpr::Constant(32)),
                _ => schema.dimension_parameters[0].lifetime = DimensionLifetime::Activation,
            }
            assert!(selected_matrix_result_schema(&schema).is_none());
        }
    }
}
