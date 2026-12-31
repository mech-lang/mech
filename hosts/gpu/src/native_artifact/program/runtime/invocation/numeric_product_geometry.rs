//! Prepare constant product shapes and reuse one exact runtime shape per source region.
//! The runtime cache keeps only geometry and source bounds. Each entry still
//! validates the current owners, resolves its publication shape, and pays its bill.
use super::*;
use crate::native_artifact::program::prepare::{
    ProgramMetadata, numeric_product_epilogues::Candidate,
};
use mech_core::{DimensionExpr, FloatWidth, SchemaBody};
use std::sync::OnceLock;

#[derive(Debug, Default)]
pub(in crate::native_artifact) struct ProductGeometries {
    entries: Vec<((usize, Option<usize>), ProductSite)>,
}

#[derive(Debug)]
struct ProductSite {
    geometry: PreparedGeometry,
    alias_byte_weights: Box<[(usize, u64)]>,
}

#[derive(Debug)]
enum PreparedGeometry {
    Fixed(GeometryAtAxes),
    Observed(OnceLock<GeometryAtAxes>),
}

#[derive(Debug)]
struct GeometryAtAxes {
    input_axes: [[usize; 2]; MAX_INPUTS],
    base: ProductGeometry,
}

impl ProductGeometries {
    pub(in crate::native_artifact) fn derive(m: &ProgramMetadata) -> Self {
        let mut entries = Vec::new();
        for site in 0..m.plan.blocks().len() {
            if let Some(recipe) = m.numeric_binary.epilogue(site)
                && let Some(prepared) = ProductSite::derive(m, recipe, true)
            {
                entries.push(((site, None), prepared));
            }
            if let Some(pack) = m.numeric_binary.pack(site) {
                for (field, recipe) in pack.fields.iter().enumerate() {
                    if let Some(prepared) = ProductSite::derive(m, recipe, false) {
                        entries.push(((site, Some(field)), prepared));
                    }
                }
            }
        }
        entries.shrink_to_fit();
        Self { entries }
    }

    fn get(&self, site: usize, field: Option<usize>) -> Option<&ProductSite> {
        let at = self
            .entries
            .binary_search_by_key(&(site, field), |(key, _)| *key)
            .ok()?;
        Some(&self.entries[at].1)
    }

    #[cfg(test)]
    pub(in crate::native_artifact) fn contains_fixed(
        &self,
        site: usize,
        field: Option<usize>,
    ) -> bool {
        self.get(site, field)
            .is_some_and(|entry| matches!(&entry.geometry, PreparedGeometry::Fixed(_)))
    }

    #[cfg(test)]
    pub(in crate::native_artifact) fn observed_axes(
        &self,
        site: usize,
        field: Option<usize>,
    ) -> Option<[[usize; 2]; MAX_INPUTS]> {
        let PreparedGeometry::Observed(observed) = &self.get(site, field)?.geometry else {
            return None;
        };
        observed.get().map(|entry| entry.input_axes)
    }
}

impl ProductSite {
    fn derive(m: &ProgramMetadata, recipe: &Candidate, materialize_shape: bool) -> Option<Self> {
        let mut weights = [0u64; MAX_INPUTS];
        for step in &recipe.steps {
            if let Step::Alias {
                source: Source::External(index),
                ..
            } = step
            {
                // The constant part of each alias already belongs to the base bill.
                weights[*index] = weights[*index].checked_add(ALIAS_BYTE_WORK)?;
            }
        }
        let alias_byte_weights = weights
            .into_iter()
            .enumerate()
            .filter(|(_, w)| *w != 0)
            .collect();
        let geometry = if let Some(input_axes) = declared_axes(m, recipe) {
            let base =
                m.derive_product_geometry(recipe, input_axes, [0; MAX_INPUTS], materialize_shape)?;
            PreparedGeometry::Fixed(GeometryAtAxes { input_axes, base })
        } else {
            PreparedGeometry::Observed(OnceLock::new())
        };
        Some(Self {
            geometry,
            alias_byte_weights,
        })
    }
}

