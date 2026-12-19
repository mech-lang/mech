//! Checked per-activation progress and private U8 table replacement.
mod entry;
mod header_runs;
mod huffman_codes;
mod huffman_lengths;
mod huffman_tree;
mod huffman_widths;
mod latest_write;
mod literal_quad;
mod literal_terminal;
mod writer_action_coverage;
mod fixed_alphabets;
mod bit_mask_progress;
mod writer_scope_coverage;
mod cursor_progress;
mod halfword_maps;
mod match_blocks;
mod member_scopes;
mod writer_resources;
mod phase_gather;
mod phase_sort;
mod phases;
mod production_writer;
mod reduced_literal_entry;
mod reduction;
mod repeat_scan;
mod scan_length;
mod scan_rebase;
mod scanned_cursor;
mod shapes;
mod stored_writer;
mod tally;

pub(super) use scanned_cursor::induction::resources::scan_effects::PhaseInitialization;
pub(super) use entry::FixedEntry;
pub(super) use production_writer::Certificate as ReducedWriter;
pub(in crate::native_artifact::program::compact) use cursor_progress::sliding::history::{PreparedScan, Query, Sample};
pub(in crate::native_artifact::program::compact) use cursor_progress::index::distances::Stripes as StripedIndexProof;
pub(super) use scanned_cursor::induction::resources::{Visits as ScanVisits, scan_inventory::Inventory as ScanInventory};

use super::{admission, bounded::refuse, collection};
use crate::native_artifact::{CompactPortKind, NativeCompileError};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeControlLoop as Loop,
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeMatchValue as Value,
    NativeProgramFacts as Facts, NativeProgramReadRole as Read, NativeScalarKind as Kind,
    NativeScalarOp as Op, NativeTailLoop as Tail,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

use shapes::{Initializer, Shape, Site};

type Missing = (u32, &'static str);
const PROGRESS: &str = "checked byte-table Tail requires a guarded checked unit increment";
const WRITE: &str = "checked byte-table write selector exceeds initialized row length";
const OWNER: &str = "checked byte-table Tail must carry and return the updated private row";
const READ: &str = "checked byte-table write requires a guarded U8 read with zero fallback";

#[derive(Serialize)]
pub(super) struct Proof {
    tail: u32,
    parent: Option<u32>,
    initialize: u32,
    header: u32,
    backedge: [u32; 2],
    exit: u32,
    seed: u64,
    cursor_lane: u32,
    cap_lane: u32,
    start_lane: u32,
    cap: u64,
    guard_branches: BTreeSet<u32>,
    increment: u32,
    initializer: Initializer,
    row_lane: u32,
    carrier_frame: Option<(usize, usize)>,
    row: Value,
    input: Value,
    offset_add: u32,
    write: u32,
    selector_upper_bound: u64,
    returned: Value,
    result: Value,
    downstream: Downstream,
    owner_retirement_candidates: Vec<Value>,
    work: Work,
}

#[derive(Serialize)]
struct Work {
    active_visits: u64,
    active_writes: u64,
    terminal_visits: u64,
    terminal_writes: u64,
    maximum_active_body_sites: usize,
    terminal_body_sites: usize,
    total_visits: u64,
    maximum_copy_bytes_per_write: u64,
    maximum_total_write_copy_bytes: u64,
    maximum_write_backing_allocations: u64,
    write_allocation_extent: &'static str,
    selected_machine_work: Option<u64>,
    parent_activations: Option<u64>,
}

#[derive(Serialize)]
struct Downstream {
    first_use: Option<u32>,
    first_use_sites: BTreeSet<u32>,
    tail_consumers: Vec<u32>,
    consuming_read_sites: BTreeSet<u32>,
    public_output: bool,
}

enum Decision {
    Certified(Proof),
    Refused(Missing),
}

struct ResourceMembers<'a> {
    tables: &'a BTreeMap<u32, Decision>,
    tallies: &'a BTreeMap<u32, Result<tally::Proof, Missing>>,
    phase_scopes: &'a BTreeMap<u32, member_scopes::Scope>,
    phase_writes: &'a BTreeMap<Site, (CompactPortKind, u64)>,
    lengths: &'a BTreeMap<u32, huffman_lengths::Proof>,
    canonical_words: &'a BTreeMap<u32, huffman_codes::Canonical>,
    phases: &'a BTreeMap<u32, Result<phases::Proof, Missing>>,
    precode: &'a BTreeMap<u32, header_runs::precode::Proof>,
    header_runs: &'a BTreeMap<u32, Result<header_runs::Proof, Missing>>,
}

/// The same decisions drive refusal and the attached compiler report. They
/// grant local planning authority only. No loop is removed from entry costing.
pub(super) struct Planning {
    decisions: BTreeMap<u32, Decision>,
    reductions: BTreeMap<u32, Result<reduction::Proof, Missing>>,
    scanned_cursors: BTreeMap<u32, scanned_cursor::Step>,
    phases: BTreeMap<u32, Result<phases::Proof, Missing>>,
    phase_gathers: BTreeMap<u32, Result<phase_gather::Proof, Missing>>,
    phase_sorts: BTreeMap<u32, phase_sort::Proof>,
    huffman_trees: BTreeMap<u32, Result<huffman_tree::Proof, Missing>>,
    header_item_writers: BTreeMap<u32, header_runs::writer::Proof>,
    header_length_writers: BTreeMap<u32, header_runs::precode::writer::Proof>,
    huffman_lengths: BTreeMap<u32, huffman_lengths::Proof>,
    huffman_widths: BTreeMap<u32, huffman_widths::Proof>,
    huffman_starts: BTreeMap<u32, huffman_codes::Proof>,
    huffman_canonical: BTreeMap<u32, huffman_codes::Canonical>,
    huffman_trims: BTreeMap<u32, huffman_codes::Trim>,
    header_runs: BTreeMap<u32, Result<header_runs::Proof, Missing>>,
    header_precode: BTreeMap<u32, header_runs::precode::Proof>,
    header_prices: BTreeMap<u32, header_runs::pricing::Proof>,
    stored_writers: BTreeMap<u32, stored_writer::Proof>,
    literal_quads: BTreeMap<u32, literal_quad::Proof>,
    literal_terminals: BTreeMap<u32, literal_terminal::Terminal>,
    literal_prefixes: BTreeMap<u32, literal_terminal::Prefix>,
    repeat_scans: BTreeMap<u32, Result<repeat_scan::Proof, Missing>>,
    tallies: BTreeMap<u32, Result<tally::Proof, Missing>>,
    consumed: BTreeSet<u32>,
    outstanding: Vec<(u32, &'static str)>,
    first_outstanding: Option<Missing>,
}

impl Planning {
    pub(super) fn production(
        &self,
        facts: &Facts<'_>,
        frames: &super::BufferFrames,
    ) -> Option<super::production_entry::ProductionEntry> {
        self.production_scan(facts, frames)
            .or_else(|| {
                let frames = super::buffer_frames(facts, frames).as_ref().ok()?;
                ReducedWriter::admit(&Shape::new(facts, Some(frames)), self)
            })
            .or_else(|| self.writer_resources(facts, frames, None))
    }

