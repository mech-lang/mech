//! Source bounds for an eight-byte screening scan with a private anchor table.

use super::super::{
    Kind,
    huffman_tree::{add_is, scalar},
    repeat_scan,
};
use super::match_block_screening::{Activation, Span};
use super::{
    Action, ActionProof, Backing, CompactPortKind, Missing, Op, Primitive, Region, RowFact,
    RowVersion, Scalar, Shape, Site, Tail, Value, VisitDomain, WorkDag, WriterScope,
    backing_requests, binary, cover_actions, cover_initializer, exact, header_runs, one_operation,
    operands_for, operation, record, row_fact, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op as WorkOp};
use serde::Serialize;
use std::collections::BTreeMap;

const WIDTH: u64 = 8;
const LANE_BITS: u64 = 0x8080_8080_8080_8080;

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    root: u32,
    loan: RowFact,
    length: RowVersion,
    reserve: u64,
    position: Value,
    end: Value,
    pending: Value,
    lanes: Value,
    remaining: Value,
    lane_mask: u64,
    pub(in super::super) first_word_visits: Expr,
    pub(in super::super) selected_key_visits: Expr,
    progress: [Site; 4],
    returned: RowVersion,
    table: Table,
    reads: [Vec<Site>; 2],
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

#[derive(Serialize)]
struct Table {
    initial: RowFact,
    read: Site,
    write: Site,
    maximum_selector: u64,
    next_table: Value,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    guards: &super::super::level6_progress::Guards,
    dag: &mut WorkDag,
    id: u32,
) -> Result<Certificate, Missing> {
    let outer = tail(shape, id)
        .filter(|tail| tail.parent().is_none() && shape.kind(tail.result()) == Some(Kind::Bool));
    let tail = outer.ok_or((
        shape.plan().entry(),
        "anchor screening needs a top-level Boolean traversal",
    ))?;
    let entry = (
        tail.initialize(),
        "anchor screening needs an aligned span inside the public row",
    );
    let &[input, seed_table, begin, end, _, pending] =
        shape.pack(tail.seed(), tail.initialize()).ok_or(entry)?
    else {
        return Err(entry);
    };
    if shape.u64(pending) != Some(0) {
        return Err(entry);
    }
    let loan = shape.borrowed_row(input, tail.initialize()).ok_or(entry)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|input| input.value() == loan)
        .ok_or(entry)?;
    let (length, reserve, subtraction) = span(shape, begin, end, tail.initialize()).ok_or(entry)?;
    let (measured, measure, guard) = if shape.u64(begin) == Some(0) {
        let (measure, [source]) =
            operands_for(shape, length, Primitive::SequenceLength, tail.initialize()).ok_or(entry)?;
        if shape.borrowed_row(source, measure) != Some(loan) {
            return Err(entry);
        }
        (length, measure, None)
    } else {
        let (measured, at, branch) = guards.interior(shape, loan, begin, length, reserve, subtraction)
            .ok_or(entry)?;
        (measured, at, Some(branch))
    };
    let n = dag.row_length(port, CompactPortKind::U8).ok_or(entry)?;
    let loan = row_fact(loan, measure, CompactPortKind::U8, exact(n, 0, None));
    certify(
        shape,
        dag,
        id,
        tail,
        seed_table,
        AnchorInput {
            loan,
            length: version(measured, measure),
            maximum_bytes: n,
            reserve,
            guard,
        },
    )
}

pub(in super::super) fn derive_in_block(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    block: Span,
    activation: Activation,
) -> Result<Certificate, Missing> {
    let Activation {
        scope: id,
        guard,
        minimum_bytes,
        ..
    } = activation;
    let entry = (
        guard,
        "block anchor scan needs its aligned current clipped span",
    );
    let tail = tail(shape, id)
        .filter(|tail| {
            tail.parent() == Some(block.owner) && shape.kind(tail.result()) == Some(Kind::Bool)
        })
        .ok_or(entry)?;
    let init = tail.initialize();
    let &[input, seed_table, begin, end, _, pending] =
        shape.pack(tail.seed(), init).ok_or(entry)?
    else {
        return Err(entry);
    };
    let (limit, reserve, _) = span(shape, begin, end, init).ok_or(entry)?;
    if reserve > minimum_bytes
        || begin != block.begin
        || limit != block.end
        || shape.u64(pending) != Some(0)
        || shape.borrowed_row(input, init) != Some(block.input.row.value)
        || !shape.true_edge_precedes(guard, init)
    {
        return Err(entry);
    }
    certify(
        shape,
        dag,
        id,
        tail,
        seed_table,
        AnchorInput {
            loan: block.input,
            length: block.length,
            maximum_bytes: block.maximum_bytes,
            reserve,
            guard: Some(guard),
        },
    )
}

