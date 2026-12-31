//! Gather active symbols into a phase-local initialized word row.
use super::{
    Action, Loop, Missing, Op, Primitive, Tail, Value, phases,
    shapes::{Shape, Site},
};
use serde::Serialize;
use std::collections::BTreeMap;

const RANK: &str = "checked phase gather requires guarded symbol and used counters";
const READ: &str =
    "checked phase gather requires the guarded frequency row and a zero terminal read";
const WRITE: &str =
    "checked phase gather must carry the packed symbol at the next initialized slot";

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) write: Site,
    pub(super) open_row: Option<Site>,
    pub(super) copy_bytes: u64,
    pub(super) visits: Vec<u64>,
    pub(super) phase: u32,
    scratch_collection: u32,
    frequency_starts: Vec<u64>,
    pub(super) symbols: Vec<u64>,
    used_bounds: Vec<u64>,
    pub(super) ordinal_bits: u64,
    pub(super) read: Site,
    used_lane: u32,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    parents: &BTreeMap<u32, Result<phases::Proof, Missing>>,
) -> BTreeMap<u32, Result<Proof, Missing>> {
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            let phase = tail.parent()?;
            let parent = parents.get(&phase)?.as_ref().ok()?;
            let id = id as u32;
            let seed = shape.pack(tail.seed(), tail.initialize())?;
            let (rank, bound) = shape.rank_guard(id, tail)?;
            let bound_lane = shape.lane(tail.carrier(), bound)?;
            let symbols =
                parent.constants(shape, *seed.get(bound_lane as usize)?, tail.initialize())?;
            let (row_lane, scratch, before) =
                seed.iter().enumerate().find_map(|(lane, &value)| {
                    let (source, before) = shape.row_source(value, tail)?;
                    parent
                        .rows
                        .iter()
                        .find(|row| {
                            row.lengths == symbols
                                && shape.plan().collections()[row.initializer.collection as usize]
                                    .output()
                                    == source
                                && shape.current_precedes(
                                    &[row.initializer.finish],
                                    before,
                                    Some(phase),
                                )
                        })
                        .map(|row| (lane as u32, row, before))
                })?;
            Some((
                id,
                prove(
                    shape,
                    id,
                    tail,
                    phase,
                    parent,
                    (rank, bound),
                    (row_lane, scratch, before),
                ),
            ))
        })
        .collect()
}

