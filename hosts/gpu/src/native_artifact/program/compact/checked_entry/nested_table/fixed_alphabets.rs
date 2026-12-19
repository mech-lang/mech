//! Constant-size alphabets gathered one symbol at a time or four halfwords
//! at a time. Both return a dense prefix of distinct, ordered symbol keys.
use super::{
    Action, CompactPortKind, Loop, Op, Primitive, Shape, Site, Tail, Value,
    header_runs::branches,
    huffman_tree::{add_is, binary, replacement, scalar},
    writer_scope_coverage::Coverage,
};
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "ordinal_code_assignment.rs"]
mod assign;
#[path = "partitioned_bucket_sort.rs"]
mod buckets;
#[path = "gathered_key_slots.rs"]
mod slots;
#[path = "fixed_tree_depths.rs"]
mod trees;

#[derive(Serialize)]
pub(super) struct Gather {
    symbols: u64,
    stride: u64,
    active: Value,
    child: Option<u32>,
    write: Site,
    selectors: BTreeMap<Site, u64>,
}

#[derive(Default, Serialize)]
pub(super) struct Alphabets {
    gathers: BTreeMap<u32, Gather>,
    partitions: BTreeMap<u32, buckets::Partition>,
    sorted: BTreeMap<u32, buckets::Sorted>,
    tables: trees::Tables,
    assignments: BTreeMap<u32, assign::Assignment>,
    pub(super) selectors: BTreeMap<Site, u64>,
}

pub(super) fn derive(shape: &Shape<'_, '_>, dag: &mut WorkDag, scopes: &mut Coverage) -> Alphabets {
    let mut result = Alphabets::default();
    for (id, cycle) in shape.plan().iterations().iter().enumerate() {
        let Loop::Tail(tail) = cycle else { continue };
        let id = id as u32;
        let Some(gather) = gather(shape, id, tail) else {
            continue;
        };
        scopes.include_counted(shape, dag, id, gather.symbols / gather.stride);
        if let Some(child) = gather.child {
            scopes.include_counted(shape, dag, child, gather.stride);
        }
        result.selectors.insert(gather.write, gather.symbols);
        result.selectors.extend(&gather.selectors);
        result.gathers.insert(id, gather);
    }
    for (id, cycle) in shape.plan().iterations().iter().enumerate() {
        let Loop::Tail(tail) = cycle else { continue };
        let id = id as u32;
        if let Some(part) = buckets::partition(shape, &result, id, tail) {
            scopes.include_counted(shape, dag, id, part.symbols);
            scopes.include_counted(shape, dag, part.insertion, part.symbols - 1);
            result.selectors.extend(&part.selectors);
            result.partitions.insert(id, part);
        }
        if let Some(sorted) = buckets::sorted(shape, &result, id, tail) {
            scopes.include_counted(shape, dag, id, sorted.symbols);
            scopes.include_counted(shape, dag, sorted.buckets, 64);
            // Across all occupied buckets at most one node per symbol
            // is visited, plus one terminal visit for each bucket.
            scopes.include_terminal(
                shape,
                dag,
                sorted.links,
                sorted.buckets,
                sorted.symbols + 64,
            );
            result.selectors.extend(&sorted.selectors);
            result.sorted.insert(id, sorted);
        }
    }
    trees::derive(shape, dag, scopes, &mut result);
    slots::bounds(shape, &mut result);
    result
}

fn edge(shape: &Shape<'_, '_>, id: u32, test: Value, taken: bool, at: Site) -> bool {
    branches(shape, id)
        .any(|(site, guard)| guard == test && shape.branch_edge_precedes(site, taken, at))
}

