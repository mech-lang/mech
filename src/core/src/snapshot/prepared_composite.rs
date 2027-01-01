//! Immutable schema relations for current flat aggregate construction.
//! Unsupported relations retain the general shape solver and binder.
use super::{
    CompositeSnapshotConstructor, F64MatrixPackConstructor, MAX_F64_MATRIX_PACK_FIELDS,
    SnapshotValueError,
};
use crate::{
    DimensionExpr, DimensionLifetime, SchemaBody, SchemaId, SchemaKey, SchemaTable, ShapeInstance,
};
#[cfg(all(feature = "no_std", not(feature = "std")))]
use alloc::{boxed::Box, sync::Arc, vec::Vec};
#[cfg(any(not(feature = "no_std"), feature = "std"))]
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct CompositeSnapshotRecipe {
    schema: SchemaId,
    schemas: Arc<SchemaTable>,
    inputs: Box<[(SchemaId, SchemaKey, bool)]>,
    axes: Box<[Axis]>,
    parameters: usize,
}

#[derive(Clone, Debug)]
struct Axis {
    input: usize,
    expected: DimensionExpr,
    actual: DimensionExpr,
}

impl CompositeSnapshotRecipe {
    /// Compile only structural relations. Each later binding validates fresh
    /// shapes; neither current values nor dimensions are preparation facts.
    pub fn derive(
        schema: SchemaId,
        inputs: &[SchemaId],
        schemas: Arc<SchemaTable>,
    ) -> Option<Self> {
        let definition = schemas.get(schema)?;
        if !definition.dimension_parameters().iter().all(|p| {
            p.lifetime() == DimensionLifetime::Turn
                && p.lower_bound() == &DimensionExpr::Constant(0)
                && p.upper_bound().is_none()
        }) {
            return None;
        }
        let fields: Vec<_> = match definition.body() {
            SchemaBody::Tuple(fields) => fields.iter().collect(),
            SchemaBody::Record(fields) => fields.iter().map(|field| &field.schema).collect(),
            _ => return None,
        };
        if fields.len() != inputs.len() {
            return None;
        }
        let closed = |body: &SchemaBody| {
            (crate::SchemaDraft {
                body: body.clone(),
                dimension_parameters: Box::new([]),
            })
            .finalize()
            .is_ok()
        };
        let mut axes = Vec::new();
        let mut bound = vec![false; definition.dimension_parameters().len()];
        let mut children = Vec::with_capacity(inputs.len());
        for (input, (&id, expected)) in inputs.iter().zip(fields).enumerate() {
            let actual = schemas.entry(id)?;
            match (expected, actual.schema().body()) {
                (
                    SchemaBody::Matrix {
                        element: e,
                        dimensions: ed,
                    },
                    SchemaBody::Matrix {
                        element: a,
                        dimensions: ad,
                    },
                ) if e == a && ed.len() == ad.len() && closed(e) => {
                    for (expected, actual) in ed.iter().zip(ad) {
                        match expected {
                            DimensionExpr::Constant(_) => {}
                            DimensionExpr::Parameter(id) => {
                                *bound.get_mut(id.get() as usize)? = true
                            }
                            _ => return None,
                        }
                        axes.push(Axis {
                            input,
                            expected: expected.clone(),
                            actual: actual.clone(),
                        });
                    }
                }
                _ if closed(expected)
                    && (expected == actual.schema().body()
                        || crate::type_system::resolved_value::accepts_unbounded_set_component(
                            expected, actual.schema().body(),
                        )) => {}
                _ => return None,
            }
            children.push((id, actual.key(), matches!(expected, SchemaBody::Dynamic)));
        }
        if bound.iter().any(|bound| !bound) {
            return None;
        }
        let parameters = bound.len();
        Some(Self {
            schema,
            schemas,
            inputs: children.into(),
            axes: axes.into(),
            parameters,
        })
    }

    /// Bind current matrix extents directly to the prepared aggregate axes.
    /// Simple child dimensions need no allocated ShapeInstance. The exact
    /// schema solver remains the authority for compound child dimensions.
    pub fn bind_f64_matrices(
        &self,
        count: usize,
        current: impl Fn(usize) -> Option<(SchemaId, [u64; 2])>,
    ) -> Option<F64MatrixPackConstructor> {
        if count == 0
            || count > MAX_F64_MATRIX_PACK_FIELDS
            || count != self.inputs.len()
            || self.axes.len() != count * 2
            || self.parameters > count * 2
        {
            return None;
        }
        let mut lengths = [0; MAX_F64_MATRIX_PACK_FIELDS];
        let mut parameters = [None; MAX_F64_MATRIX_PACK_FIELDS * 2];
        for (index, (&(id, _, dynamic), axes)) in self
            .inputs
            .iter()
            .zip(self.axes.chunks_exact(2))
            .enumerate()
        {
            let (actual, extents) = current(index)?;
            if dynamic
                || actual != id
                || !f64_matrix_extents_admitted(self.schemas.get(id)?, extents)
            {
                return None;
            }
            lengths[index] = usize::try_from(extents[0].checked_mul(extents[1])?).ok()?;
            for (axis, extent) in axes.iter().zip(extents) {
                if axis.input != index {
                    return None;
                }
                match axis.expected {
                    DimensionExpr::Constant(value) if value == extent => {}
                    DimensionExpr::Parameter(id) => {
                        let parameter = parameters[..self.parameters].get_mut(id.get() as usize)?;
                        if parameter.is_some_and(|value| value != extent) {
                            return None;
                        }
                        *parameter = Some(extent);
                    }
                    _ => return None,
                }
            }
        }
        let mut values = vec![0; self.parameters];
        for (value, established) in values.iter_mut().zip(parameters) {
            *value = established?;
        }
        let shape = self
            .schemas
            .get(self.schema)?
            .instantiate_shape(values.into_boxed_slice())
            .ok()?;
        Some(F64MatrixPackConstructor {
            schema: self.schema,
            shape,
            lengths,
            count,
            schemas: Arc::clone(&self.schemas),
        })
    }

