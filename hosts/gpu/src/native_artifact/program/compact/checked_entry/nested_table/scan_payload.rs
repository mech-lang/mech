//! Walk the current collected block and carry its current compressed output.

use super::super::super::super::header_runs::{
    precode::writer as flushes, tuple_projection, tuple_source,
};
use super::{
    Action, CompactPortKind, Kind, Loop, Op, Place, Primitive, Resolver, Scalar, Shape, Site,
    SourceValue as Value, Tail, binary, guarded_read, parse_passes, parse_path, path_tally,
    read_offset, scan_header_items, scan_payload_output, scan_payload_tail, scan_stored_block,
};
use super::{ResourceMembers, scan_payload_width};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    backedge: [Site; 2],
    active: Site,
    cursor: Value,
    advance: Value,
    block_length: Value,
    input: Value,
    current_prefix: Value,
    result: Value,
    pub(super) append: Site,
    path_guard: Site,
    pub(super) node_read: Site,
    pub(super) minimum_nodes: u64,
    pub(super) block_cap: u64,
    quad_guard: Site,
    partial: u32,
    tally_node_read: Site,
    pub(super) output: scan_payload_output::Proof,
    quad_reads: [Site; 4],
    #[serde(skip)]
    pub(super) table_reads: Vec<(Site, CompactPortKind, u64)>,
    pub(super) widths: scan_payload_width::Proof,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) writer_extent: Option<super::scan_writer_extent::Proof>,
}

impl Proof {
    pub(super) fn quad_reads(&self) -> [Site; 4] {
        self.quad_reads
    }
}

struct Body {
    cursor: Value,
    begin: Value,
    length: Value,
    input: Value,
    items: Value,
    top: Value,
    literal: Value,
    words: Value,
    recipes: Value,
    slots: Value,
    width: Value,
    prefix: Value,
    advance: Value,
    choices: Value,
    active: Value,
    active_guard: Site,
    append: Site,
}

type Arm = (Value, Site);

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    header: &scan_header_items::Proof,
    pass_id: u32,
    pass: &parse_passes::Proof,
    path: &parse_path::Proof,
    tally: &path_tally::Proof,
    stored: &scan_stored_block::Proof,
    members: &ResourceMembers<'_>,
    entry_guard: Site,
) -> Option<(Proof, scan_payload_tail::Proof)> {
    if header.payload_iteration() != id {
        return None;
    }
    let init = tail.initialize();
    let seed = shape.pack(tail.seed(), init)?;
    if shape.u64(*seed.get(8)?) != Some(0) {
        return None;
    }
    let body = body(shape, id, tail)?;
    let Loop::Tail(planner) = shape.plan().iterations().get(pass_id as usize)? else {
        return None;
    };
    let resolver = Resolver::new(shape);
    let [items, top, literal] = [seed[6], seed[7], seed[9]];
    planned_path(shape, &resolver, planner, pass, [items, top, literal], init)?;
    let (choice, [(active, active_at), (empty, empty_at)]) =
        shape.values_selected_by(body.choices, body.active, shape.site(body.advance)?)?;
    if shape
        .pack(empty, empty_at)?
        .iter()
        .any(|&value| shape.u64(value) != Some(0))
    {
        return None;
    }
    let (path_guard, [(literal_arm, literal_at), (path_arm, path_at)]) =
        shape.values_selected_by(active, body.literal, active_at)?;
    let [_, _, length] = *shape.pack(path_arm, path_at)? else {
        return None;
    };
    let node_read = node_selector(shape, &body, length, path_at, tally.length_mask())?;
    if !shape.true_edge_precedes(choice, path_guard)
        || !shape.branch_edge_precedes(path_guard, false, node_read)
    {
        return None;
    }
    let [quad_guard, tail_id] =
        literal_progress(shape, &resolver, id, &body, (literal_arm, literal_at))?;
    let Loop::Tail(partial) = shape.plan().iterations().get(tail_id as usize)? else {
        return None;
    };
    let literal_arguments = literal_arguments(shape, id, &body, literal_at)?;
    let tail_proof = scan_payload_tail::derive(shape, tail_id, partial, literal_arguments, 3)?;
    if !shape.true_edge_precedes(path_guard, partial.initialize())
        || shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .any(|(other, scope)| other as u32 != tail_id && scope.as_ref().parent() == Some(id))
    {
        return None;
    }
    let widths = scan_payload_width::derive(
        shape,
        init,
        [seed[10], seed[11], seed[12]],
        [body.words, body.recipes],
        (body.width, body.append),
        header,
        pass,
        members,
        partial,
    )?;
    let output = scan_payload_output::derive(
        shape,
        tail,
        stored,
        seed[10],
        widths.maximum_literal_width,
        pass.rows.sentinel,
        entry_guard,
    )?;
    let (quad_reads, table_reads) = reads(
        shape,
        id,
        &body,
        quad_guard,
        literal_arguments[1],
        node_read,
        &widths,
    )?;
    Some((
        Proof {
            backedge: [tail.latch(), tail.header()],
            active: body.active_guard,
            cursor: body.cursor,
            advance: body.advance,
            block_length: body.length,
            input: body.input,
            current_prefix: body.prefix,
            result: tail.result(),
            append: body.append,
            path_guard,
            node_read,
            minimum_nodes: path.nodes.prefix_elements,
            block_cap: path.block_cap,
            quad_guard,
            partial: tail_id,
            tally_node_read: tally.node_read,
            output,
            quad_reads,
            table_reads,
            widths,
            writer_extent: None,
        },
        tail_proof,
    ))
}

