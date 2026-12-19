//! Advance phases up to their clipped observation limits. Token
//! count and observation count travel in separate halves. A literal,
//! a lazy deferral or a match consumes at least one input byte, so the
//! low half cannot carry into the high half anywhere in this block.
use super::super::{
    CompactPortKind, Missing,
    header_runs::branches,
    huffman_tree::scalar,
    match_blocks::project,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Guards, Loop, Op, Primitive, Shape, Site, Tail, Value, binary, indexed::Indexed, lengths,
    matches::Matches, medium::TokenSlots, operands_for,
};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Blocks {
    pub(in super::super) maximum: u64,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) tokens: TokenSlots,
    pub(in super::super) port: usize,
    pub(in super::super) begin: Value,
    pub(in super::super) end: Value,
    pub(in super::super) last: Value,
    pub(in super::super) block: u32,
    pub(in super::super) minimum_advance: u64,
    pub(in super::super) maximum_span: u64,
    check: Site,
    phase: u32,
}

struct Check<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    guards: &'a Guards,
}

#[path = "indexed_observations.rs"]
mod count;

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    scans: &BTreeMap<u32, Result<Indexed, Missing>>,
    matches: &BTreeMap<u32, Result<Matches, Missing>>,
) -> BTreeMap<u32, Result<Blocks, Missing>> {
    let check = Check { shape, guards };
    matches
        .iter()
        .filter_map(|(&phase, result)| {
            let proof = result.as_ref().ok()?;
            let scan = scans.get(&proof.seek)?.as_ref().ok()?;
            let block = check.tail(phase)?.parent()?;
            let outer = check.tail(block)?.parent()?;
            Some((outer, check.prove(dag, proof, scan, outer, block, phase)))
        })
        .collect()
}

pub(super) fn limits(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    body: &Tail,
    phase: &Tail,
    begin: Value,
    position: Value,
    stop: Value,
    end: Value,
    limit: Value,
) -> Option<Site> {
    Check { shape, guards }.limits(body, phase, begin, position, stop, end, limit)
}

