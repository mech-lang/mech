//! Bound read-only cost reductions over a fixed symbol interval.
use super::super::{
    Kind, Loop, Op, Tail, Value, huffman_codes,
    huffman_tree::{add_is, binary, scalar},
    shapes::{Shape, Site},
};
use super::{branches, effects, selection};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Proof {
    pub(in super::super) header: Site,
    backedge: [Site; 2],
    pub(in super::super) visits: u64,
    symbols: [u64; 2],
    reads: Vec<Read>,
    maximum_reads: u64,
    terminal_reads: u64,
}

#[derive(Serialize)]
struct Read {
    site: Site,
    seed: Value,
    physical_selectors: [u64; 2],
    element_bytes: u64,
}

pub(in super::super) fn derive(shape: &Shape<'_, '_>) -> BTreeMap<u32, Proof> {
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, loop_)| {
            let Loop::Tail(tail) = loop_ else { return None };
            let id = id as u32;
            prove(shape, id, tail).map(|proof| (id, proof))
        })
        .collect()
}

fn prove(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<Proof> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let done = tail.finish();
    let (rank, bound) = shape.rank_guard(id, tail)?;
    let carrier = tail.carrier();
    let lane = shape.lane(carrier, rank)? as usize;
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    let first = shape.u64(*seed.get(lane)?)?;
    let upper = invariant_literal(shape, tail, seed, bound)?;
    let active_visits = upper.checked_sub(first)?;
    if active_visits == 0 {
        return None;
    }
    let visits = active_visits.checked_add(1)?;
    let next = shape.pack(tail.next(), latch)?;
    if !add_is(shape, *next.get(lane)?, rank, 1, latch) {
        return None;
    }
    let accumulated = shape.packed_source(tail.returned(), done);
    let cost_lane = shape.lane(carrier, accumulated)? as usize;
    let [previous, term] = binary(shape, *next.get(cost_lane)?, Op::U64Add, latch)?;
    if previous != accumulated {
        return None;
    }
    let (_, more) = branches(shape, id).find(|&(site, test)| {
        binary(shape, test, Op::U64Lt, site) == Some([rank, bound])
            && shape.true_edge_precedes(site, latch)
    })?;
    if !branches(shape, id)
        .any(|(site, test)| test == more && shape.branch_edge_precedes(site, false, done))
    {
        return None;
    }

    let [frequency, total_width] = binary(shape, term, Op::U64Mul, latch)?;
    let (width, extra) = if let Some([width, extra]) = binary(shape, total_width, Op::U64Add, latch)
    {
        (width, Some(extra))
    } else {
        (total_width, None)
    };
    let (counts, position, count_read) = word_read(shape, frequency, more, latch)?;
    let (widths, width_index, width_read, width_bytes) = width_read(shape, width, more, latch)?;
    if width_index != rank {
        return None;
    }
    let record = |row, index, site, element_bytes| {
        let row_lane = shape.lane(carrier, row)? as usize;
        if !shape.invariant_lane(tail, row_lane as u32) {
            return None;
        }
        let range = selector_range(shape, tail, seed, rank, index, [first, upper - 1], site)?;
        Some(Read {
            site,
            seed: *seed.get(row_lane)?,
            physical_selectors: [range[0].checked_add(1)?, range[1].checked_add(1)?],
            element_bytes,
        })
    };
    let mut reads = vec![
        record(counts, position, count_read, 4)?,
        record(widths, width_index, width_read, width_bytes)?,
    ];
    if let Some(extra) = extra {
        let (row, index, site) = byte_read(shape, extra, more, latch)?;
        reads.push(record(row, index, site, 1)?);
    }
    let read_sites: Vec<_> = reads.iter().map(|read| read.site).collect();
    if !effects(shape, id, &read_sites, &[], None, None)
        || shape
            .plan()
            .iterations()
            .iter()
            .any(|loop_| loop_.as_ref().parent() == Some(id))
    {
        return None;
    }

    // The checked getters match each selector to its own immutable row
    // and return zero on the out-of-row arm. The accumulator arithmetic
    // retains its native checked semantics. Its value never controls a
    // visit, mutates a row, or publishes an owner.
    Some(Proof {
        header: tail.header(),
        backedge: [latch, tail.header()],
        visits,
        symbols: [first, upper],
        maximum_reads: active_visits.checked_mul(reads.len() as u64)?,
        reads,
        terminal_reads: 0,
    })
}

