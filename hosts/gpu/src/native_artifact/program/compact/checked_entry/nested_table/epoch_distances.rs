//! Prove the backward-distance invariant used by indexed probes.
//! Before the first rebase all heads are zero or at least W, the
//! aligned epoch width. W+p fits in a halfword for every p < W.
//! A zero head gives a rejected distance, a prior head at most p.
//! Later epochs cannot overwrite those slots. At p >= W the
//! acceptance test itself already implies the needed bound.
use super::super::super::{header_runs::branches, huffman_tree::scalar, match_blocks::project};
use super::*;
use super::super::super::{reduced_literal_entry::match_sampled_bounds::packed_lanes, scan_rebase};
use mech_core::ValueData;


#[derive(Serialize)]
pub(in super::super::super) struct Distances {
    pub(in super::super) window: u64,
    pub(in super::super) result: Value,
    pub(in super::super) length: Value,
    epoch: u32,
    start: Site,
    fence: Value,
    head_seed: Site,
    link_seed: Site,
    grouped: Updates,
    tail: Updates,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in super::super::super) stripes: Option<Stripes>,
}

#[derive(Clone, Copy, Serialize)]
pub(in crate::native_artifact::program::compact) struct Stripes {
    pub window: u64,
    pub factor: u32,
    pub input_port: usize,
    pub initialize: Site,
    pub carrier: Value,
    rebase: Site,
    initial_link_row: Site,
}

#[derive(Serialize)]
struct Updates {
    id: u32,
    frame: Value,
    current: [Value; 2],
    writes: Vec<[Site; 3]>,
    #[serde(skip)]
    buckets: Vec<Value>,
}

pub(in super::super::super) fn derive(
    shape: &Shape<'_, '_>,
    scans: &BTreeMap<u32, Scan>,
) -> BTreeMap<u32, Distances> {
    scans
        .iter()
        .filter_map(|(&unit, single)| {
            let group = single.scope.parent?;
            let grouped = scans.get(&group)?;
            let outer = grouped.scope.parent?;
            Some((outer, prove(shape, outer, group, grouped, unit, single)?))
        })
        .collect()
}

fn tail<'p>(shape: &Shape<'_, 'p>, id: u32) -> Option<&'p Tail> {
    let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
        return None;
    };
    Some(body)
}

fn seeded(window: u64, shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Site, Value)> {
    let (site, [row, initial, selector]) =
        operands_for(shape, value, Primitive::MatrixIndexedReplace, at)?;
    if shape.u64(selector)? != 1
        || !shape.plan().constants().iter().any(|entry| {
            entry.value() == initial && matches!(entry.constant().data(), ValueData::U16(n) if u64::from(*n) == window)
        })
    {
        return None;
    }
    Some((site, row))
}