fn gather(shape: &Shape<'_, '_>, id: u32, outer: &Tail) -> Option<Gather> {
    let init = outer.initialize();
    let latch = outer.latch();
    let &[_, base, n, zero, empty, vacant] = shape.pack(outer.seed(), init)? else {
        return None;
    };
    let symbols = shape.u64(n)?;
    if !(2..=1024).contains(&symbols) || shape.u64(zero)? != 0 || shape.u64(vacant)? != 0 {
        return None;
    }
    let &[heads, offset, limit, after, entries, count] = shape.pack(outer.next(), latch)? else {
        return None;
    };
    let [rank, by] = binary(shape, after, Op::U64Add, latch)?;
    let stride = shape.u64(by)?;
    if !matches!(stride, 1 | 4)
        || symbols % stride != 0
        || [heads, offset, limit, rank]
            .into_iter()
            .enumerate()
            .any(|(lane, v)| shape.lane(outer.carrier(), v) != Some(lane as u32))
    {
        return None;
    }
    shape.tail_geometry(id, outer)?;
    let collection = shape
        .plan()
        .collections()
        .iter()
        .position(|c| c.output() == empty)?;
    let seed = shape.bounded_zero_row(
        collection,
        CompactPortKind::U32Row,
        outer.parent(),
        init,
        n,
        symbols,
    )?;
    if seed.yields != symbols {
        return None;
    }
    let more = branches(shape, id).find_map(|(site, test)| {
        (binary(shape, test, Op::U64Lt, site)? == [rank, limit]
            && shape.true_edge_precedes(site, latch))
        .then_some(test)
    })?;
    if !edge(shape, id, more, false, outer.finish()) {
        return None;
    }
    let mut selectors = BTreeMap::new();
    let (child, write) = if stride == 1 {
        let write = single(shape, id, outer, more, rank, entries, count)?;
        (None, write)
    } else {
        let (result, 0, used_at) = super::header_runs::tuple_projection(shape, entries)? else {
            return None;
        };
        let (other, 1, count_at) = super::header_runs::tuple_projection(shape, count)? else {
            return None;
        };
        let (child_id, child) =
            shape
                .plan()
                .iterations()
                .iter()
                .enumerate()
                .find_map(|(i, t)| {
                    let Loop::Tail(t) = t else { return None };
                    (t.result() == result && t.parent() == Some(id)).then_some((i as u32, t))
                })?;
        let use_site = child.initialize();
        let &[group, symbol, words, used] = shape.pack(child.seed(), use_site)? else {
            return None;
        };
        let (_, [_, (terminal, _)]) = shape.values_selected_by(group, more, use_site)?;
        if result != other
            || !shape.definition_precedes(child.exit(), used_at)
            || !shape.definition_precedes(child.exit(), count_at)
            || symbol != rank
            || shape.u64(terminal)? != 0
            || shape.lane(outer.carrier(), words) != Some(4)
            || shape.lane(outer.carrier(), used) != Some(5)
            || shape.pack(outer.returned(), outer.finish())? != [entries, used]
        {
            return None;
        }
        // Each live halfword produces exactly one key. The strict outer
        // guard and the zero terminal group leave no partial final group.
        let write = halfwords(shape, child_id, child)?;
        for (index, block) in shape.plan().blocks().iter().enumerate() {
            if block.iteration() != Some(id) {
                continue;
            }
            let Action::LibraryCall {
                template, operands, ..
            } = block.action()
            else {
                continue;
            };
            let &[row, selector] = operands.as_ref() else {
                continue;
            };
            let site = index as Site;
            if row == heads
                && template.primitive() == Primitive::MatrixScalarAccess
                && edge(shape, id, more, true, site)
                && let Some(top) = tally_slot(
                    shape,
                    selector,
                    rank,
                    offset,
                    shape.u64(base)?,
                    symbols,
                    site,
                )
            {
                selectors.insert(site, top);
            }
        }
        (Some(child_id), write)
    };
    Some(Gather {
        symbols,
        stride,
        active: outer.result(),
        child,
        write,
        selectors,
    })
}

fn tally_slot(
    shape: &Shape<'_, '_>,
    mut value: Value,
    rank: Value,
    base: Value,
    start: u64,
    symbols: u64,
    mut at: Site,
) -> Option<u64> {
    let mut extra = 0_u64;
    loop {
        let [left, right] = binary(shape, value, Op::U64WrappingAdd, at)?;
        if right == rank {
            let [first, actual] = binary(shape, left, Op::U64WrappingAdd, shape.site(value)?)?;
            let first = shape.u64(first)?;
            if actual != base || first == 0 {
                return None;
            }
            return first
                .checked_add(start)?
                .checked_add(symbols - 4)?
                .checked_add(extra);
        }
        extra = extra.checked_add(shape.u64(right)?)?;
        at = shape.site(value)?;
        value = left;
    }
}

