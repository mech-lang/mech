//! Order ordinary and deferred token appends through the dense parser's
//! cursor. A producer still has to bound each accepted probe by its window.
use super::super::super::{Action, Kind, Loop, Missing, Op, Primitive, Scalar, Value};
use super::{Geometry, Place, Resolver, RowVersion, Shape, Site, binary, branches, project};
use crate::native_artifact::compact_runtime::RelativeFields;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[path = "match_dense_limits.rs"]
pub(in super::super::super) mod limits;

#[derive(Serialize)]
pub(in super::super::super) struct DenseWindow {
    pub(in super::super::super) fields: RelativeFields,
    pub(in super::super::super) parser: u32,
    pub(in super::super::super) header: Site,
    pub(in super::super::super) latch: Site,
    pub(in super::super::super) write: Site,
    pub(in super::super::super) current_tokens: RowVersion,
    pub(in super::super::super) appended_tokens: RowVersion,
    pub(in super::super::super) result: RowVersion,
    pub(in super::super::super) cursor: Value,
    pub(in super::super::super) start: Value,
    pub(in super::super::super) length: Value,
    pub(in super::super::super) distance: Value,
    pub(in super::super::super) stop: Value,
    pub(in super::super::super) block_end: Value,
    pub(in super::super::super) first_match: Vec<ProducerArm>,
    pub(in super::super::super) deferred_match: Vec<ProducerArm>,
}

impl DenseWindow {
    pub(in super::super::super) fn minimum(&self) -> Option<u64> {
        self.first_match
            .iter()
            .chain(&self.deferred_match)
            .map(|a| a.minimum)
            .min()
    }

    pub(in super::super::super) fn bounds(&self) -> Option<(u64, u64)> {
        let mut arms = self.first_match.iter().chain(&self.deferred_match);
        let first = arms.next()?.limit.as_ref()?;
        let bounds = (first.maximum, first.distance_bound);
        arms.all(|arm| arm.limit.as_ref().is_some_and(|probe| {
            (probe.maximum, probe.distance_bound) == bounds
        })).then_some(bounds)
    }
}

#[derive(Serialize)]
pub(in super::super::super) struct ProducerArm {
    pub(in super::super::super) minimum: u64,
    pub(in super::super::super) probe_length: RowVersion,
    guard: Site,
    pub(in super::super::super) floor: Value,
    pub(in super::super::super) distance: Value,
    pub(in super::super::super) limit: Option<limits::ProbeLimit>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    blocks: &Geometry,
) -> BTreeMap<u32, Result<DenseWindow, Missing>> {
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
                output,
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
            let [pos, data] = binary(shape, packed, Op::U64BitOr, at)?;
            let [relative, shift] = binary(shape, pos, Op::U64ShlWrap, at)?;
            let [start, begin] = binary(shape, relative, Op::U64Sub, at)?;
            let (guard, predicate, _) = shape.boolean_selection(start, at)?;
            if binary(shape, predicate, Op::U64Gt, guard).is_none()
            {
                return None;
            }
            Some((
                parser,
                prove(
                    shape,
                    resolve,
                    [blocks.begin, blocks.end],
                    parser,
                    at,
                    old,
                    *output,
                    [start, begin, data, predicate, shift],
                    Some(classes),
                ),
            ))
        })
        .collect()
}

