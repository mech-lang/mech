//! Locate uncovered full-entry actions using the typed local writer proofs.

use super::{
    Action, Branch, CompactPortKind, Loop, Primitive, Shape, Term,
    latest_write::Place,
    cursor_progress::{Guards, Stride, Window, adaptive, attempts, chain, extensions, index, indexed, indexed_blocks, lengths, matches, medium, packets, phase, seek, sliding, suffix, windows},
    fixed_alphabets, bit_mask_progress, halfword_maps, writer_scope_coverage, match_blocks,
    reduced_literal_entry::{ActionProof, Stage, cover_counted_initializer, frame_or_scalar, loop_action},
    scanned_cursor::induction::resources::{scan_rows, scan_selectors, scan_values::Transport},
    shapes::Site,
    writer_resources::{JoinedPublication, ReadBound, WriterEffect, current_length_guard, publication::{Choices, Separate}},
};
use super::super::{
    production_entry::{RowExtent, RowFact, RowVersion},
    production_spans::SourceSpan,
};
use crate::native_artifact::program::compact_invocation::production_work::{Op, WorkDag};
use mech_engine::native_artifact::{NativeCollectionSource, NativeMatchValue};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Coverage<'a> {
    actions: BTreeMap<Site, &'a ActionProof>,
    writer: BTreeMap<Site, &'a WriterEffect>,
    publications: BTreeSet<Site>,
    code_tables: BTreeMap<u32, Option<u64>>,
    code_spans: BTreeMap<Site, (SourceSpan, RowFact)>,
    token_resets: BTreeMap<Site, &'a super::match_blocks::Reset>,
    token_selectors: BTreeMap<Site, u64>,
}

impl<'a> Coverage<'a> {
    pub(super) fn include(&mut self, actions: &'a BTreeMap<Site, ActionProof>) {
        self.actions.extend(actions.iter().map(|(&site, proof)| (site, proof)));
    }

    pub(super) fn include_many(
        &mut self,
        layers: impl IntoIterator<Item = &'a BTreeMap<Site, ActionProof>>,
    ) {
        for actions in layers {
            self.include(actions);
        }
    }

    pub(super) fn writer(&mut self, writer: &'a [WriterEffect]) {
        self.writer.extend(writer.iter().map(|effect| (effect.site, effect)));
    }

    pub(super) fn matched_codes(&mut self, geometry: &'a super::match_blocks::Geometry) {
        self.token_resets.insert(geometry.reset.site, &geometry.reset);
        for read in geometry.writers.values().filter_map(|result| result.as_ref().ok())
            .flat_map(|writer| &writer.coded_reads)
        {
            let extent = Some(read.initialized);
            let known = self.code_tables.entry(read.collection).or_insert(extent);
            if *known != extent {
                *known = None;
            }
        }
    }

    pub(super) fn token_selectors(&mut self, selectors: BTreeMap<Site, u64>) {
        self.token_selectors.extend(selectors);
    }

    pub(super) fn assembled_codes(&mut self, span: SourceSpan, result: RowFact) {
        self.code_spans.insert(span.site, (span, result));
    }

    pub(super) fn publication(&mut self, publication: &'a JoinedPublication) {
        self.writer(core::slice::from_ref(&publication.optional_byte));
        self.publications.insert(publication.returned.row.at);
    }

