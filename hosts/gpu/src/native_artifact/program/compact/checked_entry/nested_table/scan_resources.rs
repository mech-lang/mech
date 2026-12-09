//! Compose amortized scan visits from the production caller, cache and slide
//! proofs. The selected code still needs a complete effect and owner ledger.

use super::super::super::{
    Branch, Decision, Facts, ResourceMembers, Scalar, Term, admission,
    huffman_tree::binary,
    latest_write::{Place, Resolver},
    stored_writer,
};
use super::{Action, CompactPortKind, Loop, Op, Primitive, Production, Shape, Site, Step, Tail};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use crate::native_artifact::program::prepare::{
    collection_progress::{CollectionProgress, range_maximum},
    numeric_phase::clipped_progress::ClippedProgress,
};
use mech_core::{DimensionExpr, SchemaBody};
use mech_engine::native_artifact::{NativeBufferFrames, NativeCollectionSource};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Serialize)]
#[serde(tag = "domain", rename_all = "snake_case")]
enum Visits {
    WholeCall { expression: Expr },
    PerActivation { maximum: u64 },
}

#[derive(Serialize)]
struct Extents {
    input_port: usize,
    input_elements: Expr,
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
    cache_replacements: [Site; 4],
    cache_collection: u32,
    rebase_collection: u32,
    table_replacements: BTreeSet<Site>,
    table_rows: BTreeSet<u32>,
    prefix_effects: BTreeMap<Site, Value>,
    fixed_rows: BTreeMap<u32, (Site, u64)>,
    bounded_results: BTreeMap<u32, (Site, Expr)>,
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
        let cache_elements = graph.binary(WorkOp::Minimum, small_cache, cache_cap)?;
        let word = graph.constant(4);
        let cache_bytes = graph.binary(WorkOp::Multiply, cache_elements, word)?;
        let one = graph.constant(1);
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
        let (carry_edge, carry_read, carry_write) = carry.resource_sites();
        let domains = [
            (outer, input),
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
        let mut bounds = Self {
            graph,
            extents: Extents {
                input_port: caller.public_input,
                input_elements: input,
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
            cache_replacements: [
                appends.short,
                appends.long,
                rewind.header_write,
                carry_write,
            ],
            cache_collection: allocation.initializer.collection,
            rebase_collection: rebase.collection,
            table_replacements: rebase.replacements,
            table_rows: rebase.row_values,
            prefix_effects: BTreeMap::new(),
            fixed_rows,
            bounded_results: BTreeMap::new(),
        };
        let _ = bounds.single_byte_output(shape, outer);
        Some(bounds)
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
        self.prefix_effects.insert(
            site,
            json!({
                "row":prefix, "result":result, "returned":tail.result(), "element_bytes":1,
                "maximum_initialized_extent":extent, "maximum_copy_bytes":extent,
                "maximum_append_elements":1, "maximum_total_append_elements":visits,
            }),
        );
        self.bounded_results
            .insert(tail.result().get(), (tail.exit(), extent));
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
        for site in step.headers {
            self.prefix_effects.insert(
                site,
                json!({
                    "row":"stored-prefix", "maximum_initialized_extent":peak,
                    "element_bytes":1, "maximum_copy_bytes":peak,
                }),
            );
        }
        self.prefix_effects.insert(
            payload,
            json!({
                "row":"stored-prefix", "maximum_initialized_extent":peak,
                "element_bytes":1, "maximum_copy_bytes":peak, "maximum_span_bytes":span,
                "maximum_total_span_bytes":input,
            }),
        );
        Some(())
    }

    fn projection(
        &mut self,
        shape: &Shape<'_, '_>,
        output: super::Value,
        site: Site,
    ) -> Option<(CompactPortKind, Expr, usize, BTreeSet<u32>)> {
        let plan = shape.plan();
        let ty = plan.values()[output.get() as usize].definition();
        let kind = admission::LayoutDomain::UnsignedRows.row(ty.body())?;
        let (row, ordinal) = shape.frame_projection(output)?;
        let resolver = Resolver::new(shape);
        let mut pending = vec![Place::field(row, ordinal, site)];
        let mut seen = BTreeSet::new();
        let mut maximum = self.graph.constant(0);
        let mut sources = BTreeSet::new();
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
            sources.insert(place.value.get());
            maximum = self.graph.binary(WorkOp::Maximum, maximum, extent)?;
        }
        (!sources.is_empty()).then_some((kind, maximum, ordinal, sources))
    }

