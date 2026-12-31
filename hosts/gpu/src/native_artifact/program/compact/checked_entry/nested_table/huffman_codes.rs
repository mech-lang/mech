//! Start canonical Huffman codes from the bounded histogram.
use super::{
    Action, CompactPortKind, Kind, Loop, Missing, Op, Primitive, Tail, Value, huffman_lengths,
    huffman_tree::{add_is, binary, replacement, scalar},
    huffman_widths,
    latest_write::{Place, Resolver},
    phases,
    shapes::{Initializer, Shape, Site},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) count_walk: u32,
    pub(super) visits: Vec<u64>,
    pub(super) initializer: Initializer,
    pub(super) write: Site,
    selector_bounds: [u64; 2],
    pub(super) reads: [Site; 2],
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    counts: &BTreeMap<u32, huffman_lengths::Proof>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
) -> BTreeMap<u32, Proof> {
    if counts.is_empty() {
        return BTreeMap::new();
    }
    let resolve = Resolver::new(shape);
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            phases.get(&tail.parent()?)?.as_ref().ok()?;
            let id = id as u32;
            prove(shape, &resolve, id, tail, counts).map(|proof| (id, proof))
        })
        .collect()
}

pub(super) fn prove(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
    counts: &BTreeMap<u32, huffman_lengths::Proof>,
) -> Option<Proof> {
    let init = tail.initialize();
    let &[lengths, zero, cap, two] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    let from = resolve.resolve(Place::value(lengths, init));
    let &(count_walk, counter) = resolve.tails.get(&from.value.get())?;
    let count = counts.get(&count_walk)?;
    if from.fields != [1]
        || counter.parent() != tail.parent()
        || !shape.definition_precedes(counter.exit(), from.at)
        || shape.pack(counter.seed(), counter.initialize())?.get(3) != Some(&cap)
        || shape.u64(two) != Some(2)
    {
        return None;
    }
    let maximum = count.depth_limits.iter().copied().max()?;
    let (zero, before) = shape.row_source(zero, tail)?;
    let builder = shape
        .plan()
        .collections()
        .iter()
        .position(|builder| builder.output() == zero)?;
    // The selected range must be the initialized row inspected by the
    // proof, including its filter. Its actual extent may exceed maximum.
    let collection = &shape.plan().collections()[builder];
    let &[cursor] = collection.generators() else {
        return None;
    };
    let Loop::Collection(cursor) = &shape.plan().iterations()[cursor as usize] else {
        return None;
    };
    let mech_engine::native_artifact::NativeCollectionSource::U64Range(range) = cursor.source()
    else {
        return None;
    };
    let last = shape.u64(range.operands()[1])?;
    if last < maximum + 1 {
        return None;
    }
    let mut initializer = shape.zero_row(
        builder,
        CompactPortKind::U32Row,
        tail.parent(),
        before,
        last,
    )?;
    initializer.open_row = (before != init).then_some(before);
    if initializer.yields <= maximum {
        return None;
    }

    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let &[lengths, updated, limit, advanced] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let (write, row, shifted, selector) = replacement(shape, updated, latch)?;
    let (guard, test, width) = branches(shape, id).find_map(|(site, test)| {
        let [width, bound] = binary(shape, test, Op::U64Le, site)?;
        (bound == limit
            && shape.lane(tail.carrier(), width) == Some(3)
            && shape.true_edge_precedes(site, write)
            && shape.true_edge_precedes(site, latch))
        .then_some((site, test, width))
    })?;
    if shape.lane(tail.carrier(), lengths) != Some(0)
        || shape.lane(tail.carrier(), row) != Some(1)
        || shape.lane(tail.carrier(), limit) != Some(2)
        || shape.packed_source(tail.returned(), tail.finish()) != row
        || !add_is(shape, advanced, width, 1, latch)
        || !add_is(shape, selector, width, 1, write)
        || !branches(shape, id).any(|(site, predicate)| {
            predicate == test && shape.branch_edge_precedes(site, false, tail.finish())
        })
    {
        return None;
    }
    let [widened, one] = binary(shape, shifted, Op::U64ShlWrap, write)?;
    let &[sum] = scalar(shape, widened, Op::U32ToU64, write)? else {
        return None;
    };
    let [add, mask] = packed(shape, sum, write)?;
    if shape.u64(one) != Some(1) || shape.u64(mask) != Some(u64::from(u32::MAX)) {
        return None;
    }
    let [previous, quantity] = binary(shape, add, Op::U64WrappingAdd, write)?;
    let (previous_at, &[previous]) = shape.primitive(previous, Op::U32ToU64)? else {
        return None;
    };
    let (quantity_at, &[quantity]) = shape.primitive(quantity, Op::U32ToU64)? else {
        return None;
    };
    let [quantity, mask] = packed(shape, quantity, quantity_at)?;
    let (code_row, code_rank, code_read) = shape.guarded_u32(previous, previous_at)?;
    let (count_row, count_rank, count_read) =
        shape.guarded_integer(quantity, quantity_at, Kind::U64)?;
    let is_previous = |value, at| {
        binary(shape, value, Op::U64Sub, at)
            .is_some_and(|[current, one]| current == width && shape.u64(one) == Some(1))
    };
    if shape.u64(mask) != Some(u64::from(u32::MAX))
        || code_row != row
        || count_row != lengths
        || !is_previous(code_rank, code_read)
        || !is_previous(count_rank, count_read)
        || !shape.only_row_effects(
            id,
            &BTreeSet::from([code_read, count_read]),
            &BTreeSet::from([write]),
            Some(guard),
        )
    {
        return None;
    }
    Some(Proof {
        header: tail.header(),
        backedge: [latch, tail.header()],
        count_walk,
        visits: count.depth_limits.clone(),
        initializer,
        write,
        selector_bounds: [3, maximum + 1],
        reads: [code_read, count_read],
    })
}