    pub(super) fn assess(
        &self, shape: &Shape<'_, '_>, mut guards: Guards, scopes: &mut writer_scope_coverage::Coverage, dag: &mut WorkDag,
        phase_reads: &BTreeSet<Site>, phase_writes: &BTreeMap<Site, (CompactPortKind, u64)>,
        alphabets: fixed_alphabets::Alphabets, planning: &super::Planning,
        intervals: &BTreeMap<u32, super::cursor_progress::interval::Interval>,
        fills: &BTreeMap<u32, super::cursor_progress::fill::Fill>,
        direct_writers: &BTreeMap<u32, super::writer_resources::direct::Report>,
        mut choices: Choices<'_>,
    ) -> Assessment {
        let mut actions = BTreeMap::new();
        let mut missing = Vec::new();
        let mut by_operation = BTreeMap::new();
        let mut current_rows = BTreeMap::new();
        let mut capacity_actions = BTreeMap::new();
        let rows = Transport::new(shape);
        let zero_actions = zero_initializers(dag, &rows, &guards, &self.actions, scopes);
        let mut computed_actions = BTreeMap::new();
        let mut computed_rows = Vec::new();
        for (index, builder) in shape.plan().collections().iter().enumerate() {
            let collection = index as u32;
            if self.actions.contains_key(&builder.finish()) || zero_actions.contains_key(&builder.finish()) {
                continue;
            }
            let &[iteration] = builder.generators() else { continue };
            let Loop::Collection(cursor) = &shape.plan().iterations()[iteration as usize] else { continue };
            let NativeCollectionSource::U64Range(range) = cursor.source() else { continue };
            let Ok(kind) = super::super::collection::verify_builder(shape.plan(), collection) else { continue };
            let length = match self.code_tables.get(&collection) {
                Some(Some(length)) if scopes.covers(iteration) => *length,
                Some(_) => continue,
                None => {
                    let Some(length) = shape.unfiltered_length(index) else { continue };
                    scopes.include_counted(shape, dag, iteration, length);
                    length
                }
            };
            let Some(bytes) = kind.element_bytes().and_then(|width| length.checked_mul(width)) else { continue };
            let extent = dag.constant(length);
            let finished = RowFact {
                row: RowVersion { value: builder.output(), at: builder.finish() },
                kind,
                extent: RowExtent {
                    exact: Some(extent), minimum: length, upper: extent, reservation: None,
                },
            };
            computed_rows.push(finished);
            for (at, stage) in [(range.prepare(), Stage::Prepare), (builder.begin(), Stage::Begin),
                (cursor.body(), Stage::Element), (builder.push(), Stage::Push), (builder.finish(), Stage::Finish)] {
                computed_actions.insert(at, ActionProof::Collection {
                    cursor: iteration, collection, stage, finished,
                    copy_bytes: matches!(stage, Stage::Push).then(|| dag.constant(bytes)),
                });
            }
        }
        let strides = guards.strides(&rows, scopes);
        let attempts = attempts::derive(&rows, &guards, scopes);
        for (&id, proof) in &attempts {
            // At most A-1 decrements, followed by one terminal visit.
            // Each nested probe starts at the current, nonincreasing A.
            scopes.include_counted(shape, dag, id, proof.initial - 1);
            for (&child, walk) in &proof.nested {
                // A tagged walk must first enter its terminal state.
                // It takes at most one or two transitions per attempt.
                let active = if walk.transitions == 0 {
                    proof.initial - 1
                } else {
                    proof.initial * walk.transitions
                };
                scopes.include_counted(shape, dag, child, active);
            }
        }
        let seeks = seek::derive(&rows, &guards, dag, scopes);
        let indexes = index::derive(&rows, &guards, dag, scopes);
        let distances = index::distances::derive(shape, &indexes);
        let predecessors = index::predecessors::derive(&rows, &indexes);
        let searches = chain::derive(&rows, &guards, &seeks, &predecessors, &attempts);
        let packets = packets::derive(&rows, &guards, &seeks, &searches);
        let phases = phase::derive(&rows, &guards, dag, &seeks, &packets);
        let medium = medium::derive(shape, &guards, dag, &seeks, &phases);
        let completed: Vec<_> = medium.values().filter_map(|proof| proof.as_ref().ok()).collect();
        let mut slots: BTreeMap<_, _> = completed.iter().map(|b| (b.tokens.site, b.tokens)).collect();
        let correlated: BTreeSet<_> = completed.iter().flat_map(|b| b.scopes.iter().map(|s| s.source)).collect();
        scopes.include(shape, dag, completed.iter().flat_map(|b| b.scopes.iter().copied()));
        scopes.include(shape, dag, seeks.values().map(|p| p.scope)
            .chain(phases.values().filter_map(|p| Some(p.as_ref().ok()?.scope)))
            .filter(|s| !correlated.contains(&s.source)));
        let seek_reads: BTreeMap<_, _> = seeks.values().flat_map(|seek| &seek.reads)
            .map(|(&site, &access)| (site, access)).collect();
        let cursors = adaptive::derive(&rows, &guards, dag, scopes);
        scopes.include(shape, dag, cursors.values().map(|proof| proof.scope));
        let suffixes = suffix::derive(&rows, &guards, dag, scopes);
        for proof in suffixes.values() {
            proof.include(shape, dag, scopes);
        }
        let mut indexed = indexed::derive(&rows, &guards, dag, scopes);
        indexed::links::derive(&rows, &guards, &attempts, &distances, &mut indexed);
        let matches = matches::derive(&rows, &guards, &indexed);
        let indexed_blocks = indexed_blocks::derive(shape, &guards, dag, &indexed, &matches);
        let mut link_reads = BTreeMap::new();
        let mut covered_seeks = BTreeSet::new();
        for blocks in indexed_blocks.values().filter_map(|proof| proof.as_ref().ok()) {
            scopes.include(shape, dag, blocks.scopes.iter().copied());
            covered_seeks.extend(blocks.scopes.iter().map(|scope| scope.source));
            slots.insert(blocks.tokens.site, blocks.tokens);
        }
        for (&id, scan) in &indexed {
            let Ok(scan) = scan else { continue };
            if !covered_seeks.contains(&id) {
                scopes.include(shape, dag, scan.scopes.iter().copied());
            }
            link_reads.extend(scan.reads.iter().map(|(&site, &access)| (site, access)));
        }
        let mut counted: BTreeMap<_, _> = medium.iter().filter_map(|(&id, proof)| {
            let proof = proof.as_ref().ok()?;
            Some((id, super::writer_resources::regular::counted(shape, dag, id, proof, planning, &alphabets)))
        }).collect();
        counted.extend(indexed_blocks.iter().filter_map(|(&id,proof)| {
            let blocks = proof.as_ref().ok()?;
            Some((id, super::writer_resources::regular::indexed_output(shape, dag, id, blocks, planning)))
        }));
        let sliding = sliding::derive(&rows, &guards, dag, intervals);
        let probes = sliding::probe::derive(&rows, &guards, &sliding);
        let sliding_phases = sliding::phase::derive(&rows, &guards, dag, &sliding, &probes);
        let sliding_blocks = sliding::blocks::derive(&rows, &guards, dag, &sliding, &sliding_phases, fills, intervals);
        let mut sliding_history = sliding::history::derive(&rows, &guards, &sliding_blocks, &sliding, &sliding_phases, &probes, fills);
        for history in sliding_history.values().filter_map(|h| h.as_ref().ok()) {
            for id in &history.fills {
                scopes.correlate_fills(shape, dag, &fills[id]);
            }
        }
        let mut token_resets: BTreeMap<_, _> = self.token_resets.iter().map(|(&site, &reset)| (site, *reset)).collect();
        for proof in sliding_blocks.values().filter_map(|p| p.as_ref().ok()) {
            scopes.include(shape, dag, proof.scopes.iter().copied());
            covered_seeks.extend(proof.scopes.iter().map(|scope| scope.source));
            token_resets.insert(proof.reset.site, proof.reset);
            computed_actions.extend(proof.actions.iter().map(|(&site, action)| (site, action.clone())));
        }
        scopes.include(shape, dag, sliding_phases.values().filter_map(|r| Some(r.as_ref().ok()?.scope))
            .filter(|scope| !covered_seeks.contains(&scope.source)));
        let sliding_links = sliding::history::links::derive(&rows, &guards, dag, &sliding_history, &probes, &attempts);
        for (&scope, history) in &mut sliding_history {
            let Some((epoch, block)) = history.as_mut().ok().and_then(|proof| proof.epoch.as_mut())
                .zip(sliding_blocks.get(&scope).and_then(|proof| proof.as_ref().ok()))
            else { continue };
            epoch.bind_prepared_scan(shape, planning, block, &sliding_phases, &sliding, &probes, &sliding_links);
        }
        let mut slide_reads = BTreeMap::new();
        for chain in sliding_links.values().filter_map(|result| result.as_ref().ok()) {
            slide_reads.extend(chain.reads.iter().map(|(&site, &access)| (site, access)));
        }
        for route in sliding.values().filter_map(|r| r.as_ref().ok()) {
            scopes.include(shape, dag, route.scopes.iter().copied().filter(|s| !covered_seeks.contains(&s.source)));
            slide_reads.extend(route.reads.iter().map(|(&site, &access)| (site, access)));
        }
        counted.extend(sliding_blocks.iter().filter_map(|(&id, result)| {
            let blocks = result.as_ref().ok()?;
            Some((id, super::writer_resources::regular::sliding::derive(
                shape, dag, id, blocks, planning, intervals, direct_writers,
            )))
        }));
        let mut writer: BTreeMap<_, _> = self.writer.iter().map(|(&site, &effect)| (site, *effect)).collect();
        for report in counted.values() {
            let Ok(joined) = &report.result else { continue };
            choices.regular(joined);
            scopes.include(shape, dag, joined.scopes.iter().copied());
            for proof in report.writers.values().filter_map(|proof| proof.as_ref().ok()) {
                if let Some(pair) = proof.split.as_ref().and_then(|split| split.pair.as_ref()) {
                    scopes.include_false_comparison(shape, pair.excluded);
                }
            }
            writer.extend(joined.effects.iter().map(|effect| (effect.site, *effect)));
        }
        for (&id, proof) in &strides {
            scopes.include_counted(shape, dag, id, proof.active);
        }
        let publication = self.publications.is_empty().then(|| choices.join(shape, dag));
        let returned = publication.as_ref().and_then(|p| p.as_ref().ok()).map(|p| p.returned.row);
        let groups = bit_mask_progress::derive(shape, scopes);
        for (&id, proof) in &groups {
            scopes.include_counted(shape, dag, id, proof.active);
        }
        let mut bisections = BTreeMap::new();
        for (id, _) in scopes.uncovered(shape) {
            if let Loop::Tail(tail) = &shape.plan().iterations()[id as usize]
                && let Some(midpoint) = match_blocks::bisect(shape, id, tail)
            {
                scopes.include_counted(shape, dag, id, u64::from(u64::BITS));
                bisections.insert(id, midpoint);
            }
        }
        let tiles = windows::tiles(&rows, dag, &guards, &strides);
        let tile_actions: BTreeMap<_, _> = tiles.values().flat_map(|tile| tile.actions.iter())
            .map(|(&site, proof)| (site, proof)).collect();
        let mut known = BTreeMap::<u32, Option<RowFact>>::new();
        for fact in self.actions.values().copied().chain(zero_actions.values()).filter_map(action_result)
            .chain(writer.values().filter_map(|effect| effect.result))
            .chain(computed_rows)
            .chain(self.code_spans.values().map(|(_, row)| *row))
            .chain(token_resets.values().flat_map(|reset| [reset.seed, reset.result]))
        {
            let entry = known.entry(fact.row.value.get()).or_insert(Some(fact));
            if *entry != Some(fact) {
                *entry = None;
            }
        }
        let mut known = known.into_iter().filter_map(|(value, fact)| Some((value, fact?))).collect();
        let mapped_actions = halfword_maps::derive(dag, &rows, &mut known, scopes);
        for (site, block) in shape.plan().blocks().iter().enumerate() {
            let site = site as Site;
            match shape.facts.is_reachable(site) {
                Ok(true) => (),
                Ok(false) => continue,
                Err(_) => {
                    missing.push(Uncovered { site, operation: "Reachability".into(), scope: block.iteration(), source: block.origin() });
                    continue;
                }
            }
            let action = block.action();
            let complete = block.terminator() == Term::Scalar(Branch::Complete);
            let proof = if let Some(guard) = scopes.inactive_at(shape, site) {
                Some(ActionProof::Inactive { guard })
            } else if complete {
                (self.publications.contains(&site) || returned.is_some_and(|row| row.at == site)).then(|| {
                    ActionProof::PublicResult(RowVersion { value: shape.plan().outputs()[0].value(), at: site })
                })
            } else {
                self.actions.get(&site).filter(|proof| !matches!(proof, ActionProof::Writer)).map(|&proof| proof)
                    .or_else(|| tile_actions.get(&site).copied())
                    .or_else(|| zero_actions.get(&site))
                    .or_else(|| mapped_actions.get(&site))
                    .or_else(|| computed_actions.get(&site))
                    .cloned()
                    .or_else(|| match action {
                        Action::Initialize { iteration } | Action::Latch { iteration } if scopes.covers(*iteration) => {
                            loop_action(shape, site, *iteration)
                        }
                        _ => frame_or_scalar(shape, site),
                    })
            };
            if let Some(proof) = proof {
                actions.insert(site, proof);
            } else if !complete && (writer.contains_key(&site) || self.code_spans.contains_key(&site)
                || token_resets.contains_key(&site)) {
                // The exact typed effects are retained separately.
            } else if !complete && let Some(proof) = RowAction::derive(
                dag, &rows, &guards, &known, site, phase_reads, phase_writes,
                self.token_selectors.get(&site).or_else(|| alphabets.selectors.get(&site)).copied(),
                block.iteration().and_then(|id| indexes.get(&id)),
                block.iteration().and_then(|id| cursors.get(&id)),
                seek_reads.get(&site).copied(),
                slots.get(&site).copied(),
                link_reads.get(&site).copied(),
                slide_reads.get(&site).copied(),
            ) {
                current_rows.insert(site, proof);
            } else if !complete && let Some(proof) = capacity_action(dag, &rows, &known, site) {
                capacity_actions.insert(site, proof);
            } else {
                let operation = match action {
                    Action::LibraryCall { template, .. } => format!("{:?}", template.primitive()),
                    _ if complete => "PublicResult".into(),
                    _ => format!("{action:?}").split([' ', '{', '(']).next().unwrap_or_default().to_owned(),
                };
                *by_operation.entry(operation.clone()).or_insert(0) += 1;
                missing.push(Uncovered { site, operation, scope: block.iteration(), source: block.origin() });
            }
        }
        Assessment {
            actions, mapped_actions, attempts, seeks, sliding, probes, sliding_phases, sliding_blocks, sliding_history, sliding_links, cursors, suffixes, indexed, indexed_blocks, indexes, distances, matches, predecessors, searches, packets, phases, medium, alphabets, groups, bisections, tiles, strides, current_rows, capacity_actions, zero_actions, computed_actions, missing, by_operation,
            writer, counted, publication,
            code_spans: self.code_spans.clone(),
            token_resets,
        }
    }
}