    fn effect(&mut self, shape: &Shape<'_, '_>, site: Site, action: &Action) -> Option<Value> {
        if let Some(stored) = self.prefix_effects.get(&site) {
            return Some(stored.clone());
        }
        if let Action::LibraryCall {
            template,
            operands,
            output,
        } = action
        {
            let primitive = template.primitive();
            if primitive == Primitive::RecordFieldAccess {
                let (kind, maximum, ordinal, sources) = self.projection(shape, *output, site)?;
                return Some(json!({
                    "access":"row-projection", "result":output, "projected_field":ordinal,
                    "source_rows":sources, "maximum_initialized_extent":maximum,
                    "element_bytes":kind.element_bytes(), "copied_extent":0,
                }));
            }
            if primitive == Primitive::SequenceLength {
                let &[row] = operands.as_ref() else {
                    return None;
                };
                let (kind, extent) = self.row_extent(shape, row, site, 0)?;
                return Some(json!({
                    "access":"row-metadata", "row":row, "initialized_extent":extent,
                    "element_bytes":kind.element_bytes(), "copied_extent":0,
                }));
            }
            if primitive == Primitive::SequenceReserve {
                let &[row, amount] = operands.as_ref() else {
                    return None;
                };
                let (kind, extent) = self.row_extent(shape, row, site, 0)?;
                let additional = bound_scalar(&mut self.graph, shape, amount, site, 0)?;
                let requested = self.graph.binary(WorkOp::Add, extent, additional)?;
                let width = self.graph.constant(kind.element_bytes()?);
                let copy = self.graph.binary(WorkOp::Multiply, extent, width)?;
                return Some(json!({
                    "row":row, "result":output, "initialized_extent":extent,
                    "element_bytes":kind.element_bytes(), "maximum_reserve_request":requested,
                    "maximum_copy_bytes":copy,
                }));
            }
            if matches!(
                primitive,
                Primitive::SequenceAppend | Primitive::SequenceAppendLeBytes
            ) {
                let &row = operands.first()?;
                let (kind, initialized) = self.row_extent(shape, row, site, 0).or_else(|| {
                    let defined = shape.site(row)?;
                    if defined == site || !shape.definition_precedes(defined, site) {
                        return None;
                    }
                    let (kind, extent, _, _) = self.projection(shape, row, defined)?;
                    Some((kind, extent))
                })?;
                let declared = shape.plan().values()[output.get() as usize].definition();
                if admission::LayoutDomain::UnsignedRows.row(declared.body()) != Some(kind) {
                    return None;
                }
                let elements = append_elements(shape, primitive, operands, kind)?;
                let appended = self.graph.constant(elements);
                let result = self.graph.binary(WorkOp::Add, initialized, appended)?;
                let width = kind.element_bytes()?;
                let element_bytes = self.graph.constant(width);
                let copy = self
                    .graph
                    .binary(WorkOp::Multiply, initialized, element_bytes)?;
                return Some(json!({
                    "row":row, "result":output, "initialized_extent":initialized,
                    "result_extent":result, "element_bytes":width, "append_elements":elements,
                    "maximum_copy_bytes":copy,
                }));
            }
            if primitive == Primitive::SequenceWithCapacity {
                let &[_, amount] = operands.as_ref() else {
                    return None;
                };
                let ty = shape.plan().values()[output.get() as usize].definition();
                let kind = admission::LayoutDomain::UnsignedRows.row(ty.body())?;
                let capacity = bound_scalar(&mut self.graph, shape, amount, site, 0)?;
                return Some(json!({
                    "row":output, "initialized_elements":0, "maximum_capacity_request":capacity,
                    "element_bytes":kind.element_bytes(), "copied_extent":0,
                }));
            }
        }

        if self.cache_reads.contains(&site) {
            return Some(
                json!({"row":"cache", "initialized_extent":self.extents.cache_elements,
                              "element_bytes":4, "copied_extent":0}),
            );
        }
        if let Action::LibraryCall {
            template,
            operands,
            output,
        } = action
            && template.primitive() == Primitive::MatrixScalarAccess
        {
            let &[row, index] = operands.as_ref() else {
                return None;
            };
            let ty = shape.plan().values()[row.get() as usize].definition();
            let kind = admission::LayoutDomain::UnsignedRows.row(ty.body())?;
            if shape.kind(*output) != admission::element(kind) {
                return None;
            }
            let (guard, length) = guarded_read(shape, site, row, index)?;
            let extent = self
                .row_extent(shape, row, site, 0)
                .map(|(_, extent)| extent);
            return Some(json!({
                "access":"guarded-row-read", "row":row, "guard":guard,
                "initialized_length_value":length, "initialized_extent":extent,
                "element_bytes":kind.element_bytes(), "copied_extent":0,
            }));
        }
        if self.cache_replacements.contains(&site) {
            return Some(
                json!({"row":"cache", "initialized_extent":self.extents.cache_elements,
                              "element_bytes":4, "maximum_copy_bytes":self.extents.cache_bytes}),
            );
        }
        if self.table_replacements.contains(&site) {
            return Some(json!({
                "row":"match-table", "initialized_elements":self.extents.table_elements,
                "element_bytes":2, "maximum_copy_bytes":self.extents.table_bytes,
            }));
        }
        let collection = match action {
            Action::CollectionBegin { collection }
            | Action::CollectionPush { collection, .. }
            | Action::CollectionFinish { collection } => *collection,
            _ => return None,
        };
        if collection == self.cache_collection {
            Some(
                json!({"row":"cache", "bounded_extent":self.extents.cache_elements,
                        "element_bytes":4}),
            )
        } else if collection == self.rebase_collection {
            Some(
                json!({"row":"match-table", "initialized_elements":self.extents.table_elements,
                        "element_bytes":2, "maximum_copy_bytes":self.extents.table_bytes}),
            )
        } else {
            let plan = shape.plan();
            let builder = plan.collections().get(collection as usize)?;
            let output = plan.values()[builder.output().get() as usize]
                .definition()
                .body();
            let kind = admission::LayoutDomain::UnsignedRows.row(output)?;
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
            let initializer =
                shape.zero_row(collection as usize, kind, builder.parent(), next, end)?;
            Some(json!({
                "row":"private-zero-initializer", "initialized_elements":initializer.yields,
                "element_bytes":kind.element_bytes(), "maximum_copy_bytes":initializer.maximum_copy_bytes_per_push,
            }))
        }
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
    let proof = ClippedProgress::derive_roles(facts, frames, facts.scalar_aggregates(), id).ok()?;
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
                factor = factor.checked_mul(maximum)?;
                scope = parent;
            }
        }
    }
    Some(graph.constant(factor))
}

