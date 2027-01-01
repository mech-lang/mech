//! Field-sensitive ownership, independently of source-value initialization.
//!
//! A metadata/tag read needs its scalar words, not an allocation reference.
//! An array dereference always keeps the owner alive. Aggregate transport
//! propagates only owners required by the destination's actual future uses.
//! The concrete heap still checks final exclusivity before any mutation.
use super::{
    flow::Flow,
    guards::{Guards, State},
    layout::{ARRAY_OWNER, Layout, LayoutKind},
    recipes::Recipe,
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeCollectionSource as Source, NativeControlLoop as Loop,
    NativeIterationAction as Action, NativeProgramArtifactPlan as Plan,
    NativeScalarAggregateAction as Aggregate,
};
use std::{cell::RefCell, collections::BTreeMap};

#[path = "../owner_reads.rs"]
mod owner_reads;
mod projected_owners;
mod read_borrows;
mod transfers;
pub(super) use projected_owners::ProjectedOwners;

pub(super) struct BufferPlan {
    pub retire_before_change: Vec<Vec<usize>>,
    pub consuming: Vec<bool>,
    pub buffer_results: Vec<Option<(usize, usize, bool)>>,
}

pub(super) struct OwnerFlow {
    slots: Vec<usize>,
    ids: BTreeMap<usize, usize>,
    live_in: Vec<Vec<u64>>,
    guard_read_reachable: Vec<Vec<u64>>,
    definitions: Vec<Vec<usize>>,
    successors: Vec<Vec<usize>>,
    reads: Vec<Vec<usize>>,
    copies: Vec<Vec<(usize, usize)>>,
    post_uses: Vec<Vec<usize>>,
    alias_families: Vec<usize>,
    guard_search: RefCell<GuardSearch>,
}

#[derive(Default)]
struct GuardSearch {
    states: Vec<Option<State>>,
    pending: Vec<(usize, State)>,
    visited: Vec<usize>,
}

impl GuardSearch {
    fn clear(&mut self) {
        self.pending.clear();
        for site in self.visited.drain(..) {
            self.states[site] = None;
        }
    }
}

fn contains(words: &[u64], id: usize) -> bool {
    words[id / 64] & (1u64 << (id % 64)) != 0
}
fn insert(words: &mut [u64], id: usize) {
    words[id / 64] |= 1u64 << (id % 64);
}
impl OwnerFlow {
    /// Only for choosing where an SSA fact may be useful. A family
    /// does not prove that two views, or their contents, are equal.
    pub(super) fn owner_family(&self, slot: usize) -> usize {
        self.alias_families[self.ids[&slot]]
    }

