//! Follow every load of a previous ordinal to the certified forward
//! index. Tally and reset writes may change the row but must be above
//! its last predecessor slot. The lower cutoff and the first ordinal
//! travel together through both the inner and outer search.
use super::super::{Action, huffman_tree::scalar};
use super::{
    Guard, Guards, Loop, Op, Place, Primitive, Shape, Site, Tail, Transport, Value,
    attempts::Countdown, binary, index::predecessors::Links, operands_for, scan_selectors,
    seek::Seek,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(in super::super) struct Search {
    producer: u32,
    pub(super) maximum_span: u64,
    pub(super) parent: u32,
    initial: Guard,
    next: Guard,
    pub(super) candidate: Value,
    history: Value,
    pub(super) position: Value,
    pub(super) reserve: Value,
    walks: BTreeMap<u32, Guard>,
    writes: BTreeSet<Site>,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    seeks: &BTreeMap<u32, Seek>,
    links: &BTreeMap<u32, Links>,
    attempts: &BTreeMap<u32, Countdown>,
) -> BTreeMap<u32, Search> {
    let shape = rows.shape;
    attempts
        .iter()
        .filter_map(|(&id, attempt)| {
            let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            let parent = body.parent()?;
            let seek = seeks.get(&parent)?;
            let index = links.values().find(|index| index.length == seek.length)?;
            Some((id, prove(rows, guards, index, seek, id, body, attempt)?))
        })
        .collect()
}

fn loaded(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Site, Value, Value)> {
    let &[read] = scalar(shape, value, Op::U16ToU64, at)? else {
        return None;
    };
    let (load, [row, slot]) = operands_for(
        shape,
        read,
        Primitive::MatrixScalarAccess,
        shape.site(value)?,
    )?;
    let [base, low] = binary(shape, slot, Op::U64WrappingAdd, load)?;
    let [position, mask] = binary(shape, low, Op::U64BitAnd, load)?;
    if shape.u64(mask)? != 65535 {
        return None;
    }
    (shape.u64(base)? == 1).then_some((load, row, position))
}

fn current(
    rows: &Transport<'_, '_>,
    links: &Links,
    history: Value,
    at: Site,
) -> Option<BTreeSet<Site>> {
    let shape = rows.shape;
    let Loop::Tail(producer) = &shape.plan().iterations()[links.producer as usize] else {
        return None;
    };
    let mut pending = vec![(history, at)];
    let mut seen = BTreeSet::new();
    let mut found = false;
    let mut writes = BTreeSet::new();
    while let Some((value, at)) = pending.pop() {
        if !seen.insert((value.get(), at)) {
            continue;
        }
        for place in rows.sources_until(
            Place::value(value, at),
            |p| p.value == links.result,
            |_| Some(()),
        )? {
            if !place.fields.is_empty() {
                return None;
            }
            if place.value == links.result {
                if !rows.available(producer.exit(), place.at) {
                    return None;
                }
                found = true;
                continue;
            }
            let (write, [row, _, slot]) = operands_for(
                shape,
                place.value,
                Primitive::MatrixIndexedReplace,
                place.at,
            )?;
            if scan_selectors::range(rows, slot, write, None)?.minimum <= links.last_slot {
                return None;
            }
            writes.insert(write);
            pending.push((row, write));
        }
    }
    found.then_some(writes)
}

fn first(
    shape: &Shape<'_, '_>,
    history: Value,
    node: Value,
    position: Value,
    at: Site,
) -> Option<()> {
    let (value, site) = if shape.site(node).is_some() {
        (node, at)
    } else {
        let (_, _, [incoming, (zero, _)]) = shape.conditional_copies(node, at)?;
        if shape.u64(zero)? != 0 {
            return None;
        }
        incoming
    };
    let &[read] = scalar(shape, value, Op::U16ToU64, site)? else {
        return None;
    };
    let (load, [row, slot]) = operands_for(
        shape,
        read,
        Primitive::MatrixScalarAccess,
        shape.site(value)?,
    )?;
    let [base, low] = binary(shape, slot, Op::U64WrappingAdd, load)?;
    let [offset, mask] = binary(shape, low, Op::U64BitAnd, load)?;
    (shape.u64(base)? == 2 && offset == position && shape.u64(mask)? == 65535 && row == history)
        .then_some(())
}

fn prove(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    index: &Links,
    seek: &Seek,
    id: u32,
    body: &Tail,
    attempt: &Countdown,
) -> Option<Search> {
    let shape = rows.shape;
    let init = body.initialize();
    let latch = body.latch();
    let &[history, _, start, _, _, _, node, cutoff, _, _] = shape.pack(body.seed(), init)? else {
        return None;
    };
    let &[
        table,
        _,
        position,
        _,
        reserve,
        _,
        following,
        floor,
        attempts,
        _,
    ] = shape.pack(body.next(), latch)?
    else {
        return None;
    };
    if start != seek.cursor
        || ![0, 2, 4, 7]
            .into_iter()
            .all(|i| shape.invariant_lane(body, i))
        || shape.lane(body.carrier(), floor) != Some(7)
        || seek.room < 4
        || seek.active(shape, guards, init).is_none()
        || shape.lane(body.carrier(), attempt.rank) != Some(8)
    {
        return None;
    }
    let initial = guards
        .within(body.parent())
        .find(|g| g.strict && g.lower == cutoff && g.upper == node && g.reaches(shape, init))?;
    let (origin, span) = super::fill::saturating_difference(shape, cutoff, init)?;
    if origin != start || span >= 1 << (u16::BITS - 1) {
        return None;
    }
    first(shape, history, node, start, init)?;
    let writes = current(rows, index, history, init)?;
    let next = guards.within(Some(id)).find(|g| {
        g.strict && g.lower == floor && g.upper == following && g.reaches(shape, latch)
    })?;
    let (load, row, ordinal) = loaded(shape, following, latch)?;
    let [candidate, mask] = binary(shape, ordinal, Op::U64BitAnd, load)?;
    if row != table || shape.u64(mask)? != 65535 || !attempt.guard.reaches(shape, latch) {
        return None;
    }
    let [before, _] = binary(shape, attempts, Op::U64WrappingSub, latch)?;
    let [shifted, mask] = binary(shape, before, Op::U64BitAnd, latch)?;
    let [word, bits] = binary(shape, shifted, Op::U64ShrWrap, latch)?;
    if shape.u64(bits)? != 16
        || shape.u64(mask)? != 255
        || candidate != word
        || attempt.nested.is_empty()
    {
        return None;
    }
    let mut walks = BTreeMap::new();
    for (&child, walk) in &attempt.nested {
        let Loop::Tail(inner) = &shape.plan().iterations()[child as usize] else {
            return None;
        };
        let seed = shape.pack(inner.seed(), inner.initialize())?;
        let carried = shape.pack(inner.next(), inner.latch())?;
        let n = seed.len().checked_sub(3)?;
        if carried.len() != seed.len() {
            return None;
        }
        if seed[0] != table
            || shape.lane(body.carrier(), seed[n]) != Some(6)
            || seed[n + 1] != floor
            || !shape.invariant_lane(inner, 0)
            || !shape.invariant_lane(inner, (n + 1) as u32)
        {
            return None;
        }
        let successor = *carried.get(n)?;
        let (_, version, previous) = loaded(shape, successor, inner.latch())?;
        if shape.lane(inner.carrier(), version) != Some(0)
            || shape.lane(inner.carrier(), previous) != Some(n as u32)
        {
            return None;
        }
        let guard = guards.within(Some(child)).find(|g| {
            g.strict
                && g.lower == carried[n + 1]
                && g.upper == successor
                && g.reaches(shape, inner.latch())
        })?;
        for &site in &walk.returns {
            let Action::Scalar(super::Scalar::Primitive {
                op: Op::U64BitOr,
                operands,
                ..
            }) = shape.action(site)
            else {
                return None;
            };
            if operands.get(1) != Some(&previous) {
                return None;
            }
        }
        walks.insert(child, guard);
    }
    Some(Search {
        producer: index.producer,
        maximum_span: index.maximum,
        parent: body.parent()?,
        initial,
        next,
        candidate,
        history,
        position,
        reserve,
        walks,
        writes,
    })
}
