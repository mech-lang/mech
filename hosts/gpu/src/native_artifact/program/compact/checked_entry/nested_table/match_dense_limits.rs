//! Exhaust the accepted dense-probe length producer: a short comparison or
//! an extension which is clipped to the current block remainder.
use super::super::super::super::{
    Loop, Op, Value,
    header_runs::branches,
    huffman_tree::{binary, scalar},
    latest_write::{Place, Resolver},
    shapes::{Shape, Site},
};
use super::super::super::project;
use super::super::{lengths, minimum};
use super::{DenseWindow, ProducerArm, add_one, edge};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Serialize)]
pub(in super::super::super::super) struct ProbeLimit {
    cap: Value,
    pub(in super::super::super::super) maximum: u64,
    pub(in super::super::super::super) distance_bound: u64,
    pub(in super::super::super::super) available: Value,
    pub(in super::super::super::super) word_walk: u32,
    pub(in super::super::super::super) remainder_after_word: u32,
    pub(in super::super::super::super) byte_walk: u32,
    #[serde(skip)]
    pub(in super::super::super::super) ready: Site,
    #[serde(skip)]
    pub(in super::super::super::super) in_window: Site,
    #[serde(skip)]
    pub(in super::super::super::super) comparison: Comparison,
}

pub(in super::super::super::super) struct Comparison {
    difference: Value,
    pub(in super::super::super::super) at: Site,
    pub(in super::super::super::super) current: Value,
    pub(in super::super::super::super) previous: Value,
    pub(in super::super::super::super) wide: Value,
    pub(in super::super::super::super) full: Value,
}

