//! Bound a top-level sampled screening walk and its current owned sample row.

use super::match_block_screening::{Activation, Span};
use super::super::{Kind, repeat_scan};
use super::{
    Action, ActionProof, Backing, CompactPortKind, Decision, Missing, Op, Planning, Primitive,
    Region, RowFact, RowVersion, Scalar, Shape, Site, Tail, Value, VisitDomain, WorkDag,
    WriterScope, backing_requests, binary, cover_actions, cover_sampling, exact, header_runs,
    operands_for, row_fact, samplers_with_parent, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op as WorkOp};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    root: u32,
    input: RowFact,
    length: RowVersion,
    entry_guard: Site,
    sampler: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    tile: Option<SampleTile>,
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
    guards: &super::super::level6_progress::Guards,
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
        "screening requires a checked interval and its full sample width",
    );
    let &[seed_input, seed_position, seed_last] = shape.pack(outer.seed(), init).ok_or(missing)?
    else {
        return Err(missing);
    };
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
    let (measured, measure, entry_guard) = if shape.u64(seed_position) == Some(0) {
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
        (length, measure, entry_guard)
    } else {
        guards.interior(shape, input, seed_position, length, sample_bytes, subtraction)
            .ok_or(missing)?
    };
    let n = dag.row_length(port, CompactPortKind::U8).ok_or(missing)?;
    let input = row_fact(input, measure, CompactPortKind::U8, exact(n, 0, None));
    certify(
        shape,
        dag,
        plan,
        root,
        outer,
        SampleInput {
            input,
            length: version(measured, measure),
            guard: entry_guard,
            maximum_bytes: n,
            sample_bytes,
        },
    )
}

pub(in super::super) fn derive_in_block(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    block: Span,
    activation: Activation,
) -> Result<Certificate, Missing> {
    let Activation {
        scope: root,
        guard,
        minimum_bytes,
        ..
    } = activation;
    let missing = (
        guard,
        "block sampling needs its current clipped input span at activation",
    );
    let outer = tail(shape, root)
        .filter(|outer| {
            outer.parent() == Some(block.owner)
                && shape.kind(outer.result()) == Some(super::super::Kind::Bool)
        })
        .ok_or(missing)?;
    let init = outer.initialize();
    let &[input, begin, last] = shape.pack(outer.seed(), init).ok_or(missing)? else {
        return Err(missing);
    };
    let [end, width] = binary(shape, last, Op::U64Sub, init).ok_or(missing)?;
    let sample_bytes = shape
        .u64(width)
        .filter(|&width| width != 0)
        .ok_or(missing)?;
    if sample_bytes > minimum_bytes
        || begin != block.begin
        || end != block.end
        || shape.borrowed_row(input, init) != Some(block.input.row.value)
        || !shape.true_edge_precedes(guard, init)
    {
        return Err(missing);
    }
    certify(
        shape,
        dag,
        plan,
        root,
        outer,
        SampleInput {
            input: block.input,
            length: block.length,
            guard,
            maximum_bytes: block.maximum_bytes,
            sample_bytes,
        },
    )
}

struct SampleInput {
    input: RowFact,
    length: RowVersion,
    guard: Site,
    maximum_bytes: Expr,
    sample_bytes: u64,
}

