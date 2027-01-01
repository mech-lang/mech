//! Length-range proof for the wide and sampled match probe's low-word test
//! followed by the exact full-word and byte extension recurrences.
use super::super::super::{
    Action, Branch, Op, Scalar, Tail, Term, Value,
    header_runs::branches,
    huffman_tree::{binary, scalar},
    latest_write::{Place, Resolver},
    shapes::{Shape, Site},
};
use serde::Serialize;

// A successful probe has compared a complete word. Its length and
// distance must fit the fields used by every downstream packed token.
pub(in super::super) fn packed_width(n: u64) -> Option<u64> {
    (8..(1 << 9)).contains(&n).then_some(n)
}

pub(in super::super) fn packed_distance(n: u64) -> Option<u64> {
    // The slot computation uses two adjacent slots per significant bit.
    (n > 0 && n <= (1 << 15)).then_some(n)
}

fn distance_guard(
    shape: &Shape<'_, '_>,
    test: Value,
    distance: Value,
    at: Site,
    depth: u8,
) -> Option<u64> {
    if let Some([reduced, width]) = binary(shape, test, Op::U64Lt, at) {
        let [passed, one] = binary(shape, reduced, Op::U64WrappingSub, at)?;
        if passed == distance && shape.u64(one)? == 1 {
            return packed_distance(shape.u64(width)?);
        }
    }
    if depth == 8 {
        return None;
    }
    binary(shape, test, Op::BoolAnd, at)?
        .into_iter()
        .find_map(|part| distance_guard(shape, part, distance, at, depth + 1))
}

#[derive(Serialize)]
pub(in super::super::super) struct LengthRange {
    pub(in super::super::super) minimum_accepted: u64,
    pub(in super::super::super) maximum_accepted: u64,
    pub(in super::super::super) maximum_distance: u64,
    pub(in super::super::super) word_extension: u32,
    pub(in super::super::super) byte_extension: u32,
    #[serde(skip)]
    pub(in super::super::super) probe: Value,
    #[serde(skip)]
    pub(in super::super::super) difference: Value,
    #[serde(skip)]
    pub(in super::super::super) comparison: Site,
}

pub(super) fn wide(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    parser: u32,
    at: Site,
    length: Value,
    distance: Value,
    cursor: Value,
    input: Value,
) -> Option<LengthRange> {
    let (_, range) = wide_on(
        shape, resolve, parser, at, length, distance, cursor, input, None,
    )?;
    Some(range)
}

