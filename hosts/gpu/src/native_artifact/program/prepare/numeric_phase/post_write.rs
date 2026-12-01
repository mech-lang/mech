//! An immutable, source-derived entry point after a one-time scalar matrix
//! write. This control proof grants no right to mutate a loan or skip a debit.
use super::{Forest, fixed_state::Source, flow::Flow};
use crate::native_artifact::program::prepare::{
    numeric_plan::Operation,
    readonly_numeric::{ArrayStorage, Proof},
};
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeProgramFacts, NativeScalarAggregates, NativeTailLoop,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct PostWrite {
    pub seed_tag: u32,
    pub recurring_tag: u32,
    pub tag_word: usize,
    pub first_constructor: usize,
    pub write_site: usize,
    pub array: usize,
    pub map_site: usize,
    pub elements: u64,
    pub extents: [u64; 2],
}

impl PostWrite {
    pub fn derive(
        facts: &NativeProgramFacts<'_>,
        frames: &NativeBufferFrames,
        aggregates: &NativeScalarAggregates,
        tail: &NativeTailLoop,
        proof: &Proof,
    ) -> Option<Self> {
        let phase = proof.phase.as_ref()?;
        if phase.checked_children || phase.loops.len() != 1 || !proof.map_banks.is_empty() {
            return None;
        }
        let forest = Forest::derive(facts.plan(), tail).ok()?;
        let root = forest.loops.first()?;
        let flow = Flow {
            plan: facts.plan(),
            facts,
            frames,
            aggregates,
            forest: &forest,
            loop_: root,
        };
        let source = Source {
            facts,
            frames,
            tail,
            iteration: root.iteration,
        };
        let seeds = source.constructors(tail.seed())?;
        let [seed] = seeds.as_slice() else {
            return None;
        };
        let seed_tag = seed.tag?;
        let next = source.constructors(tail.next())?;
        // An initial tag that can ever be reconstructed is not a one-time prefix.
        if next
            .iter()
            .any(|state| state.tag.is_none() || state.tag == Some(seed_tag))
        {
            return None;
        }
        let mut initial_next = next
            .iter()
            .filter(|state| flow.reaches(state.site, None, Some(seed_tag.into())));
        let first = initial_next.next()?;
        if initial_next.next().is_some()
            || !flow.reaches(root.latch, None, Some(seed_tag.into()))
            || flow.reaches(root.exit, None, Some(seed_tag.into()))
            || flow.reaches(
                root.latch,
                Some((first.site, usize::MAX)),
                Some(seed_tag.into()),
            )
        {
            return None;
        }
        let recurring_tag = first.tag?;
        let tagged = proof.tagged.as_deref()?;
        if tagged.carrier != tail.carrier().get() {
            return None;
        }
        let tag_word = tagged.prefix.as_deref()?.tag(tagged.carrier)?;
        if !next.iter().any(|state| {
            state.tag == Some(recurring_tag)
                && flow.reaches(state.site, None, Some(recurring_tag.into()))
        }) {
            return None;
        }
        // Every other tag must terminate without reaching another state.
        for tag in next
            .iter()
            .filter_map(|s| s.tag)
            .filter(|t| *t != recurring_tag)
        {
            if flow.reaches(root.latch, None, Some(tag.into()))
                || !flow.reaches(root.exit, None, Some(tag.into()))
            {
                return None;
            }
        }
        let mut writes = proof
            .actions
            .iter()
            .filter_map(|(site, action)| match action {
                Operation::Write { array, .. } => Some((*site, *array)),
                _ => None,
            });
        let (write_site, array) = writes.next()?;
        if writes.next().is_some()
            || !flow.reaches(write_site, None, Some(seed_tag.into()))
            || flow.reaches(
                first.site,
                Some((write_site, usize::MAX)),
                Some(seed_tag.into()),
            )
            || next
                .iter()
                .any(|state| flow.reaches(write_site, None, state.tag.map(u64::from)))
        {
            return None;
        }
        let target = proof.arrays.get(array)?;
        if !target.writable
            || target.appends
            || target.width != 8
            || !matches!(target.storage, ArrayStorage::TaggedCarrier {value,..} if value == tail.carrier().get())
            || proof
                .arrays
                .iter()
                .enumerate()
                .any(|(i, a)| i != array && !a.immutable_capture())
        {
            return None;
        }
        let mut maps = proof.actions.iter().filter_map(|(site, a)| match a {
            Operation::Map { replacement } => Some((*site, replacement)),
            _ => None,
        });
        let (map_site, map) = maps.next()?;
        if maps.next().is_some()
            || map.target != array
            || map.arrays.as_slice() != [array]
            || flow.reaches(map_site, None, Some(seed_tag.into()))
            || !flow.reaches(map_site, None, Some(recurring_tag.into()))
            || !proof.actions.iter().all(|(site, a)| {
                matches!(
                    a,
                    Operation::Frame
                        | Operation::ArrayCopy
                        | Operation::Fallback
                        | Operation::Read { .. }
                        | Operation::Reduce { .. }
                        | Operation::Map { .. }
                ) || (*site == write_site && matches!(a, Operation::Write { .. }))
            })
        {
            return None;
        }
        let [rows, columns] = map.source.extents;
        let elements = rows.checked_mul(columns)?;
        if elements == 0
            || elements != map.source.elements
            || map.source.count != elements
            || elements.checked_mul(8)? > 65_536
        {
            return None;
        }
        Some(Self {
            seed_tag,
            recurring_tag,
            tag_word,
            first_constructor: first.site,
            write_site,
            array,
            map_site,
            elements,
            extents: [rows, columns],
        })
    }
}