fn packed(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<[Value; 2]> {
    let &[masked] = scalar(shape, value, Op::U64ToU32, at)? else {
        return None;
    };
    binary(shape, masked, Op::U64BitAnd, at)
}

fn branches<'a>(shape: &'a Shape<'_, '_>, id: u32) -> impl Iterator<Item = (Site, Value)> + 'a {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(move |(site, block)| {
            if block.iteration() != Some(id) {
                return None;
            }
            let site = site as Site;
            let (test, _, _) = shape.branch(site)?;
            Some((site, test))
        })
}

#[derive(Serialize)]
pub(super) struct Canonical {
    pub(super) header: Site,
    backedge: [Site; 2],
    code_start: u32,
    pub(super) width_source: u32,
    pub(super) visits: Vec<u64>,
    pub(super) writes: [(Site, u64); 2],
    pub(super) reads: Vec<Site>,
    pub(super) maximum_width: u64,
    #[serde(skip)]
    pub(super) final_phase_width: u64,
    #[serde(skip)]
    pub(super) first_phase_width: u64,
}

pub(super) fn canonical(
    shape: &Shape<'_, '_>,
    counts: &BTreeMap<u32, huffman_lengths::Proof>,
    starting_codes: &BTreeMap<u32, Proof>,
    widths: &BTreeMap<u32, huffman_widths::Proof>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
) -> BTreeMap<u32, Canonical> {
    if starting_codes.is_empty() || widths.is_empty() {
        return BTreeMap::new();
    }
    let resolve = Resolver::new(shape);
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            let phase = phases.get(&tail.parent()?)?.as_ref().ok()?;
            let id = id as u32;
            let init = tail.initialize();
            let &[entries, codes, _, n, rank] = shape.pack(tail.seed(), init)? else {
                return None;
            };
            let entries = resolve.resolve(Place::value(entries, init));
            let codes = resolve.resolve(Place::value(codes, init));
            let &(width_source, supplied_widths) = resolve.tails.get(&entries.value.get())?;
            let &(code_start, supplied_codes) = resolve.tails.get(&codes.value.get())?;
            let (widths, codes_proof) =
                (widths.get(&width_source)?, starting_codes.get(&code_start)?);
            let histogram = counts.get(&widths.count_walk)?;
            let sizes = phase.constants(shape, n, init)?;
            if !entries.fields.is_empty()
                || !codes.fields.is_empty()
                || widths.count_walk != codes_proof.count_walk
                || sizes != histogram.maximum_slots
                || supplied_widths.parent() != tail.parent()
                || supplied_codes.parent() != tail.parent()
                || !shape.definition_precedes(supplied_widths.exit(), entries.at)
                || !shape.definition_precedes(supplied_codes.exit(), codes.at)
                || shape.u64(rank) != Some(0)
            {
                return None;
            }
            let (entry_write, code_write, reads) = canonical_body(shape, id, tail)?;
            let maximum_width = histogram.depth_limits.iter().copied().max()?;
            let work = Canonical {
                header: tail.header(),
                backedge: [tail.latch(), tail.header()],
                code_start,
                width_source,
                visits: sizes.iter().map(|size| size + 1).collect(),
                writes: [
                    (entry_write, *sizes.iter().max()? * 4),
                    (
                        code_write,
                        codes_proof.initializer.maximum_copy_bytes_per_push,
                    ),
                ],
                reads,
                maximum_width,
                final_phase_width: *histogram.depth_limits.last()?,
                first_phase_width: *histogram.depth_limits.first()?,
            };
            Some((id, work))
        })
        .collect()
}

