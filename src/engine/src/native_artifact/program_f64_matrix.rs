//! F64 operation identity derived from one immutable, compiler-selected leaf.
use super::NativeProgramLibraryTemplate;
use crate::native_artifact::{NativeCollectionPrimitive as Primitive, NativeScalarOp};
use mech_core::{DimensionExpr, FloatWidth, Schema, SchemaBody};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum F64MatrixFactory {
    Elementwise(NativeScalarOp),
    Sqrt,
    Product,
    Transpose,
    Sum(u8),
}

fn matrix_axes(schema: &Schema) -> Option<&[DimensionExpr; 2]> {
    match schema.body() {
        SchemaBody::Matrix {
            element,
            dimensions,
        } if matches!(element.as_ref(), SchemaBody::FloatingPoint(FloatWidth::W64)) => {
            dimensions.as_ref().try_into().ok()
        }
        _ => None,
    }
}

fn scalar(schema: &Schema) -> bool {
    matches!(schema.body(), SchemaBody::FloatingPoint(FloatWidth::W64))
        && schema.dimension_parameters().is_empty()
}

impl F64MatrixFactory {
    pub(crate) fn derive(primitive: Primitive, inputs: &[Schema], output: &Schema) -> Option<Self> {
        let factory = match primitive {
            Primitive::MatrixAdd => Self::Elementwise(NativeScalarOp::F64Add),
            Primitive::MatrixSubtract => Self::Elementwise(NativeScalarOp::F64Sub),
            Primitive::MatrixMultiply => Self::Elementwise(NativeScalarOp::F64Mul),
            Primitive::MatrixDivide => Self::Elementwise(NativeScalarOp::F64Div),
            Primitive::MatrixSqrt => Self::Sqrt,
            Primitive::MatrixMatmul => Self::Product,
            Primitive::MatrixTranspose => Self::Transpose,
            Primitive::SumRows => Self::Sum(0),
            Primitive::SumColumns => Self::Sum(1),
            _ => return None,
        };
        let axes = matrix_axes(output)?;
        let admitted = match (factory, inputs) {
            (Self::Elementwise(_), [left, right]) => {
                match (matrix_axes(left), matrix_axes(right)) {
                    (Some(_), Some(_)) => true,
                    (Some(_), None) => scalar(right),
                    (None, Some(_)) => scalar(left),
                    (None, None) => false,
                }
            }
            (Self::Product, [left, right]) => {
                matrix_axes(left).is_some() && matrix_axes(right).is_some()
            }
            (Self::Sqrt | Self::Transpose, [input]) => matrix_axes(input).is_some(),
            (Self::Sum(axis), [input]) => {
                matches!(axes[usize::from(axis)], DimensionExpr::Constant(1))
                    && matrix_axes(input).is_some()
            }
            _ => false,
        };
        admitted.then_some(factory)
    }
}

impl NativeProgramLibraryTemplate {
    /// Selected typed operation. Runtime geometry, owner checks and admission remain per invocation.
    #[inline]
    pub const fn f64_matrix_binary_op(&self) -> Option<NativeScalarOp> {
        match self.f64_matrix_factory() {
            Some(F64MatrixFactory::Elementwise(op)) => Some(op),
            _ => None,
        }
    }

    #[inline]
    pub const fn f64_matrix_unary_op(&self) -> Option<NativeScalarOp> {
        match self.f64_matrix_factory() {
            Some(F64MatrixFactory::Sqrt) => Some(NativeScalarOp::F64Sqrt),
            _ => None,
        }
    }

    #[inline]
    pub const fn f64_matrix_sum_axis(&self) -> Option<usize> {
        match self.f64_matrix_factory() {
            Some(F64MatrixFactory::Sum(axis)) => Some(axis as usize),
            _ => None,
        }
    }

    #[inline]
    pub const fn f64_matrix_transpose(&self) -> bool {
        matches!(self.f64_matrix_factory(), Some(F64MatrixFactory::Transpose))
    }

    #[inline]
    pub const fn f64_matrix_product(&self) -> bool {
        matches!(self.f64_matrix_factory(), Some(F64MatrixFactory::Product))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use F64MatrixFactory as Factory;
    use mech_core::SchemaDraft;

    fn schema(body: SchemaBody) -> Schema {
        SchemaDraft {
            dimension_parameters: Box::new([]),
            body,
        }
        .finalize()
        .unwrap()
    }

    fn matrix(width: FloatWidth, shape: [u64; 2]) -> Schema {
        schema(SchemaBody::Matrix {
            element: Box::new(SchemaBody::FloatingPoint(width)),
            dimensions: shape.map(DimensionExpr::Constant).into(),
        })
    }

    #[test]
    fn f64_matrix_factory_distinguishes_scalars_products_and_element_types() {
        let m = matrix(FloatWidth::W64, [3, 4]);
        let s = schema(SchemaBody::FloatingPoint(FloatWidth::W64));
        let other = matrix(FloatWidth::W32, [3, 4]);
        for (primitive, op) in [
            (Primitive::MatrixAdd, NativeScalarOp::F64Add),
            (Primitive::MatrixSubtract, NativeScalarOp::F64Sub),
            (Primitive::MatrixMultiply, NativeScalarOp::F64Mul),
            (Primitive::MatrixDivide, NativeScalarOp::F64Div),
        ] {
            for pair in [
                [m.clone(), s.clone()],
                [s.clone(), m.clone()],
                [m.clone(), m.clone()],
            ] {
                assert_eq!(
                    Factory::derive(primitive, &pair, &m),
                    Some(Factory::Elementwise(op))
                );
            }
            for pair in [[s.clone(), s.clone()], [other.clone(), m.clone()]] {
                assert_eq!(Factory::derive(primitive, &pair, &m), None);
            }
        }
        let pair = [m.clone(), m.clone()];
        assert_eq!(
            Factory::derive(Primitive::MatrixMatmul, &pair, &m),
            Some(Factory::Product)
        );
        assert_eq!(Factory::derive(Primitive::MatrixMatmul, &pair, &s), None);
        assert_eq!(
            Factory::derive(Primitive::MatrixMatmul, &[m.clone(), s], &m),
            None
        );
        for (primitive, kind) in [
            (Primitive::MatrixTranspose, Factory::Transpose),
            (Primitive::MatrixSqrt, Factory::Sqrt),
        ] {
            assert_eq!(
                Factory::derive(primitive, std::slice::from_ref(&m), &m),
                Some(kind)
            );
            assert_eq!(
                Factory::derive(primitive, std::slice::from_ref(&other), &m),
                None
            );
            assert_eq!(Factory::derive(primitive, &pair, &m), None);
        }
    }

    #[test]
    fn f64_matrix_factory_requires_the_selected_reduction_axis() {
        let input = matrix(FloatWidth::W64, [5, 7]);
        let left = matrix(FloatWidth::W64, [1, 7]);
        let right = matrix(FloatWidth::W64, [5, 1]);
        for (primitive, axis, valid, invalid) in [
            (Primitive::SumRows, 0, &left, &right),
            (Primitive::SumColumns, 1, &right, &left),
        ] {
            assert_eq!(
                Factory::derive(primitive, std::slice::from_ref(&input), valid),
                Some(Factory::Sum(axis))
            );
            assert_eq!(
                Factory::derive(primitive, std::slice::from_ref(&input), invalid),
                None
            );
            assert_eq!(Factory::derive(primitive, &[], valid), None);
        }
    }
}
