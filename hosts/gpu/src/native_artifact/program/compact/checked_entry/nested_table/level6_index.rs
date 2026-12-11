//! A grouped forward index consumes disjoint parts of one borrowed row.
//! A strict lookahead leaves at most one group for the unit-step tail.
//! An optional enclosing loop clips each group scan to the next epoch.
use super::super::{
    CompactPortKind,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Coverage, Guard, Guards, Loop, Op, Place, Primitive, Shape, Site, Step, Tail, Transport, Value,
    binary, lengths, operands_for, repeat_scan,
};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "level6_epoch_distances.rs"]
pub(in super::super) mod distances;
#[path = "level6_predecessors.rs"]
pub(in super::super) mod predecessors;

#[derive(Serialize)]
pub(in super::super) struct Scan {
    step: Step,
    guard: Guard,
    lookahead: u64,
    input: Expr,
    stop: Expr,
    reserve: u64,
    pub(in super::super) scope: WriterScope,
}

#[derive(Serialize)]
pub(in super::super) struct Access {
    guard: Guard,
    offset: u64,
    maximum_offset: u64,
}

impl Scan {
    pub(in super::super) fn access(
        &self,
        shape: &Shape<'_, '_>,
        guards: &Guards,
        length: Expr,
        selector: Value,
        at: Site,
    ) -> Option<Access> {
        // A link occupies one initialized slot per position before stop.
        // The loan contains the extra trailing bytes of the final key.
        let extra = if length == self.input {
            self.reserve
        } else if length == self.stop {
            0
        } else {
            return None;
        };
        let maximum_offset = self.lookahead.checked_add(1)?.checked_add(extra)?;
        let offset = repeat_scan::offset(shape, selector, self.step.cursor, at)?;
        if !(1..=maximum_offset).contains(&offset) {
            return None;
        }
        let guard = guards.within(shape.scope(at)).find(|other| {
            other.strict
                && other.lower == self.guard.lower
                && other.upper == self.guard.upper
                && other.reaches(shape, at)
        })?;
        Some(Access {
            guard,
            offset,
            maximum_offset,
        })
    }
}

fn advance(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    id: u32,
    tail: &Tail,
    grouped: bool,
) -> Option<(Step, Guard, Value)> {
    shape.tail_geometry(id, tail)?;
    let init = tail.initialize();
    let seed = shape.pack(tail.seed(), init)?;
    let next = shape.pack(tail.next(), tail.latch())?;
    next.iter().enumerate().find_map(|(lane, &value)| {
        let step = Step::derive(shape, tail, lane, value, *seed.get(lane)?)?;
        if step.decreasing || (step.stride > 1) != grouped {
            return None;
        }
        let lower = if grouped { value } else { step.cursor };
        guards.within(Some(id)).find_map(|g| {
            let limit = shape.lane(tail.carrier(), g.upper)?;
            if g.lower != lower
                || !g.strict
                || !g.taken
                || !g.reaches(shape, tail.latch())
                || !shape.invariant_lane(tail, limit)
                || shape.site(shape.branch(g.branch)?.0) != Some(g.comparison)
            {
                return None;
            }
            Some((step, g, *seed.get(limit as usize)?))
        })
    })
}

pub(super) fn aligned_fence(
    shape: &Shape<'_, '_>, fence: Value, position: Value, branch: Site,
) -> Option<u64> {
    let [base, size] = binary(shape, fence, Op::U64WrappingAdd, branch)?;
    let [old, mask] = binary(shape, base, Op::U64BitAnd, branch)?;
    let width = shape.u64(size)?;
    if old != position || !width.is_power_of_two() || shape.u64(mask)? != !(width - 1) {
        return None;
    }
    // Addressable lengths and the initial position fit below this ceiling.
    // An aligned fence is strictly greater than the cursor, even at a boundary.
    (isize::MAX as u64).checked_add(width)?;
    Some(width)
}

