//! Bound packed header tokens and their shared run-search visits.
use super::{
    Action, CompactPortKind, Loop, Missing, Op, Primitive, Tail, Value, huffman_codes,
    huffman_tree::{add_is, add_left, binary, masked_read, replacement, scalar},
    latest_write::{Place, Resolver},
    phase_gather, phase_sort, phases,
    shapes::{Initializer, Shape, Site},
};
use mech_engine::native_artifact::{NativeCollectionSource as Source, NativeStructuralStep};
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "header_precode.rs"]
pub(super) mod precode;
#[path = "header_pricing.rs"]
pub(super) mod pricing;
#[path = "header_writer.rs"]
pub(super) mod writer;

// Two consecutive trims must refer to adjacent, nonempty regions of
// the same code row. Check both ends before doing any offset arithmetic.
#[derive(Clone, Copy)]
struct Regions {
    split: u64,
    total: u64,
}

impl Regions {
    fn prove(split: u64, first: [u64; 2], second: [u64; 2]) -> Option<Self> {
        let total = second[1];
        if first[0] == 0
            || first[0] > split
            || first[1] != split
            || second[0] != split.checked_add(1)?
            || second[0] > total
        {
            return None;
        }
        // Includes the terminal visit and worst-case replacement traffic.
        total
            .checked_add(SYMBOL_CAPACITY)?
            .checked_mul(total)?
            .checked_mul(4)?;
        Some(Self { split, total })
    }
}
// A packed item reserves its five low bits for the symbol. The row and
// every branch of the source must fit that field.
const SYMBOL_BITS: u32 = 5;
const SYMBOL_CAPACITY: u64 = 1 << SYMBOL_BITS;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) visits: Vec<u64>,
    pub(super) search: RunSearch,
    pub(super) initializers: [Initializer; 2],
    pub(super) writes: [Site; 2],
    pub(super) codes: CodeRow,
    trims: [u32; 2],
    literal_bounds: [u64; 2],
    distance_bounds: [u64; 2],
    pub(super) logical_width_bounds: [u64; 2],
    maximum_width: u64,
    first_width_read: Site,
    maximum_first_width_reads: u64,
    frequency_read: Site,
    maximum_frequency_reads: u64,
    maximum_replacements: u64,
    maximum_replacement_copy_bytes: u64,
    maximum_item: u64,
    maximum_frequency: u64,
    terminal_token_effects: u64,
}

#[derive(Serialize)]
pub(super) struct RunSearch {
    pub(super) iteration: u32,
    backedge: [Site; 2],
    read: Site,
    pub(super) visits_per_header: Vec<u64>,
    terminal_may_read: bool,
    maximum_reads_per_header: u64,
}

#[derive(Serialize)]
pub(super) struct CodeRow {
    selected_code: Value,
    canonical: u32,
    pub(super) append: Site,
    pub(super) degenerate_writes: [Site; 2],
    degenerate_read: Site,
    physical_length: u64,
    pub(super) prefix_copy_bytes: u64,
    pub(super) suffix_copy_bytes: u64,
    frequencies: u64,
    normal_width_bound: u64,
    #[serde(skip)]
    precode_width_bound: u64,
    #[serde(skip)]
    codebook_lane: usize,
}

impl Proof {
    pub(super) fn codebook_domain(&self) -> (u32, usize, u64) {
        (self.codes.canonical, self.codes.codebook_lane, self.codes.physical_length)
    }

    pub(super) fn assembled_codebook(&self) -> (Site, u64) {
        (self.codes.append, self.codes.physical_length)
    }

