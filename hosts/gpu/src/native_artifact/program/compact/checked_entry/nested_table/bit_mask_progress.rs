//! A pending bit mask can hold an otherwise monotone cursor in place.
//! On every such visit the mask loses its lowest set bit. A new mask
//! can be loaded only when the cursor moves to a fresh group.
use super::{
    Loop, Op, Shape, Site, Tail, Value, header_runs::branches, huffman_tree::binary,
    writer_scope_coverage::Coverage,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(super) struct Groups {
    cursor: Value,
    remaining: Value,
    mask: Value,
    after: Value,
    maximum: u64,
    stride: u64,
    group_limit: u64,
    continuation: Site,
    pub(super) active: u64,
}

pub(super) fn derive(shape: &Shape<'_, '_>, scopes: &Coverage) -> BTreeMap<u32, Groups> {
    scopes
        .uncovered(shape)
        .into_iter()
        .filter_map(|(id, _)| {
            let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            shape.tail_geometry(id, tail)?;
            let next = shape.pack(tail.next(), tail.latch())?;
            next.iter().enumerate().find_map(|(lane, &after)| {
                let [mask, reduced] = binary(shape, after, Op::U64BitAnd, tail.latch())?;
                let [current, one] =
                    binary(shape, reduced, Op::U64WrappingSub, shape.site(after)?)?;
                if current != mask || shape.u64(one) != Some(1) {
                    return None;
                }
                let proof = prove(shape, id, tail, lane, mask, after)?;
                Some((id, proof))
            })
        })
        .collect()
}

fn prove(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    mask_lane: usize,
    mask: Value,
    after: Value,
) -> Option<Groups> {
    let latch = tail.latch();
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    let next = shape.pack(tail.next(), latch)?;
    let (_, more, [(loaded, at), _]) = shape.conditional_copies(mask, shape.site(after)?)?;
    let [cursor, cap] = binary(shape, more, Op::U64Le, at)?;
    let maximum = shape.u64(cap)?;
    let rank = shape.lane(tail.carrier(), cursor)? as usize;
    let start = shape.u64(*seed.get(rank)?)?;
    let (continuation, _) = branches(shape, id)
        .find(|&(branch, test)| test == more && shape.true_edge_precedes(branch, latch))?;

    // On the continuation edge the mask is either the nonempty carry or
    // a fresh U64. The frame must carry exactly the cleared mask back.
    let (select, nonempty, [(remaining, _), _]) = shape.conditional_copies(loaded, at)?;
    let [pending, zero] = binary(shape, nonempty, Op::U64Ne, select)?;
    if pending != remaining
        || shape.u64(zero) != Some(0)
        || shape.lane(tail.carrier(), remaining)? as usize != mask_lane
        || rank == mask_lane
    {
        return None;
    }
    let (advance, finished, [(moved, moved_at), (same, _)]) =
        shape.conditional_copies(*next.get(rank)?, latch)?;
    let [rest, empty] = binary(shape, finished, Op::U64Eq, advance)?;
    let [base, increment] = binary(shape, moved, Op::U64WrappingAdd, moved_at)?;
    let stride = shape.u64(increment)?;
    if rest != after
        || shape.u64(empty) != Some(0)
        || base != cursor
        || same != cursor
        || stride == 0
    {
        return None;
    }
    // Include speculative arithmetic on the terminal visit. A nonzero
    // carry has at most 63 set bits after a fresh mask's first visit.
    start
        .max(maximum.checked_add(stride)?)
        .checked_add(stride)?;
    let group_limit = maximum
        .checked_add(1)?
        .saturating_sub(start)
        .div_ceil(stride);
    let active = group_limit.checked_mul(u64::from(u64::BITS))?;
    active.checked_add(1)?;
    Some(Groups {
        cursor,
        remaining,
        mask,
        after,
        maximum,
        stride,
        group_limit,
        continuation,
        active,
    })
}
