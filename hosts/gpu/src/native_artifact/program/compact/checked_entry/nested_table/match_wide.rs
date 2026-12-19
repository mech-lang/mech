//! Ordered token appends for the wide-window parser and its monotone seek.
use super::super::super::{Action, Kind, Scalar};
use super::{
    Geometry, Loop, Missing, Op, Place, Primitive, Resolver, RowVersion, Shape, Site, Value,
    binary, branches, lengths, minimum, project, scalar_place,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super::super) struct WideWindow {
    pub(in super::super::super) parser: u32,
    pub(in super::super::super) seek: u32,
    pub(in super::super::super) header: Site,
    pub(in super::super::super) latch: Site,
    pub(in super::super::super) write: Site,
    pub(in super::super::super) start: Value,
    pub(in super::super::super) length: Value,
    pub(in super::super::super) distance: Value,
    pub(in super::super::super) stop: Value,
    pub(in super::super::super) current_tokens: RowVersion,
    pub(in super::super::super) appended_tokens: RowVersion,
    pub(in super::super::super) result: RowVersion,
    pub(in super::super::super) forward_range: lengths::LengthRange,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    blocks: &Geometry,
) -> BTreeMap<u32, Result<WideWindow, Missing>> {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let at = site as Site;
            let parser = block.iteration()?;
            let Loop::Tail(tail) = shape.plan().iterations().get(parser as usize)? else {
                return None;
            };
            if tail.parent() != Some(blocks.iteration) {
                return None;
            }
            let Action::LibraryCall {
                template,
                operands,
                output: appended,
            } = block.action()
            else {
                return None;
            };
            let &[old, word] = operands.as_ref() else {
                return None;
            };
            if template.primitive() != Primitive::SequenceAppend
                || shape.kind(word) != Some(Kind::U64)
            {
                return None;
            }
            let [packed, classes] = binary(shape, word, Op::U64BitOr, at)?;
            let [position, data] = binary(shape, packed, Op::U64BitOr, at)?;
            let [offset, shift] = binary(shape, position, Op::U64ShlWrap, at)?;
            let [start, begin] = binary(shape, offset, Op::U64Sub, at)?;
            let (frame, position_field) = project(shape, start)?;
            let seek = resolve.resolve(Place::value(frame, shape.site(start)?));
            let &(seek_id, seek_tail) = resolve.tails.get(&seek.value.get())?;
            if shape.u64(shift) != Some(25)
                || seek_tail.parent() != Some(parser)
                || !seek.fields.is_empty()
                || !shape.definition_precedes(seek_tail.exit(), seek.at)
            {
                return None;
            }
            Some((
                parser,
                prove(
                    shape,
                    resolve,
                    blocks,
                    parser,
                    at,
                    old,
                    *appended,
                    [start, begin, frame, data, classes],
                    position_field,
                    seek_id,
                ),
            ))
        })
        .collect()
}