    pub(super) fn copy_lanes(&self, site: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.copies[site]
            .iter()
            .map(|&(destination, source)| (self.slots[destination], self.slots[source]))
    }
    pub fn derive(
        plan: &Plan,
        layout: &Layout,
        flow: &Flow,
        recipes: &[Recipe],
    ) -> Result<Self, NativeCompileError> {
        let slots = layout
            .types
            .iter()
            .enumerate()
            .flat_map(|(value, ty)| {
                ty.owners
                    .iter()
                    .map(move |&lane| layout.slot(value as u32) + lane)
            })
            .collect::<Vec<_>>();
        let ids = slots
            .iter()
            .enumerate()
            .map(|(id, &slot)| (slot, id))
            .collect::<BTreeMap<_, _>>();
        let owners = |value: u32| {
            layout
                .ty(value)
                .owners
                .iter()
                .map(|&lane| ids[&(layout.slot(value) + lane)])
                .collect::<Vec<_>>()
        };
        let owner = |value: u32, lane: usize| {
            ids.get(&(layout.slot(value) + lane))
                .copied()
                .ok_or_else(|| backend("compact owner transfer does not refer to an owner field"))
        };
        let mut definitions = vec![vec![]; recipes.len()];
        let mut uses = vec![vec![]; recipes.len()];
        let mut post_uses = vec![vec![]; recipes.len()];
        let mut copies = vec![vec![]; recipes.len()];
        for (site, recipe) in recipes.iter().enumerate() {
            if !flow.reachable[site] {
                continue;
            }
            definitions[site] = flow.defs[site]
                .iter()
                .flat_map(|&value| owners(value))
                .collect();
            let mut copy =
                |source: u32, output: u32, offset: usize| -> Result<(), NativeCompileError> {
                    for &lane in &layout.ty(output).owners {
                        copies[site].push((owner(output, lane)?, owner(source, offset + lane)?));
                    }
                    Ok(())
                };
            if !flow.skip_action[site] {
                match recipe {
                    Recipe::FiniteMatrix { source, output } => {
                        // The payload is read even when the checked result is discarded.
                        uses[site].extend(owners(source.get()));
                        copy(source.get(), output.get(), 0)?;
                    }
                    Recipe::Aggregate(Aggregate::Copy { source, output }) => {
                        copy(source.get(), output.get(), 0)?
                    }
                    Recipe::Aggregate(Aggregate::Project {
                        source,
                        offset,
                        output,
                        ..
                    }) => copy(source.get(), output.get(), *offset)?,
                    Recipe::Aggregate(Aggregate::Pack { output, words }) => {
                        for &lane in &layout.ty(output.get()).owners {
                            let from = match words.get(lane) {
                                Some(Word::Field(source, field)) => {
                                    Some(owner(source.get(), *field)?)
                                }
                                Some(Word::Constant(0)) => None,
                                _ => {
                                    return Err(backend(
                                        "compact aggregate owner has no checked owner-word source",
                                    ));
                                }
                            };
                            if let Some(from) = from {
                                copies[site].push((owner(output.get(), lane)?, from));
                            }
                        }
                    }
                    Recipe::Read { source, .. } => uses[site].extend(owners(source.get())),
                    Recipe::Buffer { operands, .. } | Recipe::Numeric { operands, .. } => {
                        // Includes the helper's owner inspection and all source
                        // payloads, even when the resulting value is unused.
                        for value in operands {
                            uses[site].extend(owners(value.get()));
                        }
                    }
                    Recipe::None => match plan.blocks()[site].action() {
                        Action::RecursiveCall { operands, .. } => {
                            for operand in operands {
                                uses[site].extend(owners(operand.get()));
                            }
                        }
                        Action::Initialize { iteration } | Action::Latch { iteration } => {
                            if let Loop::Tail(tail) = &plan.iterations()[*iteration as usize] {
                                let source = if matches!(
                                    plan.blocks()[site].action(),
                                    Action::Initialize { .. }
                                ) {
                                    tail.seed()
                                } else {
                                    tail.next()
                                };
                                copy(source.get(), tail.carrier().get(), 0)?;
                            }
                            // Collection initialization reads length only; its
                            // selected element actions below hold the payload.
                        }
                        Action::CollectionElement { iteration } => {
                            let Loop::Collection(generator) =
                                &plan.iterations()[*iteration as usize]
                            else {
                                return Err(backend("compact owner element lacks collection"));
                            };
                            if generator.element().is_some() {
                                if let Source::Value(source) = generator.source() {
                                    uses[site].extend(owners(source.get()));
                                }
                            }
                        }
                        Action::CollectionPush { value, .. } => {
                            uses[site].extend(owners(value.get()))
                        }
                        _ => {}
                    },
                    Recipe::Aggregate(Aggregate::Observe { .. })
                    | Recipe::Length { .. }
                    | Recipe::StringEqual { .. }
                    | Recipe::F64Math { .. } => {}
                    Recipe::Pending(_) => {
                        return Err(backend(
                            "compact owner proof encountered an unresolved operation",
                        ));
                    }
                }
            }
            if flow.complete[site] {
                for &value in &flow.outputs {
                    post_uses[site].extend(owners(value));
                }
            }
        }
        let width = slots.len().div_ceil(64);
        let mut live_in = vec![vec![0u64; width]; recipes.len()];
        let mut parents = vec![vec![]; recipes.len()];
        for (site, edges) in flow.successors.iter().enumerate() {
            if flow.reachable[site] {
                for &next in edges {
                    parents[next].push(site);
                }
            }
        }
        let mut todo = (0..recipes.len())
            .filter(|&site| flow.reachable[site])
            .collect::<Vec<_>>();
        let mut queued = flow.reachable.clone();
        while let Some(site) = todo.pop() {
            queued[site] = false;
            let mut after = vec![0; width];
            for &next in &flow.successors[site] {
                for (out, &word) in after.iter_mut().zip(&live_in[next]) {
                    *out |= word;
                }
            }
            for &id in &post_uses[site] {
                insert(&mut after, id);
            }
            let mut before = after.clone();
            for &id in &definitions[site] {
                before[id / 64] &= !(1u64 << (id % 64));
            }
            for &id in &uses[site] {
                insert(&mut before, id);
            }
            for &(destination, source) in &copies[site] {
                if contains(&after, destination) {
                    insert(&mut before, source);
                }
            }
            if before != live_in[site] {
                live_in[site] = before;
                for &parent in &parents[site] {
                    if !queued[parent] {
                        queued[parent] = true;
                        todo.push(parent);
                    }
                }
            }
        }
        // A conservative candidate filter derived from the existing copy
        // edges. Checked buffer results may return their input unchanged.
        // Connectivity never grants mutation or retirement permission.
        let mut alias_families = (0..slots.len()).collect::<Vec<_>>();
        fn root(parents: &[usize], mut at: usize) -> usize {
            while parents[at] != at {
                at = parents[at];
            }
            at
        }
        let mut join = |left: usize, right: usize| {
            let left = root(&alias_families, left);
            let right = root(&alias_families, right);
            if left != right {
                alias_families[left] = right;
            }
        };
        for &(destination, source) in copies.iter().flatten() {
            join(destination, source);
        }
        for recipe in recipes {
            if let Recipe::Buffer {
                operands, output, ..
            } = recipe
            {
                if let Some(source) = operands.first() {
                    let destination = owners(output.get());
                    let source = owners(source.get());
                    if let ([destination], [source]) = (destination.as_slice(), source.as_slice()) {
                        join(*destination, *source);
                    }
                }
            }
        }
        let alias_families = (0..slots.len())
            .map(|id| root(&alias_families, id))
            .collect();
        let reads = uses
            .iter()
            .zip(&copies)
            .map(|(used, copied)| {
                let mut all = used.clone();
                all.extend(copied.iter().map(|&(_, source)| source));
                all.sort_unstable();
                all.dedup();
                all
            })
            .collect::<Vec<_>>();
        let guard_read_reachable =
            owner_reads::derive(&flow.successors, &definitions, &reads, &post_uses, width);
        Ok(Self {
            slots,
            ids,
            live_in,
            guard_read_reachable,
            definitions,
            successors: flow.successors.clone(),
            reads,
            copies,
            post_uses,
            alias_families,
            guard_search: RefCell::default(),
        })
    }
    /// Retire only other homes that are dead on every continuation allowed
    /// by the current must-facts. Current reads, outputs and overwritten homes
    /// remain held. The actual buffer operation still checks exclusivity.
    fn retire_before_indexed_change(
        &self,
        flow: &Flow,
        guards: &Guards,
        site: usize,
        source_slot: usize,
    ) -> Vec<usize> {
        let family = self.alias_families[self.ids[&source_slot]];
        self.slots_in(&self.live_in[site])
            .into_iter()
            .filter(|slot| {
                let id = self.ids[slot];
                self.alias_families[id] == family
                    && !self.reads[site].contains(&id)
                    && !self.definitions[site].contains(&id)
                    && !self.post_uses[site].contains(&id)
                    && self.last_use_with_guards(flow, guards, site, *slot)
            })
            .collect()
    }
    /// Known copy/buffer connectivity is a conservative reason to decline an
    /// optimization. Absence of an edge never grants exclusive access.
    pub(super) fn connected_owners(&self, first: usize, second: usize) -> bool {
        match (self.ids.get(&first), self.ids.get(&second)) {
            (Some(&first), Some(&second)) => self.alias_families[first] == self.alias_families[second],
            _ => true,
        }
    }
    pub(super) fn family_dead_at(&self, slot: usize, site: usize) -> bool {
        let Some(&id) = self.ids.get(&slot) else {
            return false;
        };
        let family = self.alias_families[id];
        self.alias_families
            .iter()
            .enumerate()
            .all(|(i, &alias)| alias != family || !contains(&self.live_in[site], i))
    }
    pub fn live_at_entry(&self, site: usize, slot: usize) -> bool {
        contains(&self.live_in[site], self.ids[&slot])
    }
    pub fn live_after(&self, site: usize, slot: usize) -> bool {
        let id = self.ids[&slot];
        self.successors[site]
            .iter()
            .any(|&next| contains(&self.live_in[next], id))
    }
    fn last_use(&self, flow: &Flow, guards: &Guards, site: usize, slot: usize) -> bool {
        !self.live_after(site, slot) || self.last_use_with_guards(flow, guards, site, slot)
    }