pub(super) fn wide_on(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    parser: u32,
    at: Site,
    length: Value,
    distance: Value,
    cursor: Value,
    input: Value,
    within: Option<Value>,
) -> Option<(Value, LengthRange)> {
    let (gate, window, [(tested, tested_at), (outside, _)]) =
        selection(shape, parser, length, at, |test, at| {
            (distance_guard(shape, test, distance, at, 0).is_some()
                && within.is_none_or(|required| {
                    requires(shape, test, at, |predicate| predicate == required, 0)
                }))
            .then_some(())
        })?;
    if shape.u64(outside) != Some(0) {
        return None;
    }
    let tested = resolve.resolve(Place::value(tested, tested_at));
    let (first_word, _, [(first, first_at), (different, _)]) =
        selection(shape, parser, tested.value, tested.at, |test, at| {
            let [masked, zero] = binary(shape, test, Op::U64Eq, at)?;
            let [_, mask] = binary(shape, masked, Op::U64BitAnd, at)?;
            (shape.u64(zero) == Some(0) && shape.u64(mask) == Some(u32::MAX.into())).then_some(())
        })?;
    if !tested.fields.is_empty()
        || shape.u64(different) != Some(0)
        || !on_edge(shape, parser, window, true, first_word)
    {
        return None;
    }
    let [masked, _] = binary(shape, shape.branch(first_word)?.0, Op::U64Eq, first_word)?;
    let [delta, _] = binary(shape, masked, Op::U64BitAnd, first_word)?;
    let first = resolve.resolve(Place::value(first, first_at));
    let (_, _, [(same, done), (diff, diff_at)]) =
        selection(shape, parser, first.value, first.at, |test, at| {
            (binary(shape, test, Op::U64Eq, at)
                .is_some_and(|[word, zero]| word == delta && shape.u64(zero) == Some(0)))
            .then_some(())
        })?;
    if !first.fields.is_empty() || trailing_bytes(shape, diff, diff_at)? != delta {
        return None;
    }
    let full = resolve.resolve(Place::value(same, done));
    let &(word_extension, words) = resolve.tails.get(&full.value.get())?;
    let &[row, pos, candidate, from, maximum] = shape.pack(words.seed(), words.initialize())?
    else {
        return None;
    };
    // The low 32 bits of a nonzero difference were zero. Its first
    // differing octet is in 4..=7; the full-word arm starts at eight.
    if !full.fields.is_empty()
        || words.parent() != Some(parser)
        || !shape.definition_precedes(words.exit(), full.at)
        || binary(shape, candidate, Op::U64WrappingSub, words.initialize())? != [cursor, distance]
        || row != input
        || pos != cursor
        || shape.u64(from) != Some(8)
    {
        return None;
    }
    let byte_extension = extend_words(shape, resolve, word_extension, words)?;
    Some((
        window,
        LengthRange {
            minimum_accepted: 4,
            maximum_accepted: packed_width(shape.u64(maximum)?)?,
            maximum_distance: distance_guard(shape, window, distance, gate, 0)?,
            word_extension,
            byte_extension,
            probe: window,
            difference: delta,
            comparison: first_word,
        },
    ))
}

pub(in super::super::super) fn extend_words(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
) -> Option<u32> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let finish = tail.finish();
    let &[input, pos, prior, advance, max] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [rank, eight] = binary(shape, advance, Op::U64WrappingAdd, latch)?;
    if shape.u64(eight) != Some(8)
        || shape.lane(tail.carrier(), rank) != Some(3)
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if *source == tail.returned() && *output == tail.result())
        || ![0, 1, 2, 4]
            .into_iter()
            .all(|lane| shape.invariant_lane(tail, lane))
    {
        return None;
    }
    let returned = shape.packed_source(tail.returned(), finish);
    let (_, enough, [(difference, difference_at), (remainder, remainder_at)]) =
        selection(shape, id, returned, finish, |test, at| {
            let [prospective, maximum] = binary(shape, test, Op::U64Le, at)?;
            let sum = binary(shape, prospective, Op::U64WrappingAdd, at)
                .or_else(|| binary(shape, prospective, Op::U64Add, at))?;
            (maximum == max && sum == [rank, eight])
                .then_some(())
        })?;
    let actual_difference = shape.packed_source(difference, difference_at);
    let [same_rank, exchanged] = binary(shape, actual_difference, Op::U64Add, difference_at)
        .or_else(|| binary(shape, actual_difference, Op::U64WrappingAdd, difference_at))?;
    let delta = trailing_bytes(shape, exchanged, difference_at)?;
    let mismatch = shape.site(actual_difference)?;
    let compared = branches(shape, id).any(|(site, test)| {
        binary(shape, test, Op::U64Eq, site).is_some_and(|[word, zero]| {
            word == delta && shape.u64(zero) == Some(0)
                && shape.true_edge_precedes(site, latch)
                && on_edge(shape, id, test, false, mismatch)
        })
    });
    if same_rank != rank || !on_edge(shape, id, enough, true, latch)
        || !(compared || literal_difference(shape, id, delta, latch, mismatch))
    {
        return None;
    }
    let byte = resolve.resolve(Place::value(remainder, remainder_at));
    let &(byte_id, byte_tail) = resolve.tails.get(&byte.value.get())?;
    if byte_tail.parent() != Some(id)
        || !byte.fields.is_empty()
        || !shape.definition_precedes(byte_tail.exit(), byte.at)
        || shape.pack(byte_tail.seed(), byte_tail.initialize())? != [input, pos, prior, rank, max]
        || !on_edge(shape, id, enough, false, byte_tail.initialize())
    {
        return None;
    }
    extend_byte(shape, byte_id, byte_tail)?;
    Some(byte_id)
}

