//! Upper bounds on the lengths written by a guarded cache append.
use std::collections::{BTreeMap, BTreeSet};

use super::{
    Kind, Loop, Op, Tail, Value,
    latest_write::{Place, Proof as Writes, Resolver},
    shapes::{Shape, Site},
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    limit: Value,
    maximum: u64,
    writes: Vec<Site>,
}

pub(super) fn prove(
    shape: &Shape<'_, '_>,
    scan: u32,
    limit: Value,
    maximum: u64,
    writes: &Writes,
) -> Result<Proof, Site> {
    let prover = Prover::new(shape);
    let mut proved = Vec::new();
    for (&write, record) in &writes.writes {
        let bounds = prover.carry_limit(scan, limit, write).ok_or(write)?;
        let value = Place::value(record.length, write);
        if !bounds
            .iter()
            .any(|bound| prover.at_most(value.clone(), bound, None, 0))
        {
            return Err(write);
        }
        proved.push(write);
    }
    Ok(Proof {
        limit,
        maximum,
        writes: proved,
    })
}

#[derive(Serialize)]
pub(super) struct ReusedPayload {
    producers: BTreeSet<Site>,
    maximum_length: u64,
    maximum_offset: u64,
    payload_bits: u32,
}

pub(super) fn reuse_payload(
    shape: &Shape<'_, '_>,
    scan: u32,
    limit: Value,
    maximum: u64,
    payload: Value,
    at: Site,
) -> Result<ReusedPayload, Site> {
    if maximum > u64::from(u16::MAX) {
        return Err(at);
    }
    let prover = Prover::new(shape);
    let mut pending = vec![Place::value(payload, at)];
    let mut visited = BTreeSet::new();
    let mut producers = BTreeSet::new();
    let mut maximum_offset = 0;
    while let Some(value) = pending.pop() {
        let value = prover.resolver.resolve(value);
        if !visited.insert((value.value.get(), value.fields.clone(), value.at)) {
            continue;
        }
        if prover.unsigned(&value) == Some(0) {
            continue;
        }
        if let Some(choices) = prover.resolver.copies(&value) {
            pending.extend(choices);
            continue;
        }
        if let Some(&(id, tail)) = prover.resolver.tails.get(&value.value.get())
            && shape.definition_precedes(tail.exit(), value.at)
            && shape.tail_geometry(id, tail).is_some()
        {
            pending.push(value.copy_from(tail.returned(), tail.finish()));
            continue;
        }
        let (site, &[offset, shifted]) = prover.operation(&value, Op::U64BitOr).ok_or(value.at)?
        else {
            return Err(value.at);
        };
        let (shift, &[length, amount]) = prover
            .operation(&prover.operand(shifted, site), Op::U64ShlWrap)
            .ok_or(site)?
        else {
            return Err(site);
        };
        if shape.u64(amount) != Some(u64::from(u16::BITS)) {
            return Err(shift);
        }
        let offset = prover
            .saturating_distance(&prover.operand(offset, site))
            .ok_or(site)?;
        let bounds = prover.carry_limit(scan, limit, shift).ok_or(shift)?;
        if !bounds
            .iter()
            .any(|bound| prover.at_most(Place::value(length, shift), bound, None, 0))
        {
            return Err(shift);
        }
        producers.insert(site);
        maximum_offset = maximum_offset.max(offset);
    }
    Ok(ReusedPayload {
        producers,
        maximum_length: maximum,
        maximum_offset,
        payload_bits: u32::BITS,
    })
}

struct Prover<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    resolver: Resolver<'a, 'p>,
    branches: BTreeMap<u32, Vec<(Site, Op, [Value; 2])>>,
}

// Bound the recursive proof walk, independently of the compiled loop's trip
// count. An exhausted proof leaves checked compilation closed.
const MAX_PROOF_DEPTH: usize = 48;

impl<'a, 'p> Prover<'a, 'p> {
    fn new(shape: &'a Shape<'a, 'p>) -> Self {
        let mut branches = BTreeMap::<_, Vec<_>>::new();
        for (site, block) in shape.plan().blocks().iter().enumerate() {
            let site = site as Site;
            let Some(scope) = block.iteration() else {
                continue;
            };
            let Some((condition, _, _)) = shape.branch(site) else {
                continue;
            };
            for op in [Op::U64Lt, Op::U64Le, Op::U64Gt, Op::U64Ge] {
                if let Some((at, &[left, right])) = shape.primitive(condition, op)
                    && shape.definition_precedes(at, site)
                {
                    branches
                        .entry(scope)
                        .or_default()
                        .push((site, op, [left, right]));
                }
            }
        }
        Self {
            shape,
            resolver: Resolver::new(shape),
            branches,
        }
    }

