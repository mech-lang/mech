//! Source-kind facts for the internal register class of one numeric phase.
//! These select only bit-preserving SSA homes. No view, ownership, arithmetic,
//! resource or publication authority is added or read from an image caller.
use crate::native_artifact::codegen::control::plan::CodePlan;
use crate::native_artifact::program::prepare::{
    readonly_numeric::{self, Operation},
    tail::Region,
};
use mech_engine::native_artifact::NativeScalarKind as Kind;
use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};

pub(super) fn derive(
    code: CodePlan<'_>,
    region: &Region,
    shadow: usize,
    slots: &BTreeSet<usize>,
) -> BTreeSet<usize> {
    let CodePlan::Program(program) = code else {
        return BTreeSet::new();
    };
    let Some(proof) = &region.numeric else {
        return BTreeSet::new();
    };
    if proof.phase.is_none()
        || region.numeric_tree.is_some()
        || proof
            .actions
            .iter()
            .any(|(_, a)| matches!(a, Operation::Fallback))
        || !proof
            .actions
            .iter()
            .any(|(_, a)| matches!(a, Operation::Map { .. } | Operation::Reduce { .. }))
    {
        return BTreeSet::new();
    }
    let mut kinds = BTreeMap::<usize, Option<Kind>>::new();
    let mut add = |slot, kind| match kinds.entry(slot) {
        Entry::Vacant(e) => {
            e.insert(Some(kind));
        }
        Entry::Occupied(mut e) => {
            if *e.get() != Some(kind) {
                e.insert(None);
            }
        }
    };
    // Native scalar value IDs are raw source homes. Aggregate/pointer/private
    // metadata slots are not value IDs and must acquire independent facts.
    for (slot, ty) in program.plan().values().iter().enumerate() {
        if slots.contains(&slot)
            && let Some(kind) = ty.scalar_kind()
        {
            add(slot, kind);
        }
    }
    for frame in &proof.frames {
        let prefix = proof.tagged.as_ref().and_then(|v| v.prefix.as_ref());
        let tag = prefix.and_then(|p| p.tag(frame.value));
        let bindings = if let (Some(prefix), Some(tag)) = (prefix, tag) {
            // These paths describe the compiler's untagged common-prefix
            // facade, not the physical enum schema. The existing source
            // proof already resolves every variant to exact scalar bindings.
            if tag >= proof.words {
                return BTreeSet::new();
            }
            let Some(slot) = shadow.checked_add(tag) else {
                return BTreeSet::new();
            };
            add(slot, Kind::U64);
            prefix
                .variants
                .iter()
                .filter(|p| p.value == frame.value)
                .flat_map(|p| p.scalars.iter().cloned())
                .collect::<Vec<_>>()
        } else {
            let Ok(bindings) = readonly_numeric::scalar_bindings(
                &program.metadata().buffer_frames,
                frame.value,
                &frame.scalar_paths,
            ) else {
                return BTreeSet::new();
            };
            bindings
        };
        for binding in bindings {
            if binding.word >= proof.words
                || (binding.kind == Kind::F64 && binding.word >= proof.scalar_words)
            {
                return BTreeSet::new();
            }
            let Some(slot) = shadow.checked_add(binding.word) else {
                return BTreeSet::new();
            };
            add(slot, binding.kind);
        }
    }
    for binding in proof
        .scalar_inputs
        .iter()
        .chain(&proof.scalar_outputs)
        .chain(&proof.scalar_captures)
        .chain(proof.cold_scalars.iter().flat_map(|(_, b)| b))
    {
        if binding.word >= proof.words
            || (binding.kind == Kind::F64 && binding.word >= proof.scalar_words)
        {
            return BTreeSet::new();
        }
        let Some(slot) = shadow.checked_add(binding.word) else {
            return BTreeSet::new();
        };
        add(slot, binding.kind);
    }
    kinds
        .into_iter()
        .filter_map(|(slot, kind)| {
            (kind == Some(Kind::F64) && slots.contains(&slot)).then_some(slot)
        })
        .collect()
}
