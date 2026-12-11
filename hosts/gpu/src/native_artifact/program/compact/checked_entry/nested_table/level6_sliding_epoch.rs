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

#[derive(Serialize)]
pub(super) struct Insertion {
    head_reads: [Site; 2],
    head_writes: [Site; 2],
    link_writes: [Site; 2],
    key: Value,
}

fn operand(shape: &Shape<'_, '_>, result: Value, op: Op, right: u64, at: Site) -> Option<Value> {
    let [left, value] = binary(shape, result, op, at)?;
    (shape.u64(value) == Some(right)).then_some(left)
}

fn hashes(shape: &Shape<'_, '_>, [long, short]: [Value; 2], at: Site) -> Option<Value> {
    let [one, wide] = binary(shape, long, Op::U64WrappingAdd, at)?;
    let high = operand(shape, wide, Op::U64BitAnd, 65535, at)?;
    let product = operand(shape, high, Op::U64ShrWrap, 16, at)?;
    let key = operand(shape, product, Op::U64WrappingMul, 506832829, at)?;

    let [bank, small] = binary(shape, short, Op::U64WrappingAdd, at)?;
    let [low, shift] = binary(shape, small, Op::U64ShrWrap, at)?;
    let bits = operand(shape, shift, Op::U64Sub, 15, at)?;
    let mixed = operand(shape, low, Op::U64BitAnd, u32::MAX.into(), at)?;
    let extended = operand(shape, mixed, Op::U64WrappingMul, 506832829, at)?;
    let &[triple] = scalar(shape, extended, Op::U32ToU64, at)? else {
        return None;
    };
    let &[masked] = scalar(shape, triple, Op::U64ToU32, at)? else {
        return None;
    };
    let packed = operand(shape, masked, Op::U64BitAnd, u32::MAX.into(), at)?;
    (shape.u64(one) == Some(1)
        && shape.u64(bank) == Some(65537)
        && shape.u64(bits) == Some(32)
        && operand(shape, packed, Op::U64BitAnd, 0xffffff, at)? == key)
        .then_some(key)
}

// The enclosing update proof has already established the carried rows,
// long read, both writes, distance slots, ordinal and lane position.
pub(super) fn insertion(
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
    let key = hashes(shape, buckets, head_writes[0])?;
    (current == ordinal
        && pair == [heads, buckets[1]]
        && shape.definition_precedes(read, head_writes[0]))
    .then_some(Insertion {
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

fn epoch_map(shape: &Shape<'_, '_>, heads: Value, mapped: Value, use_site: Site) -> Option<Site> {
    // Locate the row through the builder that publishes it at collection finish.
    let (index, builder) = shape
        .plan()
        .collections()
        .iter()
        .enumerate()
        .find(|(_, builder)| builder.output() == mapped)?;
    let finish = builder.finish();
    let Action::CollectionFinish { collection } = shape.action(finish) else {
        return None;
    };
    if *collection as usize != index {
        return None;
    }
    let &[cursor] = builder.generators() else {
        return None;
    };
    let Loop::Collection(generator) = shape.plan().iterations().get(cursor as usize)? else {
        return None;
    };
    let (progress, input) = scan_rebase::row_map(shape, *collection)?;
    let push = builder.push();
    let Action::CollectionPush {
        value,
        collection: id,
    } = shape.action(push)
    else {
        return None;
    };
    let &[choice] = scalar(shape, *value, Op::U64ToU16, push)? else {
        return None;
    };
    let (gate, test, [(zero, _), (decreased, no)]) =
        shape.conditional_copies(choice, shape.site(*value)?)?;
    let old = operand(shape, test, Op::U64Lt, 32768, gate)?;
    let &[element] = scalar(shape, old, Op::U16ToU64, gate)? else {
        return None;
    };
    (collection == id
        && heads == input
        && generator.element() == Some(element)
        && shape.u64(zero) == Some(0)
        && operand(shape, decreased, Op::U64Sub, 32768, no)? == old
        && shape.definition_precedes(progress.body, gate)
        && shape.definition_precedes(finish, use_site))
    .then_some(finish)
}

pub(super) fn certify(
    shape: &Shape<'_, '_>,
    fill: &Fill,
    cursor: Value,
    heads: Value,
    rebased: (Value, Site),
    mut lanes: Vec<Insertion>,
    single: Insertion,
) -> Option<FillProof> {
    if fill.width != 16384 || fill.reserve != 4 {
        return None;
    }
    // The update proof walks replacements from the last back to the first.
    lanes.reverse();
    let grouped: [Insertion; 4] = lanes.try_into().ok()?;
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
    let rebase = epoch_map(shape, heads, rebased.0, rebased.1)?;
    Some(FillProof {
        port: fill.port,
        header: fill.scopes[1].header,
        rebase,
        grouped,
        single,
    })
}
