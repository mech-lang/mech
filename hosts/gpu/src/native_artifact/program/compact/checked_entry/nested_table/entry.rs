//! Compose fixed byte-table activations with a single owned publication.
use super::*;
use crate::native_artifact::program::compact::checked_entry::provenance::{
    FixedCopy, FixedCycle, LoopSites,
};

const UNBOUNDED: &str = "checked byte-table entry has a reachable cycle without a visit bound";
const UNOWNED: &str =
    "checked byte-table entry requires an owned append to a separate borrowed prefix";

pub(in crate::native_artifact::program::compact::checked_entry) struct FixedEntry {
    pub(super) input: Value,
    pub(super) prefix: Value,
    pub(super) result: Value,
    pub(in crate::native_artifact::program::compact::checked_entry) append: u32,
    pub(in crate::native_artifact::program::compact::checked_entry) sites: LoopSites,
    initialized_rows: BTreeMap<u32, u64>,
    sampler_reductions: BTreeMap<u32, u32>,
}

impl FixedEntry {
    pub(super) fn derive(facts: &Facts<'_>, proofs: &Planning) -> Result<Self, Missing> {
        let Planning {
            decisions, reductions, repeat_scans, tallies, phases, phase_gathers, phase_sorts,
            huffman_trees, huffman_lengths, huffman_widths, huffman_starts, huffman_canonical,
            header_runs, ..
        } = proofs;
        let plan = facts.plan();
        let shape = Shape::new(facts, None);
        let samplers: BTreeMap<_, _> = decisions
            .iter()
            .filter_map(|(&id, decision)| match decision {
                Decision::Certified(proof) => Some((id, proof)),
                Decision::Refused(_) => None,
            })
            .collect();
        let repeat_scans: BTreeMap<_, _> = repeat_scans
            .iter()
            .filter_map(|(&id, result)| result.as_ref().ok().map(|scan| (id, scan)))
            .collect();
        let tallies: BTreeMap<_, _> = tallies.iter()
            .filter_map(|(&id, result)| result.as_ref().ok().map(|tally| (id, tally)))
            .collect();
        let phases: BTreeMap<_, _> = phases.iter()
            .filter_map(|(&id, result)| Some((id, result.as_ref().ok()?))).collect();
        let phase_gathers: BTreeMap<_, _> = phase_gathers.iter()
            .filter_map(|(&id, result)| Some((id, result.as_ref().ok()?))).collect();
        let huffman_trees: BTreeMap<_, _> = huffman_trees.iter()
            .filter_map(|(&id, result)| Some((id, result.as_ref().ok()?))).collect();
        let header_runs: BTreeMap<_, _> = header_runs.iter()
            .filter_map(|(&id, result)| Some((id, result.as_ref().ok()?))).collect();
        let header_initializers: BTreeMap<_, _> = header_runs.values()
            .flat_map(|proof| proof.initializers.iter().map(move |row| (row.cursor, (row, &proof.visits))))
            .collect();
        let phase_rows: BTreeMap<_, _> = phases.values()
            .flat_map(|proof| &proof.rows).map(|row| (row.initializer.cursor, row)).collect();
        let count_builders: BTreeMap<_, _> = huffman_lengths.values()
            .map(|proof| (proof.initializer.cursor, proof)).collect();
        let width_symbols: BTreeMap<_, _> = huffman_widths.values()
            .map(|proof| (proof.symbols.tail, &proof.symbols)).collect();
        let initializers: BTreeMap<_, _> = samplers
            .values()
            .map(|proof| (&proof.initializer, 1))
            .chain(repeat_scans.values().map(|proof| (&proof.scan.initializer, 4)))
            .chain(tallies.values().map(|proof| (&proof.initializer, 4)))
            .chain(phase_rows.values().map(|row| (&row.initializer, 4)))
            .chain(count_builders.values().map(|proof| (&proof.initializer, 8)))
            .chain(huffman_starts.values().map(|proof| (&proof.initializer, 4)))
            .chain(header_initializers.values().map(|(row, _)| (*row, 4)))
            .map(|(initializer, width)| (initializer.cursor, (initializer, width)))
            .collect();
        let mut window_bounds = BTreeMap::new();
        for scan in repeat_scans.values() {
            let visits = window_bounds.entry(scan.parent).or_insert(0_u64);
            *visits = (*visits).max(scan.maximum_windows);
        }
        let mut cycles = BTreeMap::new();
        let mut sampler_reductions = BTreeMap::new();
        for (id, cycle) in plan.iterations().iter().enumerate() {
            let id = id as u32;
            let cycle = cycle.as_ref();
            if facts.is_reachable(cycle.header()) != Ok(true) {
                continue;
            }
            let member = member_scopes::derive(proofs, id);
            let visits = if let Some((initializer, _)) = initializers.get(&id) {
                initializer
                    .visits
                    .checked_add(1)
                    .ok_or((cycle.header(), UNBOUNDED))?
            } else if let Some(proof) = samplers.get(&id) {
                proof.work.total_visits
            } else if let Some(Ok(proof)) = reductions.get(&id) {
                let sampler = proof.sampled_from().ok_or((
                    proof.header,
                    "checked byte-table reduction must read the updated private row",
                ))?;
                sampler_reductions.insert(id, sampler);
                proof.visits()
            } else if let Some(proof) = repeat_scans.get(&id) {
                proof.scan.active_visits
                    .checked_add(proof.scan.terminal_visits)
                    .ok_or((cycle.header(), UNBOUNDED))?
            } else if let Some(tally) = tallies.get(&id) {
                tally.visits
            } else if let Some(member) = &member {
                member.maximum
            } else if let Some(&visits) = window_bounds.get(&id) {
                visits
            } else {
                return Err((cycle.header(), UNBOUNDED));
            };
            cycles.insert(
                id,
                FixedCycle {
                    header: cycle.header() as usize,
                    latch: cycle.latch() as usize,
                    parent: cycle.parent(),
                    visits,
                    aggregate_parent: member.as_ref().and_then(|member| member.aggregate_parent),
                    phase_visits: member.and_then(|member| member.phase_visits),
                },
            );
        }
        let [first, second] = plan.inputs() else {
            return Err((plan.entry(), UNOWNED));
        };
        if ![first, second].iter().all(|port| admission::bytes(port.ty().definition().body())) {
            return Err((plan.entry(), UNOWNED));
        }
        let expected_input = samplers
            .values()
            .next()
            .map(|sampler| sampler.input)
            .or_else(|| repeat_scans.values().next().map(|scan| scan.input))
            .or_else(|| tallies.values().next().map(|tally| tally.input));
        for (&id, sampler) in &samplers {
            if Some(sampler.input) != expected_input
                || sampler.downstream.public_output
                || !sampler_reductions.values().any(|&source| source == id)
            {
                return Err((
                    sampler.exit,
                    "checked byte-table result must stay private through its reduction",
                ));
            }
        }

        let mut copies = BTreeMap::new();
        let mut builders = BTreeSet::new();
        let mut opened_rows = BTreeSet::new();
        let mut initialized_rows = BTreeMap::new();
        for &(initializer, width) in initializers.values() {
            builders.extend([initializer.begin, initializer.push, initializer.finish]);
            opened_rows.extend(initializer.open_row);
            initialized_rows.insert(initializer.collection, initializer.yields);
            let bytes = initializer
                .yields
                .checked_mul(width)
                .ok_or((initializer.push, UNBOUNDED))?;
            copies.insert(initializer.push, FixedCopy::row(bytes, width));
        }
        for sampler in samplers.values() {
            copies.insert(
                sampler.write,
                FixedCopy::row(sampler.work.maximum_copy_bytes_per_write, 1),
            );
        }
        for proof in repeat_scans.values() {
            if Some(proof.input) != expected_input {
                return Err((proof.header, UNOWNED));
            }
            copies.insert(
                proof.scan.history_write,
                FixedCopy::row(proof.scan.history_copy_bytes, 4),
            );
        }
        for tally in tallies.values() {
            if Some(tally.input) != expected_input {
                return Err((tally.header, UNOWNED));
            }
            copies.insert(tally.write, FixedCopy::row(tally.initializer.maximum_copy_bytes_per_push, 4));
        }
        for gather in phase_gathers.values() {
            opened_rows.extend(gather.open_row);
            copies.insert(gather.write, FixedCopy::row(gather.copy_bytes, 4));
        }
        for (write, bytes) in phase_sorts.values().filter_map(|sort| sort.replacement) {
            copies.insert(write, FixedCopy::row(bytes, 4));
        }
        for tree in huffman_trees.values() {
            for &site in &tree.writes {
                copies.insert(site, FixedCopy::row(tree.copy_bytes, 4));
            }
        }
        for proof in huffman_lengths.values() {
            for &(site, bytes, width) in &proof.writes {
                copies.insert(site, FixedCopy::row(bytes, width));
            }
        }
        opened_rows.extend(huffman_widths.values().filter_map(|proof| proof.open_row));
        for symbols in width_symbols.values() {
            copies.insert(symbols.write, FixedCopy::row(symbols.copy_bytes, 4));
        }
        for starts in huffman_starts.values() {
            copies.insert(starts.write, FixedCopy::row(starts.initializer.maximum_copy_bytes_per_push, 4));
        }
        for canonical in huffman_canonical.values() {
            for &(site, bytes) in &canonical.writes {
                copies.insert(site, FixedCopy::row(bytes, 4));
            }
        }
        for proof in header_runs.values() {
            opened_rows.extend(proof.codes.degenerate_view);
            for (&write, initializer) in proof.writes.iter().zip(&proof.initializers) {
                copies.insert(write, FixedCopy::row(initializer.maximum_copy_bytes_per_push, 4));
            }
            for &write in &proof.codes.degenerate_writes {
                copies.insert(write, FixedCopy::row(proof.codes.prefix_copy_bytes, 4));
            }
            copies.insert(proof.codes.append, FixedCopy {
                bytes: proof.codes.prefix_copy_bytes,
                width: 4,
                span_bytes: Some(proof.codes.suffix_copy_bytes),
            });
        }
        let mut append = None;
        let mut returns = Vec::new();
        for (site, block) in plan.blocks().iter().enumerate() {
            let site = site as u32;
            if facts.is_reachable(site) != Ok(true) {
                continue;
            }
            match block.action() {
                Action::Scalar(_) | Action::Structural { .. } => {}
                Action::Initialize { iteration }
                | Action::Latch { iteration }
                | Action::PrepareU64Range { iteration }
                | Action::CollectionElement { iteration }
                    if cycles.contains_key(iteration) => {}
                Action::CollectionBegin { .. }
                | Action::CollectionPush { .. }
                | Action::CollectionFinish { .. }
                    if builders.contains(&site) => {}
                Action::LibraryCall {
                    template,
                    operands,
                    output,
                } => match template.primitive() {
                    Primitive::CompositePack(_)
                    | Primitive::SequenceLength
                    | Primitive::MatrixScalarAccess => {}
                    Primitive::MatrixConversion if opened_rows.contains(&site) => {}
                    Primitive::MatrixIndexedReplace if copies.contains_key(&site) => {}
                    Primitive::SequenceAppendSublist
                        if copies.get(&site).is_some_and(|copy| copy.span_bytes.is_some()) => {}
                    Primitive::SequenceAppend
                        if block.iteration().is_none() && append.is_none() =>
                    {
                        let [row, marker] = **operands else {
                            return Err((site, UNOWNED));
                        };
                        let prefix = shape.borrowed_row(row, site).ok_or((site, UNOWNED))?;
                        let input = match prefix {
                            value if value == first.value() => second.value(),
                            value if value == second.value() => first.value(),
                            _ => return Err((site, UNOWNED)),
                        };
                        if expected_input.is_some_and(|expected| expected != input)
                            || shape.kind(marker) != Some(Kind::U8)
                            || !admission::bytes(
                                plan.values()[output.get() as usize].definition().body(),
                            )
                        {
                            return Err((site, UNOWNED));
                        }
                        append = Some((site, *output, input, prefix));
                    }
                    _ => {
                        return Err((
                            site,
                            "checked byte-table entry has an unproved buffer operation",
                        ));
                    }
                },
                _ => return Err((site, "checked byte-table entry has an unproved action")),
            }
            if block.terminator() == Term::Scalar(Branch::Complete) {
                returns.push(site);
            }
        }
        let (append, result, input, prefix) = append.ok_or((plan.entry(), UNOWNED))?;
        for finish in returns {
            let (owner, before) =
                shape.identity_before(plan.outputs()[0].value(), finish, Some(result));
            if owner != result || !shape.current_precedes(&[append], before, None) {
                return Err((finish, UNOWNED));
            }
        }
        let sites =
            LoopSites::fixed(cycles, copies, append, plan.blocks().len()).map_err(|_| {
                (
                    append,
                    "checked byte-table provenance exceeds its representation",
                )
            })?;
        Ok(Self {
            input,
            prefix,
            result,
            append,
            sites,
            initialized_rows,
            sampler_reductions,
        })
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn report(
        &self,
    ) -> serde_json::Value {
        serde_json::json!({
            "ownership_composition": {
                "input": self.input, "prefix": self.prefix, "owned_result": self.result,
                "append": self.append, "initialized_rows": self.initialized_rows,
                "sampler_reductions": self.sampler_reductions,
                "initialized_copy_bytes": self.sites.fixed_copies(),
            },
            "branch_composition": "maximum selected path per activation",
            "parent_activations": self.sites.fixed_visits(),
            "selected_code": "pending",
        })
    }
}