fn declared_axes(m: &ProgramMetadata, recipe: &Candidate) -> Option<[[usize; 2]; MAX_INPUTS]> {
    let mut input_axes = [[1usize; 2]; MAX_INPUTS];
    for (at, &id) in recipe.external.iter().enumerate() {
        let axes = input_axes.get_mut(at)?;
        let ty = &m.plan.values()[id.get() as usize];
        if ty.scalar_kind() == Some(NativeScalarKind::F64) {
            continue;
        }
        let SchemaBody::Matrix {
            element,
            dimensions,
        } = ty.definition().body()
        else {
            return None;
        };
        let [
            DimensionExpr::Constant(rows),
            DimensionExpr::Constant(columns),
        ] = dimensions.as_ref()
        else {
            return None;
        };
        if element.as_ref() != &SchemaBody::FloatingPoint(FloatWidth::W64)
            || !ty.definition().dimension_parameters().is_empty()
        {
            return None;
        }
        *axes = [
            usize::try_from(*rows).ok()?,
            usize::try_from(*columns).ok()?,
        ];
    }
    Some(input_axes)
}

fn current_alias_work(
    compute: u64,
    credit: u64,
    weights: &[(usize, u64)],
    bytes: &[u64; MAX_INPUTS],
) -> Option<(u64, u64)> {
    let additional = weights.iter().try_fold(0u64, |sum, &(at, weight)| {
        sum.checked_add(bytes[at].checked_mul(weight)?)
    })?;
    Some((
        compute.checked_add(additional)?,
        credit.checked_add(additional.checked_mul(COMPUTE_CREDIT)?)?,
    ))
}

#[cfg(test)]
#[test]
fn numeric_product_epilogues_fixed_alias_work_uses_current_owners_and_checks_overflow() {
    let mut bytes = [0; MAX_INPUTS];
    bytes[1] = 3;
    bytes[4] = 11;
    let weights = [(1, 8), (4, 4)];
    assert_eq!(
        current_alias_work(100, 400, &weights, &bytes),
        Some((168, 604))
    );
    bytes[4] = u64::MAX;
    assert_eq!(current_alias_work(100, 400, &weights, &bytes), None);
    assert_eq!(current_alias_work(100, 400, &[], &bytes), Some((100, 400)));
    assert_eq!(current_alias_work(u64::MAX, 0, &weights[..1], &bytes), None);
    assert_eq!(current_alias_work(0, u64::MAX, &weights[..1], &bytes), None);
}

impl ProgramMetadata {
    pub(in crate::native_artifact::program::runtime) fn product_geometry(
        &self,
        site: usize,
        field: Option<usize>,
        recipe: &Candidate,
        axes: [[usize; 2]; MAX_INPUTS],
        bytes: [u64; MAX_INPUTS],
    ) -> Option<ProductGeometry> {
        let materialize_shape = field.is_none();
        let Some(entry) = self.product_geometries.get(site, field) else {
            return self.derive_product_geometry(recipe, axes, bytes, materialize_shape);
        };
        let compose = |base: &ProductGeometry| {
            let (compute, credit) =
                current_alias_work(base.compute, base.credit, &entry.alias_byte_weights, &bytes)?;
            Some(ProductGeometry {
                compute,
                credit,
                ..base.clone()
            })
        };
        match &entry.geometry {
            PreparedGeometry::Fixed(binding) if binding.input_axes == axes => {
                compose(&binding.base)
            }
            PreparedGeometry::Observed(observed) => match observed.get() {
                Some(binding) if binding.input_axes == axes => {
                    let mut geometry = compose(&binding.base)?;
                    if materialize_shape {
                        let schema = self.plan.values()[recipe.output.get() as usize].definition();
                        let [rows, columns, _] = geometry.axes;
                        geometry.shape =
                            Some(recipe.output_shape.resolve(schema, [rows, columns])?);
                    }
                    Some(geometry)
                }
                Some(_) => self.derive_product_geometry(recipe, axes, bytes, materialize_shape),
                None => {
                    let mut base = self.derive_product_geometry(
                        recipe,
                        axes,
                        [0; MAX_INPUTS],
                        materialize_shape,
                    )?;
                    // The descriptor retains only inline data for observed shapes.
                    // The fresh result keeps its independently constructed shape.
                    let shape = base.shape.take();
                    let mut geometry = compose(&base)?;
                    geometry.shape = shape;
                    let _ = observed.set(GeometryAtAxes {
                        input_axes: axes,
                        base,
                    });
                    Some(geometry)
                }
            },
            PreparedGeometry::Fixed(_) => {
                self.derive_product_geometry(recipe, axes, bytes, materialize_shape)
            }
        }
    }
}