    pub(super) fn assembled_span(
        &self,
        shape: &Shape<'_, '_>,
        phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
        graph: &mut crate::native_artifact::program::compact_invocation::production_work::WorkDag,
    ) -> Option<(super::super::production_spans::SourceSpan, super::super::production_entry::RowFact)> {
        use super::super::production_entry::{RowExtent, RowFact, RowVersion};
        use super::super::production_spans::SourceSpan;
        use super::scanned_cursor::induction::resources::scan_rows;
        let (site, total) = self.assembled_codebook();
        let scope = shape.scope(site)?;
        let phase = phases.get(&scope)?.as_ref().ok()?;
        if !phase.reaches(1, site)
            || (0..phase.body_visits).any(|ordinal| ordinal != 1 && phase.reaches(ordinal, site))
        {
            return None;
        }
        let Action::LibraryCall { template, operands, output } = shape.action(site) else { return None };
        let &[previous, payload, start, count] = operands.as_ref() else { return None };
        let kind = super::CompactPortKind::U32Row;
        if template.primitive() != Primitive::SequenceAppendSublist
            || [previous, payload, *output].into_iter().any(|row| scan_rows::kind(shape, row) != Some(kind))
            || shape.u64(start) != Some(0)
        {
            return None;
        }
        let width = kind.element_bytes()?;
        let prefix = self.codes.prefix_copy_bytes.checked_div(width)?;
        let elements = shape.u64(count)?;
        if prefix.checked_add(elements)? != total || elements.checked_mul(width)? != self.codes.suffix_copy_bytes {
            return None;
        }
        let version = |value| RowVersion { value, at: site };
        let exact = graph.constant(total);
        let result = RowFact {
            row: version(*output),
            kind,
            extent: RowExtent { exact: Some(exact), minimum: total, upper: exact, reservation: None },
        };
        Some((SourceSpan {
            site, scope: Some(scope), previous: version(previous), payload: version(payload), start, count,
            result: result.row, width: u8::try_from(width).ok()?,
            maximum_bytes: graph.constant(self.codes.suffix_copy_bytes),
            maximum_prefix_bytes: graph.constant(self.codes.prefix_copy_bytes),
        }, result))
    }
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    canonical: &BTreeMap<u32, huffman_codes::Canonical>,
    trims: &BTreeMap<u32, huffman_codes::Trim>,
    gathers: &BTreeMap<u32, Result<phase_gather::Proof, Missing>>,
    sorts: &BTreeMap<u32, phase_sort::Proof>,
) -> BTreeMap<u32, Result<Proof, Missing>> {
    if canonical.is_empty() || trims.is_empty() {
        return BTreeMap::new();
    }
    let resolve = Resolver::new(shape);
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, loop_)| {
            let Loop::Tail(tail) = loop_ else { return None };
            let parent = tail.parent()?;
            let phase = phases.get(&parent)?.as_ref().ok()?;
            let at = tail.initialize();
            let &[
                codes,
                literals,
                count,
                freqs,
                items,
                tokens,
                start,
                end,
                width,
            ] = shape.pack(tail.seed(), at)?
            else {
                return None;
            };
            let [left, right] = binary(shape, count, Op::U64Add, at)?;
            let [offset_end, base] = binary(shape, right, Op::U64Sub, at)?;
            let lit = resolve.resolve(Place::value(literals, at));
            let off = resolve.resolve(Place::value(offset_end, at));
            let &(lit_id, lit_tail) = resolve.tails.get(&lit.value.get())?;
            let &(off_id, off_tail) = resolve.tails.get(&off.value.get())?;
            let lit_trim = trims.get(&lit_id)?;
            let off_trim = trims.get(&off_id)?;
            let regions = Regions::prove(
                shape.u64(base)?,
                lit_trim.result_bounds,
                off_trim.result_bounds,
            )?;
            if left != literals
                || shape.u64(tokens) != Some(0)
                || shape.u64(start) != Some(0)
                || shape.u64(end) != Some(0)
                || !shape.is_zero_u8(width)
            {
                return None;
            }
            let id = id as u32;
            let fail = |reason| (tail.header(), reason);
            let result = (|| {
                let trim_error =
                    fail("checked header runs require both trims of the assembled row");
                for (trim, place) in [(lit_tail, &lit), (off_tail, &off)] {
                    if !place.fields.is_empty()
                        || trim.parent() != Some(parent)
                        || shape
                            .pack(trim.seed(), trim.initialize())
                            .and_then(|seed| seed.first())
                            != Some(&codes)
                        || !shape.definition_precedes(trim.exit(), place.at)
                    {
                        return Err(trim_error);
                    }
                }
                let literal_bounds = lit_trim.result_bounds;
                let [off_min, off_max] = off_trim.result_bounds;
                let distance_bounds = [
                    off_min.checked_sub(regions.split).ok_or(trim_error)?,
                    off_max.checked_sub(regions.split).ok_or(trim_error)?,
                ];

                let code_error =
                    fail("checked header runs require paired canonical or width-one code rows");
                let visit_phases: Vec<_> = (0..phase.body_visits)
                    .map(|visit| phase.reaches(visit, at))
                    .collect();
                if visit_phases != [false, true, false] {
                    return Err(code_error);
                }
                let code_row = assembled_codes(
                    shape, &resolve, parent, phase, codes, at, canonical, gathers, sorts, regions,
                )
                .ok_or(code_error)?;

                let row_error = fail("checked header token rows must cover both trimmed regions");
                let initializers = [
                    zero_row(shape, parent, freqs, at, code_row.frequencies).ok_or(row_error)?,
                    zero_row(shape, parent, items, at, regions.total).ok_or(row_error)?,
                ];
                if initializers.iter().any(|initializer| {
                    visit_phases
                        .iter()
                        .enumerate()
                        .any(|(phase_index, &reached)| {
                            phase.reaches(phase_index as u64, initializer.header) != reached
                        })
                }) {
                    return Err(row_error);
                }
                let body_error =
                    fail("checked header runs require bounded run, token and row transport");
                let body = prove_body(
                    shape,
                    &resolve,
                    id,
                    tail,
                    regions,
                    code_row.frequencies,
                    code_row.normal_width_bound.max(1),
                )
                .ok_or(body_error)?;
                let logical_width_bounds = [
                    literal_bounds[0] + distance_bounds[0],
                    literal_bounds[1] + distance_bounds[1],
                ];
                let h = logical_width_bounds[1];
                let visits = visit_phases
                    .iter()
                    .map(|&visit| if visit { h + 1 } else { 0 })
                    .collect();
                // Every run's search starts at start+1 and visits limit once
                // at termination. The next search starts at limit+1. Thus
                // the visited intervals partition 1..=H across this header.
                let visits_per_header = visit_phases
                    .iter()
                    .map(|&visit| if visit { h } else { 0 })
                    .collect();
                let maximum_replacement_copy_bytes = h * (code_row.frequencies + regions.total) * 4;
                Ok(Proof {
                    header: tail.header(),
                    backedge: [tail.latch(), tail.header()],
                    visits,
                    search: RunSearch {
                        iteration: body.search_id,
                        backedge: body.search_backedge,
                        read: body.search_read,
                        visits_per_header,
                        terminal_may_read: true,
                        maximum_reads_per_header: h,
                    },
                    initializers,
                    writes: body.writes,
                    maximum_width: code_row.normal_width_bound.max(1),
                    codes: code_row,
                    trims: [lit_id, off_id],
                    literal_bounds,
                    distance_bounds,
                    logical_width_bounds,
                    first_width_read: body.width_read,
                    maximum_first_width_reads: h,
                    frequency_read: body.frequency_read,
                    maximum_frequency_reads: h,
                    maximum_replacements: 2 * h,
                    maximum_replacement_copy_bytes,
                    maximum_item: body.maximum_item,
                    maximum_frequency: h,
                    terminal_token_effects: 0,
                })
            })();
            Some((id, result))
        })
        .collect()
}

