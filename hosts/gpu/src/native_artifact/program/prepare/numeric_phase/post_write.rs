//! An immutable, source-derived entry point after a one-time scalar matrix
//! write. This control proof grants no right to mutate a loan or skip a debit.
use super::{Forest, fixed_state::Source, flow::Flow};
use crate::native_artifact::program::prepare::{
    numeric_plan::Operation,
    readonly_numeric::{ArrayStorage, Proof},
};
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeIterationAction as Action, NativeMatchAction as Scalar,
    NativeProgramFacts, NativeScalarAggregates, NativeScalarOp, NativeTailLoop,
};
use std::collections::{BTreeMap, BTreeSet};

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

/// Facts after the compact caller admits the post-write tag and both spans.
pub(in crate::native_artifact) struct Continuation {
    pub prefix_site: usize,
    pub max_terms: u64,
    pub successors: BTreeMap<usize, u32>,
    pub bounded_reads: BTreeSet<usize>,
    pub bounded_increments: BTreeSet<usize>,
    pub map_bounded: bool,
    pub carries_prefix: bool,
}

impl PostWrite {
    pub fn continuation(
        self,
        facts: &NativeProgramFacts<'_>,
        frames: &NativeBufferFrames,
        aggregates: &NativeScalarAggregates,
        tail: &NativeTailLoop,
        proof: &Proof,
        prefix_site: usize,
        cutoff: u32,
        capture: usize,
        capture_cells: u64,
        max_terms: u64,
        map_cutoff: u32,
    ) -> Option<Continuation> {
        let plan = facts.plan();
        let forest = Forest::derive(plan, tail).ok()?;
        let root = forest.loops.first()?;
        let [definition] = facts.definition_sites(cutoff).ok()? else {
            return None;
        };
        if plan.blocks()[definition.site()? as usize].iteration() != Some(root.iteration) {
            return None;
        }
        let source = Source {
            facts,
            frames,
            tail,
            iteration: root.iteration,
        };
        let flow = Flow {
            plan,
            facts,
            frames,
            aggregates,
            forest: &forest,
            loop_: root,
        };
        let next = source.constructors(source.tail.next())?;
        let tags = next
            .iter()
            .map(|next| next.tag.map(u64::from))
            .collect::<Option<BTreeSet<_>>>()?;
        // The entry tag is checked by the caller. Every later tag comes
        // from one of these source constructors at a latch.
        if !tags.contains(&u64::from(self.recurring_tag)) {
            return None;
        }
        let max_terms = max_terms
            .min(self.elements.checked_sub(1)?)
            .min(capture_cells.checked_sub(1)?);
        if max_terms == 0 {
            return None;
        }
        let mut result = Continuation {
            prefix_site,
            max_terms,
            successors: BTreeMap::new(),
            bounded_reads: BTreeSet::new(),
            bounded_increments: BTreeSet::new(),
            map_bounded: false,
            carries_prefix: false,
        };
        for &site in &proof.sites {
            let reaching: Vec<_> = tags
                .iter()
                .copied()
                .filter(|&tag| flow.reaches(site, None, Some(tag)))
                .collect();
            let Some(&first) = reaching.first() else {
                continue;
            };
            if let Some(next) = flow.known_successor(site, Some(first), None)
                && reaching
                    .iter()
                    .skip(1)
                    .all(|&tag| flow.known_successor(site, Some(tag), None) == Some(next))
            {
                result.successors.insert(site, next);
            }
            // Each use consumes the very same bound word. This proof only
            // crosses source edges after the prefix's successful admission.
            if reaching
                .iter()
                .any(|&tag| flow.reaches(site, Some((prefix_site, usize::MAX)), Some(tag)))
            {
                continue;
            }
            if site == self.map_site && cutoff == map_cutoff {
                result.map_bounded = true;
            }
            if matches!(proof.action(site), Some(Operation::Read { array, index, .. })
                        if *array == capture && *index == cutoff)
            {
                result.bounded_reads.insert(site);
            }
            if let Action::Scalar(Scalar::Primitive {
                op: NativeScalarOp::U64Add,
                operands,
                ..
            }) = plan.blocks()[site].action()
                && let [left, right] = operands.as_ref()
                && ((left.get() == cutoff && source.constant(*right) == Some(1))
                    || (right.get() == cutoff && source.constant(*left) == Some(1)))
            {
                result.bounded_increments.insert(site);
            }
        }
        if result.map_bounded {
            // A terminal constructor may reach the latch without an update.
            // The proof applies only to constructors that can run another dot.
            let tag = Some(self.recurring_tag);
            let recurring = tag.map(u64::from);
            let binds = super::words::Words {
                plan,
                facts,
                frames,
                aggregates,
                tail,
                iteration: root.iteration,
            };
            if let Some(field) = binds.framed_carrier(cutoff, tag) {
                let mut updates = next
                    .iter()
                    .filter(|state| state.tag == tag && flow.reaches(state.site, None, recurring))
                    .peekable();
                let current = |value: mech_engine::native_artifact::NativeMatchValue| {
                    value.get() == cutoff || binds.framed_carrier(value.get(), tag) == Some(field)
                };
                result.carries_prefix = updates.peek().is_some()
                    && updates.all(|state| {
                        !flow.reaches(state.site, Some((self.map_site, usize::MAX)), recurring)
                            && source
                                .field(state.payload, field)
                                .and_then(|value| source.primitive(value))
                                .is_some_and(|(op, args)| {
                                    matches!(
                                        op,
                                        NativeScalarOp::U64Add | NativeScalarOp::U64WrappingAdd
                                    ) && matches!(args.as_slice(), [a, b] if
                                        (current(*a) && source.constant(*b) == Some(1)) ||
                                        (current(*b) && source.constant(*a) == Some(1)))
                                })
                    });
            }
        }
        (result.map_bounded
            || !result.bounded_reads.is_empty()
            || !result.bounded_increments.is_empty())
        .then_some(result)
    }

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