    fn carry_limit(&self, scan: u32, value: Value, use_site: Site) -> Option<Vec<Place>> {
        let shape = self.shape;
        let mut scope = shape.scope(use_site)?;
        let mut ancestry = Vec::new();
        while scope != scan {
            let Loop::Tail(tail) = &shape.plan().iterations()[scope as usize] else {
                return None;
            };
            ancestry.push(tail);
            scope = tail.parent()?;
        }
        let at = ancestry.last().map_or(use_site, |child| child.initialize());
        let mut limits = vec![self.resolver.resolve(Place::value(value, at))];
        for child in ancestry.into_iter().rev() {
            let seed = shape.pack(child.seed(), child.initialize())?;
            limits = seed
                .iter()
                .enumerate()
                .filter_map(|(lane, &value)| {
                    let value = self
                        .resolver
                        .resolve(Place::value(value, child.initialize()));
                    (shape.invariant_lane(child, lane as u32)
                        && limits.iter().any(|limit| value.same(limit)))
                    .then_some(Place::field(child.carrier(), lane, child.header()))
                })
                .collect();
        }
        (!limits.is_empty()).then_some(limits)
    }

    fn operation(&self, value: &Place, op: Op) -> Option<(Site, &'p [Value])> {
        if !value.fields.is_empty() {
            return None;
        }
        let (site, operands) = self.shape.primitive(value.value, op)?;
        (site != value.at && self.shape.definition_precedes(site, value.at))
            .then_some((site, operands))
    }

    fn operand(&self, value: Value, site: Site) -> Place {
        self.resolver.resolve(Place::value(value, site))
    }

    fn unsigned(&self, place: &Place) -> Option<u64> {
        place
            .fields
            .is_empty()
            .then(|| self.shape.u64(place.value))?
    }

    fn at_most(
        &self,
        value: Place,
        limit: &Place,
        invariant: Option<&Place>,
        depth: usize,
    ) -> bool {
        if depth == MAX_PROOF_DEPTH {
            return false;
        }
        let shape = self.shape;
        let frontier = value.at;
        let value = self.resolver.resolve(value);
        if self.unsigned(&value) == Some(0)
            || value.same(limit)
            || invariant.is_some_and(|rank| value.same(rank))
        {
            return true;
        }
        if self.under_guard(&value, limit, 0, frontier) {
            return true;
        }
        if let Some((site, args)) = self
            .operation(&value, Op::U64Add)
            .or_else(|| self.operation(&value, Op::U64WrappingAdd))
            && let &[base, step] = args
            && let Some(amount) = self.small_increment(&self.operand(step, site))
            && self.under_guard(&self.operand(base, site), limit, amount, frontier)
        {
            return true;
        }
        // A two-operand minimum is bounded by either of its alternatives.
        if value.fields.is_empty()
            && let Some((guard, predicate, [left, right])) =
                shape.boolean_selection(value.value, value.at)
            && let Some((test, args)) = shape.primitive(predicate, Op::U64Lt)
            && args == [left, right]
            && shape.definition_precedes(test, guard)
        {
            return [left, right].into_iter().any(|operand| {
                self.at_most(Place::value(operand, guard), limit, invariant, depth + 1)
            });
        }
        if let Some(alternatives) = self.resolver.copies(&value) {
            return alternatives
                .into_iter()
                .all(|operand| self.at_most(operand, limit, invariant, depth + 1));
        }
        if let Some(&(id, tail)) = self.resolver.tails.get(&value.value.get())
            && shape.definition_precedes(tail.exit(), value.at)
        {
            return self.tail_result(id, tail, value, limit, invariant, depth + 1);
        }
        false
    }

