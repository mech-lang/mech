//! The small alphabet sort uses disjoint output, head, predecessor and
//! insertion regions in one initialized row. Follow the row chosen by
//! each branch along with the counts that describe the two partitions.
use super::super::{
    header_runs::{branches, tuple_projection},
    stored_writer::operands_for,
};
use super::{
    Alphabets, CompactPortKind, Loop, Op, Primitive, Shape, Site, Tail, Value, add_is, binary,
    edge, replacement, scalar,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Serialize)]
struct Layout {
    head: u64,
    link: u64,
    high: u64,
    words: u64,
}

impl Layout {
    // Recover the three disjoint symbol banks from the initialized
    // scratch extent and the number of bits occupied in the mask.
    fn new(words: u64, buckets: u64, symbols: u64) -> Option<Self> {
        if !(1..=u64::BITS.into()).contains(&buckets) {
            return None;
        }
        let banks = words.checked_sub(buckets)?;
        let width = banks / 3;
        if banks % 3 != 0 || symbols == 0 || symbols > width {
            return None;
        }
        let head = width.checked_add(1)?;
        let link = head.checked_add(buckets)?;
        let high = link.checked_add(width)?;
        words.checked_mul(4)?;
        Some(Self {
            head,
            link,
            high,
            words,
        })
    }
}

#[derive(Serialize)]
pub(super) struct Partition {
    layout: Layout,
    pub(super) copy_bytes: u64,
    pub(super) gather: u32,
    pub(super) symbols: u64,
    pub(super) insertion: u32,
    pub(super) selectors: BTreeMap<Site, u64>,
}

fn nonzero(shape: &Shape<'_, '_>, id: u32, tail: &Tail, value: Value) -> Option<Value> {
    branches(shape, id).find_map(|(site, test)| {
        let [rank, zero] = binary(shape, test, Op::U64Ne, site)?;
        (value == rank
            && shape.u64(zero)? == 0
            && shape.true_edge_precedes(site, tail.latch())
            && shape.branch_edge_precedes(site, false, tail.finish()))
        .then_some(test)
    })
}

fn delta(shape: &Shape<'_, '_>, value: Value, base: u64, rank: Value, at: Site) -> bool {
    binary(shape, value, Op::U64WrappingAdd, at)
        .is_some_and(|[offset, index]| shape.u64(offset) == Some(base) && index == rank)
}

fn high(
    layout: Layout,
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    expected: [Value; 3],
    selectors: &mut BTreeMap<Site, u64>,
) -> Option<()> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    if shape.pack(tail.seed(), tail.initialize())? != expected {
        return None;
    }
    let &[updated, key, prior] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [rank, one] = binary(shape, prior, Op::U64Sub, latch)?;
    let (write, [row, put, selector]) =
        operands_for(shape, updated, Primitive::MatrixIndexedReplace, latch)?;
    let (_, moving, [(old, _), (current, _)]) = shape.conditional_copies(put, write)?;
    let (branch, positive, [(word, read_at), (fallback, _)]) =
        shape.conditional_copies(old, shape.site(moving)?)?;
    let [position, zero] = binary(shape, positive, Op::U64Gt, branch)?;
    let (read, [source, from]) = operands_for(shape, word, Primitive::MatrixScalarAccess, read_at)?;
    if [row, key, rank]
        .into_iter()
        .enumerate()
        .any(|(i, v)| shape.lane(tail.carrier(), v) != Some(i as u32))
        || current != key
        || fallback != key
        || source != row
        || position != rank
        || shape.u64(zero)? != 0
        || shape.u64(one)? != 1
        || !delta(shape, selector, layout.high, rank, write)
        || !delta(shape, from, layout.high - 1, rank, read)
        || binary(shape, moving, Op::U32Gt, write)? != [old, key]
        || !shape.true_edge_precedes(branch, read)
        || !edge(shape, id, moving, true, latch)
        || !edge(shape, id, moving, false, tail.finish())
        || shape.packed_source(tail.returned(), tail.finish()) != updated
    {
        return None;
    }
    // At zero the selected predecessor equals the key. The strict
    // comparison cannot move again and the decrement cannot underflow.
    selectors.insert(read, layout.words - 1);
    selectors.insert(write, layout.words);
    Some(())
}

