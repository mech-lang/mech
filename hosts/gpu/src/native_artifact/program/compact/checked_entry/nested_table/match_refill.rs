//! Bound both block history refills and their common final key loop.

use super::super::{
    latest_write::{Place, Resolver},
    match_blocks::Geometry,
    repeat_scan::offset,
    scanned_cursor::induction::resources::scan_rows,
};
use super::{
    Action, ActionProof, Backing, Branch, CompactPortKind, Loop, Missing, Op, Primitive, Region,
    RowFact, RowVersion, Scalar, Shape, Site, Tail, Term, Value, VisitDomain, WorkDag, WriterScope,
    backing_requests, binary, cover_actions, header_runs::branches, match_history_seed,
    one_operation, operation, record, row_fact, row_kind, screening_anchors, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op as WorkOp};
use serde::Serialize;
use std::collections::BTreeMap;

const INTERVAL: &str = "history refill needs the current clipped lookback interval";
const GROUP: &str = "history refill needs a complete readable group and its current carry";
const TAIL: &str = "history refill must finish with its current guarded key loop";
const ROW: &str = "history refill needs the current initialized hash row and selector";
const READ: &str = "history refill byte read must use its current proved window";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    interval: Interval,
    incoming: scan_rows::Proof,
    selected: Arm,
    dense: Arm,
    pub(super) joined: RowFact,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

#[derive(Clone, Copy, Serialize)]
struct Interval {
    guard: Site,
    choice: Site,
    start: Value,
    stop: Value,
    input_length: Value,
    hash_width: Value,
    lookback: u64,
    maximum_bytes: Expr,
}

#[derive(Serialize)]
struct Arm {
    group: u32,
    tail: u32,
    stride: u64,
    reserve: u64,
    grouped_end: RowVersion,
    activation: Site,
    terminal_activation: Site,
    returned: RowFact,
    tail_returned: RowFact,
    maximum_tail_steps: u64,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    geometry: &Geometry,
    history: &match_history_seed::Certificate,
) -> Result<Certificate, Missing> {
    let bad = (geometry.header, INTERVAL);
    let owner = geometry.iteration;
    let caller = tail(shape, owner).ok_or(bad)?;
    if history.caller != owner || !shape.invariant_lane(caller, 0) {
        return Err(bad);
    }
    let (mut interval, test) = interval(shape, dag, geometry, caller).ok_or(bad)?;
    let [(selected_id, selected), (dense_id, dense)] =
        refill_arms(shape, owner, interval.guard).ok_or((interval.guard, INTERVAL))?;
    let (choice, choice_test) = branches(shape, owner)
        .find(|&(site, _)| {
            shape.true_edge_precedes(interval.guard, site)
                && shape.true_edge_precedes(site, selected.initialize())
                && shape.branch_edge_precedes(site, false, dense.initialize())
        })
        .ok_or((interval.guard, INTERVAL))?;
    interval.choice = choice;
    let selected_seed = group_seed(shape, caller, selected, interval, 8)?;
    let dense_seed = group_seed(shape, caller, dense, interval, 4)?;
    let missing = (selected.initialize(), ROW);
    if selected_seed.history != dense_seed.history || history.maximum_slots() > 1 << 32 {
        return Err(missing);
    }
    let current = selected_seed.history;
    let incoming = scan_rows::from_seed(
        dag,
        shape,
        version(current, selected.initialize()),
        history.history,
    )
    .ok_or(missing)?;
    let (selected_at, inner) =
        one_copy(shape, selected.result(), selected.exit()).ok_or(missing)?;
    let (join_at, inner) = join(
        shape,
        selected_at,
        inner,
        choice,
        choice_test,
        selected.result(),
        dense.result(),
    )
    .ok_or((choice, ROW))?;
    let (refilled_at, output) = one_copy(shape, inner, join_at).ok_or((choice, ROW))?;
    let (join_at, output) = join(
        shape,
        refilled_at,
        output,
        interval.guard,
        test,
        inner,
        current,
    )
    .ok_or((interval.guard, ROW))?;
    let (dense_at, merged) = one_copy(shape, dense.result(), dense.exit()).ok_or(missing)?;
    if merged != inner || shape.scope(dense_at) != Some(owner) {
        return Err(missing);
    }

    let premises = Refilling {
        interval,
        rows: HistoryRows::derive(dag, geometry.input, incoming.row).ok_or(missing)?,
    };
    let mut actions = BTreeMap::new();
    let mut scopes = Vec::new();
    let selected = prove_arm(
        shape,
        dag,
        selected_id,
        selected,
        selected_seed,
        premises,
        &mut actions,
        &mut scopes,
    )?;
    let dense = prove_arm(
        shape,
        dag,
        dense_id,
        dense,
        dense_seed,
        premises,
        &mut actions,
        &mut scopes,
    )?;
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[selected_id, dense_id])),
        &mut actions,
    )?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        interval,
        incoming,
        selected,
        dense,
        joined: premises.rows.row(output, join_at),
        scopes,
        actions,
        backing,
    })
}

