//! Bind the trimmed precode widths and both flushes to the item writer.
use super::super::super::{
    Action, Kind, Loop, Missing, Op, Primitive, Scalar, Tail, Value, huffman_codes,
    huffman_tree::{add_is, binary, scalar},
    latest_write::{Place, Resolver},
    phases,
    shapes::{Shape, Site},
};
use super::super::{FREQUENCIES, branches, effects, tuple_projection, tuple_source, writer};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super::super) struct Proof {
    pub(in super::super::super) header: Site,
    backedge: [Site; 2],
    trim: u32,
    alphabet: u32,
    pub(in super::super::super) item_writer: u32,
    permutation: Value,
    codewords: Value,
    explicit_widths: Value,
    explicit_width_bounds: [u64; 2],
    pub(in super::super::super) maximum_visits: u64,
    pub(in super::super::super) maximum_active_visits: u64,
    pub(in super::super::super) width_reads: [Site; 2],
    maximum_width_reads: u64,
    pub(in super::super::super) entry_prefix: Value,
    prefix_before_item_writer: Value,
    pub(in super::super::super) flush_appends: [Site; 2],
    maximum_added_bits: u64,
    maximum_pending_bits: u64,
    pub(in super::super::super) maximum_flush_bytes: [u64; 2],
    pub(in super::super::super) maximum_output_growth: u64,
}

pub(in super::super::super) fn derive(
    shape: &Shape<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    trims: &BTreeMap<u32, super::Proof>,
    items: &BTreeMap<u32, writer::Proof>,
) -> BTreeMap<u32, Proof> {
    if trims.is_empty() || items.is_empty() {
        return BTreeMap::new();
    }
    let resolver = Resolver::new(shape);
    items
        .iter()
        .filter_map(|(&item_id, item)| {
            let Loop::Tail(item_tail) = &shape.plan().iterations()[item_id as usize] else {
                return None;
            };
            let item_init = item_tail.initialize();
            let &[item_prefix, item_bits, item_count, _, _, item_codes, _, _] =
                shape.pack(item_tail.seed(), item_init)?
            else {
                return None;
            };
            let second_frame = state_frame(shape, [item_prefix, item_bits, item_count])?;
            let second = flush(shape, second_frame, item_init)?;
            let (length_result, 0, buffer_read) = tuple_projection(shape, second.word)? else {
                return None;
            };
            let (count_result, 1, count_read) = tuple_projection(shape, second.count)? else {
                return None;
            };
            let &(id, tail) = resolver.tails.get(&length_result.get())?;
            if length_result != count_result
                || tail.parent() != item_tail.parent()
                || !shape.definition_precedes(tail.exit(), buffer_read)
                || !shape.definition_precedes(tail.exit(), count_read)
                || !shape.definition_precedes(buffer_read, second.site)
            {
                return None;
            }
            let init = tail.initialize();
            let &[codes, permutation, widths, rank, bits, count] = shape.pack(tail.seed(), init)?
            else {
                return None;
            };
            if shape.u64(rank) != Some(1) {
                return None;
            }
            let first_frame = state_frame(shape, [second.prefix, bits, count])?;
            let first = flush(shape, first_frame, init)?;
            if shape.scope(first.site) != tail.parent() || shape.scope(second.site) != tail.parent()
            {
                return None;
            }
            let code = resolver.resolve(Place::value(codes, init));
            let width = resolver.resolve(Place::value(widths, init));
            let item_code = resolver.resolve(Place::value(item_codes, item_init));
            let &(alphabet, producer) = resolver.tails.get(&code.value.get())?;
            let phase = phases.get(&alphabet)?.as_ref().ok()?;
            if phase.body_visits != 3
                || code.fields.is_empty()
                || !code.same(&item_code)
                || width.value != code.value
                || [&code, &width]
                    .iter()
                    .any(|place| !shape.definition_precedes(producer.exit(), place.at))
            {
                return None;
            }
            let final_field = |place: Place| {
                writer::visit_source(
                    shape,
                    &resolver,
                    phase,
                    2,
                    place.copy_from(producer.returned(), producer.finish()),
                )
            };
            let code = final_field(code)?;
            let bound = final_field(width)?;
            let &(trim, trim_tail) = resolver.tails.get(&bound.value.get())?;
            let proof = trims.get(&trim)?;
            let trimmed_code = *shape
                .pack(trim_tail.seed(), trim_tail.initialize())?
                .first()?;
            let trimmed_code = shape.packed_source(trimmed_code, trim_tail.initialize());
            if trim_tail.parent() != Some(alphabet)
                || !phase.reaches(2, trim_tail.exit())
                || !shape.definition_precedes(trim_tail.exit(), bound.at)
                || !code.fields.is_empty()
                || code.value != trimmed_code
                || !bound.fields.is_empty()
                || permutation != proof.permutation
                || item.maximum_item_bits > 14
            {
                return None;
            }
            let [minimum, maximum] = proof.result_bounds;
            if minimum < 1 || maximum > FREQUENCIES {
                return None;
            }
            let width_reads = prove_body(shape, id, tail)?;
            let maximum_active_visits = maximum - 1;
            let maximum_added_bits = 3 * maximum_active_visits;
            // The first flush carries a count reduced modulo eight. The
            // length writer appends three bits per active visit to that count.
            let maximum_pending_bits = 7 + maximum_added_bits;
            let second_bytes = maximum_pending_bits / 8;
            let first_bytes = 8; // The checked append rejects a wider write.
            let maximum_output_growth =
                first_bytes + second_bytes + item.maximum_total_append_bytes;
            Some((
                id,
                Proof {
                    header: tail.header(),
                    backedge: [tail.latch(), tail.header()],
                    trim,
                    alphabet,
                    item_writer: item_id,
                    permutation,
                    codewords: codes,
                    explicit_widths: widths,
                    explicit_width_bounds: proof.result_bounds,
                    maximum_visits: maximum,
                    maximum_active_visits,
                    width_reads,
                    maximum_width_reads: 2 * maximum_active_visits,
                    entry_prefix: first.prefix,
                    prefix_before_item_writer: item_prefix,
                    flush_appends: [first.site, second.site],
                    maximum_added_bits,
                    maximum_pending_bits,
                    maximum_flush_bytes: [first_bytes, second_bytes],
                    maximum_output_growth,
                },
            ))
        })
        .collect()
}

