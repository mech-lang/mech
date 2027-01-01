//! Compose amortized scan visits from the production caller, cache and slide
//! proofs. The selected code still needs a complete effect and owner ledger.

use super::super::super::{
    Branch, Decision, Facts, Kind, ResourceMembers, Scalar, Term, Value as SourceValue, admission,
    huffman_tree::binary, member_scopes,
    latest_write::{Place, Resolver},
    Action, header_runs, shapes::Initializer, stored_writer,
};
use super::{Caller, CompactPortKind, Loop, Op, Primitive, Production, Shape, Site, Step, Tail};

#[path = "parse_passes.rs"]
mod parse_passes;
#[path = "parse_path.rs"]
mod parse_path;
#[path = "parse_model.rs"]
mod parse_model;
#[path = "path_matches.rs"]
pub(in crate::native_artifact::program::compact::checked_entry::nested_table) mod path_matches;
#[path = "path_tally.rs"]
mod path_tally;
#[path = "path_lengths.rs"]
mod path_lengths;

#[path = "scan_snapshots.rs"]
mod scan_snapshots;

#[path = "scan_header.rs"]
mod scan_header;
#[path = "scan_header_items.rs"]
mod scan_header_items;
#[path = "scan_payload.rs"]
mod scan_payload;
#[path = "scan_payload_output.rs"]
mod scan_payload_output;
#[path = "scan_payload_width.rs"]
mod scan_payload_width;
#[path = "scan_payload_tail.rs"]
mod scan_payload_tail;
#[path = "scan_writer_extent.rs"]
mod scan_writer_extent;
#[path = "scan_stored_block.rs"]
mod scan_stored_block;

#[path = "scan_values.rs"]
pub(in crate::native_artifact::program::compact::checked_entry::nested_table) mod scan_values;
#[path = "scan_selectors.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod scan_selectors;
#[path = "scan_rows.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod scan_rows;
#[path = "scan_output.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod scan_output;
#[path = "scan_effects.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod scan_effects;
#[path = "scan_inventory.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod scan_inventory;
#[path = "scan_ownership.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod scan_ownership;
#[path = "scan_frame_owners.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod scan_frame_owners;

use scan_effects::{
    BufferChange, Change, Collection as CollectionFamily, Effect, IndexWitness, KnownIndex,
    Lifecycle, PhaseInitialization, Span, Stage,
};
use scan_inventory::{ActionRef, EffectAt, Inventory, Row, Scope};

use crate::native_artifact::program::compact::checked_entry::production_entry::{RowExtent, RowFact, RowVersion};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use crate::native_artifact::program::prepare::{
    collection_progress::{CollectionProgress, range_maximum},
    numeric_phase::clipped_progress::ClippedProgress,
};
use mech_core::{DimensionExpr, SchemaBody};
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeCollectionSource,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Serialize)]
#[serde(tag = "domain", rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum Visits {
    WholeCall { expression: Expr },
    PerActivation { maximum: u64 },
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Extents {
    input_port: usize,
    input_elements: Expr,
    minimum_nonterminal_advance: Option<u64>,
    cache_elements: Expr,
    cache_bytes: Expr,
    table_elements: u64,
    table_bytes: u64,
    rebases: Expr,
    carried_entries: Expr,
}

struct Bounds {
    graph: WorkDag,
    extents: Extents,
    loops: BTreeMap<u32, Visits>,
    cache_reads: [Site; 3],
    path_cache_reads: BTreeMap<Site, IndexWitness>,
    path_node_reads: BTreeMap<Site, NodeRead>,
    path_node_origins: BTreeSet<u32>,
    certified_reads: BTreeMap<Site, (CompactPortKind, u64, IndexWitness)>,
    payload_input_reads: BTreeSet<Site>,
    cache_replacements: [Site; 4],
    cache_collection: u32,
    rebase_collection: u32,
    phase_initializers: BTreeMap<u32, PhaseRow>,
    table_replacements: BTreeSet<Site>,
    table_rows: BTreeSet<u32>,
    table_updates: BTreeSet<Site>,
    counter_updates: BTreeMap<Site, BTreeSet<u32>>,
    observation_snapshots: Vec<scan_snapshots::Proof>,
    scan: u32,
    match_length: Option<scan_selectors::ProvenLimit>,
    prefix_effects: BTreeMap<Site, BufferChange>,
    fixed_rows: BTreeMap<u32, (Site, u64)>,
    bounded_results: BTreeMap<u32, (Site, Expr)>,
    publication_stream: Option<RowVersion>,
    known_rows: BTreeMap<u32, RowFact>,
}

struct PhaseRow {
    finished: RowFact,
    phase: PhaseInitialization,
    copied: Expr,
}

#[derive(Clone, Copy)]
struct NodeRead {
    minimum: u64,
    maximum_selector: u64,
    upper: Option<Expr>,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct IndexedEffect {
    pub initialized: scan_rows::Proof,
    pub selector: RowVersion,
    pub range: scan_selectors::Range,
    pub result: Option<RowVersion>,
    pub copied: Expr,
}

impl IndexedEffect {
    fn report(&self) -> Value {
        json!({
            "access": if self.result.is_some() { "initialized-row-replacement" } else { "initialized-row-read" },
            "row":self.initialized.row.row.value,
            "initialized_elements":self.initialized.row.extent.minimum,
            "element_bytes":self.initialized.row.kind.element_bytes(),
            "maximum_copy_bytes": self.copied,
            "proof":self,
        })
    }
}

fn block_visits(graph: &mut WorkDag, input: Expr, minimum: Option<u64>) -> Option<Expr> {
    let Some(advance) = minimum else { return Some(input) };
    // Every nonterminal position limit is the extended endpoint, since
    // reaching the actual input end prevents reentry. The other possible
    // cuts are bounded by the cache and checkpoint proofs. The terminal
    // block may be shorter. All intervals are disjoint.
    let before_last = graph.with_constant(WorkOp::SaturatingSubtract, input, 1)?;
    let preceding = graph.with_constant(WorkOp::FloorDivide, before_last, advance)?;
    let one = graph.constant(1);
    let visits = graph.binary(WorkOp::Add, preceding, one)?;
    graph.binary(WorkOp::Minimum, input, visits)
}

impl Bounds {
    fn derive(
        production: &Production,
        step: &Step,
        shape: &Shape<'_, '_>,
        scan: u32,
        members: &ResourceMembers<'_>,
    ) -> Option<Self> {
        let caller = production.caller.as_ref()?;
        let allocation = production.allocation.as_ref()?;
        let appends = production.append_budget.as_ref()?;
        let rewind = production.rewind_header_walk.as_ref()?;
        let carry = production.block_carry.as_ref()?;
        let rebase = production.match_table_rebase.as_ref()?.resource_domain()?;
        let cursor = production.cursor_work.as_ref()?;
        let port = shape.plan().inputs().get(caller.public_input)?;
        if !admission::bytes(port.ty().definition().body()) {
            return None;
        }

        let mut graph = WorkDag::default();
        let input = graph.row_length(caller.public_input, CompactPortKind::U8)?;
        let position_cap = graph.constant(allocation.position_cap);
        let positions = graph.binary(WorkOp::Minimum, input, position_cap)?;
        let per_position = graph.constant(allocation.records_per_position);
        let small_cache = graph.binary(WorkOp::Multiply, positions, per_position)?;
        let cache_cap = graph.constant(allocation.capacity_cap);
        let linear_cache = graph.binary(WorkOp::Minimum, small_cache, cache_cap)?;
        let one = graph.constant(1);
        let cache_elements = if allocation.triangular_bound {
            let previous = graph.with_constant(WorkOp::SaturatingSubtract, positions, 1)?;
            let product = graph.binary(WorkOp::Multiply, positions, previous)?;
            let half = graph.with_constant(WorkOp::FloorDivide, product, 2)?;
            let triangular = graph.binary(WorkOp::Add, half, one)?;
            graph.binary(WorkOp::Minimum, linear_cache, triangular)?
        } else {
            linear_cache
        };
        let word = graph.constant(4);
        let cache_bytes = graph.binary(WorkOp::Multiply, cache_elements, word)?;
        let initialization = graph.binary(WorkOp::Add, cache_elements, one)?;
        let before_last = graph.with_constant(WorkOp::SaturatingSubtract, input, 1)?;
        let rebases = graph.with_constant(WorkOp::FloorDivide, before_last, rebase.slide)?;
        let visits_per_rebase = graph.constant(rebase.visits);
        let table_visits = graph.binary(WorkOp::Multiply, rebases, visits_per_rebase)?;

        // Every collected block consumes input. Rewind and copy each have an
        // additional terminal visit on an activation, at most once per block.
        let carry_per_byte = graph.constant(cursor.carry_entries_per_input_byte);
        let carried_entries = graph.binary(WorkOp::Multiply, input, carry_per_byte)?;
        let carry_visits = graph.binary(WorkOp::Add, carried_entries, input)?;
        let rewind_per_byte = graph.constant(cursor.rewind_groups_per_input_byte);
        let rewound_groups = graph.binary(WorkOp::Multiply, input, rewind_per_byte)?;
        let rewind_visits = graph.binary(WorkOp::Add, rewound_groups, input)?;
        let advances_per_byte = graph.constant(cursor.advances_per_input_byte);
        let advances = graph.binary(WorkOp::Multiply, input, advances_per_byte)?;
        let outer = loop_id(shape, caller.outer_backedge)?;
        let minimum_nonterminal_advance = carry.checkpoint_progress
            .zip(path_matches::minimum_cache_span(production, step))
            .map(|(checkpoint, cache)| checkpoint.min(cache).min(caller.maximum_end_extension))
            .filter(|&minimum| minimum > 0);
        let blocks = block_visits(&mut graph, input, minimum_nonterminal_advance)?;
        let (carry_edge, carry_read, carry_write) = carry.resource_sites();
        let domains = [
            (outer, blocks),
            (scan, advances),
            (allocation.initializer.cursor, initialization),
            (loop_id(shape, rebase.backedge)?, table_visits),
            (loop_id(shape, rewind.backedge)?, rewind_visits),
            (loop_id(shape, carry_edge)?, carry_visits),
        ];
        let loops: BTreeMap<_, _> = domains
            .into_iter()
            .map(|(id, expression)| (id, Visits::WholeCall { expression }))
            .collect();
        if loops.len() != domains.len() {
            return None;
        }
        let fixed_rows = members
            .tables
            .values()
            .filter_map(|decision| {
                let Decision::Certified(proof) = decision else {
                    return None;
                };
                Some((proof.result.get(), (proof.exit, proof.initializer.yields)))
            })
            .collect();
        let seed_row = |collection: u32, kind, exact, minimum| {
            let builder = shape.plan().collections().get(collection as usize)?;
            let value = builder.output();
            let row = RowVersion {
                value,
                at: builder.finish(),
            };
            Some((
                value.get(),
                RowFact {
                    row,
                    kind,
                    extent: RowExtent {
                        exact: Some(exact),
                        minimum,
                        upper: exact,
                        reservation: None,
                    },
                },
            ))
        };
        let table_elements = graph.constant(rebase.elements);
        let mut known_rows = BTreeMap::from([
            seed_row(
                rebase.collection,
                CompactPortKind::U16Row,
                table_elements,
                rebase.elements,
            )?,
            seed_row(
                allocation.initializer.collection,
                CompactPortKind::U32Row,
                cache_elements,
                0,
            )?,
        ]);
        let phase_initializers = phase_initializers(shape, &mut graph, members)?;
        known_rows.extend(
            phase_initializers
                .values()
                .map(|phase| (phase.finished.row.value.get(), phase.finished)),
        );
        let table_updates = shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .filter_map(|(site, block)| {
                let Action::LibraryCall {
                    template, output, ..
                } = block.action()
                else {
                    return None;
                };
                (shape.facts.lexical_ancestor(Some(scan), block.iteration())
                    && template.primitive() == Primitive::MatrixIndexedReplace
                    && scan_rows::kind(shape, *output) == Some(CompactPortKind::U16Row))
                .then_some(site as Site)
            })
            .chain([shape
                .plan()
                .collections()
                .get(rebase.collection as usize)?
                .finish()])
            .collect();
        let read = step.cache_read.as_ref()?;
        let match_length = step
            .match_lengths
            .as_ref()
            .filter(|_| read.length_mask == u64::from(u16::MAX))
            .and_then(|_| {
                Some(scan_selectors::ProvenLimit {
                    value: read.length,
                    definition: shape.site(read.length)?,
                    maximum: appends.maximum_length,
                })
            });
        let mut bounds = Self {
            graph,
            extents: Extents {
                input_port: caller.public_input,
                input_elements: input,
                minimum_nonterminal_advance,
                cache_elements,
                cache_bytes,
                table_elements: rebase.elements,
                table_bytes: rebase.bytes,
                rebases,
                carried_entries,
            },
            loops,
            cache_reads: [
                step.cache_read.as_ref()?.site,
                rewind.header_read,
                carry_read,
            ],
            path_cache_reads: BTreeMap::new(),
            path_node_reads: BTreeMap::new(),
            path_node_origins: BTreeSet::new(),
            certified_reads: BTreeMap::new(),
            payload_input_reads: BTreeSet::new(),
            cache_replacements: [
                appends.short,
                appends.long,
                rewind.header_write,
                carry_write,
            ],
            cache_collection: allocation.initializer.collection,
            rebase_collection: rebase.collection,
            phase_initializers,
            table_replacements: rebase.replacements,
            table_rows: rebase.row_values,
            table_updates,
            counter_updates: BTreeMap::new(),
            observation_snapshots: Vec::new(),
            scan,
            match_length,
            prefix_effects: BTreeMap::new(),
            fixed_rows,
            bounded_results: BTreeMap::new(),
            publication_stream: None,
            known_rows,
        };
        bounds.index_counter_updates(shape);
        let _ = bounds.single_byte_output(shape, outer);
        Some(bounds)
    }

