use super::{Schema, SchemaBody};
use crate::{DimensionExpr, DimensionOperator, DimensionParameterId, SemanticModelError};

#[cfg(feature = "no_std")]
use alloc::{boxed::Box, vec::Vec};
#[cfg(not(feature = "no_std"))]
use std::{boxed::Box, vec::Vec};

#[cfg_attr(feature = "serde", derive(Serialize))]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShapeInstance {
    parameter_values: Box<[u64]>,
}

impl Schema {
    pub fn instantiate_shape(
        &self,
        parameter_values: Box<[u64]>,
    ) -> Result<ShapeInstance, SemanticModelError> {
        self.validate_shape_parameters(&parameter_values)?;
        Ok(ShapeInstance { parameter_values })
    }

    /// A shape carries parameter values, not a schema identity. Revalidate all
    /// bounds and body extents against this schema without copying either one.
    pub(crate) fn validate_shape(&self, shape: &ShapeInstance) -> Result<(), SemanticModelError> {
        self.validate_shape_parameters(shape.parameter_values())
    }

    pub(crate) fn validate_shape_parameters(
        &self,
        parameter_values: &[u64],
    ) -> Result<(), SemanticModelError> {
        self.validate_parameter_bounds(parameter_values)?;
        evaluate_body_extents(&self.body, parameter_values)
    }

    /// Match the exact Matrix body and keep the cardinality proved by its
    /// bounds/extent check for the typed storage constructor.
    pub(crate) fn validate_matrix_cardinality(
        &self,
        shape: &ShapeInstance,
    ) -> Result<Option<u64>, SemanticModelError> {
        let SchemaBody::Matrix {
            element,
            dimensions,
        } = &self.body
        else {
            return Ok(None);
        };
        let parameters = shape.parameter_values();
        self.validate_parameter_bounds(parameters)?;
        evaluate_body_extents(element, parameters)?;
        matrix_cardinality(dimensions, parameters).map(Some)
    }

    fn validate_parameter_bounds(
        &self,
        parameter_values: &[u64],
    ) -> Result<(), SemanticModelError> {
        if parameter_values.len() != self.dimension_parameters.len() {
            return Err(SemanticModelError::ShapeParameterCountMismatchV1 {
                expected: self.dimension_parameters.len() as u32,
                actual: parameter_values.len() as u32,
            });
        }
        for (index, (parameter, value)) in self
            .dimension_parameters
            .iter()
            .zip(parameter_values.iter().copied())
            .enumerate()
        {
            let resolved = &parameter_values[..index];
            let lower = evaluate_dimension(parameter.lower_bound(), resolved)?;
            let upper = parameter
                .upper_bound()
                .map(|bound| evaluate_dimension(bound, resolved))
                .transpose()?;
            if value < lower || upper.is_some_and(|upper| value > upper) {
                return Err(SemanticModelError::ShapeBoundViolationV1 {
                    parameter: DimensionParameterId::new(index as u32),
                    value,
                    lower,
                    upper,
                });
            }
        }
        Ok(())
    }
}

impl ShapeInstance {
    /// Copy values into existing private storage without allocating. This does
    /// not validate them for a schema; the caller retains that obligation.
    pub(crate) fn copy_parameters_from(&mut self, source: &Self) -> Result<(), SemanticModelError> {
        if self.parameter_values.len() != source.parameter_values.len() {
            return Err(SemanticModelError::ShapeParameterCountMismatchV1 {
                expected: self.parameter_values.len() as u32,
                actual: source.parameter_values.len() as u32,
            });
        }
        self.parameter_values
            .copy_from_slice(&source.parameter_values);
        Ok(())
    }

    /// Update unpublished shape metadata without constructing another owner.
    /// Failure restores the previous validated instance, including its bounds.
    pub(crate) fn update_parameter_checked(
        &mut self,
        schema: &Schema,
        parameter: DimensionParameterId,
        value: u64,
    ) -> Result<(), SemanticModelError> {
        let at = parameter.get() as usize;
        let old = *self
            .parameter_values
            .get(at)
            .ok_or(SemanticModelError::UnknownDimensionParameterV1 { id: parameter })?;
        self.parameter_values[at] = value;
        if let Err(error) = schema.validate_shape_parameters(&self.parameter_values) {
            self.parameter_values[at] = old;
            return Err(error);
        }
        Ok(())
    }

    /// Move unpublished parameter storage into a solver. A completed shape
    /// must still be instantiated against its schema after changing values.
    pub(crate) fn into_parameter_values(self) -> Box<[u64]> {
        self.parameter_values
    }

    pub fn parameter_values(&self) -> &[u64] {
        &self.parameter_values
    }

