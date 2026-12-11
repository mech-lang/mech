//! Recover the exact frequency and observation changes of an interior scan.
//! A consumer must still certify the live history, row extents and interval.
use super::super::super::{
    huffman_tree::{add_left, scalar},
    reduced_literal_entry::match_histogram::row_increment,
    stored_writer::operands_for,
};
use super::{phase::Phase, *};
use mech_core::ValueData;

#[derive(Serialize)]
pub(super) struct Counts {
    seek_literal: Site,
    deferred_literal: Site,
    match_buckets: [Site; 2],
    interior_edge: Site,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    phase: &Phase,
    body: &Tail,
    seek: &Tail,
    lazy: &Tail,
    clipped: &Tail,
) -> Result<Counts, Missing> {
    let seek_literal = seek_counts(shape, phase, body, seek, lazy).ok_or((
        seek.latch(),
        "the interior seek must count the byte it skips and pass its latest frequency row",
    ))?;
    let [deferred_literal, interior_edge] = deferred_counts(shape, lazy, clipped).ok_or((
        lazy.latch(),
        "an interior deferral must count one literal and carry it to the next position",
    ))?;
    let match_buckets = match_counts(shape, phase, lazy).ok_or((
        lazy.finish(),
        "the accepted token must count its actual length and distance symbols",
    ))?;
    Ok(Counts {
        seek_literal,
        deferred_literal,
        match_buckets,
        interior_edge,
    })
}

fn seek_counts(
    shape: &Shape<'_, '_>,
    phase: &Phase,
    body: &Tail,
    seek: &Tail,
    lazy: &Tail,
) -> Option<Site> {
    let args = shape.pack(seek.seed(), seek.initialize())?;
    let latch = seek.latch();
    let &[_, _, _, frequency, _, _, _] = shape.pack(seek.next(), latch)? else {
        return None;
    };
    let &[last_row, last_position, _] = shape.pack(seek.returned(), seek.finish())? else {
        return None;
    };
    let (at, row) = literal(shape, seek, frequency, latch, 4)?;
    let (_, _, [_, (miss, miss_at)]) = shape.conditional_copies(phase.result, phase.count)?;
    let &[_, _, _, _, counted, observations, _] = shape.pack(miss, miss_at)? else {
        return None;
    };
    let start = lazy.initialize();
    let seed = shape.pack(lazy.seed(), start)?;
    let [old, skipped] = binary(shape, seed[6], Op::U64Add, start)?;
    let [after, before] = binary(shape, skipped, Op::U64Sub, start)?;
    let [floor, one] = binary(shape, args[6], Op::U64Sub, seek.initialize())?;
    (shape.lane(seek.carrier(), row) == Some(3)
        && shape.lane(seek.carrier(), last_row) == Some(3)
        && shape.lane(seek.carrier(), last_position) == Some(4)
        && shape.lane(body.carrier(), args[3]) == Some(5)
        && shape.lane(body.carrier(), args[0]) == Some(0)
        && shape.lane(body.carrier(), seed[0]) == Some(0)
        && shape.lane(body.carrier(), old) == Some(6)
        && shape.lane(body.carrier(), floor) == Some(11)
        && shape.u64(one) == Some(1)
        && shape.invariant_lane(body, 11)
        && shape.invariant_lane(seek, 6)
        && before == phase.position
        && project(shape, after) == Some((seek.result(), 1))
        && project(shape, seed[5]) == Some((seek.result(), 0))
        && shape.packed_source(counted, miss_at) == shape.packed_source(seed[5], start)
        && shape.packed_source(observations, miss_at) == shape.packed_source(seed[6], start))
    .then_some(at)
}

fn deferred_counts(shape: &Shape<'_, '_>, lazy: &Tail, clipped: &Tail) -> Option<[Site; 2]> {
    let latch = lazy.latch();
    let id = shape.scope(lazy.header())?;
    let next = shape.pack(lazy.next(), latch)?;
    let (decision, defer) =
        branches(shape, id).find(|(edge, _)| shape.true_edge_precedes(*edge, latch))?;
    let (_, [(update, did), (keep, _)]) = shape.values_selected_by(next[5], defer, latch)?;
    let (at, row) = literal(shape, lazy, update, did, 7)?;
    let (interior, _) = branches(shape, id).find(|(edge, predicate)| {
        let Some([position, limit]) = binary(shape, *predicate, Op::U64Lt, *edge) else {
            return false;
        };
        position == next[7]
            && shape.lane(lazy.carrier(), limit) == Some(10)
            && shape.true_edge_precedes(*edge, latch)
            && shape.branch_edge_precedes(*edge, false, clipped.initialize())
    })?;
    let old = add_left(shape, next[6], 1, latch)?;
    (row == keep
        && shape.lane(lazy.carrier(), row) == Some(5)
        && shape.lane(lazy.carrier(), old) == Some(6)
        && shape.invariant_lane(lazy, 10)
        && shape.true_edge_precedes(decision, interior))
    .then_some([at, interior])
}

fn literal(
    shape: &Shape<'_, '_>,
    body: &Tail,
    output: Value,
    use_site: Site,
    position_lane: u32,
) -> Option<(Site, Value)> {
    let (at, row, symbol) = row_increment(shape, output, use_site)?;
    let &[byte] = scalar(shape, symbol, Op::U8ToU64, at)? else {
        return None;
    };
    let (read, [input, selector]) = operands_for(shape, byte, Primitive::MatrixScalarAccess, at)?;
    let position = add_left(shape, selector, 1, read)?;
    (shape.kind(byte) == Some(Kind::U8)
        && shape.lane(body.carrier(), input) == Some(0)
        && shape.lane(body.carrier(), position) == Some(position_lane))
    .then_some((at, row))
}