pub(super) struct Assessment {
    pub(super) publication: Option<Result<Separate, super::Missing>>,
    suffixes: BTreeMap<u32, suffix::Suffix>,
    indexes: BTreeMap<u32, index::Scan>,
    sliding: BTreeMap<u32, Result<sliding::Route, super::Missing>>,
    probes: BTreeMap<u32, Result<sliding::probe::Probe, super::Missing>>,
    sliding_links: BTreeMap<u32, Result<sliding::history::links::Chain, super::Missing>>,
    sliding_history: BTreeMap<u32, Result<sliding::history::History, super::Missing>>,
    sliding_blocks: BTreeMap<u32, Result<sliding::blocks::Blocks, super::Missing>>,
    sliding_phases: BTreeMap<u32, Result<sliding::phase::Phase, super::Missing>>,
    indexed_blocks: BTreeMap<u32, Result<indexed_blocks::Blocks, super::Missing>>,
    matches: BTreeMap<u32, Result<matches::Matches, super::Missing>>,
    distances: BTreeMap<u32, index::distances::Distances>,
    indexed: BTreeMap<u32, Result<indexed::Indexed, super::Missing>>,
    medium: BTreeMap<u32, Result<medium::Blocks, super::Missing>>,
    counted: BTreeMap<u32, super::writer_resources::regular::Report>,
    phases: BTreeMap<u32, Result<phase::Phase,super::Missing>>,
    packets: BTreeMap<u32, Result<packets::Packet,super::Missing>>,
    searches: BTreeMap<u32, chain::Search>,
    predecessors: BTreeMap<u32, index::predecessors::Links>,
    alphabets: fixed_alphabets::Alphabets,
    groups: BTreeMap<u32, bit_mask_progress::Groups>,
    bisections: BTreeMap<u32, NativeMatchValue>,
    tiles: BTreeMap<u32, windows::Tile>,
    attempts: BTreeMap<u32, attempts::Countdown>,
    seeks: BTreeMap<u32, seek::Seek>,
    cursors: BTreeMap<u32, adaptive::Cursor>,
    strides: BTreeMap<u32, Stride>,
    pub(super) actions: BTreeMap<Site, ActionProof>,
    pub(super) current_rows: BTreeMap<Site, RowAction>,
    pub(super) capacity_actions: BTreeMap<Site, ActionProof>,
    mapped_actions: BTreeMap<Site, ActionProof>,
    zero_actions: BTreeMap<Site, ActionProof>,
    computed_actions: BTreeMap<Site, ActionProof>,
    pub(super) writer: BTreeMap<Site, WriterEffect>,
    pub(super) code_spans: BTreeMap<Site, (SourceSpan, RowFact)>,
    pub(super) token_resets: BTreeMap<Site, super::match_blocks::Reset>,
    missing: Vec<Uncovered>,
    by_operation: BTreeMap<String, usize>,
}