fn planned_path(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    planner: &Tail,
    pass: &parse_passes::Proof,
    [items, top, literal_only]: [Value; 3],
    at: Site,
) -> Option<()> {
    pass.path_for_writer(shape, planner)?;
    let [extent, one] = binary(shape, top, Op::U64WrappingSub, at)?;
    let (_, [same_items]) = parse_passes::call(shape, extent, Primitive::SequenceLength, at)?;
    let [flag, zero] = binary(shape, literal_only, Op::U64Eq, at)?;
    if same_items != items || shape.u64(one) != Some(1) || shape.u64(zero) != Some(0) {
        return None;
    }
    for (value, field) in [(items, 0), (flag, 3)] {
        let source = resolver.resolve(Place::value(value, at));
        if source.fields != [0, field]
            || source.value != planner.result()
            || !shape.definition_precedes(planner.exit(), source.at)
        {
            return None;
        }
    }
    Some(())
}

fn body(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<Body> {
    shape.tail_geometry(id, tail)?;
    let finish = tail.finish();
    let latch = tail.latch();
    let &[
        row,
        bits,
        count,
        input,
        begin,
        length,
        items,
        top,
        updated,
        literal,
        words,
        recipes,
        slots,
    ] = shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    let [cursor, advance] = binary(shape, updated, Op::U64WrappingAdd, latch)?;
    let (choices, 2, _) = tuple_projection(shape, advance)? else {
        return None;
    };
    let state = flushes::state_frame(shape, [row, bits, count])?;
    if [
        input, begin, length, items, top, cursor, literal, words, recipes, slots,
    ]
    .into_iter()
    .enumerate()
    .any(|(lane, value)| shape.lane(tail.carrier(), value) != Some((lane + 3) as u32))
        || shape.packed_source(tail.returned(), finish) != state
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if (*source, *output) == (tail.returned(), tail.result()))
    {
        return None;
    }
    let at = shape.site(row)?;
    let (active, guard, [(updated_frame, used), (idle, idle_at)]) =
        super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
            (binary(shape, test, Op::U64Ne, site) == Some([cursor, length])).then(|| {
                shape
                    .values_selected_by(state, test, at)
                    .map(|(guard, arms)| (test, guard, arms))
            })?
        })?;
    if !super::super::branches(shape, Some(id))
        .any(|(site, test, _, _)| test == active && shape.true_edge_precedes(site, latch))
        || !super::super::branches(shape, Some(id)).any(|(site, test, _, _)| {
            test == active && shape.branch_edge_precedes(site, false, finish)
        })
    {
        return None;
    }
    let &[prefix, old_bits, old_count] = shape.pack(idle, idle_at)? else {
        return None;
    };
    let flush = payload_flush(shape, id, updated_frame, used)?;
    let [before, width] = binary(shape, flush.count, Op::U64WrappingAdd, flush.site)?;
    let [previous, shifted] = binary(shape, flush.word, Op::U64BitOr, flush.site)?;
    let [code, shift] = binary(shape, shifted, Op::U64ShlWrap, flush.site)?;
    let [pending, mask] = binary(shape, shift, Op::U64BitAnd, flush.site)?;
    if [prefix, old_bits, old_count]
        .into_iter()
        .enumerate()
        .any(|(lane, value)| shape.lane(tail.carrier(), value) != Some(lane as u32))
        || [previous, before, pending, flush.prefix] != [old_bits, old_count, old_count, prefix]
        || shape.u64(mask) != Some(255)
        || tuple_projection(shape, width).map(|(frame, field, _)| (frame, field))
            != Some((choices, 1))
        || tuple_projection(shape, code).map(|(frame, field, _)| (frame, field))
            != Some((choices, 0))
        || !shape.true_edge_precedes(guard, flush.site)
        || !only_output(shape, id, Some(flush.site))
    {
        return None;
    }
    Some(Body {
        cursor,
        begin,
        length,
        input,
        items,
        top,
        literal,
        words,
        recipes,
        slots,
        width,
        prefix,
        advance,
        choices,
        active,
        active_guard: guard,
        append: flush.site,
    })
}