fn zero_row(
    shape: &Shape<'_, '_>,
    parent: u32,
    row: Value,
    at: Site,
    count: u64,
) -> Option<Initializer> {
    let (id, builder) = shape
        .plan()
        .collections()
        .iter()
        .enumerate()
        .find(|(_, builder)| builder.output() == row)?;
    let &[cursor] = builder.generators() else {
        return None;
    };
    let Loop::Collection(cursor) = &shape.plan().iterations()[cursor as usize] else {
        return None;
    };
    let Source::U64Range(range) = cursor.source() else {
        return None;
    };
    let last = shape.u64(range.operands()[1])?;
    let initializer = shape.zero_row(id, CompactPortKind::U32Row, Some(parent), at, last)?;
    (initializer.yields == count).then_some(initializer)
}

type Selection = (Site, Value, [(Value, Site); 2]);

fn selection(
    shape: &Shape<'_, '_>,
    value: Value,
    at: Site,
    matches: impl Fn(Value, Site) -> bool,
) -> Option<Selection> {
    for (site, _) in branches(shape, shape.scope(at)?) {
        let (predicate, _, _) = shape.branch(site)?;
        if matches(predicate, site)
            && let Some((guard, values)) = shape.values_selected_by(value, predicate, at)
        {
            return Some((guard, predicate, values));
        }
    }
    None
}

pub(super) fn branches<'a>(shape: &'a Shape<'_, '_>, id: u32) -> impl Iterator<Item = (Site, Value)> + 'a {
    scoped_branches(shape, Some(id))
}

pub(super) fn scoped_branches<'a>(shape: &'a Shape<'_, '_>, parent: Option<u32>) -> impl Iterator<Item = (Site, Value)> + 'a {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(move |(site, block)| {
            if block.iteration() != parent {
                return None;
            }
            let site = site as Site;
            Some((site, shape.branch(site)?.0))
        })
}

fn is_literal_test(
    shape: &Shape<'_, '_>,
    predicate: Value,
    op: Op,
    operand: Value,
    expected: u64,
    at: Site,
) -> bool {
    binary(shape, predicate, op, at)
        .is_some_and(|[left, right]| left == operand && shape.u64(right) == Some(expected))
}

fn row_write(
    shape: &Shape<'_, '_>,
    updated: Value,
    at: Site,
) -> Option<(Site, Value, Value, Value)> {
    let site = shape.site(updated)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    let &[row, value, selector] = operands.as_ref() else {
        return None;
    };
    (template.primitive() == Primitive::MatrixIndexedReplace
        && *output == updated
        && shape.definition_precedes(site, at))
    .then_some((site, row, value, selector))
}