#[derive(Serialize)]
struct Uncovered {
    site: Site,
    operation: String,
    scope: Option<u32>,
    source: mech_engine::native_artifact::NativeMatchOrigin,
}

impl Assessment {
    pub(super) fn first_uncovered(&self) -> Option<(Site, &str)> {
        self.missing.first().map(|item| (item.site, item.operation.as_str()))
    }

    pub(super) fn striped_index(&self) -> Option<super::StripedIndexProof> {
        let mut indexes = self.distances.values().filter_map(|proof| proof.stripes);
        let index = indexes.next()?;
        indexes.next().is_none().then_some(index)
    }

    pub(super) fn take_epoch_histories(&mut self) -> BTreeMap<u32, sliding::history::EpochHistory> {
        self.sliding_history.iter_mut().filter_map(|(&scope, proof)| {
            Some((scope, proof.as_mut().ok()?.epoch.take()?))
        }).collect()
    }

    pub(super) fn complete(&self) -> bool {
        self.missing.is_empty()
    }

    pub(super) fn report(&self) -> serde_json::Value {
        let covered = self.actions.keys().chain(self.writer.keys()).chain(self.current_rows.keys())
            .chain(self.capacity_actions.keys()).chain(self.code_spans.keys()).chain(self.token_resets.keys())
            .collect::<BTreeSet<_>>().len();
        serde_json::json!({
            "covered": covered, "uncovered": self.missing, "uncovered_by_operation": self.by_operation,
            "independent_publication": self.publication,
            "alphabets": self.alphabets,
            "mapped_actions": self.mapped_actions, "suffixes": self.suffixes, "forward_indexes": self.indexes, "epoch_distances": self.distances, "indexed_matches": self.matches, "indexed_blocks": self.indexed_blocks, "indexed_cursors": self.indexed, "predecessors": self.predecessors, "linked_searches": self.searches, "match_packets": self.packets, "match_phases": self.phases, "medium_blocks": self.medium, "counted_writers": self.counted, "bit_groups": self.groups, "bisections": self.bisections,
            "tiles": self.tiles, "strides": self.strides, "attempts": self.attempts, "clipped_seeks": self.seeks, "sliding_seeks": self.sliding, "sliding_probes": self.probes, "sliding_phases": self.sliding_phases, "sliding_blocks": self.sliding_blocks, "sliding_history": self.sliding_history, "sliding_links": self.sliding_links, "adaptive_cursors": self.cursors, "current_rows": self.current_rows, "zero_actions": self.zero_actions, "capacity_actions": self.capacity_actions,
            "computed_actions": self.computed_actions, "code_spans": self.code_spans, "token_resets": self.token_resets,
        })
    }
}

