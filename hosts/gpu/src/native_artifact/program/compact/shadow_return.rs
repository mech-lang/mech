//! Direct result publication for a copy-only continuation of fresh private banks.
use super::{
    InstBuilder, MemFlags, NativeCompileError, Output, Phase, Value, offset, shadow_phase, types,
};
use crate::native_artifact::program::compact::{
    flow::Flow,
    layout::{ARRAY_OWNER, ARRAY_WORDS, Layout},
    recipes::Recipe,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue, NativeProgramArtifactPlan as Plan,
    NativeScalarAggregateAction as Aggregate,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Source {
    Packet(usize),
    Staged(usize),
    Constant(u64),
}

pub(in crate::native_artifact::program::compact) struct ShadowReturn {
    banks: Vec<usize>,
}

impl ShadowReturn {
    pub(in crate::native_artifact::program::compact) fn derive(
        phase: &Phase,
        plan: &Plan,
        flow: &Flow,
        recipes: &[Recipe],
        layout: &Layout,
    ) -> Option<Self> {
        let private = phase.private.as_ref()?;
        let shadow = private.shadow.as_ref()?;
        let [exit] = private.handoffs.as_slice() else {
            return None;
        };
        if phase.observe {
            return None;
        }
        let banks = if let Some(result) = shadow.direct_result {
            let bank = shadow
                .banks
                .iter()
                .find(|bank| bank.array == result && bank.local_offset.is_none())?;
            BTreeSet::from([phase.arrays[bank.array].0])
        } else {
            let mut external = shadow
                .banks
                .iter()
                .filter(|bank| bank.local_offset.is_none())
                .map(|bank| phase.arrays[bank.array].0);
            let [Some(first), Some(second), Some(third), None] =
                std::array::from_fn(|_| external.next())
            else {
                return None;
            };
            // The existing group reservation creates three distinct owners.
            let banks = BTreeSet::from([first, second, third]);
            if banks.len() != 3 {
                return None;
            }
            banks
        };
        let staged: BTreeSet<_> = banks
            .iter()
            .flat_map(|&base| base..base + ARRAY_WORDS)
            .collect();
        let mut available: BTreeMap<_, _> = exit
            .outputs
            .iter()
            .filter_map(|(to, from)| match from {
                Output::Word(from) if staged.contains(from) => Some((*to, Source::Staged(*from))),
                _ => None,
            })
            .collect();
        let mut site = exit.site;
        let mut visited = BTreeSet::new();
        loop {
            if !visited.insert(site) {
                return None;
            }
            let block = plan.blocks().get(site)?;
            let recipe = recipes.get(site)?;
            if !copy_recipe(recipe, layout, &mut available)?
                && !matches!(block.action(), Action::Scalar(Scalar::None))
            {
                return None;
            }
            match block.terminator() {
                Term::Scalar(Branch::Complete) if flow.complete[site] => break,
                Term::Scalar(Branch::Jump(next)) => site = next as usize,
                _ => return None,
            }
        }
        let mut result = Vec::new();
        let mut owners = Vec::new();
        for &value in &flow.outputs {
            let ty = layout.ty(value);
            owners.extend(ty.owners.iter().map(|&lane| result.len() + lane));
            for at in layout.slot(value)..layout.slot(value) + ty.words {
                let Some(Source::Staged(word)) = available.get(&at) else {
                    return None;
                };
                result.push(*word);
            }
        }
        if result.len() != banks.len() * ARRAY_WORDS
            || !owners.into_iter().eq((0..result.len())
                .step_by(ARRAY_WORDS)
                .map(|base| base + ARRAY_OWNER))
        {
            return None;
        }
        let mut ordered = Vec::new();
        for view in result.chunks_exact(ARRAY_WORDS) {
            let base = view[0];
            if !view.iter().copied().eq(base..base + ARRAY_WORDS) {
                return None;
            }
            ordered.push(base);
        }
        (ordered.iter().copied().collect::<BTreeSet<_>>() == banks)
            .then_some(Self { banks: ordered })
    }

    pub(super) fn banks(&self) -> &[usize] {
        &self.banks
    }

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        staged: &shadow_phase::Staged,
        output: Value,
    ) -> Result<(), NativeCompileError> {
        let one = b.ins().iconst(types::I64, 1);
        for (index, &base) in self.banks.iter().enumerate() {
            let owner = staged.result_word(base + ARRAY_OWNER);
            // The invocation exports exactly one view of this fresh owner.
            b.ins().store(MemFlags::new(), one, owner, 0);
            for i in 0..ARRAY_WORDS {
                let value = staged.result_word(base + i);
                b.ins().store(
                    MemFlags::new(),
                    value,
                    output,
                    offset(index * ARRAY_WORDS + i)?,
                );
            }
        }
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[zero, zero]);
        Ok(())
    }
}

// Follow the same compact aggregate recipes on either side of a staged phase.
// Unknown lanes are erased when a later copy replaces their current value.
pub(super) fn copy_recipe(
    recipe: &Recipe,
    layout: &Layout,
    available: &mut BTreeMap<usize, Source>,
) -> Option<bool> {
    match recipe {
        Recipe::Aggregate(Aggregate::Copy { source, output }) => {
            copy_words(layout, available, *source, 0, *output);
        }
        Recipe::Aggregate(Aggregate::Project {
            source,
            offset,
            guards,
            output,
        }) => {
            let base = layout.slot(source.get());
            if guards.iter().any(|&(word, ordinal)| {
                available.get(&(base + word)) != Some(&Source::Constant(u64::from(ordinal)))
            }) {
                return None;
            }
            copy_words(layout, available, *source, *offset, *output);
        }
        Recipe::Aggregate(Aggregate::Pack { output, words }) => {
            let lanes = words
                .iter()
                .map(|&word| match word {
                    Word::Scalar(value) => available.get(&layout.slot(value.get())).copied(),
                    Word::Field(value, index) => {
                        available.get(&(layout.slot(value.get()) + index)).copied()
                    }
                    Word::Constant(raw) => Some(Source::Constant(raw)),
                })
                .collect();
            replace_words(available, layout.slot(output.get()), lanes);
        }
        _ => return Some(false),
    }
    Some(true)
}

pub(super) fn copy_words(
    layout: &Layout,
    available: &mut BTreeMap<usize, Source>,
    source: NativeMatchValue,
    offset: usize,
    output: NativeMatchValue,
) {
    let base = layout.slot(source.get()) + offset;
    let count = layout.ty(output.get()).words;
    let lanes = (base..base + count)
        .map(|word| available.get(&word).copied())
        .collect();
    replace_words(available, layout.slot(output.get()), lanes);
}

fn replace_words(
    available: &mut BTreeMap<usize, Source>,
    destination: usize,
    lanes: Vec<Option<Source>>,
) {
    for (word, source) in (destination..).zip(lanes) {
        if let Some(source) = source {
            available.insert(word, source);
        } else {
            available.remove(&word);
        }
    }
}