struct AnchorInput {
    loan: RowFact,
    length: RowVersion,
    maximum_bytes: Expr,
    reserve: u64,
    guard: Option<Site>,
}

fn certify(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    id: u32,
    tail: &Tail,
    seed_table: Value,
    source: AnchorInput,
) -> Result<Certificate, Missing> {
    let entry = (
        tail.header(),
        "anchor screening visit bound exceeds the checked range",
    );
    let rank = progress(shape, id, tail).ok_or((
        tail.latch(),
        "anchor screening must clear one pending lane or advance exactly one word",
    ))?;
    let initializer = shape.zero_initializer(seed_table, tail, CompactPortKind::U64Row)?;
    if source
        .guard
        .is_some_and(|guard| !shape.true_edge_precedes(guard, initializer.begin))
    {
        return Err((
            initializer.begin,
            "block anchor initializer must share the selected scan activation",
        ));
    }
    let loan = source.loan;
    let reserve = source.reserve;
    let mut actions = BTreeMap::new();
    let mut scopes = Vec::new();
    let initialized = cover_initializer(
        shape,
        dag,
        &mut scopes,
        &mut actions,
        &initializer,
        CompactPortKind::U64Row,
    )?;
    let (table, key) = table_effects(shape, dag, id, tail, &rank, initialized, &mut actions)?;
    let reads = word_effects(shape, id, &rank, &key, loan, table.read, &mut actions)?;
    let remaining = dag
        .with_constant(WorkOp::SaturatingSubtract, source.maximum_bytes, reserve)
        .ok_or(entry)?;
    let words = dag
        .with_constant(WorkOp::FloorDivide, remaining, WIDTH)
        .ok_or(entry)?;
    let lanes = dag.constant(u64::from(rank.lane_mask.count_ones()));
    let active = dag.binary(WorkOp::Multiply, words, lanes).ok_or(entry)?;
    scopes.push(WriterScope {
        source: id,
        header: tail.header(),
        latch: tail.latch(),
        parent: tail.parent(),
        active,
        terminal: dag.constant(1),
        domain: if tail.parent().is_none() {
            VisitDomain::WholeCall
        } else {
            VisitDomain::PerActivation
        },
    });
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[id, initializer.cursor])),
        &mut actions,
    )
    .map_err(|(site, _)| {
        (
            site,
            "anchor screening has an uncovered source action or scope",
        )
    })?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        root: id,
        loan,
        length: source.length,
        reserve,
        position: rank.position,
        end: rank.end,
        pending: rank.pending,
        lanes: rank.lanes,
        remaining: rank.remaining,
        lane_mask: rank.lane_mask,
        first_word_visits: words,
        selected_key_visits: active,
        progress: [
            rank.more_guard,
            rank.pending_guard,
            rank.advance_guard,
            rank.continuation,
        ],
        returned: version(tail.result(), tail.exit()),
        table,
        reads,
        scopes,
        actions,
        backing,
    })
}

fn span(shape: &Shape<'_, '_>, begin: Value, end: Value, at: Site) -> Option<(Value, u64, Site)> {
    let [start, rounded] = binary(shape, end, Op::U64Add, at)?;
    let [slack, mask] = binary(shape, rounded, Op::U64BitAnd, shape.site(end)?)?;
    let [available, reserve] = binary(shape, slack, Op::U64Sub, shape.site(rounded)?)?;
    let [length, lower] = binary(shape, available, Op::U64Sub, shape.site(slack)?)?;
    let reserve = shape.u64(reserve)?;
    (start == begin
        && lower == begin
        && reserve >= WIDTH - 1
        && shape.u64(mask) == Some(!(WIDTH - 1)))
    .then_some((length, reserve, shape.site(slack)?))
}