fn capacity_action(
    dag: &mut WorkDag, rows: &Transport<'_, '_>, known: &BTreeMap<u32, RowFact>, site: Site,
) -> Option<ActionProof> {
    let shape = rows.shape;
    let Action::LibraryCall { template, operands, output } = shape.action(site) else { return None };
    let result = RowVersion { value: *output, at: site };
    match (template.primitive(), operands.as_ref()) {
        (Primitive::SequenceWithCapacity, &[element, amount]) => {
            let result = scan_rows::empty(dag, shape, result, element, amount)?;
            // Selection can turn a division into a multiply-high and a shift.
            // Track the actual requested word independently of its work bound.
            if dag.constant_value(result.extent.reservation?).is_some() {
                Some(ActionProof::Allocate { result })
            } else {
                Some(ActionProof::AllocateObserved { result, requested: amount })
            }
        }
        (Primitive::SequenceReserve, &[value, amount]) => {
            let row = scan_rows::derive(dag, rows, RowVersion { value, at: site }, Place::value(value, site), known)?.row;
            let result = scan_rows::reserve(dag, shape, row, result, amount)?;
            let width = dag.constant(row.kind.element_bytes()?);
            let copy_bytes = dag.binary(Op::Multiply, row.extent.upper, width)?;
            Some(ActionProof::Reserve { row, result, copy_bytes })
        }
        _ => None,
    }
}