fn certify(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    root: u32,
    outer: &Tail,
    source: SampleInput,
) -> Result<Certificate, Missing> {
    let sample_bytes = source.sample_bytes;
    let missing = (
        outer.header(),
        "screening visit bound exceeds the checked range",
    );
    let progress = progress(shape, outer, root).ok_or((
        outer.latch(),
        "screening must advance its current position by the clipped remaining span",
    ))?;
    let (sampler, mandatory) = sample_child(
        shape,
        plan,
        outer,
        root,
        source.input.row.value,
        sample_bytes,
        progress.position,
    )
    .ok_or((
        outer.header(),
        "screening requires the certified sampler at this visit's input and position",
    ))?;
    let returned = version(outer.result(), outer.exit());

    let remaining = dag
        .with_constant(
            WorkOp::SaturatingSubtract,
            source.maximum_bytes,
            sample_bytes,
        )
        .ok_or(missing)?;
    let active = clipped_visits(dag, remaining, progress.advance).ok_or(missing)?;
    let one = dag.constant(1);
    let terminal = if outer.parent().is_none() {
        let entered = dag
            .with_constant(
                WorkOp::SaturatingSubtract,
                source.maximum_bytes,
                sample_bytes - 1,
            )
            .ok_or(missing)?;
        dag.binary(WorkOp::Minimum, entered, one).ok_or(missing)?
    } else {
        one
    };
    let domain = if outer.parent().is_none() {
        VisitDomain::WholeCall
    } else {
        VisitDomain::PerActivation
    };
    let input = source.input;
    let mut scopes = vec![WriterScope {
        source: root,
        header: outer.header(),
        latch: outer.latch(),
        parent: outer.parent(),
        active,
        terminal,
        domain,
    }];
    let mut actions = BTreeMap::new();
    let tile = if mandatory {
        None
    } else {
        let tile = sample_tile(shape, outer, root, progress.position, sample_bytes, input, &mut actions)
            .ok_or((outer.header(), "optional sampling requires a bounded read-only prefilter"))?;
        let scan = tail(shape, tile.iteration).ok_or(missing)?;
        scopes.push(super::local_scope(
            dag, tile.iteration, scan.header(), scan.latch(), Some(root), sample_bytes / tile.step,
        ));
        Some(tile)
    };
    cover_sampling(
        shape,
        dag,
        plan,
        samplers_with_parent(plan, Some(root)),
        input,
        &mut scopes,
        &mut actions,
    )?;
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[root])),
        &mut actions,
    )
    .map_err(|(site, _)| {
        (
            site,
            "screening has an uncovered source action or child scope",
        )
    })?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        root,
        input,
        length: source.length,
        entry_guard: source.guard,
        sampler,
        tile,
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

/// Bound the advancing steps of `position + min(last - position, step)`.
pub(super) fn clipped_visits(dag: &mut WorkDag, remaining: Expr, step: u64) -> Option<Expr> {
    // Compute ceil(remaining / step) without overflowing the numerator.
    let before_last = dag.with_constant(WorkOp::SaturatingSubtract, remaining, 1)?;
    let complete = dag.with_constant(WorkOp::FloorDivide, before_last, step)?;
    let one = dag.constant(1);
    let partial = dag.binary(WorkOp::Minimum, remaining, one)?;
    dag.binary(WorkOp::Add, complete, partial)
}

#[derive(Serialize)]
pub(in super::super) struct ShortSample {
    input: RowFact,
    length: RowVersion,
    entry_guard: Site,
    sampler: u32,
    reductions: [u32; 2],
    inactive_anchor_guard: Site,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in super::super) inactive_prefilter: Option<Site>,
    returned: RowVersion,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