fn interval(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    geometry: &Geometry,
    caller: &Tail,
) -> Option<(Interval, Value)> {
    let owner = geometry.iteration;
    let (guard, test, start, lookback) = branches(shape, owner).find_map(|(guard, test)| {
        let [_, before] = binary(shape, test, Op::BoolAnd, guard)?;
        let [start, stop] = binary(shape, before, Op::U64Lt, guard)?;
        let (clamp, compare, [oldest, indexed]) = shape.boolean_selection(start, guard)?;
        let [origin, delta] = binary(shape, oldest, Op::U64Sub, clamp)?;
        let (begin, lookback, _) = shape.clipped_limit(delta, Some(owner), shape.site(oldest)?)?;
        (stop == geometry.begin
            && begin == stop
            && origin == stop
            && lookback != 0
            && shape.lane(caller.carrier(), indexed) == Some(8)
            && binary(shape, compare, Op::U64Lt, clamp) == Some([indexed, oldest]))
        .then_some((guard, test, start, lookback))
    })?;
    let hash_width = fields::<11>(shape, owner, caller)?[10];
    let n = geometry.input.extent.exact?;
    let lookback_limit = dag.constant(lookback);
    let maximum_bytes = dag.binary(WorkOp::Minimum, n, lookback_limit)?;
    Some((
        Interval {
            guard,
            choice: guard,
            start,
            stop: geometry.begin,
            input_length: geometry.length,
            hash_width,
            lookback,
            maximum_bytes,
        },
        test,
    ))
}

fn refill_arms<'p>(shape: &Shape<'_, 'p>, owner: u32, guard: Site) -> Option<[(u32, &'p Tail); 2]> {
    let mut arms = [None, None];
    for (id, loop_) in shape.plan().iterations().iter().enumerate() {
        let Loop::Tail(tail) = loop_ else { continue };
        if tail.parent() != Some(owner)
            || row_kind(shape, tail.result()) != Some(CompactPortKind::U64Row)
            || !shape.true_edge_precedes(guard, tail.initialize())
        {
            continue;
        }
        let index = match shape.pack(tail.seed(), tail.initialize())?.len() {
            9 => 0,
            7 => 1,
            _ => return None,
        };
        if arms[index].replace((id as u32, tail)).is_some() {
            return None;
        }
    }
    let [selected, dense] = arms;
    Some([selected?, dense?])
}

#[derive(Clone, Copy)]
struct GroupSeed {
    history: Value,
    end: RowVersion,
    stride: u64,
    reserve: u64,
}

fn group_seed(
    shape: &Shape<'_, '_>,
    caller: &Tail,
    tail: &Tail,
    span: Interval,
    stride: u64,
) -> Result<GroupSeed, Missing> {
    let init = tail.initialize();
    let bad = (init, GROUP);
    let seed = shape.pack(tail.seed(), init).ok_or(bad)?;
    let &[history, input, start, end, stop, length, width, ..] = seed else {
        return Err(bad);
    };
    let [origin, grouped] = binary(shape, end, Op::U64Add, init).ok_or(bad)?;
    let [count, mask] = binary(shape, grouped, Op::U64BitAnd, init).ok_or(bad)?;
    let [clipped, first] = binary(shape, count, Op::U64Sub, init).ok_or(bad)?;
    let [full_stop, readable] = minimum(shape, clipped, init).ok_or(bad)?;
    let [measured, slack] = binary(shape, readable, Op::U64Sub, init).ok_or(bad)?;
    let (remaining, reserve, _) = shape.clipped_limit(slack, tail.parent(), init).ok_or(bad)?;
    if [
        start, origin, stop, full_stop, length, measured, remaining, width,
    ] != [
        span.start,
        span.start,
        span.stop,
        span.stop,
        span.input_length,
        span.input_length,
        span.input_length,
        span.hash_width,
    ] || minimum(shape, first, init) != Some([clipped, start])
        || shape.u64(mask) != Some(!(stride - 1))
        || reserve < if stride == 8 { 3 } else { 4 }
        || (stride == 8 && shape.u64(seed[8]) != Some(0))
        || !shape.same_row(caller.carrier(), 4, history, init)
        || !shape.same_row(caller.carrier(), 0, input, init)
    {
        return Err(bad);
    }
    Ok(GroupSeed {
        history,
        end: version(end, shape.site(end).ok_or(bad)?),
        stride,
        reserve,
    })
}