    fn index_counter_updates(&mut self, shape: &Shape<'_, '_>) {
        let values = scan_values::Transport::new(shape);
        for (index, block) in shape.plan().blocks().iter().enumerate() {
            let site = index as Site;
            if !shape
                .facts
                .lexical_ancestor(Some(self.scan), block.iteration())
                || shape.facts.is_reachable(site) != Ok(true)
            {
                continue;
            }
            let Action::LibraryCall {
                template, operands, ..
            } = block.action()
            else {
                continue;
            };
            if !matches!(
                template.primitive(),
                Primitive::MatrixIndexedReplace | Primitive::SequenceClear
            ) {
                continue;
            }
            let Some(&row) = operands.first() else {
                continue;
            };
            if scan_rows::kind(shape, row) != Some(CompactPortKind::U32Row) {
                continue;
            }
            let coordinates = RowVersion {
                value: row,
                at: site,
            };
            if let Some(proof) = scan_rows::derive(
                &mut self.graph,
                &values,
                coordinates,
                Place::value(row, site),
                &self.known_rows,
            ) {
                self.counter_updates.insert(
                    site,
                    proof
                        .alternatives
                        .iter()
                        .map(|row| row.value.get())
                        .collect(),
                );
            }
        }
    }

    fn current_counter(
        &self,
        values: &scan_values::Transport<'_, '_>,
        alternatives: &[RowVersion],
        start: Place,
    ) -> Option<()> {
        let origins: BTreeSet<_> = alternatives
            .iter()
            .map(|origin| origin.value.get())
            .collect();
        let updates: BTreeSet<_> = self
            .counter_updates
            .iter()
            .filter_map(|(&site, changed)| (!origins.is_disjoint(changed)).then_some(site))
            .collect();
        if updates.is_empty() {
            return Some(());
        }
        scan_rows::current_until(values, start, &updates, |place| {
            self.observation_snapshots.iter().any(|proof| proof.retains(values, place))
        })
    }