pub(super) fn prove(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    [begin, block_end]: [Value; 2],
    window: &DenseWindow,
    producer: &ProducerArm,
    deferred: bool,
) -> Option<ProbeLimit> {
    let Loop::Tail(tail) = &shape.plan().iterations()[window.parser as usize] else {
        return None;
    };
    let init = tail.initialize();
    let seeds = shape.pack(tail.seed(), init)?;
    let next = shape.pack(tail.next(), tail.latch())?;
    let interior_lane = 10;
    let &interior = next.get(interior_lane)?;
    if !shape.invariant_lane(tail, interior_lane as u32) {
        return None;
    }
    let mode = shape.boolean(*seeds.get(interior_lane)?)?;
    let stop_lane = shape.lane(tail.carrier(), window.stop)? as usize;
    let &seed_stop = seeds.get(stop_lane)?;
    let reserved = if mode {
        let [end, reserve] = binary(shape, seed_stop, Op::U64Sub, init)?;
        let (span, maximum) = minimum(shape, reserve, init)?;
        if end != block_end
            || binary(shape, span, Op::U64Sub, init)? != [block_end, begin]
        {
            return None;
        }
        Some(shape.u64(maximum)?)
    } else {
        if seed_stop != block_end {
            return None;
        }
        None
    };
    let start = |value, at| {
        if deferred {
            add_one(shape, value, at, window.cursor)
        } else {
            value == window.cursor
        }
    };
    let floor = |value| {
        value == producer.floor
            || shape.u64(value) == Some(0)
            || project(shape, producer.floor)
                .is_some_and(|known| project(shape, value) == Some(known))
    };
    let mut leaves = Vec::new();
    let mut pending = vec![Place::value(
        producer.probe_length.value,
        producer.probe_length.at,
    )];
    let mut seen = BTreeSet::new();
    while let Some(value) = pending.pop() {
        let value = resolve.resolve(value);
        if !seen.insert((value.value.get(), value.at)) {
            continue;
        }
        if !value.fields.is_empty() {
            return None;
        }
        if floor(value.value) {
            // The accepting edge requires improvement over this exact floor
            // and a length of at least four.
            continue;
        }
        if let Some(values) = resolve.copies(&value) {
            pending.extend(values);
        } else {
            leaves.push(value);
        }
    }
    let [mismatch, words, bytes] = split_leaves(shape, resolve, &leaves)?;
    let &(word_walk, word) = resolve.tails.get(&words.value.get())?;
    let &(byte_walk, byte) = resolve.tails.get(&bytes.value.get())?;
    let word_init = word.initialize();
    let byte_init = byte.initialize();
    let &[input, cursor, prior, width, cap] = shape.pack(word.seed(), word_init)? else {
        return None;
    };
    let &[same_input, same_cursor, same_prior, four, same_cap] =
        shape.pack(byte.seed(), byte_init)?
    else {
        return None;
    };
    if word.parent() != Some(window.parser)
        || byte.parent() != Some(window.parser)
        || [input, cursor, prior, cap] != [same_input, same_cursor, same_prior, same_cap]
        || !start(cursor, word_init)
        || shape.u64(four) != Some(4)
        || !shape.definition_precedes(word.exit(), words.at)
        || !shape.definition_precedes(byte.exit(), bytes.at)
    {
        return None;
    }
    let (_, [literal, clipped]) = shape.values_selected_by(cap, interior, word_init)?;
    let clipped_value = shape.packed_source(clipped.0, clipped.1);
    let (available, bound) = minimum(shape, clipped_value, clipped.1)?;
    let [end, start_cursor] = binary(shape, available, Op::U64WrappingSub, clipped.1)?;
    let maximum = lengths::packed_width(shape.u64(bound)?)?;
    if shape.u64(literal.0)? != maximum
        || reserved.is_some_and(|n| n != maximum)
        || end != window.block_end
        || start_cursor != cursor
    {
        return None;
    }
    let w = width_choice(shape, window.parser, word_init, width, interior, available)?;
    let enough = branches(shape, window.parser).find_map(|(site, test)| {
        let [rank, seven] = binary(shape, test, Op::U64Ge, site)?;
        (rank == width
            && shape.u64(seven) == Some(7)
            && edge(shape, window.parser, test, true, word_init)
            && edge(shape, window.parser, test, false, byte_init))
        .then_some(test)
    })?;
    let [same_start, distance] = binary(shape, prior, Op::U64WrappingSub, word_init)?;
    if same_start != cursor || distance != producer.distance {
        return None;
    }
    let guarded_arms = [word_init, byte_init, shape.site(mismatch.value)?];
    let gated = |test| {
        guarded_arms
            .into_iter()
            .all(|at| edge(shape, window.parser, test, true, at))
    };
    let ready = branches(shape, window.parser).find_map(|(site, test)| {
        let [lower, better] = binary(shape, test, Op::BoolAnd, site)?;
        let [bound, minimum] = binary(shape, lower, Op::U64Ge, site)?;
        let [same, old] = binary(shape, better, Op::U64Gt, site)?;
        (bound == cap
            && same == cap
            && shape.u64(minimum)? >= size_of::<u32>() as u64
            && floor(old)
            && gated(test))
        .then_some(site)
    })?;
    let (in_window, distance_bound) = branches(shape, window.parser).find_map(|(site, test)| {
        let [reduced, limit] = binary(shape, test, Op::U64Lt, site)?;
        let [actual, one] = binary(shape, reduced, Op::U64WrappingSub, site)?;
        (actual == distance && shape.u64(one) == Some(1) && gated(test))
            .then_some((site, lengths::packed_distance(shape.u64(limit)?)?))
    })?;
    let comparison = mismatch_bound(shape, resolve, window.parser, mismatch, width, w, enough)?;
    if !edge(shape, window.parser, comparison.difference, false, word_init)
        || !edge(shape, window.parser, comparison.difference, false, byte_init)
    {
        return None;
    }
    // Width four requires both comparison words to be zero-extended U32.
    // Such a mismatch is under four bytes and cannot enter the accepting
    // branch. Width seven/eight requires the same amount of remaining input
    // (or the proved interior cut), so its <8-byte mismatch fits the cap.
    let remainder_after_word = lengths::extend_words(shape, resolve, word_walk, word)?;
    lengths::extend_byte(shape, byte_walk, byte)?;
    Some(ProbeLimit {
        maximum,
        distance_bound,
        cap,
        available,
        word_walk,
        remainder_after_word,
        byte_walk,
        ready,
        in_window,
        comparison,
    })
}