fn prove(
    shape: &Shape<'_, '_>,
    epoch: u32,
    group: u32,
    scan: &Scan,
    unit: u32,
    single: &Scan,
) -> Option<Distances> {
    let body = tail(shape, epoch)?;
    let word = tail(shape, group)?;
    let byte = tail(shape, unit)?;
    let start = body.initialize();
    let latch = body.latch();
    let &[heads, links, input, one, stop] = shape.pack(body.seed(), start)? else {
        return None;
    };
    let &[rebased, carried, _, advanced, cap] = shape.pack(body.next(), latch)? else {
        return None;
    };
    let &[first, second, _, rank, limit, bias] = shape.pack(word.seed(), word.initialize())? else {
        return None;
    };
    let [length, reserve] = binary(shape, stop, Op::U64Sub, start)?;
    let [base, fence] = binary(shape, bias, Op::U64WrappingSub, word.initialize())?;
    let (decision, test, [edge, end]) = shape.boolean_selection(limit, word.initialize())?;
    let window = aligned_fence(shape, fence, rank, decision)?;
    if shape.u64(one)? != 1
        || shape.u64(reserve)? != 3
        || shape.u64(base)? != 2 * window
        || edge != fence
        || binary(shape, test, Op::U64Lt, decision)? != [fence, end]
        || end != cap
        || limit != advanced
        || window > (1 << (u16::BITS - 1))
        || [first, second, rank, cap].map(|v| shape.lane(body.carrier(), v))
            != [0, 1, 3, 4].map(Some)
        || scan.step.stride != 4
        || single.step.stride != 1
    {
        return None;
    }
    let (head_seed, zero) = seeded(window, shape, heads, start)?;
    let (link_seed, zero_links) = seeded(window, shape, links, start)?;
    let initializer = shape
        .zero_initializer(zero, body, CompactPortKind::U16Row)
        .ok()?;
    if !shape.definition_precedes(initializer.finish, head_seed) {
        return None;
    }
    let (returned, at) = shape.identity_before(body.returned(), body.finish(), None);
    let latest = Some((word.result(), 1));
    if project(shape, returned) != latest
        || project(shape, carried) != latest
        || !shape.definition_precedes(word.exit(), shape.site(returned)?)
        || !shape.definition_precedes(word.exit(), shape.site(carried)?)
        || !shape.definition_precedes(shape.site(returned)?, at)
        || !branches(shape, epoch).any(|(branch, value)| {
            binary(shape, value, Op::U64Lt, branch) == Some([limit, cap])
                && shape.true_edge_precedes(branch, latch)
                && shape.branch_edge_precedes(branch, false, body.finish())
        })
    {
        return None;
    }
    let grouped = updates(shape, group, word, scan)?;
    let suffix = updates(shape, unit, byte, single)?;
    let &[a, b, _, cursor, upper, offset] = shape.pack(byte.seed(), byte.initialize())? else {
        return None;
    };
    if project(shape, a) != Some((grouped.frame, 0))
        || project(shape, b) != Some((grouped.frame, 1))
        || cursor != scan.step.cursor
        || upper != scan.guard.upper
        || shape.lane(word.carrier(), offset) != Some(5)
        || !shape.invariant_lane(word, 5)
        || !shape.invariant_lane(byte, 5)
        || shape
            .identity_before(word.returned(), word.finish(), Some(byte.result()))
            .0
            != byte.result()
        || !shape.definition_precedes(byte.exit(), word.finish())
        || shape.packed_source(byte.returned(), byte.finish()) != suffix.frame
    {
        return None;
    }
    let stripes = stripes(
        shape, body, word, byte, scan, single, &grouped, &suffix, input,
        length, stop, links, zero_links, link_seed, rebased, initializer.yields, window,
    );
    Some(Distances {
        window,
        epoch,
        start,
        length,
        result: body.result(),
        fence,
        head_seed,
        link_seed,
        grouped,
        tail: suffix,
        stripes,
    })
}

fn narrow(shape: &Shape<'_, '_>, word: Value, at: Site) -> Option<Value> {
    let &[low] = scalar(shape, word, Op::U64ToU16, at)? else {
        return None;
    };
    let [val, mask] = binary(shape, low, Op::U64BitAnd, at)?;
    (shape.u64(mask)? == 65535).then_some(val)
}