pub(super) fn partition(
    shape: &Shape<'_, '_>,
    alphabets: &Alphabets,
    id: u32,
    tail: &Tail,
) -> Option<Partition> {
    let init = tail.initialize();
    let latch = tail.latch();
    let &[keys, used, scratch, mask, count] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    let (active, 0, rows_at) = tuple_projection(shape, keys)? else {
        return None;
    };
    let (length, 1, used_at) = tuple_projection(shape, used)? else {
        return None;
    };
    let (&gather, input) = alphabets.gathers.iter().find(|(_, g)| g.active == active)?;
    let Loop::Tail(source) = &shape.plan().iterations()[gather as usize] else {
        return None;
    };
    if length != active
        || shape.u64(mask)? != 0
        || shape.u64(count)? != 0
        || source.parent() != tail.parent()
        || !shape.definition_precedes(source.exit(), rows_at)
        || !shape.definition_precedes(source.exit(), used_at)
    {
        return None;
    }
    shape.tail_geometry(id, tail)?;
    let &[words, rest, updated, occupied, large_count] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [remaining, one] = binary(shape, rest, Op::U64WrappingSub, latch)?;
    let more = nonzero(shape, id, tail, remaining)?;
    let (_, low, [(linked, at), (larger, other_at)]) = shape.conditional_copies(updated, latch)?;
    let (_, large, [(inserted, exit), (state, _)]) = shape.conditional_copies(larger, other_at)?;
    let (_, [(incremented, high_at), (high_count, _)]) =
        shape.values_selected_by(large_count, large, latch)?;
    let (_, [(merged, merge_at), (old_mask, _)]) =
        shape.values_selected_by(occupied, low, latch)?;
    if [words, remaining, state, old_mask, high_count]
        .into_iter()
        .enumerate()
        .any(|(i, v)| shape.lane(tail.carrier(), v) != Some(i as u32))
        || shape.u64(one)? != 1
        || !add_is(shape, incremented, high_count, 1, high_at)
        || shape.pack(tail.returned(), tail.finish())? != [updated, occupied, large_count]
    {
        return None;
    }
    let [check, below] = binary(shape, low, Op::BoolAnd, at)?;
    let [frequency, limit] = binary(shape, below, Op::U64Lt, at)?;
    let words_count = shape
        .zero_initializer(scratch, tail, CompactPortKind::U32Row)
        .ok()?
        .yields;
    let layout = Layout::new(words_count, shape.u64(limit)?, input.symbols)?;
    let [wide, bits] = binary(shape, frequency, Op::U64ShrWrap, at)?;
    let &[key] = scalar(shape, wide, Op::U32ToU64, at)? else {
        return None;
    };
    let (_, [(present, read_at), (empty, _)]) =
        shape.values_selected_by(key, more, shape.site(wide)?)?;
    let (read, [row, slot]) = operands_for(shape, present, Primitive::MatrixScalarAccess, read_at)?;
    let [previous, flag] = binary(shape, merged, Op::U64BitOr, merge_at)?;
    let [unit, shift] = binary(shape, flag, Op::U64ShlWrap, merge_at)?;
    if check != more
        || shape.u64(bits)? != 10
        || binary(shape, large, Op::U64Ge, other_at)? != [frequency, limit]
        || !shape.is_zero_u32(empty)
        || row != words
        || slot != remaining
        || previous != old_mask
        || shape.u64(unit)? != 1
        || shift != frequency
        || !edge(shape, id, more, true, read)
    {
        return None;
    }
    let (link, [with_head, prior, index]) =
        operands_for(shape, linked, Primitive::MatrixIndexedReplace, at)?;
    let (head, old, successor, selector) = replacement(shape, with_head, link)?;
    let (load, [from, location]) = operands_for(shape, prior, Primitive::MatrixScalarAccess, head)?;
    let [symbol, offset] = binary(shape, index, Op::U64WrappingAdd, link)?;
    let [word, ordinal] = binary(shape, symbol, Op::U64BitAnd, link)?;
    if old != state
        || from != state
        || selector != location
        || word != wide
        || shape.u64(ordinal)? != 1023
        || shape.u64(offset)? != layout.link
        || !add_is(shape, successor, symbol, 1, head)
        || !add_is(shape, selector, frequency, layout.head, load)
        || ![load, head, link]
            .into_iter()
            .all(|at| edge(shape, id, low, true, at))
    {
        return None;
    }
    let mut selectors = BTreeMap::from([
        (read, input.symbols),
        (load, layout.link - 1),
        (head, layout.link - 1),
        (link, layout.link + input.symbols - 1),
    ]);
    let (insertion, child) =
        shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(index, loop_)| {
                let Loop::Tail(child) = loop_ else {
                    return None;
                };
                (child.parent() == Some(id) && child.result() == inserted)
                    .then_some((index as u32, child))
            })?;
    if !edge(shape, id, large, true, child.initialize())
        || !shape.definition_precedes(child.exit(), exit)
    {
        return None;
    }
    // High counts only increase on a live large key. Before each insertion
    // they are at most the number of previously consumed keys.
    high(
        layout,
        shape,
        insertion,
        child,
        [state, key, high_count],
        &mut selectors,
    )?;
    Some(Partition {
        layout,
        copy_bytes: layout.words * 4,
        gather,
        symbols: input.symbols,
        insertion,
        selectors,
    })
}