fn match_counts(shape: &Shape<'_, '_>, phase: &Phase, lazy: &Tail) -> Option<[Site; 2]> {
    let id = shape.scope(lazy.header())?;
    let (_, defer) =
        branches(shape, id).find(|(edge, _)| shape.true_edge_precedes(*edge, lazy.latch()))?;
    let (returned, at) = shape.identity_before(lazy.returned(), lazy.finish(), None);
    let (_, [_, (accept, used)]) = shape.values_selected_by(returned, defer, at)?;
    let &[_, _, _, written, counted, observations, end] = shape.pack(accept, used)? else {
        return None;
    };
    let (append, [_, token]) = operands_for(shape, written, Primitive::SequenceAppend, used)?;
    if Some(&append) != phase.appends.first() {
        return None;
    }
    let [_, length] = binary(shape, end, Op::U64Add, used)?;
    let [_, low] = binary(shape, token, Op::U64BitOr, append)?;
    let [offset, _] = binary(shape, low, Op::U64BitOr, append)?;
    let [distance, _] = binary(shape, offset, Op::U64ShlWrap, append)?;
    let (offset_write, intermediate, offset_symbol) = row_increment(shape, counted, used)?;
    let (length_write, row, length_symbol) = row_increment(shape, intermediate, offset_write)?;
    let old = add_left(shape, observations, 1, used)?;
    (shape.lane(lazy.carrier(), row) == Some(5)
        && shape.lane(lazy.carrier(), old) == Some(6)
        && length_bucket(shape, length_symbol, length, length_write).is_some()
        && offset_bucket(shape, offset_symbol, distance, offset_write).is_some())
    .then_some([length_write, offset_write])
}

// Replay uses standard Deflate length symbols over the proved match width.
fn length_bucket(shape: &Shape<'_, '_>, symbol: Value, length: Value, at: Site) -> Option<()> {
    const LENGTH_BASES: [u64; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    let [base, slot] = binary(shape, symbol, Op::U64WrappingAdd, at)?;
    let &[byte] = scalar(shape, slot, Op::U8ToU64, at)? else {
        return None;
    };
    let (table, index, _) = shape.guarded_integer(byte, at, Kind::U8)?;
    let values = byte_table(shape, table)?;
    (shape.u64(base) == Some(257)
        && index == length
        && (3..=258).all(|len| {
            let expected = LENGTH_BASES.partition_point(|&start| start <= len) - 1;
            values.get(len as usize).copied() == Some(expected as u8)
        }))
    .then_some(())
}

fn offset_bucket(shape: &Shape<'_, '_>, symbol: Value, distance: Value, at: Site) -> Option<()> {
    let [base, slot] = binary(shape, symbol, Op::U64WrappingAdd, at)?;
    let [word, extra] = binary(shape, slot, Op::U64WrappingAdd, at)?;
    let &[byte] = scalar(shape, word, Op::U8ToU64, at)? else {
        return None;
    };
    let (table, index, _) = shape.guarded_integer(byte, at, Kind::U8)?;
    let [offset, group] = binary(shape, index, Op::U64ShrWrap, at)?;
    let [raw, one] = binary(shape, offset, Op::U64WrappingSub, at)?;
    let [shifted, by] = binary(shape, extra, Op::U64ShlWrap, at)?;
    let [mask, shift] = binary(shape, group, Op::U64ShrWrap, at)?;
    let [difference, bits] = binary(shape, mask, Op::U64BitAnd, at)?;
    let [bias, wide] = binary(shape, difference, Op::U64WrappingSub, at)?;
    let &[narrow] = scalar(shape, wide, Op::U32ToU64, at)? else {
        return None;
    };
    let &[masked] = scalar(shape, narrow, Op::U64ToU32, at)? else {
        return None;
    };
    let [source, width] = binary(shape, masked, Op::U64BitAnd, at)?;
    let values = byte_table(shape, table)?;
    (raw == distance
        && source == distance
        && shifted == group
        && [base, one, by, shift, bits, bias, width].map(|n| shape.u64(n))
            == [288, 1, 1, 29, u64::from(u32::MAX), 256, u64::from(u32::MAX)].map(Some)
        && (1u32..32768).all(|distance| {
            let offset = distance - 1;
            let high = offset.checked_ilog2().unwrap_or(0);
            let expected = if offset < 4 {
                offset
            } else {
                2 * high + ((offset >> (high - 1)) & 1)
            };
            let group = 256u32.wrapping_sub(distance) >> 29;
            let index = (offset >> group) as usize;
            values
                .get(index)
                .is_some_and(|&slot| u32::from(slot) + 2 * group == expected)
        }))
    .then_some(())
}

fn byte_table(shape: &Shape<'_, '_>, value: Value) -> Option<Vec<u8>> {
    let constant = shape
        .plan()
        .constants()
        .iter()
        .find(|c| c.value() == value)?;
    let ValueData::Matrix(matrix) = constant.constant().data() else {
        return None;
    };
    let values = matrix.elements();
    (0..values.len())
        .map(|i| match values.value_at(i)? {
            ValueData::U8(byte) => Some(byte),
            _ => None,
        })
        .collect()
}