pub(in super::super) fn derive_short(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    long: &Certificate,
    id: u32,
) -> Result<ShortSample, Missing> {
    let missing = (
        long.entry_guard,
        "short screening needs the certified sampler on the other length edge",
    );
    let Decision::Certified(proof) = plan.decisions.get(&id).ok_or(missing)? else {
        return Err(missing);
    };
    let sampler = tail(shape, id)
        .filter(|sampler| sampler.parent().is_none())
        .ok_or(missing)?;
    let (start, count) = sampler_seed_limits(shape, sampler, proof).ok_or(missing)?;
    let (test, _, _) = shape.branch(long.entry_guard).ok_or(missing)?;
    let [length, width] = binary(shape, test, Op::U64Ge, long.entry_guard).ok_or(missing)?;
    if length != long.length.value
        || shape.u64(width) != Some(long.sample_bytes)
        || proof.input != long.input.row.value
        || proof.cap >= long.sample_bytes
        || shape.u64(start) != Some(0)
        || count != long.length.value
        || !shape.branch_edge_precedes(long.entry_guard, false, sampler.initialize())
    {
        return Err(missing);
    }
    let returned = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration().is_some() {
                return None;
            }
            let (condition, _, _) = shape.branch(site)?;
            let (guard, [(long_result, long_at), (short_result, short_at)]) =
                shape.values_selected_by(condition, test, site)?;
            (guard == long.entry_guard
                && long_result == long.returned.value
                && shape.definition_precedes(long.returned.at, long_at))
            .then_some(version(short_result, short_at))
        })
        .ok_or(missing)?;
    let missing = (
        returned.at,
        "short screening must reduce both uses of the current sampled row",
    );
    let (comparison, inactive_prefilter) = if binary(shape, returned.value, Op::BoolAnd, returned.at).is_some() {
        (returned, None)
    } else {
        let (comparison, guard) = short_prefilter(shape, long, returned, sampler.initialize())
            .ok_or(missing)?;
        (comparison, Some(guard))
    };
    let [diverse, anchors] =
        binary(shape, comparison.value, Op::BoolAnd, comparison.at).ok_or(missing)?;
    let compared = shape.site(comparison.value).ok_or(missing)?;
    let [used, _] = binary(shape, diverse, Op::U64Ge, compared).ok_or(missing)?;
    let (inactive_anchor_guard, selected, selected_at) = shape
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
            let [full_sample, same_diverse] = binary(shape, test, Op::BoolAnd, site)?;
            let [measured, width] = binary(shape, full_sample, Op::U64Eq, site)?;
            if measured != long.length.value
                || shape.u64(width) != Some(long.sample_bytes)
                || same_diverse != diverse
            {
                return None;
            }
            let (guard, [(selected, selected_at), (otherwise, _)]) =
                shape.values_selected_by(anchors, test, compared)?;
            (site == guard
                && shape.boolean(otherwise) == Some(true)
                && shape.branch_edge_precedes(long.entry_guard, false, guard))
            .then_some((guard, selected, selected_at))
        })
        .ok_or(missing)?;
    let [anchors, _] = binary(shape, selected, Op::U64Ge, selected_at).ok_or(missing)?;
    let reduction = |result, at| {
        plan.reductions.iter().find_map(|(&child, proof)| {
            let proof = proof.as_ref().ok()?;
            let reducer = tail(shape, child)?;
            (reducer.result() == result
                && reducer.parent().is_none()
                && proof.sampled_from() == Some(id)
                && shape.definition_precedes(reducer.exit(), at))
            .then_some(child)
        })
    };
    let reductions = [
        reduction(used, compared).ok_or(missing)?,
        reduction(anchors, selected_at).ok_or(missing)?,
    ];
    let mut actions = BTreeMap::new();
    let mut scopes = Vec::new();
    cover_sampling(
        shape,
        dag,
        plan,
        BTreeMap::from([(id, proof)]),
        long.input,
        &mut scopes,
        &mut actions,
    )?;
    let region: Vec<_> = scopes.iter().map(|scope| scope.source).collect();
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&region)),
        &mut actions,
    )
    .map_err(|(site, _)| {
        (
            site,
            "short screening has an uncovered source action or scope",
        )
    })?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(ShortSample {
        input: long.input,
        length: long.length,
        entry_guard: long.entry_guard,
        sampler: id,
        reductions,
        inactive_anchor_guard,
        inactive_prefilter,
        returned,
        scopes,
        actions,
        backing,
    })
}

// The sample-width equality is false on the short length edge. Bind
// both joins to the very predicate which skips the sampled comparison.
fn short_prefilter(
    shape: &Shape<'_, '_>,
    long: &Certificate,
    returned: RowVersion,
    initialize: Site,
) -> Option<(RowVersion, Site)> {
    let (decision, reject, [(early, _), (comparison, at)]) =
        shape.conditional_copies(returned.value, returned.at)?;
    let (guard, test, [_, (bypass, _)]) = shape.conditional_copies(reject, decision)?;
    let [equal, _] = binary(shape, test, Op::BoolAnd, guard)?;
    let [length, width] = binary(shape, equal, Op::U64Eq, guard)?;
    (length == long.length.value
        && shape.u64(width) == Some(long.sample_bytes)
        && shape.branch_edge_precedes(long.entry_guard, false, guard)
        && shape.boolean(bypass) == Some(false)
        && shape.boolean(early) == Some(false)
        && shape.branch_edge_precedes(decision, false, initialize))
        .then_some((version(comparison, at), guard))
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
) -> Option<(u32, bool)> {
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
    let (start, cap) = sampler_seed_limits(shape, sampler, proof)?;
    let at = shape.site(start)?;
    if start != position
        || shape.lane(outer.carrier(), start) != Some(1)
        || !shape.definition_precedes(at, sampler.initialize())
        || shape.u64(cap) != Some(width)
    {
        return None;
    }
    let mandatory = [outer.latch(), outer.finish()]
        .into_iter()
        .all(|frontier| shape.current_precedes(&[sampler.exit()], frontier, Some(root)));
    Some((id, mandatory))
}

