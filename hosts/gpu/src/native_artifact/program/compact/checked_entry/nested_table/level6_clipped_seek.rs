//! Linear seeks that stop at min(requested, length - reserve). The
//! reserve is measured on the very same borrowed input. A live link
//! whose one-based value is at most the cursor can use that span too.
use super::super::{
    Action, CompactPortKind, Kind, Primitive,
    huffman_tree::add_is,
    level6_scopes::Coverage,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Guard, Guards, Loop, Op, Place, Shape, Site, Tail, Transport, Value, binary, repeat_scan,
    windows,
};
use crate::native_artifact::program::compact_invocation::production_work::{Op as WorkOp, WorkDag};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[path = "level6_seek_ending.rs"]
mod ending;
#[path = "level6_lazy_cursor.rs"]
mod lazy;

#[derive(Serialize)]
pub(in super::super) struct Seek {
    pub(super) public: Value,
    pub(super) length: Value,
    pub(super) limit: Value,
    pub(super) cursor: Value,
    pub(super) room: u64,
    lookahead: Option<lazy::Lookahead>,
    pub(super) guard: Guard,
    pub(in super::super) scope: WriterScope,
    pub(in super::super) reads: BTreeMap<Site, Access>,
}

#[derive(Clone, Copy, Serialize)]
pub(in super::super) struct Access {
    bound: Guard,
    offset: u64,
    linked: Option<[Guard; 2]>,
    ending: Option<ending::Ending>,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    coverage: &Coverage,
) -> BTreeMap<u32, Seek> {
    let shape = rows.shape;
    let mut seeks: BTreeMap<_, _> = coverage
        .uncovered(shape)
        .into_iter()
        .filter_map(|(id, _)| {
            let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            shape.tail_geometry(id, body)?;
            let proof = guards.within(Some(id)).find_map(|guard| {
                if !guard.strict || !guard.reaches(shape, body.latch()) {
                    return None;
                }
                prove(rows, guards, dag, id, body, guard)
            })?;
            Some((id, proof))
        })
        .collect();
    let lookahead: Vec<_> = coverage
        .uncovered(shape)
        .into_iter()
        .filter_map(|(id, _)| {
            if seeks.contains_key(&id) {
                return None;
            }
            let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            Some((id, lazy::derive(rows, guards, dag, id, body, &seeks)?))
        })
        .collect();
    seeks.extend(lookahead);
    seeks
}

fn clipped(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, u64, Site)> {
    let (decision, test, [wanted, limit]) = shape.boolean_selection(value, at)?;
    if binary(shape, test, Op::U64Lt, decision) != Some([wanted, limit]) {
        return None;
    }
    let [length, reserve] = binary(shape, limit, Op::U64WrappingSub, decision)
        .or_else(|| binary(shape, limit, Op::U64Sub, decision))?;
    Some((length, shape.u64(reserve)?, shape.site(limit)?))
}

// A terminal tally can stop earlier than the input on several distinct
// edges. At a minimum we can follow just the left operand. For all other
// choices check each producer, including both seed and carried fields.
pub(super) fn bounded(rows: &Transport<'_, '_>, start: Place, length: Value) -> Option<()> {
    let shape = rows.shape;
    let left = |place: &Place| {
        if let Some((edge, test, [a, b])) = shape.boolean_selection(place.value, place.at)
            && binary(shape, test, Op::U64Lt, edge) == Some([a, b]) {
            return Some((a, edge));
        }
        let (end,_,at) = windows::soft_limit(shape,place.value,place.at)?;
        Some((end,at))
    };
    let mut pending = vec![(start.value, start.at)];
    let mut proven = false;
    let mut seen = BTreeSet::new();
    while let Some((value, at)) = pending.pop() {
        if !seen.insert((value.get(), at)) {
            continue;
        }
        let leaves = rows.sources_until(
            Place::value(value, at),
            |p| p.fields.is_empty() && (p.value == length || left(p).is_some()),
            |_| Some(()),
        )?;
        for leaf in leaves {
            if !leaf.fields.is_empty() {
                return None;
            }
            if leaf.value == length {
                proven = true;
            } else {
                pending.push(left(&leaf)?);
            }
        }
    }
    proven.then_some(())
}

fn prove(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    id: u32,
    body: &Tail,
    guard: Guard,
) -> Option<Seek> {
    let shape = rows.shape;
    let next = shape.pack(body.next(), body.latch())?;
    let cursor = guard.lower;
    let rank = shape.lane(body.carrier(), cursor)?;
    let stop = shape.lane(body.carrier(), guard.upper)?;
    let advanced = *next.get(rank as usize)?;
    if !shape.invariant_lane(body, stop)
        || !add_is(shape, advanced, cursor, 1, body.latch())
        || !guard.reaches(shape, shape.site(advanced)?)
    {
        return None;
    }
    let loan = next
        .iter()
        .find_map(|&value| shape.borrowed_row(value, body.latch()))?;
    let limits = rows.sources_until(
        Place::value(guard.upper, guard.comparison),
        |p| p.fields.is_empty() && clipped(shape, p.value, p.at).is_some(),
        |_| Some(()),
    )?;
    let (length, reserve) = if let [source] = limits.as_slice()
        && source.fields.is_empty()
        && let Some((limit, reserve, subtract)) = clipped(shape, source.value, source.at)
    {
        let length = windows::minimum(shape, guards, loan, subtract, reserve)?.length;
        shape.row_origin(limit, subtract, |v, _| v == length)?;
        (length, reserve)
    } else {
        let length = windows::minimum(shape, guards, loan, body.initialize(), 0)?.length;
        bounded(rows, Place::value(guard.upper, guard.comparison), length)?;
        (length, 0)
    };
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == loan)?;
    let bytes = dag.row_length(port, CompactPortKind::U8)?;
    let active = dag.with_constant(WorkOp::SaturatingSubtract, bytes, reserve)?;
    let scope = WriterScope {
        source: id,
        header: body.header(),
        latch: body.latch(),
        parent: body.parent(),
        active,
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    };
    let mut proof = Seek {
        public: loan,
        length,
        limit: guard.upper,
        cursor,
        room: reserve.checked_add(1)?,
        lookahead: None,
        guard,
        scope,
        reads: BTreeMap::new(),
    };
    proof.collect_reads(shape, guards);
    Some(proof)
}

