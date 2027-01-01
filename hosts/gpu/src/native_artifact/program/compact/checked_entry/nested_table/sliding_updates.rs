//! At an index p in the first epoch, each head is zero or at least
//! the window W. In the halfword ring (W+p)-head is either rejected
//! or <= p. A rebase at the next boundary cannot touch these links.
//! Short distances live in a separate part of the row.
use super::*;
use mech_core::ValueData;

#[derive(Serialize)]
pub(super) struct Update {
    pub(super) replay: Option<epoch::FillProof>,
    pub(super) id: u32,
    pub(super) through: Value,
    pub(super) seed: [Value; 3],
    pub(super) width: u64,
    grouped: Vec<[Site; 3]>,
    single: [Site; 3],
}

pub(super) fn narrow(shape: &Shape<'_, '_>, word: Value, at: Site) -> Option<Value> {
    let &[masked] = scalar(shape, word, Op::U64ToU16, at)? else {
        return None;
    };
    let [value, mask] = binary(shape, masked, Op::U64BitAnd, at)?;
    (shape.u64(mask)? == 65535).then_some(value)
}

pub(super) fn slot(
    shape: &Shape<'_, '_>,
    index: Value,
    at: Site,
    base: u64,
    mask: u64,
) -> Option<Value> {
    let [start, low] = binary(shape, index, Op::U64WrappingAdd, at)?;
    let [position, keep] = binary(shape, low, Op::U64BitAnd, at)?;
    (shape.u64(start)? == base && shape.u64(keep)? == mask).then_some(position)
}

pub(super) fn seed(
    shape: &Shape<'_, '_>,
    outer: &Tail,
    initial: &[Value],
) -> Option<(HistoryLayout, [Site; 2], Option<[Site; 2]>)> {
    let at = outer.initialize();
    let (record, 0) = project(shape, initial[4])? else {
        return None;
    };
    if !fields(shape, &initial[4..7], record) {
        return None;
    }
    let &[heads, links, through] = shape.pack(record, at)? else {
        return None;
    };
    let (gate, enabled, [one, zero]) = shape.boolean_selection(through, at)?;
    let [length, room] = binary(shape, enabled, Op::U64Ge, gate)?;
    if length != initial[10] || [room, one, zero].map(|v| shape.u64(v)) != [5, 1, 0].map(Some) {
        return None;
    }
    let (put, [previous, b, short]) =
        operands_for(shape, heads, Primitive::MatrixIndexedReplace, at)?;
    let (first, [blank, a, long]) =
        operands_for(shape, previous, Primitive::MatrixIndexedReplace, put)?;
    let (_, test, [bias, empty]) = shape.boolean_selection(a, first)?;
    let halfword = |value| {
        shape
            .plan()
            .constants()
            .iter()
            .find_map(|c| match c.constant().data() {
                ValueData::U16(v) if c.value() == value => Some(usize::from(*v)),
                _ => None,
            })
    };
    let h = shape
        .zero_initializer(blank, outer, CompactPortKind::U16Row)
        .ok()?;
    let l = shape
        .zero_initializer(links, outer, CompactPortKind::U16Row)
        .ok()?;
    let layout = HistoryLayout::new(halfword(bias)?, h.yields.try_into().ok()?, 1)?;
    (test == enabled
        && a == b
        && halfword(empty)? == 0
        && l.yields == h.yields
        && shape.definition_precedes(h.finish, first))
    .then(|| {
        let slots = (shape.u64(long) == Some(1)
            && shape.u64(short) == Some(layout.bank as u64 + 1))
        .then_some([first, put]);
        (layout, [h.finish, l.finish], slots)
    })
}

