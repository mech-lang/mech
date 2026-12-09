//! Bound a top-level sampled screening walk and its current owned sample row.

use super::{
    Action, ActionProof, Backing, CompactPortKind, Decision, Missing, Op, Planning, Primitive,
    RowFact, RowVersion, Scalar, Shape, Site, Tail, Value, VisitDomain, WorkDag, WriterScope,
    backing_requests, binary, cover_actions, cover_sampling, exact, header_runs, operands_for,
    row_fact, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::Op as WorkOp;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    root: u32,
    input: RowFact,
    length: RowVersion,
    entry_guard: Site,
    sampler: u32,
    sample_bytes: u64,
    position: Value,
    last: Value,
    advance: u64,
    continuation: Site,
    clip: Site,
    update: Site,
    returned: RowVersion,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    root: u32,
) -> Result<Certificate, Missing> {
    let failure = (
        shape.plan().entry(),
        "screening requires a root Tail over a guarded public sampling span",
    );
    let outer = tail(shape, root)
        .filter(|outer| {
            outer.parent().is_none() && shape.kind(outer.result()) == Some(super::super::Kind::Bool)
        })
        .ok_or(failure)?;
    let init = outer.initialize();
    let missing = (
        init,
        "screening requires a zero start and length minus the exact sample width",
    );
    let &[seed_input, seed_position, seed_last] = shape.pack(outer.seed(), init).ok_or(missing)?
    else {
        return Err(missing);
    };
    if shape.u64(seed_position) != Some(0) {
        return Err(missing);
    }
    let input = shape.borrowed_row(seed_input, init).ok_or(missing)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|port| port.value() == input)
        .ok_or(missing)?;
    let [length, width] = binary(shape, seed_last, Op::U64Sub, init).ok_or(missing)?;
    let sample_bytes = shape
        .u64(width)
        .filter(|&width| width != 0)
        .ok_or(missing)?;
    let subtraction = shape.site(seed_last).ok_or(missing)?;
    let (measure, [row]) =
        operands_for(shape, length, Primitive::SequenceLength, subtraction).ok_or(missing)?;
    if shape.borrowed_row(row, measure) != Some(input) {
        return Err(missing);
    }
    let entry_guard = (0..shape.plan().blocks().len() as Site)
        .find(|&site| {
            shape.scope(site).is_none()
                && shape.branch(site).is_some_and(|(test, _, _)| {
                    binary(shape, test, Op::U64Ge, site) == Some([length, width])
                })
                && shape.true_edge_precedes(site, subtraction)
        })
        .ok_or(missing)?;

    let progress = progress(shape, outer, root).ok_or((
        outer.latch(),
        "screening must advance its current position by the clipped remaining span",
    ))?;
    let sampler = sample_child(
        shape,
        plan,
        outer,
        root,
        input,
        sample_bytes,
        progress.position,
    )
    .ok_or((
        outer.header(),
        "screening requires the certified sampler at this visit's input and position",
    ))?;
    let returned = version(outer.result(), outer.exit());

    let n = dag.row_length(port, CompactPortKind::U8).ok_or(missing)?;
    let remaining = dag
        .with_constant(WorkOp::SaturatingSubtract, n, sample_bytes)
        .ok_or(missing)?;
    // ceil(remaining / advance) without overflowing a rounded numerator.
    let before_last = dag
        .with_constant(WorkOp::SaturatingSubtract, remaining, 1)
        .ok_or(missing)?;
    let complete_steps = dag
        .with_constant(WorkOp::FloorDivide, before_last, progress.advance)
        .ok_or(missing)?;
    let one = dag.constant(1);
    let partial_step = dag.binary(WorkOp::Minimum, remaining, one).ok_or(missing)?;
    let active = dag
        .binary(WorkOp::Add, complete_steps, partial_step)
        .ok_or(missing)?;
    let entered = dag
        .with_constant(WorkOp::SaturatingSubtract, n, sample_bytes - 1)
        .ok_or(missing)?;
    let terminal = dag.binary(WorkOp::Minimum, entered, one).ok_or(missing)?;

    let input = row_fact(input, measure, CompactPortKind::U8, exact(n, 0, None));
    let mut scopes = vec![WriterScope {
        source: root,
        header: outer.header(),
        latch: outer.latch(),
        parent: None,
        active,
        terminal,
        domain: VisitDomain::WholeCall,
    }];
    let mut actions = BTreeMap::new();
    cover_sampling(shape, dag, plan, root, input, &mut scopes, &mut actions)?;
    cover_actions(shape, &scopes, &[], Some((root, outer)), &mut actions).map_err(
        |(site, _)| {
            (
                site,
                "screening has an uncovered source action or child scope",
            )
        },
    )?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        root,
        input,
        length: version(length, measure),
        entry_guard,
        sampler,
        sample_bytes,
        position: progress.position,
        last: progress.last,
        advance: progress.advance,
        continuation: progress.continuation,
        clip: progress.clip,
        update: progress.update,
        returned,
        scopes,
        actions,
        backing,
    })
}