fn updates(shape: &Shape<'_, '_>, id: u32, body: &Tail, scan: &Scan) -> Option<Updates> {
    let latch = body.latch();
    let &[a, b, _, _, _, bias] = shape.pack(body.next(), latch)? else {
        return None;
    };
    let (frame, 0) = project(shape, a)? else {
        return None;
    };
    if project(shape, b) != Some((frame, 1))
        || shape.lane(body.carrier(), bias) != Some(5)
        || shape.lane(body.carrier(), scan.step.cursor) != Some(3)
        || shape.lane(body.carrier(), scan.guard.upper) != Some(4)
    {
        return None;
    }
    let test = shape.branch(scan.guard.branch)?.0;
    let (_, [(changed, yes), (same, no)]) =
        shape.values_selected_by(frame, test, shape.site(a)?)?;
    let &[mut heads, mut links] = shape.pack(changed, yes)? else {
        return None;
    };
    let &[old, prior] = shape.pack(same, no)? else {
        return None;
    };
    if shape.lane(body.carrier(), old) != Some(0) || shape.lane(body.carrier(), prior) != Some(1) {
        return None;
    }
    let mut writes = Vec::new();
    let mut buckets = Vec::new();
    let mut before = yes;
    let mut link_use = yes;
    for delta in (0..scan.step.stride).rev() {
        let (head, [previous, saved, slot]) =
            operands_for(shape, heads, Primitive::MatrixIndexedReplace, before)?;
        let (link, [before_link, word, index]) =
            operands_for(shape, links, Primitive::MatrixIndexedReplace, link_use)?;
        let [ordinal, extended] =
            binary(shape, narrow(shape, word, link)?, Op::U64WrappingSub, link)?;
        let &[read] = scalar(shape, extended, Op::U16ToU64, link)? else {
            return None;
        };
        let (load, [source, bucket]) = operands_for(
            shape,
            read,
            Primitive::MatrixScalarAccess,
            shape.site(extended)?,
        )?;
        let root = if delta == 0 {
            ordinal
        } else {
            super::super::super::huffman_tree::add_left(shape, ordinal, delta, link)?
        };
        if binary(shape, root, Op::U64WrappingAdd, link)? != [scan.step.cursor, bias]
            || narrow(shape, saved, head)? != ordinal
            || source != previous
            || bucket != slot
            || repeat_scan::offset(shape, index, scan.step.cursor, link)? != delta + 1
            || !branches(shape, id).any(|(gate, condition)| {
                condition == test
                    && shape.true_edge_precedes(gate, link)
                    && shape.true_edge_precedes(gate, head)
            })
        {
            return None;
        }
        writes.push([load, head, link]);
        buckets.push(slot);
        heads = previous;
        links = before_link;
        before = head;
        link_use = link;
    }
    if [heads, links] != [old, prior] {
        return None;
    }
    Some(Updates {
        id,
        frame,
        current: [old, prior],
        writes,
        buckets,
    })
}


// The ordinary distance invariant does not depend on the hash. Moving
// visits into independent stripes additionally requires identical keys,
// the exact rebase, and an initialized private link slot for every position.
fn stripes(
    shape: &Shape<'_, '_>,
    body: &Tail,
    word: &Tail,
    byte: &Tail,
    scan: &Scan,
    single: &Scan,
    grouped: &Updates,
    suffix: &Updates,
    input: Value,
    length: Value,
    stop: Value,
    links: Value,
    zero_links: Value,
    link_seed: Site,
    rebased: Value,
    head_count: u64,
    window: u64,
) -> Option<Stripes> {
    let at = body.initialize();
    let scope = body.parent();
    if head_count != 1 << u16::BITS || window < scan.step.stride || scope.is_some() || !shape.invariant_lane(body, 2)
        || !shape.invariant_lane(word, 2) || !shape.invariant_lane(byte, 2)
    {
        return None;
    }

    let public = shape.borrowed_row(input, at)?;
    let (length_site, [measured]) =
        operands_for(shape, length, Primitive::SequenceLength, at)?;
    if shape.borrowed_row(measured, length_site)? != public {
        return None;
    }
    let input_port = shape.plan().inputs().iter().position(|row| row.value() == public)?;

    let (collection, _) = shape.plan().collections().iter().enumerate()
        .find(|(_, builder)| builder.output() == zero_links)?;
    // The runtime only prepares arrays up to this extent. A filtered
    // 0..=stop zero row emits exactly stop entries in that guarded domain.
    let maximum = (1 << 20) - 3;
    let initial = shape.bounded_zero_row(
        collection, CompactPortKind::U16Row, scope, link_seed, stop, maximum,
    )?;
    if initial.yields != maximum
        || shape.pack(body.seed(), at)?.get(1) != Some(&links)
    {
        return None;
    }

    let (previous, rebase) = scan_rebase::halfword_epoch_map(shape, rebased, body.latch(), window)?;
    if project(shape, previous) != Some((word.result(), 0)) {
        return None;
    }

    let mut factor = None;
    let mut word_value = None;
    for (lane, (&bucket, &[_, site, _])) in grouped.buckets.iter().rev()
        .zip(grouped.writes.iter().rev()).enumerate()
    {
        let (key, multiplier) = hash_key(shape, bucket, site, false)?;
        if factor.replace(multiplier).is_some_and(|old| old != multiplier) {
            return None;
        }
        if lane == 0 {
            prove_input_word(shape, key, public, scan.step.cursor, site, 0xff)?;
            word_value = Some(key);
        } else if constant_operand(shape, key, Op::U64ShrWrap, (lane * 8) as u64, site)? != word_value? {
            return None;
        }
    }
    let &[bucket] = suffix.buckets.as_slice() else { return None };
    let &[[_, site, _]] = suffix.writes.as_slice() else { return None };
    let (key, scalar_factor) = hash_key(shape, bucket, site, true)?;
    let factor = factor?;
    if factor != scalar_factor { return None; }
    let &[prefix] = scalar(shape, key, Op::U32ToU64, site)? else { return None };
    let &[prefix] = scalar(shape, prefix, Op::U64ToU32, site)? else { return None };
    prove_input_word(shape, prefix, public, single.step.cursor, site, 0x0f)?;

    Some(Stripes {
        window,
        factor,
        input_port,
        initialize: at,
        carrier: body.carrier(),
        rebase,
        initial_link_row: initial.finish,
    })
}