fn action_result(action: &ActionProof) -> Option<RowFact> {
    match action {
        ActionProof::Allocate { result } | ActionProof::AllocateObserved { result, .. }
        | ActionProof::Reserve { result, .. }
        | ActionProof::Replace { result, .. } | ActionProof::ReplaceWithinExtent { result, .. }
        | ActionProof::AppendElement { result, .. }
        | ActionProof::Collection { stage: Stage::Finish, finished: result, .. } => Some(*result),
        _ => None,
    }
}

fn zero_initializers(
    dag: &mut WorkDag,
    rows: &Transport<'_, '_>,
    guards: &Guards,
    known: &BTreeMap<Site, &ActionProof>,
    coverage: &mut writer_scope_coverage::Coverage,
) -> BTreeMap<Site, ActionProof> {
    let shape = rows.shape;
    let mut actions = BTreeMap::new();
    let mut scopes = Vec::new();
    for (id, builder) in shape.plan().collections().iter().enumerate() {
        if known.contains_key(&builder.finish()) {
            continue;
        }
        let &[generator] = builder.generators() else { continue };
        let Loop::Collection(cursor) = &shape.plan().iterations()[generator as usize] else { continue };
        let NativeCollectionSource::U64Range(range) = cursor.source() else { continue };
        let Term::Scalar(Branch::Jump(next)) = shape.term(builder.finish()) else { continue };
        let Some(kind) = scan_rows::kind(shape, builder.output()) else { continue };
        let limit = range.operands()[1];
        let (limits, count) = match lengths::count(rows, guards, dag, limit, range.prepare()) {
            Some((limits, count)) => (limits, Some(count)),
            None => {
                let Some(limits) = scan_selectors::range(rows, limit, range.prepare(), None) else { continue };
                (limits, None)
            }
        };
        let Some(initializer) = shape.bounded_zero_row(
            id, kind, builder.parent(), next, limit, limits.maximum,
        ) else { continue };
        let Some(budget) = lengths::budget(dag, kind, &initializer, limits, count) else { continue };
        let mut local = BTreeMap::new();
        if cover_counted_initializer(shape, dag, &mut scopes, &mut local, &initializer, kind, budget).is_ok() {
            actions.extend(local);
        }
    }
    for scope in scopes {
        if !coverage.covers(scope.source) {
            coverage.include(shape, dag, [scope]);
        }
    }
    actions
}