    pub fn canonical_bytes(&self) -> Box<[u8]> {
        let mut bytes = Vec::with_capacity(5 + self.parameter_values.len() * 8);
        bytes.push(0x01);
        bytes.extend_from_slice(&(self.parameter_values.len() as u32).to_le_bytes());
        for value in &self.parameter_values {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.into_boxed_slice()
    }

    /// Resolves a schema dimension against this validated shape instance.
    #[inline]
    pub fn resolve_dimension(&self, expression: &DimensionExpr) -> Result<u64, SemanticModelError> {
        evaluate_dimension(expression, &self.parameter_values)
    }
}

/// Keep the common leaves in callers of shape validation and resolution.
/// This reads only the current parameter slice and grants no shape validity.
#[inline]
pub(crate) fn evaluate_dimension(
    expression: &DimensionExpr,
    values: &[u64],
) -> Result<u64, SemanticModelError> {
    match expression {
        DimensionExpr::Constant(value) => Ok(*value),
        DimensionExpr::Parameter(id) => values
            .get(id.get() as usize)
            .copied()
            .ok_or(SemanticModelError::UnknownDimensionParameterV1 { id: *id }),
        _ => evaluate_compound_dimension(expression, values),
    }
}

fn evaluate_compound_dimension(
    expression: &DimensionExpr,
    values: &[u64],
) -> Result<u64, SemanticModelError> {
    match expression {
        DimensionExpr::Hole => Err(SemanticModelError::UnresolvedDimensionHole),
        DimensionExpr::Constant(value) => Ok(*value),
        DimensionExpr::Parameter(id) => values
            .get(id.get() as usize)
            .copied()
            .ok_or(SemanticModelError::UnknownDimensionParameterV1 { id: *id }),
        DimensionExpr::Add(operands) => {
            let mut result = 0_u64;
            for operand in operands {
                result = result
                    .checked_add(evaluate_dimension(operand, values)?)
                    .ok_or(SemanticModelError::DimensionOverflowV1)?;
            }
            Ok(result)
        }
        DimensionExpr::Multiply(operands) => {
            let mut result = 1_u64;
            for operand in operands {
                result = result
                    .checked_mul(evaluate_dimension(operand, values)?)
                    .ok_or(SemanticModelError::DimensionOverflowV1)?;
            }
            Ok(result)
        }
        DimensionExpr::Min(operands) => evaluate_min_max(DimensionOperator::Min, operands, values),
        DimensionExpr::Max(operands) => evaluate_min_max(DimensionOperator::Max, operands, values),
    }
}

fn evaluate_min_max(
    operator: DimensionOperator,
    operands: &[DimensionExpr],
    values: &[u64],
) -> Result<u64, SemanticModelError> {
    let mut operands = operands.iter();
    let first = operands
        .next()
        .ok_or(SemanticModelError::EmptyMinMaxV1 { operator })?;
    let mut result = evaluate_dimension(first, values)?;
    for operand in operands {
        let operand = evaluate_dimension(operand, values)?;
        result = match operator {
            DimensionOperator::Min => result.min(operand),
            DimensionOperator::Max => result.max(operand),
            DimensionOperator::Add | DimensionOperator::Multiply => unreachable!(),
        };
    }
    Ok(result)
}

fn matrix_cardinality(
    dimensions: &[DimensionExpr],
    values: &[u64],
) -> Result<u64, SemanticModelError> {
    dimensions.iter().try_fold(1, |count: u64, dimension| {
        count
            .checked_mul(evaluate_dimension(dimension, values)?)
            .ok_or(SemanticModelError::DimensionOverflowV1)
    })
}

fn evaluate_body_extents(body: &SchemaBody, values: &[u64]) -> Result<(), SemanticModelError> {
    match body {
        SchemaBody::IntegerInterval(_) => {}
        SchemaBody::Enum { variants, .. } => {
            for variant in variants {
                if let Some(payload) = &variant.payload {
                    evaluate_body_extents(payload, values)?;
                }
            }
        }
        SchemaBody::Option(element) => evaluate_body_extents(element, values)?,
        SchemaBody::Tuple(elements) => {
            for element in elements {
                evaluate_body_extents(element, values)?;
            }
        }
        SchemaBody::Record(fields) => {
            for field in fields {
                evaluate_body_extents(&field.schema, values)?;
            }
        }
        SchemaBody::Matrix {
            element,
            dimensions,
        } => {
            evaluate_body_extents(element, values)?;
            matrix_cardinality(dimensions, values)?;
        }
        SchemaBody::Table { columns, rows } => {
            for column in columns {
                evaluate_body_extents(&column.schema, values)?;
            }
            evaluate_extent(rows, values)?;
        }
        SchemaBody::Set {
            element,
            cardinality,
        } => {
            evaluate_body_extents(element, values)?;
            evaluate_extent(cardinality, values)?;
        }
        SchemaBody::Map {
            key,
            value,
            cardinality,
        } => {
            evaluate_body_extents(key, values)?;
            evaluate_body_extents(value, values)?;
            evaluate_extent(cardinality, values)?;
        }
        SchemaBody::Bool
        | SchemaBody::Dynamic
        | SchemaBody::UnsignedInteger(_)
        | SchemaBody::SignedInteger(_)
        | SchemaBody::FloatingPoint(_)
        | SchemaBody::Complex(_)
        | SchemaBody::Rational64
        | SchemaBody::String
        | SchemaBody::Id
        | SchemaBody::Index
        | SchemaBody::Atom(_)
        | SchemaBody::ReifiedType => {}
    }
    Ok(())
}

fn evaluate_extent(extent: &crate::ExtentSpec, values: &[u64]) -> Result<(), SemanticModelError> {
    match extent {
        crate::ExtentSpec::Exact(value)
        | crate::ExtentSpec::Dynamic {
            upper_bound: Some(value),
        } => {
            evaluate_dimension(value, values)?;
        }
        crate::ExtentSpec::Dynamic { upper_bound: None } => {}
    }
    Ok(())
}
