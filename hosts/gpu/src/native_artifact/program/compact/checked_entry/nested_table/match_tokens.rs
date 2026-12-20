//! Bind the sampled parser's backward extension to its previous match and
//! exact packed token. Forward match search and other consumers remain separate.
use super::super::super::production_entry::RowVersion;
use super::super::{
    Action, Loop, Missing, Op, Primitive, Scalar, Tail, Value,
    huffman_tree::{binary, scalar},
    latest_write::{Place, Resolver},
    shapes::{Shape, Site},
};
use super::{Geometry, branches, project};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[path = "match_dense.rs"]
pub(super) mod dense;
#[path = "match_handoff.rs"]
pub(super) mod handoff;
#[path = "match_lengths.rs"]
mod lengths;
pub(in super::super) use lengths::{extend_byte, extend_words};
#[path = "match_wide.rs"]
pub(super) mod wide;


#[derive(Serialize)]
/// The prefix-side recurrence consumes the stated forward-match premises.
/// The forward matcher must still prove the raw length and distance.
pub(in super::super) struct BackwardExtension {
    pub(in super::super) parser: u32,
    pub(in super::super) extension: u32,
    pub(in super::super) header: Site,
    pub(in super::super) latch: Site,
    pub(in super::super) write: Site,
    pub(in super::super) current_tokens: RowVersion,
    pub(in super::super) appended_tokens: RowVersion,
    pub(in super::super) previous_end: Value,
    pub(in super::super) start: Value,
    pub(in super::super) end: RowVersion,
    pub(in super::super) raw_length: Value,
    pub(in super::super) length: Value,
    pub(in super::super) distance: Value,
    pub(in super::super) limit: Value,
    pub(in super::super) extra: Value,
    pub(in super::super) forward_cut: Value,
    pub(in super::super) forward_range: Option<lengths::LengthRange>,
}

