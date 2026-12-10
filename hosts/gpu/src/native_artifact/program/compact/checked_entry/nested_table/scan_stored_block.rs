//! Stored blocks write the same clipped interval proved by the collector.

use super::{
    Action, CollectedBlock, CompactPortKind, Op, Place, Primitive, Production, Resolver, Shape,
    Site, SourceValue as Value, Step, Tail, binary, binds, scan_rows, scan_values::Transport,
    stored_writer,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    backedge: [Site; 2],
    input: Value,
    block_begin: Value,
    block_end: Value,
    block_length: Site,
    block_cap: u64,
    maximum_visits: u64,
    pub(super) maximum_payload_per_visit: u64,
    pub(super) maximum_header_per_visit: u64,
    maximum_growth_per_block: u64,
    pub(super) header_appends: [Site; 4],
    pub(super) append_span: Site,
    pub(super) prefix: Value,
    returned_frame: Value,
    pub(super) output: Output,
}

impl Proof {
    pub(super) fn output_join(&self) -> (Value, Site) {
        (self.output.carried_join, self.output.stored_arm)
    }
}

#[derive(Serialize)]
pub(super) struct Output {
    pub(super) lanes: [u32; 3],
    carried_join: Value,
    pub(super) initial_prefix: Value,
    stored_arm: Site,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    scan: u32,
    production: &Production,
    step: &Step,
) -> Option<Proof> {
    let caller = production.caller.as_ref()?;
    let carry = production.block_carry.as_ref()?;
    production.cursor_work.as_ref()?;
    let span = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let Action::LibraryCall { template, .. } = block.action() else {
                return None;
            };
            (block.iteration() == Some(id)
                && template.primitive() == Primitive::SequenceAppendSublist)
                .then_some(site as Site)
        })?;
    let stored = stored_writer::nested_step(shape, id, span)?;
    let interval = CollectedBlock::derive(shape, tail, scan, caller, carry.block_end_field())?;
    let init = tail.initialize();
    let (sum, [begin, length]) = binary_at(shape, stored.end, Op::U64Add, init)?;
    let values = Transport::new(shape);
    if shape.packed_source(begin, sum) != stored.begin
        || !binds(
            &values,
            begin,
            sum,
            interval.outer.carrier(),
            interval.begin_lane,
        )
    {
        return None;
    }
    let input = shape.plan().inputs().get(caller.public_input)?.value();
    if shape.borrowed_row(stored.input, init)? != input {
        return None;
    }
    let block_length = interval.length(shape, length, sum)?;
    let block_cap = CollectedBlock::maximum_length(caller, step)?;
    let maximum_visits = block_cap.div_ceil(stored.chunk);
    let output = output(shape, interval.outer, tail, &stored, input)?;
    Some(Proof {
        backedge: [tail.latch(), tail.header()],
        input,
        block_begin: stored.begin,
        block_end: stored.end,
        block_length,
        block_cap,
        maximum_visits,
        maximum_payload_per_visit: stored.chunk,
        maximum_header_per_visit: stored_writer::MAXIMUM_HEADER_BYTES,
        maximum_growth_per_block: block_cap
            .checked_add(maximum_visits.checked_mul(stored_writer::MAXIMUM_HEADER_BYTES)?)?,
        header_appends: stored.headers,
        append_span: span,
        prefix: stored.initial_prefix,
        returned_frame: stored.result,
        output,
    })
}

fn output(
    shape: &Shape<'_, '_>,
    outer: &Tail,
    tail: &Tail,
    step: &stored_writer::WriteStep,
    input: Value,
) -> Option<Output> {
    let (prefix_lane, initial_prefix) = prefix_origin(shape, outer, step.initial_prefix, input)?;
    let lanes = [
        prefix_lane,
        shape.lane(outer.carrier(), step.bits)?,
        shape.lane(outer.carrier(), step.count)?,
    ];
    if lanes[0] == lanes[1] || lanes[0] == lanes[2] || lanes[1] == lanes[2] {
        return None;
    }
    let seed = shape.pack(outer.seed(), outer.initialize())?;
    for lane in &lanes[1..] {
        if shape.u64(*seed.get(*lane as usize)?) != Some(0) {
            return None;
        }
    }
    let next = shape.pack(outer.next(), outer.latch())?;
    let carried_rows = [
        *next.get(lanes[0] as usize)?,
        *next.get(lanes[1] as usize)?,
        *next.get(lanes[2] as usize)?,
    ];
    let &[row, bits, count] = shape.pack(outer.returned(), outer.finish())? else {
        return None;
    };
    if [row, bits, count] != carried_rows {
        return None;
    }
    let (carried_join, 0) = shape.frame_projection(row)? else {
        return None;
    };
    if shape.frame_projection(bits) != Some((carried_join, 1))
        || shape.frame_projection(count) != Some((carried_join, 2))
    {
        return None;
    }
    let use_site = shape.site(row)?;
    let resolver = Resolver::new(shape);
    let stored_arm =
        super::super::branches(shape, tail.parent()).find_map(|(site, test, _, _)| {
            let [_, zero] = binary(shape, test, Op::U64Eq, site)?;
            let (guard, [(stored, store_at), (other, other_at)]) =
                shape.values_selected_by(carried_join, test, use_site)?;
            let from = resolver.resolve(Place::value(stored, store_at));
            (guard == site
                && shape.u64(zero) == Some(0)
                && shape.true_edge_precedes(guard, tail.initialize())
                && from.value == step.result
                && from.fields.is_empty()
                && shape.definition_precedes(step.exit, from.at)
                && resolver.resolve(Place::value(other, other_at)).value != step.result)
                .then_some(guard)
        })?;
    Some(Output {
        lanes,
        carried_join,
        initial_prefix,
        stored_arm,
    })
}

pub(super) fn prefix_origin(
    shape: &Shape<'_, '_>,
    outer: &Tail,
    current: Value,
    input: Value,
) -> Option<(u32, Value)> {
    if scan_rows::kind(shape, current)? != CompactPortKind::U8 {
        return None;
    }
    let init = outer.initialize();
    let lane = shape.lane(outer.carrier(), current)?;
    let seed = *shape.pack(outer.seed(), init)?.get(lane as usize)?;
    let (_, [borrowed, _]) =
        stored_writer::operands_for(shape, seed, Primitive::SequenceReserve, init)?;
    let prefix = shape.borrowed_row(borrowed, init)?;
    (input != prefix).then_some((lane, prefix))
}

fn binary_at(shape: &Shape<'_, '_>, value: Value, op: Op, at: Site) -> Option<(Site, [Value; 2])> {
    Some((shape.site(value)?, binary(shape, value, op, at)?))
}
