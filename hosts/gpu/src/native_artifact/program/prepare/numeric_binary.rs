//! Same-plan selected typed matrix operations; no values, pointers or permits.
use super::numeric_product_packs::{Candidate as ProductPack, ObservedGeometry};
use super::numeric_product_shape::OutputShape;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeProgramFacts as Facts,
    NativeScalarOp,
};
pub(in crate::native_artifact) const HEADER_WORK: u64 = 32768;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum Kind {
    Elementwise(NativeScalarOp),
    Unary(NativeScalarOp),
    Product,
    Sum {
        axis: usize,
        input: [Option<u64>; 2],
    },
    Transpose {
        input: [Option<u64>; 2],
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Operation {
    pub operands: Vec<u32>,
    pub output: u32,
    pub kind: Kind,
    pub output_shape: OutputShape,
}
#[derive(Debug, Default)]
pub(in crate::native_artifact) struct Layout {
    sites: Box<[Option<Operation>]>,
    packs: std::collections::BTreeMap<usize, PreparedPack>,
    epilogues: Box<[Option<super::numeric_product_epilogues::Candidate>]>,
    // Prefix views are rare; do not reserve a full candidate at every block.
    transpose_epilogues:
        std::collections::BTreeMap<usize, super::numeric_product_epilogues::Candidate>,
}
#[derive(Debug)]
struct PreparedPack {
    source: ProductPack,
    // Allocate only for source-proved packs. Keep the large inline geometry
    // out of both the sparse tree's spare entries and ordinary metadata.
    observed: Box<ObservedGeometry>,
}

fn constant_axes(
    template: &mech_engine::native_artifact::NativeProgramLibraryTemplate,
) -> Option<[Option<u64>; 2]> {
    let mech_core::SchemaBody::Matrix { dimensions, .. } = template.inputs().first()?.body() else {
        return None;
    };
    if dimensions.len() != 2 {
        return None;
    }
    Some(std::array::from_fn(|at| match dimensions[at] {
        mech_core::DimensionExpr::Constant(value) => Some(value),
        _ => None,
    }))
}
#[cfg(test)]
thread_local! {
    pub(in crate::native_artifact) static DERIVATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Layout {
    pub fn derive_with_facts(facts: &Facts<'_>) -> Result<Self, &'static str> {
        Self::derive_for(facts, true)
    }

    // Only the managed product loan can cancel and replay the exact source
    // graph. Compact consumers keep their own original checked operations.
    pub(super) fn derive_for(facts: &Facts<'_>, replay: bool) -> Result<Self, &'static str> {
        #[cfg(test)]
        DERIVATIONS.set(DERIVATIONS.get() + 1);
        facts.validate_current_visits()?;
        let plan = facts.plan();
        let sites = plan
            .blocks()
            .iter()
            .enumerate()
            .map(|(site, block)| {
                let Action::LibraryCall {
                    operands, output, ..
                } = block.action()
                else {
                    return Ok(None);
                };
                let Some(template) = plan.prepared_library_template(site)? else {
                    return Ok(None);
                };
                if operands.len() != template.inputs().len()
                    || operands
                        .iter()
                        .zip(template.inputs())
                        .any(|(v, s)| plan.values()[v.get() as usize].definition() != s)
                    || plan.values()[output.get() as usize].definition() != template.output()
                {
                    return Ok(None);
                }
                let kind = template
                    .f64_matrix_binary_op()
                    .map(Kind::Elementwise)
                    .or_else(|| template.f64_matrix_unary_op().map(Kind::Unary))
                    .or_else(|| template.f64_matrix_product().then_some(Kind::Product))
                    .or_else(|| {
                        template.f64_matrix_sum_axis().and_then(|axis| {
                            Some(Kind::Sum {
                                axis,
                                input: constant_axes(template)?,
                            })
                        })
                    })
                    .or_else(|| {
                        template.f64_matrix_transpose().then_some(())?;
                        Some(Kind::Transpose {
                            input: constant_axes(template)?,
                        })
                    });
                Ok(kind.map(|kind| Operation {
                    operands: operands.iter().map(|v| v.get()).collect(),
                    output: output.get(),
                    kind,
                    output_shape: OutputShape::derive(template.output()),
                }))
            })
            .collect::<Result<Box<[_]>, &'static str>>()?;
        if sites.iter().all(Option::is_none) {
            return Ok(Self::default());
        }
        let mut result = Self {
            packs: std::collections::BTreeMap::new(),
            epilogues: vec![None; sites.len()].into_boxed_slice(),
            transpose_epilogues: std::collections::BTreeMap::new(),
            sites,
        };
        for recipe in super::numeric_product_epilogues::derive(facts, &result, replay) {
            let entry = recipe.entry as usize;
            result.epilogues[entry] = Some(recipe);
        }
        for recipe in super::numeric_product_epilogues::derive_views(facts, &result, replay) {
            let entry = recipe.entry as usize;
            result.transpose_epilogues.insert(entry, recipe);
        }
        // A packed field must contain a selected matrix product. Standalone
        // reductions and broadcasts above can still have their own epilogues.
        if !result.sites.iter().flatten().any(|op| op.kind == Kind::Product) {
            return Ok(result);
        }
        for recipe in super::numeric_product_packs::derive(facts, &result, replay) {
            result.packs.insert(
                recipe.entry as usize,
                PreparedPack { source: recipe, observed: Box::default() },
            );
        }
        Ok(result)
    }
    pub fn pack(&self, site: usize) -> Option<&ProductPack> {
        Some(&self.packs.get(&site)?.source)
    }
    pub(in crate::native_artifact::program) fn prepared_pack(&self, site: usize) -> Option<(&ProductPack, &ObservedGeometry)> {
        let pack = self.packs.get(&site)?;
        Some((&pack.source, &pack.observed))
    }
    pub fn transpose_epilogue(
        &self,
        site: usize,
    ) -> Option<&super::numeric_product_epilogues::Candidate> {
        self.transpose_epilogues.get(&site)
    }
    pub fn epilogue(&self, site: usize) -> Option<&super::numeric_product_epilogues::Candidate> {
        self.transpose_epilogue(site)
            .or_else(|| self.epilogues.get(site)?.as_ref())
    }
    #[cfg(feature = "canonical-native-program")]
    pub fn has_product_tree(&self) -> bool {
        (0..self.epilogues.len()).any(|site| {
            self.epilogue(site)
                .is_some_and(|recipe| recipe.product_tree_roots().is_some())
        })
    }
    pub fn epilogue_arguments(&self) -> usize {
        self.epilogues
            .iter()
            .flatten()
            .chain(self.transpose_epilogues.values())
            .map(|r| r.scalars.len())
            .max()
            .unwrap_or(0)
            .max(
                self.packs
                    .values()
                    .map(|pack| pack.source.scalars.len())
                    .max()
                    .unwrap_or(0),
            )
    }
    pub fn at(&self, site: usize) -> Option<&Operation> {
        self.sites.get(site)?.as_ref()
    }
}