pub(super) fn sampled(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    blocks: &Geometry,
) -> BTreeMap<u32, Result<BackwardExtension, Missing>> {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let site = site as Site;
            let id = block.iteration()?;
            if shape.plan().iterations()[id as usize].as_ref().parent() != Some(blocks.iteration) {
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
            let &[old, token] = operands.as_ref() else {
                return None;
            };
            if template.primitive() != Primitive::SequenceAppend
                || shape.kind(token) != Some(super::super::Kind::U64)
            {
                return None;
            }
            let [location, classes] = binary(shape, token, Op::U64BitOr, site)?;
            let [offset, data] = binary(shape, location, Op::U64BitOr, site)?;
            let [relative, shift] = binary(shape, offset, Op::U64ShlWrap, site)?;
            let [position, begin] = binary(shape, relative, Op::U64Sub, site)?;
            let [cursor, extra] = binary(shape, position, Op::U64Sub, site)?;
            // This source shape marks the sampled extension. Ordinary and deferred
            // match locations do not have a second subtraction at the token start.
            Some((
                id,
                prove(
                    shape,
                    resolve,
                    blocks,
                    id,
                    site,
                    old,
                    *output,
                    [cursor, extra, position, begin, data, classes, shift],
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
    write: Site,
    old: Value,
    updated: Value,
    [cursor, extra, position, begin, data, classes, position_shift]: [Value; 7],
) -> Result<BackwardExtension, Missing> {
    let bad = (
        write,
        "sampled token must use the backward range of the current match",
    );
    let Loop::Tail(tail) = &shape.plan().iterations()[parser as usize] else {
        return Err(bad);
    };
    let init = tail.initialize();
    let latch = tail.latch();
    let [tagged, distance] = binary(shape, data, Op::U64BitOr, write).ok_or(bad)?;
    let [distance, distance_shift] = binary(shape, distance, Op::U64ShlWrap, write).ok_or(bad)?;
    let [recipe, slot] = binary(shape, classes, Op::U64BitOr, write).ok_or(bad)?;
    let [_, recipe_shift] = binary(shape, recipe, Op::U64ShlWrap, write).ok_or(bad)?;
    let [_, slot_shift] = binary(shape, slot, Op::U64ShlWrap, write).ok_or(bad)?;
    let normalized = scalar_place(shape, tagged, write).ok_or(bad)?;
    let distance = scalar_place(shape, distance, write).ok_or(bad)?;
    let [raw_length, added] =
        binary(shape, normalized.value, Op::U64Add, normalized.at).ok_or(bad)?;
    if !normalized.fields.is_empty()
        || !distance.fields.is_empty()
        || added != extra
        || super::packing::Layout::new(
            shape.u64(distance_shift).ok_or(bad)?, shape.u64(position_shift).ok_or(bad)?,
            shape.u64(recipe_shift).ok_or(bad)?, shape.u64(slot_shift).ok_or(bad)?,
        ).is_none()
    {
        return Err(bad);
    }
    let (guard, selection, [(extend, used), (zero, _)]) = branches(shape, parser)
        .find_map(|(site, test)| {
            let [_, none] = binary(shape, test, Op::U64Ne, site)?;
            let (guard, alternatives) = shape.values_selected_by(extra, test, write)?;
            (shape.u64(none) == Some(0) && shape.u64(alternatives[1].0) == Some(0)).then_some((
                guard,
                test,
                alternatives,
            ))
        })
        .ok_or(bad)?;
    let [gap, nothing] = binary(shape, selection, Op::U64Ne, guard).ok_or(bad)?;
    let [from, previous_end] = binary(shape, gap, Op::U64WrappingSub, guard).ok_or(bad)?;
    if cursor != from || shape.u64(zero) != Some(0) || shape.u64(nothing) != Some(0) {
        return Err(bad);
    }
    let place = resolve.resolve(Place::value(extend, used));
    let &(extension, back) = resolve.tails.get(&place.value.get()).ok_or(bad)?;
    let back_init = back.initialize();
    let &[input, seed_cursor, seed_distance, limit, found] =
        shape.pack(back.seed(), back_init).ok_or(bad)?
    else {
        return Err(bad);
    };
    let (last, cap) = minimum(shape, limit, back_init).ok_or(bad)?;
    let (candidate, remaining) = minimum(shape, cap, back_init).ok_or(bad)?;
    let [origin, backward_distance] = binary(shape, candidate, Op::U64Sub, back_init).ok_or(bad)?;
    let [maximum, length] = binary(shape, remaining, Op::U64Sub, back_init).ok_or(bad)?;
    if back.parent() != Some(parser)
        || !place.fields.is_empty()
        || !shape.definition_precedes(back.exit(), place.at)
        || last != gap
        || seed_cursor != cursor
        || origin != cursor
        || length != raw_length
        || distance.value != backward_distance
        || backward_distance != seed_distance
        || shape.u64(found) != Some(0)
        || shape.u64(maximum).and_then(lengths::packed_width).is_none()
        || !backward_tail(shape, extension, back)
    {
        return Err(bad);
    }

    let seed = shape.pack(tail.seed(), init).ok_or(bad)?;
    let next = shape.pack(tail.next(), latch).ok_or(bad)?;
    let lane = |value| {
        shape
            .lane(tail.carrier(), value)
            .map(|index| index as usize)
    };
    let old_end = lane(previous_end).ok_or(bad)?;
    let cursor_lane = lane(cursor).ok_or(bad)?;
    let begin_lane = lane(begin).ok_or(bad)?;
    let token_lane = lane(old).ok_or(bad)?;
    let Loop::Tail(outer) = &shape.plan().iterations()[blocks.iteration as usize] else {
        return Err(bad);
    };
    let source_tokens = *seed.get(token_lane).ok_or(bad)?;
    if shape.lane(outer.carrier(), source_tokens) != Some(blocks.reset.next_lane as u32)
        || seed.get(old_end) != Some(&blocks.begin)
        || seed.get(cursor_lane) != Some(&blocks.begin)
        || seed.get(begin_lane) != Some(&blocks.begin)
        || !shape.invariant_lane(tail, begin_lane as u32)
    {
        return Err(bad);
    }
    let next_cursor = *next.get(cursor_lane).ok_or(bad)?;
    let next_previous = *next.get(old_end).ok_or(bad)?;
    let (result, cursor_field) = project(shape, next_cursor).ok_or(bad)?;
    let (row_frame, token_field) = project(shape, *next.get(token_lane).ok_or(bad)?).ok_or(bad)?;
    if result != row_frame || token_field == cursor_field {
        return Err(bad);
    }
    let (last_guard, last_test, [(idle, _), (new_end, _)]) = branches(shape, parser)
        .find_map(|(_, test)| {
            let (guard, rows) = shape.values_selected_by(next_previous, test, latch)?;
            Some((guard, test, rows))
        })
        .ok_or(bad)?;
    let [prior_covered, next_covered] =
        binary(shape, last_test, Op::U64Eq, last_guard).ok_or(bad)?;
    let (covered_frame, covered_field) = project(shape, next_covered).ok_or(bad)?;
    let covered_lane = lane(prior_covered).ok_or(bad)?;
    if idle != previous_end
        || project(shape, new_end) != Some((result, cursor_field))
        || covered_frame != result
        || project(shape, *next.get(covered_lane).ok_or(bad)?) != Some((result, covered_field))
        || shape.u64(*seed.get(covered_lane).ok_or(bad)?) != Some(0)
    {
        return Err(bad);
    }
    let mut pending = vec![Place::value(result, shape.site(next_cursor).ok_or(bad)?)];
    let mut visited = BTreeSet::new();
    let mut accepted_end: Option<RowVersion> = None;
    let mut limit = None;
    let mut idle_sites = Vec::new();
    while let Some(place) = pending.pop() {
        let place = resolve.resolve(place);
        if !visited.insert((place.value.get(), place.at)) {
            continue;
        }
        let Some(fields) = shape.pack(place.value, place.at) else {
            pending.extend(resolve.copies(&place).ok_or(bad)?);
            continue;
        };
        let token_row = *fields.get(token_field).ok_or(bad)?;
        let covered = *fields.get(covered_field).ok_or(bad)?;
        let next = *fields.get(cursor_field).ok_or(bad)?;
        if token_row == updated {
            let accepted = branches(shape, parser).any(|(branch, test)| {
                binary(shape, test, Op::U64Ne, branch)
                    .is_some_and(|[size, zero]| size == raw_length && shape.u64(zero) == Some(0))
                    && shape.true_edge_precedes(branch, write)
            });
            let [previous, written] =
                binary(shape, covered, Op::U64WrappingAdd, place.at).ok_or(bad)?;
            let written = scalar_place(shape, written, place.at).ok_or(bad)?;
            if !accepted
                || previous != prior_covered
                || !written.same(&normalized)
                || binary(shape, next, Op::U64WrappingAdd, place.at) != Some([cursor, raw_length])
                || !shape.definition_precedes(write, place.at)
            {
                return Err(bad);
            }
            let end = RowVersion {
                value: next,
                at: shape.site(next).ok_or(bad)?,
            };
            if accepted_end
                .replace(end)
                .is_some_and(|previous| previous != end)
            {
                return Err(bad);
            }
        } else if token_row != old || covered != prior_covered {
            return Err(bad);
        } else if next != cursor {
            let [from, amount] = binary(shape, next, Op::U64Add, place.at).ok_or(bad)?;
            let (remaining, stride) = minimum(shape, amount, place.at).ok_or(bad)?;
            let [stop, earlier] = binary(shape, remaining, Op::U64Sub, place.at).ok_or(bad)?;
            let [bits, three] = binary(shape, stride, Op::U64ShrWrap, place.at).ok_or(bad)?;
            let &[masked] = scalar(shape, bits, Op::U64Ctz, place.at).ok_or(bad)? else {
                return Err(bad);
            };
            let [_, mask] = binary(shape, masked, Op::U64BitAnd, place.at).ok_or(bad)?;
            if from != cursor
                || earlier != cursor
                || shape.u64(three) != Some(3)
                || shape.u64(mask) != Some(!255)
                || limit.is_some_and(|previous| previous != stop)
            {
                return Err(bad);
            }
            limit = Some(stop);
        } else {
            idle_sites.push(place.at);
        }
    }
    let forward_cut = limit.ok_or(bad)?;
    let limit_lane = lane(forward_cut).ok_or(bad)?;
    let [upper, reduced] =
        binary(shape, *seed.get(limit_lane).ok_or(bad)?, Op::U64Sub, init).ok_or(bad)?;
    let (span, max) = minimum(shape, reduced, init).ok_or(bad)?;
    let end = accepted_end.ok_or(bad)?;
    if !shape.invariant_lane(tail, limit_lane as u32)
        || upper != blocks.end
        || binary(shape, span, Op::U64Sub, init) != Some([blocks.end, blocks.begin])
        || shape.u64(max) != shape.u64(maximum)
    {
        return Err(bad);
    }
    let advance = branches(shape, parser)
        .find_map(|(branch, test)| {
            (binary(shape, test, Op::U64Lt, branch) == Some([cursor, forward_cut])
                && shape.true_edge_precedes(branch, write))
            .then_some(test)
        })
        .ok_or(bad)?;
    if ![(true, latch), (false, tail.finish())]
        .into_iter()
        .all(|(edge, into)| {
            branches(shape, parser).any(|(branch, test)| {
                test == advance && shape.branch_edge_precedes(branch, edge, into)
            })
        })
    {
        return Err(bad);
    }
    if idle_sites.into_iter().any(|at| {
        !branches(shape, parser)
            .any(|(branch, test)| test == advance && shape.branch_edge_precedes(branch, false, at))
    }) {
        return Err(bad);
    }
    Ok(BackwardExtension {
        parser,
        extension,
        header: back.header(),
        latch: back.latch(),
        write,
        current_tokens: RowVersion {
            value: old,
            at: write,
        },
        appended_tokens: RowVersion {
            value: updated,
            at: write,
        },
        previous_end,
        start: position,
        end,
        raw_length,
        length: normalized.value,
        distance: distance.value,
        limit: *shape
            .pack(back.seed(), back_init)
            .ok_or(bad)?
            .get(3)
            .ok_or(bad)?,
        extra,
        forward_cut,
        forward_range: lengths::wide(
            shape,
            resolve,
            parser,
            write,
            raw_length,
            distance.value,
            cursor,
            input,
        )
        .filter(|range| Some(range.maximum_accepted) == shape.u64(maximum)),
    })
}

fn minimum(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, Value)> {
    let (branch, test, [less, other]) = shape.boolean_selection(value, at)?;
    (binary(shape, test, Op::U64Lt, branch) == Some([less, other])).then_some((less, other))
}

fn backward_tail(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> bool {
    let check = || {
        shape.tail_geometry(id, tail)?;
        let latch = tail.latch();
        let finish = tail.finish();
        let &[_, cursor, _, budget, found] = shape.pack(tail.next(), latch)? else {
            return None;
        };
        let [current, step] = binary(shape, cursor, Op::U64WrappingSub, latch)?;
        let [available, cost] = binary(shape, budget, Op::U64Sub, latch)?;
        let [count, increment] = binary(shape, found, Op::U64Add, latch)?;
        if [step, cost, increment].map(|v| shape.u64(v)) != [Some(1); 3]
            || [current, available, count].map(|v| shape.lane(tail.carrier(), v))
                != [Some(1), Some(3), Some(4)]
            || ![0, 2]
                .into_iter()
                .all(|lane| shape.invariant_lane(tail, lane))
            || shape.packed_source(tail.returned(), finish) != count
            || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if *source == tail.returned() && *output == tail.result())
        {
            return None;
        }
        branches(shape, id).find_map(|(branch, test)| {
            if !shape.true_edge_precedes(branch, latch)
                || !shape.branch_edge_precedes(branch, false, finish)
            {
                return None;
            }
            let (guard, nonempty, [(same, _), (empty, _)]) =
                branches(shape, id).find_map(|(_, predicate)| {
                    let (guard, alternatives) =
                        shape.values_selected_by(test, predicate, branch)?;
                    Some((guard, predicate, alternatives))
                })?;
            let [remaining, zero] = binary(shape, nonempty, Op::U64Ne, guard)?;
            (remaining == available
                && shape.u64(zero) == Some(0)
                && shape.boolean(empty) == Some(false)
                && shape.kind(same) == Some(super::super::Kind::Bool))
            .then_some(())
        })
    };
    check().is_some()
}

fn scalar_place(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<Place> {
    let (source, field) = project(shape, value)?;
    let site = shape.site(value)?;
    if !shape.definition_precedes(site, at) {
        return None;
    }
    let value = *shape.pack(source, site)?.get(field)?;
    Some(Place::value(value, site))
}