    // A single append must dominate both edges and replace the same carrier
    // lane that was initialized from the public prefix. The outer cursor
    // proof has already charged at most one visit per public input byte.
    fn single_byte_output(&mut self, shape: &Shape<'_, '_>, outer: u32) -> Option<()> {
        let Loop::Tail(tail) = shape.plan().iterations().get(outer as usize)? else {
            return None;
        };
        shape.tail_geometry(outer, tail)?;
        let mut appends = shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .filter_map(|(site, block)| {
                let site = site as Site;
                if block.iteration() != Some(outer) || shape.facts.is_reachable(site) != Ok(true) {
                    return None;
                }
                let Action::LibraryCall {
                    template,
                    operands,
                    output,
                } = block.action()
                else {
                    return None;
                };
                (template.primitive() == Primitive::SequenceAppend)
                    .then_some((site, operands, *output))
            });
        let (site, operands, result) = appends.next()?;
        if appends.next().is_some()
            || !shape.definition_precedes(site, tail.latch())
            || !shape.definition_precedes(site, tail.finish())
        {
            return None;
        }
        let &[prefix, _] = operands.as_ref() else {
            return None;
        };
        append_elements(
            shape,
            Primitive::SequenceAppend,
            operands,
            CompactPortKind::U8,
        )?;
        let lane = shape.lane(tail.carrier(), prefix)? as usize;
        let seed = *shape.pack(tail.seed(), tail.initialize())?.get(lane)?;
        let next = *shape.pack(tail.next(), tail.latch())?.get(lane)?;
        let returned = *shape.pack(tail.returned(), tail.finish())?.first()?;
        if shape.packed_source(next, tail.latch()) != result
            || shape.packed_source(returned, tail.finish()) != result
            || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output })
                if (*source, *output) == (tail.returned(), tail.result()))
        {
            return None;
        }
        let (kind, initial) = self.row_extent(shape, seed, tail.initialize(), 0)?;
        if kind != CompactPortKind::U8 {
            return None;
        }
        let visits = self.extents.input_elements;
        let extent = self.graph.binary(WorkOp::Add, initial, visits)?;
        let returned = RowVersion { value: tail.result(), at: tail.exit() };
        self.prefix_effects.insert(site, BufferChange {
            before: Some(upper_row(prefix, site, kind, extent)),
            after: upper_row(result, site, kind, extent),
            copied: extent,
            change: Change::Append { elements: 1, total: Some(visits), returned: Some(returned) },
        });
        self.bounded_results
            .insert(tail.result().get(), (tail.exit(), extent));
        self.publication_stream = Some(RowVersion {
            value: tail.result(),
            at: tail.exit(),
        });
        Some(())
    }

    fn path_nodes(&mut self, shape: &Shape<'_, '_>, proof: &parse_path::Proof) -> Option<()> {
        let nodes = &proof.nodes;
        let call = |site| match shape.action(site) {
            Action::LibraryCall {
                operands, output, ..
            } => Some((operands.as_ref(), *output)),
            _ => None,
        };
        let (_, initial) = call(nodes.capacity)?;
        let (&[old], cleared) = call(nodes.clear)? else {
            return None;
        };
        let (&[_, payload, start, count], prefix) = call(nodes.prefix)? else {
            return None;
        };
        let (&[current, _], appended) = call(nodes.append)? else {
            return None;
        };
        let input = self.extents.input_elements;
        let block_cap = self.graph.constant(proof.block_cap);
        let prefix_size = self.graph.constant(nodes.prefix_elements);
        let block = self.graph.binary(WorkOp::Minimum, input, block_cap)?;
        let extent = self.graph.binary(WorkOp::Add, block, prefix_size)?;
        let active_before = self
            .graph
            .with_constant(WorkOp::SaturatingSubtract, extent, 1)?;
        let passes_per_block = self.graph.constant(proof.passes_per_block);
        let passes = self
            .graph
            .binary(WorkOp::Multiply, input, passes_per_block)?;
        let kind = CompactPortKind::U64Row;
        let copied = self.copy_bytes(kind, active_before)?;
        let zero = self.graph.constant(0);
        let prefix_bytes = self
            .graph
            .constant(nodes.prefix_elements.checked_mul(kind.element_bytes()?)?);
        let total_prefix = self.graph.binary(WorkOp::Multiply, prefix_bytes, passes)?;
        let known = |value, at, extent| RowFact {
            row: RowVersion { value, at },
            kind,
            extent,
        };
        let initialized = scan_rows::exact(&mut self.graph, 0, Some(extent));
        let clear = known(
            cleared,
            nodes.clear,
            scan_rows::exact(&mut self.graph, 0, None),
        );
        let prefix = known(
            prefix,
            nodes.prefix,
            scan_rows::exact(&mut self.graph, nodes.prefix_elements, None),
        );
        let mut before_append = upper_row(current, nodes.append, kind, active_before);
        before_append.extent.minimum = nodes.prefix_elements;
        let mut after_append = upper_row(appended, nodes.append, kind, extent);
        after_append.extent.minimum = nodes.prefix_elements.checked_add(1)?;
        let Action::Scalar(Scalar::Copy { output, .. }) = shape.action(nodes.returned) else {
            return None;
        };
        let returned = RowVersion {
            value: *output,
            at: nodes.returned,
        };
        self.path_node_origins
            .extend([initial.get(), prefix.row.value.get(), appended.get()]);
        self.known_rows.extend([
            (initial.get(), known(initial, nodes.capacity, initialized)),
            (prefix.row.value.get(), prefix),
            (appended.get(), after_append),
        ]);
        self.prefix_effects.extend([
            (
                nodes.clear,
                BufferChange {
                    before: Some(upper_row(old, nodes.clear, kind, extent)),
                    after: clear,
                    copied: zero,
                    change: Change::Clear,
                },
            ),
            (
                nodes.prefix,
                BufferChange {
                    before: Some(known(cleared, nodes.prefix, clear.extent)),
                    after: prefix,
                    copied: zero,
                    change: Change::Span(Span {
                        row: RowVersion {
                            value: payload,
                            at: nodes.prefix,
                        },
                        start: RowVersion {
                            value: start,
                            at: nodes.prefix,
                        },
                        length: RowVersion {
                            value: count,
                            at: nodes.prefix,
                        },
                        maximum_bytes: prefix_bytes,
                        total_bytes: total_prefix,
                    }),
                },
            ),
            (
                nodes.append,
                BufferChange {
                    before: Some(before_append),
                    after: after_append,
                    copied,
                    change: Change::Append {
                        elements: 1,
                        total: Some(passes),
                        returned: Some(returned),
                    },
                },
            ),
        ]);
        Some(())
    }

    fn code_assembly(
        &mut self,
        shape: &Shape<'_, '_>,
        members: &ResourceMembers<'_>,
        scopes: &BTreeMap<u32, (Option<u32>, Option<Visits>)>,
        proof: &header_runs::Proof,
    ) -> Option<()> {
        let (copy, after) = proof.assembled_span(shape, members.phases, &mut self.graph)?;
        let parent = scopes.get(&copy.scope?)?.0?;
        let calls = invocation_visits(&mut self.graph, scopes, members.phase_scopes, parent)?;
        let total_bytes = self.graph.binary(WorkOp::Multiply, calls, copy.maximum_bytes)?;
        let bytes = self.graph.constant_value(copy.maximum_prefix_bytes)?;
        let prefix = bytes.checked_div(u64::from(copy.width))?;
        let before = RowFact {
            row: copy.previous,
            kind: after.kind,
            extent: scan_rows::exact(&mut self.graph, prefix, None),
        };
        let version = |value| RowVersion { value, at: copy.site };
        self.prefix_effects.insert(copy.site, BufferChange {
            before: Some(before), after, copied: copy.maximum_prefix_bytes,
            change: Change::Span(Span {
                row: copy.payload, start: version(copy.start), length: version(copy.count),
                maximum_bytes: copy.maximum_bytes, total_bytes,
            }),
        });
        self.known_rows.insert(after.row.value.get(), after);
        Some(())
    }

    fn row_extent(
        &mut self,
        shape: &Shape<'_, '_>,
        row: super::Value,
        site: Site,
        depth: u8,
    ) -> Option<(CompactPortKind, Expr)> {
        if depth >= 16 {
            return None;
        }
        let plan = shape.plan();
        if let Some(borrowed) = shape.borrowed_row(row, site) {
            let port = plan
                .inputs()
                .iter()
                .position(|port| port.value() == borrowed)?;
            let kind = CompactPortKind::U8;
            return Some((kind, self.graph.row_length(port, kind)?));
        }

        if let Some(origin) = shape.row_origin(row, site, |value, at| {
            self.fixed_rows
                .get(&value.get())
                .is_some_and(|&(exit, _)| exit != at && shape.definition_precedes(exit, at))
        }) {
            let (_, extent) = self.fixed_rows[&origin.get()];
            return Some((CompactPortKind::U8, self.graph.constant(extent)));
        }

        if shape
            .row_origin(row, site, |value, _| self.table_rows.contains(&value.get()))
            .is_some()
        {
            return Some((
                CompactPortKind::U16Row,
                self.graph.constant(self.extents.table_elements),
            ));
        }

        let row = shape.packed_source(row, site);
        if let Some(definition) = shape.site(row)
            && shape.definition_precedes(definition, site)
            && let Action::LibraryCall {
                template,
                operands,
                output,
            } = shape.action(definition)
            && *output == row
        {
            let source = *operands.first()?;
            let operation = template.primitive();
            let allowed = matches!(
                operation,
                Primitive::SequenceReserve
                    | Primitive::SequenceAppend
                    | Primitive::SequenceAppendLeBytes
            );
            if !allowed {
                return None;
            }
            let (kind, extent) = self.row_extent(shape, source, definition, depth + 1)?;
            let next = match operation {
                Primitive::SequenceReserve => extent,
                _ => {
                    let appended = append_elements(shape, operation, operands, kind)?;
                    let appended = self.graph.constant(appended);
                    self.graph.binary(WorkOp::Add, extent, appended)?
                }
            };
            let output_kind = admission::LayoutDomain::UnsignedRows
                .row(plan.values()[row.get() as usize].definition().body())?;
            return (output_kind == kind).then_some((kind, next));
        }

        let constant = plan
            .constants()
            .iter()
            .find(|constant| constant.value() == row)?;
        let ty = plan.values()[row.get() as usize].definition();
        let kind = admission::LayoutDomain::UnsignedRows.row(ty.body())?;
        let SchemaBody::Matrix { dimensions, .. } =
            ty.closed_body(constant.constant().shape()).ok()?
        else {
            return None;
        };
        let &[DimensionExpr::Constant(1), DimensionExpr::Constant(len)] = dimensions.as_ref()
        else {
            return None;
        };
        Some((kind, self.graph.constant(len)))
    }

    // The clipped walk and exact carried writes are separate prerequisites.
    // All payloads together cover at most the public input, while the header
    // grows the returned row by at most six bytes per visit.
    fn stored_prefix(
        &mut self,
        shape: &Shape<'_, '_>,
        progress: &ClippedProgress,
        visits: Expr,
    ) -> Option<()> {
        if progress.spans.len() != 1 {
            return None;
        }
        let &payload = progress.spans.first()?;
        let step = stored_writer::standalone(shape, progress.iteration, payload)?;
        if step.chunk != progress.chunk {
            return None;
        }
        let start = shape.plan().iterations()[progress.iteration as usize]
            .as_ref()
            .initialize();
        let (kind, prefix) = self.row_extent(shape, step.initial_prefix, start, 0)?;
        if kind != CompactPortKind::U8 {
            return None;
        }

        let graph = &mut self.graph;
        let input = self.extents.input_elements;
        let header = graph.constant(stored_writer::MAXIMUM_HEADER_BYTES);
        let headers = graph.binary(WorkOp::Multiply, visits, header)?;
        let growth = graph.binary(WorkOp::Add, input, headers)?;
        let peak = graph.binary(WorkOp::Add, prefix, growth)?;
        let result = (step.exit, peak);
        self.bounded_results.insert(step.result.get(), result);
        let part = graph.constant(step.chunk);
        let span = graph.binary(WorkOp::Minimum, input, part)?;
        let kind = CompactPortKind::U8;
        for site in step.headers {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = shape.action(site)
            else {
                return None;
            };
            let &before = operands.first()?;
            let elements = append_elements(shape, template.primitive(), operands, kind)?;
            self.prefix_effects.insert(
                site,
                BufferChange {
                    before: Some(upper_row(before, site, kind, peak)),
                    after: upper_row(*output, site, kind, peak),
                    copied: peak,
                    change: Change::Append {
                        elements,
                        total: None,
                        returned: None,
                    },
                },
            );
        }
        let Action::LibraryCall {
            operands, output, ..
        } = shape.action(payload)
        else {
            return None;
        };
        let &[before, payload_row, start, length] = operands.as_ref() else {
            return None;
        };
        self.prefix_effects.insert(
            payload,
            BufferChange {
                before: Some(upper_row(before, payload, kind, peak)),
                after: upper_row(*output, payload, kind, peak),
                copied: peak,
                change: Change::Span(Span {
                    row: RowVersion {
                        value: payload_row,
                        at: payload,
                    },
                    start: RowVersion {
                        value: start,
                        at: payload,
                    },
                    length: RowVersion {
                        value: length,
                        at: payload,
                    },
                    maximum_bytes: span,
                    total_bytes: input,
                }),
            },
        );
        Some(())
    }

    fn projection(
        &mut self,
        shape: &Shape<'_, '_>,
        output: super::Value,
        site: Site,
    ) -> Option<(CompactPortKind, Expr, usize, Vec<RowVersion>)> {
        let plan = shape.plan();
        let ty = plan.values()[output.get() as usize].definition();
        let kind = admission::LayoutDomain::UnsignedRows.row(ty.body())?;
        let (row, ordinal) = shape.data_projection(output)?;
        let resolver = Resolver::new(shape);
        let mut pending = vec![Place::field(row, ordinal, site)];
        let mut seen = BTreeSet::new();
        let mut maximum = self.graph.constant(0);
        let mut sources = BTreeMap::new();
        while let Some(place) = pending.pop() {
            let place = resolver.resolve(place);
            if !seen.insert((place.value.get(), place.at, place.fields.clone())) {
                continue;
            }
            let extent = match place.fields.as_slice() {
                [] => {
                    let (actual, extent) = self.row_extent(shape, place.value, place.at, 0)?;
                    if actual != kind {
                        return None;
                    }
                    extent
                }
                [0] if kind == CompactPortKind::U8
                    && self.bounded_results.contains_key(&place.value.get()) =>
                {
                    let (exit, extent) = self.bounded_results[&place.value.get()];
                    if !shape.definition_precedes(exit, place.at) {
                        return None;
                    }
                    extent
                }
                _ => {
                    pending.extend(resolver.copies(&place)?);
                    continue;
                }
            };
            sources.insert(
                (place.value.get(), place.at),
                RowVersion {
                    value: place.value,
                    at: place.at,
                },
            );
            maximum = self.graph.binary(WorkOp::Maximum, maximum, extent)?;
        }
        (!sources.is_empty()).then_some((kind, maximum, ordinal, sources.into_values().collect()))
    }

    fn indexed_effect(
        &mut self,
        shape: &Shape<'_, '_>,
        site: Site,
        action: &Action,
    ) -> Option<IndexedEffect> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = action
        else {
            return None;
        };
        let (row, selector, result) = match (template.primitive(), operands.as_ref()) {
            (Primitive::MatrixScalarAccess, &[row, selector]) => (row, selector, None),
            (Primitive::MatrixIndexedReplace, &[row, _, selector]) => {
                (row, selector, Some(*output))
            }
            _ => return None,
        };
        let kind = scan_rows::kind(shape, row)?;
        if !matches!(kind, CompactPortKind::U16Row | CompactPortKind::U32Row)
            || result.is_some_and(|value| scan_rows::kind(shape, value) != Some(kind))
            || result.is_none() && shape.kind(*output) != admission::element(kind)
        {
            return None;
        }
        if let &[_, word, _] = operands.as_ref()
            && shape.kind(word) != admission::element(kind)
        {
            return None;
        }
        let values = scan_values::Transport::new(shape);
        let range = scan_selectors::range(&values, selector, site, self.match_length)?;
        let initialized = scan_rows::derive(
            &mut self.graph,
            &values,
            RowVersion {
                value: row,
                at: site,
            },
            Place::value(row, site),
            &self.known_rows,
        )?;
        if range.minimum == 0 || range.maximum > initialized.row.extent.minimum {
            return None;
        }
        if kind == CompactPortKind::U16Row
            && shape
                .facts
                .lexical_ancestor(Some(self.scan), shape.scope(site))
        {
            if initialized.alternatives.iter().any(|version| {
                !self.table_rows.contains(&version.value.get())
                    && !self.known_rows.contains_key(&version.value.get())
            }) {
                return None;
            }
            scan_rows::current(&values, Place::value(row, site), &self.table_updates)?;
        } else if kind == CompactPortKind::U32Row {
            self.current_counter(&values, &initialized.alternatives, Place::value(row, site))?;
        }
        let copied = if result.is_some() {
            let width = self.graph.constant(kind.element_bytes()?);
            self.graph
                .binary(WorkOp::Multiply, initialized.row.extent.upper, width)?
        } else {
            self.graph.constant(0)
        };
        Some(IndexedEffect {
            initialized,
            selector: RowVersion {
                value: selector,
                at: site,
            },
            range,
            result: result.map(|value| RowVersion { value, at: site }),
            copied,
        })
    }

    fn length_transport(
        &mut self,
        shape: &Shape<'_, '_>,
        row: SourceValue,
        site: Site,
    ) -> Option<scan_rows::Proof> {
        self.row_transport(
            shape,
            RowVersion {
                value: row,
                at: site,
            },
            Place::value(row, site),
        )
    }

    fn projection_transport(
        &mut self,
        shape: &Shape<'_, '_>,
        output: SourceValue,
        site: Site,
    ) -> Option<(usize, scan_rows::Proof)> {
        let kind = scan_rows::kind(shape, output)?;
        if !matches!(
            kind,
            CompactPortKind::U16Row | CompactPortKind::U32Row | CompactPortKind::U64Row
        ) {
            return None;
        }
        let (frame, ordinal) = shape.data_projection(output)?;
        let proof = self.row_transport(
            shape,
            RowVersion {
                value: output,
                at: site,
            },
            Place::field(frame, ordinal, site),
        )?;
        if kind == CompactPortKind::U64Row
            && !self.parser_nodes(&proof)
            && !proof.alternatives.iter().all(|source| {
                self.phase_initializers.values().any(|row| row.finished.row.value == source.value)
            })
        {
            return None;
        }
        Some((ordinal, proof))
    }

    fn parser_nodes(&self, proof: &scan_rows::Proof) -> bool {
        proof.row.kind == CompactPortKind::U64Row
            && proof.replacements.is_empty()
            && proof
                .alternatives
                .iter()
                .all(|source| self.path_node_origins.contains(&source.value.get()))
    }

    fn row_transport(
        &mut self,
        shape: &Shape<'_, '_>,
        row: RowVersion,
        start: Place,
    ) -> Option<scan_rows::Proof> {
        let values = scan_values::Transport::new(shape);
        let proof = scan_rows::derive(
            &mut self.graph,
            &values,
            row,
            start.clone(),
            &self.known_rows,
        )?;
        if proof.row.kind == CompactPortKind::U16Row
            && shape
                .facts
                .lexical_ancestor(Some(self.scan), shape.scope(row.at))
        {
            scan_rows::current(&values, start, &self.table_updates)?;
        } else if proof.row.kind == CompactPortKind::U32Row {
            self.current_counter(&values, &proof.alternatives, start)?;
        }
        Some(proof)
    }

    fn effect(&mut self, shape: &Shape<'_, '_>, site: Site, action: &Action) -> Option<Effect> {
        if shape.term(site) == Term::Scalar(Branch::Complete) {
            return scan_output::derive(self, shape, site).map(Effect::Publication);
        }
        if let Action::CollectionElement { iteration } = action {
            let (source, element) = collection_input(shape, *iteration)?;
            let progress = CollectionProgress::derive(shape.facts, *iteration).ok()?;
            if progress.body != site {
                return None;
            }
            let output = RowVersion {
                value: element,
                at: site,
            };
            let row = self.row_transport(
                shape,
                RowVersion {
                    value: source,
                    at: site,
                },
                Place::value(source, site),
            )?;
            if shape.kind(element) != admission::element(row.row.kind) {
                return None;
            }
            return Some(Effect::CollectionRead {
                generator: *iteration,
                header: progress.header,
                latch: progress.latch,
                input: row.row,
                element: output,
            });
        }
        if let Some(proof) = self.indexed_effect(shape, site, action) {
            return Some(Effect::Indexed(proof));
        }
        if let Some(&bound) = self.prefix_effects.get(&site) {
            return Some(Effect::Buffer(bound));
        }
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = action
        else {
            return self
                .collection_effect(shape, site, action)
                .map(Effect::Collection);
        };
        let operation = template.primitive();
        let result = RowVersion {
            value: *output,
            at: site,
        };
        match (operation, operands.as_ref()) {
            (Primitive::EnumPack, _) => Some(Effect::ScalarEnum {
                result,
                words: shape.scalar_pack_width(site, *output)?,
            }),
            (Primitive::RecordFieldAccess, _) => {
                if let Some((field, proof)) = self.projection_transport(shape, *output, site) {
                    let sources = proof.alternatives.clone();
                    return Some(Effect::Projection {
                        row: proof.row,
                        field,
                        sources,
                        trace: Some(proof),
                    });
                }
                let (kind, upper, field, sources) = self.projection(shape, *output, site)?;
                let row = upper_row(*output, site, kind, upper);
                Some(Effect::Projection {
                    row,
                    field,
                    sources,
                    trace: None,
                })
            }
            (Primitive::SequenceLength, &[row]) => {
                if let Some(proof) = self.length_transport(shape, row, site) {
                    return Some(Effect::Length {
                        row: proof.row,
                        result,
                        trace: Some(proof),
                    });
                }
                let (kind, upper) = self.row_extent(shape, row, site, 0)?;
                let row = upper_row(row, site, kind, upper);
                Some(Effect::Length {
                    row,
                    result,
                    trace: None,
                })
            }
            (Primitive::SequenceReserve, &[row, amount]) => {
                let (kind, upper) = self.row_extent(shape, row, site, 0)?;
                if scan_rows::kind(shape, *output) != Some(kind) {
                    return None;
                }
                let before = upper_row(row, site, kind, upper);
                let after = scan_rows::reserve(&mut self.graph, shape, before, result, amount)?;
                let copied = self.copy_bytes(kind, upper)?;
                Some(Effect::Buffer(BufferChange {
                    before: Some(before),
                    after,
                    copied,
                    change: Change::Reserve {
                        amount: RowVersion {
                            value: amount,
                            at: site,
                        },
                    },
                }))
            }
            (Primitive::SequenceAppend | Primitive::SequenceAppendLeBytes, &[row, ..]) => {
                let (kind, upper) = self.row_extent(shape, row, site, 0).or_else(|| {
                    let defined = shape.site(row)?;
                    if defined == site || !shape.definition_precedes(defined, site) {
                        return None;
                    }
                    let (kind, extent, _, _) = self.projection(shape, row, defined)?;
                    Some((kind, extent))
                })?;
                if scan_rows::kind(shape, *output) != Some(kind) {
                    return None;
                }
                let elements = append_elements(shape, operation, operands, kind)?;
                let appended = self.graph.constant(elements);
                let extended = self.graph.binary(WorkOp::Add, upper, appended)?;
                let mut after = upper_row(*output, site, kind, extended);
                after.extent.minimum = elements;
                let copied = self.copy_bytes(kind, upper)?;
                Some(Effect::Buffer(BufferChange {
                    before: Some(upper_row(row, site, kind, upper)),
                    after,
                    copied,
                    change: Change::Append {
                        elements,
                        total: None,
                        returned: None,
                    },
                }))
            }
            (Primitive::SequenceWithCapacity, &[element, amount]) => {
                let after = scan_rows::empty(&mut self.graph, shape, result, element, amount)?;
                Some(Effect::Buffer(BufferChange {
                    before: None,
                    after,
                    copied: self.graph.constant(0),
                    change: Change::Capacity {
                        amount: RowVersion {
                            value: amount,
                            at: site,
                        },
                    },
                }))
            }
            (Primitive::SequenceClear, &[row]) => {
                let kind = scan_rows::kind(shape, row)?;
                if scan_rows::kind(shape, *output) != Some(kind) {
                    return None;
                }
                let before = self.row_transport(
                    shape,
                    RowVersion {
                        value: row,
                        at: site,
                    },
                    Place::value(row, site),
                )?;
                let extent = scan_rows::exact(&mut self.graph, 0, before.row.extent.reservation);
                Some(Effect::Buffer(BufferChange {
                    before: Some(before.row),
                    after: RowFact {
                        row: result,
                        kind,
                        extent,
                    },
                    copied: self.graph.constant(0),
                    change: Change::Clear,
                }))
            }
            (Primitive::MatrixScalarAccess, &[row, index]) => {
                let kind = scan_rows::kind(shape, row)?;
                if shape.kind(*output) != admission::element(kind)
                    || self.scan_table(shape, kind, site)
                {
                    return None;
                }
                let selector = RowVersion {
                    value: index,
                    at: site,
                };
                if self.payload_input_reads.contains(&site) && kind == CompactPortKind::U8 {
                    let length = self.extents.input_elements;
                    let mut row = upper_row(row, site, kind, length);
                    row.extent.exact = Some(length);
                    return Some(Effect::KnownIndex(KnownIndex {
                        row,
                        selector,
                        result: None,
                        returned: None,
                        maximum_selector: None,
                        copied: self.graph.constant(0),
                        witness: IndexWitness::PayloadInput,
                    }));
                }
                if let Some(&(expected, elements, witness)) = self.certified_reads.get(&site) {
                    if expected != kind {
                        return None;
                    }
                    return Some(Effect::KnownIndex(KnownIndex {
                        row: RowFact {
                            row: RowVersion { value: row, at: site },
                            kind,
                            extent: scan_rows::exact(&mut self.graph, elements, None),
                        },
                        selector,
                        result: None,
                        returned: None,
                        maximum_selector: Some(elements),
                        copied: self.graph.constant(0),
                        witness,
                    }));
                }
                if let Some(&read) = self.path_node_reads.get(&site) {
                    let version = RowVersion {
                        value: row,
                        at: site,
                    };
                    let row = if let Some(upper) = read.upper {
                        let mut fact = upper_row(row, site, kind, upper);
                        fact.extent.minimum = read.minimum;
                        fact
                    } else {
                        self.row_transport(shape, version, Place::value(row, site))?
                            .row
                    };
                    if row.kind != CompactPortKind::U64Row || row.extent.minimum < read.minimum {
                        return None;
                    }
                    return Some(Effect::KnownIndex(KnownIndex {
                        row,
                        selector,
                        result: None,
                        returned: None,
                        maximum_selector: Some(read.maximum_selector),
                        copied: self.graph.constant(0),
                        witness: IndexWitness::ParserNodeWindow,
                    }));
                }
                if let Some(&witness) = self.path_cache_reads.get(&site) {
                    return self
                        .cache_index(kind, row, selector, None, witness)
                        .map(Effect::KnownIndex);
                }
                if let Some(which) = self.cache_reads.iter().position(|&known| known == site) {
                    let witness = [
                        IndexWitness::LatestCache,
                        IndexWitness::RewindHeader,
                        IndexWitness::CarriedCache,
                    ][which];
                    return self
                        .cache_index(kind, row, selector, None, witness)
                        .map(Effect::KnownIndex);
                }
                if kind == CompactPortKind::U64Row
                    && let Some(guard) = nonempty_row_guard(shape, site, row, index)
                {
                    let proof = self.length_transport(shape, row, site)?;
                    if !self.parser_nodes(&proof) {
                        return None;
                    }
                    return Some(Effect::GuardedRead {
                        row: proof.row.row,
                        kind,
                        selector,
                        guard,
                        length: RowVersion {
                            value: index,
                            at: shape.site(index)?,
                        },
                        initialized_upper: Some(proof.row.extent.upper),
                    });
                }
                let (guard, length) = guarded_read(shape, site, row, index)?;
                let initialized_upper = self
                    .row_extent(shape, row, site, 0)
                    .map(|(_, extent)| extent);
                Some(Effect::GuardedRead {
                    row: RowVersion {
                        value: row,
                        at: site,
                    },
                    kind,
                    selector,
                    guard,
                    length: RowVersion {
                        value: length,
                        at: shape.site(length)?,
                    },
                    initialized_upper,
                })
            }
            (Primitive::MatrixIndexedReplace, &[row, word, index]) => {
                let kind = scan_rows::kind(shape, row)?;
                if scan_rows::kind(shape, *output) != Some(kind)
                    || shape.kind(word) != admission::element(kind)
                    || self.scan_table(shape, kind, site)
                {
                    return None;
                }
                let selector = RowVersion {
                    value: index,
                    at: site,
                };
                if let Some(which) = self
                    .cache_replacements
                    .iter()
                    .position(|&known| known == site)
                {
                    let witness = [
                        IndexWitness::ShortMatch,
                        IndexWitness::LongMatch,
                        IndexWitness::RewindHeader,
                        IndexWitness::CarriedCache,
                    ][which];
                    return self
                        .cache_index(kind, row, selector, Some(result), witness)
                        .map(Effect::KnownIndex);
                }
                if !self.table_replacements.contains(&site) || kind != CompactPortKind::U16Row {
                    return None;
                }
                let extent = scan_rows::exact(&mut self.graph, self.extents.table_elements, None);
                Some(Effect::KnownIndex(KnownIndex {
                    row: RowFact {
                        row: RowVersion {
                            value: row,
                            at: site,
                        },
                        kind,
                        extent,
                    },
                    result: Some(RowFact {
                        row: result,
                        kind,
                        extent,
                    }),
                    selector,
                    returned: None,
                    maximum_selector: None,
                    copied: self.graph.constant(self.extents.table_bytes),
                    witness: IndexWitness::MatchTable,
                }))
            }
            _ => None,
        }
    }

    fn phase_write(
        &mut self,
        shape: &Shape<'_, '_>,
        site: Site,
        action: &Action,
        members: &ResourceMembers<'_>,
    ) -> Option<Effect> {
        let &(kind, copied) = members.phase_writes.get(&site)?;
        let Action::LibraryCall { template, operands, output } = action else {
            return None;
        };
        let &[row, word, selector] = operands.as_ref() else {
            return None;
        };
        if template.primitive() != Primitive::MatrixIndexedReplace
            || shape.kind(word) != admission::element(kind)
            || shape.kind(selector) != Some(Kind::U64)
            || scan_rows::kind(shape, *output) != Some(kind)
        {
            return None;
        }
        let current = self.length_transport(shape, row, site)?.row;
        if current.kind != kind {
            return None;
        }
        Some(Effect::KnownIndex(KnownIndex {
            row: current,
            selector: RowVersion { value: selector, at: site },
            result: Some(RowFact {
                row: RowVersion { value: *output, at: site },
                ..current
            }),
            returned: None,
            maximum_selector: Some(copied.checked_div(kind.element_bytes()?)?),
            copied: self.graph.constant(copied),
            witness: IndexWitness::HuffmanPhase,
        }))
    }

    fn cache_index(
        &mut self,
        kind: CompactPortKind,
        row: SourceValue,
        selector: RowVersion,
        result: Option<RowVersion>,
        witness: IndexWitness,
    ) -> Option<KnownIndex> {
        if kind != CompactPortKind::U32Row {
            return None;
        }
        let upper = self.extents.cache_elements;
        let extent = RowExtent {
            exact: Some(upper),
            minimum: 0,
            upper,
            reservation: None,
        };
        let copied = if result.is_some() {
            self.extents.cache_bytes
        } else {
            self.graph.constant(0)
        };
        Some(KnownIndex {
            row: RowFact {
                row: RowVersion {
                    value: row,
                    at: selector.at,
                },
                kind,
                extent,
            },
            selector,
            result: result.map(|row| RowFact { row, kind, extent }),
            returned: None,
            maximum_selector: None,
            copied,
            witness,
        })
    }

    fn scan_table(&self, shape: &Shape<'_, '_>, kind: CompactPortKind, site: Site) -> bool {
        kind == CompactPortKind::U16Row
            && shape
                .facts
                .lexical_ancestor(Some(self.scan), shape.scope(site))
    }

    fn copy_bytes(&mut self, kind: CompactPortKind, length: Expr) -> Option<Expr> {
        let width = self.graph.constant(kind.element_bytes()?);
        self.graph.binary(WorkOp::Multiply, length, width)
    }

    fn collection_effect(
        &mut self,
        shape: &Shape<'_, '_>,
        site: Site,
        action: &Action,
    ) -> Option<Lifecycle> {
        let (collection, stage) = match *action {
            Action::CollectionBegin { collection } => (collection, Stage::Begin),
            Action::CollectionPush { collection, .. } => (collection, Stage::Push),
            Action::CollectionFinish { collection } => (collection, Stage::Finish),
            _ => return None,
        };
        let plan = shape.plan();
        let builder = plan.collections().get(collection as usize)?;
        let result = builder.output();
        let kind = scan_rows::kind(shape, result)?;
        let expected = match stage {
            Stage::Begin => builder.begin(),
            Stage::Push => builder.push(),
            Stage::Finish => builder.finish(),
        };
        if site != expected
            || matches!(action, Action::CollectionPush { value, .. }
            if shape.kind(*value) != admission::element(kind))
        {
            return None;
        }
        let phase = self.phase_initializers.get(&collection);
        let (family, total, minimum, copied) = if collection == self.cache_collection {
            (
                CollectionFamily::Cache,
                self.extents.cache_elements,
                0,
                self.extents.cache_bytes,
            )
        } else if collection == self.rebase_collection {
            let total = self.graph.constant(self.extents.table_elements);
            let copied = self.graph.constant(self.extents.table_bytes);
            (
                CollectionFamily::MatchTable,
                total,
                self.extents.table_elements,
                copied,
            )
        } else if let Some(phase) = phase {
            let extent = phase.finished.extent;
            (CollectionFamily::ZeroInitializer, extent.upper, extent.minimum, phase.copied)
        } else {
            let &[id] = builder.generators() else {
                return None;
            };
            let Loop::Collection(cursor) = plan.iterations().get(id as usize)? else {
                return None;
            };
            let NativeCollectionSource::U64Range(range) = cursor.source() else {
                return None;
            };
            let end = shape.u64(range.operands()[1])?;
            let Term::Scalar(Branch::Jump(next)) = shape.term(builder.finish()) else {
                return None;
            };
            let checked = shape.zero_row(collection as usize, kind, builder.parent(), next, end)?;
            let total = self.graph.constant(checked.yields);
            let copied = self.graph.constant(checked.maximum_copy_bytes_per_push);
            (
                CollectionFamily::ZeroInitializer,
                total,
                checked.yields,
                copied,
            )
        };
        let extent = match stage {
            Stage::Begin => scan_rows::exact(&mut self.graph, 0, None),
            Stage::Push => RowExtent {
                exact: None,
                minimum: 0,
                upper: total,
                reservation: None,
            },
            Stage::Finish => RowExtent {
                exact: phase.map_or(Some(total), |phase| phase.finished.extent.exact),
                minimum,
                upper: total,
                reservation: None,
            },
        };
        let maximum_copy_bytes = if matches!(stage, Stage::Begin) {
            self.graph.constant(0)
        } else {
            copied
        };
        Some(Lifecycle {
            collection,
            family,
            stage,
            initialized_total: total,
            maximum_copy_bytes,
            phase: phase.map(|phase| phase.phase.clone()),
            row: RowFact {
                row: RowVersion {
                    value: result,
                    at: site,
                },
                kind,
                extent,
            },
        })
    }
}