fn constant_operand(shape: &Shape<'_, '_>, value: Value, op: Op, right: u64, at: Site) -> Option<Value> {
    let [left, operand] = binary(shape, value, op, at)?;
    (shape.u64(operand) == Some(right)).then_some(left)
}

fn hash_key(shape: &Shape<'_, '_>, bucket: Value, at: Site, narrow: bool) -> Option<(Value, u32)> {
    let hash = constant_operand(shape, bucket, Op::U64WrappingAdd, 1, at)?;
    let product = if narrow {
        let [masked, shift] = binary(shape, hash, Op::U64ShrWrap, at)?;
        let bits = shape.u64(shift).or_else(|| {
            let [width, bits] = binary(shape, shift, Op::U64Sub, at)?;
            shape.u64(width)?.checked_sub(shape.u64(bits)?)
        })?;
        if bits != 16 {
            return None;
        }
        constant_operand(shape, masked, Op::U64BitAnd, u32::MAX.into(), at)?
    } else {
        let high = constant_operand(shape, hash, Op::U64BitAnd, 65535, at)?;
        constant_operand(shape, high, Op::U64ShrWrap, 16, at)?
    };
    // The bucket uses bits 16..32 of the product. A 32-bit multiply
    // preserves those bits for any source factor.
    let [key, factor] = binary(shape, product, Op::U64WrappingMul, at)?;
    Some((key, shape.u64(factor)? as u32))
}

fn prove_input_word(
    shape: &Shape<'_, '_>, word: Value, public: Value, cursor: Value, at: Site, mask: u8,
) -> Option<()> {
    packed_lanes(shape, word, at, mask, |wide, lane| {
        let refusal = (at, "striped index requires the current packed input bytes");
        let &[value] = scalar(shape, wide, Op::U8ToU64, at).ok_or(refusal)? else {
            return Err(refusal);
        };
        let (read, [row, selector]) =
            operands_for(shape, value, Primitive::MatrixScalarAccess, at).ok_or(refusal)?;
        if shape.borrowed_row(row, read) != Some(public)
            || repeat_scan::offset(shape, selector, cursor, read) != Some(lane)
        {
            return Err(refusal);
        }
        Ok(())
    }).ok()
}