fn canonical_body(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<(Site, Site, Vec<Site>)> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let (symbol, length) = shape.rank_guard(id, tail)?;
    let &[next_entries, next_codes, reverse, n, next_symbol] = shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    let (frame, 0) = shape.frame_projection(next_entries)? else {
        return None;
    };
    if shape.frame_projection(next_codes) != Some((frame, 1))
        || shape.lane(tail.carrier(), reverse) != Some(2)
        || shape.lane(tail.carrier(), n) != Some(3)
        || n != length
        || shape.lane(tail.carrier(), symbol) != Some(4)
        || !add_is(shape, next_symbol, symbol, 1, latch)
        || shape.packed_source(tail.returned(), tail.finish()) != next_entries
    {
        return None;
    }
    let more = branches(shape, id).find_map(|(site, predicate)| {
        (binary(shape, predicate, Op::U64Lt, site) == Some([symbol, n])
            && shape.true_edge_precedes(site, latch))
        .then_some(predicate)
    })?;
    if !branches(shape, id).any(|(site, predicate)| {
        predicate == more && shape.branch_edge_precedes(site, false, tail.finish())
    }) {
        return None;
    }

    let (zero_test, zero_guard, [(idle, idle_at), (changed, changed_at)]) = branches(shape, id)
        .find_map(|(site, predicate)| {
            let [_, zero] = binary(shape, predicate, Op::U64Eq, site)?;
            if shape.u64(zero) != Some(0) {
                return None;
            }
            let (guard, choices) =
                shape.values_selected_by(frame, predicate, shape.site(next_entries)?)?;
            Some((predicate, guard, choices))
        })?;
    let &[entries, codes] = shape.pack(idle, idle_at)? else {
        return None;
    };
    let &[updated_entries, updated_codes] = shape.pack(changed, changed_at)? else {
        return None;
    };
    let (entry_write, row, word, selector) = row_write(shape, updated_entries, changed_at)?;
    let word = shape.packed_source(word, entry_write);
    let updated_codes = shape.packed_source(updated_codes, changed_at);
    let (code_write, code_row, incremented, code_selector) =
        row_write(shape, updated_codes, changed_at)?;
    let [width, zero] = binary(shape, zero_test, Op::U64Eq, idle_at)?;
    let (active, [(width_bits, width_at), (empty, _)]) =
        shape.values_selected_by(width, more, shape.site(zero_test)?)?;
    let (width_source, width_index, width_read) =
        shifted_u32_read(shape, width_bits, 16, width_at)?;
    let [code, one] = binary(shape, incremented, Op::U32Add, code_write)?;
    let (from_codes, code_index, code_read) = shape.guarded_u32(code, code_write)?;
    if shape.u64(zero) != Some(0)
        || shape.u64(empty) != Some(0)
        || shape.lane(tail.carrier(), entries) != Some(0)
        || shape.lane(tail.carrier(), codes) != Some(1)
        || width_source != entries
        || width_index != symbol
        || code_row != codes
        || from_codes != codes
        || code_index != width
        || !shape.is_one_u32(one)
        || row != entries
        || !add_is(shape, selector, symbol, 1, entry_write)
        || !add_is(shape, code_selector, width, 1, code_write)
        || !shape.true_edge_precedes(active, width_read)
        || !shape.branch_edge_precedes(zero_guard, false, entry_write)
    {
        return None;
    }

    let [encoding, mask] = packed(shape, word, entry_write)?;
    let [reversed_code, encoded_width] = binary(shape, encoding, Op::U64BitOr, entry_write)?;
    let [same_width, sixteen] = binary(shape, encoded_width, Op::U64ShlWrap, entry_write)?;
    if shape.u64(mask) != Some(u64::from(u32::MAX))
        || same_width != width
        || shape.u64(sixteen) != Some(16)
    {
        return None;
    }
    let mut reads = vec![width_read, code_read];
    if let Some(reverse_reads) =
        table_reversal(shape, reversed_code, code, width, reverse, entry_write)
    {
        reads.extend(reverse_reads);
    } else {
        scalar_reversal(shape, reversed_code, code, width, entry_write)?;
    }
    if !reads
        .iter()
        .skip(1)
        .copied()
        .chain([code_write])
        .all(|site| shape.branch_edge_precedes(zero_guard, false, site))
        || !shape.only_row_effects(
            id,
            &reads.iter().copied().collect(),
            &BTreeSet::from([entry_write, code_write]),
            None,
        )
    {
        return None;
    }

    // Only the current symbol is overwritten. Higher symbols thus
    // retain the widths placed by the histogram walk. Every nonzero width
    // belongs to that walk's domain. Code counter and bit reversal use
    // the same width and the same preincrement code.
    Some((entry_write, code_write, reads))
}