fn phase_initializers(
    shape: &Shape<'_, '_>,
    graph: &mut WorkDag,
    members: &ResourceMembers<'_>,
) -> Option<BTreeMap<u32, PhaseRow>> {
    let mut result = BTreeMap::new();
    for (&scope, proof) in members.phases {
        let Ok(proof) = proof else { continue };
        for row in &proof.rows {
            let resource = phase_row(
                shape, graph, scope, CompactPortKind::U32Row, &row.initializer, row.lengths.clone(),
            )?;
            result.insert(row.initializer.collection, resource);
        }
    }
    for proof in members.lengths.values() {
        let initializer = &proof.initializer;
        let scope = shape.scope(initializer.begin)?;
        let depth_slots = proof.depth_limits.iter()
            .map(|depth| depth.checked_add(2)).collect::<Option<Vec<_>>>()?;
        let resource = phase_row(shape, graph, scope, CompactPortKind::U64Row, initializer, depth_slots)?;
        result.insert(initializer.collection, resource);
    }
    Some(result)
}

fn phase_row(
    shape: &Shape<'_, '_>,
    graph: &mut WorkDag,
    scope: u32,
    kind: CompactPortKind,
    initializer: &Initializer,
    elements: Vec<u64>,
) -> Option<PhaseRow> {
    let builder = shape.plan().collections().get(initializer.collection as usize)?;
    let value = builder.output();
    let minimum = elements.iter().copied().min()?;
    let maximum = initializer.yields;
    if builder.parent() != Some(scope)
        || scan_rows::kind(shape, value) != Some(kind)
        || builder.finish() != initializer.finish
        || elements.iter().copied().max() != Some(maximum)
    {
        return None;
    }
    let upper = graph.constant(maximum);
    let finished = RowFact {
        row: RowVersion { value, at: builder.finish() },
        kind,
        extent: RowExtent {
            exact: (minimum == maximum).then_some(upper),
            minimum,
            upper,
            reservation: None,
        },
    };
    let phase = PhaseInitialization { scope, elements };
    let copied = graph.constant(initializer.maximum_copy_bytes_per_push);
    Some(PhaseRow { finished, phase, copied })
}