fn prove(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    blocks: &Geometry,
    parser: u32,
    at: Site,
    old: Value,
    appended: Value,
    [start, begin, frame, data, classes]: [Value; 5],
    position_field: usize,
    seek_id: u32,
) -> Result<WideWindow, Missing> {
    let bad = (
        at,
        "wide token must use the current monotone seek result and its exact length",
    );
    let Loop::Tail(outer) = &shape.plan().iterations()[blocks.iteration as usize] else {
        return Err(bad);
    };
    let Loop::Tail(tail) = &shape.plan().iterations()[parser as usize] else {
        return Err(bad);
    };
    let Loop::Tail(seek) = &shape.plan().iterations()[seek_id as usize] else {
        return Err(bad);
    };
    shape.tail_geometry(parser, tail).ok_or(bad)?;
    shape.tail_geometry(seek_id, seek).ok_or(bad)?;
    let init = tail.initialize();
    let latch = tail.latch();
    let seek_init = seek.initialize();
    let seek_latch = seek.latch();
    let seek_finish = seek.finish();
    let [length, distance] = packed_fields(shape, data, classes, at).ok_or(bad)?;
    let (length_frame, length_field) = project(shape, length).ok_or(bad)?;
    let (distance_frame, distance_field) = project(shape, distance).ok_or(bad)?;
    if length_frame != frame || distance_frame != frame {
        return Err(bad);
    }
    let &[input, _, cursor, stop] = shape.pack(seek.seed(), seek_init).ok_or(bad)? else {
        return Err(bad);
    };
    let lane = |value| {
        shape
            .lane(tail.carrier(), value)
            .map(|index| index as usize)
    };
    let cursor_lane = lane(cursor).ok_or(bad)?;
    let begin_lane = lane(begin).ok_or(bad)?;
    let stop_lane = lane(stop).ok_or(bad)?;
    let token_lane = lane(old).ok_or(bad)?;
    let seed = shape.pack(tail.seed(), init).ok_or(bad)?;
    let outer_tokens = *seed.get(token_lane).ok_or(bad)?;
    if shape.lane(outer.carrier(), outer_tokens) != Some(blocks.reset.next_lane as u32)
        || seed.get(cursor_lane) != Some(&blocks.begin)
        || seed.get(begin_lane) != Some(&blocks.begin)
        || ![begin_lane, stop_lane]
            .into_iter()
            .all(|lane| shape.invariant_lane(tail, lane as u32))
    {
        return Err(bad);
    }
    let [end, amount] =
        binary(shape, *seed.get(stop_lane).ok_or(bad)?, Op::U64Sub, init).ok_or(bad)?;
    let (span, cap) = minimum(shape, amount, init).ok_or(bad)?;
    if end != blocks.end
        || binary(shape, span, Op::U64Sub, init) != Some([blocks.end, blocks.begin])
    {
        return Err(bad);
    }
    let returned = shape.pack(seek.returned(), seek_finish).ok_or(bad)?;
    let seek_start = *returned.get(position_field).ok_or(bad)?;
    let seek_length = *returned.get(length_field).ok_or(bad)?;
    let seek_distance = *returned.get(distance_field).ok_or(bad)?;
    let &[seek_input, _, advanced, seek_stop] = shape.pack(seek.next(), seek_latch).ok_or(bad)?
    else {
        return Err(bad);
    };
    let [from, one] = binary(shape, advanced, Op::U64WrappingAdd, seek_latch).ok_or(bad)?;
    if from != seek_start
        || shape.u64(one) != Some(1)
        || [seek_input, from, seek_stop].map(|value| shape.lane(seek.carrier(), value))
            != [Some(0), Some(2), Some(3)]
        || ![0, 3]
            .into_iter()
            .all(|lane| shape.invariant_lane(seek, lane))
        || !same_exit(shape, seek)
    {
        return Err(bad);
    }
    let more = branches(shape, seek_id)
        .find_map(|(site, test)| {
            let [within, empty] = binary(shape, test, Op::BoolAnd, site)?;
            (binary(shape, within, Op::U64Lt, site) == Some([seek_start, seek_stop])
                && zero_test(shape, empty, site, Op::U64Eq, seek_length)
                && edge(shape, seek_id, test, true, seek_latch)
                && edge(shape, seek_id, test, false, seek_finish))
            .then_some(within)
        })
        .ok_or(bad)?;
    let (_, range) = lengths::wide_on(
        shape,
        resolve,
        seek_id,
        seek_finish,
        seek_length,
        seek_distance,
        seek_start,
        seek_input,
        Some(more),
    )
    .ok_or((
        seek.header(),
        "wide seek must verify its accepted length against the same clip",
    ))?;
    if shape.u64(cap) != Some(range.maximum_accepted) || shape.lane(tail.carrier(), input).is_none()
    {
        return Err(bad);
    }
    let next = shape.pack(tail.next(), latch).ok_or(bad)?;
    let (step, token_field) = project(shape, *next.get(token_lane).ok_or(bad)?).ok_or(bad)?;
    let (same_step, cursor_field) =
        project(shape, *next.get(cursor_lane).ok_or(bad)?).ok_or(bad)?;
    if step != same_step
        || shape.packed_source(tail.returned(), tail.finish()) != step
        || !same_exit(shape, tail)
    {
        return Err(bad);
    }
    let use_site = shape.site(*next.get(token_lane).ok_or(bad)?).ok_or(bad)?;
    let (found, [written, unchanged]) = branches(shape, parser)
        .find_map(|(site, test)| {
            let [measured, zero] = binary(shape, test, Op::U64Ne, site)?;
            let (_, alternatives) = shape.values_selected_by(step, test, use_site)?;
            (project(shape, measured) == Some((frame, length_field)) && shape.u64(zero) == Some(0))
                .then_some((test, alternatives))
        })
        .ok_or(bad)?;
    if !edge(shape, parser, found, true, at)
        || !edge(shape, parser, found, true, latch)
        || !edge(shape, parser, found, false, tail.finish())
    {
        return Err(bad);
    }
    let [written_step, idle_step] = [written, unchanged].map(|(value, at)| shape.pack(value, at));
    let written_step = written_step.ok_or(bad)?;
    let idle_step = idle_step.ok_or(bad)?;
    let new_cursor = *written_step.get(cursor_field).ok_or(bad)?;
    let returned_cursor = *idle_step.get(cursor_field).ok_or(bad)?;
    let covered_lane = 3;
    let projected_covered = *next.get(covered_lane).ok_or(bad)?;
    let (covered_frame, covered_field) = project(shape, projected_covered).ok_or(bad)?;
    let prior = *idle_step.get(covered_field).ok_or(bad)?;
    let updated_covered = *written_step.get(covered_field).ok_or(bad)?;
    if covered_frame != step
        || lane(prior) != Some(covered_lane)
        || binary(shape, updated_covered, Op::U64WrappingAdd, written.1) != Some([prior, length])
        || seed.get(covered_lane).and_then(|&value| shape.u64(value)) != Some(0)
    {
        return Err(bad);
    }
    let (start_at, end) = (
        shape.site(start).ok_or(bad)?,
        shape.site(new_cursor).ok_or(bad)?,
    );
    if written_step.get(token_field) != Some(&appended)
        || idle_step.get(token_field) != Some(&old)
        || binary(shape, new_cursor, Op::U64WrappingAdd, written.1) != Some([start, length])
        || project(shape, returned_cursor) != Some((frame, position_field))
        || !shape.definition_precedes(at, written.1)
        || !shape.definition_precedes(start_at, end)
    {
        return Err(bad);
    }
    Ok(WideWindow {
        parser,
        seek: seek_id,
        header: tail.header(),
        latch,
        write: at,
        start,
        length,
        distance,
        stop,
        current_tokens: RowVersion { value: old, at },
        appended_tokens: RowVersion {
            value: appended,
            at,
        },
        result: RowVersion {
            value: tail.result(),
            at: tail.exit(),
        },
        forward_range: range,
    })
}