// Clearing the lowest bit selects each occupied head once. Reverse
// collection has installed one successor per distinct symbol, so a list
// cannot cycle or share a node with another bucket. Output writes address
// the disjoint front of the row. Across the entire walk the number emitted
// plus the high count is exactly the gathered count.
#[derive(Serialize)]
pub(super) struct Sorted {
    pub(super) partition: u32,
    pub(super) buckets: u32,
    pub(super) links: u32,
    pub(super) symbols: u64,
    pub(super) selectors: BTreeMap<Site, u64>,
}

pub(super) fn field(shape: &Shape<'_, '_>, row: Value, ordinal: usize, at: Site) -> Option<Value> {
    let (source, actual) = shape.frame_projection(row)?;
    (ordinal == actual && shape.definition_precedes(shape.site(row)?, at)).then_some(source)
}

fn read_node(
    shape: &Shape<'_, '_>,
    id: u32,
    more: Value,
    word: Value,
    state: Value,
    site: Site,
) -> Option<(Site, Value)> {
    let &[raw] = scalar(shape, word, Op::U32ToU64, site)? else {
        return None;
    };
    let (_, [(found, at), (empty, _)]) = shape.values_selected_by(raw, more, shape.site(word)?)?;
    let (read, [row, slot]) = operands_for(shape, found, Primitive::MatrixScalarAccess, at)?;
    (row == state && shape.is_zero_u32(empty) && edge(shape, id, more, true, read))
        .then_some((read, slot))
}

fn links(
    layout: Layout,
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    symbols: u64,
    selectors: &mut BTreeMap<Site, u64>,
) -> Option<()> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let &[updated, frequency, next, after] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let &[state, count] = shape.pack(tail.returned(), tail.finish())? else {
        return None;
    };
    let (write, row, key, slot) = replacement(shape, updated, latch)?;
    let [upper, symbol] = binary(shape, key, Op::U64BitOr, write)?;
    let [value, bits] = binary(shape, upper, Op::U64ShlWrap, write)?;
    let [node, one] = binary(shape, symbol, Op::U64WrappingSub, write)?;
    let more = nonzero(shape, id, tail, node)?;
    let (load, from) = read_node(shape, id, more, next, state, latch)?;
    if [state, frequency, node, count]
        .into_iter()
        .enumerate()
        .any(|(i, v)| shape.lane(tail.carrier(), v) != Some(i as u32))
        || value != frequency
        || shape.u64(bits)? != 10
        || shape.u64(one)? != 1
        || row != state
        || !add_is(shape, from, node, layout.link - 1, load)
        || !add_is(shape, after, count, 1, latch)
        || !add_is(shape, slot, count, 1, write)
        || !edge(shape, id, more, true, write)
    {
        return None;
    }
    selectors.insert(load, layout.link + symbols - 1);
    selectors.insert(write, symbols);
    Some(())
}

fn buckets(
    layout: Layout,
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    symbols: u64,
    selectors: &mut BTreeMap<Site, u64>,
) -> Option<u32> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let &[updated, rest, after] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [mask, reduced] = binary(shape, rest, Op::U64BitAnd, latch)?;
    let [old, one] = binary(shape, reduced, Op::U64WrappingSub, latch)?;
    let more = nonzero(shape, id, tail, mask)?;
    let frame = field(shape, updated, 0, latch)?;
    if old != mask
        || shape.u64(one)? != 1
        || field(shape, after, 1, latch)? != frame
        || shape.packed_source(tail.returned(), tail.finish()) != frame
    {
        return None;
    }
    let (_, [(walked, exit), (unchanged, at)]) =
        shape.values_selected_by(frame, more, shape.site(updated)?)?;
    let &[state, count] = shape.pack(unchanged, at)? else {
        return None;
    };
    let (child_id, child) =
        shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(index, loop_)| {
                let Loop::Tail(t) = loop_ else { return None };
                (t.result() == walked && t.parent() == Some(id)).then_some((index as u32, t))
            })?;
    let init = child.initialize();
    let &[row, frequency, node, rank] = shape.pack(child.seed(), init)? else {
        return None;
    };
    let &[word] = scalar(shape, frequency, Op::U64Ctz, init)? else {
        return None;
    };
    let (read, selector) = read_node(shape, id, more, node, state, init)?;
    if [state, mask, count]
        .into_iter()
        .enumerate()
        .any(|(i, v)| shape.lane(tail.carrier(), v) != Some(i as u32))
        || word != mask
        || row != state
        || rank != count
        || !add_is(shape, selector, frequency, layout.head, read)
        || !edge(shape, id, more, true, init)
        || !shape.definition_precedes(child.exit(), exit)
    {
        return None;
    }
    selectors.insert(read, layout.link - 1);
    links(layout, shape, child_id, child, symbols, selectors)?;
    Some(child_id)
}