fn collection_input(shape: &Shape<'_, '_>, iteration: u32) -> Option<(SourceValue, SourceValue)> {
    let Loop::Collection(cursor) = shape.plan().iterations().get(iteration as usize)? else {
        return None;
    };
    let NativeCollectionSource::Value(source) = *cursor.source() else {
        return None;
    };
    Some((source, cursor.element()?))
}

fn upper_row(value: SourceValue, at: Site, kind: CompactPortKind, upper: Expr) -> RowFact {
    RowFact {
        row: RowVersion { value, at },
        kind,
        extent: RowExtent {
            exact: None,
            minimum: 0,
            upper,
            reservation: None,
        },
    }
}

fn append_elements(
    shape: &Shape<'_, '_>,
    operation: Primitive,
    operands: &[super::Value],
    kind: CompactPortKind,
) -> Option<u64> {
    match (operation, operands) {
        (Primitive::SequenceAppend, [_, value])
            if shape.kind(*value) == admission::element(kind) =>
        {
            Some(1)
        }
        (Primitive::SequenceAppendLeBytes, [_, value, width])
            if kind == CompactPortKind::U8
                && shape.kind(*value) == Some(super::super::Kind::U64) =>
        {
            shape.u8(*width).filter(|&width| width <= 8).map(u64::from)
        }
        _ => None,
    }
}

// Any selected one-based read must be dominated by a check on the same
// initialized row. Multi-byte source reads use a shared guarded interval.
fn guarded_read(
    shape: &Shape<'_, '_>,
    site: Site,
    row: super::Value,
    index: super::Value,
) -> Option<(Site, super::Value)> {
    if let Some(read) = single_guarded_read(shape, site, row, index) {
        return Some(read);
    }
    let scope = shape.scope(site);
    super::branches(shape, scope).find_map(|(guard, test, _, _)| {
        let [ordinal, limit] = binary(shape, test, Op::U64Le, guard)?;
        let offset = read_offset(shape, index, ordinal, site)?;
        let checked = binary(shape, limit, Op::U64Sub, guard);
        let [length, span] = checked.or_else(|| binary(shape, limit, Op::U64WrappingSub, guard))?;
        let width = shape.u64(span)?;
        if !(1..=width).contains(&offset)
            || !row_length_at(shape, row, length, guard)
            || !shape.true_edge_precedes(guard, site)
        {
            return None;
        }
        let subtract = shape.site(limit)?;
        let fits = checked.is_some()
            || super::branches(shape, scope).any(|(size_guard, test, _, _)| {
                let Some([measured, minimum]) = binary(shape, test, Op::U64Ge, size_guard) else {
                    return false;
                };
                shape.u64(minimum) == Some(width)
                    && row_length_at(shape, row, measured, size_guard)
                    && shape.true_edge_precedes(size_guard, subtract)
            });
        fits.then_some((guard, length))
    })
}

// For a one-based access, the initialized length selects the last element.
fn nonempty_row_guard(
    shape: &Shape<'_, '_>,
    site: Site,
    row: SourceValue,
    length: SourceValue,
) -> Option<Site> {
    let definition = shape.site(row)?;
    let measure = shape.site(length)?;
    if !shape.definition_precedes(definition, measure) {
        return None;
    }
    super::branches(shape, shape.scope(site)).find_map(|(guard, test, _, _)| {
        let [measured, zero] = binary(shape, test, Op::U64Ne, guard)?;
        (measured == length
            && shape.u64(zero) == Some(0)
            && row_length_at(shape, row, length, guard)
            && shape.true_edge_precedes(guard, site))
        .then_some(guard)
    })
}

fn single_guarded_read(
    shape: &Shape<'_, '_>,
    site: Site,
    row: super::Value,
    index: super::Value,
) -> Option<(Site, super::Value)> {
    let (increment, operands) = shape
        .primitive(index, Op::U64Add)
        .or_else(|| shape.primitive(index, Op::U64WrappingAdd))?;
    if !shape.definition_precedes(increment, site) {
        return None;
    }
    super::branches(shape, shape.scope(site)).find_map(|(guard, test, _, _)| {
        let [ordinal, length] = binary(shape, test, Op::U64Lt, guard)?;
        if !shape.plus_one(operands, ordinal) {
            return None;
        }
        let measured_at = shape.site(length)?;
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = shape.action(measured_at)
        else {
            return None;
        };
        (template.primitive() == Primitive::SequenceLength
            && *output == length
            && operands.as_ref() == [row]
            && shape.definition_precedes(measured_at, guard)
            && shape.true_edge_precedes(guard, site))
        .then_some((guard, length))
    })
}

fn row_length_at(shape: &Shape<'_, '_>, row: super::Value, length: super::Value, at: Site) -> bool {
    let Some(measured) = shape.site(length) else {
        return false;
    };
    matches!(shape.action(measured), Action::LibraryCall { template, operands, output }
        if template.primitive() == Primitive::SequenceLength && *output == length
            && operands.as_ref() == [row])
        && shape.definition_precedes(measured, at)
}

fn read_offset(
    shape: &Shape<'_, '_>,
    mut index: super::Value,
    base: super::Value,
    mut at: Site,
) -> Option<u64> {
    let mut offset = 0_u64;
    for _ in 0..8 {
        if index == base {
            return Some(offset);
        }
        index = shape.packed_source(index, at);
        if index == base {
            return Some(offset);
        }
        let (defined, &[left, right]) = shape
            .primitive(index, Op::U64Add)
            .or_else(|| shape.primitive(index, Op::U64WrappingAdd))?
        else {
            return None;
        };
        if !shape.definition_precedes(defined, at) {
            return None;
        }
        let (previous, amount) = if let Some(amount) = shape.u64(right) {
            (left, amount)
        } else {
            (right, shape.u64(left)?)
        };
        offset = offset.checked_add(amount)?;
        index = previous;
        at = defined;
    }
    None
}

// Bound a capacity request with a checked expression over typed public lengths.
// A wrapping result never exceeds the corresponding integer sum or product.
fn bound_scalar(
    graph: &mut WorkDag,
    shape: &Shape<'_, '_>,
    value: super::Value,
    at: Site,
    depth: u8,
) -> Option<Expr> {
    if depth >= 32 {
        return None;
    }
    let value = shape.packed_source(value, at);
    if let Some(n) = shape.u64(value) {
        return Some(graph.constant(n));
    }
    let site = shape.site(value);
    if let Some(site) = site
        && shape.definition_precedes(site, at)
        && let Action::LibraryCall {
            template,
            operands,
            output,
        } = shape.action(site)
        && template.primitive() == Primitive::SequenceLength
        && *output == value
    {
        let &[row] = operands.as_ref() else {
            return None;
        };
        let row = shape.borrowed_row(row, site)?;
        let port = shape
            .plan()
            .inputs()
            .iter()
            .position(|port| port.value() == row)?;
        return graph.row_length(port, CompactPortKind::U8);
    }
    for (op, work) in [
        (Op::U64Add, WorkOp::Add),
        (Op::U64WrappingAdd, WorkOp::Add),
        (Op::U64Mul, WorkOp::Multiply),
        (Op::U64WrappingMul, WorkOp::Multiply),
    ] {
        if let Some([left, right]) = binary(shape, value, op, at) {
            let site = site?;
            let a = bound_scalar(graph, shape, left, site, depth + 1)?;
            let b = bound_scalar(graph, shape, right, site, depth + 1)?;
            return graph.binary(work, a, b);
        }
    }
    if let Some([quantity, divisor]) = binary(shape, value, Op::U64Div, at) {
        let divisor = shape.u64(divisor)?;
        let numerator = bound_scalar(graph, shape, quantity, site?, depth + 1)?;
        return graph.with_constant(WorkOp::FloorDivide, numerator, divisor);
    }
    let (guard, condition, [yes, no]) = shape.boolean_selection(value, at)?;
    if binary(shape, condition, Op::U64Lt, guard) == Some([yes, no]) {
        let left = bound_scalar(graph, shape, yes, guard, depth + 1)?;
        let right = bound_scalar(graph, shape, no, guard, depth + 1)?;
        return graph.binary(WorkOp::Minimum, left, right);
    }
    let (when_zero, when_nonzero) = (yes, no);
    let [quantity, zero] = binary(shape, condition, Op::U64Eq, guard)?;
    if quantity != when_nonzero || shape.u64(when_zero) != Some(1) || shape.u64(zero) != Some(0) {
        return None;
    }
    let quantity = bound_scalar(graph, shape, quantity, guard, depth + 1)?;
    let one = graph.constant(1);
    graph.binary(WorkOp::Maximum, quantity, one)
}

