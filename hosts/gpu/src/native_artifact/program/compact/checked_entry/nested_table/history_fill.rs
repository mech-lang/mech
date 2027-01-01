//! Index the next aligned interval, with a clipped final fill. Each
//! nonterminal fence is a different positive multiple of the tile width.
//! The word and prefix loads use the reserve beyond that same fence.
use super::super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::super::{
    CompactPortKind, Kind,
    match_blocks::project,
    reduced_literal_entry::ActionProof,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Action, Guard, Guards, Loop, Op, Primitive, Shape, Site, Tail, Value, binary, index,
    interval::Interval, repeat_scan,
};
use crate::native_artifact::program::compact_invocation::production_work::{Op as WorkOp, WorkDag};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Fill {
    pub(super) port: usize,
    public: Value,
    length: Value,
    begin: Value,
    pub(super) stop: Value,
    request: Value,
    pub(super) reserve: u64,
    pub(super) width: u64,
    entry: [Guard; 2],
    pub(super) continuation: Guard,
    grouped: Guard,
    pub(super) tail: Guard,
    pub(in super::super) scopes: [WriterScope; 2],
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

impl Fill {
    // Once the caller carries this exact history across all blocks,
    // every fill advances to a new aligned fence or to the final cut.
    // Each complete visit consumes a disjoint interval. Even counting
    // every fence as a possible return, there is only one final cut.
    pub(in super::super) fn whole_call(&self, dag: &mut WorkDag) -> Option<[WriterScope; 2]> {
        let [outer, group] = self.scopes;
        let one = dag.constant(1);
        let terminals = dag.binary(WorkOp::Add, outer.active, one)?;
        let bytes = dag.row_length(self.port, CompactPortKind::U8)?;
        Some([
            WriterScope { terminal: terminals, domain: VisitDomain::WholeCall, ..outer },
            WriterScope { active: bytes, terminal: terminals, domain: VisitDomain::WholeCall, ..group },
        ])
    }
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    intervals: &BTreeMap<u32, Interval>,
) -> BTreeMap<u32, Fill> {
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(i, cycle)| {
            let Loop::Tail(inner) = cycle else {
                return None;
            };
            let id = inner.parent()?;
            let Loop::Tail(outer) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            let fill = prove(shape, guards, dag, intervals, id, outer, i as u32, inner)?;
            Some((id, fill))
        })
        .collect()
}

pub(super) fn saturating_sub(shape: &Shape<'_, '_>, value: Value, amount: u64, at: Site) -> Option<Value> {
    let (source, bound) = saturating_difference(shape, value, at)?;
    (amount == bound).then_some(source)
}

pub(super) fn saturating_difference(
    shape: &Shape<'_, '_>,
    value: Value,
    at: Site,
) -> Option<(Value, u64)> {
    let (edge, test, [(zero, _), (difference, used)]) = shape.conditional_copies(value, at)?;
    let [a, b] = binary(shape, test, Op::U64Lt, edge)?;
    (shape.u64(zero) == Some(0) && binary(shape, difference, Op::U64Sub, used) == Some([a, b]))
        .then_some((a, shape.u64(b)?))
}

// On the block edge the request is capped at saturating_sub(last,1)
// and last is strictly positive. On a lookahead edge, a successful
// checked subtraction and the minimum establish the remaining room.
fn room(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    request: Value,
    end: Value,
    reserve: u64,
    init: Site,
) -> Option<Guard> {
    let (edge, test, [wanted, cap]) = shape.boolean_selection(request, init)?;
    if binary(shape, test, Op::U64Lt, edge)? != [wanted, cap] {
        return None;
    }
    let last = saturating_sub(shape, cap, 1, edge)?;
    if saturating_sub(shape, last, reserve, edge)? != end {
        return None;
    }
    guards
        .within(shape.scope(init))
        .find(|g| g.upper == last && g.strict && g.reaches(shape, init))
}

fn remaining(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    request: Value,
    end: Value,
    reserve: u64,
    init: Site,
) -> Option<Guard> {
    guards.within(shape.scope(init)).find(|g| {
        if !g.minimum(shape, g.upper).is_some_and(|n| n > reserve) || !g.reaches(shape, init) {
            return false;
        }
        let Some((available, _, clip)) =
            shape.clipped_limit(g.upper, shape.scope(init), g.comparison)
        else {
            return false;
        };
        binary(shape, available, Op::U64Sub, clip) == Some([end, request])
    })
}