impl<'a, 'p> Check<'a, 'p> {
    fn tail(&self, id: u32) -> Option<&'p Tail> {
        let Loop::Tail(tail) = &self.shape.plan().iterations()[id as usize] else {
            return None;
        };
        Some(tail)
    }

    fn min(&self, value: Value, at: Site) -> Option<(Site, Value, Value)> {
        let shape = self.shape;
        let (guard, test, [a, b]) = shape.boolean_selection(value, at)?;
        (binary(shape, test, Op::U64Lt, guard)? == [a, b]).then_some((guard, a, b))
    }

    fn limits(
        &self,
        body: &Tail,
        phase: &Tail,
        begin: Value,
        position: Value,
        stop: Value,
        end: Value,
        limit: Value,
    ) -> Option<Site> {
        let shape = self.shape;
        let lane = shape.lane(body.carrier(), begin)? as usize;
        let init = body.initialize();
        let seed = shape.pack(body.seed(), init)?;
        let next = shape.pack(body.next(), body.latch())?;
        let [base, delta] = binary(shape, *seed.get(lane + 4)?, Op::U64Add, init)?;
        let (clip, available, n) = self.min(delta, init)?;
        if base != seed[lane]
            || shape.u64(n)? == 0
            || binary(shape, available, Op::U64Sub, clip)? != [seed[lane + 2], base]
        {
            return None;
        }
        let (guard, test, [(advance, arm), (previous, _)]) =
            shape.conditional_copies(*next.get(lane + 4)?, phase.initialize())?;
        if binary(shape, test, Op::U64Ge, guard)? != [position, previous]
            || shape.lane(body.carrier(), previous) != Some((lane + 4) as u32)
        {
            return None;
        }
        let [old, increment] = binary(shape, advance, Op::U64Add, arm)?;
        let (edge, remaining, progress) = self.min(increment, arm)?;
        if old != previous
            || binary(shape, remaining, Op::U64Sub, edge)? != [end, previous]
            || binary(shape, progress, Op::U64Sub, edge)? != [position, begin]
        {
            return None;
        }
        let (edge, split, check) = self.min(limit, phase.initialize())?;
        let (gate, _, [(near, used), (full, _)]) = shape.conditional_copies(split, edge)?;
        let (_, cap, target) = self.min(near, used)?;
        if check != next[lane + 4]
            || full != stop
            || cap != stop
            || !self.guards.within(shape.scope(gate)).any(|g| {
                g.branch == gate && g.taken && g.strict && g.lower == position && g.upper == target
            })
        {
            return None;
        }
        Some(gate)
    }

    fn boundary(
        &self,
        id: u32,
        body: &Tail,
        phase: &Tail,
        begin: Value,
        stop: Value,
        used: Value,
        capacity: u64,
    ) -> Option<u64> {
        let shape = self.shape;
        let (gate, test) = branches(shape, id).find(|(site, _)| {
            shape.true_edge_precedes(*site, body.latch())
                && shape.branch_edge_precedes(*site, false, body.finish())
        })?;
        let [more, keep] = binary(shape, test, Op::BoolAnd, gate)?;
        let [inside, space] = binary(shape, more, Op::BoolAnd, gate)?;
        let [at, end] = binary(shape, inside, Op::U64Lt, gate)?;
        let [count, maximum] = binary(shape, space, Op::U64Lt, gate)?;
        if end != stop
            || count != used
            || shape.u64(maximum)? != capacity
            || project(shape, at) != Some((phase.result(), 5))
        {
            return None;
        }
        let &[split] = scalar(shape, keep, Op::BoolNot, gate)? else {
            return None;
        };
        let (decision, _, [_, (absent, _)]) = shape.conditional_copies(split, shape.site(keep)?)?;
        if shape.boolean(absent)? {
            return None;
        }
        self.guards.within(Some(id)).find_map(|g| {
            let width = g.minimum(shape, g.upper)?;
            let [position, start] = binary(shape, g.upper, Op::U64Sub, g.comparison)?;
            (g.branch == decision
                && g.taken
                && start == begin
                && width > 0
                && project(shape, position) == Some((phase.result(), 5)))
            .then_some(width)
        })
    }

    fn prove(
        &self,
        dag: &mut WorkDag,
        m: &Matches,
        scan: &Indexed,
        root: u32,
        block: u32,
        phase: u32,
    ) -> Result<Blocks, Missing> {
        let shape = self.shape;
        let bad = (
            m.decision,
            "indexed phase must carry the same block position and upper limit",
        );
        let outer = self.tail(root).ok_or(bad)?;
        let body = self.tail(block).ok_or(bad)?;
        let step = self.tail(phase).ok_or(bad)?;
        for (id, tail) in [(root, outer), (block, body), (phase, step)] {
            shape.tail_geometry(id, tail).ok_or(bad)?;
        }
        let init = outer.initialize();
        let &[loan, _, _, _, _, _, _, zero, total, terminate] =
            shape.pack(outer.seed(), init).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, _, _, _, _, _, next, length, flag] =
            shape.pack(outer.next(), outer.latch()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, _, _, _, _, _, _, start, begin, soft, end, _, _] =
            shape.pack(body.seed(), body.initialize()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, _, used, _, _, _, _, again, origin, stop, limit, _, _] =
            shape.pack(body.next(), body.latch()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[returned, _, _, _, _, final_position] =
            shape.pack(body.returned(), body.finish()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, _, _, _, position, base, cutoff, span, _] =
            shape.pack(step.seed(), step.initialize()).ok_or(bad)?
        else {
            return Err(bad);
        };
        if outer.parent().is_some()
            || shape.u64(zero) != Some(0)
            || shape.boolean(terminate) != Some(true)
            || ![8, 9].into_iter().all(|i| shape.invariant_lane(outer, i))
            || shape.lane(outer.carrier(), flag) != Some(9)
            || shape.borrowed_row(loan, init) != Some(scan.loan)
            || start != begin
            || end != length
            || project(shape, next) != Some((body.result(), 5))
            || shape.lane(outer.carrier(), begin) != Some(7)
            || shape.lane(outer.carrier(), length) != Some(8)
            || project(shape, again) != Some((step.result(), 5))
            || project(shape, final_position) != Some((step.result(), 5))
            || returned != used
            || [position, origin, stop, limit].map(|v| shape.lane(body.carrier(), v))
                != [8, 9, 10, 11].map(Some)
            || base != origin
            || span != limit
            || ![9, 10, 11]
                .into_iter()
                .all(|i| shape.invariant_lane(body, i))
            || shape
                .row_origin(scan.length, scan.more.comparison, |v, _| v == total)
                .is_none()
        {
            return Err(bad);
        }
        let (measure, [row]) =
            operands_for(shape, total, Primitive::SequenceLength, init).ok_or(bad)?;
        if shape.borrowed_row(row, measure) != Some(scan.loan) {
            return Err(bad);
        }
        let port = shape
            .plan()
            .inputs()
            .iter()
            .position(|i| i.value() == scan.loan)
            .ok_or(bad)?;
        let n = dag.row_length(port, CompactPortKind::U8).ok_or(bad)?;
        let bounds = lengths::public_bounds(shape, self.guards, scan.loan, init).ok_or(bad)?;
        if bounds.maximum >= 1 << 32 {
            return Err((init, "block observations must fit in the low count half"));
        }
        let (near, condition, [(all, _), (far, at)]) = shape
            .conditional_copies(soft, body.initialize())
            .ok_or(bad)?;
        let [available, threshold] = binary(shape, condition, Op::U64Lt, near).ok_or(bad)?;
        let [from, size] = binary(shape, far, Op::U64Add, at).ok_or(bad)?;
        let width = shape.u64(size).ok_or(bad)?;
        if binary(shape, available, Op::U64Sub, near) != Some([end, begin])
            || from != begin
            || all != end
            || width == 0
            || shape.u64(threshold).ok_or(bad)? < width
        {
            return Err(bad);
        }
        let check = self
            .limits(body, step, origin, position, stop, limit, cutoff)
            .ok_or((
                step.initialize(),
                "indexed phase observation limit must advance",
            ))?;
        let (tokens, capacity) = self.count(dag, m, outer, body, step, n).ok_or((
            m.decision,
            "indexed count must advance once per disjoint token",
        ))?;
        let split = self
            .boundary(block, body, step, origin, stop, used, capacity)
            .ok_or((
                body.finish(),
                "indexed block must close at a positive span or at the token limit",
            ))?;
        let minimum_advance = width.min(split).min(capacity.checked_mul(4).ok_or(bad)?);
        let last = branches(shape, root)
            .find_map(|(site, test)| {
                let [position, n] = binary(shape, test, Op::U64Eq, site)?;
                (project(shape, position) == Some((body.result(), 5))
                    && n == length
                    && shape.true_edge_precedes(site, outer.finish())
                    && shape.branch_edge_precedes(site, false, outer.latch()))
                .then_some(test)
            })
            .ok_or(bad)?;
        let last = branches(shape, root)
            .find_map(|(site, test)| {
                (binary(shape, test, Op::BoolAnd, site) == Some([last, flag])).then_some(test)
            })
            .ok_or((
                outer.latch(),
                "indexed final bit requires the invariant enabled terminal flag",
            ))?;
        let active = dag
            .with_constant(WorkOp::SaturatingSubtract, n, 1)
            .and_then(|v| dag.with_constant(WorkOp::FloorDivide, v, minimum_advance))
            .ok_or(bad)?;
        let one = dag.constant(1);
        let blocks = dag.binary(WorkOp::Add, active, one).ok_or(bad)?;
        let visits = dag.binary(WorkOp::Add, n, blocks).ok_or(bad)?;
        let matches = dag.with_constant(WorkOp::FloorDivide, n, 4).ok_or(bad)?;
        let calls = dag.binary(WorkOp::Add, visits, matches).ok_or(bad)?;
        let scope = |id, body: &Tail, active, terminal| WriterScope {
            source: id,
            parent: body.parent(),
            header: body.header(),
            latch: body.latch(),
            active,
            terminal,
            domain: VisitDomain::WholeCall,
        };
        let mut scopes = vec![
            scope(root, outer, active, one),
            scope(block, body, n, blocks),
            scope(phase, step, matches, visits),
        ];
        for proof in &scan.scopes {
            let terminal = if proof.source == m.lazy {
                matches
            } else {
                calls
            };
            scopes.push(scope(
                proof.source,
                self.tail(proof.source).ok_or(bad)?,
                n,
                terminal,
            ));
        }
        Ok(Blocks {
            maximum: m.maximum,
            scopes,
            tokens,
            begin,
            end: length,
            last,
            block,
            phase,
            port,
            minimum_advance,
            maximum_span: bounds.maximum,
            check,
        })
    }
}