fn loop_id(shape: &Shape<'_, '_>, edge: [Site; 2]) -> Option<u32> {
    shape
        .plan()
        .iterations()
        .iter()
        .position(|cycle| {
            let cycle = cycle.as_ref();
            [cycle.latch(), cycle.header()] == edge
        })
        .map(|id| id as u32)
}

fn limit_bound(
    shape: &Shape<'_, '_>,
    mut value: super::Value,
    mut at: Site,
    scan: u32,
    step: &Step,
) -> Option<u64> {
    loop {
        value = shape.packed_source(value, at);
        if let Some(limit) = shape.u64(value) {
            return Some(limit);
        }
        let id = shape.scope(at)?;
        if id == scan && value == step.limit {
            return Some(step.limit_cap);
        }
        let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
            return None;
        };
        if let Some(lane) = shape.lane(tail.carrier(), value) {
            if !shape.invariant_lane(tail, lane) {
                return None;
            }
            at = tail.initialize();
            value = *shape.pack(tail.seed(), at)?.get(lane as usize)?;
        } else {
            return shape
                .clipped_limit(value, Some(id), at)
                .map(|(_, cap, _)| cap);
        }
    }
}

/// Count a traversal whose zero-seeded rank advances one byte across the
/// exact returned block interval. On reentry the caller carries that same
/// block end as its new begin, including the rewind alternative.
fn collected_block_visits(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    scan: u32,
    caller: &Caller,
    end_field: usize,
) -> Option<()> {
    let interval = CollectedBlock::derive(shape, tail, scan, caller, end_field)?;
    shape.tail_geometry(id, tail)?;
    let (rank, limit) = shape.rank_guard(id, tail)?;
    let rank_lane = shape.lane(tail.carrier(), rank)? as usize;
    let length_lane = shape.lane(tail.carrier(), limit)?;
    if !shape.invariant_lane(tail, length_lane) {
        return None;
    }
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    if shape.u64(*seed.get(rank_lane)?) != Some(0) {
        return None;
    }
    interval.length(shape, *seed.get(length_lane as usize)?, tail.initialize())?;

    let next = shape.pack(tail.next(), tail.latch())?;
    let advanced = shape.packed_source(*next.get(rank_lane)?, tail.latch());
    let (increment, operands) = shape
        .primitive(advanced, Op::U64Add)
        .or_else(|| shape.primitive(advanced, Op::U64WrappingAdd))?;
    if !shape.plus_one(operands, rank) || !scan_values::available(shape, increment, tail.latch()) {
        return None;
    }
    super::branches(shape, Some(id)).find_map(|(guard, condition, _, _)| {
        (binary(shape, condition, Op::U64Lt, guard) == Some([rank, limit])
            && shape.true_edge_precedes(guard, tail.latch()))
        .then_some(())
    })
}

struct CollectedBlock<'p> {
    outer: &'p Tail,
    scanner: &'p Tail,
    begin_lane: usize,
    end_field: usize,
}

impl<'p> CollectedBlock<'p> {
    fn derive(
        shape: &Shape<'_, 'p>,
        child: &Tail,
        scan: u32,
        caller: &Caller,
        end_field: usize,
    ) -> Option<Self> {
        let parent = child.parent()?;
        let Loop::Tail(outer) = shape.plan().iterations().get(parent as usize)? else {
            return None;
        };
        let Loop::Tail(scanner) = shape.plan().iterations().get(scan as usize)? else {
            return None;
        };
        if outer.header() != caller.outer_header
            || scanner.parent() != Some(parent)
            || !shape.definition_precedes(scanner.exit(), child.initialize())
        {
            return None;
        }
        Some(Self {
            outer,
            scanner,
            begin_lane: caller.outer_begin_lane as usize,
            end_field,
        })
    }

    fn maximum_length(caller: &Caller, step: &Step) -> Option<u64> {
        // The ordinary scan stops at its checked cap. Its last fresh byte can
        // add at most the pending skip count. A rewind selects an earlier end.
        let short = caller.maximum_end_range_test.checked_sub(1)?;
        let extension = caller.maximum_end_extension;
        if extension == 0 {
            return None;
        }
        let long = extension.checked_add(step.skip_transition.as_ref()?.maximum_count)?;
        Some(short.max(long))
    }

    fn length(&self, shape: &Shape<'_, '_>, value: SourceValue, at: Site) -> Option<Site> {
        let (subtract, &[end, begin]) = shape.primitive(value, Op::U64Sub)? else {
            return None;
        };
        let values = scan_values::Transport::new(shape);
        (values.available(subtract, at)
            && binds(
                &values,
                end,
                subtract,
                self.scanner.result(),
                self.end_field,
            )
            && binds(
                &values,
                begin,
                subtract,
                self.outer.carrier(),
                self.begin_lane,
            ))
        .then_some(subtract)
    }
}

fn binds(
    values: &scan_values::Transport<'_, '_>,
    value: SourceValue,
    at: Site,
    frame: SourceValue,
    field: usize,
) -> bool {
    let expected = Place::field(frame, field, at);
    values
        .sources_until(
            Place::value(value, at),
            |place| place.same(&expected),
            |_| Some(()),
        )
        .is_some_and(|sources| sources.iter().all(|source| source.same(&expected)))
}

// Verify the tested rank and the exact transition on the actual backedge.
fn counted(shape: &Shape<'_, '_>, id: u32, tail: &Tail, scan: u32, step: &Step) -> Option<u64> {
    shape.tail_geometry(id, tail)?;
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    let next = shape.pack(tail.next(), tail.latch())?;
    for (lane, &advanced) in next.iter().enumerate() {
        let advanced = shape.packed_source(advanced, tail.latch());
        let Some((_, &[rank, increment])) = shape
            .primitive(advanced, Op::U64Add)
            .or_else(|| shape.primitive(advanced, Op::U64WrappingAdd))
        else {
            continue;
        };
        let Some(stride) = shape.u64(increment).filter(|&n| n != 0) else {
            continue;
        };
        if shape.lane(tail.carrier(), rank) != Some(lane as u32) {
            continue;
        }
        let start = shape.u64(*seed.get(lane)?).unwrap_or(0);
        if let Some(active) = super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
            let exclusive = binary(shape, test, Op::U64Lt, site);
            let [index, limit] = exclusive.or_else(|| binary(shape, test, Op::U64Le, site))?;
            if !shape.true_edge_precedes(site, tail.latch()) {
                return None;
            }
            let limit = limit_bound(shape, limit, site, scan, step)?;
            let threshold = if exclusive.is_some() {
                limit
            } else {
                limit.checked_add(1)?
            };
            if index == rank {
                // The last guarded iteration cannot wrap before it advances.
                threshold.saturating_sub(1).checked_add(stride)?;
                Some(threshold.saturating_sub(start).div_ceil(stride))
            } else {
                // Word extension tests the same increment with checked add
                // before transporting the possibly wrapping operation.
                let [input, amount] = binary(shape, index, Op::U64Add, site)?;
                if input != rank || shape.u64(amount) != Some(stride) {
                    return None;
                }
                threshold
                    .checked_sub(1)
                    .map(|last| last.saturating_sub(start) / stride)
            }
        }) {
            return active.checked_add(1);
        }
    }
    None
}