fn writes(
    layout: HistoryLayout,
    shape: &Shape<'_, '_>,
    group: &Tail,
    mut record: Value,
    mut used: Site,
    cursor: Value,
    count: u64,
) -> Option<(Vec<[Site; 3]>, Option<Vec<epoch::Insertion>>)> {
    let mut replay = Some(Vec::new());
    let mut writes = Vec::new();
    for delta in (0..count).rev() {
        let &[heads, links] = shape.pack(record, used)? else {
            return None;
        };
        let (h3, [long_head, short_word, short_bucket]) =
            operands_for(shape, heads, Primitive::MatrixIndexedReplace, used)?;
        let (h4, [old_heads, long_word, bucket]) =
            operands_for(shape, long_head, Primitive::MatrixIndexedReplace, h3)?;
        let (l3, [long_links, short_gap, short_at]) =
            operands_for(shape, links, Primitive::MatrixIndexedReplace, used)?;
        let (l4, [old_links, gap, long_at]) =
            operands_for(shape, long_links, Primitive::MatrixIndexedReplace, l3)?;
        let [ordinal, prior] = binary(shape, narrow(shape, gap, l4)?, Op::U64WrappingSub, l4)?;
        let [base, low] = binary(shape, ordinal, Op::U64WrappingAdd, l4)?;
        let [position, mask] = binary(shape, low, Op::U64BitAnd, l4)?;
        let &[read] = scalar(shape, prior, Op::U16ToU64, l4)? else {
            return None;
        };
        let (load, pair) = operands_for(
            shape,
            read,
            Primitive::MatrixScalarAccess,
            shape.site(prior)?,
        )?;
        if shape.u64(base)? != layout.window as u64
            || shape.u64(mask)? != layout.window as u64 - 1
            || pair != [old_heads, bucket]
            || narrow(shape, short_word, h3)? != ordinal
            || narrow(shape, long_word, h4)? != ordinal
            || slot(shape, long_at, l4, 1, layout.bank as u64 - 1)? != position
            || slot(
                shape,
                short_at,
                l3,
                layout.bank as u64 + 1,
                layout.window as u64 - 1,
            )? != position
            || repeat_scan::offset(shape, position, cursor, l4)? != delta
        {
            return None;
        }
        replay = replay.and_then(|mut lanes| {
            lanes.push(epoch::insertion(
                layout,
                shape,
                old_heads,
                ordinal,
                [bucket, short_bucket],
                short_gap,
                load,
                [h4, h3],
                [l4, l3],
            )?);
            Some(lanes)
        });
        writes.push([load, h4, l4]);
        if delta == 0 {
            if shape.lane(group.carrier(), old_heads) != Some(0)
                || shape.lane(group.carrier(), old_links) != Some(1)
            {
                return None;
            }
        } else {
            let (source, 0) = project(shape, old_heads)? else {
                return None;
            };
            if project(shape, old_links) != Some((source, 1))
                || !shape.definition_precedes(shape.site(source)?, shape.site(old_links)?)
            {
                return None;
            }
            record = source;
            used = shape.site(old_heads)?;
        }
    }
    Some((writes, replay))
}

