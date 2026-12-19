//! Code assignment walks the active symbols in ordinal order. Each
//! lookup uses the slot already assigned by the width walk. The high
//! half of a written entry retains that width.
use super::super::{
    header_runs::tuple_projection, huffman_codes, latest_write::Resolver,
    stored_writer::operands_for,
};
use super::{
    Alphabets, Op, Primitive, Shape, Site, Tail, add_is, binary, edge, replacement, scalar,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Assignment {
    pub(super) symbols: u64,
    pub(super) entry_limit: u64,
    pub(super) counter_limit: u64,
    pub(super) word_write: Site,
    pub(super) counter_write: Site,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    alphabets: &Alphabets,
    id: u32,
    tail: &Tail,
) -> Option<Assignment> {
    let init = tail.initialize();
    let latch = tail.latch();
    let &[entries, next_code, input, used, zero, base, _, _] = shape.pack(tail.seed(), init)?
    else {
        return None;
    };
    let &(width_id, widths) = resolver.tails.get(&entries.get())?;
    let &(start_id, starts) = resolver.tails.get(&next_code.get())?;
    let placement = alphabets.tables.widths.get(&width_id)?;
    let first = alphabets.tables.starts.get(&start_id)?;
    let depths = alphabets.tables.lengths.get(&first.count_walk)?;
    let tree = alphabets.tables.trees.get(&depths.tree)?.as_ref().ok()?;
    let gather = alphabets.gathers.get(&tree.gather)?;
    let (active, 0, read_at) = tuple_projection(shape, input)? else {
        return None;
    };
    let (_, source) = resolver.tails.get(&active.get())?;
    let &[depth] = depths.depth_limits.as_slice() else {
        return None;
    };
    if shape.u64(zero)? != 0
        || placement.count_walk != first.count_walk
        || shape.pack(widths.seed(), widths.initialize())?.get(5) != Some(&base)
        || tree.used != used
        || gather.active != active
        || depth > 16
        || !shape.definition_precedes(source.exit(), read_at)
        || !shape.definition_precedes(read_at, init)
        || ![widths, starts]
            .into_iter()
            .all(|t| t.parent() == tail.parent() && shape.definition_precedes(t.exit(), init))
    {
        return None;
    }
    shape.tail_geometry(id, tail)?;
    let &[updated, counters, keys, count, after, offset, _, _] = shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    let [rank, unit] = binary(shape, after, Op::U64Add, latch)?;
    if [keys, count, rank, offset]
        .into_iter()
        .enumerate()
        .any(|(i, value)| shape.lane(tail.carrier(), value) != Some((i + 2) as u32))
        || shape.u64(unit)? != 1
        || shape.pack(tail.returned(), tail.finish())?.first() != Some(&updated)
    {
        return None;
    }
    let (pair, 0, at) = tuple_projection(shape, updated)? else {
        return None;
    };
    let (other, 1, _) = tuple_projection(shape, counters)? else {
        return None;
    };
    let (branch, nonzero, [(written, selected), (idle, skipped)]) =
        shape.conditional_copies(pair, at)?;
    let [width, empty] = binary(shape, nonzero, Op::U64Ne, branch)?;
    let (_, more, [(prefix, width_at), (terminal, _)]) =
        shape.conditional_copies(width, shape.site(nonzero)?)?;
    let (row, slot, _) = huffman_codes::shifted_u32_read(shape, prefix, 16, width_at)?;
    let [from, symbol] = binary(shape, slot, Op::U64WrappingAdd, width_at)?;
    let [wide, mask] = binary(shape, symbol, Op::U64BitAnd, width_at)?;
    let &[key] = scalar(shape, wide, Op::U32ToU64, width_at)? else {
        return None;
    };
    let (_, [(present, key_at), (absent, _)]) =
        shape.values_selected_by(key, more, shape.site(wide)?)?;
    let (loaded, position, _) = shape.guarded_u32(present, key_at)?;
    let &[old, codes] = shape.pack(idle, skipped)? else {
        return None;
    };
    if pair != other
        || shape.u64(empty)? != 0
        || shape.u64(terminal)? != 0
        || binary(shape, more, Op::U64Lt, branch)? != [rank, count]
        || !edge(shape, id, more, true, latch)
        || !edge(shape, id, more, false, tail.finish())
        || !shape.is_zero_u32(absent)
        || shape.u64(mask)? != 1023
        || loaded != keys
        || position != rank
        || from != offset
        || row != old
        || shape.lane(tail.carrier(), old)? != 0
        || shape.lane(tail.carrier(), codes)? != 1
    {
        return None;
    }
    let &[new, advanced] = shape.pack(written, selected)? else {
        return None;
    };
    let (word_write, before, packed, selector) = replacement(shape, new, selected)?;
    let (counter_write, [old_codes, _, index]) =
        operands_for(shape, advanced, Primitive::MatrixIndexedReplace, selected)?;
    let [low, high] = binary(shape, packed, Op::U64BitOr, word_write)?;
    let [_, shift] = binary(shape, low, Op::U64ShrWrap, word_write)?;
    let [bits, amount] = binary(shape, shift, Op::U64Sub, word_write)?;
    let [high_width, at_bit] = binary(shape, high, Op::U64ShlWrap, word_write)?;
    if before != row
        || old_codes != codes
        || !add_is(shape, selector, slot, 1, word_write)
        || !add_is(shape, index, width, 1, counter_write)
        || !shape.true_edge_precedes(branch, word_write)
        || !shape.true_edge_precedes(branch, counter_write)
        || shape.u64(bits)? != 64
        || amount != width
        || high_width != width
        || shape.u64(at_bit)? != 16
    {
        return None;
    }
    Some(Assignment {
        symbols: gather.symbols,
        entry_limit: shape.u64(base)?.checked_add(gather.symbols)?,
        counter_limit: depth + 1,
        word_write,
        counter_write,
    })
}
