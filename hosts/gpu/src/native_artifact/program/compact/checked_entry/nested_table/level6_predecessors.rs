//! Construct a one-based predecessor table. The slot for position p
//! contains zero or an ordinal in 1..=p. Each group first installs its
//! heads in order, then saves the previous values in disjoint low slots.
//! In particular two equal hash buckets in one group are legal.
use super::super::super::{
    header_runs::scoped_branches,
    huffman_tree::{add_is, scalar},
};
use super::super::scan_selectors;
use super::*;

#[derive(Serialize)]
pub(in super::super::super) struct Links {
    pub(in super::super) producer: u32,
    pub(in super::super) result: Value,
    pub(in super::super) maximum: u64,
    pub(in super::super) length: Value,
    pub(in super::super) last_slot: u64,
    maximum_edge: Site,
    initial: Site,
    inserts: Vec<Insert>,
}

#[derive(Serialize)]
struct Insert {
    head: Site,
    previous: Site,
    link: Site,
    displacement: u64,
}

fn upper(shape: &Shape<'_, '_>, test: Value, at: Site, length: Value) -> Option<u64> {
    let [value, n] = binary(shape, test, Op::U64Le, at)?;
    (value == length).then_some(shape.u64(n)?)
}

// A disjunction permits the larger length only on the second arm.
// Both arms must compare the length used to form the input stop.
fn maximum(shape: &Shape<'_, '_>, length: Value, init: Site) -> Option<(Site, u64)> {
    scoped_branches(shape, None).find_map(|(edge, test)| {
        let [first, other] = binary(shape, test, Op::BoolOr, edge)?;
        let at = shape.site(test)?;
        let a = upper(shape, first, at, length)?;
        let [second, _] = binary(shape, other, Op::BoolAnd, at)?;
        let b = upper(shape, second, shape.site(other)?, length)?;
        shape
            .true_edge_precedes(edge, init)
            .then_some((edge, a.max(b)))
    })
}

pub(in super::super::super) fn derive(
    rows: &Transport<'_, '_>,
    scans: &BTreeMap<u32, Scan>,
) -> BTreeMap<u32, Links> {
    let shape = rows.shape;
    scans
        .iter()
        .filter_map(|(&id, scan)| {
            let group = scan.scope.parent?;
            let grouped = scans.get(&group)?;
            let Loop::Tail(word) = &shape.plan().iterations()[group as usize] else {
                return None;
            };
            let Loop::Tail(unit) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            Some((group, links(rows, group, word, grouped, unit, scan)?))
        })
        .collect()
}

fn links(
    rows: &Transport<'_, '_>,
    producer: u32,
    word: &Tail,
    group: &Scan,
    unit: &Tail,
    single: &Scan,
) -> Option<Links> {
    let shape = rows.shape;
    let init = word.initialize();
    let &[started, _, first, stop] = shape.pack(word.seed(), init)? else {
        return None;
    };
    let &[before, _, cursor, limit] = shape.pack(unit.seed(), unit.initialize())? else {
        return None;
    };
    if word.parent().is_some()
        || shape.u64(first) != Some(1)
        || group.step.initial != first
        || group.step.cursor != cursor
        || shape.lane(word.carrier(), cursor) != Some(2)
        || shape.lane(word.carrier(), before) != Some(0)
        || shape.lane(word.carrier(), limit) != Some(3)
        || !shape.invariant_lane(word, 3)
        || shape
            .identity_before(word.returned(), word.finish(), Some(unit.result()))
            .0
            != unit.result()
        || !shape.definition_precedes(unit.exit(), word.finish())
        || single.step.initial != cursor
        || single.step.stride != 1
        || group.step.stride > u64::from(u16::MAX)
    {
        return None;
    }
    let [length, reserve] = binary(shape, stop, Op::U64Sub, init)?;
    let (maximum_edge, maximum) = maximum(shape, length, init)?;
    if shape.u64(reserve)? != 3 {
        return None;
    }
    let slots = maximum.checked_sub(3)?;
    if slots == 0 || slots > u64::from(u16::MAX) {
        return None;
    }
    let mut proof = Links {
        producer,
        result: word.result(),
        maximum,
        length,
        last_slot: slots + 1,
        maximum_edge,
        initial: init,
        inserts: Vec::new(),
    };
    let (zero, position) = proof.group(rows, started, init, None, 1)?;
    let seed = shape
        .zero_initializer(zero, word, CompactPortKind::U16Row)
        .ok()?;
    if seed.yields < proof.last_slot
        || shape.u64(position) != Some(0)
        || !shape.definition_precedes(seed.finish, proof.inserts.first()?.previous)
    {
        return None;
    }
    proof.initial = seed.finish;
    for (body, scan) in [(word, group), (unit, single)] {
        let latch = body.latch();
        let &[updated, _, _, _] = shape.pack(body.next(), latch)? else {
            return None;
        };
        let (base, _) = proof.group(
            rows,
            updated,
            latch,
            Some(scan.step.cursor),
            scan.step.stride,
        )?;
        if shape.lane(body.carrier(), base) != Some(0)
            || shape.lane(body.carrier(), scan.step.cursor) != Some(2)
            || shape.lane(body.carrier(), scan.guard.upper) != Some(3)
            || !shape.invariant_lane(body, 3)
            || (body.result() == unit.result()
                && shape.packed_source(body.returned(), body.finish()) != base)
        {
            return None;
        }
    }
    Some(proof)
}

impl Links {
    fn group(
        &mut self,
        rows: &Transport<'_, '_>,
        mut value: Value,
        mut at: Site,
        cursor: Option<Value>,
        count: u64,
    ) -> Option<(Value, Value)> {
        let shape = rows.shape;
        let mut slots = Vec::new();
        for _ in 0..count {
            let (write, [row, prior, slot]) =
                operands_for(shape, value, Primitive::MatrixIndexedReplace, at)?;
            slots.push((write, prior, slot));
            value = row;
            at = write;
        }
        let (origin, _, first) = *slots.last()?;
        let [base, key] = binary(shape, first, Op::U64WrappingAdd, origin)?;
        let [position, mask] = binary(shape, key, Op::U64BitAnd, origin)?;
        if shape.u64(base)? != 2
            || shape.u64(mask)? != 65535
            || cursor.is_some_and(|p| p != position)
        {
            return None;
        }
        for (i, (write, prior, slot)) in slots.into_iter().enumerate() {
            let displacement = count.checked_sub(i as u64 + 1)?;
            if displacement == 0 && slot != first
                || displacement != 0 && !add_is(shape, slot, first, displacement, write)
            {
                return None;
            }
            let (head, [row, word, selector]) =
                operands_for(shape, value, Primitive::MatrixIndexedReplace, at)?;
            let (previous, [version, bucket]) =
                operands_for(shape, prior, Primitive::MatrixScalarAccess, write)?;
            let &[narrow] = scalar(shape, word, Op::U64ToU16, head)? else {
                return None;
            };
            let [ordinal, mask] = binary(shape, narrow, Op::U64BitAnd, head)?;
            if version != row
                || bucket != selector
                || shape.u64(mask)? != 65535
                || scan_selectors::range(rows, selector, head, None)?.minimum <= self.last_slot
                || !add_is(shape, ordinal, position, displacement + 1, head)
            {
                return None;
            }
            self.inserts.push(Insert {
                head,
                previous,
                link: write,
                displacement,
            });
            at = head;
            value = row;
        }
        Some((value, position))
    }
}