struct Progress {
    input: Value,
    position: Value,
    end: Value,
    pending: Value,
    lanes: Value,
    remaining: Value,
    next_table: Value,
    repeated: Value,
    lane_mask: u64,
    fresh_at: Site,
    more_guard: Site,
    pending_guard: Site,
    advance_guard: Site,
    continuation: Site,
}

fn progress(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<Progress> {
    let latch = tail.latch();
    let &[input, next_table, next_position, next_end, _, remaining] =
        shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    let (continuation, more, repeated) =
        header_runs::branches(shape, id).find_map(|(site, test)| {
            let [more, none] = binary(shape, test, Op::BoolAnd, site)?;
            let &[repeated] = scalar(shape, none, Op::BoolNot, site)? else {
                return None;
            };
            shape
                .true_edge_precedes(site, latch)
                .then_some((site, more, repeated))
        })?;
    let [position, end] = binary(shape, more, Op::U64Lt, continuation)?;
    let carrier = tail.carrier();
    if end != next_end
        || shape.lane(carrier, position) != Some(2)
        || shape.lane(carrier, input) != Some(0)
        || shape.lane(carrier, end) != Some(3)
        || ![0, 3, 4]
            .into_iter()
            .all(|lane| shape.invariant_lane(tail, lane))
    {
        return None;
    }
    let PendingLanes {
        pending,
        lanes,
        remaining,
        lane_mask,
        fresh_at,
        more_guard,
        pending_guard,
        advance_guard,
    } = pending_lanes(shape, tail, more, [position, next_position, remaining], 5)?;
    if !shape.branch_edge_precedes(continuation, false, tail.finish())
        || scalar(
            shape,
            shape.packed_source(tail.returned(), tail.finish()),
            Op::BoolNot,
            tail.finish(),
        )? != [repeated]
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy {source, output})
            if (*source, *output) == (tail.returned(), tail.result()))
    {
        return None;
    }
    Some(Progress {
        input,
        position,
        end,
        pending,
        lanes,
        remaining,
        next_table,
        repeated,
        lane_mask,
        fresh_at,
        more_guard,
        pending_guard,
        advance_guard,
        continuation,
    })
}

pub(super) struct PendingLanes {
    pub(super) pending: Value,
    pub(super) lanes: Value,
    pub(super) remaining: Value,
    pub(super) lane_mask: u64,
    pub(super) fresh_at: Site,
    pub(super) more_guard: Site,
    pub(super) pending_guard: Site,
    pub(super) advance_guard: Site,
}

/// Drain one marked lane at a time and advance by eight only when none remain.
pub(super) fn pending_lanes(
    shape: &Shape<'_, '_>,
    tail: &Tail,
    more: Value,
    [position, next_position, remaining]: [Value; 3],
    pending_lane: u32,
) -> Option<PendingLanes> {
    let latch = tail.latch();
    let [lanes, minus] = binary(shape, remaining, Op::U64BitAnd, latch)?;
    let remaining_at = shape.site(remaining)?;
    let [old, one] = binary(shape, minus, Op::U64WrappingSub, remaining_at)?;
    if old != lanes || shape.u64(one) != Some(1) {
        return None;
    }
    let (more_guard, [(inspect, inspect_at), (zero, _)]) =
        shape.values_selected_by(lanes, more, remaining_at)?;
    if shape.u64(zero) != Some(0) {
        return None;
    }
    let (_, pending_test, _) = shape.boolean_selection(inspect, inspect_at)?;
    let (pending_guard, [(pending, _), (fresh, fresh_at)]) =
        shape.values_selected_by(inspect, pending_test, inspect_at)?;
    let [checked, zero] = binary(shape, pending_test, Op::U64Ne, pending_guard)?;
    let [_, mask] = binary(shape, fresh, Op::U64BitAnd, fresh_at)?;
    let lane_mask = shape.u64(mask)?;
    if checked != pending
        || shape.u64(zero) != Some(0)
        || shape.lane(tail.carrier(), pending) != Some(pending_lane)
        || lane_mask == 0
        || (lane_mask & !LANE_BITS) != 0
    {
        return None;
    }
    let (advance_guard, drained, [advanced, stationary]) =
        shape.boolean_selection(next_position, latch)?;
    let [checked, zero] = binary(shape, drained, Op::U64Eq, advance_guard)?;
    let (_, [(advanced_value, update), _]) =
        shape.values_selected_by(next_position, drained, latch)?;
    if advanced_value != advanced
        || checked != remaining
        || shape.u64(zero) != Some(0)
        || stationary != position
        || !add_is(shape, advanced, position, WIDTH, update)
    {
        return None;
    }
    Some(PendingLanes {
        pending,
        lanes,
        remaining,
        lane_mask,
        fresh_at,
        more_guard,
        pending_guard,
        advance_guard,
    })
}