fn assembled_codes(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    phase: &phases::Proof,
    codes: Value,
    at: Site,
    canonical: &BTreeMap<u32, huffman_codes::Canonical>,
    gathers: &BTreeMap<u32, Result<phase_gather::Proof, Missing>>,
    sorts: &BTreeMap<u32, phase_sort::Proof>,
    regions: Regions,
) -> Option<CodeRow> {
    let Loop::Tail(parent) = &shape.plan().iterations()[id as usize] else {
        return None;
    };
    let phase_test = |predicate, site, ordinal| {
        binary(shape, predicate, Op::U64Eq, site).is_some_and(|[rank, constant]| {
            shape.lane(parent.carrier(), rank) == Some(phase.phase_lane())
                && shape.u64(constant) == Some(ordinal)
        })
    };
    let (_, _, [(code, code_use), (other, other_use)]) =
        selection(shape, codes, at, |test, site| phase_test(test, site, 0))?;
    let (_, offset_phase, [(combined, combined_use), (old, old_use)]) =
        selection(shape, other, other_use, |test, site| {
            phase_test(test, site, 1)
        })?;
    let combined = shape.packed_source(combined, combined_use);
    let append = shape.site(combined)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(append)
    else {
        return None;
    };
    let &[prefix, suffix, begin, size] = operands.as_ref() else {
        return None;
    };
    let lane = shape.lane(parent.carrier(), prefix)? as usize;
    if template.primitive() != Primitive::SequenceAppendSublist
        || *output != combined
        || suffix != code
        || shape.u64(begin) != Some(0)
        || shape.u64(size) != Some(regions.total - regions.split)
        || shape.packed_source(old, old_use) != prefix
        || shape.pack(parent.next(), parent.latch())?.get(lane) != Some(&codes)
        || !shape.definition_precedes(append, combined_use)
    {
        return None;
    }

    let (_, small, [(degenerate, deg_use), (normal, normal_use)]) =
        selection(shape, code, code_use, |test, site| {
            binary(shape, test, Op::U64Lt, site)
                .is_some_and(|[_, bound]| shape.u64(bound) == Some(2))
        })?;
    let [used, _] = binary(shape, small, Op::U64Lt, code_use)?;
    let normal = resolve.resolve(Place::value(normal, normal_use));
    let &(canonical_id, normal_loop) = resolve.tails.get(&normal.value.get())?;
    let normal_proof = canonical.get(&canonical_id)?;
    let frequencies = normal_proof.visits.get(2)?.checked_sub(1)?;
    if !(1..=SYMBOL_CAPACITY).contains(&frequencies)
        || !normal.fields.is_empty()
        || normal_loop.parent() != Some(id)
        || !shape.definition_precedes(normal_loop.exit(), normal.at)
        || normal_proof.maximum_width > 15
        || normal_proof.visits
            != [
                regions.split + 1,
                regions.total - regions.split + 1,
                frequencies + 1,
            ]
    {
        return None;
    }
    let Loop::Tail(widths) = &shape.plan().iterations()[normal_proof.width_source as usize] else {
        return None;
    };
    let &[_, blank, ..] = shape.pack(widths.seed(), widths.initialize())? else {
        return None;
    };

    let degenerate = shape.packed_source(degenerate, deg_use);
    let (second, first_row, one_code, selector) = row_write(shape, degenerate, deg_use)?;
    let (first, first_blank, zero_code, first_selector) = row_write(shape, first_row, second)?;
    if first_blank != blank
        || shape.u32(zero_code) != Some(1 << 16)
        || shape.u32(one_code) != Some((1 << 16) | 1)
        || add_left(shape, first_selector, 1, first).and_then(|ordinal| shape.u64(ordinal))
            != Some(0)
    {
        return None;
    }
    let nonzero = add_left(shape, selector, 1, second)?;
    let (_, nonzero_test, [(symbol, _), (one, _)]) =
        selection(shape, nonzero, second, |test, site| {
            binary(shape, test, Op::U64Ne, site).is_some_and(|[_, zero]| shape.u64(zero) == Some(0))
        })?;
    if !is_literal_test(shape, nonzero_test, Op::U64Ne, symbol, 0, second)
        || shape.u64(one) != Some(1)
    {
        return None;
    }
    let (_, _, [(masked, mask_at), (zero, _)]) = selection(shape, symbol, second, |test, site| {
        is_literal_test(shape, test, Op::U64Eq, used, 1, site)
    })?;
    let (sorted, ordinal, degenerate_read) = masked_read(shape, masked, 1023, mask_at)?;
    if shape.u64(zero) != Some(0) || shape.u64(ordinal) != Some(0) {
        return None;
    }

    // The literal-only arm contributes the scratch row and used=0. It
    // cannot select the guarded symbol read. Otherwise the row and count
    // come from the same proved gather and ordinal-preserving sort.
    let (pair, 0) = shape.frame_projection(sorted)? else {
        return None;
    };
    if shape.frame_projection(used) != Some((pair, 1)) {
        return None;
    }
    let (_, _, [(empty, empty_at), (populated, populated_at)]) =
        selection(shape, pair, shape.site(sorted)?, |test, site| {
            binary(shape, test, Op::BoolAnd, site)
                .is_some_and(|operands| operands.contains(&offset_phase))
        })?;
    let &[scratch, empty_count] = shape.pack(empty, empty_at)? else {
        return None;
    };
    let &[sorted, used] = shape.pack(populated, populated_at)? else {
        return None;
    };
    let sorted = resolve.resolve(Place::value(sorted, populated_at));
    let used = resolve.resolve(Place::value(used, populated_at));
    let &(sort_id, sort) = resolve.tails.get(&sorted.value.get())?;
    let &(gather_id, gather) = resolve.tails.get(&used.value.get())?;
    let sorted_proof = sorts.get(&sort_id)?;
    let gathered = gathers.get(&gather_id)?.as_ref().ok()?;
    if shape.u64(empty_count) != Some(0)
        || !sorted.fields.is_empty()
        || used.fields != [1]
        || sort.parent() != Some(id)
        || gather.parent() != Some(id)
        || sorted_proof.gather != gather_id
        || !sorted_proof.preserves_ordinals
        || gathered.symbols != [regions.split, regions.total - regions.split, frequencies]
        || gathered.ordinal_bits != 10
        || !shape.definition_precedes(sort.exit(), sorted.at)
        || !shape.definition_precedes(gather.exit(), used.at)
        || !phase.rows.iter().any(|row| {
            shape.plan().collections()[row.initializer.collection as usize].output() == scratch
        })
    {
        return None;
    }
    Some(CodeRow {
        selected_code: code,
        canonical: canonical_id,
        append,
        degenerate_writes: [first, second],
        degenerate_read,
        physical_length: regions.total,
        prefix_copy_bytes: regions.split * 4,
        suffix_copy_bytes: (regions.total - regions.split) * 4,
        frequencies,
        normal_width_bound: normal_proof.maximum_width,
        precode_width_bound: normal_proof.final_phase_width,
        codebook_lane: lane,
    })
}