fn split_leaves<'a>(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    leaves: &'a [Place],
) -> Option<[&'a Place; 3]> {
    let mut result = [None; 3];
    for value in leaves {
        let bucket = if let Some(&(_, tail)) = resolve.tails.get(&value.value.get()) {
            let &[_, _, _, rank, _] = shape.pack(tail.seed(), tail.initialize())? else {
                return None;
            };
            if shape.u64(rank) == Some(4) { 2 } else { 1 }
        } else {
            0
        };
        if result[bucket].replace(value).is_some() {
            return None;
        }
    }
    Some([result[0]?, result[1]?, result[2]?])
}

fn width_choice(
    shape: &Shape<'_, '_>,
    id: u32,
    used: Site,
    value: Value,
    interior: Value,
    available: Value,
) -> Option<Value> {
    branches(shape, id).find_map(|(site, selected)| {
        let [mode, test] = binary(shape, selected, Op::BoolOr, site)?;
        let [actual, width] = binary(shape, test, Op::U64Ge, site)?;
        let (_, [(wide, _), (small, _)]) = shape.values_selected_by(value, selected, used)?;
        (mode == interior
            && actual == available
            && wide == width
            && [7, 8].contains(&shape.u64(width)?)
            && shape.u64(small) == Some(4))
        .then_some(selected)
    })
}

fn mismatch_bound(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    mismatch: &Place,
    width: Value,
    wide: Value,
    full: Value,
) -> Option<Comparison> {
    let [zeros, three] = binary(shape, mismatch.value, Op::U64ShrWrap, mismatch.at)?;
    let &[delta] = scalar(shape, zeros, Op::U64Ctz, mismatch.at)? else {
        return None;
    };
    if shape.u64(three) != Some(3) {
        return None;
    }
    let result = branches(shape, id).find_map(|(site, test)| {
        let [word, zero] = binary(shape, test, Op::U64Ne, site)?;
        (word == delta
            && shape.u64(zero) == Some(0)
            && shape.true_edge_precedes(site, shape.site(mismatch.value)?))
        .then_some((site, test))
    })?;
    let (guard, difference) = result;
    let (_, [(masked, selected), (normal, _)]) = branches(shape, id).find_map(|(site, test)| {
        let [word, seven] = binary(shape, test, Op::U64Eq, site)?;
        let alternative = shape.values_selected_by(delta, test, guard)?;
        (word == width && shape.u64(seven) == Some(7)).then_some(alternative)
    })?;
    let [same, mask] = binary(shape, masked, Op::U64BitAnd, selected)?;
    if same != normal || shape.u64(mask) != Some((1 << 56) - 1) {
        return None;
    }
    let [current, previous] = binary(shape, normal, Op::U64BitXor, guard)?;
    let at = shape.site(normal)?;
    let (_, [_, left]) = shape.values_selected_by(current, wide, at)?;
    let (_, [_, right]) = shape.values_selected_by(previous, full, at)?;
    if !zero_extended(shape, resolve, left) || !zero_extended(shape, resolve, right) {
        return None;
    }
    Some(Comparison {
        difference,
        at,
        current,
        previous,
        wide,
        full,
    })
}

fn zero_extended(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    (value, at): (Value, Site),
) -> bool {
    let mut pending = vec![Place::value(value, at)];
    let mut seen = BTreeSet::new();
    while let Some(place) = pending.pop() {
        let value = resolve.resolve(place);
        if !seen.insert((value.value.get(), value.at)) {
            continue;
        }
        if !value.fields.is_empty() {
            return false;
        }
        if scalar(shape, value.value, Op::U32ToU64, value.at).is_some()
            || shape
                .u64(value.value)
                .is_some_and(|value| value <= u32::MAX.into())
        {
            continue;
        }
        let Some(choices) = resolve.copies(&value) else {
            return false;
        };
        pending.extend(choices);
    }
    true
}