pub(super) fn selected_position(
    shape: &Shape<'_, '_>,
    value: Value,
    position: Value,
    lanes: Value,
    at: Site,
) -> Option<()> {
    let [base, offset] = binary(shape, value, Op::U64WrappingAdd, at)
        .or_else(|| binary(shape, value, Op::U64Add, at))?;
    let [trailing, shift] = binary(shape, offset, Op::U64ShrWrap, shape.site(value)?)?;
    (base == position
        && shape.u64(shift) == Some(3)
        && scalar(shape, trailing, Op::U64Ctz, shape.site(offset)?)? == [lanes])
    .then_some(())
}

struct Key {
    guard: Site,
    loaded_at: Site,
    base: Value,
}

fn table_effects(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    id: u32,
    tail: &Tail,
    rank: &Progress,
    initialized: RowFact,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(Table, Key), Missing> {
    let flags = (
        tail.latch(),
        "anchor replacement must carry the current table on both outcomes",
    );
    let indices = (
        tail.header(),
        "anchor selector must use the current initialized table and the same bounded hash",
    );
    let write = one_operation(shape, id, Primitive::MatrixIndexedReplace).ok_or(indices)?;
    let ([row, key, put_selector], changed) =
        operation(shape, write, Primitive::MatrixIndexedReplace).ok_or(indices)?;
    let (write_guard, write_test, [taken, unchanged]) = shape
        .boolean_selection(rank.next_table, tail.latch())
        .ok_or(flags)?;
    let [selected, allowed] = binary(shape, write_test, Op::BoolAnd, write_guard).ok_or(flags)?;
    if taken != changed
        || unchanged != row
        || !shape.true_edge_precedes(write_guard, write)
        || !shape.same_row(tail.carrier(), 1, row, write)
        || scalar(shape, allowed, Op::BoolNot, write_guard) != Some(&[rank.repeated])
    {
        return Err(flags);
    }
    let [lanes, zero] = binary(shape, selected, Op::U64Ne, write_guard).ok_or(indices)?;
    if lanes != rank.lanes || shape.u64(zero) != Some(0) {
        return Err(indices);
    }
    let (read_guard, [(comparison, compare_at), (fallback, _)]) = shape
        .values_selected_by(rank.repeated, selected, write_guard)
        .ok_or(indices)?;
    let [previous, tested] = binary(shape, comparison, Op::U64Eq, compare_at).ok_or(indices)?;
    let equal_at = shape.site(comparison).ok_or(indices)?;
    let (read, [read_row, get_selector]) =
        operands_for(shape, previous, Primitive::MatrixScalarAccess, equal_at).ok_or(indices)?;
    let get = selector_hash(shape, get_selector, read).ok_or(indices)?;
    let put = selector_hash(shape, put_selector, write).ok_or(indices)?;
    if tested != key
        || read_row != row
        || get != put
        || !shape.true_edge_precedes(read_guard, read)
        || shape.boolean(fallback) != Some(false)
        || shape.kind(previous) != Some(Kind::U64)
    {
        return Err(indices);
    }
    let (hash, maximum_selector) = get;
    if maximum_selector > initialized.extent.minimum {
        return Err((
            write,
            "anchor hash can reach beyond the initialized history row",
        ));
    }
    let hash_at = shape.site(hash).ok_or(indices)?;
    let [mixed, _] = binary(shape, hash, Op::U64ShrWrap, read).ok_or(indices)?;
    let [mixed_key, _] = binary(shape, mixed, Op::U64WrappingMul, hash_at).ok_or(indices)?;
    if mixed_key != key {
        return Err(indices);
    }
    let (guard, [(_, loaded_at), (none, _)]) = shape
        .values_selected_by(key, selected, hash_at)
        .ok_or(indices)?;
    if shape.u64(none) != Some(0) {
        return Err(indices);
    }
    let base = key_base(shape, id, guard, loaded_at, rank).ok_or((
        loaded_at,
        "anchor key requires the selected lane's byte coordinate",
    ))?;
    let at = |value, site| row_fact(value, site, CompactPortKind::U64Row, initialized.extent);
    record(
        actions,
        read,
        ActionProof::Read {
            row: at(row, read),
            result: version(previous, read),
            selector: get_selector,
            length_guard: None,
        },
    )?;
    let copy_bytes = dag.constant(
        initialized
            .extent
            .minimum
            .checked_mul(WIDTH)
            .ok_or(indices)?,
    );
    record(
        actions,
        write,
        ActionProof::Replace {
            row: at(row, write),
            result: at(changed, write),
            selector: put_selector,
            maximum_selector,
            copy_bytes,
        },
    )?;
    Ok((
        Table {
            initial: initialized,
            read,
            write,
            maximum_selector,
            next_table: rank.next_table,
        },
        Key {
            guard,
            loaded_at,
            base,
        },
    ))
}

fn selector_hash(shape: &Shape<'_, '_>, selector: Value, at: Site) -> Option<(Value, u64)> {
    let [hash, one] = binary(shape, selector, Op::U64WrappingAdd, at)
        .or_else(|| binary(shape, selector, Op::U64Add, at))?;
    let [_, shift] = binary(shape, hash, Op::U64ShrWrap, shape.site(selector)?)?;
    let shift = u32::try_from(shape.u64(shift)?).ok()?;
    let maximum = u64::MAX.checked_shr(shift)?.checked_add(1)?;
    (shape.u64(one) == Some(1)).then_some((hash, maximum))
}

fn key_base(
    shape: &Shape<'_, '_>,
    id: u32,
    guard: Site,
    loaded_at: Site,
    rank: &Progress,
) -> Option<Value> {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(id)
                || !shape.true_edge_precedes(guard, site)
                || !shape.definition_precedes(site, loaded_at)
            {
                return None;
            }
            let Action::Scalar(Scalar::Primitive {
                op: Op::U64WrappingAdd,
                output,
                ..
            }) = block.action()
            else {
                return None;
            };
            selected_position(shape, *output, rank.position, rank.lanes, loaded_at)?;
            Some(*output)
        })
}