fn minimum(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<[Value; 2]> {
    let (guard, condition, sides) = shape.boolean_selection(value, at)?;
    (binary(shape, condition, Op::U64Lt, guard)? == sides).then_some(sides)
}

fn fields<const N: usize>(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<[Value; N]> {
    let mut fields = [None; N];
    for &(_, value) in shape.facts.direct_action_outputs() {
        if shape.site(value).and_then(|site| shape.scope(site)) == Some(id)
            && let Some(index) = shape.lane(tail.carrier(), value)
            && fields.get_mut(index as usize)?.replace(value).is_some()
        {
            return None;
        }
    }
    fields
        .into_iter()
        .collect::<Option<Vec<_>>>()?
        .try_into()
        .ok()
}

fn one_copy(shape: &Shape<'_, '_>, row: Value, from: Site) -> Option<(Site, Value)> {
    let mut uses = shape.first_uses(row, from).into_iter();
    let at = uses.next()?;
    if uses.next().is_some() {
        return None;
    }
    let Action::Scalar(Scalar::Copy { source, output }) = shape.action(at) else {
        return None;
    };
    (*source == row && shape.definition_precedes(from, at)).then_some((at, *output))
}

fn join(
    shape: &Shape<'_, '_>,
    copy: Site,
    value: Value,
    branch: Site,
    test: Value,
    when_true: Value,
    when_false: Value,
) -> Option<(Site, Value)> {
    let Term::Scalar(Branch::Jump(join)) = shape.term(copy) else {
        return None;
    };
    let (entry, [(yes, _), (no, _)]) = shape.values_selected_by(value, test, join)?;
    (entry == branch && [yes, no] == [when_true, when_false]).then_some((join, value))
}

#[derive(Clone, Copy)]
struct Refilling {
    interval: Interval,
    rows: HistoryRows,
}

#[derive(Clone, Copy)]
pub(super) struct HistoryRows {
    input: RowFact,
    history: RowFact,
    slots: Expr,
    copy_bytes: Expr,
}

impl HistoryRows {
    pub(super) fn derive(dag: &mut WorkDag, input: RowFact, history: RowFact) -> Option<Self> {
        if input.kind != CompactPortKind::U8 || history.kind != CompactPortKind::U64Row {
            return None;
        }
        let slots = history.extent.exact?;
        let element = dag.constant(8);
        let copy_bytes = dag.binary(WorkOp::Multiply, slots, element)?;
        Some(Self {
            input,
            history,
            slots,
            copy_bytes,
        })
    }

    pub(super) fn row(self, value: Value, at: Site) -> RowFact {
        row_fact(value, at, CompactPortKind::U64Row, self.history.extent)
    }

    pub(super) fn record_replace(
        self,
        site: Site,
        [row, result, selector]: [Value; 3],
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<(), Missing> {
        record(
            actions,
            site,
            ActionProof::ReplaceWithinExtent {
                row: self.row(row, site),
                result: self.row(result, site),
                selector,
                maximum_selector: self.slots,
                copy_bytes: self.copy_bytes,
            },
        )
    }
}

#[derive(Clone, Copy)]
pub(super) struct Window {
    pub(super) row: Value,
    pub(super) base: Value,
    pub(super) slots: u64,
    pub(super) guard: Site,
    pub(super) taken: bool,
}

fn prove_arm(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    id: u32,
    outer: &Tail,
    seed: GroupSeed,
    source: Refilling,
    actions: &mut BTreeMap<Site, ActionProof>,
    scopes: &mut Vec<WriterScope>,
) -> Result<Arm, Missing> {
    let bag = (outer.header(), GROUP);
    shape.tail_geometry(id, outer).ok_or(bag)?;
    let latch = outer.latch();
    let [row, input, position, end, stop, length, width] =
        group_fields(shape, id, outer, seed.stride).ok_or(bag)?;
    let next = shape.pack(outer.next(), latch).ok_or(bag)?;
    let resolve = Resolver::new(shape);
    let terminal = resolve.resolve(Place::value(outer.returned(), outer.finish()));
    let &(child, tail) = resolve
        .tails
        .get(&terminal.value.get())
        .ok_or((outer.finish(), TAIL))?;
    shape
        .tail_geometry(child, tail)
        .ok_or((tail.header(), TAIL))?;
    let child_at = tail.initialize();
    let (continuation, more) = branches(shape, id)
        .find(|&(site, test)| {
            binary(shape, test, Op::U64Lt, site) == Some([position, end])
                && shape.true_edge_precedes(site, latch)
                && shape.branch_edge_precedes(site, false, child_at)
        })
        .ok_or(bag)?;
    if ![1, 3, 4, 5, 6]
        .into_iter()
        .all(|lane| shape.invariant_lane(outer, lane))
        || tail.parent() != Some(id)
        || !terminal.fields.is_empty()
        || !shape.definition_precedes(tail.exit(), terminal.at)
        || shape.pack(tail.seed(), child_at)
            != Some(&[next[0], input, position, stop, length, width])
        || !shape.definition_precedes(tail.exit(), outer.finish())
    {
        return Err((continuation, TAIL));
    }

    let (word_guard, marks) = if seed.stride == 8 {
        let lane =
            screening_anchors::pending_lanes(shape, outer, more, [position, next[2], next[8]], 8)
                .filter(|_| shape.invariant_lane(outer, 7))
                .ok_or((latch, GROUP))?;
        let (guard, selected, [taken, unchanged]) =
            shape.boolean_selection(next[0], latch).ok_or(bag)?;
        let [marked, zero] = binary(shape, selected, Op::U64Ne, guard).ok_or(bag)?;
        let site = one_operation(shape, id, Primitive::MatrixIndexedReplace).ok_or(bag)?;
        let effect = replace(shape, site, width, source.rows, actions)?;
        if marked != lane.lanes
            || shape.u64(zero) != Some(0)
            || unchanged != row
            || !shape.true_edge_precedes(lane.more_guard, lane.pending_guard)
            || shape
                .values_selected_by(next[0], selected, child_at)
                .map(|(_, [yes, no])| [yes.0, no.0])
                != Some([taken, row])
            || (effect.old, effect.new) != (row, taken)
            || !shape.true_edge_precedes(guard, site)
            || screening_anchors::selected_position(
                shape,
                effect.position,
                position,
                lane.lanes,
                site,
            )
            .is_none()
        {
            return Err((site, ROW));
        }
        read_window(
            shape,
            id,
            Window {
                row: input,
                base: effect.position,
                slots: 4,
                guard,
                taken: true,
            },
            source.rows,
            actions,
        )?;
        (
            Window {
                row: input,
                base: position,
                slots: 8,
                guard: lane.pending_guard,
                taken: false,
            },
            u64::from(lane.lane_mask.count_ones()),
        )
    } else {
        let (guard, [(active, used), (same, _)]) =
            shape.values_selected_by(next[0], more, latch).ok_or(bag)?;
        if same != row
            || offset(shape, next[2], position, latch) != Some(4)
            || shape
                .values_selected_by(next[0], more, child_at)
                .map(|(_, [yes, no])| [yes.0, no.0])
                != Some([active, row])
        {
            return Err((latch, GROUP));
        }
        dense_writes(
            shape,
            guard,
            [row, active, position, width],
            used,
            source.rows,
            actions,
        )?;
        (
            Window {
                row: input,
                base: position,
                slots: 8,
                guard,
                taken: true,
            },
            1,
        )
    };
    read_window(shape, id, word_guard, source.rows, actions)?;

    // The terminal uses a three-byte reserve. The group may leave one partial
    // group plus any difference between the two reserves.
    let tail_steps = (seed.stride - 1)
        .checked_add(seed.reserve.saturating_sub(3))
        .ok_or(bag)?;
    let per_group = dag.constant(marks);
    let group_count = dag
        .with_constant(
            WorkOp::FloorDivide,
            source.interval.maximum_bytes,
            seed.stride,
        )
        .ok_or(bag)?;
    let active = dag
        .binary(WorkOp::Multiply, group_count, per_group)
        .ok_or(bag)?;
    scopes.push(scope(dag, active, id, outer));
    let tail_returned = finish_keys(shape, child, tail, source.rows, actions)?;
    let tail_limit = dag.constant(tail_steps);
    let tail_active = dag
        .binary(WorkOp::Minimum, source.interval.maximum_bytes, tail_limit)
        .ok_or(bag)?;
    scopes.push(scope(dag, tail_active, child, tail));

    Ok(Arm {
        group: id,
        tail: child,
        stride: seed.stride,
        reserve: seed.reserve,
        grouped_end: seed.end,
        activation: outer.initialize(),
        terminal_activation: child_at,
        returned: source.rows.row(outer.result(), outer.exit()),
        tail_returned,
        maximum_tail_steps: tail_steps,
    })
}

fn group_fields(shape: &Shape<'_, '_>, id: u32, tail: &Tail, stride: u64) -> Option<[Value; 7]> {
    if stride == 8 {
        let [row, input, position, end, stop, length, bits, _, _] = fields::<9>(shape, id, tail)?;
        Some([row, input, position, end, stop, length, bits])
    } else {
        fields::<7>(shape, id, tail)
    }
}

#[derive(Clone, Copy)]
struct Replacement {
    old: Value,
    new: Value,
    position: Value,
}

fn replace(
    shape: &Shape<'_, '_>,
    site: Site,
    hash_width: Value,
    proof: HistoryRows,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<Replacement, Missing> {
    let bad = (site, ROW);
    let ([row, payload, selector], new) =
        operation(shape, site, Primitive::MatrixIndexedReplace).ok_or(bad)?;
    let [hash, one] = binary(shape, selector, Op::U64WrappingAdd, site)
        .or_else(|| binary(shape, selector, Op::U64Add, site))
        .ok_or(bad)?;
    let [mixed, shift] = binary(shape, hash, Op::U64ShrWrap, site).ok_or(bad)?;
    let [_, mask] = binary(shape, mixed, Op::U64BitAnd, site).ok_or(bad)?;
    let [bits, width] = binary(shape, shift, Op::U64WrappingSub, site).ok_or(bad)?;
    let [_, packed_position] = binary(shape, payload, Op::U64BitOr, site).ok_or(bad)?;
    let [position, low_mask] = binary(shape, packed_position, Op::U64BitAnd, site).ok_or(bad)?;
    // A 32-bit mixed word shifted by 32 minus the invariant hash width is
    // strictly below the same power of two that initialized the carried row.
    if row_kind(shape, row) != Some(CompactPortKind::U64Row)
        || shape.u64(one) != Some(1)
        || shape.u64(bits) != Some(32)
        || width != hash_width
        || shape
            .u64(mask)
            .filter(|&n| n <= u64::from(u32::MAX))
            .is_none()
        || shape.u64(low_mask) != Some(u64::from(u32::MAX))
    {
        return Err(bad);
    }
    proof.record_replace(site, [row, new, selector], actions)?;
    Ok(Replacement {
        old: row,
        new,
        position,
    })
}

fn dense_writes(
    shape: &Shape<'_, '_>,
    outside: Site,
    [old, new, position, width]: [Value; 4],
    at: Site,
    proof: HistoryRows,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    let mut current = new;
    let mut used_at = at;
    for index in (0..4).rev() {
        let (gate, prior) = if index == 0 {
            (None, None)
        } else {
            let (gate, pred, [written, previous]) = shape
                .boolean_selection(current, used_at)
                .ok_or((used_at, ROW))?;
            let [count, threshold] = binary(shape, pred, Op::U64Ge, gate).ok_or((gate, ROW))?;
            if shape.u64(count) != Some(4) || shape.u64(threshold) != Some(index + 1) {
                return Err((gate, ROW));
            }
            current = written;
            (Some(gate), Some(previous))
        };
        let site = shape.site(current).ok_or((used_at, ROW))?;
        let effect = replace(shape, site, width, proof, actions)?;
        if effect.new != current
            || !shape.true_edge_precedes(outside, site)
            || gate.is_some_and(|gate| !shape.true_edge_precedes(gate, site))
            || prior.is_some_and(|prior| effect.old != prior)
            || offset(shape, effect.position, position, site) != Some(index)
        {
            return Err((site, ROW));
        }
        current = effect.old;
        used_at = site;
    }
    (current == old).then_some(()).ok_or((at, ROW))
}

pub(super) fn finish_keys(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    source: HistoryRows,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<RowFact, Missing> {
    let at = tail.header();
    let bad = (at, TAIL);
    let [row, input, position, limit, length, width] = fields::<6>(shape, id, tail).ok_or(bad)?;
    let latch = tail.latch();
    let next = shape.pack(tail.next(), latch).ok_or(bad)?;
    let (guard, more) = branches(shape, id)
        .find(|&(site, _)| {
            shape.true_edge_precedes(site, latch)
                && shape.branch_edge_precedes(site, false, tail.finish())
        })
        .ok_or(bad)?;
    let [before, remains] = binary(shape, more, Op::BoolAnd, guard).ok_or(bad)?;
    let [three, remainder] = binary(shape, remains, Op::U64Lt, guard).ok_or(bad)?;
    if binary(shape, before, Op::U64Lt, guard) != Some([position, limit])
        || binary(shape, remainder, Op::U64WrappingSub, guard) != Some([length, position])
        || shape.u64(three) != Some(3)
        || offset(shape, next[2], position, latch) != Some(1)
        || ![1, 3, 4, 5]
            .into_iter()
            .all(|lane| shape.invariant_lane(tail, lane))
    {
        return Err(bad);
    }
    let (entered, [(changed, _), (unchanged, _)]) =
        shape.values_selected_by(next[0], more, latch).ok_or(bad)?;
    let write = one_operation(shape, id, Primitive::MatrixIndexedReplace).ok_or(bad)?;
    let update = replace(shape, write, width, source, actions)?;
    let resolve = Resolver::new(shape);
    let returned = resolve.resolve(Place::value(tail.returned(), tail.finish()));
    if (update.old, update.new, update.position) != (row, changed, position)
        || unchanged != row
        || !shape.true_edge_precedes(entered, write)
        || returned.value != next[0]
        || !returned.fields.is_empty()
        || shape
            .values_selected_by(next[0], more, returned.at)
            .map(|(_, [yes, no])| [yes.0, no.0])
            != Some([changed, row])
    {
        return Err((write, TAIL));
    }
    read_window(
        shape,
        id,
        Window {
            row: input,
            base: position,
            slots: 4,
            guard: entered,
            taken: true,
        },
        source,
        actions,
    )?;
    Ok(source.row(tail.result(), tail.exit()))
}

pub(super) fn read_window(
    shape: &Shape<'_, '_>,
    id: u32,
    window: Window,
    source: HistoryRows,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    let mut found = 0_u64;
    for (at, block) in shape.plan().blocks().iter().enumerate() {
        let at = at as Site;
        if block.iteration() != Some(id)
            || !shape.branch_edge_precedes(window.guard, window.taken, at)
        {
            continue;
        }
        let Some(([row, selector], value)) = operation(shape, at, Primitive::MatrixScalarAccess)
        else {
            continue;
        };
        let one = offset(shape, selector, window.base, at).ok_or((at, READ))?;
        if row != window.row || !(1..=window.slots).contains(&one) {
            return Err((at, READ));
        }
        let bit = 1 << (one - 1);
        if found & bit != 0 {
            return Err((at, READ));
        }
        found |= bit;
        record(
            actions,
            at,
            ActionProof::SpanRead {
                row: row_fact(row, at, CompactPortKind::U8, source.input.extent),
                result: version(value, at),
                selector,
                word: window.base,
                one_based_offset: one,
                guard: window.guard,
                guard_taken: window.taken,
            },
        )?;
    }
    (found == (1 << window.slots) - 1)
        .then_some(())
        .ok_or((window.guard, READ))
}

fn scope(dag: &mut WorkDag, active: Expr, id: u32, tail: &Tail) -> WriterScope {
    WriterScope {
        source: id,
        header: tail.header(),
        latch: tail.latch(),
        parent: tail.parent(),
        active,
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    }
}