    /// Plan each buffer once. A dead source may be consumed, but finishing
    /// the reference additionally needs a compatible result and a held lane.
    pub fn plan_buffers(
        &self,
        layout: &Layout,
        flow: &Flow,
        guards: &Guards,
        actions: &[Recipe],
    ) -> BufferPlan {
        use mech_engine::native_artifact::NativeCollectionPrimitive::MatrixIndexedReplace;
        let mut plan = BufferPlan {
            retire_before_change: vec![Vec::new(); actions.len()],
            consuming: vec![false; actions.len()],
            buffer_results: vec![None; actions.len()],
        };
        for (site, action) in actions.iter().enumerate() {
            let Recipe::Buffer { operation, operands, output, .. } = action else { continue };
            let Some(source) = operands.first() else { continue };
            let from = layout.slot(source.get()) + ARRAY_OWNER;
            if matches!(operation, MatrixIndexedReplace) {
                plan.retire_before_change[site] =
                    self.retire_before_indexed_change(flow, guards, site, from);
            }
            let input = layout.ty(source.get());
            let consuming = input.owners.contains(&ARRAY_OWNER)
                && self.last_use(flow, guards, site, from);
            plan.consuming[site] = consuming;
            if matches!(
                (&input.kind, &layout.ty(output.get()).kind),
                (LayoutKind::Array { .. }, LayoutKind::Array { .. })
                    | (LayoutKind::SortedMap { .. }, LayoutKind::SortedMap { .. })
            ) {
                plan.buffer_results[site] = Some((
                    from,
                    layout.slot(output.get()) + ARRAY_OWNER,
                    consuming && self.can_finish_consumed_source(site, from),
                ));
            }
        }
        plan
    }