fn invariant_literal(
    shape: &Shape<'_, '_>,
    tail: &Tail,
    seed: &[Value],
    value: Value,
) -> Option<u64> {
    if let Some(n) = shape.u64(value) {
        return Some(n);
    }
    let lane = shape.lane(tail.carrier(), value)?;
    shape.invariant_lane(tail, lane).then_some(())?;
    shape.u64(*seed.get(lane as usize)?)
}

fn selector_range(
    shape: &Shape<'_, '_>,
    tail: &Tail,
    seed: &[Value],
    rank: Value,
    index: Value,
    bounds: [u64; 2],
    at: Site,
) -> Option<[u64; 2]> {
    if index == rank {
        return Some(bounds);
    }
    if let Some([first, second]) = binary(shape, index, Op::U64WrappingAdd, at)
        .or_else(|| binary(shape, index, Op::U64Add, at))
    {
        let offset = if first == rank {
            second
        } else if second == rank {
            first
        } else {
            return None;
        };
        let offset = invariant_literal(shape, tail, seed, offset)?;
        return Some([
            bounds[0].checked_add(offset)?,
            bounds[1].checked_add(offset)?,
        ]);
    }
    let [cursor, base] = binary(shape, index, Op::U64Sub, at)?;
    if cursor != rank {
        return None;
    }
    let base = invariant_literal(shape, tail, seed, base)?;
    Some([bounds[0].checked_sub(base)?, bounds[1].checked_sub(base)?])
}

fn active_read(
    shape: &Shape<'_, '_>,
    value: Value,
    more: Value,
    at: Site,
) -> Option<(Value, Site, Value, Site)> {
    let (guard, _, [(value, at), (zero, _)]) = selection(shape, value, at, |test, _| test == more)?;
    Some((value, at, zero, guard))
}

fn word_read(
    shape: &Shape<'_, '_>,
    value: Value,
    more: Value,
    at: Site,
) -> Option<(Value, Value, Site)> {
    let (value, at, zero, guard) = active_read(shape, value, more, at)?;
    let (widen, &[word]) = shape.primitive(value, Op::U32ToU64)? else {
        return None;
    };
    if shape.u64(zero) != Some(0) || !shape.definition_precedes(widen, at) {
        return None;
    }
    let (row, rank, read) = shape.guarded_u32(word, widen)?;
    shape
        .true_edge_precedes(guard, read)
        .then_some((row, rank, read))
}

fn byte_read(
    shape: &Shape<'_, '_>,
    value: Value,
    more: Value,
    at: Site,
) -> Option<(Value, Value, Site)> {
    let (widen, &[byte]) = shape.primitive(value, Op::U8ToU64)? else {
        return None;
    };
    if !shape.definition_precedes(widen, at) {
        return None;
    }
    let (byte, at, zero, guard) = active_read(shape, byte, more, widen)?;
    shape.is_zero_u8(zero).then_some(())?;
    let (row, rank, read) = shape.guarded_integer(byte, at, Kind::U8)?;
    shape
        .true_edge_precedes(guard, read)
        .then_some((row, rank, read))
}

fn width_read(
    shape: &Shape<'_, '_>,
    value: Value,
    more: Value,
    at: Site,
) -> Option<(Value, Value, Site, u64)> {
    if scalar(shape, value, Op::U8ToU64, at).is_some() {
        let (row, rank, read) = byte_read(shape, value, more, at)?;
        return Some((row, rank, read, 1));
    }
    let (value, at, zero, guard) = active_read(shape, value, more, at)?;
    shape.u64(zero).filter(|&zero| zero == 0)?;
    let (row, rank, read) = huffman_codes::shifted_u32_read(shape, value, 16, at)?;
    shape
        .true_edge_precedes(guard, read)
        .then_some((row, rank, read, 4))
}
