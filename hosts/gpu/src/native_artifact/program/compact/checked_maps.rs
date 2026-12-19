//! Private whole-collection evaluation with checked replay on refusal.
//! Each leaf proves its own accesses and arithmetic. Both use the same
//! cursor, allocation-order gate, private loan and publication point.
use super::{
    gather_folds, integer_windows, layout::Layout, owner_flow::OwnerFlow, recipes::Recipe,
};
use crate::native_artifact::NativeCompileError;
use cranelift_module::{FuncId, Module};
use mech_engine::native_artifact::{
    NativeAggregateWord as Lane, NativeControlLoop as Control, NativeMatchValue as Value,
    NativeProgramArtifactPlan as Plan, NativeProgramReadRole as Read,
    NativeScalarAggregateAction as Aggregate,
};

enum Leaf {
    Window(integer_windows::Window),
    Gather(gather_folds::Fold),
}

pub(super) struct Map {
    pub collection: u32,
    pub first: u64,
    pub count: u64,
    pub inputs: Vec<(Value, u64)>,
    leaf: Leaf,
}

impl Map {
    pub(super) fn derive(
        plan: &Plan,
        layout: &Layout,
        recipes: &[Recipe],
        owners: &OwnerFlow,
        owns: &impl Fn(usize) -> bool,
        iteration: u32,
    ) -> Option<Self> {
        if let Some(window) =
            integer_windows::Window::derive(plan, layout, recipes, owners, owns, iteration)
        {
            return Some(Self {
                collection: window.collection,
                first: window.first,
                count: window.count,
                inputs: window
                    .inputs
                    .iter()
                    .map(|input| (input.value, input.end))
                    .collect(),
                leaf: Leaf::Window(window),
            });
        }
        let fold = gather_folds::Fold::derive(plan, layout, recipes, owners, owns, iteration)?;
        Some(Self {
            collection: fold.collection,
            first: 1,
            count: fold.count,
            inputs: fold.inputs(),
            leaf: Leaf::Gather(fold),
        })
    }

    pub(super) fn requires_vector(&self) -> bool {
        matches!(self.leaf, Leaf::Gather(_))
    }

    pub(super) fn heap_scratch_bytes(&self) -> Option<u64> {
        match &self.leaf {
            Leaf::Window(window) => window.heap_scratch_bytes(),
            Leaf::Gather(_) => None,
        }
    }

    pub(super) fn gather_summary(&self, site: usize) -> Option<serde_json::Value> {
        match &self.leaf {
            Leaf::Window(_) => None,
            Leaf::Gather(fold) => Some(fold.summary(site)),
        }
    }

    pub(super) fn define<M: Module>(&self, module: &mut M) -> Result<FuncId, NativeCompileError> {
        match &self.leaf {
            Leaf::Window(window) => integer_windows::define(module, window),
            Leaf::Gather(fold) => fold.define(module),
        }
    }
}

/// Symbolic evaluation may only project through a tag it already knows.
pub(super) fn aggregate<W: Copy + Eq>(
    layout: &Layout,
    action: &Aggregate,
    bits: impl Fn(u64) -> W,
    literal: impl Fn(W) -> Option<u64>,
    words: impl Fn(Value) -> Option<Vec<W>>,
) -> Option<(Value, Vec<W>)> {
    let project = |source, guards: &[(usize, u32)]| {
        let values = words(source)?;
        guards
            .iter()
            .all(|&(at, tag)| values.get(at) == Some(&bits(u64::from(tag))))
            .then_some(values)
    };
    Some(match action {
        Aggregate::Copy { source, output } => (*output, words(*source)?),
        Aggregate::Pack {
            output,
            words: packed,
        } => {
            let result = packed
                .iter()
                .map(|part| match *part {
                    Lane::Scalar(value) => {
                        let [word] = words(value)?[..] else {
                            return None;
                        };
                        Some(word)
                    }
                    Lane::Field(value, at) => words(value)?.get(at).copied(),
                    Lane::Constant(value) => Some(bits(value)),
                })
                .collect::<Option<Vec<_>>>()?;
            (*output, result)
        }
        Aggregate::Project {
            source,
            offset,
            guards,
            output,
        } => {
            let value = project(*source, guards)?;
            let end = offset.checked_add(layout.ty(output.get()).words)?;
            (*output, value.get(*offset..end)?.to_vec())
        }
        Aggregate::Observe {
            source,
            offset,
            ordinal: Some(tag),
            guards,
            output,
        } => {
            let value = project(*source, guards)?;
            let actual = *value.get(*offset)?;
            // Only literal discriminants may decide a route. A symbolic
            // value being unequal to a literal proves nothing at runtime.
            let actual = literal(actual)?;
            (*output, vec![bits(u64::from(actual == u64::from(*tag)))])
        }
        _ => return None,
    })
}

/// Eliding a visit must leave no outside user of any computed scalar.
pub(super) fn closed(
    plan: &Plan,
    values: impl Iterator<Item = Value>,
    visited: impl Fn(u32) -> bool,
) -> Option<()> {
    let facts = plan.facts();
    for value in values {
        for role in facts.read_roles(value).ok()? {
            let site = match *role {
                Read::Action(site) | Read::Terminator(site) => site,
                Read::LoopSeed(id) | Read::LoopNext(id) | Read::LoopReturned(id) => {
                    let Control::Tail(tail) = plan.iterations().get(id as usize)? else {
                        return None;
                    };
                    match role {
                        Read::LoopSeed(_) => tail.initialize(),
                        Read::LoopNext(_) => tail.latch(),
                        _ => tail.finish(),
                    }
                }
                _ => return None,
            };
            if !visited(site) {
                return None;
            }
        }
    }
    Some(())
}