impl Seek {
    pub(super) fn deferred_from(&self) -> Option<u32> {
        Some(self.lookahead.as_ref()?.source)
    }

    fn collect_reads(&mut self, shape: &Shape<'_, '_>, guards: &Guards) {
        let id = self.scope.source;
        for (i, block) in shape.plan().blocks().iter().enumerate() {
            let Some(scope) = block.iteration() else {
                continue;
            };
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            if template.primitive() != Primitive::MatrixScalarAccess
                || shape.kind(*output) != Some(Kind::U8)
            {
                continue;
            }
            let &[row, selector] = operands.as_ref() else {
                continue;
            };
            let at = i as Site;
            let access = if scope == id {
                self.direct(shape, guards, selector, at)
            } else if let Loop::Tail(child) = &shape.plan().iterations()[scope as usize]
                && child.parent() == Some(id)
            {
                self.linked(shape, guards, child, selector, at)
                    .or_else(|| self.ending(shape, guards, child, selector, at))
            } else {
                None
            };
            if let Some(access) = access
                && shape.borrowed_row(row, at) == Some(self.public)
            {
                self.reads.insert(at, access);
            }
        }
    }

    pub(super) fn active(&self, shape: &Shape<'_, '_>, guards: &Guards, at: Site) -> Option<Guard> {
        if self.lookahead.is_some() {
            return self.guard.reaches(shape, at).then_some(self.guard);
        }
        guards.within(Some(self.scope.source)).find(|g| {
            g.lower == self.cursor && g.upper == self.limit && g.strict && g.reaches(shape, at)
        })
    }

    pub(super) fn ending_proved(&self, shape: &Shape<'_, '_>, child: u32) -> bool {
        self.reads.iter().any(|(&at, access)| shape.scope(at)==Some(child) && access.ending.is_some()
            && access.bound.minimum(shape, access.bound.upper).is_some_and(|width|width>=8))
    }

    pub(super) fn remaining(&self, shape: &Shape<'_, '_>, available: Value, at: Site) -> bool {
        let Some([end, position]) = binary(shape, available, Op::U64WrappingSub, at) else {
            return false;
        };
        if let Some(lazy) = &self.lookahead {
            return end == lazy.remaining && shape.u64(position) == Some(1);
        }
        position == self.cursor && shape.row_origin(end, at, |v, _| v == self.length).is_some()
    }

    fn direct(
        &self,
        shape: &Shape<'_, '_>,
        guards: &Guards,
        selector: Value,
        at: Site,
    ) -> Option<Access> {
        if let Some(lazy) = &self.lookahead
            && let Loop::Tail(body) = &shape.plan().iterations()[self.scope.source as usize]
            && let Some(byte) = lazy.deferred_byte(shape, body, selector, at)
        {
            return Some(byte);
        }
        let offset = repeat_scan::offset(shape, selector, self.cursor, at)?;
        if offset == 0 {
            return None;
        }
        let mut bound = self.active(shape, guards, at)?;
        if offset > self.room {
            bound = guards.within(shape.scope(at)).find(|g| {
                self.remaining(shape, g.upper, g.comparison)
                    && g.minimum(shape, g.upper).is_some_and(|n| n >= offset)
                    && g.reaches(shape, at)
            })?;
        }
        Some(Access {
            offset,
            bound,
            linked: None,
            ending: None,
        })
    }

    fn linked(
        &self,
        shape: &Shape<'_, '_>,
        guards: &Guards,
        body: &Tail,
        selector: Value,
        at: Site,
    ) -> Option<Access> {
        shape.tail_geometry(shape.scope(at)?, body)?;
        let init = body.initialize();
        let bound = self.active(shape, guards, init)?;
        let seed = shape.pack(body.seed(), init)?;
        guards.within(shape.scope(at)).find_map(|before| {
            let lane = shape.lane(body.carrier(), before.upper)?;
            if !shape.invariant_lane(body, lane)
                || *seed.get(lane as usize)? != self.cursor
                || !before.reaches(shape, at)
            {
                return None;
            }
            let node = before.lower;
            let positive = guards
                .within(shape.scope(at))
                .find(|g| g.strict && g.upper == node && g.reaches(shape, at))?;
            let (current, offset, used) = address(shape, selector, at)?;
            let [value, one] = binary(shape, current, Op::U64WrappingSub, used)?;
            (value == node && shape.u64(one) == Some(1) && offset > 0 && offset <= self.room)
                .then_some(Access {
                    offset,
                    bound,
                    linked: Some([positive, before]),
                    ending: None,
                })
        })
    }
}

pub(super) fn address(shape: &Shape<'_, '_>, selector: Value, at: Site) -> Option<(Value, u64, Site)> {
    let mut current = selector;
    let mut used = at;
    while let Some([base, constant]) = binary(shape, current, Op::U64Add, used)
        .or_else(|| binary(shape, current, Op::U64WrappingAdd, used))
    {
        if shape.u64(constant).is_none() {
            break;
        }
        used = shape.site(current)?;
        current = base;
    }
    let offset = repeat_scan::offset(shape, selector, current, at)?;
    Some((current, offset, used))
}