fn table_reversal(
    shape: &Shape<'_, '_>,
    value: Value,
    code: Value,
    width: Value,
    table: Value,
    at: Site,
) -> Option<[Site; 2]> {
    let &[reversed] = scalar(shape, value, Op::U32ToU64, at)? else {
        return None;
    };
    let [reversed, mask] = packed(shape, reversed, at)?;
    let [both, adjust] = binary(shape, reversed, Op::U64ShrWrap, at)?;
    let [size, adjust_width] = binary(shape, adjust, Op::U64Sub, at)?;
    let [low, high] = binary(shape, both, Op::U64BitOr, at)?;
    let [low, eight] = binary(shape, low, Op::U64ShlWrap, at)?;
    let (low_row, low_index, low_read) = reverse_read(shape, low, at)?;
    let (high_row, high_index, high_read) = reverse_read(shape, high, at)?;
    let [low_code, byte_mask] = binary(shape, low_index, Op::U64BitAnd, low_read)?;
    let [high_code, shift] = binary(shape, high_index, Op::U64ShrWrap, high_read)?;
    (shape.u64(mask) == Some(u64::from(u32::MAX))
        && adjust_width == width
        && shape.u64(size) == Some(16)
        && shape.u64(eight) == Some(8)
        && shape.u64(shift) == Some(8)
        && shape.u64(byte_mask) == Some(255)
        && low_row == table
        && high_row == table
        && scalar(shape, low_code, Op::U32ToU64, low_read) == Some(&[code])
        && scalar(shape, high_code, Op::U32ToU64, high_read) == Some(&[code]))
        .then_some([low_read, high_read])
}

// The scalar form swaps adjacent groups of bits at each power of two.
// Match the complete network against the same preincrement code and width.
fn scalar_reversal(
    shape: &Shape<'_, '_>,
    value: Value,
    code: Value,
    width: Value,
    at: Site,
) -> Option<()> {
    let [mut reversed, adjust] = binary(shape, value, Op::U64ShrWrap, at)?;
    let [size, adjust_width] = binary(shape, adjust, Op::U64WrappingSub, at)?;
    if shape.u64(size) != Some(64) || adjust_width != width {
        return None;
    }
    for (count, mask) in [
        (32, 0x0000_0000_ffff_ffff),
        (16, 0x0000_ffff_0000_ffff),
        (8, 0x00ff_00ff_00ff_00ff),
        (4, 0x0f0f_0f0f_0f0f_0f0f),
        (2, 0x3333_3333_3333_3333),
        (1, 0x5555_5555_5555_5555),
    ] {
        let [lo, hi] = binary(shape, reversed, Op::U64BitOr, at)?;
        let [lo, shift_left] = binary(shape, lo, Op::U64ShlWrap, at)?;
        let [lo, left_mask] = binary(shape, lo, Op::U64BitAnd, at)?;
        let [hi, right_mask] = binary(shape, hi, Op::U64BitAnd, at)?;
        let [hi, shift_right] = binary(shape, hi, Op::U64ShrWrap, at)?;
        if lo != hi
            || shape.u64(shift_left) != Some(count)
            || shape.u64(shift_right) != Some(count)
            || shape.u64(left_mask) != Some(mask)
            || shape.u64(right_mask) != Some(mask)
        {
            return None;
        }
        reversed = lo;
    }
    (scalar(shape, reversed, Op::U32ToU64, at) == Some(&[code])).then_some(())
}

