//! Extra source facts needed to reconstruct a sliding history from its
//! immutable loan. Ordinary serial admission does not require these facts.
//! Every key must come from the current input bytes. Both banks must record
//! their own previous head before inserting the current ordinal. An epoch
//! rebase must remove exactly one epoch from every head, saturating at zero.
use super::super::super::super::{
    reduced_literal_entry::{ActionProof, match_sampled_bounds::packed_lanes},
    scan_rebase,
};
use super::*;

#[derive(Serialize)]
pub(super) struct FillProof {
    pub(super) port: usize,
    pub(super) header: Site,
    rebase: Site,
    grouped: [Insertion; 4],
    single: Insertion,
}

impl FillProof {
    pub(super) fn same_keys(&self, other: &Self) -> bool {
        self.single.hash == other.single.hash
    }
}

#[derive(Serialize)]
pub(super) struct Insertion {
    hash: [u64; 4],
    head_reads: [Site; 2],
    head_writes: [Site; 2],
    link_writes: [Site; 2],
    key: Value,
}

fn operand(shape: &Shape<'_, '_>, result: Value, op: Op, right: u64, at: Site) -> Option<Value> {
    let [left, value] = binary(shape, result, op, at)?;
    (shape.u64(value) == Some(right)).then_some(left)
}

fn hashes(
    layout: HistoryLayout,
    shape: &Shape<'_, '_>,
    [long, short]: [Value; 2],
    at: Site,
) -> Option<(Value, [u64; 4])> {
    let [one, wide] = binary(shape, long, Op::U64WrappingAdd, at)?;
    let high = operand(shape, wide, Op::U64BitAnd, layout.bank as u64 - 1, at)?;
    let [product, shift] = binary(shape, high, Op::U64ShrWrap, at)?;
    // Only the low four input bytes are common to grouped and scalar lanes.
    let long_shift = shape.u64(shift)?;
    if long_shift.checked_add(u64::from(layout.bank.ilog2()))? > u32::BITS.into() {
        return None;
    }
    let [key, factor] = binary(shape, product, Op::U64WrappingMul, at)?;
    let long_factor = shape.u64(factor)?;

    let [bank, small] = binary(shape, short, Op::U64WrappingAdd, at)?;
    let [low, shift] = binary(shape, small, Op::U64ShrWrap, at)?;
    let bits = operand(
        shape,
        shift,
        Op::U64Sub,
        u64::from(layout.window.ilog2()),
        at,
    )?;
    let mixed = operand(shape, low, Op::U64BitAnd, u32::MAX.into(), at)?;
    let [extended, factor] = binary(shape, mixed, Op::U64WrappingMul, at)?;
    let short_factor = shape.u64(factor)?;
    let &[triple] = scalar(shape, extended, Op::U32ToU64, at)? else {
        return None;
    };
    let &[masked] = scalar(shape, triple, Op::U64ToU32, at)? else {
        return None;
    };
    let packed = operand(shape, masked, Op::U64BitAnd, u32::MAX.into(), at)?;
    // The grouped key and final scalar key share their low U32.
    // Keep the exact source mask in the cross-fill identity check.
    let [source, mask] = binary(shape, packed, Op::U64BitAnd, at)?;
    let mask = shape.u64(mask)?;
    (shape.u64(one) == Some(1)
        && shape.u64(bank) == Some(layout.bank as u64 + 1)
        && shape.u64(bits) == Some(32)
        && mask <= u64::from(u32::MAX)
        && source == key)
        .then_some((key, [long_factor, long_shift, short_factor, mask]))
}

// The enclosing update proof has already established the carried rows,
// long read, both writes, distance slots, ordinal and lane position.
pub(super) fn insertion(
    layout: HistoryLayout,
    shape: &Shape<'_, '_>,
    heads: Value,
    ordinal: Value,
    buckets: [Value; 2],
    short_gap: Value,
    long_read: Site,
    head_writes: [Site; 2],
    link_writes: [Site; 2],
) -> Option<Insertion> {
    let at = link_writes[1];
    let gap = updates::narrow(shape, short_gap, at)?;
    let [current, previous] = binary(shape, gap, Op::U64WrappingSub, at)?;
    let &[prior] = scalar(shape, previous, Op::U16ToU64, at)? else {
        return None;
    };
    let (read, pair) = operands_for(
        shape,
        prior,
        Primitive::MatrixScalarAccess,
        shape.site(previous)?,
    )?;
    let (key, hash) = hashes(layout, shape, buckets, head_writes[0])?;
    (current == ordinal
        && pair == [heads, buckets[1]]
        && shape.definition_precedes(read, head_writes[0]))
    .then_some(Insertion {
        hash,
        head_reads: [long_read, read],
        head_writes,
        link_writes,
        key,
    })
}

fn packed_input(
    shape: &Shape<'_, '_>,
    fill: &Fill,
    cursor: Value,
    word: Value,
    at: Site,
    width: u8,
) -> Option<()> {
    packed_lanes(shape, word, at, width, |wide, one| {
        let bad = (
            at,
            "expected an initialized byte at the current sliding offset",
        );
        let &[byte] = scalar(shape, wide, Op::U8ToU64, at).ok_or(bad)? else {
            return Err(bad);
        };
        let (read, [input, selector]) =
            operands_for(shape, byte, Primitive::MatrixScalarAccess, at).ok_or(bad)?;
        let Some(ActionProof::Read {
            row,
            result,
            selector: index,
            ..
        }) = fill.actions.get(&read)
        else {
            return Err(bad);
        };
        if row.row.value != input
            || result.value != byte
            || *index != selector
            || repeat_scan::offset(shape, selector, cursor, read) != Some(one)
        {
            return Err(bad);
        }
        Ok(())
    })
    .ok()
}

pub(super) fn certify(
    layout: HistoryLayout,
    shape: &Shape<'_, '_>,
    fill: &Fill,
    cursor: Value,
    heads: Value,
    rebased: (Value, Site),
    mut lanes: Vec<Insertion>,
    single: Insertion,
) -> Option<FillProof> {
    if fill.width != layout.tile as u64 || fill.reserve != 4 {
        return None;
    }
    // The update proof walks replacements from the last back to the first.
    lanes.reverse();
    let grouped: [Insertion; 4] = lanes.try_into().ok()?;
    // A worker may execute one fill on behalf of any other. The source
    // multipliers and shifts must agree across all lanes and across fills.
    if grouped.iter().any(|lane| lane.hash != single.hash) {
        return None;
    }
    let word = grouped[0].key;
    for (step, insertion) in grouped.iter().enumerate().skip(1) {
        if operand(
            shape,
            insertion.key,
            Op::U64ShrWrap,
            step as u64 * 8,
            insertion.head_reads[0],
        )? != word
        {
            return None;
        }
    }
    packed_input(shape, fill, cursor, word, grouped[0].head_reads[0], 0xff)?;
    let at = single.head_reads[0];
    let &[narrow] = scalar(shape, single.key, Op::U32ToU64, at)? else {
        return None;
    };
    let &[prefix] = scalar(shape, narrow, Op::U64ToU32, at)? else {
        return None;
    };
    packed_input(shape, fill, cursor, prefix, at, 0x0f)?;
    let (prior, rebase) =
        scan_rebase::halfword_epoch_map(shape, rebased.0, rebased.1, layout.window as u64)?;
    if prior != heads {
        return None;
    }
    Some(FillProof {
        port: fill.port,
        header: fill.scopes[1].header,
        rebase,
        grouped,
        single,
    })
}