struct Body {
    maximum_item: u64,
    writes: [Site; 2],
    width_read: Site,
    frequency_read: Site,
    search_id: u32,
    search_backedge: [Site; 2],
    search_read: Site,
}

fn prove_body(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
    regions: Regions,
    frequencies: u64,
    maximum_width: u64,
) -> Option<Body> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let carrier = tail.carrier();
    let &[
        codes,
        literals,
        number,
        next_freqs,
        next_items,
        next_count,
        next_start,
        next_end,
        next_value,
    ] = shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    let ((_, more), start) = branches(shape, id).find_map(|(site, test)| {
        let [start, length] = binary(shape, test, Op::U64Ne, site)?;
        (length == number
            && shape.lane(carrier, start) == Some(6)
            && shape.true_edge_precedes(site, latch))
        .then_some(((site, test), start))
    })?;
    if !branches(shape, id)
        .any(|(site, test)| test == more && shape.branch_edge_precedes(site, false, tail.finish()))
    {
        return None;
    }
    let (frame, _) = shape.frame_projection(next_freqs)?;
    let steps = [
        next_freqs, next_items, next_count, next_start, next_end, next_value,
    ];
    if [codes, literals, number]
        .into_iter()
        .enumerate()
        .any(|(lane, value)| shape.lane(carrier, value) != Some(lane as u32))
        || steps
            .into_iter()
            .enumerate()
            .any(|(lane, value)| shape.frame_projection(value) != Some((frame, lane)))
    {
        return None;
    }
    let (active, [(changed, at), (unchanged, idle)]) =
        shape.values_selected_by(frame, more, shape.site(next_freqs)?)?;
    let &[freqs, items, count, idle_start, end, cached] = shape.pack(unchanged, idle)? else {
        return None;
    };
    let idle_state = [freqs, items, count, idle_start, end, cached];
    if idle_start != start
        || idle_state
            .into_iter()
            .enumerate()
            .any(|(lane, value)| shape.lane(carrier, value) != Some((lane + 3) as u32))
        || shape.pack(tail.returned(), tail.finish())? != [freqs, items, count]
    {
        return None;
    }
    let &[new_freqs, new_items, count_after, start_after, limit, width] =
        shape.pack(changed, at)?
    else {
        return None;
    };
    let new_freqs = shape.packed_source(new_freqs, at);
    let new_items = shape.packed_source(new_items, at);
    let count_after = shape.packed_source(count_after, at);
    let (frequency_write, frequency_row, incremented, frequency_at) =
        row_write(shape, new_freqs, at)?;
    let (item_write, item_row, item, item_at) = replacement(shape, new_items, at)?;
    let symbol = add_left(shape, frequency_at, 1, frequency_write)?;
    let symbol = tuple_source(shape, symbol, frequency_write);
    let [word, one] = binary(shape, incremented, Op::U32Add, frequency_write)?;
    let (read_row, read_index, frequency_read) = shape.guarded_u32(word, frequency_write)?;
    if frequency_row != freqs
        || read_row != freqs
        || tuple_source(shape, read_index, frequency_read) != symbol
        || !shape.is_one_u32(one)
        || item_row != items
        || !add_is(shape, item_at, count, 1, item_write)
        || !add_is(shape, count_after, count, 1, at)
    {
        return None;
    }

    let [from, consumed] = binary(shape, start_after, Op::U64Add, at)?;
    if from != start {
        return None;
    }
    let start_step = shape.site(start_after)?;
    let consumed = tuple_source(shape, consumed, start_step);
    let [item_symbol, shifted] = binary(shape, item, Op::U64BitOr, item_write)?;
    let [low_extra, five] = binary(shape, shifted, Op::U64ShlWrap, item_write)?;
    let &[narrow] = scalar(shape, low_extra, Op::U32ToU64, item_write)? else {
        return None;
    };
    let &[masked] = scalar(shape, narrow, Op::U64ToU32, item_write)? else {
        return None;
    };
    let [extra, mask] = binary(shape, masked, Op::U64BitAnd, item_write)?;
    let extra = tuple_source(shape, extra, item_write);
    let [before_subtract, minimum] = binary(shape, extra, Op::U64Sub, item_write)?;
    if tuple_source(shape, item_symbol, item_write) != symbol
        || before_subtract != consumed
        || shape.u64(mask) != Some(u64::from(u32::MAX))
        || shape.u64(five) != Some(u64::from(SYMBOL_BITS))
    {
        return None;
    }

    let first_test = |test, site| binary(shape, test, Op::U64Eq, site) == Some([start, end]);
    let (width_guard, first, [(new_width, width_at), (previous_width, _)]) =
        selection(shape, width, at, first_test)?;
    let (search_guard, _, [(search_out, search_at), (previous_end, _)]) =
        selection(shape, limit, at, |test, _| test == first)?;
    let width_read = lookup(shape, new_width, width_at, codes, literals, start, regions)?;
    let search = resolve.resolve(Place::value(search_out, search_at));
    let &(search_id, search_loop) = resolve.tails.get(&search.value.get())?;
    if previous_width != cached
        || previous_end != end
        || !search.fields.is_empty()
        || search_loop.parent() != Some(id)
        || !shape.definition_precedes(search_loop.exit(), search.at)
        || !shape.true_edge_precedes(width_guard, width_read)
        || !shape.true_edge_precedes(search_guard, search_loop.initialize())
    {
        return None;
    }
    let search_read = prove_search(
        shape,
        search_id,
        search_loop,
        regions,
        codes,
        literals,
        number,
        width,
        start,
    )?;
    let maximum_item = verify_tokens(
        shape,
        at,
        start,
        limit,
        width,
        symbol,
        minimum,
        consumed,
        frequencies,
        maximum_width,
    )?;

    let writes = [frequency_write, item_write];
    if !effects(
        shape,
        id,
        &[width_read, frequency_read],
        &writes,
        Some(search_id),
        Some(active),
    ) || !effects(shape, search_id, &[search_read], &[], None, None)
        || !shape.true_edge_precedes(active, search_loop.initialize())
        || shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .any(|(other, loop_)| {
                let loop_ = loop_.as_ref();
                (loop_.parent() == Some(id) && other != search_id as usize)
                    || loop_.parent() == Some(search_id)
            })
    {
        return None;
    }

    // On a fresh run the checked search yields start<limit<=H. Its
    // equality guard ensures the visited widths belong to cached_width.
    // On continuation the backedge carries exactly limit and width for
    // that same code row. Every branch advances by 1..remaining widths.
    // Therefore count+1 <= start+consumed <= limit. The two bounded
    // replacements preserve zero suffixes and sum(freqs)=count.
    Some(Body {
        maximum_item,
        writes,
        width_read,
        frequency_read,
        search_id,
        search_backedge: [search_loop.latch(), search_loop.header()],
        search_read,
    })
}