fn word_effects(
    shape: &Shape<'_, '_>,
    id: u32,
    rank: &Progress,
    key: &Key,
    loan: RowFact,
    table_read: Site,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<[Vec<Site>; 2], Missing> {
    let mut uses = [BTreeMap::new(), BTreeMap::new()];
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration() != Some(id)
            || site == table_read
            || shape.facts.is_reachable(site) != Ok(true)
        {
            continue;
        }
        let Some(([row, selector], result)) = operation(shape, site, Primitive::MatrixScalarAccess)
        else {
            continue;
        };
        let missing = (
            site,
            "anchor read must address the current borrowed word or selected key",
        );
        if row != rank.input || shape.kind(result) != Some(Kind::U8) {
            return Err(missing);
        }
        // The clipped word start is at most end-8. The key's selected
        // position is at most seven more bytes, and its read needs eight.
        let (group, base, guard) = if shape.true_edge_precedes(rank.more_guard, site)
            && shape.branch_edge_precedes(rank.pending_guard, false, site)
            && shape.definition_precedes(site, rank.fresh_at)
        {
            (0, rank.position, rank.pending_guard)
        } else if shape.true_edge_precedes(key.guard, site)
            && shape.definition_precedes(site, key.loaded_at)
        {
            (1, key.base, key.guard)
        } else {
            return Err(missing);
        };
        let offset = repeat_scan::offset(shape, selector, base, site)
            .filter(|offset| (1..=WIDTH).contains(offset))
            .ok_or(missing)?;
        if uses[group].insert(offset, site).is_some() {
            return Err(missing);
        }
        record(
            actions,
            site,
            ActionProof::SpanRead {
                row: row_fact(row, site, CompactPortKind::U8, loan.extent),
                result: version(result, site),
                selector,
                word: base,
                one_based_offset: offset,
                guard,
                guard_taken: group == 1,
            },
        )?;
    }
    if uses.iter().any(|group| group.len() != WIDTH as usize) {
        return Err((
            rank.fresh_at,
            "anchor screening requires two complete, guarded word reads",
        ));
    }
    Ok(uses.map(|group| group.into_values().collect()))
}