fn epoch(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    id: u32,
    init: Site,
    position: Value,
    limit: Value,
) -> Option<(Value, Site, u64)> {
    let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
        return None;
    };
    shape.tail_geometry(id, tail)?;
    if tail.parent().is_some() {
        return None;
    }
    let (branch, condition, [(fence, _), (stop, _)]) = shape.conditional_copies(limit, init)?;
    if binary(shape, condition, Op::U64Lt, branch)? != [fence, stop] {
        return None;
    }
    let width = aligned_fence(shape, fence, position, branch)?;
    let lane = shape.lane(tail.carrier(), position)? as usize;
    let end = shape.lane(tail.carrier(), stop)?;
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    if shape.u64(*seed.get(lane)?)? != 1
        || !shape.invariant_lane(tail, end)
        || shape.pack(tail.next(), tail.latch())?.get(lane) != Some(&limit)
        || !guards.within(Some(id)).any(|g| {
            g.lower == limit && g.upper == stop && g.strict && g.reaches(shape, tail.latch())
        })
    {
        return None;
    }
    Some((*seed.get(end as usize)?, tail.initialize(), width))
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    coverage: &mut Coverage,
) -> BTreeMap<u32, Scan> {
    let shape = rows.shape;
    let mut scans = BTreeMap::new();
    for (id, _) in coverage.uncovered(shape) {
        let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
            continue;
        };
        let Some(group) = tail.parent() else { continue };
        if coverage.covers(group) || coverage.covers(id) {
            continue;
        }
        let Loop::Tail(outer) = &shape.plan().iterations()[group as usize] else {
            continue;
        };
        let Some((unit, short, upper)) = advance(shape, guards, id, tail, false) else {
            continue;
        };
        let Some((word, more, limit)) = advance(shape, guards, group, outer, true) else {
            continue;
        };
        if unit.initial != word.cursor
            || upper != more.upper
            || !shape.branch_edge_precedes(more.branch, false, tail.initialize())
        {
            continue;
        }
        let Some((input, stop, reserve, epochs)) =
            bounds(rows, guards, dag, outer, word, limit, coverage)
        else {
            continue;
        };
        let Some(active) = dag.with_constant(WorkOp::FloorDivide, input, word.stride) else {
            continue;
        };
        let width = dag.constant(word.stride);
        let Some(leftovers) = dag.binary(WorkOp::Multiply, epochs, width) else {
            continue;
        };
        for (source, cursor, step, guard, lookahead, active) in [
            (group, outer, word, more, word.stride, active),
            (id, tail, unit, short, 0, leftovers),
        ] {
            let scope = WriterScope {
                source,
                parent: cursor.parent(),
                header: cursor.header(),
                latch: cursor.latch(),
                active,
                terminal: epochs,
                domain: VisitDomain::WholeCall,
            };
            coverage.include(shape, dag, [scope]);
            scans.insert(
                source,
                Scan {
                    step,
                    guard,
                    lookahead,
                    input,
                    stop,
                    reserve,
                    scope,
                },
            );
        }
    }
    scans
}

fn bounds(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    outer: &Tail,
    word: Step,
    limit: Value,
    coverage: &mut Coverage,
) -> Option<(Expr, Expr, u64, Expr)> {
    let shape = rows.shape;
    let init = outer.initialize();
    let (stop, at, epoch_width) = if let Some(parent) = outer.parent() {
        let (stop, at, width) = epoch(shape, guards, parent, init, word.initial, limit)?;
        (stop, at, Some(width))
    } else {
        shape.u64(word.initial)?;
        (limit, init, None)
    };
    let [length, reserve] = binary(shape, stop, Op::U64Sub, at)?;
    let reserve = shape.u64(reserve)?;
    let sources = rows.sources(Place::value(length, shape.site(stop)?))?;
    let [source] = sources.as_slice() else {
        return None;
    };
    let (measure, [loan]) =
        operands_for(shape, source.value, Primitive::SequenceLength, source.at)?;
    let public = shape.borrowed_row(loan, measure)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == public)?;
    // Reuse the exact same arithmetic and subtraction premise as the
    // filtered link initializer. A capacity request alone proves nothing.
    let (_, count) = lengths::count(rows, guards, dag, stop, at)?;
    let input = dag.row_length(port, CompactPortKind::U8)?;
    if count != dag.with_constant(WorkOp::SaturatingSubtract, input, reserve)? {
        return None;
    }
    let ceiling = shape.u64(word.initial).unwrap_or(0).max(isize::MAX as u64);
    ceiling.checked_add(word.stride)?.checked_add(reserve)?;
    let one = dag.constant(1);
    let epochs = if let (Some(parent), Some(width)) = (outer.parent(), epoch_width) {
        let entry = shape.plan().iterations()[parent as usize].as_ref();
        let active = dag.with_constant(WorkOp::FloorDivide, input, width)?;
        let scope = WriterScope {
            source: parent,
            parent: None,
            header: entry.header(),
            latch: entry.latch(),
            active,
            terminal: one,
            domain: VisitDomain::WholeCall,
        };
        coverage.include(shape, dag, [scope]);
        dag.binary(WorkOp::Add, active, one)?
    } else {
        one
    };
    Some((input, count, reserve, epochs))
}