fn packed_fields(
    shape: &Shape<'_, '_>,
    data: Value,
    classes: Value,
    at: Site,
) -> Option<[Value; 2]> {
    let [length, distance] = binary(shape, data, Op::U64BitOr, at)?;
    let [distance, distance_shift] = binary(shape, distance, Op::U64ShlWrap, at)?;
    let [recipe, slot] = binary(shape, classes, Op::U64BitOr, at)?;
    let [_, recipe_shift] = binary(shape, recipe, Op::U64ShlWrap, at)?;
    let [_, slot_shift] = binary(shape, slot, Op::U64ShlWrap, at)?;
    let choices = [distance_shift, recipe_shift, slot_shift].map(|value| shape.u64(value));
    (choices == [Some(9), Some(42), Some(59)]).then(|| {
        Some([
            scalar_place(shape, length, at)?.value,
            scalar_place(shape, distance, at)?.value,
        ])
    })?
}

fn edge(shape: &Shape<'_, '_>, id: u32, predicate: Value, selected: bool, into: Site) -> bool {
    branches(shape, id)
        .any(|(site, test)| test == predicate && shape.branch_edge_precedes(site, selected, into))
}

fn zero_test(shape: &Shape<'_, '_>, test: Value, at: Site, op: Op, current: Value) -> bool {
    binary(shape, test, op, at)
        .is_some_and(|[value, zero]| value == current && shape.u64(zero) == Some(0))
}

fn same_exit(shape: &Shape<'_, '_>, tail: &super::Tail) -> bool {
    matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if *source == tail.returned() && *output == tail.result())
}