fn prove(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    interval: [Value; 2],
    parser: u32,
    at: Site,
    old: Value,
    updated: Value,
    [start, begin, data, defer, position_shift]: [Value; 5],
    classes: Option<Value>,
) -> Result<DenseWindow, Missing> {
    let bad = (
        at,
        "dense token must use the selected ordinary or one-byte-deferred probe and carry its exact result",
    );
    let Loop::Tail(tail) = &shape.plan().iterations()[parser as usize] else {
        return Err(bad);
    };
    shape.tail_geometry(parser, tail).ok_or(bad)?;
    let init = tail.initialize();
    let latch = tail.latch();
    let finish = tail.finish();
    let [a, b] = binary(shape, data, Op::U64BitOr, at).ok_or(bad)?;
    let [length, shifted_distance] = if classes.is_some() { [a, b] } else { [b, a] };
    let [distance, distance_shift] =
        binary(shape, shifted_distance, Op::U64ShlWrap, at).ok_or(bad)?;
    let fields = RelativeFields::new(
        shape.u64(distance_shift).ok_or(bad)?,
        shape.u64(position_shift).ok_or(bad)?,
    ).ok_or(bad)?;
    if let Some(classes) = classes {
        let [recipe, slot] = binary(shape, classes, Op::U64BitOr, at).ok_or(bad)?;
        let [_, recipe_shift] = binary(shape, recipe, Op::U64ShlWrap, at).ok_or(bad)?;
        let [_, slot_shift] = binary(shape, slot, Op::U64ShlWrap, at).ok_or(bad)?;
        let [distance, position] = fields.shifts();
        super::super::packing::Layout::new(
            distance, position, shape.u64(recipe_shift).ok_or(bad)?, shape.u64(slot_shift).ok_or(bad)?,
        ).ok_or(bad)?;
    }
    let (chosen, length_field) = project(shape, length).ok_or(bad)?;
    let (distance_frame, distance_field) = project(shape, distance).ok_or(bad)?;
    let (_, [(deferred, deferred_at), (current, current_at)]) =
        shape.values_selected_by(chosen, defer, at).ok_or(bad)?;
    let (guard, [(after, after_at), (cursor, _)]) =
        shape.values_selected_by(start, defer, at).ok_or(bad)?;
    let [deferred_length, current_length] = binary(shape, defer, Op::U64Gt, guard).ok_or(bad)?;
    if distance_frame != chosen
        || distance_field == length_field
        || project(shape, deferred_length) != Some((deferred, length_field))
        || project(shape, current_length) != Some((current, length_field))
        || !add_one(shape, after, after_at, cursor)
    {
        return Err(bad);
    }
    let first_match = acceptance(
        shape,
        resolve,
        parser,
        Place::value(current, current_at),
        [length_field, distance_field],
        None,
    )
    .ok_or((
        at,
        "ordinary match requires the positive length of its current probe",
    ))?;
    let deferred_match = acceptance(
        shape,
        resolve,
        parser,
        Place::value(deferred, deferred_at),
        [length_field, distance_field],
        Some((current, length_field)),
    )
    .ok_or((
        at,
        "deferred match requires a better positive length from its other probe",
    ))?;
    let lane = |value| {
        shape
            .lane(tail.carrier(), value)
            .map(|ordinal| ordinal as usize)
    };
    let begin_lane = lane(begin).ok_or(bad)?;
    let cursor_lane = lane(cursor).ok_or(bad)?;
    let token_lane = lane(old).ok_or(bad)?;
    let seed = shape.pack(tail.seed(), init).ok_or(bad)?;
    let next = shape.pack(tail.next(), latch).ok_or(bad)?;
    let covered_lane = 3;
    let next_covered = *next.get(covered_lane).ok_or(bad)?;
    let (covered_frame, covered_field) = project(shape, next_covered).ok_or(bad)?;
    let next_cursor = *next.get(cursor_lane).ok_or(bad)?;
    let next_tokens = *next.get(token_lane).ok_or(bad)?;
    let (row, token_field) = project(shape, next_tokens).ok_or(bad)?;
    let (same, cursor_field) = project(shape, next_cursor).ok_or(bad)?;
    if row != same
        || row != covered_frame
        || seed.get(begin_lane) != Some(&interval[0])
        || !shape.invariant_lane(tail, begin_lane as u32)
        || shape.packed_source(tail.returned(), finish) != row
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if *source == tail.returned() && *output == tail.result())
    {
        return Err(bad);
    }
    let (stop, more) = branches(shape, parser)
        .find_map(|(guard, test)| {
            let [from, stop] = binary(shape, test, Op::U64Lt, guard)?;
            (from == cursor && shape.true_edge_precedes(guard, at)).then_some((stop, test))
        })
        .ok_or(bad)?;
    let stop_lane = lane(stop).ok_or(bad)?;
    if !shape.invariant_lane(tail, stop_lane as u32)
        || !edge(shape, parser, more, true, latch)
        || !edge(shape, parser, more, false, finish)
    {
        return Err(bad);
    }
    let block_end = seed
        .iter()
        .copied()
        .zip(next.iter().copied())
        .find_map(|(origin, carried)| {
            (origin == interval[1] && shape.invariant_lane(tail, lane(carried)? as u32))
                .then_some(carried)
        })
        .ok_or(bad)?;
    let leaf = Place::value(row, shape.site(next_tokens).ok_or(bad)?);
    let mut seen = BTreeSet::new();
    let mut found = false;
    let mut prior_covered = None;
    let mut pending = vec![leaf];
    while let Some(arm) = pending.pop() {
        let arm = resolve.resolve(arm);
        if !seen.insert((arm.value.get(), arm.at)) {
            continue;
        }
        let Some(step) = shape.pack(arm.value, arm.at) else {
            pending.extend(resolve.copies(&arm).ok_or(bad)?);
            continue;
        };
        let tokens = *step.get(token_field).ok_or(bad)?;
        let progress = *step.get(cursor_field).ok_or(bad)?;
        let measured = *step.get(covered_field).ok_or(bad)?;
        if tokens == updated {
            let [from, width] = binary(shape, progress, Op::U64Add, arm.at).ok_or(bad)?;
            let present = branches(shape, parser).any(|(guard, test)| {
                binary(shape, test, Op::U64Ne, guard).is_some_and(|[measured, zero]| {
                    project(shape, measured) == Some((current, length_field))
                        && shape.u64(zero) == Some(0)
                }) && shape.true_edge_precedes(guard, at)
            });
            let [covered, delta] =
                binary(shape, measured, Op::U64WrappingAdd, arm.at).ok_or(bad)?;
            if project(shape, delta) != Some((chosen, length_field))
                || lane(covered) != Some(covered_lane)
                || prior_covered.is_some_and(|prior| prior != covered)
            {
                return Err(bad);
            }
            prior_covered = Some(covered);
            if from != start
                || project(shape, width) != Some((chosen, length_field))
                || !present
                || !shape.definition_precedes(at, arm.at)
            {
                return Err(bad);
            }
            found = true;
        } else if lane(measured) != Some(covered_lane)
            || tokens != old
            || (progress != cursor && !add_one(shape, progress, arm.at, cursor))
            || !edge(shape, parser, more, progress != cursor, arm.at)
        {
            return Err(bad);
        }
    }
    if !found {
        return Err(bad);
    }
    let mut window = DenseWindow {
        fields,
        parser,
        header: tail.header(),
        latch,
        write: at,
        current_tokens: RowVersion { value: old, at },
        appended_tokens: RowVersion { value: updated, at },
        result: RowVersion {
            value: tail.result(),
            at: tail.exit(),
        },
        cursor,
        start,
        length,
        distance,
        stop,
        block_end,
        first_match: Vec::new(),
        deferred_match: Vec::new(),
    };
    let bounded = |mut arm: ProducerArm, deferred| {
        arm.limit = limits::prove(shape, resolve, interval, &window, &arm, deferred);
        arm
    };
    let first: Vec<_> = first_match
        .into_iter()
        .map(|arm| bounded(arm, false))
        .collect();
    let deferred: Vec<_> = deferred_match
        .into_iter()
        .map(|arm| bounded(arm, true))
        .collect();
    window.first_match = first;
    window.deferred_match = deferred;
    Ok(window)
}