fn lookup(
    shape: &Shape<'_, '_>,
    result: Value,
    at: Site,
    codes: Value,
    literals: Value,
    ordinal: Value,
    regions: Regions,
) -> Option<Site> {
    let &[value] = scalar(shape, result, Op::U64ToU8, at)? else {
        return None;
    };
    let [high, byte_mask] = binary(shape, value, Op::U64BitAnd, at)?;
    let (row, physical, read) = huffman_codes::shifted_u32_read(shape, high, 16, at)?;
    let (_, _, [(low, _), (offset, offset_use)]) =
        selection(shape, physical, read, |test, site| {
            binary(shape, test, Op::U64Lt, site) == Some([ordinal, literals])
        })?;
    let [logical, delta] = binary(shape, offset, Op::U64WrappingAdd, offset_use)?;
    let [base, trimmed] = binary(shape, delta, Op::U64WrappingSub, offset_use)?;
    // Every live ordinal maps below split + suffix length. At the
    // terminal ordinal the guarded getter may fall back to zero.
    (shape.u64(byte_mask) == Some(255)
        && row == codes
        && low == ordinal
        && logical == ordinal
        && shape.u64(base) == Some(regions.split)
        && trimmed == literals)
        .then_some(read)
}

fn prove_search(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    regions: Regions,
    codes: Value,
    literals: Value,
    number: Value,
    width: Value,
    start: Value,
) -> Option<Site> {
    shape.tail_geometry(id, tail)?;
    let at = tail.initialize();
    let &[row, split, length, value, entry] = shape.pack(tail.seed(), at)? else {
        return None;
    };
    if [row, split, length, value] != [codes, literals, number, width]
        || !add_is(shape, entry, start, 1, at)
    {
        return None;
    }
    let latch = tail.latch();
    let &[row, split, length, width, next] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let rank = add_left(shape, next, 1, latch)?;
    if [row, split, length, width, rank]
        .into_iter()
        .enumerate()
        .any(|(lane, value)| shape.lane(tail.carrier(), value) != Some(lane as u32))
        || shape.packed_source(tail.returned(), tail.finish()) != rank
    {
        return None;
    }
    let (condition, read) = branches(shape, id).find_map(|(site, test)| {
        let [not_end, same_width] = binary(shape, test, Op::BoolAnd, site)?;
        let [given, found] = binary(shape, same_width, Op::U8Eq, site)?;
        let read = lookup(shape, found, site, row, split, rank, regions)?;
        (given == width
            && binary(shape, not_end, Op::U64Ne, site) == Some([rank, length])
            && shape.true_edge_precedes(site, latch))
        .then_some((test, read))
    })?;
    branches(shape, id)
        .any(|(site, test)| {
            test == condition && shape.branch_edge_precedes(site, false, tail.finish())
        })
        .then_some(read)
}