    /// A pure copy may transport scalar metadata without another held array
    /// reference. This is the SAME owner-field liveness used for retirement.
    /// Same-site output ports remain observable uses. Fresh allocations and
    /// buffer operations are deliberately not candidates here.
    pub fn unused_copy_owner(&self, site: usize, slot: usize) -> bool {
        let id = self.ids[&slot];
        self.copies[site]
            .iter()
            .any(|&(destination, _)| destination == id)
            && !self.post_uses[site].contains(&id)
            && !self.live_after(site, slot)
    }
    /// Check the held-reference conditions after the caller has proved that
    /// this operation consumes the source. The heap still checks exclusivity.
    pub fn can_finish_consumed_source(&self, site: usize, slot: usize) -> bool {
        let id = self.ids[&slot];
        contains(&self.live_in[site], id)
            && !self.definitions[site].contains(&id)
            && !self.post_uses[site].contains(&id)
    }
    /// Exclude only branches contradicted by facts that MUST hold at this
    /// operation. Any intervening predicate redefinition declines the proof.
    /// A new definition of this owner ends the old visit before its terminator.
    /// This grants a candidate only; the heap's current exclusivity gate stays.
    fn last_use_with_guards(
        &self,
        flow: &Flow,
        guards: &Guards,
        frontier: usize,
        slot: usize,
    ) -> bool {
        let id = self.ids[&slot];
        let known = guards.known(frontier);
        if known.is_empty() || self.post_uses[frontier].contains(&id) {
            return false;
        }
        let mut search = self.guard_search.borrow_mut();
        search.states.resize_with(flow.reachable.len(), || None);
        let result = self.trace_last_use(flow, guards, frontier, id, &mut search);
        // Clear every saved fact even if a read ended the search early.
        // The next query can have a different frontier or owner.
        search.clear();
        result
    }