pub(super) fn sorted(
    shape: &Shape<'_, '_>,
    alphabets: &Alphabets,
    id: u32,
    tail: &Tail,
) -> Option<Sorted> {
    let init = tail.initialize();
    let latch = tail.latch();
    let &[row, zero, large, low] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    let bucket = field(shape, row, 0, init)?;
    if field(shape, low, 1, init)? != bucket || shape.u64(zero)? != 0 {
        return None;
    }
    let holder = field(shape, large, 2, init)?;
    let (&partition, input) = alphabets.partitions.iter().find(|(i, _)| {
        matches!(&shape.plan().iterations()[**i as usize], Loop::Tail(t) if t.result() == holder)
    })?;
    let layout = input.layout;
    let Loop::Tail(collect) = &shape.plan().iterations()[partition as usize] else {
        return None;
    };
    let (bucket_id, walk) =
        shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(index, loop_)| {
                let Loop::Tail(t) = loop_ else { return None };
                (t.result() == bucket && t.parent() == tail.parent()).then_some((index as u32, t))
            })?;
    let start = walk.initialize();
    let &[first, occupied, empty] = shape.pack(walk.seed(), start)? else {
        return None;
    };
    if shape.u64(empty)? != 0
        || collect.parent() != tail.parent()
        || field(shape, first, 0, start)? != holder
        || field(shape, occupied, 1, start)? != holder
        || !shape.definition_precedes(collect.exit(), start)
        || !shape.definition_precedes(collect.exit(), init)
        || !shape.definition_precedes(walk.exit(), init)
    {
        return None;
    }
    shape.tail_geometry(id, tail)?;
    let &[next, after, end, offset] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let (write, [state, key, slot]) =
        operands_for(shape, next, Primitive::MatrixIndexedReplace, latch)?;
    let (read, [current, from]) = operands_for(shape, key, Primitive::MatrixScalarAccess, write)?;
    let [rank, one] = binary(shape, after, Op::U64Add, latch)?;
    let [out, unit] = binary(shape, slot, Op::U64WrappingAdd, write)?;
    let more = branches(shape, id).find_map(|(at, test)| {
        (binary(shape, test, Op::U64Lt, at)? == [rank, end] && shape.true_edge_precedes(at, latch))
            .then_some(test)
    })?;
    if [state, rank, end, offset]
        .into_iter()
        .enumerate()
        .any(|(i, v)| shape.lane(tail.carrier(), v) != Some(i as u32))
        || shape.u64(one)? != 1
        || shape.u64(unit)? != 1
        || current != state
        || !delta(shape, from, layout.high, rank, read)
        || binary(shape, out, Op::U64Add, write)? != [offset, rank]
        || !edge(shape, id, more, true, read)
        || !edge(shape, id, more, true, write)
        || !edge(shape, id, more, false, tail.finish())
        || shape.packed_source(tail.returned(), tail.finish()) != state
    {
        return None;
    }
    let symbols = input.symbols;
    let mut selectors = BTreeMap::from([(read, layout.high + symbols - 1), (write, symbols)]);
    let links = buckets(layout, shape, bucket_id, walk, symbols, &mut selectors)?;
    Some(Sorted {
        partition,
        buckets: bucket_id,
        links,
        symbols,
        selectors,
    })
}

#[cfg(test)]
mod layout_tests {
    use super::Layout;
    #[test]
    fn checks_all_scratch_banks_and_the_mask_width() {
        let layout = Layout::new(3 * 272 + 32, 32, 271).unwrap();
        assert_eq!((layout.head, layout.link, layout.high), (273, 305, 577));
        assert!(Layout::new(3 * 272 + 32, 32, 273).is_none());
        assert!(Layout::new(3 * 272 + 31, 32, 272).is_none());
        assert!(Layout::new(3 * 272 + 65, 65, 272).is_none());
        assert!(Layout::new(u64::MAX, 3, 1).is_none());
    }
}