    /// Bind current canonical child headers without closing and cloning their
    /// schemas. The private recipe proves the unchanged structural relation;
    /// this call still checks every current bound, extent and shared axis.
    /// Callers admit the ordinary binding envelope before invoking this method.
    pub fn bind<'a>(
        &self,
        count: usize,
        current: impl Fn(usize) -> Option<(SchemaId, &'a ShapeInstance)>,
    ) -> Result<CompositeSnapshotConstructor, SnapshotValueError> {
        let output = self
            .schemas
            .entry(self.schema)
            .expect("prepared output remains present");
        let mismatch =
            || SnapshotValueError::SnapshotSchemaDefinitionMismatch { key: output.key() };
        if count != self.inputs.len() {
            return Err(mismatch());
        }
        // Snapshot each caller-supplied header once. Even a stateful Fn cannot
        // substitute a different shape after validation or dimension checks.
        let children = self
            .inputs
            .iter()
            .enumerate()
            .map(|(index, &(id, key, dynamic))| {
                let (actual, shape) = current(index).ok_or_else(mismatch)?;
                if actual != id {
                    return Err(mismatch());
                }
                self.schemas
                    .get(id)
                    .expect("prepared input remains present")
                    .validate_shape(shape)
                    .map_err(|_| mismatch())?;
                Ok((key, shape.clone(), dynamic))
            })
            .collect::<Result<Vec<_>, SnapshotValueError>>()?
            .into_boxed_slice();
        let mut parameters = vec![0; self.parameters];
        for axis in &self.axes {
            let shape = &children[axis.input].1;
            let actual = shape
                .resolve_dimension(&axis.actual)
                .map_err(|_| mismatch())?;
            if let DimensionExpr::Parameter(id) = axis.expected {
                parameters[id.get() as usize] = actual;
            }
        }
        let shape = output
            .schema()
            .instantiate_shape(parameters.into_boxed_slice())
            .map_err(|_| mismatch())?;
        for axis in &self.axes {
            let child = &children[axis.input].1;
            if child
                .resolve_dimension(&axis.actual)
                .map_err(|_| mismatch())?
                != shape
                    .resolve_dimension(&axis.expected)
                    .map_err(|_| mismatch())?
            {
                return Err(mismatch());
            }
        }
        Ok(CompositeSnapshotConstructor {
            schema: self.schema,
            shape,
            children,
            schemas: Arc::clone(&self.schemas),
        })
    }
}

fn f64_matrix_extents_admitted(schema: &crate::Schema, extents: [u64; 2]) -> bool {
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = schema.body()
    else {
        return false;
    };
    if element.as_ref() != &SchemaBody::FloatingPoint(crate::FloatWidth::W64)
        || dimensions.len() != extents.len()
    {
        return false;
    }
    let parameter_count = schema.dimension_parameters().len();
    let mut parameters = [None; 2];
    if parameter_count <= parameters.len() {
        let parameters = &mut parameters[..parameter_count];
        for (expression, extent) in dimensions.iter().zip(extents) {
            match expression {
                DimensionExpr::Constant(value) if *value == extent => {}
                DimensionExpr::Constant(_) => return false,
                DimensionExpr::Parameter(id) => {
                    let Some(parameter) = parameters.get_mut(id.get() as usize) else {
                        return false;
                    };
                    if parameter.is_some_and(|value| value != extent) {
                        return false;
                    }
                    *parameter = Some(extent);
                }
                _ => return crate::shape_for_resolved_extents(schema, &extents).is_ok(),
            }
        }
        if parameters.iter().all(Option::is_some) {
            let mut values = [0; 2];
            for (out, value) in values.iter_mut().zip(parameters.iter()) {
                *out = value.unwrap_or_default();
            }
            return schema
                .validate_shape_parameters(&values[..parameter_count])
                .is_ok();
        }
    }
    crate::shape_for_resolved_extents(schema, &extents).is_ok()
}