    fn writer_resources(
        &self,
        facts: &Facts<'_>,
        frames: &super::BufferFrames,
        mut report: Option<&mut serde_json::Value>,
    ) -> Option<super::production_entry::ProductionEntry> {
        use serde_json::json;
        // A writer may use independent returns with no nested stored-block
        // loop. Let the coverage and publication proofs check those arms.
        if self.literal_prefixes.is_empty()
            && (self.header_item_writers.is_empty() || self.decisions.is_empty())
        {
            return None;
        }
        use super::super::super::compact_invocation::production_work::WorkDag;
        use reduced_literal_entry::{
            match_block_screening, match_dense_continuation, match_dense_interior, match_entry_samples, match_histogram, match_history_seed, match_parser_dispatch, match_parser_pricing, match_refill, match_sampled_bounds, match_sampled_complete, match_stored_resources, match_wide_resources, screening_anchors,
            screening_repeat, screening_samples, screening_store, screening_words,
        };
        use writer_resources::{LiteralPublication, standalone::{StandaloneStored, derive_standalone}};

        let shape = Shape::new(facts, super::buffer_frames(facts, frames).as_ref().ok());
        let mut dag = WorkDag::default();
        let literals: BTreeMap<_, _> = self.literal_prefixes.iter().map(|(&id, prefix)| {
            (id, writer_resources::derive_literal(
                &shape, &mut dag, id, prefix, &self.stored_writers, &self.literal_quads,
                &self.literal_terminals, &self.header_length_writers, &self.header_item_writers,
            ))
        }).collect();
        let mut standalone: Vec<Result<StandaloneStored, Missing>> = literals.values()
            .filter_map(|entry| match &entry.as_ref().ok()?.publication {
                LiteralPublication::SharedFlush { other_returns, .. } => Some(other_returns),
                LiteralPublication::Returned { .. } => None,
            })
            .flatten()
            .map(|source| derive_standalone(&shape, &mut dag, source))
            .collect();
        if !standalone.iter().any(Result::is_ok)
            && let Some(returned) = writer_resources::standalone::direct_return(&shape)
        {
            standalone.push(derive_standalone(&shape, &mut dag, &returned));
        }
        let full_spans = writer_resources::standalone::full_spans(&shape, &mut dag);
        let matches = match_blocks::derive(&shape, &mut dag);
        let mut match_refills = BTreeMap::new();
        let mut sampled_bounds = BTreeMap::new();
        let mut sampled_complete = BTreeMap::new();
        let mut dense_continuations = BTreeMap::new();
        let mut dense_interiors = BTreeMap::new();
        let mut dense_clipped = BTreeMap::new();
        let mut parser_dispatch = BTreeMap::new();
        let mut parser_pricing = BTreeMap::new();
        let mut wide_resources = BTreeMap::new();
        let match_entry: BTreeMap<_, _> = matches.iter().filter_map(|(&id, geometry)| {
            let geometry = geometry.as_ref().ok()?;
            let seed = match_history_seed::derive(&shape, &mut dag, geometry);
            let samples = std::iter::once(None)
                .chain(geometry.searches.iter().map(|search| Some(search.iteration)))
                .map(|boundary| (boundary, match_entry_samples::derive(
                    &shape, &mut dag, self, geometry, boundary,
                )))
                .collect::<Vec<_>>();
            let repeated_screening = seed.as_ref().ok().map(|history| {
                match_block_screening::derive(&shape, &mut dag, self, geometry, history)
            });
            if let Ok(history) = &seed {
                let refill = match_refill::derive(&shape, &mut dag, geometry, history);
                if let Ok(refill) = &refill {
                    let interior = match_dense_interior::derive(&shape, &mut dag, geometry, history, refill);
                    let wide = match_wide_resources::derive(&shape, &mut dag, geometry, history, refill);
                    if let (Ok(wide), Ok(interior)) = (&wide, &interior) {
                        dense_clipped.insert(id, match_dense_interior::derive_clipped(
                            &shape, &mut dag, geometry, history, wide, interior,
                        ));
                    }
                    dense_interiors.insert(id, interior);
                    let selected_seek = wide.as_ref().ok().and_then(|proof| {
                        let budget = &proof.seek_budget;
                        let mut scope = *proof.scopes.iter().find(|scope| scope.source == budget.scope)?;
                        scope.active = budget.visits;
                        scope.terminal = dag.constant(0);
                        scope.domain = writer_resources::VisitDomain::PerAncestorVisit(budget.ancestor);
                        Some(scope)
                    });
                    wide_resources.insert(id, (wide, selected_seek));
                    let sampled = match_sampled_bounds::derive(&shape, &mut dag, geometry, history, refill);
                    if let Ok(sampled) = &sampled {
                        let complete = match_sampled_complete::derive(&shape, &mut dag, geometry, sampled);
                        if let Ok(complete) = &complete {
                            let continuation = match_dense_continuation::derive(
                                &shape, &mut dag, geometry, history, sampled, complete,
                            );
                            if let (Ok(sampled), Some(Ok(clipped))) = (&continuation, dense_clipped.get(&id)) {
                                let dispatch = match_parser_dispatch::derive(
                                    &shape, &mut dag, geometry, refill, sampled, clipped,
                                );
                                if let Ok(proof) = &dispatch {
                                    parser_pricing.insert(id, match_parser_pricing::derive(
                                        &shape, &mut dag, geometry, proof,
                                    ));
                                }
                                parser_dispatch.insert(id, dispatch);
                            }
                            dense_continuations.insert(id, continuation);
                        }
                        sampled_complete.insert(id, complete);
                    }
                    sampled_bounds.insert(id, sampled);
                }
                match_refills.insert(id, refill);
            }
            Some((id, (seed, samples, repeated_screening)))
        }).collect();
        let match_outputs: BTreeMap<_, _> = matches.iter().filter_map(|(&id, geometry)| {
            let geometry = geometry.as_ref().ok()?;
            Some((id, match_blocks::output::derive(&shape, &mut dag, geometry, &self.header_length_writers)))
        }).collect();
        let match_writers: BTreeMap<_, _> = matches.iter().filter_map(|(&id, geometry)| {
            let geometry = geometry.as_ref().ok()?;
            let output = match_outputs.get(&id)?.as_ref().ok()?;
            Some((id, writer_resources::matched::derive(
                &shape, &mut dag, geometry, output, self,
            )))
        }).collect();
        let match_stored: BTreeMap<_, _> = matches.iter().filter_map(|(&id, geometry)| {
            let geometry = geometry.as_ref().ok()?;
            let output = match_outputs.get(&id)?.as_ref().ok()?;
            Some((id, match_stored_resources::derive(&shape, &mut dag, geometry, output)))
        }).collect();
        let match_histograms: BTreeMap<_, _> = matches.iter().filter_map(|(&id, geometry)| {
            let geometry = geometry.as_ref().ok()?;
            Some((id, (
                match_histogram::derive(&shape, &mut dag, geometry),
                match_histogram::derive_parsed_seed(&shape, &mut dag, geometry),
            )))
        }).collect();
        let mut publications = BTreeMap::new();
        for (&id, literal) in &literals {
            let Ok(literal) = literal else { continue };
            for output in match_outputs.values().filter_map(|result| result.as_ref().ok()) {
                for stored in standalone.iter().filter_map(|result| result.as_ref().ok()) {
                    let joined = writer_resources::join_publication(&shape, &mut dag, literal, output, stored);
                    if joined.is_ok() || !publications.contains_key(&id) {
                        publications.insert(id, joined);
                    }
                }
            }
        }
        let scopes = 0..facts.plan().iterations().len() as u32;
        let guards = cursor_progress::Guards::new(&shape);
        let regular = cursor_progress::regular::derive(&shape, &guards, &mut dag);
        let short_windows = cursor_progress::short::derive(&shape, &guards, &mut dag);
        let intervals = cursor_progress::interval::derive(&shape, &guards, &mut dag);
        let fills = cursor_progress::fill::derive(&shape, &guards, &mut dag, &intervals);
        let direct = match_dense_interior::direct::derive(&shape, &mut dag, &guards);
        let direct_writers: BTreeMap<_, _> = direct.iter().filter_map(|(&id, result)| {
            Some((id, writer_resources::direct::derive(&shape, &mut dag, id, result.as_ref().ok()?, self, &full_spans, &intervals)?))
        }).collect();
        let regular_writers: BTreeMap<_, _> = regular.iter().map(|(&id, proof)| {
            (id, writer_resources::regular::derive(&shape, &mut dag, id, proof, self))
        }).collect();
        let screening: BTreeMap<_, _> = scopes.clone()
            .filter_map(|id| {
                Some((id, screening_samples::derive(&shape, &guards, &mut dag, self, id).ok()?))
            })
            .collect();
        let word_scans: BTreeMap<_, _> = scopes.clone().filter_map(|id| {
            Some((id, screening_words::derive(&shape, &mut dag, id)?))
        }).collect();
        let short_samples: BTreeMap<_, _> = scopes.clone().filter_map(|id| {
            let proof = screening.values().find_map(|long| {
                screening_samples::derive_short(&shape, &mut dag, self, long, id).ok()
            })?;
            Some((id, proof))
        }).collect();
        let anchors: BTreeMap<_, _> = scopes.filter_map(|id| {
            Some((id, screening_anchors::derive(&shape, &guards, &mut dag, id).ok()?))
        }).collect();
        let stored_controllers: BTreeMap<_, _> = publications.iter().filter_map(|(&id, joined)| {
            let joined = joined.as_ref().ok()?;
            let stored = standalone.iter().filter_map(|arm| arm.as_ref().ok())
                .find(|arm| arm.returned == joined.stored)?;
            let selection = screening_store::derive(&shape, &mut dag, stored, joined);
            let prelude = selection.as_ref().ok().map(|proof| screening_store::derive_prelude(&shape, proof));
            Some((id, (selection, prelude)))
        }).collect();
        let sparse_controllers: BTreeMap<_, _> = self.repeat_scans.keys().map(|&id| {
            (id, screening_repeat::derive(&shape, &mut dag, self, id))
        }).collect();
        let mut scope_coverage = writer_scope_coverage::Coverage::default();
        let mut complete = None;
        if !matches.is_empty() || !screening.is_empty() {
            scope_coverage.include_phases(&shape, &mut dag, self);
            scope_coverage.include(&shape, &mut dag,
                intervals.values().flat_map(|proof| proof.scopes.iter().copied()));
            scope_coverage.include(&shape, &mut dag,
                fills.values().flat_map(|proof| proof.scopes.iter().copied()));
            scope_coverage.include(&shape, &mut dag,
                short_windows.values().filter_map(|result| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes.iter().copied()));
            for window in direct.values().filter_map(|result| result.as_ref().ok()) {
                for scope in &window.scopes {
                    if !scope_coverage.covers(scope.source) {
                        scope_coverage.include(&shape, &mut dag, [*scope]);
                    }
                }
            }
            scope_coverage.include(&shape, &mut dag,
                regular.values().flat_map(|proof| proof.scopes.iter().copied()));
            scope_coverage.include(&shape, &mut dag, direct_writers.values()
                .filter_map(|report| report.histogram).flatten());
            scope_coverage.include(&shape, &mut dag, direct_writers.values()
                .flat_map(|report| report.scopes.iter().copied()));
            scope_coverage.include(&shape, &mut dag, regular_writers.values()
                .filter_map(|report| report.result.as_ref().ok())
                .flat_map(|proof| proof.scopes.iter().copied()));
            for geometry in matches.values().filter_map(|result| result.as_ref().ok()) {
                scope_coverage.include_match(&shape, &mut dag, geometry);
                scope_coverage.include_match_writers(&shape, &mut dag, geometry);
            }
            let literal_scopes = literals.values().filter_map(|result| result.as_ref().ok())
                .flat_map(|proof| proof.scopes.iter().copied());
            let stored_scopes = standalone.iter().filter_map(|result| result.as_ref().ok()).map(|proof| proof.scope);
            scope_coverage.include(&shape, &mut dag, literal_scopes.chain(stored_scopes)
                .chain(full_spans.values().map(|proof| proof.scope)));
            for (&id, literal) in &literals {
                if literal.is_ok()
                    && let Some(prefix) = self.literal_prefixes.get(&id)
                {
                    scope_coverage.include_inactive_literal(&shape, id, prefix);
                    if let Some(terminal) = self.literal_terminals.get(&prefix.token_terminal)
                        && let Some(quad) = self.literal_quads.get(&terminal.literal_quad)
                        && let (Some(Loop::Tail(outer)), Some(Loop::Tail(token))) = (
                            shape.plan().iterations().get(id as usize),
                            shape.plan().iterations().get(prefix.token_terminal as usize),
                        )
                        && let Ok(empty) = reduced_literal_entry::empty_tokens(
                            &shape, &mut dag, outer, token, prefix.token_terminal, quad.terminal_guard,
                        )
                    {
                        scope_coverage.include_empty_tokens(&shape, &empty);
                    }
                }
            }

            let screening_scopes = screening.values().flat_map(|proof| proof.scopes.iter().copied())
                .chain(word_scans.values().flat_map(|proof| proof.scopes))
                .chain(short_samples.values().flat_map(|proof| proof.scopes.iter().copied()))
                .chain(anchors.values().flat_map(|proof| proof.scopes.iter().copied()))
                .chain(sparse_controllers.values().filter_map(|result| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes.iter().copied()))
                .chain(stored_controllers.values().filter_map(|(result, _)| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes));
            scope_coverage.include(&shape, &mut dag, screening_scopes);
            for guard in short_samples.values().filter_map(|proof| proof.inactive_prefilter) {
                scope_coverage.include_inactive_edge(&shape, None, guard);
            }

            for (seed, boundaries, repeated) in match_entry.values() {
                if let Ok(seed) = seed {
                    scope_coverage.include(&shape, &mut dag, seed.scopes.iter().copied());
                }
                for (_, proof) in boundaries {
                    if let Ok(proof) = proof {
                        scope_coverage.include(&shape, &mut dag, proof.scopes.iter().copied());
                    }
                }
                if let Some(Ok(repeated)) = repeated {
                    let scopes = repeated.samples.scopes.iter()
                        .chain(repeated.anchors.iter().flat_map(|proof| &proof.scopes))
                        .chain(&repeated.sparse_repeats.scopes);
                    scope_coverage.include(&shape, &mut dag, scopes.copied());
                }
            }
            let parser_scopes = match_refills.values().filter_map(|result| result.as_ref().ok())
                .flat_map(|proof| proof.scopes.iter().copied())
                .chain(sampled_bounds.values().filter_map(|result| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes.iter().copied()))
                .chain(sampled_complete.values().filter_map(|result| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes.iter().copied()))
                .chain(dense_continuations.values().filter_map(|result| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes.iter().copied()))
                .chain(dense_interiors.values().filter_map(|result| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes.iter().copied()))
                .chain(dense_clipped.values().filter_map(|result| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes.iter().copied()));
            scope_coverage.include(&shape, &mut dag, parser_scopes);
            for (wide, seek) in wide_resources.values() {
                if let Ok(wide) = wide {
                    scope_coverage.include(&shape, &mut dag, wide.scopes.iter().map(|&scope| {
                        seek.filter(|seek| seek.source == scope.source).unwrap_or(scope)
                    }));
                }
            }
            let histograms = match_histograms.values().flat_map(|(sampled, parsed)| {
                sampled.as_ref().ok().into_iter().flat_map(|proof| proof.scopes.iter().copied())
                    .chain(parsed.as_ref().ok().into_iter().flat_map(|proof| proof.scopes.iter().copied()))
            });
            scope_coverage.include(&shape, &mut dag, histograms);
            let mut parsed_selectors = BTreeMap::new();
            for (&id, (_, seed)) in &match_histograms {
                if let Some(geometry) = matches.get(&id).and_then(|result| result.as_ref().ok())
                    && let Ok(seed) = seed
                    && let Some(parsed) = match_histogram::parsed_visits(&shape, &mut dag, geometry, seed)
                {
                    scope_coverage.include(&shape, &mut dag, parsed.scopes);
                    parsed_selectors.extend(parsed.selectors);
                }
            }
            let writer_scopes = match_stored.values().filter_map(|result| result.as_ref().ok())
                .flat_map(|proof| proof.scopes.iter().copied())
                .chain(parser_pricing.values().filter_map(|result| result.as_ref().ok())
                    .flat_map(|proof| proof.scopes));
            scope_coverage.include(&shape, &mut dag, writer_scopes);
            scope_coverage.include_writer_members(&shape, &mut dag, self);
            let mut alphabets = fixed_alphabets::derive(&shape, &mut dag, &mut scope_coverage);
            let rows = scanned_cursor::induction::resources::scan_values::Transport::new(&shape);
            alphabets.widths(&rows, &mut dag, &mut scope_coverage, &BTreeMap::new());
            let short_writers: BTreeMap<_, _> = short_windows.iter().filter_map(|(&id, result)| {
                Some((id, writer_resources::direct::short_stream(&shape, &mut dag, id,
                    result.as_ref().ok()?, self, &full_spans, &alphabets)?))
            }).collect();
            scope_coverage.include(&shape, &mut dag, short_writers.values()
                .flat_map(|report| report.scopes.iter().copied()));
            let mut actions = writer_action_coverage::Coverage::default();
            let mut choices = writer_resources::publication::Choices::default();
            for joined in short_writers.values().filter_map(|report| report.result.as_ref().ok()) {
                choices.direct(joined);
                actions.writer(&joined.effects);
            }
            if let Some(report) = &mut report {
                report["short_writers"] = json!(short_writers);
            }
            actions.token_selectors(parsed_selectors);
            for matched in matches.values().filter_map(|result| result.as_ref().ok()) {
                actions.matched_codes(matched);
            }
            for proof in self.header_runs.values().filter_map(|result| result.as_ref().ok()) {
                if let Some((span, result)) = proof.assembled_span(&shape, &self.phases, &mut dag) {
                    actions.assembled_codes(span, result);
                }
            }
            for (seed, boundaries, repeated) in match_entry.values() {
                if let Ok(seed) = seed {
                    actions.include(&seed.actions);
                }
                for (_, proof) in boundaries {
                    if let Ok(proof) = proof {
                        actions.include(&proof.actions);
                    }
                }
                if let Some(Ok(proof)) = repeated {
                    actions.include(&proof.samples.actions);
                    for anchor in &proof.anchors {
                        actions.include(&anchor.actions);
                    }
                    actions.include(&proof.sparse_repeats.actions);
                }
            }
            actions.include_many(match_refills.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(sampled_bounds.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(sampled_complete.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(dense_continuations.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(dense_interiors.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(dense_clipped.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(parser_dispatch.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(parser_pricing.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(wide_resources.values().filter_map(|(proof, _)| proof.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(short_windows.values().filter_map(|result| result.as_ref().ok().map(|proof| &proof.actions)));
            actions.include_many(fills.values().map(|proof| &proof.actions));
            actions.include_many(intervals.values().map(|proof| &proof.allocations));
            actions.include_many(regular.values().map(|proof| &proof.actions));
            actions.include_many(direct.values().filter_map(|result| result.as_ref().ok().map(|p| &p.actions)));
            for joined in direct_writers.values().filter_map(|report| report.result.as_ref().ok()) {
                choices.direct(joined);
                actions.writer(&joined.effects);
            }
            for joined in regular_writers.values().filter_map(|report| report.result.as_ref().ok()) {
                choices.regular(joined);
                actions.writer(&joined.effects);
            }
            actions.include_many(screening.values().map(|proof| &proof.actions));
            actions.include_many(word_scans.values().map(|proof| &proof.actions));
            actions.include_many(short_samples.values().map(|proof| &proof.actions));
            actions.include_many(anchors.values().map(|proof| &proof.actions));
            actions.include_many(sparse_controllers.values().filter_map(|proof| proof.as_ref().ok().map(|proof| &proof.actions)));
            for (proof, prelude) in stored_controllers.values() {
                if let Ok(proof) = proof {
                    actions.include(&proof.actions);
                }
                if let Some(Ok(prelude)) = prelude {
                    actions.include(&prelude.actions);
                }
            }
            for (sampled, parsed) in match_histograms.values() {
                actions.include_many(sampled.as_ref().ok().map(|proof| &proof.actions));
                actions.include_many(parsed.as_ref().ok().map(|proof| &proof.actions));
            }
            for effects in match_writers.values().filter_map(|proof| proof.as_ref().ok()) {
                actions.writer(effects);
            }
            for matched in match_stored.values().filter_map(|proof| proof.as_ref().ok()) {
                actions.include(&matched.actions);
                actions.writer(&matched.effects);
            }
            for literal in literals.values().filter_map(|proof| proof.as_ref().ok()) {
                choices.literal(literal);
                actions.writer(&literal.effects);
            }
            for stored in standalone.iter().filter_map(|proof| proof.as_ref().ok()) {
                choices.stored(stored);
                actions.writer(&stored.effects);
            }
            for span in full_spans.values() {
                actions.writer(&span.effects);
            }
            for publication in publications.values().filter_map(|proof| proof.as_ref().ok()) {
                actions.publication(publication);
            }
            let mut assessment = actions.assess(
                &shape, guards, &mut scope_coverage, &mut dag, &self.phase_reads(), &self.phase_writes(), alphabets, self, &intervals, &fills, &direct_writers, choices,
            );
            if let Some(report) = &mut report {
                // The fixed-entry refusal may describe a loop this writer
                // already covers. Report its own first missing obligation.
                if let Some((site, operation)) = assessment.first_uncovered() {
                    report["writer_source_refusal"] = json!({
                        "site": site, "operation": operation,
                        "reason": "production writer lacks a proof for this action",
                    });
                }
                report["writer_action_coverage"] = assessment.report();
                report["writer_scope_coverage"] = json!({
                    "budgets": scope_coverage,
                    "uncovered": scope_coverage.uncovered(&shape),
                });
            }
            let mut joined = publications.values().filter_map(|result| result.as_ref().ok());
            use writer_resources::publication::Publication;
            let binding = match (joined.next(), joined.next(), assessment.publication.take()) {
                (Some(publication), None, None) => Some(Publication::Shared(*publication)),
                (None, None, Some(Ok(publication))) => Some(Publication::Independent(publication)),
                _ => None,
            };
            if let Some(publication) = binding {
                match production_writer::Full::derive(&shape, &mut dag, &scope_coverage, assessment, publication) {
                    Ok(writer) => complete = Some(writer),
                    Err((site, reason)) => {
                        if let Some(report) = &mut report {
                            report["writer_source_refusal"] = json!({ "site": site, "reason": reason });
                        }
                    }
                }
            }
        }
        if let Some(report) = report {
            report["writer_resources"] = json!({
                "literal": literals, "standalone_stored": standalone, "full_span_stored": full_spans, "match_blocks": matches,
                "short_windows": short_windows, "grid_intervals": intervals, "history_fills": fills, "direct_windows": direct, "direct_writers": direct_writers,
                "regular_blocks": regular, "regular_writers": regular_writers,
                "match_entry": match_entry, "match_output": match_outputs,
                "match_stored": match_stored, "match_writers": match_writers, "match_histograms": match_histograms,
                "publications": publications,
                "match_refills": match_refills, "sampled_bounds": sampled_bounds,
                "sampled_complete": sampled_complete, "dense_continuations": dense_continuations,
                "wide_resources": wide_resources, "dense_interiors": dense_interiors,
                "dense_clipped": dense_clipped, "parser_dispatch": parser_dispatch,
                "parser_pricing": parser_pricing,
                "screening": screening, "word_scans": word_scans, "short_samples": short_samples, "repeated_anchors": anchors,
                "stored_controllers": stored_controllers, "sparse_controllers": sparse_controllers,
                "expressions": dag.records(), "selected_code": "pending",
            });
        }
        complete.map(|writer| ReducedWriter::complete(writer, dag))
    }

    fn production_scan(
        &self,
        facts: &Facts<'_>,
        frames: &super::BufferFrames,
    ) -> Option<super::production_entry::ProductionEntry> {
        let mut scans = self.scanned_cursors.iter();
        let (&id, step) = scans.next()?;
        if scans.next().is_some() {
            return None;
        }
        let bounds = self.phase_scopes(facts);
        let phase_writes = self.phase_writes();
        let members = ResourceMembers {
            tables: &self.decisions, tallies: &self.tallies, phase_scopes: &bounds,
            phase_writes: &phase_writes,
            lengths: &self.huffman_lengths,
            canonical_words: &self.huffman_canonical,
            phases: &self.phases,
            precode: &self.header_precode,
            header_runs: &self.header_runs,
        };
        let frames = super::buffer_frames(facts, frames).as_ref().ok()?;
        let inventory = step.resource_facts(facts, Some(frames), id, &members)?;
        super::production_scan::ScanCertificate::admit(inventory, facts.plan())
    }

    fn phase_scopes(&self, facts: &Facts<'_>) -> BTreeMap<u32, member_scopes::Scope> {
        (0..facts.plan().iterations().len()).filter_map(|id| {
            let id = id as u32;
            Some((id, member_scopes::derive(self, id)?))
        }).collect()
    }

    fn phase_reads(&self) -> BTreeSet<Site> {
        let gathers = self.phase_gathers.values().filter_map(|proof| Some(proof.as_ref().ok()?.read));
        let trees = self.huffman_trees.values().filter_map(|proof| proof.as_ref().ok())
            .flat_map(|proof| proof.read_sites.iter().copied());
        let lengths = self.huffman_lengths.values().flat_map(|proof| {
            proof.read_sites.iter().copied().chain([proof.clamp.read])
        });
        let widths = self.huffman_widths.values().map(|proof| proof.symbols.read);
        let starts = self.huffman_starts.values().flat_map(|proof| proof.reads);
        let canonical = self.huffman_canonical.values().flat_map(|proof| proof.reads.iter().copied());
        let trims = self.huffman_trims.values().map(|proof| proof.read);
        gathers.chain(trees).chain(lengths).chain(widths).chain(starts).chain(canonical).chain(trims).collect()
    }

    fn phase_writes(&self) -> BTreeMap<Site, (CompactPortKind, u64)> {
        let gather = self.phase_gathers.values().filter_map(|proof| {
            let proof = proof.as_ref().ok()?;
            Some((proof.write, proof.copy_bytes))
        });
        let sort = self.phase_sorts.values().filter_map(|proof| proof.replacement);
        let trees = self.huffman_trees.values().filter_map(|proof| proof.as_ref().ok())
            .flat_map(|proof| proof.writes.iter().map(|&site| (site, proof.copy_bytes)));
        let lengths = self.huffman_lengths.values().flat_map(|proof| {
            proof.writes.into_iter().filter_map(|(site, copied, width)| {
                let kind = match width {
                    4 => CompactPortKind::U32Row,
                    8 => CompactPortKind::U64Row,
                    _ => return None,
                };
                Some((site, (kind, copied)))
            })
        });
        let widths = self.huffman_widths.values()
            .map(|proof| (proof.symbols.write, proof.symbols.copy_bytes));
        let starts = self.huffman_starts.values()
            .map(|proof| (proof.write, proof.initializer.maximum_copy_bytes_per_push));
        let canonical = self.huffman_canonical.values().flat_map(|proof| proof.writes);
        let tokens = self.header_runs.values().filter_map(|proof| proof.as_ref().ok())
            .flat_map(|proof| {
                let tokens = proof.writes.into_iter().zip(
                    proof.initializers.iter().map(|row| row.maximum_copy_bytes_per_push),
                );
                // The largest phase row for a width-one code is the literal alphabet.
                let degenerate = proof.codes.degenerate_writes.map(|site| (site, proof.codes.prefix_copy_bytes));
                tokens.chain(degenerate)
            });
        gather
            .chain(sort)
            .chain(trees)
            .chain(widths)
            .chain(starts)
            .chain(canonical)
            .chain(tokens)
            .map(|(site, copied)| (site, (CompactPortKind::U32Row, copied)))
            .chain(lengths)
            .collect()
    }

    pub(super) fn derive(facts: &Facts<'_>, frames: &super::BufferFrames) -> Option<Self> {
        let plan = facts.plan();
        let mut writes = BTreeMap::<u32, Vec<u32>>::new();
        let parents: BTreeSet<_> = plan
            .iterations()
            .iter()
            .filter(|i| facts.is_reachable(i.as_ref().header()) == Ok(true))
            .filter_map(|i| i.as_ref().parent())
            .collect();
        let mut reads = BTreeMap::<u32, Vec<u32>>::new();
        let mut history_writes = BTreeMap::<u32, Vec<u32>>::new();
        for (site, block) in plan.blocks().iter().enumerate() {
            let site = site as u32;
            if let Some(id) = block.iteration()
                && matches!(plan.iterations()[id as usize], Loop::Tail(_))
                && let Action::LibraryCall {
                    template, operands, ..
                } = block.action()
                && matches!(
                    template.primitive(),
                    Primitive::MatrixScalarAccess | Primitive::MatrixIndexedReplace
                )
                && let Some(&row) = operands.first()
                && facts.is_reachable(site) == Ok(true)
            {
                let layout = admission::LayoutDomain::UnsignedRows
                    .row(plan.values()[row.get() as usize].definition().body());
                match (template.primitive(), layout) {
                    (Primitive::MatrixIndexedReplace, Some(CompactPortKind::U8))
                        if !parents.contains(&id) => writes.entry(id).or_default().push(site),
                    (Primitive::MatrixScalarAccess, Some(CompactPortKind::U8)) =>
                        reads.entry(id).or_default().push(site),
                    (Primitive::MatrixIndexedReplace, Some(CompactPortKind::U32Row))
                        if !parents.contains(&id) => history_writes.entry(id).or_default().push(site),
                    _ => {}
                }
            }
        }
        let mut shape = Shape::new(facts, None);
        let phases = phases::derive(&shape);
        if writes.is_empty() && reads.is_empty() && history_writes.is_empty() && phases.is_empty() {
            return None;
        }
        let reducers: Vec<_> = reads
            .iter()
            .filter_map(|(&id, sites)| {
                let Loop::Tail(tail) = &plan.iterations()[id as usize] else {
                    unreachable!()
                };
                (!parents.contains(&id)
                    && !writes.contains_key(&id)
                    && (!writes.is_empty()
                        || shape.kind(plan.outputs()[0].value()) == Some(Kind::U64))
                    && reduction::candidate(&shape, id, tail, sites))
                .then_some(id)
            })
            .collect();
        let mut tally_writes = BTreeMap::new();
        history_writes.retain(|&id, sites| {
            let Loop::Tail(tail) = &plan.iterations()[id as usize] else { return false };
            if repeat_scan::candidate(&shape, id, tail) {
                true
            } else {
                if reads.contains_key(&id) && tally::candidate(&shape, id, tail) {
                    tally_writes.insert(id, std::mem::take(sites));
                }
                false
            }
        });
        if writes.is_empty() && reducers.is_empty() && history_writes.is_empty() && tally_writes.is_empty() && phases.is_empty() {
            return None;
        }
        if !writes.is_empty() || !history_writes.is_empty() || !tally_writes.is_empty() || !phases.is_empty() {
            shape.frames = super::buffer_frames(facts, frames).as_ref().ok();
        }
        let phase_gathers = phase_gather::derive(&shape, &phases);
        let phase_sorts = phase_sort::derive(&shape, &phase_gathers);
        let huffman_trees = huffman_tree::derive(&shape, &phase_gathers, &phase_sorts);
        let huffman_lengths = huffman_lengths::derive(&shape, &phases, &huffman_trees);
        let huffman_widths = huffman_widths::derive(&shape, &huffman_lengths, &phases);
        let huffman_starts = huffman_codes::derive(&shape, &huffman_lengths, &phases);
        let huffman_canonical = huffman_codes::canonical(&shape, &huffman_lengths, &huffman_starts, &huffman_widths, &phases);
        let huffman_trims = huffman_codes::trim_suffixes(&shape, &phases);
        // A codeword update is a distinct two-row operation. The generic
        // byte tally candidate sees its guarded byte lookup and U32 writes.
        tally_writes.retain(|id, _| !huffman_canonical.contains_key(id));
        let header_runs = header_runs::derive(
            &shape, &phases, &huffman_canonical, &huffman_trims, &phase_gathers, &phase_sorts,
        );
        let header_precode = header_runs::precode::derive(&shape, &phases, &header_runs);
        let header_prices = header_runs::pricing::derive(&shape);
        let stored_writers = stored_writer::derive(&shape);
        let literal_quads = literal_quad::derive(&shape, &stored_writers, &phases, &header_runs);
        let buffer_calls = facts.unsigned_buffer_calls();
        let decisions: BTreeMap<_, _> = writes
            .into_iter()
            .map(|(id, sites)| {
                let Loop::Tail(tail) = &plan.iterations()[id as usize] else {
                    unreachable!()
                };
                let decision = match sites.as_slice() {
                    &[site] => prove(&shape, id, tail, site, &buffer_calls, &reads),
                    [first, second, ..] => match shape.tail_paths(id, tail, Some(*first)) {
                        Err(error) => Err(error),
                        Ok(_) => Err((
                            *second,
                            "checked byte-table Tail requires one indexed write site",
                        )),
                    },
                    [] => unreachable!(),
                };
                (
                    id,
                    match decision {
                        Ok(proof) => Decision::Certified(proof),
                        Err(error) => Decision::Refused(error),
                    },
                )
            })
            .collect();
        let reductions = reducers
            .into_iter()
            .map(|id| {
                let Loop::Tail(tail) = &plan.iterations()[id as usize] else {
                    unreachable!()
                };
                let proof = reduction::prove(&shape, id, tail, &reads[&id], &decisions);
                (id, proof)
            })
            .collect();
        let scanned_cursors = plan
            .iterations()
            .iter()
            .enumerate()
            .filter_map(|(id, loop_)| {
                let Loop::Tail(tail) = loop_ else { return None };
                let id = id as u32;
                if tail.parent().is_none() || facts.is_reachable(tail.header()) != Ok(true) {
                    return None;
                }
                scanned_cursor::Step::extract(&shape, id, tail).map(|cursor| (id, cursor))
            })
            .collect();
        let repeat_scans = history_writes.into_iter().map(|(id, sites)| {
            let Loop::Tail(tail) = &plan.iterations()[id as usize] else { unreachable!() };
            let result = match sites.as_slice() {
                &[write] => repeat_scan::prove(&shape, id, tail, write),
                &[_, extra, ..] => Err((extra, "checked history scan requires one indexed write")),
                [] => unreachable!(),
            };
            (id, result)
        }).collect();
        let tallies = tally_writes.into_iter().map(|(id, sites)| {
            let Loop::Tail(tail) = &plan.iterations()[id as usize] else { unreachable!() };
            let result = match sites.as_slice() {
                &[write] => tally::prove(&shape, id, tail, write),
                &[_, extra, ..] => Err((extra, "checked byte tally requires one indexed write")),
                [] => unreachable!(),
            };
            (id, result)
        }).collect();
        let header_item_writers = header_runs::writer::derive(
            &shape, &phases, &header_runs, &huffman_canonical, &huffman_widths, &huffman_lengths,
        );
        let header_length_writers = header_runs::precode::writer::derive(
            &shape, &phases, &header_precode, &header_item_writers,
        );
        let (literal_terminals, literal_prefixes) = literal_terminal::derive(
            &shape, &literal_quads, &stored_writers, &header_length_writers,
        );
        Some(Self {
            decisions,
            reductions,
            scanned_cursors,
            phases,
            phase_gathers,
            phase_sorts,
            huffman_trees,
            header_item_writers,
            header_length_writers,
            huffman_lengths,
            huffman_widths,
            huffman_starts,
            huffman_canonical,
            huffman_trims,
            header_runs,
            header_precode,
            header_prices,
            stored_writers,
            literal_quads,
            literal_terminals,
            literal_prefixes,
            repeat_scans,
            tallies,
            consumed: BTreeSet::new(),
            outstanding: Vec::new(),
            first_outstanding: None,
        })
    }

    pub(super) fn admit(&mut self, facts: &Facts<'_>) -> Result<FixedEntry, NativeCompileError> {
        let plan = facts.plan();
        let header_searches: BTreeSet<_> = self.header_runs.values()
            .filter_map(|result| Some(result.as_ref().ok()?.search.iteration))
            .collect();
        for (id, loop_) in plan.iterations().iter().enumerate() {
            let id = id as u32;
            let Loop::Tail(tail) = loop_ else { continue };
            if facts.is_reachable(tail.header()) != Ok(true) {
                continue;
            }
            if let Some(writer) = self.header_length_writers.get(&id) {
                self.outstanding.push((writer.flush_appends[0], "checked dynamic header needs an initialized prefix bound for both flush copies and publication"));
                continue;
            }
            if let Some(writer) = self.header_item_writers.get(&id) {
                self.outstanding.push((writer.append, "checked dynamic header item needs an initialized prefix bound for copies and publication"));
                continue;
            }
            if let Some(result) = self.header_runs.get(&id) {
                match result {
                    Ok(_) => { self.consumed.insert(id); }
                    Err(reason) => self.outstanding.push(*reason),
                }
                continue;
            }
            if header_searches.contains(&id)
                || self.header_precode.contains_key(&id)
                || self.header_prices.contains_key(&id)
            {
                self.consumed.insert(id);
                continue;
            }
            if let Some(terminal) = self.literal_terminals.get(&id) {
                self.outstanding.push((terminal.final_flush, "checked literal terminal needs selected copy and publication accounting"));
                continue;
            }
            if let Some(quad) = self.literal_quads.get(&id) {
                let missing = if self.literal_terminals.contains_key(&quad.parent) {
                    (quad.append, "checked literal writer needs selected prefix-copy accounting")
                } else {
                    (quad.next_prefix_append, "checked literal writer needs the token terminal, final flush and initialized output prefix bounds")
                };
                self.outstanding.push(missing);
                continue;
            }
            if let Some(stored) = self.stored_writers.get(&id) {
                let (site, reason) = stored.outstanding();
                let reason = if self.literal_prefixes.contains_key(&stored.parent) {
                    "checked stored block needs selected copy and publication accounting against the initialized prefix bound"
                } else { reason };
                self.outstanding.push((site, reason));
                continue;
            }
            if let Some(reduction) = self.reductions.get(&id) {
                match reduction {
                    Ok(_) => {
                        self.consumed.insert(id);
                    }
                    Err(reason) => self.outstanding.push(*reason),
                }
                continue;
            }
            if let Some(scan) = self.repeat_scans.get(&id) {
                match scan {
                    Ok(_) => { self.consumed.insert(id); }
                    Err(reason) => self.outstanding.push(*reason),
                }
                continue;
            }
            if let Some(tally) = self.tallies.get(&id) {
                match tally {
                    Ok(_) => { self.consumed.insert(id); }
                    Err(reason) => self.outstanding.push(*reason),
                }
                continue;
            }
            if let Some(phase) = self.phases.get(&id) {
                match phase {
                    Ok(_) => { self.consumed.insert(id); }
                    Err(reason) => self.outstanding.push(*reason),
                }
                continue;
            }
            if let Some(gather) = self.phase_gathers.get(&id) {
                match gather {
                    Ok(_) => { self.consumed.insert(id); }
                    Err(reason) => self.outstanding.push(*reason),
                }
                continue;
            }
            if let Some(tree) = self.huffman_trees.get(&id) {
                match tree {
                    Ok(_) => { self.consumed.insert(id); }
                    Err(reason) => self.outstanding.push(*reason),
                }
                continue;
            }
            if self.huffman_lengths.contains_key(&id)
                || self.huffman_lengths.values().any(|proof| proof.clamp.tail == id)
            {
                self.consumed.insert(id);
                continue;
            }
            if self.huffman_widths.contains_key(&id)
                || self.huffman_widths.values().any(|proof| proof.symbols.tail == id)
            {
                self.consumed.insert(id);
                continue;
            }
            if self.huffman_starts.contains_key(&id) || self.huffman_canonical.contains_key(&id)
                || self.huffman_trims.contains_key(&id)
            {
                self.consumed.insert(id);
                continue;
            }
            if self.phase_sorts.contains_key(&id) {
                self.consumed.insert(id);
                continue;
            }
            match self.decisions.get(&id) {
                Some(Decision::Certified(_)) => {
                    self.consumed.insert(id);
                }
                Some(Decision::Refused(reason)) => self.outstanding.push(*reason),
                None if self.scanned_cursors.contains_key(&id) => {
                    self.outstanding.push((tail.header(), self.scanned_cursors[&id].outstanding()));
                }
                None if tail.parent().is_some() => self.outstanding.push((
                    tail.header(),
                    "checked entry still requires a proof for an enclosing or sibling nested Tail",
                )),
                None => {}
            }
        }
        let admission = match self.outstanding.first().copied() {
            Some(first) => Err(first),
            None => FixedEntry::derive(facts, self),
        };
        admission.map_err(|(site, reason)| {
            self.first_outstanding = Some((site, reason));
            refuse(plan, site as usize, reason)
        })
    }

    pub(super) fn report(&self, facts: &Facts<'_>, frames: &super::BufferFrames, entry: Option<&FixedEntry>) -> serde_json::Value {
        use serde_json::json;
        let origin = |site: u32| facts.plan().blocks()[site as usize].origin();
        let rows: Vec<_> = self.decisions.iter().map(|(&id, decision)| match decision {
            Decision::Certified(proof) => json!({
                "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
                "source":origin(proof.header), "write_source":origin(proof.write),
                "offset_source":origin(proof.offset_add), "proof":proof,
            }),
            Decision::Refused((site, reason)) => json!({
                "iteration":id, "status":"refused", "site":site, "source":origin(*site), "reason":reason,
            }),
        }).collect();
        let reductions: Vec<_> = self.reductions.iter().map(|(&id, result)| match result {
            Ok(proof) => json!({
                "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
                "source":origin(proof.header), "proof":proof,
            }),
            Err((site, reason)) => json!({
                "iteration":id, "status":"refused", "site":site, "source":origin(*site), "reason":reason,
            }),
        }).collect();
        let repeat_scans: Vec<_> = self.repeat_scans.iter().map(|(&id, decision)| match decision {
            Ok(proof) => json!({
                "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
                "source":origin(proof.header), "proof":proof,
            }),
            Err((site, reason)) => json!({
                "iteration":id, "status":"refused", "site":site, "source":origin(*site), "reason":reason,
            }),
        }).collect();
        let tallies: Vec<_> = self.tallies.iter().map(|(&id, decision)| match decision {
            Ok(proof) => json!({
                "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
                "source":origin(proof.header), "proof":proof,
            }),
            Err((site, reason)) => json!({
                "iteration":id, "status":"refused", "site":site, "source":origin(*site), "reason":reason,
            }),
        }).collect();
        let phases: Vec<_> = self.phases.iter().map(|(&id, decision)| match decision {
            Ok(proof) => json!({
                "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
                "source":origin(proof.header), "proof":proof,
            }),
            Err((site, reason)) => json!({
                "iteration":id, "status":"refused", "site":site, "source":origin(*site), "reason":reason,
            }),
        }).collect();
        let phase_gathers: Vec<_> = self.phase_gathers.iter().map(|(&id, decision)| match decision {
            Ok(proof) => json!({
                "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
                "source":origin(proof.header), "proof":proof,
            }),
            Err((site, reason)) => json!({
                "iteration":id, "status":"refused", "site":site, "source":origin(*site), "reason":reason,
            }),
        }).collect();
        let phase_sorts: Vec<_> = self.phase_sorts.iter().map(|(&id, proof)| json!({
            "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
            "source":origin(proof.header), "proof":proof,
        })).collect();
        let huffman_trees: Vec<_> = self.huffman_trees.iter().map(|(&id, decision)| match decision {
            Ok(proof) => json!({
                "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
                "source":origin(proof.header), "proof":proof,
            }),
            Err((site, reason)) => json!({
                "iteration":id, "status":"refused", "site":site, "source":origin(*site), "reason":reason,
            }),
        }).collect();
        let huffman_lengths: Vec<_> = self.huffman_lengths.iter().map(|(&id, proof)| json!({
            "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
            "clamp_consumed":self.consumed.contains(&proof.clamp.tail),
            "source":origin(proof.header), "proof":proof,
        })).collect();
        let huffman_widths: Vec<_> = self.huffman_widths.iter().map(|(&id, proof)| json!({
            "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
            "symbols_consumed":self.consumed.contains(&proof.symbols.tail),
            "source":origin(proof.header), "proof":proof,
        })).collect();
        let huffman_starts: Vec<_> = self.huffman_starts.iter().map(|(&id, proof)| json!({
            "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
            "source":origin(proof.header), "proof":proof,
        })).collect();
        let huffman_canonical: Vec<_> = self.huffman_canonical.iter().map(|(&id, proof)| json!({
            "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
            "source":origin(proof.header), "proof":proof,
        })).collect();
        let huffman_trims: Vec<_> = self.huffman_trims.iter().map(|(&id, proof)| json!({
            "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
            "source":origin(proof.header), "proof":proof,
        })).collect();
        let obligation = |(site, reason)| {
            let backedge = facts
                .plan()
                .iterations()
                .iter()
                .find(|loop_| loop_.as_ref().header() == site)
                .map(|loop_| [loop_.as_ref().latch(), site]);
            json!({"site":site, "source":origin(site), "reason":reason, "backedge":backedge})
        };
        let outstanding: Vec<_> = self.outstanding.iter().copied().map(obligation).collect();
        let mut report = json!({"regions":rows, "reductions":reductions, "scanned_cursors":self.scanned_cursors,
            "repeat_scans":repeat_scans, "tallies":tallies, "phases":phases, "phase_gathers":phase_gathers, "phase_sorts":phase_sorts, "huffman_trees":huffman_trees, "huffman_lengths":huffman_lengths, "huffman_widths":huffman_widths, "huffman_starts":huffman_starts, "huffman_canonical":huffman_canonical, "huffman_trims":huffman_trims, "uncertified_nested_regions":outstanding,
            "first_outstanding":self.first_outstanding.map(obligation),
            "whole_entry":entry.map_or_else(
                || json!({"ownership_composition":"pending", "branch_composition":"pending",
                          "parent_activations":"pending where nested", "selected_code":"not reached"}),
                FixedEntry::report,
            )});
        if !self.header_length_writers.is_empty() {
            report["huffman_header_length_writers"] = json!(
                self.header_length_writers.iter().map(|(&id, proof)| json!({
                    "iteration":id,
                    "status":"certified_local",
                    "consumed":false,
                    "source":origin(proof.header),
                    "proof":proof,
                })).collect::<Vec<_>>()
            );
        }
        if !self.header_item_writers.is_empty() {
            report["huffman_header_item_writers"] = json!(
                self.header_item_writers.iter().map(|(&id, proof)| json!({
                    "iteration":id,
                    "status":"certified_local",
                    "consumed":false,
                    "source":origin(proof.header),
                    "proof":proof,
                })).collect::<Vec<_>>()
            );
        }
        if !self.scanned_cursors.is_empty() {
            let phase_scopes = self.phase_scopes(facts);
            let phase_writes = self.phase_writes();
            let members = ResourceMembers {
                tables: &self.decisions, tallies: &self.tallies, phase_scopes: &phase_scopes,
                phase_writes: &phase_writes,
                lengths: &self.huffman_lengths,
                canonical_words: &self.huffman_canonical,
                phases: &self.phases,
                precode: &self.header_precode,
                header_runs: &self.header_runs,
            };
            let buffer_frames = super::buffer_frames(facts, frames).as_ref().ok();
            let resource_inventory: BTreeMap<_, _> = self.scanned_cursors.iter()
                .filter_map(|(&id, step)| Some((id, step.resource_inventory(facts, buffer_frames, id, &members)?)))
                .collect();
            report["production_resources"] = json!(resource_inventory);
        }
        self.writer_resources(facts, frames, Some(&mut report));
        if !self.header_runs.is_empty() {
            report["huffman_header_runs"] = json!(
                self.header_runs.iter().map(|(&id, decision)| match decision {
                    Ok(proof) => json!({
                        "iteration":id, "status":"certified", "consumed":self.consumed.contains(&id),
                        "search_consumed":self.consumed.contains(&proof.search.iteration),
                        "source":origin(proof.header), "proof":proof,
                    }),
                    Err((site, reason)) => json!({
                        "iteration":id, "status":"refused", "site":site, "source":origin(*site), "reason":reason,
                    }),
                }).collect::<Vec<_>>()
            );
        }
        if !self.header_precode.is_empty() {
            report["huffman_header_precode"] = json!(
                self.header_precode.iter().map(|(&id, proof)| json!({
                    "iteration":id,
                    "status":"certified",
                    "consumed":self.consumed.contains(&id),
                    "source":origin(proof.header),
                    "proof":proof,
                })).collect::<Vec<_>>()
            );
        }
        if !self.header_prices.is_empty() {
            report["huffman_header_prices"] = json!(
                self.header_prices.iter().map(|(&id, proof)| json!({
                    "iteration":id,
                    "status":"certified",
                    "consumed":self.consumed.contains(&id),
                    "source":origin(proof.header),
                    "proof":proof,
                })).collect::<Vec<_>>()
            );
        }
        if !self.literal_terminals.is_empty() {
            report["literal_token_terminals"] = json!(
                self.literal_terminals.iter().map(|(&id, proof)| json!({
                    "iteration":id, "status":"certified_local", "consumed":false,
                    "source":origin(proof.header), "proof":proof,
                })).collect::<Vec<_>>()
            );
        }
        if !self.literal_prefixes.is_empty() {
            report["literal_output_prefixes"] = json!(
                self.literal_prefixes.iter().map(|(&id, proof)| json!({
                    "iteration":id, "status":"certified_local", "consumed":false,
                    "source":origin(proof.header), "proof":proof,
                })).collect::<Vec<_>>()
            );
        }
        if !self.literal_quads.is_empty() {
            report["literal_quad_writers"] = json!(
                self.literal_quads.iter().map(|(&id, proof)| json!({
                    "iteration":id,
                    "status":"certified_local",
                    "consumed":false,
                    "source":origin(proof.header),
                    "proof":proof,
                })).collect::<Vec<_>>()
            );
        }
        if !self.stored_writers.is_empty() {
            report["stored_block_writers"] = json!(
                self.stored_writers.iter().map(|(&id, proof)| json!({
                    "iteration":id,
                    "status":"certified_local",
                    "consumed":false,
                    "source":origin(proof.header),
                    "proof":proof,
                })).collect::<Vec<_>>()
            );
        }
        report
    }
}

fn prove(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    write: u32,
    buffers: &[Option<mech_engine::native_artifact::NativeUnsignedBufferCall>],
    reads: &BTreeMap<u32, Vec<u32>>,
) -> Result<Proof, Missing> {
    let header = tail.header();
    let paths = shape.tail_paths(id, tail, Some(write))?;
    let terminal = &paths.terminal;
    let [read, fallback] = &paths.active;
    let (rank, cap) = paths.rank;
    let fail = || (header, PROGRESS);
    let cursor_lane = shape.lane(tail.carrier(), rank).ok_or_else(fail)?;
    let cap_lane = shape.lane(tail.carrier(), cap).ok_or_else(fail)?;
    let seed = shape
        .pack(tail.seed(), tail.initialize())
        .ok_or_else(fail)?;
    if shape.u64(*seed.get(cursor_lane as usize).ok_or_else(fail)?) != Some(0) {
        return Err(fail());
    }
    let max = shape
        .upper_cap(
            *seed.get(cap_lane as usize).ok_or_else(fail)?,
            tail.parent(),
            tail.initialize(),
        )
        .ok_or((
            tail.initialize(),
            "checked byte-table Tail requires a finite invariant call-site cap",
        ))?;
    let visits = max.checked_add(1).ok_or_else(fail)?;

    let Action::LibraryCall {
        operands,
        output: updated,
        ..
    } = shape.action(write)
    else {
        unreachable!()
    };
    let &[row, mark, selector] = operands.as_ref() else {
        return Err((write, OWNER));
    };
    if shape.kind(mark) != Some(Kind::U8) {
        return Err((write, OWNER));
    }
    let row_lane = shape.lane(tail.carrier(), row).ok_or((write, OWNER))?;
    let initializer =
        shape.initializer(*seed.get(row_lane as usize).ok_or((write, OWNER))?, tail)?;
    let read_test = paths.read_test.ok_or((header, READ))?;
    let (input, start, offset_add) =
        shape.read_and_fallback(read, fallback, read_test, rank, write, selector)?;
    // Widening U8 (or the zero fallback), then adding one, gives the exact
    // index domain without consulting either input payload or row capacity.
    let selector_upper_bound = u64::from(u8::MAX) + 1;
    if initializer.yields < selector_upper_bound {
        return Err((write, WRITE));
    }

    let input_lane = shape.lane(tail.carrier(), input).ok_or((write, READ))?;
    let start_lane = shape
        .lane(tail.carrier(), start)
        .ok_or((offset_add, READ))?;
    let roles = [row_lane, input_lane, start_lane, cap_lane, cursor_lane];
    if seed.len() != roles.len()
        || roles.iter().copied().collect::<BTreeSet<_>>().len() != roles.len()
    {
        return Err((header, OWNER));
    }
    let loan = shape
        .borrowed_row(seed[input_lane as usize], tail.initialize())
        .ok_or((header, READ))?;
    let mut increment = None;
    for path in &paths.active {
        let next = shape.path_pack(path, tail.next()).ok_or_else(fail)?;
        if next.len() != seed.len() || !path.contains(&write) {
            return Err((write, OWNER));
        }
        for (lane, value) in [(input_lane, input), (start_lane, start), (cap_lane, cap)] {
            if shape.resolve(path, next[lane as usize]) != value {
                return Err((tail.latch(), PROGRESS));
            }
        }
        let step = shape.resolve(path, next[cursor_lane as usize]);
        let (site, args) = shape.scalar_in(path, step, Op::U64Add).ok_or_else(fail)?;
        if !shape.plus_one(args, rank) || increment.replace(site).is_some_and(|old| old != site) {
            return Err((site, PROGRESS));
        }
        if shape.resolve(path, next[row_lane as usize]) != *updated {
            return Err((tail.latch(), OWNER));
        }
    }
    if terminal.contains(&write)
        || shape.resolve(terminal, tail.returned()) != row
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output })
            if (*source, *output) == (tail.returned(), tail.result()))
    {
        return Err((tail.finish(), OWNER));
    }
    let first_use_sites = shape.first_uses(tail.result(), tail.exit());
    let first_use = (first_use_sites.len() == 1).then(|| *first_use_sites.first().unwrap());
    let mut consumers = Vec::new();
    let mut consuming_reads = BTreeSet::new();
    let public_output = shape
        .facts
        .read_roles(tail.result())
        .map_err(|e| (tail.exit(), e))?
        .iter()
        .any(|role| matches!(role, Read::Output(_)));
    for (&id, sites) in reads {
        let Loop::Tail(consumer) = &shape.plan().iterations()[id as usize] else {
            unreachable!()
        };
        if let Some(sites) = shape.attributed_reads(consumer, tail.result(), tail.exit(), sites) {
            consumers.push(id);
            consuming_reads.extend(sites);
        }
    }
    let buffer = buffers
        .get(write as usize)
        .and_then(Option::as_ref)
        .ok_or((write, OWNER))?;
    if buffer.source() != Some(row) {
        return Err((write, OWNER));
    }
    let bytes = initializer.yields;
    Ok(Proof {
        tail: id,
        parent: tail.parent(),
        initialize: tail.initialize(),
        header,
        backedge: [tail.latch(), header],
        exit: tail.exit(),
        seed: 0,
        cursor_lane,
        cap_lane,
        start_lane,
        cap: max,
        guard_branches: paths.branches,
        increment: increment.expect("two checked active paths"),
        initializer,
        row_lane,
        carrier_frame: shape.frames.and_then(|frames| frames.slot(tail.carrier())),
        row,
        input: loan,
        offset_add,
        write,
        selector_upper_bound,
        returned: tail.returned(),
        result: tail.result(),
        downstream: Downstream {
            first_use,
            first_use_sites,
            tail_consumers: consumers,
            consuming_read_sites: consuming_reads,
            public_output,
        },
        owner_retirement_candidates: buffer.owned_source_slots().to_vec(),
        work: Work {
            active_visits: max,
            active_writes: max,
            terminal_visits: 1,
            terminal_writes: 0,
            maximum_active_body_sites: read.len().max(fallback.len()),
            terminal_body_sites: terminal.len(),
            total_visits: visits,
            maximum_copy_bytes_per_write: bytes,
            maximum_total_write_copy_bytes: bytes
                .checked_mul(max)
                .ok_or((write, "checked byte-table copy bound overflows"))?,
            maximum_write_backing_allocations: max,
            write_allocation_extent: "retained initializer capacity, with the current owner live until funded replacement",
            selected_machine_work: None,
            parent_activations: None,
        },
    })
}
