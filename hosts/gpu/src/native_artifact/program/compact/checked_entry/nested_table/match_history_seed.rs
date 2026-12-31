//! Size the first zeroed match-history row from the real three-way input policy.

use super::super::match_blocks::Geometry;
use super::{
    ActionProof, Backing, CompactPortKind, InitializerBudget, Missing, Op, Primitive, Region,
    RowFact, RowVersion, Shape, Site, Value, WorkDag, WriterScope, backing_requests, binary,
    cover_actions, cover_counted_initializer, exact, frame_or_scalar, length, loop_action,
    operands_for, operation, record, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op as WorkOp};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    pub(in super::super) caller: u32,
    pub(in super::super) input_length: RowVersion,
    pub(in super::super) history: RowFact,
    hash_width: RowVersion,
    policy: Policy,
    tokens: RowFact,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

impl Certificate {
    pub(super) fn hash_policy(&self) -> (RowVersion, [u32; 3], u64) {
        (
            self.hash_width,
            self.policy.widths,
            self.policy.thresholds[1],
        )
    }

    pub(super) fn maximum_slots(&self) -> u64 {
        self.policy.slots[2]
    }
}

#[derive(Serialize)]
struct Policy {
    guards: [Site; 2],
    thresholds: [u64; 2],
    widths: [u32; 3],
    slots: [u64; 3],
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    geometry: &Geometry,
) -> Result<Certificate, Missing> {
    let missing = (
        geometry.header,
        "match history requires the actual zero row and invariant hash-width seed",
    );
    let caller = tail(shape, geometry.iteration)
        .filter(|tail| tail.parent().is_none())
        .ok_or(missing)?;
    let init = caller.initialize();
    let &[
        loan,
        _,
        _,
        _,
        history,
        tokens,
        _,
        _,
        _,
        measured,
        hash_width,
    ] = shape.pack(caller.seed(), init).ok_or(missing)?
    else {
        return Err(missing);
    };
    let (len_at, [source]) =
        operands_for(shape, measured, Primitive::SequenceLength, init).ok_or(missing)?;
    if shape.borrowed_row(source, len_at) != Some(geometry.input.row.value)
        || shape.borrowed_row(loan, init) != Some(geometry.input.row.value)
        || !shape.invariant_lane(caller, 10)
    {
        return Err(missing);
    }
    let builder = shape
        .plan()
        .collections()
        .iter()
        .position(|builder| builder.output() == history)
        .ok_or(missing)?;
    let &[cursor] = shape.plan().collections()[builder].generators() else {
        return Err(missing);
    };
    let super::Loop::Collection(cursor) = &shape.plan().iterations()[cursor as usize] else {
        return Err(missing);
    };
    let mech_engine::native_artifact::NativeCollectionSource::U64Range(range) = cursor.source()
    else {
        return Err(missing);
    };
    let [_, slots] = *range.operands();
    let shift_at = shape.site(slots).ok_or(missing)?;
    let [one, width] = binary(shape, slots, Op::U64ShlWrap, range.prepare()).ok_or(missing)?;
    if shape.u64(one) != Some(1) || width != hash_width {
        return Err(missing);
    }
    let policy = sizing(shape, measured, width, shift_at).ok_or((
        shift_at,
        "match history requires the current measured three-way hash policy",
    ))?;
    let maximum = policy.slots[2];
    let initializer = shape
        .bounded_zero_row(builder, CompactPortKind::U64Row, None, init, slots, maximum)
        .filter(|proof| proof.yields == maximum)
        .ok_or((
            range.prepare(),
            "match history must initialize exactly the selected slots",
        ))?;
    let bounds = (
        initializer.header,
        "match-history extent or initialized copy exceeds its checked range",
    );
    let n = geometry.input.extent.exact.ok_or(bounds)?;
    let elements = elements(dag, n, &policy).ok_or(bounds)?;
    let one = dag.constant(1);
    let visits = dag.binary(WorkOp::Add, elements, one).ok_or(bounds)?;
    let word = dag.constant(8);
    let copy_bytes = dag.binary(WorkOp::Multiply, elements, word).ok_or(bounds)?;
    let mut scopes = Vec::new();
    let mut actions = BTreeMap::new();
    let history = cover_counted_initializer(
        shape,
        dag,
        &mut scopes,
        &mut actions,
        &initializer,
        CompactPortKind::U64Row,
        InitializerBudget {
            extent: exact(elements, policy.slots[0], None),
            visits,
            copy_bytes,
        },
    )?;
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[initializer.cursor])),
        &mut actions,
    )?;
    record(
        &mut actions,
        len_at,
        length(
            source,
            measured,
            len_at,
            CompactPortKind::U8,
            geometry.input.extent,
        ),
    )?;
    let token_seed = geometry.reset.seed;
    let (_, output) =
        operation::<2>(shape, token_seed.row.at, Primitive::SequenceWithCapacity).ok_or(missing)?;
    if output != tokens
        || token_seed.row.value != tokens
        || !shape.definition_precedes(token_seed.row.at, init)
    {
        return Err(missing);
    }
    record(
        &mut actions,
        token_seed.row.at,
        ActionProof::Allocate { result: token_seed },
    )?;
    let pack = shape.site(caller.seed()).ok_or(missing)?;
    record(
        &mut actions,
        pack,
        frame_or_scalar(shape, pack).ok_or(missing)?,
    )?;
    record(
        &mut actions,
        init,
        loop_action(shape, init, geometry.iteration).ok_or(missing)?,
    )?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        caller: geometry.iteration,
        input_length: version(measured, len_at),
        history,
        hash_width: version(hash_width, shift_at),
        policy,
        tokens: token_seed,
        scopes,
        actions,
        backing,
    })
}