#[derive(Serialize)]
pub(super) struct RowAction {
    pub(super) current: scan_rows::Proof,
    pub(super) result: RowVersion,
    pub(super) selector: Option<NativeMatchValue>,
    pub(super) bound: Option<SelectorBound>,
}

#[derive(Serialize)]
pub(super) enum SelectorBound {
    Initialized(scan_selectors::Range),
    Extension(extensions::Bound),
    CurrentLength(ReadBound),
    Window(Window),
    BorrowedWindow(windows::Read),
    Remaining(windows::Remaining),
    Trailing(windows::Trailing),
    Leading(windows::Minimum),
    Seek(seek::Access),
    TokenSlot(medium::TokenSlots),
    Indexed(indexed::Access),
    Sliding(sliding::Access),
    Adaptive(adaptive::Access),
    ForwardIndex(index::Access),
    PhaseRead,
    PhaseReplacement { maximum_copy_bytes: u64 },
}

impl RowAction {
    fn derive(
        dag: &mut WorkDag, rows: &Transport<'_, '_>, guards: &Guards, known: &BTreeMap<u32, RowFact>, site: Site,
        phase_reads: &BTreeSet<Site>, phase_writes: &BTreeMap<Site, (CompactPortKind, u64)>,
        proved_maximum: Option<u64>,
        index: Option<&index::Scan>,
        cursor: Option<&adaptive::Cursor>,
        seek: Option<seek::Access>,
        slot: Option<medium::TokenSlots>,
        link: Option<indexed::Access>,
        sliding: Option<sliding::Access>,
    ) -> Option<Self> {
        let shape = rows.shape;
        let Action::LibraryCall { template, operands, output } = shape.action(site) else { return None };
        let (row, selector) = match (template.primitive(), operands.as_ref()) {
            (Primitive::SequenceLength, &[row]) => (row, None),
            (Primitive::MatrixScalarAccess, &[row, selector])
            | (Primitive::MatrixIndexedReplace, &[row, _, selector]) => (row, Some(selector)),
            _ => return None,
        };
        let current = scan_rows::derive(dag, rows, RowVersion { value: row, at: site },
            Place::value(row, site), known)?;
        let bound = if let Some(selector) = selector {
            let phase = match template.primitive() {
                Primitive::MatrixScalarAccess if phase_reads.contains(&site) => Some(SelectorBound::PhaseRead),
                Primitive::MatrixIndexedReplace => phase_writes.get(&site).and_then(|&(kind, maximum_copy_bytes)| {
                    (current.row.kind == kind && scan_rows::kind(shape, *output) == Some(kind))
                        .then_some(SelectorBound::PhaseReplacement { maximum_copy_bytes })
                }),
                _ => None,
            };
            let initialized = proved_maximum.map(|maximum| scan_selectors::Range { minimum: 1, maximum })
                .or_else(|| scan_selectors::range(rows, selector, site, None))
                .filter(|range| range.minimum > 0 && range.maximum <= current.row.extent.minimum)
                .map(SelectorBound::Initialized);
            Some(phase.or(initialized).or_else(|| {
                current_length_guard(shape, site, row, selector).map(SelectorBound::CurrentLength)
                    .or_else(|| guards.window(shape, site, row, selector).map(SelectorBound::Window))
                    .or_else(|| windows::read(rows, guards, row, selector, site).map(SelectorBound::BorrowedWindow))
                    .or_else(|| seek.map(SelectorBound::Seek))
                    .or_else(|| sliding.filter(|proof| current.row.kind == CompactPortKind::U8
                        && current.row.extent.exact == Some(proof.length)).map(SelectorBound::Sliding))
                    .or_else(|| link.filter(|proof| current.row.kind == proof.kind
                        && current.row.extent.exact == Some(proof.length)).map(SelectorBound::Indexed))
                    .or_else(|| slot.filter(|slot| current.row.kind == CompactPortKind::U64Row
                        && current.row.extent.exact == Some(slot.extent)
                        && template.primitive() == Primitive::MatrixIndexedReplace)
                        .map(SelectorBound::TokenSlot))
                    .or_else(|| cursor?.access(shape, guards, row, selector, site).map(SelectorBound::Adaptive))
                    .or_else(|| windows::remaining(rows, guards, row, selector, site).map(SelectorBound::Remaining))
                    .or_else(|| windows::trailing(shape, guards, row, selector, site).map(SelectorBound::Trailing))
                    .or_else(|| windows::leading(shape, guards, row, selector, site).map(SelectorBound::Leading))
                    .or_else(|| {
                        if current.row.kind != CompactPortKind::U16Row
                            || current.row.extent.minimum == 0
                            || template.primitive() != Primitive::MatrixScalarAccess
                        {
                            return None;
                        }
                        extensions::selector(rows, guards, selector, site)
                            .filter(|bound| bound.maximum <= current.row.extent.minimum)
                            .map(SelectorBound::Extension)
                    })
                    .or_else(|| {
                        let length = current.row.extent.exact?;
                        index?.access(shape, guards, length, selector, site).map(SelectorBound::ForwardIndex)
                    })
            })?)
        } else {
            None
        };
        Some(Self { current, result: RowVersion { value: *output, at: site }, selector, bound })
    }
}
