//! Fixed geometry follows from the admitted source types and selected factories.
//! Only the current owner's retained-byte contribution to an external alias varies.
use super::*;
use crate::native_artifact::program::prepare::{
    ProgramMetadata, numeric_product_epilogues::Candidate,
};
use mech_core::{DimensionExpr, FloatWidth, SchemaBody};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub(in crate::native_artifact) struct FixedProductGeometries {
    entries: BTreeMap<(usize, Option<usize>), FixedProduct>,
}

#[derive(Debug)]
struct FixedProduct {
    input_axes: [[usize; 2]; MAX_INPUTS],
    base: ProductGeometry,
    alias_byte_weights: Box<[(usize, u64)]>,
}

impl FixedProductGeometries {
    pub(in crate::native_artifact) fn derive(m: &ProgramMetadata) -> Self {
        let mut result = Self::default();
        for site in 0..m.plan.blocks().len() {
            if let Some(recipe) = m.numeric_binary.epilogue(site)
                && let Some(fixed) = FixedProduct::derive(m, recipe, true)
            {
                result.entries.insert((site, None), fixed);
            }
            if let Some(pack) = m.numeric_binary.pack(site) {
                for (field, recipe) in pack.fields.iter().enumerate() {
                    if let Some(fixed) = FixedProduct::derive(m, recipe, false) {
                        result.entries.insert((site, Some(field)), fixed);
                    }
                }
            }
        }
        result
    }

    #[cfg(test)]
    pub(in crate::native_artifact) fn contains(&self, site: usize, field: Option<usize>) -> bool {
        self.entries.contains_key(&(site, field))
    }
}

impl FixedProduct {
    fn derive(m: &ProgramMetadata, recipe: &Candidate, materialize_shape: bool) -> Option<Self> {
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
        let base = m.derive_product_geometry(recipe, input_axes, [0; MAX_INPUTS], materialize_shape)?;
        let mut weights = [0u64; MAX_INPUTS];
        for step in &recipe.steps {
            if let Step::Alias {
                source: Source::External(index),
                ..
            } = step
            {
                // The constant 128 part of each source alias already belongs to base.
                weights[*index] = weights[*index].checked_add(ALIAS_BYTE_WORK)?;
            }
        }
        let alias_byte_weights = weights
            .into_iter()
            .enumerate()
            .filter(|(_, w)| *w != 0)
            .collect();
        Some(Self {
            input_axes,
            base,
            alias_byte_weights,
        })
    }

    fn with_current_bytes(&self, bytes: [u64; MAX_INPUTS]) -> Option<ProductGeometry> {
        let (compute, credit) = current_alias_work(
            self.base.compute,
            self.base.credit,
            &self.alias_byte_weights,
            &bytes,
        )?;
        Some(ProductGeometry {
            compute,
            credit,
            ..self.base.clone()
        })
    }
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
        if let Some(fixed) = self.fixed_product_geometries.entries.get(&(site, field))
            && fixed.input_axes == axes
        {
            return fixed.with_current_bytes(bytes);
        }
        self.derive_product_geometry(recipe, axes, bytes, field.is_none())
    }
}