    fn trace_last_use(
        &self,
        flow: &Flow,
        guards: &Guards,
        frontier: usize,
        id: usize,
        search: &mut GuardSearch,
    ) -> bool {
        let mut after = guards.known(frontier).clone();
        guards.advance(flow, frontier, &mut after);
        search.pending.extend(
            guards
                .successors(flow, frontier, &after)
                .into_iter()
                .map(|next| (next, guards.edge(frontier, next, &after))),
        );
        while let Some((site, state)) = search.pending.pop() {
            // No syntactic continuation reads this old owner before a fresh
            // definition. Guarded edges are a subset of that graph, so this
            // subtree cannot affect the answer or any relevant join state.
            if !contains(&self.guard_read_reachable[site], id) {
                continue;
            }
            if let Some(existing) = &mut search.states[site] {
                if !existing.merge(&state) {
                    continue;
                }
            } else {
                search.visited.push(site);
                search.states[site] = Some(state);
            }
            if self.reads[site].contains(&id) || self.post_uses[site].contains(&id) {
                return false;
            }
            if self.definitions[site].contains(&id) {
                continue;
            }
            let mut after = search.states[site].as_ref().unwrap().clone();
            guards.advance(flow, site, &mut after);
            search.pending.extend(
                guards
                    .successors(flow, site, &after)
                    .into_iter()
                    .map(|next| (next, guards.edge(site, next, &after))),
            );
        }
        true
    }
    fn slots_in(&self, words: &[u64]) -> Vec<usize> {
        let mut slots = vec![];
        for (word, &bits) in words.iter().enumerate() {
            let mut remaining = bits;
            while remaining != 0 {
                let bit = remaining.trailing_zeros() as usize;
                slots.push(self.slots[word * 64 + bit]);
                remaining &= remaining - 1;
            }
        }
        slots
    }
    pub fn retire_after(&self, site: usize) -> Vec<usize> {
        let mut held = self.live_in[site].clone();
        for &id in &self.definitions[site] {
            insert(&mut held, id);
        }
        for &next in &self.successors[site] {
            for (word, &live) in held.iter_mut().zip(&self.live_in[next]) {
                *word &= !live;
            }
        }
        self.slots_in(&held)
    }
    pub fn retire_bypass(&self, entry: usize, exit: usize, outputs: &[usize]) -> Vec<usize> {
        let mut held = self.live_in[entry].clone();
        for slot in outputs {
            insert(&mut held, self.ids[slot]);
        }
        for (word, &live) in held.iter_mut().zip(&self.live_in[exit]) {
            *word &= !live;
        }
        self.slots_in(&held)
    }
    pub fn retire_on_edge(&self, site: usize, next: usize) -> Vec<usize> {
        let mut held = vec![0; self.live_in[next].len()];
        for &successor in &self.successors[site] {
            for (word, &live) in held.iter_mut().zip(&self.live_in[successor]) {
                *word |= live;
            }
        }
        for (word, &live) in held.iter_mut().zip(&self.live_in[next]) {
            *word &= !live;
        }
        self.slots_in(&held)
    }
}