pub(in super::super::super) fn state_frame(
    shape: &Shape<'_, '_>,
    [row, bits, count]: [Value; 3],
) -> Option<Value> {
    let (frame, 0) = shape.frame_projection(row)? else {
        return None;
    };
    (shape.frame_projection(bits) == Some((frame, 1))
        && shape.frame_projection(count) == Some((frame, 2)))
    .then_some(frame)
}

pub(in super::super::super) struct Flush {
    pub(in super::super::super) site: Site,
    pub(in super::super::super) prefix: Value,
    pub(in super::super::super) word: Value,
    pub(in super::super::super) count: Value,
}

pub(in super::super::super) fn flush(
    shape: &Shape<'_, '_>,
    frame: Value,
    used: Site,
) -> Option<Flush> {
    let &[updated, bits, count] = shape.pack(frame, used)? else {
        return None;
    };
    let site = shape.site(updated)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    let &[prefix, word, width] = operands.as_ref() else {
        return None;
    };
    let &[narrow] = scalar(shape, width, Op::U64ToU8, site)? else {
        return None;
    };
    let [quotient, byte_mask] = binary(shape, narrow, Op::U64BitAnd, site)?;
    let [source_count, three] = binary(shape, quotient, Op::U64ShrWrap, site)?;
    let [from_word, shift] = binary(shape, bits, Op::U64ShrWrap, used)?;
    let [whole_bits, shift_mask] = binary(shape, shift, Op::U64BitAnd, used)?;
    let [shift_count, amount] = binary(shape, whole_bits, Op::U64ShlWrap, used)?;
    let [remaining_count, count_mask] = binary(shape, count, Op::U64BitAnd, used)?;
    if template.primitive() != Primitive::SequenceAppendLeBytes
        || *output != updated
        || !shape.definition_precedes(site, shape.site(frame)?)
        || from_word != word
        || shift_count != quotient
        || source_count != remaining_count
        || [byte_mask, shift_mask, three, amount, count_mask].map(|v| shape.u64(v))
            != [Some(255), Some(255), Some(3), Some(3), Some(7)]
    {
        return None;
    }
    Some(Flush {
        site,
        prefix,
        word,
        count: source_count,
    })
}

pub(in super::super::super) fn prove_body(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<[Site; 2]> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let finish = tail.finish();
    let carrier = tail.carrier();
    let (rank, bound) = shape.rank_guard(id, tail)?;
    let &[codes, permutation, number, next, buffer, count] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let &[old_buffer, old_count] = shape.pack(tail.returned(), finish)? else {
        return None;
    };
    let opened = [codes, permutation, number, rank, old_buffer, old_count];
    if bound != number
        || !add_is(shape, next, rank, 1, latch)
        || !add_is(shape, count, old_count, 3, latch)
        || opened
            .into_iter()
            .enumerate()
            .any(|(lane, value)| shape.lane(carrier, value) != Some(lane as u32))
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if (*source,*output)==(tail.returned(),tail.result()))
    {
        return None;
    }
    let predicate = branches(shape, id).find_map(|(site, predicate)| {
        (binary(shape, predicate, Op::U64Lt, site) == Some([rank, bound])
            && shape.true_edge_precedes(site, latch))
        .then_some(predicate)
    })?;
    if !branches(shape, id)
        .any(|(site, test)| test == predicate && shape.branch_edge_precedes(site, false, finish))
    {
        return None;
    }
    let [previous, shifted] = binary(shape, buffer, Op::U64BitOr, latch)?;
    let [width, offset] = binary(shape, shifted, Op::U64ShlWrap, latch)?;
    let [from_count, mask] = binary(shape, offset, Op::U64BitAnd, latch)?;
    let (_, [(value, use_site), (absent, _)]) =
        shape.values_selected_by(width, predicate, shape.site(shifted)?)?;
    let (words, symbol, word_read) = huffman_codes::shifted_u32_read(shape, value, 16, use_site)?;
    let (widen, &[symbol]) = shape.primitive(symbol, Op::U8ToU64)? else {
        return None;
    };
    let word_guard = |at| {
        branches(shape, id)
            .any(|(site, test)| test == predicate && shape.true_edge_precedes(site, at))
    };
    let (_, [(entry, entry_use), (outside, _)]) =
        shape.values_selected_by(symbol, predicate, widen)?;
    let (order, at, perm_read) = shape.guarded_integer(entry, entry_use, Kind::U8)?;
    if previous != old_buffer
        || from_count != old_count
        || shape.u64(mask) != Some(255)
        || shape.u64(absent) != Some(0)
        || !shape.is_zero_u8(outside)
        || tuple_source(shape, words, word_read) != codes
        || tuple_source(shape, order, perm_read) != permutation
        || tuple_source(shape, at, perm_read) != rank
        || !word_guard(word_read)
        || !word_guard(perm_read)
        || !effects(shape, id, &[perm_read, word_read], &[], None, None)
    {
        return None;
    }
    Some([perm_read, word_read])
}