fn verify_tokens(
    shape: &Shape<'_, '_>,
    at: Site,
    start: Value,
    limit: Value,
    width: Value,
    symbol: Value,
    minimum: Value,
    consumed: Value,
    frequencies: u64,
    maximum_width: u64,
) -> Option<u64> {
    let (guard, test, [remaining, maximum]) = shape.boolean_selection(consumed, at)?;
    let [lower, upper] = binary(shape, test, Op::U64Lt, guard)?;
    if [lower, upper] != [remaining, maximum]
        || binary(shape, remaining, Op::U64Sub, guard) != Some([limit, start])
    {
        return None;
    }
    let (frame, 0, use_site) = tuple_projection(shape, symbol)? else {
        return None;
    };
    if tuple_projection(shape, minimum).map(|(source, lane, _)| (source, lane)) != Some((frame, 1))
        || tuple_projection(shape, maximum).map(|(source, lane, _)| (source, lane))
            != Some((frame, 2))
    {
        return None;
    }
    let mut pending = vec![(frame, use_site, 1_u64)];
    let mut visited = std::collections::BTreeSet::new();
    let mut maximum_item = 0;
    while let Some((tuple, site, lower)) = pending.pop() {
        if !visited.insert((tuple.get(), site, lower)) {
            return None;
        }
        if let Some(&[tag, least, most]) = shape.pack(tuple, site) {
            let upper = if scalar(shape, tag, Op::U8ToU64, site) == Some(&[width]) {
                maximum_width
            } else {
                shape.u64(tag)?
            };
            maximum_item = maximum_item.max(item_bound(
                frequencies,
                upper,
                lower,
                shape.u64(least)?,
                shape.u64(most)?,
            )?);
            continue;
        }
        // An unrecognized predicate contributes no new facts. A true
        // conjunction implies both operands, so either may strengthen
        // the lower bound on the remaining run.
        let (guard, test, [yes, no]) = selection(shape, tuple, site, |_, _| true)?;
        let mut bound = lower;
        for condition in binary(shape, test, Op::BoolAnd, guard).unwrap_or([test, test]) {
            if let Some([lhs, rhs]) = binary(shape, condition, Op::U64Ge, guard)
                && lhs == remaining
                && let Some(minimum) = shape.u64(rhs)
            {
                bound = bound.max(minimum);
            }
        }
        pending.push((yes.0, yes.1, bound));
        pending.push((no.0, no.1, lower));
    }
    Some(maximum_item)
}

// consumed = min(remaining, maximum). The extra field subtracts minimum,
// so both operands must reach minimum on the path that selected this tuple.
fn item_bound(
    frequencies: u64,
    tag: u64,
    remaining: u64,
    minimum: u64,
    maximum: u64,
) -> Option<u64> {
    if tag >= frequencies || frequencies > SYMBOL_CAPACITY || minimum == 0 || minimum > remaining {
        return None;
    }
    let extra = maximum.checked_sub(minimum)?;
    if extra > u64::from(u32::MAX) >> SYMBOL_BITS {
        return None;
    }
    Some(tag | (extra << SYMBOL_BITS))
}

// Scalar-only tuples do not carry a buffer frame. Follow their exact
// checked structural projections through a dominating pack as well.
pub(super) fn tuple_projection(shape: &Shape<'_, '_>, value: Value) -> Option<(Value, usize, Site)> {
    let at = shape.site(value)?;
    let Action::Structural {
        source,
        path,
        output,
        ..
    } = shape.action(at)
    else {
        return None;
    };
    let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
        return None;
    };
    (*output == value).then_some((*source, *ordinal as usize, at))
}