fn row_write(
    shape: &Shape<'_, '_>,
    updated: Value,
    at: Site,
) -> Option<(Site, Value, Value, Value)> {
    let write = shape.site(updated)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(write)
    else {
        return None;
    };
    let &[row, value, position] = operands.as_ref() else {
        return None;
    };
    (template.primitive() == Primitive::MatrixIndexedReplace
        && *output == updated
        && shape.definition_precedes(write, at))
    .then_some((write, row, value, position))
}

pub(super) fn shifted_u32_read(
    shape: &Shape<'_, '_>,
    value: Value,
    bits: u64,
    at: Site,
) -> Option<(Value, Value, Site)> {
    let [value, amount] = binary(shape, value, Op::U64ShrWrap, at)?;
    let (widen, &[word]) = shape.primitive(value, Op::U32ToU64)? else {
        return None;
    };
    (shape.u64(amount) == Some(bits)).then_some(())?;
    shape.guarded_u32(word, widen)
}

fn reverse_read(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, Value, Site)> {
    let (widen, &[byte]) = shape.primitive(value, Op::U8ToU64)? else {
        return None;
    };
    shape.definition_precedes(widen, at).then_some(())?;
    shape.guarded_integer(byte, widen, Kind::U8)
}

#[derive(Serialize)]
pub(super) struct Trim {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) visits: u64,
    pub(super) result_bounds: [u64; 2],
    pub(super) read: Site,
}

pub(super) fn trim_suffixes(
    shape: &Shape<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
) -> BTreeMap<u32, Trim> {
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            phases.get(&tail.parent()?)?.as_ref().ok()?;
            let id = id as u32;
            trim_suffix(shape, id, tail).map(|proof| (id, proof))
        })
        .collect()
}

pub(super) fn trim_suffix(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<Trim> {
    let init = tail.initialize();
    let &[_, seed, floor] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    let (seed, floor) = (shape.u64(seed)?, shape.u64(floor)?);
    let visits = seed.checked_sub(floor)?.checked_add(1)?;
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let &[row, previous, limit] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [rank, one] = binary(shape, previous, Op::U64Sub, latch)?;
    if shape.lane(tail.carrier(), row) != Some(0)
        || shape.lane(tail.carrier(), rank) != Some(1)
        || shape.lane(tail.carrier(), limit) != Some(2)
        || shape.u64(one) != Some(1)
        || shape.packed_source(tail.returned(), tail.finish()) != rank
    {
        return None;
    }
    let (more, zero, test) = branches(shape, id).find_map(|(site, test)| {
        let [more, zero] = binary(shape, test, Op::BoolAnd, site)?;
        (scalar(shape, more, Op::U64Gt, site) == Some(&[rank, limit])
            && shape.true_edge_precedes(site, latch))
        .then_some((more, zero, test))
    })?;
    if !branches(shape, id)
        .any(|(site, same)| same == test && shape.branch_edge_precedes(site, false, tail.finish()))
    {
        return None;
    }
    let zero_at = shape.site(zero)?;
    let (_, &[last, zero]) = shape.primitive(zero, Op::U64Eq)? else {
        return None;
    };
    if shape.u64(zero) != Some(0) {
        return None;
    }
    let (read_guard, [(last, at), (fallback, _)]) =
        shape.values_selected_by(last, more, zero_at)?;
    let (from, index, read) = shifted_u32_read(shape, last, 16, at)?;
    if shape.u64(fallback) != Some(1)
        || from != row
        || !binary(shape, index, Op::U64Sub, read)
            .is_some_and(|[r, one]| r == rank && shape.u64(one) == Some(1))
        || !shape.only_row_effects(
            id,
            &BTreeSet::from([read]),
            &BTreeSet::new(),
            Some(read_guard),
        )
    {
        return None;
    }
    Some(Trim {
        header: tail.header(),
        backedge: [latch, tail.header()],
        visits,
        result_bounds: [floor, seed],
        read,
    })
}