// Correlate the returned depth and continuation across the same aggregate
// choices. A terminal choice may keep the old depth. A continuing choice
// must carry depth-1 and imply that the new depth is nonzero.
fn positive_countdown(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<u64> {
    shape.tail_geometry(id, tail)?;
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    let next = shape.pack(tail.next(), tail.latch())?;
    let resolve = Resolver::new(shape);
    seed.iter()
        .zip(next)
        .enumerate()
        .find_map(|(lane, (&seed, &updated))| {
            let initial = shape.u64(seed)?;
            if initial == 0 || shape.kind(updated) != Some(super::super::Kind::U64) {
                return None;
            }
            super::branches(shape, Some(id)).find_map(|(guard, test, _, _)| {
                if !shape.true_edge_precedes(guard, tail.latch()) {
                    return None;
                }
                countdown_choices(
                    shape,
                    &resolve,
                    tail,
                    lane,
                    Place::value(updated, tail.latch()),
                    Place::value(test, guard),
                )
                .then_some(initial)
            })
        })
}

fn countdown_choices(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    tail: &Tail,
    lane: usize,
    updated: Place,
    continues: Place,
) -> bool {
    let mut pending = vec![(updated, continues)];
    let mut seen = BTreeSet::new();
    let mut decreased = false;
    while let Some((updated, continues)) = pending.pop() {
        let updated = resolve.resolve(updated);
        let continues = resolve.resolve(continues);
        if !seen.insert((
            updated.value.get(),
            updated.at,
            updated.fields.clone(),
            continues.value.get(),
            continues.at,
            continues.fields.clone(),
        )) {
            continue;
        }
        if continues.fields.is_empty() && shape.boolean(continues.value) == Some(false) {
            continue;
        }
        if updated.value == continues.value
            && !updated.fields.is_empty()
            && !continues.fields.is_empty()
        {
            let (Some(updates), Some(tests)) =
                (resolve.copies(&updated), resolve.copies(&continues))
            else {
                return false;
            };
            if updates.len() != tests.len() {
                return false;
            }
            for (update, test) in updates.into_iter().zip(tests) {
                if update.value != test.value || update.at != test.at {
                    return false;
                }
                pending.push((update, test));
            }
            continue;
        }
        if !updated.fields.is_empty() || !continues.fields.is_empty() {
            return false;
        }
        let Some([from, one]) = binary(shape, updated.value, Op::U64WrappingSub, updated.at)
            .or_else(|| binary(shape, updated.value, Op::U64Sub, updated.at))
        else {
            return false;
        };
        if shape.u64(one) != Some(1)
            || shape.lane(tail.carrier(), from) != Some(lane as u32)
            || !implies_nonzero(shape, continues.value, continues.at, updated.value)
        {
            return false;
        }
        decreased = true;
    }
    decreased
}

fn implies_nonzero(
    shape: &Shape<'_, '_>,
    test: super::Value,
    at: Site,
    depth: super::Value,
) -> bool {
    let mut pending = vec![(test, at, true)];
    let mut seen = BTreeSet::new();
    while let Some((test, at, truth)) = pending.pop() {
        if !seen.insert((test.get(), at, truth)) {
            continue;
        }
        let comparison = if truth { Op::U64Ne } else { Op::U64Eq };
        if binary(shape, test, comparison, at).is_some_and(|[left, right]| {
            left == depth && shape.u64(right) == Some(0)
                || right == depth && shape.u64(left) == Some(0)
        }) {
            return true;
        }
        let Some(site) = shape.site(test) else {
            continue;
        };
        if let Some(&[value]) = super::operands(shape, test, Op::BoolNot, at) {
            pending.push((value, site, !truth));
        }
        let combination = if truth { Op::BoolAnd } else { Op::BoolOr };
        if let Some(&[left, right]) = super::operands(shape, test, combination, at) {
            pending.extend([(left, site, truth), (right, site, truth)]);
        }
    }
    false
}

fn literal_range(shape: &Shape<'_, '_>, id: u32) -> Option<u64> {
    CollectionProgress::derive(shape.facts, id).ok()?;
    let Loop::Collection(cursor) = shape.plan().iterations().get(id as usize)? else {
        return None;
    };
    let NativeCollectionSource::U64Range(range) = cursor.source() else {
        return None;
    };
    let &[start, end] = range.operands();
    let (start, end) = (shape.u64(start)?, shape.u64(end)?);
    let active = match range.template().primitive() {
        Primitive::RangeInclusive if start <= end => end.checked_sub(start)?.checked_add(1)?,
        Primitive::RangeInclusive | Primitive::RangeExclusive => end.saturating_sub(start),
        _ => return None,
    };
    (active <= range_maximum())
        .then_some(active)?
        .checked_add(1)
}

fn clipped(
    shape: &Shape<'_, '_>,
    frames: &NativeBufferFrames,
    bounds: &mut Bounds,
    id: u32,
) -> Option<Visits> {
    let facts = shape.facts;
    let proof = ClippedProgress::derive_roles(facts, shape.source_maps()?, frames, facts.scalar_aggregates(), id).ok()?;
    if proof.input_port != bounds.extents.input_port {
        return None;
    }
    let graph = &mut bounds.graph;
    let last = graph.with_constant(WorkOp::SaturatingSubtract, bounds.extents.input_elements, 1)?;
    let predecessors = graph.with_constant(WorkOp::FloorDivide, last, proof.chunk)?;
    // Retain a first visit on empty input and the clipped-progress terminal
    // allowance. This bound is charged once across the public call.
    let endpoints = graph.constant(2);
    let expression = graph.binary(WorkOp::Add, predecessors, endpoints)?;
    let _ = bounds.stored_prefix(shape, &proof, expression);
    Some(Visits::WholeCall { expression })
}

// A whole-call budget stops the multiplication at its own scope. A local
// budget is multiplied by the number of visits to the parent activation.
fn invocation_visits(
    graph: &mut WorkDag,
    scopes: &BTreeMap<u32, (Option<u32>, Option<Visits>)>,
    phase_scopes: &BTreeMap<u32, member_scopes::Scope>,
    id: u32,
) -> Option<Expr> {
    let mut seen = BTreeSet::new();
    let mut scope = Some(id);
    let mut factor = 1_u64;
    while let Some(id) = scope {
        if !seen.insert(id) {
            return None;
        }
        let &(parent, visits) = scopes.get(&id)?;
        match visits? {
            Visits::WholeCall { expression } => {
                let factor = graph.constant(factor);
                return graph.binary(WorkOp::Multiply, expression, factor);
            }
            Visits::PerActivation { maximum } => {
                let phase = phase_scopes.get(&id).filter(|phase| phase.maximum == maximum);
                let enclosing = if let Some(aggregate) = phase.and_then(|phase| phase.aggregate_parent) {
                    if parent != Some(aggregate) {
                        return None;
                    }
                    scopes.get(&aggregate)?.0
                } else {
                    parent
                };
                if let Some(visits) = phase.and_then(|phase| phase.phase_visits.as_ref()) {
                    let &(caller, activation) = scopes.get(&enclosing?)?;
                    let Visits::PerActivation { maximum: phases } = activation? else { return None };
                    if visits.len() as u64 != phases || visits.iter().any(|&visits| visits > maximum) {
                        return None;
                    }
                    let total = visits.iter().try_fold(0_u64, |sum, &count| sum.checked_add(count))?;
                    factor = factor.checked_mul(total)?;
                    scope = caller;
                } else {
                    factor = factor.checked_mul(maximum)?;
                    scope = enclosing;
                }
            }
        }
    }
    Some(graph.constant(factor))
}

fn member_visits(members: &ResourceMembers<'_>, id: u32) -> Option<Visits> {
    let maximum = if let Some(Decision::Certified(proof)) = members.tables.get(&id) {
        proof.work.total_visits
    } else if let Some(Ok(tally)) = members.tallies.get(&id) {
        tally.visits
    } else {
        members.phase_scopes.get(&id)?.maximum
    };
    Some(Visits::PerActivation { maximum })
}

fn member_write(
    shape: &Shape<'_, '_>,
    graph: &mut WorkDag,
    members: &ResourceMembers<'_>,
    id: u32,
    site: Site,
) -> Option<Effect> {
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    let &[row, word, selector] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != Primitive::MatrixIndexedReplace
        || shape.kind(selector) != Some(Kind::U64)
    {
        return None;
    }
    let kind = scan_rows::kind(shape, row)?;
    if scan_rows::kind(shape, *output) != Some(kind) || shape.kind(word) != admission::element(kind)
    {
        return None;
    }
    let (extent, copied, maximum_selector, returned, witness) =
        if let Some(Decision::Certified(proof)) = members.tables.get(&id)
            && proof.write == site
            && proof.row == row
            && kind == CompactPortKind::U8
        {
            (
                proof.initializer.yields,
                proof.work.maximum_copy_bytes_per_write,
                Some(proof.selector_upper_bound),
                Some(RowVersion {
                    value: proof.returned,
                    at: proof.exit,
                }),
                IndexWitness::InitializedByteTable,
            )
        } else {
            let tally = members.tallies.get(&id)?.as_ref().ok()?;
            if tally.write != site || kind != CompactPortKind::U32Row {
                return None;
            }
            let extent = tally.initializer.yields;
            (
                extent,
                extent.checked_mul(kind.element_bytes()?)?,
                Some(extent),
                None,
                IndexWitness::Tally,
            )
        };
    let extent = scan_rows::exact(graph, extent, None);
    Some(Effect::KnownIndex(KnownIndex {
        row: RowFact {
            row: RowVersion {
                value: row,
                at: site,
            },
            kind,
            extent,
        },
        result: Some(RowFact {
            row: RowVersion {
                value: *output,
                at: site,
            },
            kind,
            extent,
        }),
        selector: RowVersion {
            value: selector,
            at: site,
        },
        returned,
        maximum_selector,
        copied: graph.constant(copied),
        witness,
    }))
}

pub(super) fn derive_inventory(
    production: &Production,
    step: &Step,
    facts: &Facts<'_>,
    frames: Option<&NativeBufferFrames>,
    scan: u32,
    members: &ResourceMembers<'_>,
) -> Inventory {
    let shape = Shape::new(facts, frames);
    let mut bounds = Bounds::derive(production, step, &shape, scan, members);
    let plan = shape.plan();
    let mut parse_passes = BTreeMap::new();
    let mut parse_paths = BTreeMap::new();
    let mut cache_groups = BTreeMap::new();
    let mut path_lengths = BTreeMap::new();
    let mut path_tallies = BTreeMap::new();
    let mut stored_blocks = BTreeMap::new();
    let mut precode_lengths = BTreeMap::new();
    let mut precode_items = BTreeMap::new();
    let mut payloads = BTreeMap::new();
    let mut partial_literals = BTreeMap::<u32, scan_payload_tail::Proof>::new();
    let scopes: BTreeMap<_, _> =
        plan.iterations()
            .iter()
            .enumerate()
            .filter_map(|(id, cycle)| {
                let id = id as u32;
                let geometry = cycle.as_ref();
                if facts.is_reachable(geometry.header()) != Ok(true) {
                    return None;
                }
                let pass = match cycle {
                    Loop::Tail(tail) => parse_passes::derive(&shape, id, tail).map(|proof| {
                        let maximum = proof.maximum;
                        parse_passes.insert(id, proof);
                        maximum
                    }),
                    _ => None,
                };
                let path = match cycle {
                    Loop::Tail(tail) => tail
                        .parent()
                        .and_then(|parent| parse_passes.get(&parent))
                        .and_then(|pass| {
                            parse_path::derive(&shape, id, tail, scan, production, step, pass)
                        }),
                    _ => None,
                };
                let matches = match cycle {
                    Loop::Tail(tail) => tail
                        .parent()
                        .and_then(|parent| parse_paths.get(&parent))
                        .and_then(|path: &parse_path::Proof| {
                            Some((
                                path.passes_per_block,
                                path_matches::derive(&shape, id, tail, production, step, path)?,
                            ))
                        }),
                    _ => None,
                };
                let lengths = match cycle {
                    Loop::Tail(tail) => tail.parent().and_then(|parent| {
                        let group = cache_groups.get(&parent)?;
                        let path = parse_paths
                            .get(&plan.iterations().get(parent as usize)?.as_ref().parent()?)?;
                        Some((
                            path.passes_per_block,
                            path_lengths::derive(&shape, id, tail, group, path)?,
                        ))
                    }),
                    _ => None,
                };
                let tally = match cycle {
                    Loop::Tail(tail) => tail.parent().and_then(|parent| {
                        let pass: &parse_passes::Proof = parse_passes.get(&parent)?;
                        if pass.rows.count_scope != id {
                            return None;
                        }
                        let path = parse_paths.get(&pass.path_scope())?;
                        let group = cache_groups.get(&path.cache.match_scope)?;
                        let lengths = path_lengths.get(&group.lengths.iteration)?;
                        Some((
                            path.passes_per_block,
                            path.block_cap,
                            path.nodes.prefix_elements,
                            path_tally::derive(&shape, id, tail, pass, path, lengths, members)?,
                        ))
                    }),
                    _ => None,
                };
                let visits = bounds
                    .as_ref()
                    .and_then(|b| b.loops.get(&id))
                    .copied()
                    .or_else(|| member_visits(members, id))
                    .or_else(|| pass.map(|maximum| Visits::PerActivation { maximum }))
                    .or_else(|| {
                        let path = path?;
                        let bounds = bounds.as_mut()?;
                        let input = bounds.extents.input_elements;
                        // Collected block lengths and the number of nonempty
                        // blocks are each bounded by N. Share that work across
                        // all activations and charge one terminal per pass.
                        let factor = bounds.graph.constant(path.passes_per_block.checked_mul(2)?);
                        let expression = bounds.graph.binary(WorkOp::Multiply, input, factor)?;
                        bounds.path_nodes(&shape, &path)?;
                        parse_paths.insert(id, path);
                        Some(Visits::WholeCall { expression })
                    })
                    .or_else(|| {
                        let (passes, proof) = matches?;
                        let bounds = bounds.as_mut()?;
                        let input = bounds.extents.input_elements;
                        // Only the active byte visits enter a match group.
                        let factor = bounds
                            .graph
                            .constant(passes.checked_mul(proof.maximum_visits)?);
                        let expression = bounds.graph.binary(WorkOp::Multiply, input, factor)?;
                        bounds.path_cache_reads.extend(
                            proof
                                .header_reads
                                .into_iter()
                                .map(|site| (site, IndexWitness::ParserHeader))
                                .chain(
                                    proof
                                        .record_reads
                                        .into_iter()
                                        .map(|site| (site, IndexWitness::ParserRecord)),
                                ),
                        );
                        cache_groups.insert(id, proof);
                        Some(Visits::WholeCall { expression })
                    })
                    .or_else(|| {
                        let (passes, proof) = lengths?;
                        let bounds = bounds.as_mut()?;
                        let input = bounds.extents.input_elements;
                        let factor = bounds
                            .graph
                            .constant(passes.checked_mul(proof.maximum_group_visits)?);
                        let expression = bounds.graph.binary(WorkOp::Multiply, input, factor)?;
                        let window = &proof.window;
                        bounds.path_node_reads.insert(
                            window.read,
                            NodeRead {
                                minimum: window.minimum_nodes,
                                maximum_selector: window.maximum_selector,
                                upper: None,
                            },
                        );
                        path_lengths.insert(id, proof);
                        Some(Visits::WholeCall { expression })
                    })
                    .or_else(|| {
                        let (passes, block_cap, prefix_elements, proof) = tally?;
                        let bounds = bounds.as_mut()?;
                        let input = bounds.extents.input_elements;
                        let factor = bounds.graph.constant(passes.checked_mul(2)?);
                        let expression = bounds.graph.binary(WorkOp::Multiply, input, factor)?;
                        let cap = bounds.graph.constant(block_cap);
                        let prefix = bounds.graph.constant(prefix_elements);
                        let block = bounds.graph.binary(WorkOp::Minimum, input, cap)?;
                        let upper = bounds.graph.binary(WorkOp::Add, block, prefix)?;
                        bounds.path_node_reads.insert(
                            proof.node_read,
                            NodeRead {
                                minimum: prefix_elements,
                                maximum_selector: block_cap.checked_add(prefix_elements)?,
                                upper: Some(upper),
                            },
                        );
                        path_tallies.insert(id, proof);
                        Some(Visits::WholeCall { expression })
                    })
                    .or_else(|| {
                        let Loop::Tail(tail) = cycle else { return None };
                        let stored = scan_stored_block::derive(&shape, id, tail, scan, production, step)?;
                        stored_blocks.insert(id, stored);
                        // Every visit appends a nonempty chunk from the exact
                        // disjoint collected spans. At most N bytes are stored.
                        Some(Visits::WholeCall { expression: bounds.as_ref()?.extents.input_elements })
                    })
                    .or_else(|| {
                        let Loop::Tail(tail) = cycle else { return None };
                        let proof = scan_header::derive(&shape, id, tail, scan, production, &parse_passes, members)?;
                        let bounds = bounds.as_mut()?;
                        let [order, words] = proof.width_reads;
                        let elements = proof.explicit_maximum();
                        bounds.certified_reads.extend([
                            (order, (CompactPortKind::U8, elements, IndexWitness::PrecodeWidth)),
                            (words, (CompactPortKind::U32Row, elements, IndexWitness::PrecodeWidth)),
                        ]);
                        let maximum = proof.maximum_visits;
                        precode_lengths.insert(id, proof);
                        Some(Visits::PerActivation { maximum })
                    })
                    .or_else(|| {
                        let Loop::Tail(tail) = cycle else { return None };
                        let precode = precode_lengths.values().find(|lengths| lengths.header_items == id)?;
                        let pass = parse_passes.get(&precode.pass)?;
                        let proof = scan_header_items::derive(&shape, id, tail, scan, production, members, pass, precode)?;
                        let bounds = bounds.as_mut()?;
                        let [items, words, extras] = proof.reads;
                        bounds.certified_reads.extend([
                            (items, (CompactPortKind::U32Row, proof.initialized_items, IndexWitness::PrecodeItem)),
                            (words, (CompactPortKind::U32Row, proof.initialized_codes, IndexWitness::PrecodeCodeword)),
                            (extras, (CompactPortKind::U8, proof.initialized_codes, IndexWitness::PrecodeExtra)),
                        ]);
                        let maximum = proof.maximum_visits;
                        precode_items.insert(id, proof);
                        Some(Visits::PerActivation { maximum })
                    })
                    .or_else(|| {
                        let Loop::Tail(tail) = cycle else { return None };
                        if let Some(partial) = partial_literals.get(&id) {
                            let bounds = bounds.as_mut()?;
                            let input = bounds.extents.input_elements;
                            // The partial branch exhausts the block. It can
                            // enter once per nonempty collected block.
                            let factor = bounds.graph.constant(partial.maximum_visits);
                            let expression = bounds.graph.binary(WorkOp::Multiply, input, factor)?;
                            return Some(Visits::WholeCall { expression });
                        }
                        let (&header_id, header) = precode_items.iter().find(|(_, header)| header.payload_iteration() == id)?;
                        let pass_id = header.parse_plan();
                        let pass = parse_passes.get(&pass_id)?;
                        let path = parse_paths.get(&pass.path_scope())?;
                        let tally = path_tallies.get(&pass.rows.count_scope)?;
                        let stored = stored_blocks.values().find(|proof| shape.scope(proof.output_join().1) == tail.parent())?;
                        let (mut payload, partial) = scan_payload::derive(&shape, id, tail, header, pass_id, pass, path, tally, stored, members, production.caller.as_ref()?.public_edge[0])?;
                        let bounds = bounds.as_mut()?;
                        let input = bounds.extents.input_elements;
                        let cap = bounds.graph.constant(payload.block_cap);
                        let prefix = bounds.graph.constant(payload.minimum_nodes);
                        let block = bounds.graph.binary(WorkOp::Minimum, input, cap)?;
                        let upper = bounds.graph.binary(WorkOp::Add, block, prefix)?;
                        bounds.path_node_reads.insert(payload.node_read, NodeRead {
                            minimum: payload.minimum_nodes,
                            maximum_selector: payload.block_cap.checked_add(payload.minimum_nodes)?,
                            upper: Some(upper),
                        });
                        let [input_read, code_read] = partial.reads;
                        bounds.payload_input_reads.extend(payload.quad_reads().into_iter().chain([input_read]));
                        bounds.certified_reads.extend(payload.table_reads.iter().copied().map(|(site, kind, elements)| {
                            (site, (kind, elements, IndexWitness::PayloadTable))
                        }).chain([code_read, payload.output.end_read].map(|site| {
                            (site, (CompactPortKind::U32Row, payload.widths.codebook_elements, IndexWitness::PayloadTable))
                        })));
                        let expression = bounds.graph.binary(WorkOp::Add, input, input)?;
                        payload.writer_extent = precode_lengths.values().find(|lengths| lengths.header_items == header_id)
                            .and_then(|lengths| scan_writer_extent::compose(bounds, &shape, tail.parent()?, stored, lengths, header, &payload));
                        payloads.insert(id, payload);
                        partial_literals.insert(partial.iteration, partial);
                        Some(Visits::WholeCall { expression })
                    })
                    .or_else(|| match cycle {
                        Loop::Tail(tail) => counted(&shape, id, tail, scan, step)
                            .or_else(|| positive_countdown(&shape, id, tail))
                            .map(|maximum| Visits::PerActivation { maximum })
                            .or_else(|| {
                                let caller = production.caller.as_ref()?;
                                let carry = production.block_carry.as_ref()?;
                                collected_block_visits(&shape, id, tail, scan, caller, carry.block_end_field())?;
                                let bounds = bounds.as_mut()?;
                                // The certified exact intervals sum to at
                                // most N. The outer scan has at most N terminal
                                // visits for this child across those blocks.
                                let input = bounds.extents.input_elements;
                                let expression = bounds.graph.binary(WorkOp::Add, input, input)?;
                                Some(Visits::WholeCall { expression })
                            })
                            .or_else(|| {
                                tail.parent().is_none().then_some(())?;
                                clipped(&shape, frames?, bounds.as_mut()?, id)
                            }),
                        Loop::Collection(_) => literal_range(&shape, id)
                            .map(|maximum| Visits::PerActivation { maximum }),
                        _ => None,
                    });
                Some((id, (geometry.parent(), visits)))
            })
            .collect();
    if let Some(bounds) = bounds.as_mut() {
        bounds.observation_snapshots.extend(
            parse_passes.keys().filter_map(|&id| scan_snapshots::derive(&shape, scan, id)),
        );
        for proof in members.header_runs.values().filter_map(|proof| proof.as_ref().ok()) {
            let _ = bounds.code_assembly(&shape, members, &scopes, proof);
        }
    }
    let loops: Vec<_> = scopes
        .iter()
        .map(|(&id, &(parent, visits))| {
            let geometry = plan.iterations()[id as usize].as_ref();
            let invocation = bounds.as_mut().and_then(|bounds| {
                invocation_visits(&mut bounds.graph, &scopes, members.phase_scopes, id)
            });
            Scope {
                id,
                header: geometry.header(),
                latch: geometry.latch(),
                parent,
                source: plan.blocks()[geometry.header() as usize].origin(),
                visits,
                invocation_visits: invocation,
                parse_passes: parse_passes.remove(&id),
                parse_path: parse_paths.remove(&id),
                cache_group: cache_groups.remove(&id),
                path_lengths: path_lengths.remove(&id),
                path_tally: path_tallies.remove(&id),
                stored_block: stored_blocks.remove(&id),
                precode_lengths: precode_lengths.remove(&id),
                precode_items: precode_items.remove(&id),
                payload: payloads.remove(&id),
                partial_literals: partial_literals.remove(&id),
                observation_snapshot: bounds.as_ref().and_then(|bounds| {
                    bounds.observation_snapshots.iter().find(|proof| proof.comparison == id).cloned()
                }),
                phase_certificate: members
                    .phase_scopes
                    .get(&id)
                    .map(scan_inventory::Phase::from),
            }
        })
        .collect();
    let mut effects: Vec<_> = plan
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let site = site as Site;
            if facts.is_reachable(site) != Ok(true) {
                return None;
            }
            let action = block.action();
            let local = bounds.as_mut().and_then(|bounds| {
                bounds.effect(&shape, site, action)
                    .or_else(|| bounds.phase_write(&shape, site, action, members))
                    .or_else(|| member_write(&shape, &mut bounds.graph, members, block.iteration()?, site))
            });
            let row = |value| {
                Some(Row {
                    version: RowVersion { value, at: site },
                    kind: scan_rows::kind(&shape, value)?,
                })
            };
            let action = match action {
                Action::CollectionBegin { collection }
                | Action::CollectionPush { collection, .. }
                | Action::CollectionFinish { collection } => {
                    let builder = plan.collections().get(*collection as usize)?;
                    ActionRef::Collection {
                        action: action.clone(),
                        collection: *collection,
                        result: row(builder.output()),
                    }
                }
                Action::LibraryCall {
                    template,
                    operands,
                    output,
                } => {
                    let sources: Vec<_> = operands.iter().copied().filter_map(row).collect();
                    let result = row(*output);
                    let primitive = template.primitive();
                    let scalar_projection = matches!(primitive, Primitive::RecordFieldAccess | Primitive::TupleScalarProjection)
                        && shape.kind(*output).is_some();
                    if matches!(primitive, Primitive::CompositePack(_)) || scalar_projection {
                        return None;
                    }
                    ActionRef::Library {
                        operation: template.primitive(),
                        operands: operands.to_vec(),
                        rows: sources,
                        result,
                    }
                }
                Action::CollectionElement { iteration } => {
                    let Loop::Collection(cursor) = plan.iterations().get(*iteration as usize)? else {
                        return None;
                    };
                    match cursor.source() {
                        NativeCollectionSource::U64Range(_) => return None,
                        NativeCollectionSource::Value(source) => ActionRef::CollectionRead {
                            generator: *iteration,
                            source: row(*source),
                            element: cursor.element()?,
                        },
                    }
                }
                _ if block.terminator() == Term::Scalar(Branch::Complete) => {
                    ActionRef::Publication(
                        plan.outputs()
                            .iter()
                            .filter_map(|port| row(port.value()))
                            .collect(),
                    )
                }
                Action::Scalar(_)
                | Action::Structural { .. }
                | Action::Initialize { .. }
                | Action::Latch { .. }
                | Action::PrepareU64Range { .. } => return None,
                _ => ActionRef::Unsupported(action.clone()),
            };
            Some(EffectAt {
                site,
                parent: block.iteration(),
                source: block.origin(),
                action,
                bound: local,
            })
        })
        .collect();
    let ownership = scan_ownership::derive(&shape, &effects, bounds.as_mut());
    for effect in &mut effects {
        if effect.bound.is_none()
            && let Action::LibraryCall { template, output, .. } = shape.action(effect.site)
        {
            effect.bound = match template.primitive() {
                Primitive::RecordFieldAccess => ownership.frames.projection(&shape, effect.site, *output)
                    .map(Effect::FrameProjection),
                Primitive::MatrixConversion => ownership.frames.row_view(&shape, effect.site)
                    .map(|(source, result)| Effect::RowView { source, result }),
                _ => None,
            };
        }
    }
    let (graph, extents) = bounds
        .map(|bounds| (Some(bounds.graph), Some(bounds.extents)))
        .unwrap_or_default();
    let host_values =
        !plan.observations().is_empty() || !plan.effects().is_empty() || plan.has_activation();
    Inventory {
        graph,
        extents,
        loops,
        effects,
        ownership,
        host_values,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_block_visits_cover_the_terminal_interval_and_keep_the_unproved_bound() {
        let mut dag = WorkDag::default();
        for (bytes, expected) in [(0, 0), (1, 1), (4999, 1), (5000, 1), (5001, 2), (10000, 2)] {
            let input = dag.constant(bytes);
            let visits = block_visits(&mut dag, input, Some(5000)).unwrap();
            assert_eq!(dag.constant_value(visits), Some(expected));
            assert_eq!(block_visits(&mut dag, input, None), Some(input));
        }
    }

    #[test]
    fn phase_children_scale_with_blocks_and_whole_call_scan_stops_at_its_own_budget() {
        let mut dag = WorkDag::default();
        let blocks = dag.row_length(0, CompactPortKind::U8).unwrap();
        let scan_visits = dag.with_constant(WorkOp::SaturatingSubtract, blocks, 1).unwrap();
        let mut scopes = BTreeMap::from([
            (0, (None, Some(Visits::WholeCall { expression: blocks }))),
            (1, (Some(0), Some(Visits::PerActivation { maximum: 3 }))),
            (2, (Some(1), Some(Visits::PerActivation { maximum: 9 }))),
            (3, (Some(0), Some(Visits::WholeCall { expression: scan_visits }))),
        ]);
        let phase_scopes = BTreeMap::from([(2, member_scopes::Scope {
            maximum: 9,
            phase_visits: Some(vec![2, 4, 9]),
            aggregate_parent: None,
        })]);
        let expected = dag.constant(15);
        let expected = dag.binary(WorkOp::Multiply, expected, blocks).unwrap();
        assert_eq!(invocation_visits(&mut dag, &scopes, &phase_scopes, 2), Some(expected));
        assert_eq!(invocation_visits(&mut dag, &scopes, &phase_scopes, 3), Some(scan_visits));

        scopes.get_mut(&2).unwrap().0 = Some(0);
        assert_eq!(invocation_visits(&mut dag, &scopes, &phase_scopes, 2), None);
    }
}