pub(super) fn tuple_source(shape: &Shape<'_, '_>, mut value: Value, mut use_site: Site) -> Value {
    loop {
        value = shape.packed_source(value, use_site);
        let Some((frame, ordinal, at)) = tuple_projection(shape, value) else {
            break;
        };
        let Some(&operand) = shape.pack(frame, at).and_then(|args| args.get(ordinal)) else {
            break;
        };
        if !shape.definition_precedes(at, use_site) {
            break;
        }
        value = operand;
        use_site = at;
    }
    value
}

fn effects(
    shape: &Shape<'_, '_>,
    id: u32,
    reads: &[Site],
    writes: &[Site],
    child: Option<u32>,
    active: Option<Site>,
) -> bool {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .all(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
                return true;
            }
            let on_active_path =
                || active.is_none_or(|guard| shape.true_edge_precedes(guard, site));
            match block.action() {
                Action::Scalar(_) | Action::Structural { .. } => true,
                Action::Latch { iteration } => *iteration == id,
                Action::Initialize { iteration } => Some(*iteration) == child && on_active_path(),
                Action::LibraryCall { template, .. } => match template.primitive() {
                    Primitive::CompositePack(_) | Primitive::SequenceLength => true,
                    Primitive::MatrixScalarAccess => reads.contains(&site) && on_active_path(),
                    Primitive::MatrixIndexedReplace => writes.contains(&site) && on_active_path(),
                    _ => false,
                },
                _ => false,
            }
        })
}

/// Packed, fixed alphabets use the same run body as phased builders.
/// Only the origin of the assembled code row and its activation differ.
#[derive(Serialize)]
pub(super) struct DirectRuns {
    pub(super) frequencies: u64,
    pub(super) maximum_items: u64,
    pub(super) search: u32,
    pub(super) writes: [Site; 2],
    trims: [u32; 2],
    row: super::scanned_cursor::induction::resources::scan_rows::Proof,
}

pub(super) fn direct_runs(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
    row: super::scanned_cursor::induction::resources::scan_rows::Proof,
    maximum_width: u64,
) -> Option<DirectRuns> {
    let init = tail.initialize();
    let &[codes, literal, number, freqs, items, tokens, start, end, width] =
        shape.pack(tail.seed(), init)? else { return None };
    let [left, distance] = binary(shape, number, Op::U64Add, init)?;
    let [offset, base] = binary(shape, distance, Op::U64Sub, init)?;
    let current = row.row;
    if left != literal
        || current.row.value != codes
        || current.row.at != init
        || current.kind != CompactPortKind::U32Row
        || !shape.is_zero_u8(width)
        || [tokens, start, end].map(|v| shape.u64(v)) != [Some(0); 3]
    {
        return None;
    }
    let trim = |value: Value| {
        let &(id, child) = resolver.tails.get(&value.get())?;
        let proof = huffman_codes::trim_suffix(shape, id, child)?;
        (child.parent() == tail.parent() && shape.definition_precedes(child.exit(), init)
            && shape.pack(child.seed(), child.initialize())?.first() == Some(&codes))
        .then_some((id, proof.result_bounds))
    };
    let (left, first) = trim(literal)?;
    let (right, second) = trim(offset)?;
    let regions = Regions::prove(shape.u64(base)?, first, second)?;
    if current.extent.minimum < regions.total {
        return None;
    }
    let trims = [left, right];
    let frequencies = shape
        .zero_initializer(freqs, tail, CompactPortKind::U32Row)
        .ok()?
        .yields;
    if !(1..=SYMBOL_CAPACITY).contains(&frequencies)
        || shape
            .zero_initializer(items, tail, CompactPortKind::U32Row)
            .ok()?
            .yields
            != regions.total
    {
        return None;
    }
    let body = prove_body(
        shape,
        resolver,
        id,
        tail,
        regions,
        frequencies,
        maximum_width,
    )?;
    Some(DirectRuns {
        frequencies,
        maximum_items: regions.total,
        search: body.search_id,
        writes: body.writes,
        trims,
        row,
    })
}

#[cfg(test)]
mod region_tests {
    use super::{Regions, item_bound};

    #[test]
    fn every_packed_run_needs_a_valid_index_and_enough_input() {
        assert_eq!(item_bound(23, 22, 8, 6, 41), Some(22 | (35 << 5)));
        assert_eq!(item_bound(11, 0, 1, 1, 1), Some(0));
        assert_eq!(item_bound(11, 11, 1, 1, 1), None);
        assert_eq!(item_bound(23, 4, 5, 6, 41), None);
        assert_eq!(item_bound(23, 4, 6, 6, 5), None);
        assert_eq!(item_bound(23, 4, 1, 0, 2), None);
        assert_eq!(item_bound(23, 4, 1, 1, u64::MAX), None);
    }

    #[test]
    fn accepts_different_alphabets_but_rejects_overlap_gaps_and_overflow() {
        assert!(Regions::prove(271, [257, 271], [272, 300]).is_some());
        assert!(Regions::prove(271, [257, 271], [271, 300]).is_none());
        assert!(Regions::prove(271, [257, 271], [273, 300]).is_none());
        assert!(Regions::prove(271, [257, 271], [272, u64::MAX]).is_none());
    }
}