fn prove(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    intervals: &BTreeMap<u32, Interval>,
    id: u32,
    outer: &Tail,
    child: u32,
    inner: &Tail,
) -> Option<Fill> {
    let init = outer.initialize();
    let fill = inner.initialize();
    let latch = outer.latch();
    let &[_, _, start, loan, request, end] = shape.pack(outer.seed(), init)? else {
        return None;
    };
    let &[_, _, input, begin, stop] = shape.pack(inner.seed(), fill)? else {
        return None;
    };
    let (clip, test, [fence, upper]) = shape.boolean_selection(stop, fill)?;
    if binary(shape, test, Op::U64Lt, clip)? != [fence, upper] {
        return None;
    }
    let width = index::aligned_fence(shape, fence, begin, clip)?;
    let [length, reserve] = binary(shape, upper, Op::U64WrappingSub, clip)?;
    let reserve = shape.u64(reserve)?;
    let public = shape.borrowed_row(loan, init)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == public)?;
    let bound = intervals.values().find(|proof| {
        proof.port == port
            && shape
                .row_origin(end, init, |v, at| {
                    shape
                        .boolean_selection(v, at)
                        .is_some_and(|(_, test, arms)| {
                            test == proof.selected && arms == [proof.begin, proof.length]
                        })
                })
                .is_some()
    })?;
    let &[_, _, through, _, position, _] = shape.pack(outer.next(), latch)? else {
        return None;
    };
    let (ready, field) = project(shape, through)?;
    if shape.pack(ready, shape.site(through)?)?.get(field) != Some(&stop)
        || shape.lane(outer.carrier(), begin) != Some(2)
        || shape.lane(outer.carrier(), input) != Some(3)
        || shape.lane(outer.carrier(), position) != Some(4)
        || shape.lane(outer.carrier(), length) != Some(5)
        || ![3, 4, 5]
            .into_iter()
            .all(|lane| shape.invariant_lane(outer, lane))
        || shape.borrowed_row(input, fill) != Some(public)
    {
        return None;
    }
    shape.tail_geometry(id, outer)?;
    shape.tail_geometry(child, inner)?;
    let enough = room(shape, guards, request, end, reserve, init)
        .or_else(|| remaining(shape, guards, request, end, reserve, init))?;
    let enters = guards
        .within(outer.parent())
        .find(|g| g.lower == start && g.upper == request && g.reaches(shape, init))?;
    let continuation = guards
        .within(Some(id))
        .find(|g| g.lower == stop && g.upper == position && g.reaches(shape, latch))?;
    let &[_, _, _, next, limit] = shape.pack(inner.next(), inner.latch())? else {
        return None;
    };
    let [cursor, delta] = binary(shape, next, Op::U64WrappingAdd, inner.latch())?;
    let advance = shape.site(next)?;
    let (choice, test, [large, small]) = shape.boolean_selection(delta, shape.site(next)?)?;
    let [left, stride] = binary(shape, test, Op::U64Ge, choice)?;
    if shape.u64(stride)? == 0
        || large != stride
        || shape.u64(small) != Some(1)
        || shape.lane(inner.carrier(), cursor) != Some(3)
        || shape.lane(inner.carrier(), limit) != Some(4)
        || !shape.invariant_lane(inner, 4)
        || !shape.invariant_lane(inner, 2)
        || binary(shape, left, Op::U64WrappingSub, choice) != Some([limit, cursor])
    {
        return None;
    }
    let tail = guards.within(Some(child)).find(|g| {
        g.minimum(shape, left) == Some(1)
            && g.reaches(shape, inner.latch())
            && g.reaches(shape, advance)
    })?;
    let grouped = guards
        .within(Some(child))
        .find(|g| g.branch == choice && g.taken && g.upper == left)?;
    let n = dag.row_length(port, CompactPortKind::U8)?;
    let active = dag.with_constant(WorkOp::FloorDivide, n, width)?;
    let scopes = [
        WriterScope {
            source: id,
            header: outer.header(),
            latch,
            parent: outer.parent(),
            active,
            terminal: dag.constant(1),
            domain: VisitDomain::PerActivation,
        },
        WriterScope {
            source: child,
            header: inner.header(),
            latch: inner.latch(),
            parent: Some(id),
            active: dag.constant(width),
            terminal: dag.constant(1),
            domain: VisitDomain::PerActivation,
        },
    ];
    let mut actions = BTreeMap::new();
    for (i, block) in shape.plan().blocks().iter().enumerate() {
        if block.iteration() != Some(child) {
            continue;
        }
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
        let offset = repeat_scan::offset(shape, selector, cursor, at)?;
        if offset == 0
            || shape.borrowed_row(row, at) != Some(public)
            || !guards.within(Some(child)).any(|g| {
                g.minimum(shape, left)
                    .is_some_and(|n| n > 0 && n.saturating_add(reserve) >= offset)
                    && g.reaches(shape, at)
            })
        {
            return None;
        }
        let row = RowFact {
            row: RowVersion { value: row, at },
            kind: CompactPortKind::U8,
            extent: RowExtent {
                exact: Some(n),
                upper: n,
                minimum: 0,
                reservation: None,
            },
        };
        actions.insert(
            at,
            ActionProof::Read {
                row,
                result: RowVersion { value: *output, at },
                selector,
                length_guard: None,
            },
        );
    }
    Some(Fill {
        port,
        public,
        length: bound.length,
        begin,
        stop,
        request,
        reserve,
        width,
        entry: [enough, enters],
        continuation,
        grouped,
        tail,
        scopes,
        actions,
    })
}