struct Progress {
    position: Value,
    last: Value,
    advance: u64,
    continuation: Site,
    clip: Site,
    update: Site,
}

fn progress(shape: &Shape<'_, '_>, outer: &Tail, root: u32) -> Option<Progress> {
    let latch = outer.latch();
    let &[_, next, _] = shape.pack(outer.next(), latch)? else {
        return None;
    };
    let next = shape.packed_source(next, latch);
    let update = shape.site(next)?;
    let [position, amount] = binary(shape, next, Op::U64Add, latch)?;
    let (remaining, advance, clip) = shape.clipped_limit(amount, Some(root), update)?;
    let [last, from] = binary(shape, remaining, Op::U64Sub, clip)?;
    if advance == 0
        || from != position
        || shape.lane(outer.carrier(), position) != Some(1)
        || shape.lane(outer.carrier(), last) != Some(2)
        || ![0, 2]
            .into_iter()
            .all(|lane| shape.invariant_lane(outer, lane))
    {
        return None;
    }
    let (continuation, uniform) = header_runs::branches(shape, root).find_map(|(site, test)| {
        let [uniform, below] = binary(shape, test, Op::BoolAnd, site)?;
        (binary(shape, below, Op::U64Lt, site) == Some([position, last])
            && shape.true_edge_precedes(site, clip)
            && shape.true_edge_precedes(site, latch)
            && shape.branch_edge_precedes(site, false, outer.finish()))
        .then_some((site, uniform))
    })?;
    if shape.packed_source(outer.returned(), outer.finish()) != uniform
        || !matches!(shape.action(outer.exit()), Action::Scalar(Scalar::Copy { source, output })
            if (*source, *output) == (outer.returned(), outer.result()))
    {
        return None;
    }
    Some(Progress {
        position,
        last,
        advance,
        continuation,
        clip,
        update,
    })
}

fn sample_child(
    shape: &Shape<'_, '_>,
    plan: &Planning,
    outer: &Tail,
    root: u32,
    input: Value,
    width: u64,
    position: Value,
) -> Option<u32> {
    let mut children = plan.decisions.iter().filter_map(|(&id, decision)| {
        let Decision::Certified(proof) = decision else {
            return None;
        };
        (proof.parent == Some(root)).then_some((id, proof))
    });
    let (id, proof) = children.next()?;
    if children.next().is_some() || proof.input != input || proof.cap != width {
        return None;
    }
    let sampler = tail(shape, id)?;
    let (rank, cap) = shape.rank_guard(id, sampler)?;
    let carrier = sampler.carrier();
    let seed = shape.pack(sampler.seed(), sampler.initialize())?;
    let at = proof.offset_add;
    let Action::Scalar(Scalar::Primitive {
        op: Op::U64Add,
        operands,
        ..
    }) = shape.action(at)
    else {
        return None;
    };
    let &[a, b] = operands.as_ref() else {
        return None;
    };
    let start = if a == rank {
        b
    } else if b == rank {
        a
    } else {
        return None;
    };
    let start = *seed.get(shape.lane(carrier, start)? as usize)?;
    let cap = *seed.get(shape.lane(carrier, cap)? as usize)?;
    let at = shape.site(start)?;
    (start == position
        && shape.lane(outer.carrier(), start) == Some(1)
        && shape.definition_precedes(at, sampler.initialize())
        && shape.u64(cap) == Some(width)
        && [outer.latch(), outer.finish()]
            .into_iter()
            .all(|frontier| shape.current_precedes(&[sampler.exit()], frontier, Some(root))))
    .then_some(id)
}
