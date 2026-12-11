//! Prove the backward-distance invariant used by indexed probes.
//! Before the first rebase all heads are zero or in the top half of
//! a halfword. Subtracting a head from 32768+p in that ring gives
//! either a rejected distance (>=32768) or a distance at most p.
//! Later epochs cannot overwrite those slots. At p >= 32768 the
//! acceptance test itself already implies the needed bound.
use super::super::super::{header_runs::branches, huffman_tree::scalar, match_blocks::project};
use super::*;
use mech_core::ValueData;

const WINDOW: u64 = 1 << 15;

#[derive(Serialize)]
pub(in super::super::super) struct Distances {
    pub(in super::super) result: Value,
    pub(in super::super) length: Value,
    epoch: u32,
    start: Site,
    fence: Value,
    head_seed: Site,
    link_seed: Site,
    grouped: Updates,
    tail: Updates,
}

#[derive(Serialize)]
struct Updates {
    id: u32,
    frame: Value,
    current: [Value; 2],
    writes: Vec<[Site; 3]>,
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

fn seeded(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Site, Value)> {
    let (site, [row, initial, selector]) =
        operands_for(shape, value, Primitive::MatrixIndexedReplace, at)?;
    if shape.u64(selector)? != 1
        || !shape.plan().constants().iter().any(|entry| {
            entry.value() == initial && matches!(entry.constant().data(), ValueData::U16(32768))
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
    let &[heads, links, _, one, stop] = shape.pack(body.seed(), start)? else {
        return None;
    };
    let &[_, carried, _, advanced, cap] = shape.pack(body.next(), latch)? else {
        return None;
    };
    let &[first, second, _, rank, limit, bias] = shape.pack(word.seed(), word.initialize())? else {
        return None;
    };
    let [length, reserve] = binary(shape, stop, Op::U64Sub, start)?;
    let [base, fence] = binary(shape, bias, Op::U64WrappingSub, word.initialize())?;
    let (decision, test, [edge, end]) = shape.boolean_selection(limit, word.initialize())?;
    if shape.u64(one)? != 1
        || shape.u64(reserve)? != 3
        || shape.u64(base)? != 2 * WINDOW
        || edge != fence
        || binary(shape, test, Op::U64Lt, decision)? != [fence, end]
        || end != cap
        || limit != advanced
        || aligned_fence(shape, fence, rank, decision)? != WINDOW
        || [first, second, rank, cap].map(|v| shape.lane(body.carrier(), v))
            != [0, 1, 3, 4].map(Some)
        || scan.step.stride != 4
        || single.step.stride != 1
    {
        return None;
    }
    let (head_seed, zero) = seeded(shape, heads, start)?;
    let (link_seed, _) = seeded(shape, links, start)?;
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
    Some(Distances {
        epoch,
        start,
        length,
        result: body.result(),
        fence,
        head_seed,
        link_seed,
        grouped,
        tail: suffix,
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
    })
}