impl Check<'_, '_> {
    pub(super) fn update(
        &self,
        id: u32,
        fill: &Fill,
        layout: HistoryLayout,
    ) -> Result<Update, Missing> {
        let shape = self.shape;
        let bad = (
            fill.continuation.branch,
            "history must advance by whole aligned fills and carry the same two rows",
        );
        let outer = self.tail(id).ok_or(bad)?;
        let group = self.tail(fill.scopes[1].source).ok_or(bad)?;
        let entry = group.initialize();
        let init = outer.initialize();
        let seed = shape.pack(outer.seed(), init).ok_or(bad)?;
        let args = shape.pack(group.seed(), entry).ok_or(bad)?;
        let next = shape.pack(outer.next(), outer.latch()).ok_or(bad)?;
        let ready = shape.packed_source(outer.returned(), outer.finish());
        let result = shape.pack(ready, outer.finish()).ok_or(bad)?;
        let (rebase, predicate, [rebased, (heads, _)]) =
            shape.conditional_copies(args[0], entry).ok_or(bad)?;
        let [offset, zero] = binary(shape, predicate, Op::U64Eq, rebase).ok_or(bad)?;
        let [start, mask] = binary(shape, offset, Op::U64BitAnd, rebase).ok_or(bad)?;
        if fill.width == 0
            || layout.window as u64 % fill.width != 0
            || fill.width >= layout.window as u64
            || fill.reserve != 4
            || start != args[3]
            || shape.u64(mask) != Some(layout.window as u64 - 1)
            || shape.u64(zero) != Some(0)
            || shape.lane(outer.carrier(), heads) != Some(0)
            || shape.lane(outer.carrier(), args[1]) != Some(1)
            || !fields(shape, &next[..3], ready)
            || result.len() != 3
            || !fields(shape, &result[..2], group.result())
            || result[2] != fill.stop
            || !shape.definition_precedes(group.exit(), shape.site(ready).ok_or(bad)?)
            || !shape.branch_edge_precedes(
                fill.continuation.branch,
                !fill.continuation.taken,
                outer.finish(),
            )
            || binary(
                shape,
                shape.branch(fill.continuation.branch).ok_or(bad)?.0,
                Op::U64Lt,
                fill.continuation.branch,
            ) != Some([next[4], fill.stop])
        {
            return Err(bad);
        }
        let latch = group.latch();
        let updates = shape.pack(group.next(), latch).ok_or(bad)?;
        let (record, 0) = project(shape, updates[0]).ok_or(bad)? else {
            return Err(bad);
        };
        let [cursor, step] = binary(shape, updates[3], Op::U64WrappingAdd, latch).ok_or(bad)?;
        let (edge, four, [stride, single]) = shape.boolean_selection(step, latch).ok_or(bad)?;
        let [remaining, width] = binary(shape, four, Op::U64Ge, edge).ok_or(bad)?;
        let (_, [(many, yes), (tail, no)]) = shape
            .values_selected_by(record, four, shape.site(updates[0]).ok_or(bad)?)
            .ok_or(bad)?;
        let (gate, any, [(one, arm), (unchanged, empty)]) =
            shape.conditional_copies(tail, no).ok_or(bad)?;
        let [left, z] = binary(shape, any, Op::U64Ne, gate).ok_or(bad)?;
        let &[a, b] = shape.pack(unchanged, empty).ok_or(bad)? else {
            return Err(bad);
        };
        if project(shape, updates[1]) != Some((record, 1))
            || shape.packed_source(group.returned(), group.finish()) != record
            || shape.u64(stride) != Some(4)
            || width != stride
            || shape.u64(single) != Some(1)
            || left != remaining
            || shape.u64(z) != Some(0)
            || shape.lane(group.carrier(), a) != Some(0)
            || shape.lane(group.carrier(), b) != Some(1)
            || !shape.branch_edge_precedes(fill.tail.branch, !fill.tail.taken, group.finish())
            || binary(
                shape,
                shape.branch(fill.tail.branch).ok_or(bad)?.0,
                Op::U64Ne,
                fill.tail.branch,
            ) != Some([remaining, z])
        {
            return Err(bad);
        }
        let (grouped, lanes) = writes(layout, shape, group, many, yes, cursor, 4).ok_or((
            yes,
            "the four distance slots must use their own ordinal and previous head",
        ))?;
        let (single, tail) = writes(layout, shape, group, one, arm, cursor, 1)
            .and_then(|(mut v, proof)| Some((v.pop()?, proof)))
            .ok_or((arm, "the scalar distance slot lost its current head"))?;
        let replay = lanes.zip(tail).and_then(|(lanes, mut tail)| {
            epoch::certify(
                layout,
                shape,
                fill,
                cursor,
                heads,
                rebased,
                lanes,
                tail.pop()?,
            )
        });
        Ok(Update {
            replay,
            id,
            through: ready,
            seed: seed[..3].try_into().map_err(|_| bad)?,
            width: fill.width,
            grouped,
            single,
        })
    }
}