// A payload visit that has no complete byte can forward its three lanes.
// Charge the existing append bound on every visit, including this edge.
fn payload_flush(
    shape: &Shape<'_, '_>,
    id: u32,
    frame: Value,
    at: Site,
) -> Option<flushes::Flush> {
    if let Some(flush) = flushes::flush(shape, frame, at) {
        return Some(flush);
    }
    super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
        let [count, limit] = binary(shape, test, Op::U64Lt, site)?;
        if shape.u64(limit) != Some(8) {
            return None;
        }
        let (guard, [(unchanged, idle_at), (written, flush_at)]) =
            shape.values_selected_by(frame, test, at)?;
        let &[prefix, word, idle_count] = shape.pack(unchanged, idle_at)? else {
            return None;
        };
        let flushed = flushes::flush(shape, written, flush_at)?;
        (count == idle_count
            && [prefix, word, count] == [flushed.prefix, flushed.word, flushed.count]
            && shape.branch_edge_precedes(guard, false, flushed.site))
        .then_some(flushed)
    })
}

fn node_selector(shape: &Shape<'_, '_>, body: &Body, length: Value, at: Site, length_mask: u64) -> Option<Site> {
    let [item, mask] = binary(shape, length, Op::U64BitAnd, at)?;
    let [wide, mask32] = binary(shape, item, Op::U64BitAnd, at)?;
    let [word, shift] = binary(shape, wide, Op::U64ShrWrap, at)?;
    let (row, selector, read) = shape.guarded_integer(word, shape.site(wide)?, Kind::U64)?;
    let index = tuple_source(shape, selector, read);
    if tuple_source(shape, row, read) != body.items
        || [mask, mask32, shift].map(|v| shape.u64(v))
            != [Some(length_mask), Some(u64::from(u32::MAX)), Some(u64::from(u32::BITS))]
        || binary(shape, index, Op::U64WrappingSub, read) != Some([body.top, body.cursor])
    {
        return None;
    }
    Some(read)
}

fn literal_arguments(
    shape: &Shape<'_, '_>,
    id: u32,
    body: &Body,
    used: Site,
) -> Option<[Value; 4]> {
    super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
        let [remaining, four] = binary(shape, test, Op::U64Ge, site)?;
        if shape.u64(four) != Some(4)
            || binary(shape, remaining, Op::U64WrappingSub, site)
                != Some([body.length, body.cursor])
            || !shape.definition_precedes(site, used)
        {
            return None;
        }
        let position = shape
            .facts
            .direct_action_outputs()
            .iter()
            .find_map(|&(_, value)| {
                (binary(shape, value, Op::U64WrappingAdd, site) == Some([body.begin, body.cursor]))
                    .then_some(value)
            })?;
        Some([body.input, position, body.words, remaining])
    })
}