#[derive(Serialize)]
struct SampleTile {
    iteration: u32,
    step: u64,
    guard: Site,
    continuation: Site,
    reads: BTreeMap<u64, Site>,
}

// A prefilter may finish early and bypass the sampler. Both children are
// charged per parent activation, including a terminal test for each child.
// The parent proves position + width <= input length. A stride dividing
// width leaves at least one complete stride on every active child visit.
fn sample_tile(
    shape: &Shape<'_, '_>,
    outer: &Tail,
    root: u32,
    position: Value,
    width: u64,
    input: RowFact,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Option<SampleTile> {
    let (iteration, scan) = shape.plan().iterations().iter().enumerate().find_map(|(id, child)| {
        if child.as_ref().parent() != Some(root) {
            return None;
        }
        let scan = tail(shape, id as u32)?;
        let init = scan.initialize();
        let &[row, start, limit] = shape.pack(scan.seed(), init)? else { return None };
        let [base, span] = binary(shape, limit, Op::U64WrappingAdd, init)?;
        (start == position && base == start && shape.u64(span) == Some(width)
            && shape.lane(outer.carrier(), row) == Some(0)
            && shape.borrowed_row(row, init) == Some(input.row.value)
            && shape.kind(scan.result()) == Some(Kind::Bool))
            .then_some((id as u32, scan))
    })?;
    let latch = scan.latch();
    let &[_, next, end] = shape.pack(scan.next(), latch)? else { return None };
    let [cursor, stride] = binary(shape, next, Op::U64WrappingAdd, latch)?;
    let step = shape.u64(stride)?;
    if step == 0 || width == 0 || width % step != 0
        || shape.lane(scan.carrier(), cursor) != Some(1)
        || shape.lane(scan.carrier(), end) != Some(2)
        || !shape.invariant_lane(scan, 0)
        || !shape.invariant_lane(scan, 2)
    {
        return None;
    }
    let (guard, below) = header_runs::branches(shape, iteration).find(|&(site, test)| {
        binary(shape, test, Op::U64Lt, site) == Some([cursor, end])
    })?;
    let update = shape.site(next)?;
    let (continuation, _) = header_runs::branches(shape, iteration).find(|&(site, test)| {
        binary(shape, test, Op::BoolAnd, site).is_some_and(|args| args.contains(&below))
            && shape.true_edge_precedes(site, update)
            && shape.true_edge_precedes(site, latch)
            && shape.branch_edge_precedes(site, false, scan.finish())
    })?;
    let reads = stride_reads(shape, iteration, cursor, step, guard, input, actions)?;
    Some(SampleTile { iteration, step, guard, continuation, reads })
}

/// Bind each byte of one complete stride to the actual carried row and
/// the branch that established enough remaining space for the stride.
pub(in super::super) fn stride_reads(
    shape: &Shape<'_, '_>,
    iteration: u32,
    cursor: Value,
    step: u64,
    guard: Site,
    input: RowFact,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Option<BTreeMap<u64, Site>> {
    let scan = tail(shape, iteration)?;
    let mut reads = BTreeMap::new();
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration() != Some(iteration) || shape.facts.is_reachable(site) != Ok(true) {
            continue;
        }
        let Some(([row, selector], result)) =
            super::operation(shape, site, Primitive::MatrixScalarAccess)
        else { continue };
        let offset = repeat_scan::offset(shape, selector, cursor, site)?;
        if !(1..=step).contains(&offset)
            || shape.lane(scan.carrier(), row) != Some(0)
            || shape.kind(result) != Some(Kind::U8)
            || !shape.true_edge_precedes(guard, site)
            || reads.insert(offset, site).is_some()
        {
            return None;
        }
        super::record(actions, site, ActionProof::SpanRead {
            row: row_fact(row, site, CompactPortKind::U8, input.extent),
            result: version(result, site),
            selector,
            word: cursor,
            one_based_offset: offset,
            guard,
            guard_taken: true,
        }).ok()?;
    }
    (reads.len() as u64 == step).then_some(reads)
}

fn sampler_seed_limits(
    shape: &Shape<'_, '_>,
    sampler: &Tail,
    proof: &super::Proof,
) -> Option<(Value, Value)> {
    let (rank, cap) = shape.rank_guard(proof.tail, sampler)?;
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
    Some((start, cap))
}