fn prove(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    phase: u32,
    parent: &phases::Proof,
    (rank, bound): (Value, Value),
    (row_lane, scratch, before): (u32, &phases::Row, Site),
) -> Result<Proof, Missing> {
    let rank_error = (tail.header(), RANK);
    shape.tail_geometry(id, tail).ok_or(rank_error)?;
    let seed = shape
        .pack(tail.seed(), tail.initialize())
        .ok_or(rank_error)?;
    let next = shape.pack(tail.next(), tail.latch()).ok_or(rank_error)?;
    let rank_lane = shape.lane(tail.carrier(), rank).ok_or(rank_error)?;
    let bound_lane = shape.lane(tail.carrier(), bound).ok_or(rank_error)?;
    let next_rank = *next.get(rank_lane as usize).ok_or(rank_error)?;
    let (step, increment) = shape.primitive(next_rank, Op::U64Add).ok_or(rank_error)?;
    if shape.u64(seed[rank_lane as usize]) != Some(0)
        || !shape.plus_one(increment, rank)
        || !shape.definition_precedes(step, tail.latch())
        || !shape.invariant_lane(tail, bound_lane)
    {
        return Err(rank_error);
    }
    let guard = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, _)| {
            let site = site as Site;
            if shape.scope(site) != Some(id) || !shape.true_edge_precedes(site, step) {
                return None;
            }
            let (test, _, _) = shape.branch(site)?;
            let (at, operands) = shape.primitive(test, Op::U64Lt)?;
            (operands == [rank, bound] && shape.definition_precedes(at, site)).then_some(test)
        })
        .ok_or(rank_error)?;

    let write_error = (tail.header(), WRITE);
    let next_row = *next.get(row_lane as usize).ok_or(write_error)?;
    let (_, predicate, [updated, unchanged]) = shape
        .boolean_selection(next_row, tail.latch())
        .ok_or(write_error)?;
    let (_, [(new_row, written_at), _]) = shape
        .values_selected_by(next_row, predicate, tail.latch())
        .ok_or(write_error)?;
    if shape.lane(tail.carrier(), unchanged) != Some(row_lane) || new_row != updated {
        return Err(write_error);
    }
    let write = shape.site(updated).ok_or(write_error)?;
    let bad = (write, WRITE);
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(write)
    else {
        return Err(bad);
    };
    let &[row, key, index] = operands.as_ref() else {
        return Err(bad);
    };
    let (index_at, &[used, one]) = shape
        .primitive(index, Op::U64WrappingAdd)
        .or_else(|| shape.primitive(index, Op::U64Add))
        .ok_or(bad)?
    else {
        return Err(bad);
    };
    let used_lane = shape.lane(tail.carrier(), used).ok_or(bad)?;
    let next_used = *next.get(used_lane as usize).ok_or(bad)?;
    let (_, active, [increment, old_row_len]) = shape
        .boolean_selection(next_used, tail.latch())
        .ok_or(bad)?;
    let (_, [(candidate, used_at), _]) = shape
        .values_selected_by(next_used, predicate, tail.latch())
        .ok_or(bad)?;
    let (used_step, advance) = shape.primitive(increment, Op::U64Add).ok_or(bad)?;
    if template.primitive() != Primitive::MatrixIndexedReplace
        || *output != updated
        || row != unchanged
        || shape.u64(one) != Some(1)
        || shape.u64(seed[used_lane as usize]) != Some(0)
        || old_row_len != used
        || predicate != active
        || candidate != increment
        || !shape.plus_one(advance, used)
        || !shape.definition_precedes(index_at, write)
        || !shape.definition_precedes(write, written_at)
        || !shape.definition_precedes(used_step, used_at)
        || shape.pack(tail.returned(), tail.finish()) != Some(&[next_row, next_used][..])
    {
        return Err(bad);
    }

    let (active_at, &[frequency, zero]) = shape.primitive(predicate, Op::U64Ne).ok_or(bad)? else {
        return Err(bad);
    };
    if shape.u64(zero) != Some(0) {
        return Err(bad);
    }
    let (_, active_word, present_at) = shape
        .guarded_widening(frequency, guard, active_at, super::Kind::U32)
        .ok_or((active_at, READ))?;
    let available = shape.packed_source(active_word, present_at);
    let (read_guard, has_frequency, [read, fallback]) = shape
        .boolean_selection(available, present_at)
        .ok_or((present_at, READ))?;
    let read_at = shape.site(read).ok_or((present_at, READ))?;
    let read_error = (read_at, READ);
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(read_at)
    else {
        return Err(read_error);
    };
    let &[freqs, read_index] = operands.as_ref() else {
        return Err(read_error);
    };
    let (cmp, &[ordinal, extent]) = shape
        .primitive(has_frequency, Op::U64Lt)
        .ok_or(read_error)?
    else {
        return Err(read_error);
    };
    let extent_at = shape.site(extent).ok_or(read_error)?;
    let Action::LibraryCall {
        template: length,
        operands: source,
        output: size,
    } = shape.action(extent_at)
    else {
        return Err(read_error);
    };
    let ordinal = shape.packed_source(ordinal, cmp);
    let (sum, &[offset, symbol]) = shape
        .primitive(ordinal, Op::U64WrappingAdd)
        .ok_or(read_error)?
    else {
        return Err(read_error);
    };
    let start = shape.lane(tail.carrier(), offset).ok_or(read_error)?;
    let freq_lane = shape
        .lane(tail.carrier(), shape.packed_source(freqs, read_at))
        .ok_or(read_error)?;
    if template.primitive() != Primitive::MatrixScalarAccess
        || *output != read
        || !shape.is_zero_u32(fallback)
        || length.primitive() != Primitive::SequenceLength
        || *size != extent
        || source.as_ref() != [freqs]
        || symbol != rank
        || !shape.invariant_lane(tail, start)
        || !shape.invariant_lane(tail, freq_lane)
        || !shape.definition_precedes(sum, cmp)
        || !shape.true_edge_precedes(read_guard, read_at)
    {
        return Err(read_error);
    }
    let (selector, args) = shape
        .primitive(read_index, Op::U64WrappingAdd)
        .or_else(|| shape.primitive(read_index, Op::U64Add))
        .ok_or(read_error)?;
    let compared = shape.packed_source(args[0], selector);
    if compared != ordinal || !shape.plus_one(args, args[0]) {
        return Err(read_error);
    }
    let starts = parent
        .constants(shape, seed[start as usize], tail.initialize())
        .ok_or(read_error)?;
    if starts
        .iter()
        .zip(&scratch.lengths)
        .any(|(&start, &symbols)| start.checked_add(symbols).is_none())
    {
        return Err(read_error);
    }
    let (narrow, &[word]) = shape.primitive(key, Op::U64ToU32).ok_or(bad)? else {
        return Err(bad);
    };
    let word = if let Some((at, &[source, mask])) = shape.primitive(word, Op::U64BitAnd) {
        if shape.u64(mask).ok_or(bad)? & 1023 != 1023 || !shape.definition_precedes(at, narrow) {
            return Err(bad);
        }
        source
    } else {
        word
    };
    let (packed, &[symbol, high]) = shape.primitive(word, Op::U64BitOr).ok_or(bad)? else {
        return Err(bad);
    };
    let (shift, &[upper, bits]) = shape.primitive(high, Op::U64ShlWrap).ok_or(bad)? else {
        return Err(bad);
    };
    let bits = shape.u64(bits).ok_or(bad)?;
    if bits != 10
        || symbol != rank
        || upper != frequency
        || !shape.definition_precedes(shift, packed)
        || !shape.definition_precedes(packed, narrow)
        || !shape.definition_precedes(narrow, write)
        || scratch
            .lengths
            .iter()
            .any(|&size| size < 2 || size > (1 << bits))
    {
        return Err(bad);
    }
    let visits = scratch.lengths.iter().map(|n| n + 1).collect();
    Ok(Proof {
        header: tail.header(),
        backedge: [tail.latch(), tail.header()],
        write,
        copy_bytes: scratch.initializer.maximum_copy_bytes_per_push,
        visits,
        phase,
        open_row: (before != tail.initialize()).then_some(before),
        scratch_collection: scratch.initializer.collection,
        frequency_starts: starts,
        symbols: scratch.lengths.clone(),
        used_bounds: scratch.lengths.clone(),
        ordinal_bits: bits,
        read: read_at,
        used_lane,
    })
}