fn single(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    more: Value,
    rank: Value,
    entries: Value,
    count: Value,
) -> Option<Site> {
    let latch = tail.latch();
    let (_, live, [(written, at), (old, _)]) = shape.conditional_copies(entries, latch)?;
    let (_, [(advanced, used_at), (used, _)]) = shape.values_selected_by(count, live, latch)?;
    let (write, before, key, slot) = replacement(shape, written, at)?;
    let [frequency, zero] = binary(shape, live, Op::U64Ne, write)?;
    let &[word] = scalar(shape, frequency, Op::U32ToU64, write)? else {
        return None;
    };
    let (_, [_, (absent, _)]) = shape.values_selected_by(word, more, shape.site(frequency)?)?;
    let [symbol, upper] = binary(shape, key, Op::U64BitOr, write)?;
    let [high, bits] = binary(shape, upper, Op::U64ShlWrap, write)?;
    (before == old
        && shape.lane(tail.carrier(), before) == Some(4)
        && shape.lane(tail.carrier(), used) == Some(5)
        && symbol == rank
        && high == frequency
        && shape.u64(bits)? == 10
        && shape.u64(zero)? == 0
        && shape.is_zero_u32(absent)
        && add_is(shape, advanced, used, 1, used_at)
        && add_is(shape, slot, used, 1, write)
        && edge(shape, id, live, true, write)
        && shape.pack(tail.returned(), tail.finish())? == [entries, count])
    .then_some(write)
}

fn halfwords(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<Site> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let &[rest, symbol, next, advanced] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [group, keep] = binary(shape, rest, Op::U64BitAnd, latch)?;
    let &[clear] = scalar(shape, keep, Op::U64BitNot, latch)? else {
        return None;
    };
    let [mask, shift] = binary(shape, clear, Op::U64ShlWrap, latch)?;
    let [lane, step] = binary(shape, shift, Op::U64ShlWrap, latch)?;
    let [zeros, scale] = binary(shape, lane, Op::U64ShrWrap, latch)?;
    let &[from] = scalar(shape, zeros, Op::U64Ctz, latch)? else {
        return None;
    };
    let (_, live, [(written, at), (old, _)]) = shape.conditional_copies(next, latch)?;
    let [word, zero] = binary(shape, live, Op::U64Ne, latch)?;
    let (write, before, key, slot) = replacement(shape, written, at)?;
    let [ordinal, upper] = binary(shape, key, Op::U64BitOr, write)?;
    let [high, bits] = binary(shape, upper, Op::U64ShlWrap, write)?;
    let [raw, width] = binary(shape, high, Op::U64BitAnd, write)?;
    let [used, one] = binary(shape, advanced, Op::U64Add, latch)?;
    // For a nonzero word, ctz / 16 selects a live lane in 0..4.
    // Clearing that halfword visits distinct lanes in increasing order.
    if [group, symbol, old, used]
        .into_iter()
        .enumerate()
        .any(|(i, v)| shape.lane(tail.carrier(), v) != Some(i as u32))
        || [mask, step, scale, zero, bits, width, one].map(|v| shape.u64(v))
            != [
                Some(65535),
                Some(4),
                Some(4),
                Some(0),
                Some(10),
                Some(65535),
                Some(1),
            ]
        || word != group
        || from != group
        || old != before
        || !add_is(shape, slot, used, 1, write)
        || binary(shape, raw, Op::U64ShrWrap, write)? != [group, shift]
        || binary(shape, ordinal, Op::U64WrappingAdd, write)? != [symbol, lane]
        || !edge(shape, id, live, true, write)
        || !edge(shape, id, live, true, latch)
        || !edge(shape, id, live, false, tail.finish())
        || shape.pack(tail.returned(), tail.finish())? != [next, used]
    {
        return None;
    }
    Some(write)
}
