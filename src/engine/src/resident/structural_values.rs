//! Symbolic compatibility for independently shaped aggregate components.
use mech_core::{CardinalitySpec, DimensionExpr, SchemaBody};

/// A shallow unsigned buffer. Its dimensions are resolved by the maintained
/// constructor against the current child's own shape, never another schema's
/// parameter indices.
pub(crate) fn word_matrix(body: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Matrix { element, dimensions }
        if dimensions.len() == 2
            && matches!(element.as_ref(), SchemaBody::UnsignedInteger(_)))
}

/// Canonical argument matrices also admit Bool, I64, F64, Strings and fixed
/// record/tuple elements. Keep this separate from `word_matrix`: these cells need the
/// budgeted snapshot constructor, not the packed unsigned-buffer copy path.
pub(crate) fn carrier_matrix(body: &SchemaBody) -> bool {
    word_matrix(body)
        || matches!(body, SchemaBody::Matrix {element, dimensions}
        if dimensions.len() == 2
            && (matches!(element.as_ref(), SchemaBody::Bool | SchemaBody::String
                    | SchemaBody::SignedInteger(mech_core::IntegerWidth::W64)
                    | SchemaBody::FloatingPoint(mech_core::FloatWidth::W64))
                || crate::is_control_fixed_aggregate_element(element)))
}

/// Symbolic component compatibility for tuple/record construction. Matrix
/// extents and Set cardinalities can belong to different parameter arenas.
/// The live binder closes them using their own witnesses and checks their
/// current values. Constant extents still agree statically.
pub(crate) fn carrier_component_matches(expected: &SchemaBody, actual: &SchemaBody) -> bool {
    if expected == actual {
        return true;
    }
    match (expected, actual) {
        (
            SchemaBody::Matrix {
                element: a,
                dimensions: ad,
            },
            SchemaBody::Matrix {
                element: b,
                dimensions: bd,
            },
        ) if carrier_matrix(expected) && carrier_matrix(actual) && a == b => {
            ad.iter().zip(bd).all(|(a, b)| compatible_extent(a, b))
        }
        (
            SchemaBody::Set { element: a, cardinality: ac },
            SchemaBody::Set { element: b, cardinality: bc },
        ) if a == b || crate::artifact::accepts_u64_row_key(a, b) => match (ac, bc) {
            (CardinalitySpec::Exact(a), CardinalitySpec::Exact(b))
            | (
                CardinalitySpec::Dynamic { upper_bound: Some(a) },
                CardinalitySpec::Dynamic { upper_bound: Some(b) },
            ) => compatible_extent(a, b),
            (CardinalitySpec::Dynamic { upper_bound: None }, _) => true,
            _ => false,
        },
        (SchemaBody::Tuple(a), SchemaBody::Tuple(b)) => {
            a.len() == b.len()
                && a.iter()
                    .zip(b)
                    .all(|(a, b)| carrier_component_matches(a, b))
        }
        (SchemaBody::Record(a), SchemaBody::Record(b)) => {
            a.len() == b.len()
                && a.iter().zip(b).all(|(a, b)| {
                    a.name == b.name && carrier_component_matches(&a.schema, &b.schema)
                })
        }
        _ => false,
    }
}

fn compatible_extent(a: &DimensionExpr, b: &DimensionExpr) -> bool {
    match (a, b) {
        (DimensionExpr::Constant(a), DimensionExpr::Constant(b)) => a == b,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::{DimensionExpr as D, DimensionParameterId, IntegerWidth, SchemaField};

    #[test]
    fn string_matrix_components_close_their_own_axes_without_packed_word_authority() {
        let matrix = |element, columns| SchemaBody::Matrix {
            element: Box::new(element),
            dimensions: vec![D::Constant(1), columns].into(),
        };
        let a = matrix(
            SchemaBody::String,
            D::Parameter(DimensionParameterId::new(0)),
        );
        let b = matrix(
            SchemaBody::String,
            D::Parameter(DimensionParameterId::new(2)),
        );
        assert!(carrier_matrix(&a));
        assert!(carrier_component_matches(&a, &b));
        assert!(!word_matrix(&a));
        assert!(!carrier_component_matches(
            &matrix(SchemaBody::String, D::Constant(2)),
            &matrix(SchemaBody::String, D::Constant(3)),
        ));
        assert!(!carrier_component_matches(
            &a,
            &matrix(
                SchemaBody::UnsignedInteger(IntegerWidth::W64),
                D::Parameter(DimensionParameterId::new(0))
            ),
        ));
    }

    #[test]
    fn record_matrix_component_arenas_keep_constant_extents_and_field_kinds() {
        let record = |kind| {
            SchemaBody::Record(
                vec![SchemaField {
                    name: "length".into(),
                    schema: kind,
                }]
                .into_boxed_slice(),
            )
        };
        let matrix = |element, columns| SchemaBody::Matrix {
            element: Box::new(element),
            dimensions: vec![D::Constant(1), columns].into_boxed_slice(),
        };
        let element = record(SchemaBody::UnsignedInteger(IntegerWidth::W32));
        let a = matrix(element.clone(), D::Parameter(DimensionParameterId::new(0)));
        let b = matrix(element.clone(), D::Parameter(DimensionParameterId::new(2)));
        assert!(carrier_component_matches(&a, &b));
        assert!(!word_matrix(&a));
        assert!(!carrier_component_matches(
            &matrix(element.clone(), D::Constant(2)),
            &matrix(element.clone(), D::Constant(3))
        ));
        assert!(!carrier_component_matches(
            &a,
            &matrix(
                record(SchemaBody::UnsignedInteger(IntegerWidth::W16)),
                D::Parameter(DimensionParameterId::new(0))
            )
        ));
    }
}