fn literal_progress(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    id: u32,
    body: &Body,
    (lit, used): Arm,
) -> Option<[u32; 2]> {
    let [_, position, _, remaining] = literal_arguments(shape, id, body, used)?;
    let &[code, width, advance] = shape.pack(lit, used)? else {
        return None;
    };
    let [end, begin] = binary(shape, advance, Op::U64WrappingSub, used)?;
    let (frame, 2, read) = tuple_projection(shape, end)? else {
        return None;
    };
    if begin != position
        || [code, width].into_iter().enumerate().any(|(lane, value)| {
            tuple_projection(shape, value).map(|(f, l, _)| (f, l)) != Some((frame, lane))
        })
    {
        return None;
    }
    let (guard, [(quad, quad_at), (partial, partial_at)]) = super::super::branches(shape, Some(id))
        .find_map(|(site, test, _, _)| {
            let [rest, four] = binary(shape, test, Op::U64Ge, site)?;
            (rest == remaining && shape.u64(four) == Some(4))
                .then(|| shape.values_selected_by(frame, test, read))?
        })?;
    let last = *shape.pack(quad, quad_at)?.get(2)?;
    let [at, four] = binary(shape, last, Op::U64WrappingAdd, quad_at)?;
    if at != position || shape.u64(four) != Some(4) {
        return None;
    }
    let partial = resolver.resolve(Place::value(partial, partial_at));
    let &(child, tail) = resolver.tails.get(&partial.value.get())?;
    if tail.parent() != Some(id)
        || !partial.fields.is_empty()
        || !shape.definition_precedes(tail.exit(), partial.at)
        || !shape.branch_edge_precedes(guard, false, tail.initialize())
    {
        return None;
    }
    Some([guard, child])
}

type TableReads = Vec<(Site, CompactPortKind, u64)>;

fn reads(
    shape: &Shape<'_, '_>,
    id: u32,
    body: &Body,
    quad_guard: Site,
    start: Value,
    node_read: Site,
    widths: &scan_payload_width::Proof,
) -> Option<([Site; 4], TableReads)> {
    let mut quad = Vec::new();
    let mut table = Vec::new();
    for (index, block) in shape.plan().blocks().iter().enumerate() {
        let site = index as Site;
        if block.iteration() != Some(id)
            || site == node_read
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
        if template.primitive() != Primitive::MatrixScalarAccess {
            continue;
        }
        let &[row, selector] = operands.as_ref() else {
            return None;
        };
        guarded_read(shape, site, row, selector)?;
        let source = tuple_source(shape, row, site);
        if source == body.input {
            if !shape.true_edge_precedes(quad_guard, site) {
                return None;
            }
            quad.push((read_offset(shape, selector, start, site)?, site));
        } else {
            let (kind, elements) = if source == body.words {
                (CompactPortKind::U32Row, widths.codebook_elements)
            } else if source == body.recipes {
                (CompactPortKind::U32Row, widths.recipe_elements)
            } else if source == body.slots {
                (CompactPortKind::U8, widths.offset_slot_elements)
            } else {
                return None;
            };
            table.push((site, kind, elements));
        }
    }
    let mut quad: [(u64, Site); 4] = quad.try_into().ok()?;
    quad.sort_unstable();
    (quad.map(|(offset, _)| offset) == [1, 2, 3, 4]).then_some((quad.map(|(_, site)| site), table))
}

pub(super) fn only_output(shape: &Shape<'_, '_>, id: u32, append: Option<Site>) -> bool {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .all(|(site, block)| {
            if block.iteration() != Some(id) || shape.facts.is_reachable(site as Site) != Ok(true) {
                return true;
            }
            match block.action() {
                Action::LibraryCall { template, .. } => match template.primitive() {
                    Primitive::SequenceLength
                    | Primitive::MatrixScalarAccess
                    | Primitive::RecordFieldAccess
                    | Primitive::CompositePack(_) => true,
                    Primitive::SequenceAppendLeBytes => append == Some(site as Site),
                    _ => false,
                },
                Action::Scalar(_) | Action::Structural { .. } | Action::Latch { .. } => true,
                Action::Initialize { .. } => append.is_some(),
                _ => false,
            }
        })
}
