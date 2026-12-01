//! Source-derived witnesses for the two logical axes of a numeric product output.
use mech_core::{DimensionExpr, FloatWidth, Schema, SchemaBody, ShapeInstance};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum OutputShape {
    Solve,
    IndependentAxes,
}

impl OutputShape {
    pub(super) fn derive(schema: &Schema) -> Self {
        let SchemaBody::Matrix {
            element,
            dimensions,
        } = schema.body()
        else {
            return Self::Solve;
        };
        let [
            DimensionExpr::Parameter(row),
            DimensionExpr::Parameter(column),
        ] = dimensions.as_ref()
        else {
            return Self::Solve;
        };
        let parameters = schema.dimension_parameters();
        if element.as_ref() == &SchemaBody::FloatingPoint(FloatWidth::W64)
            && row.get() == 0
            && column.get() == 1
            && parameters.len() == 2
            && parameters.iter().all(|p| {
                p.lower_bound() == &DimensionExpr::Constant(0) && p.upper_bound().is_none()
            })
        {
            Self::IndependentAxes
        } else {
            Self::Solve
        }
    }

    /// An intermediate needs the same successful shape check as its source.
    /// Two independent unbounded axes impose only the matrix cell-count limit.
    pub(in crate::native_artifact) fn admits(self, schema: &Schema, axes: [u64; 2]) -> bool {
        match self {
            Self::IndependentAxes => axes[0].checked_mul(axes[1]).is_some(),
            Self::Solve => mech_core::shape_for_resolved_extents(schema, &axes).is_ok(),
        }
    }

    /// Publication still constructs a canonical shape against the actual schema.
    pub(in crate::native_artifact) fn resolve(
        self,
        schema: &Schema,
        axes: [u64; 2],
    ) -> Option<ShapeInstance> {
        match self {
            Self::IndependentAxes => schema.instantiate_shape(Box::new(axes)).ok(),
            Self::Solve => mech_core::shape_for_resolved_extents(schema, &axes).ok(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::{
        DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
        DimensionParameterOrigin, SchemaDraft,
    };

    fn parameter(index: u32) -> DimensionExpr {
        DimensionExpr::Parameter(DimensionParameterId::new(index))
    }

    fn declarations(count: u32) -> Vec<DimensionParameterDeclaration> {
        (0..count)
            .map(|index| DimensionParameterDeclaration {
                id: DimensionParameterId::new(index),
                origin: DimensionParameterOrigin::Explicit,
                lifetime: DimensionLifetime::Turn,
                lower_bound: DimensionExpr::Constant(0),
                upper_bound: None,
            })
            .collect()
    }

    #[test]
    fn product_shape_witness_agrees_with_the_canonical_solver() {
        let mut bounded = declarations(2);
        bounded[1].upper_bound = Some(DimensionExpr::Constant(7));
        let mut dependent = declarations(2);
        dependent[1].lower_bound = parameter(0);
        for (axes, parameters, width, expected) in [
            (
                [parameter(0), parameter(1)],
                declarations(2),
                FloatWidth::W64,
                OutputShape::IndependentAxes,
            ),
            (
                [parameter(0), parameter(1)],
                bounded,
                FloatWidth::W64,
                OutputShape::Solve,
            ),
            (
                [parameter(0), parameter(1)],
                dependent,
                FloatWidth::W64,
                OutputShape::Solve,
            ),
            (
                [parameter(1), parameter(0)],
                declarations(2),
                FloatWidth::W64,
                OutputShape::Solve,
            ),
            (
                [parameter(0), parameter(0)],
                declarations(1),
                FloatWidth::W64,
                OutputShape::Solve,
            ),
            (
                [DimensionExpr::Constant(1), parameter(0)],
                declarations(1),
                FloatWidth::W64,
                OutputShape::Solve,
            ),
            (
                [DimensionExpr::Constant(2), DimensionExpr::Constant(9)],
                vec![],
                FloatWidth::W64,
                OutputShape::Solve,
            ),
            (
                [
                    parameter(0),
                    DimensionExpr::Add(vec![parameter(1), DimensionExpr::Constant(1)].into()),
                ],
                declarations(2),
                FloatWidth::W64,
                OutputShape::Solve,
            ),
            (
                [parameter(0), parameter(1)],
                declarations(2),
                FloatWidth::W32,
                OutputShape::Solve,
            ),
        ] {
            let schema = SchemaDraft {
                dimension_parameters: parameters.into_boxed_slice(),
                body: SchemaBody::Matrix {
                    element: Box::new(SchemaBody::FloatingPoint(width)),
                    dimensions: Box::new(axes),
                },
            }
            .finalize()
            .unwrap();
            let witness = OutputShape::derive(&schema);
            assert_eq!(witness, expected);
            for extents in [
                [0, 0],
                [0, u64::MAX],
                [u64::MAX, 0],
                [1, u64::MAX],
                [1, 1],
                [2, 9],
                [9, 2],
                [7, 7],
                [u64::MAX, 2],
            ] {
                let resolved = mech_core::shape_for_resolved_extents(&schema, &extents).ok();
                assert_eq!(witness.admits(&schema, extents), resolved.is_some());
                assert_eq!(witness.resolve(&schema, extents), resolved);
            }
        }
    }
}