/// Pattern matching may test the difference directly against zero.
/// Both successors must be private to this test in the current visit.
fn literal_difference(
    shape: &Shape<'_, '_>, id: u32, delta: Value, latch: Site, mismatch: Site,
) -> bool {
    let Some(definition) = shape.site(delta) else { return false };
    shape.plan().blocks().iter().enumerate().any(|(index, block)| {
        if block.iteration() != Some(id) { return false; }
        let site = index as Site;
        let Term::Scalar(Branch::LiteralBranch { left, right, yes, no }) = shape.term(site)
            else { return false };
        let reaches = |edge, target| {
            shape.scope(edge) == Some(id) && !shape.is_backedge(site, edge)
                && shape.facts.predecessors(edge).ok() == Some(&[site])
                && shape.current_precedes(&[edge], target, Some(id))
        };
        left == delta && shape.u64(right) == Some(0) && yes != no
            && shape.definition_precedes(definition, site)
            && reaches(yes, latch) && reaches(no, mismatch)
    })
}

pub(in super::super::super) fn extend_byte(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<()> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let finish = tail.finish();
    let &[_, _, _, advance, maximum] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [rank, one] = binary(shape, advance, Op::U64WrappingAdd, latch)?;
    if shape.u64(one) != Some(1)
        || shape.lane(tail.carrier(), rank) != Some(3)
        || ![0, 1, 2, 4]
            .into_iter()
            .all(|lane| shape.invariant_lane(tail, lane))
    {
        return None;
    }
    let returned = shape.packed_source(tail.returned(), finish);
    let (_, more, [(with_input, used), (cap, _)]) =
        selection(shape, id, returned, finish, |test, at| {
            (binary(shape, test, Op::U64Lt, at) == Some([rank, maximum])).then_some(())
        })?;
    if cap != rank
        || shape.packed_source(with_input, used) != rank
        || !on_edge(shape, id, more, true, latch)
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if *source == tail.returned() && *output == tail.result())
    {
        return None;
    }
    Some(())
}

fn selection(
    shape: &Shape<'_, '_>,
    id: u32,
    value: Value,
    at: Site,
    matches: impl Fn(Value, Site) -> Option<()>,
) -> Option<(Site, Value, [(Value, Site); 2])> {
    branches(shape, id).find_map(|(branch, test)| {
        matches(test, branch)?;
        let (guard, values) = shape.values_selected_by(value, test, at)?;
        Some((guard, test, values))
    })
}

fn trailing_bytes(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<Value> {
    let [zeros, three] = binary(shape, value, Op::U64ShrWrap, at)?;
    let &[word] = scalar(shape, zeros, Op::U64Ctz, at)? else {
        return None;
    };
    (shape.u64(three) == Some(3)).then_some(word)
}

fn on_edge(shape: &Shape<'_, '_>, id: u32, predicate: Value, selected: bool, at: Site) -> bool {
    branches(shape, id)
        .any(|(site, test)| test == predicate && shape.branch_edge_precedes(site, selected, at))
}

fn requires(
    shape: &Shape<'_, '_>,
    predicate: Value,
    at: Site,
    check: impl Fn(Value) -> bool + Copy,
    depth: u8,
) -> bool {
    check(predicate)
        || (depth < 8
            && binary(shape, predicate, Op::BoolAnd, at).is_some_and(|parts| {
                parts
                    .into_iter()
                    .any(|part| requires(shape, part, at, check, depth + 1))
            }))
}