    fn saturating_distance(&self, value: &Place) -> Option<u64> {
        let shape = self.shape;
        let (subtract, &[cursor, origin]) = self.operation(value, Op::U64WrappingSub)? else {
            return None;
        };
        let (guard, test, [zero, difference]) = shape.boolean_selection(origin, subtract)?;
        let (compare, &[start, distance]) = shape.primitive(test, Op::U64Lt)? else {
            return None;
        };
        let (difference_at, args) = shape.primitive(difference, Op::U64Sub)?;
        let (_, [_, (negative_result, negative_use)]) =
            shape.values_selected_by(origin, test, subtract)?;
        let (mask_at, &[_, mask]) = shape.primitive(distance, Op::U64BitAnd)? else {
            return None;
        };
        let mask = shape.u64(mask)?;
        (start == cursor
            && args == [cursor, distance]
            && shape.u64(zero) == Some(0)
            // The next field starts at bit u16::BITS.
            && mask <= u64::from(u16::MAX)
            && shape.definition_precedes(mask_at, compare)
            && shape.definition_precedes(compare, guard)
            && negative_result == difference
            && shape.definition_precedes(difference_at, negative_use))
        .then_some(mask)
    }

    fn small_increment(&self, value: &Place) -> Option<u64> {
        if let Some(amount) = self.unsigned(value) {
            return Some(amount);
        }
        let (shift, &[count, shift_by]) = self.operation(value, Op::U64ShrWrap)? else {
            return None;
        };
        let zeros = self.operand(count, shift);
        let (_, &[_]) = self.operation(&zeros, Op::U64Ctz)? else {
            return None;
        };
        let amount = self.shape.u64(shift_by)?;
        u64::from(u64::BITS).checked_shr(u32::try_from(amount).ok()?)
    }

    fn under_guard(&self, value: &Place, limit: &Place, increment: u64, use_site: Site) -> bool {
        let shape = self.shape;
        let Some(branches) = shape
            .scope(use_site)
            .and_then(|scope| self.branches.get(&scope))
        else {
            return false;
        };
        branches.iter().any(|&(branch, op, [left, right])| {
            let (smaller, greater, strict) = match op {
                Op::U64Lt => (left, right, true),
                Op::U64Le => (left, right, false),
                Op::U64Gt => (right, left, true),
                Op::U64Ge => (right, left, false),
                _ => return false,
            };
            let smaller = self.operand(smaller, branch);
            let greater = self.operand(greater, branch);
            if !greater.same(limit) {
                return false;
            }
            let covered = smaller.same(value) && increment <= u64::from(strict)
                || self.unsigned(value).zip(self.unsigned(&smaller)).is_some_and(|(n, low)| {
                    n.checked_add(increment).is_some_and(|n| n <= low)
                })
                || self.operation(&smaller, Op::U64Add).is_some_and(|(site, args)| {
                    matches!(args, &[base, amount]
                        if self.operand(base, site).same(value)
                        && self.unsigned(&self.operand(amount, site)).is_some_and(|amount| increment <= amount))
                });
            covered && shape.true_edge_precedes(branch, use_site)
        })
    }

    fn tail_result(
        &self,
        id: u32,
        tail: &Tail,
        result: Place,
        limit: &Place,
        invariant: Option<&Place>,
        depth: usize,
    ) -> bool {
        let shape = self.shape;
        if depth >= MAX_PROOF_DEPTH || shape.tail_geometry(id, tail).is_none() {
            return false;
        }
        let Some(seed) = shape.pack(tail.seed(), tail.initialize()) else {
            return false;
        };
        for (cap_lane, &cap) in seed.iter().enumerate() {
            if !self.operand(cap, tail.initialize()).same(limit)
                || !shape.invariant_lane(tail, cap_lane as u32)
            {
                continue;
            }
            let cap = Place::field(tail.carrier(), cap_lane, tail.header());
            for (lane, &start) in seed.iter().enumerate() {
                if lane == cap_lane
                    || shape.kind(start) != Some(Kind::U64)
                    || !self.at_most(
                        Place::value(start, tail.initialize()),
                        limit,
                        invariant,
                        depth,
                    )
                {
                    continue;
                }
                let carried = Place::field(tail.carrier(), lane, tail.header());
                let returned = result.copy_from(tail.returned(), tail.finish());
                let next = Place::field(tail.next(), lane, tail.latch());
                if self.at_most(next, &cap, Some(&carried), depth)
                    && self.at_most(returned, &cap, Some(&carried), depth)
                {
                    return true;
                }
            }
        }
        false
    }
}