fn member_visits(members: &ResourceMembers<'_>, id: u32) -> Option<Visits> {
    let maximum = if let Some(Decision::Certified(proof)) = members.tables.get(&id) {
        proof.work.total_visits
    } else {
        members.tallies.get(&id)?.as_ref().ok()?.visits
    };
    Some(Visits::PerActivation { maximum })
}

fn member_write(members: &ResourceMembers<'_>, id: u32, site: Site) -> Option<Value> {
    if let Some(Decision::Certified(proof)) = members.tables.get(&id)
        && proof.write == site
    {
        return Some(json!({
            "row":proof.row, "returned_row":proof.returned,
            "initialized_elements":proof.initializer.yields, "element_bytes":1,
            "maximum_copy_bytes":proof.work.maximum_copy_bytes_per_write,
            "selector_upper_bound":proof.selector_upper_bound,
        }));
    }
    let tally = members.tallies.get(&id)?.as_ref().ok()?;
    if tally.write != site {
        return None;
    }
    let extent = tally.initializer.yields;
    Some(json!({
        "row":"bounded-tally", "initialized_elements":extent,
        "element_bytes":4, "maximum_copy_bytes":extent.checked_mul(4)?,
    }))
}

pub(super) fn inventory(
    production: &Production,
    step: &Step,
    facts: &Facts<'_>,
    frames: Option<&NativeBufferFrames>,
    scan: u32,
    members: &ResourceMembers<'_>,
) -> Value {
    let shape = Shape::new(facts, frames);
    let mut bounds = Bounds::derive(production, step, &shape, scan, members);
    let plan = shape.plan();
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
                let visits = bounds
                    .as_ref()
                    .and_then(|b| b.loops.get(&id))
                    .copied()
                    .or_else(|| member_visits(members, id))
                    .or_else(|| match cycle {
                        Loop::Tail(tail) => counted(&shape, id, tail, scan, step)
                            .or_else(|| positive_countdown(&shape, id, tail))
                            .map(|maximum| Visits::PerActivation { maximum })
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
    let loops: Vec<_> = scopes
        .iter()
        .map(|(&id, &(parent, visits))| {
            let geometry = plan.iterations()[id as usize].as_ref();
            let invocation = bounds
                .as_mut()
                .and_then(|bounds| invocation_visits(&mut bounds.graph, &scopes, id));
            json!({
                "id":id, "header":geometry.header(), "latch":geometry.latch(),
                "parent":parent, "source":plan.blocks()[geometry.header() as usize].origin(),
                "visits":visits, "invocation_visits":invocation,
            })
        })
        .collect();
    let row = |value: mech_engine::native_artifact::NativeMatchValue| {
        let kind = admission::LayoutDomain::UnsignedRows
            .row(plan.values()[value.get() as usize].definition().body())?;
        Some(
            json!({"value":value, "kind":format!("{kind:?}"), "element_bytes":kind.element_bytes()}),
        )
    };
    let effects: Vec<_> = plan
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let site = site as Site;
            if facts.is_reachable(site) != Ok(true) {
                return None;
            }
            let action = block.action();
            let local = bounds
                .as_mut()
                .and_then(|bounds| bounds.effect(&shape, site, action))
                .or_else(|| member_write(members, block.iteration()?, site));
            let effect = match action {
                Action::CollectionBegin { collection }
                | Action::CollectionPush { collection, .. }
                | Action::CollectionFinish { collection } => {
                    let builder = &plan.collections()[*collection as usize];
                    json!({"operation":format!("{action:?}"), "collection":collection,
                       "row":row(builder.output())})
                }
                Action::LibraryCall {
                    template,
                    operands,
                    output,
                } => {
                    let sources: Vec<_> = operands.iter().copied().filter_map(row).collect();
                    let result = row(*output);
                    if matches!(template.primitive(), Primitive::CompositePack(_))
                        || (sources.is_empty() && result.is_none())
                    {
                        return None;
                    }
                    json!({"operation":format!("{:?}", template.primitive()), "rows":sources,
                       "result":result})
                }
                _ if block.terminator() == Term::Scalar(Branch::Complete) => {
                    json!({"operation":"publication", "results":plan.outputs().iter()
                      .filter_map(|port| row(port.value())).collect::<Vec<_>>()})
                }
                _ => return None,
            };
            Some(
                json!({"site":site, "parent":block.iteration(), "source":block.origin(),
                    "effect":effect, "proven_extent":local}),
            )
        })
        .collect();

    json!({
        "status":"source obligations remain",
        "extents":bounds.as_ref().map(|bounds| &bounds.extents),
        "expressions":bounds.as_ref().map(|bounds| bounds.graph.records()),
        "first_unresolved_loop":loops.iter().find(|cycle| cycle["invocation_visits"].is_null()),
        "first_unresolved_effect":effects.iter().find(|effect| effect["proven_extent"].is_null()),
        "loops":loops, "effects":effects, "selected_code":"pending",
    })
}
