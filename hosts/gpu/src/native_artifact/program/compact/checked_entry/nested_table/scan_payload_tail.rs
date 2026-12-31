//! Consume the remaining one to three literals without touching the byte output.

use super::super::super::super::header_runs::tuple_source;
use super::{Action, Kind, Op, Shape, Site, SourceValue as Value, Tail, binary};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) iteration: u32,
    backedge: [Site; 2],
    seed_position: Value,
    seed_remaining: Value,
    input: Value,
    codewords: Value,
    pub(super) reads: [Site; 2],
    maximum_active: u64,
    pub(super) maximum_visits: u64,
    returned_frame: Value,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    [input, position, words, remaining]: [Value; 4],
    maximum_remaining: u64,
) -> Option<Proof> {
    shape.tail_geometry(id, tail)?;
    if !super::scan_payload::only_output(shape, id, None) {
        return None;
    }
    let init = tail.initialize();
    let latch = tail.latch();
    let finish = tail.finish();
    let &[
        bits_seed,
        count_seed,
        input_seed,
        position_seed,
        words_seed,
        remaining_seed,
    ] = shape.pack(tail.seed(), init)?
    else {
        return None;
    };
    if shape.u64(bits_seed) != Some(0)
        || shape.u64(count_seed) != Some(0)
        || [input_seed, position_seed, words_seed, remaining_seed]
            != [input, position, words, remaining]
    {
        return None;
    }
    let &[
        buffer,
        updated_count,
        live_input,
        advanced,
        live_words,
        decreased,
    ] = shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    let &[old_buffer, old_count, old_position] = shape.pack(tail.returned(), finish)? else {
        return None;
    };
    let [left, one] = binary(shape, decreased, Op::U64WrappingSub, latch)?;
    let [cursor, one_more] = binary(shape, advanced, Op::U64WrappingAdd, latch)?;
    if [
        old_buffer,
        old_count,
        live_input,
        old_position,
        live_words,
        left,
    ]
    .into_iter()
    .enumerate()
    .any(|(lane, value)| shape.lane(tail.carrier(), value) != Some(lane as u32))
        || cursor != old_position
        || [one, one_more].map(|v| shape.u64(v)) != [Some(1); 2]
    {
        return None;
    }
    let active = |site, test| {
        binary(shape, test, Op::U64Ne, site)
            .is_some_and(|[value, zero]| value == left && shape.u64(zero) == Some(0))
    };
    if !super::super::branches(shape, Some(id))
        .any(|(site, test, _, _)| active(site, test) && shape.true_edge_precedes(site, latch))
        || !super::super::branches(shape, Some(id)).any(|(site, test, _, _)| {
            active(site, test) && shape.branch_edge_precedes(site, false, finish)
        })
    {
        return None;
    }
    let [before, code_width] = binary(shape, updated_count, Op::U64WrappingAdd, latch)?;
    let [packed, sixteen] = binary(shape, code_width, Op::U64ShrWrap, latch)?;
    let [prior, shifted] = binary(shape, buffer, Op::U64BitOr, latch)?;
    let [masked, offset] = binary(shape, shifted, Op::U64ShlWrap, latch)?;
    let [word, word_mask] = binary(shape, masked, Op::U64BitAnd, latch)?;
    let [from_count, offset_mask] = binary(shape, offset, Op::U64BitAnd, latch)?;
    if [before, prior, word, from_count] != [old_count, old_buffer, packed, old_count]
        || [sixteen, word_mask, offset_mask].map(|v| shape.u64(v))
            != [Some(16), Some(65535), Some(255)]
    {
        return None;
    }
    let (at, &[word]) = shape.primitive(packed, Op::U32ToU64)? else {
        return None;
    };
    let select = |value, at| {
        super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
            active(site, test).then(|| {
                shape
                    .values_selected_by(value, test, at)
                    .map(|(_, arms)| (test, arms))
            })?
        })
    };
    let (code_test, [(selected, selected_at), (empty, _)]) = select(word, at)?;
    if !shape.is_zero_u32(empty) {
        return None;
    }
    let (codes, symbol, code_read) = shape.guarded_integer(selected, selected_at, Kind::U32)?;
    let index = tuple_source(shape, symbol, code_read);
    let (widen, &[byte]) = shape.primitive(index, Op::U8ToU64)? else {
        return None;
    };
    let (literal_test, [(selected_byte, byte_at), (zero_byte, _)]) = select(byte, widen)?;
    let (source, literal_position, input_read) =
        shape.guarded_integer(selected_byte, byte_at, Kind::U8)?;
    if tuple_source(shape, codes, code_read) != live_words
        || tuple_source(shape, source, input_read) != live_input
        || tuple_source(shape, literal_position, input_read) != old_position
        || literal_test != code_test
        || !shape.is_zero_u8(zero_byte)
        || [input_read, code_read].into_iter().any(|read| {
            !super::super::branches(shape, Some(id)).any(|(site, test, _, _)| {
                active(site, test) && shape.true_edge_precedes(site, read)
            })
        })
        || !shape.only_row_effects(
            id,
            &BTreeSet::from([input_read, code_read]),
            &BTreeSet::new(),
            None,
        )
        || !matches!(shape.action(tail.exit()), Action::Scalar(mech_engine::native_artifact::NativeMatchAction::Copy { source, output }) if (*source, *output) == (tail.returned(), tail.result()))
    {
        return None;
    }
    Some(Proof {
        iteration: id,
        backedge: [latch, tail.header()],
        seed_position: position,
        seed_remaining: remaining,
        input,
        codewords: words,
        reads: [input_read, code_read],
        maximum_active: maximum_remaining,
        maximum_visits: maximum_remaining.checked_add(1)?,
        returned_frame: tail.result(),
    })
}