fn acceptance(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    parser: u32,
    candidate: Place,
    [length_field, distance_field]: [usize; 2],
    floor: Option<(Value, usize)>,
) -> Option<Vec<ProducerArm>> {
    let mut seen = BTreeSet::new();
    let mut pending = vec![candidate];
    let mut arms = Vec::new();
    while let Some(value) = pending.pop() {
        let frame = resolve.resolve(value);
        if !seen.insert((frame.value.get(), frame.at)) {
            continue;
        }
        let Some(fields) = shape.pack(frame.value, frame.at) else {
            pending.extend(resolve.copies(&frame)?);
            continue;
        };
        let distance = *fields.get(distance_field)?;
        let length = resolve.resolve(Place::value(*fields.get(length_field)?, frame.at));
        if !length.fields.is_empty() {
            if floor.is_some_and(|(v, f)| length.value == v && length.fields == [f]) {
                continue;
            }
            return None;
        }
        if shape.u64(length.value) == Some(0)
            || floor.is_some_and(|base| project(shape, length.value) == Some(base))
        {
            continue;
        }
        let proof = branches(shape, parser).find_map(|(_, test)| {
            let (guard, [(actual, used), (prior, _)]) =
                shape.values_selected_by(length.value, test, length.at)?;
            let [lower, better] = binary(shape, test, Op::BoolAnd, guard)?;
            let [observed, minimum] = binary(shape, lower, Op::U64Ge, guard)?;
            let [same, compared] = binary(shape, better, Op::U64Gt, guard)?;
            if compared != prior
                || same != observed
                || observed != actual
            {
                return None;
            }
            // A mismatch in a zero-extended narrow word can never
            // reach the accepting arm. A stricter source guard is fine.
            let minimum = shape.u64(minimum)?;
            if minimum < size_of::<u32>() as u64 {
                return None;
            }
            let fallback = match floor {
                None => shape.u64(prior) == Some(0),
                Some(expected) => project(shape, prior) == Some(expected),
            };
            fallback.then_some(ProducerArm {
                minimum,
                probe_length: RowVersion {
                    value: observed,
                    at: used,
                },
                guard,
                floor: prior,
                distance,
                limit: None,
            })
        })?;
        arms.push(proof);
    }
    (!arms.is_empty()).then_some(arms)
}