fn sizing(shape: &Shape<'_, '_>, length: Value, width: Value, at: Site) -> Option<Policy> {
    let (first, lower, small, large_width, large_at) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration().is_some() {
                return None;
            }
            let (test, _, _) = shape.branch(site)?;
            let [measured, threshold] = binary(shape, test, Op::U64Lt, site)?;
            let (guard, [(small, _), (other, used)]) = shape.values_selected_by(width, test, at)?;
            (guard == site && measured == length).then_some((
                guard,
                shape.u64(threshold)?,
                small,
                other,
                used,
            ))
        })?;
    let (second, test, [medium, large]) = shape.boolean_selection(large_width, large_at)?;
    let [measured, threshold] = binary(shape, test, Op::U64Lt, second)?;
    let upper = shape.u64(threshold)?;
    let widths = [small, medium, large].map(|value| u32::try_from(shape.u64(value)?).ok());
    let [a, b, c] = widths;
    let widths = [a?, b?, c?];
    let slots = [
        1_u64.checked_shl(widths[0])?,
        1_u64.checked_shl(widths[1])?,
        1_u64.checked_shl(widths[2])?,
    ];
    if measured != length
        || lower == 0
        || lower >= upper
        || !shape.branch_edge_precedes(first, false, second)
        || slots[0] > slots[1]
        || slots[1] > slots[2]
    {
        return None;
    }
    Some(Policy {
        guards: [first, second],
        thresholds: [lower, upper],
        widths,
        slots,
    })
}

fn elements(dag: &mut WorkDag, n: Expr, policy: &Policy) -> Option<Expr> {
    let [low, mid, high] = policy.slots;
    let mut elements = dag.constant(low);
    let one = dag.constant(1);
    for (threshold, step) in policy.thresholds.into_iter().zip([mid - low, high - mid]) {
        let crossed = dag.with_constant(WorkOp::SaturatingSubtract, n, threshold - 1)?;
        let crossed = dag.binary(WorkOp::Minimum, crossed, one)?;
        let step = dag.constant(step);
        let growth = dag.binary(WorkOp::Multiply, crossed, step)?;
        elements = dag.binary(WorkOp::Add, elements, growth)?;
    }
    Some(elements)
}