fn edge(shape: &Shape<'_, '_>, id: u32, test: Value, selected: bool, into: Site) -> bool {
    branches(shape, id).any(|(site, predicate)| {
        predicate == test && shape.branch_edge_precedes(site, selected, into)
    })
}

fn add_one(shape: &Shape<'_, '_>, value: Value, at: Site, cursor: Value) -> bool {
    binary(shape, value, Op::U64Add, at)
        .is_some_and(|[old, one]| old == cursor && shape.u64(one) == Some(1))
}

/// A single clipped window starts with an empty token buffer. Its
/// position occupies the high bits directly, without a recipe suffix.
pub(in super::super::super) fn direct(
    shape: &Shape<'_, '_>, parser: u32, site: Site,
) -> Result<DenseWindow, Missing> {
    let bad = (site, "direct window requires a relative packed match and the same span on both exits");
    let Loop::Tail(tail) = &shape.plan().iterations()[parser as usize] else { return Err(bad) };
    let &[_, _, _, zero, cursor, begin, end, length, _, stop, mode] =
        shape.pack(tail.seed(), tail.initialize()).ok_or(bad)? else { return Err(bad) };
    if tail.parent().is_some() || shape.u64(zero) != Some(0) || cursor != begin
        || end != length || stop != end || shape.boolean(mode) != Some(false)
        || ![0, 5, 6, 7, 8, 9, 10].into_iter().all(|lane| shape.invariant_lane(tail, lane))
    {
        return Err(bad);
    }
    let Action::LibraryCall {template, operands, output} = shape.action(site) else { return Err(bad) };
    let &[row, word] = operands.as_ref() else { return Err(bad) };
    if shape.scope(site) != Some(parser) || template.primitive() != Primitive::SequenceAppend
        || shape.lane(tail.carrier(), row) != Some(2) || shape.kind(word) != Some(Kind::U64) {
        return Err(bad);
    }
    let [high, low] = binary(shape, word, Op::U64BitOr, site).ok_or(bad)?;
    let [relative, shift] = binary(shape, high, Op::U64ShlWrap, site).ok_or(bad)?;
    let [start, origin] = binary(shape, relative, Op::U64Sub, site).ok_or(bad)?;
    let (_, choice, _) = shape.boolean_selection(start, site).ok_or(bad)?;
    if shape.lane(tail.carrier(), origin) != Some(5) {
        return Err(bad);
    }
    let window = prove(shape, &Resolver::new(shape), [begin, end], parser, site,
        row, *output, [start, origin, low, choice, shift], None)?;
    if shape.lane(tail.carrier(), window.cursor) != Some(4)
        || shape.lane(tail.carrier(), window.block_end) != Some(6)
        || shape.lane(tail.carrier(), window.stop) != Some(9)
    {
        return Err(bad);
    }
    Ok(window)
}
