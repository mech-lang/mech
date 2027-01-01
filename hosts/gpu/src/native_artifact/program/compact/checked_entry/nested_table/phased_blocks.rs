//! A block is a sequence of bounded phases. The recalculation point
//! stays strictly above begin until the end, even if a match crossed
//! it in the preceding phase. The next check therefore advances.
use super::super::{
    CompactPortKind, Missing,
    header_runs::branches,
    match_blocks::project,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{Guards, Loop, Op, Shape, Site, Tail, Value, binary, phase::Phase, seek::Seek};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Blocks {
    pub(in super::super) maximum_span: u64,
    pub(in super::super) maximum: u64,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) tokens: TokenSlots,
    pub(in super::super) port: usize,
    pub(in super::super) begin: Value,
    pub(in super::super) end: Value,
    pub(in super::super) next: Value,
    pub(in super::super) last: Value,
    pub(in super::super) block: u32,
    phase: u32,
    pub(in super::super) minimum_advance: u64,
    recalc: Site,
}

#[derive(Serialize, Clone, Copy)]
pub(in super::super) struct TokenSlots {
    pub(in super::super) lower: crate::native_artifact::compact_runtime::RelativeFields,
    pub(in super::super) cache_shift: u64,
    pub(in super::super) site: Site,
    pub(in super::super) extent: Expr,
    pub(in super::super) token: Value,
    pub(in super::super) position: Value,
    pub(in super::super) length: Value,
    pub(in super::super) count: Value,
}

struct Check<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    guards: &'a Guards,
}

#[path = "accumulated_slots.rs"]
mod slots;

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    seeks: &BTreeMap<u32, Seek>,
    phases: &BTreeMap<u32, Result<Phase, Missing>>,
) -> BTreeMap<u32, Result<Blocks, Missing>> {
    let check = Check { shape, guards };
    phases
        .values()
        .filter_map(|p| {
            let phase = p.as_ref().ok()?;
            let group = phase.scope.parent?;
            let block = check.tail(group)?;
            let root = block.parent()?;
            Some((root, check.blocks(dag, seeks, phase, root, group)))
        })
        .collect()
}

impl<'a, 'p> Check<'a, 'p> {
    fn tail(&self, id: u32) -> Option<&'p Tail> {
        let Loop::Tail(body) = &self.shape.plan().iterations()[id as usize] else {
            return None;
        };
        Some(body)
    }

    fn min(&self, value: Value, at: Site) -> Option<(Site, Value, Value)> {
        let (edge, test, [a, b]) = self.shape.boolean_selection(value, at)?;
        (binary(self.shape, test, Op::U64Lt, edge)? == [a, b]).then_some((edge, a, b))
    }

    fn limits(
        &self,
        block: &Tail,
        phase: &Tail,
        begin: Value,
        position: Value,
        end: Value,
        limit: Value,
    ) -> Option<Site> {
        let shape = self.shape;
        let init = block.initialize();
        let start = phase.initialize();
        let seed = shape.pack(block.seed(), init)?;
        let next = shape.pack(block.next(), block.latch())?;
        let [base, delta] = binary(shape, *seed.get(11)?, Op::U64Add, init)?;
        let (clip, room, size) = self.min(delta, init)?;
        if base != seed[8]
            || shape.u64(size)? == 0
            || binary(shape, room, Op::U64Sub, clip)? != [seed[9], base]
        {
            return None;
        }
        let (guard, recalc, [(proposed, used), (previous, _)]) =
            shape.conditional_copies(*next.get(11)?, start)?;
        let [adaptive, reached] = binary(shape, recalc, Op::BoolAnd, guard)?;
        if shape.lane(block.carrier(), previous) != Some(11)
            || binary(shape, reached, Op::U64Ge, guard)? != [position, previous]
        {
            return None;
        }
        let [old, increment] = binary(shape, proposed, Op::U64Add, used)?;
        let (test, remaining, progress) = self.min(increment, used)?;
        if old != previous
            || binary(shape, remaining, Op::U64Sub, test)? != [end, previous]
            || binary(shape, progress, Op::U64Sub, test)? != [position, begin]
        {
            return None;
        }
        // If position >= previous > begin, the positive difference
        // position - begin exceeds position - previous. The other
        // alternative reaches end. Otherwise previous already suffices.
        let (_, [(bounded, at), (entire, _)]) = shape.values_selected_by(limit, adaptive, start)?;
        let (test, cap, check) = self.min(bounded, at)?;
        if check != next[11] || entire != end {
            return None;
        }
        let (guard, _, [(near, arm), (all, _)]) = shape.conditional_copies(cap, test)?;
        let (_, base, target) = self.min(near, arm)?;
        if base != end
            || all != end
            || !self.guards.within(shape.scope(guard)).any(|g| {
                g.branch == guard && g.taken && g.strict && g.lower == position && g.upper == target
            })
        {
            return None;
        }
        Some(guard)
    }

    fn split(
        &self,
        body: &Tail,
        phase: &Tail,
        begin: Value,
        end: Value,
        stop: Value,
    ) -> Option<u64> {
        let shape = self.shape;
        let id = shape.scope(body.header())?;
        let (edge, condition) = branches(shape, id).find(|(edge, _)| {
            shape.true_edge_precedes(*edge, body.latch())
                && shape.branch_edge_precedes(*edge, false, body.finish())
        })?;
        let [remaining, keep] = binary(shape, condition, Op::BoolAnd, edge)?;
        if binary(shape, remaining, Op::U64Lt, edge)? != [stop, end]
            || project(shape, stop) != Some((phase.result(), 3))
        {
            return None;
        }
        let &[split] = super::super::huffman_tree::scalar(shape, keep, Op::BoolNot, edge)? else {
            return None;
        };
        let (gate, _, [_, (absent, _)]) = shape.conditional_copies(split, shape.site(keep)?)?;
        if shape.boolean(absent) != Some(false) {
            return None;
        }
        self.guards.within(Some(id)).find_map(|g| {
            let width = g.minimum(shape, g.upper)?;
            (g.branch == gate
                && g.taken
                && width > 0
                && binary(shape, g.upper, Op::U64Sub, g.comparison)? == [stop, begin])
            .then_some(width)
        })
    }

    fn blocks(
        &self,
        dag: &mut WorkDag,
        seeks: &BTreeMap<u32, Seek>,
        proof: &Phase,
        root: u32,
        group: u32,
    ) -> Result<Blocks, Missing> {
        let shape = self.shape;
        let bad = (
            proof.scope.header,
            "phase must start and end at the current block position",
        );
        let outer = self.tail(root).ok_or(bad)?;
        let body = self.tail(group).ok_or(bad)?;
        let phase = self.tail(proof.scope.source).ok_or(bad)?;
        let first = seeks.get(&proof.seek).ok_or(bad)?;
        shape.tail_geometry(root, outer).ok_or(bad)?;
        shape.tail_geometry(group, body).ok_or(bad)?;
        let init = outer.initialize();
        let &[_, input, _, _, _, _, zero, total] = shape.pack(outer.seed(), init).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, _, _, _, _, next, length] =
            shape.pack(outer.next(), outer.latch()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, _, _, _, _, _, start, begin, cap, _, _] =
            shape.pack(body.seed(), body.initialize()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, _, _, _, _, _, stop, origin, end, _, _] =
            shape.pack(body.next(), body.latch()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, _, returned] = shape.pack(body.returned(), body.finish()).ok_or(bad)? else {
            return Err(bad);
        };
        let &[_, _, _, _, position, limit, cut, _, _] =
            shape.pack(phase.seed(), phase.initialize()).ok_or(bad)?
        else {
            return Err(bad);
        };
        if outer.parent().is_some()
            || shape.u64(zero) != Some(0)
            || first.length != total
            || shape.borrowed_row(input, init) != Some(first.public)
            || ![1, 7].into_iter().all(|i| shape.invariant_lane(outer, i))
            || shape.lane(outer.carrier(), begin) != Some(6)
            || start != begin
            || cap != length
            || shape.lane(outer.carrier(), length) != Some(7)
            || project(shape, next) != Some((body.result(), 3))
            || shape.lane(body.carrier(), position) != Some(7)
            || shape.lane(body.carrier(), origin) != Some(8)
            || shape.lane(body.carrier(), end) != Some(9)
            || limit != end
            || ![8, 9].into_iter().all(|i| shape.invariant_lane(body, i))
            || stop != returned
            || project(shape, stop) != Some((phase.result(), 3))
            || !shape.definition_precedes(phase.exit(), shape.site(stop).ok_or(bad)?)
            || !shape.definition_precedes(body.exit(), shape.site(next).ok_or(bad)?)
        {
            return Err(bad);
        }
        let recalc = self
            .limits(body, phase, origin, position, end, cut)
            .ok_or((
                phase.initialize(),
                "phase limit could stall or exceed the block",
            ))?;
        let minimum_advance = self
            .split(body, phase, origin, end, stop)
            .ok_or((body.finish(), "a nonterminal split needs a positive span"))?;
        let last = branches(shape, root)
            .find_map(|(gate, test)| {
                let [value, n] = binary(shape, test, Op::U64Eq, gate)?;
                (n == length
                    && project(shape, value) == Some((body.result(), 3))
                    && shape.true_edge_precedes(gate, outer.finish())
                    && shape.branch_edge_precedes(gate, false, outer.latch()))
                .then_some(test)
            })
            .ok_or((
                outer.latch(),
                "block end must be compared with the same input length",
            ))?;
        let port = shape
            .plan()
            .inputs()
            .iter()
            .position(|p| p.value() == first.public)
            .ok_or(bad)?;
        let n = dag.row_length(port, CompactPortKind::U8).ok_or(bad)?;
        let matches = dag.with_constant(WorkOp::FloorDivide, n, 4).ok_or(bad)?;
        let tokens = self.slots(outer, body, phase, proof, matches).ok_or((
            proof.written,
            "packed counters must initialize the next slot with a whole current match",
        ))?;
        let active = dag
            .with_constant(WorkOp::SaturatingSubtract, n, 1)
            .and_then(|x| dag.with_constant(WorkOp::FloorDivide, x, minimum_advance))
            .ok_or(bad)?;
        let one = dag.constant(1);
        let blocks = dag.binary(WorkOp::Add, active, one).ok_or(bad)?;
        let visits = dag.binary(WorkOp::Add, n, blocks).ok_or(bad)?;
        let calls = dag.binary(WorkOp::Add, visits, matches).ok_or(bad)?;
        let mut scopes = Vec::new();
        let mut include = |source: u32, tail: &Tail, active, terminal| {
            scopes.push(WriterScope {
                source,
                header: tail.header(),
                latch: tail.latch(),
                parent: tail.parent(),
                active,
                terminal,
                domain: VisitDomain::WholeCall,
            })
        };
        include(root, outer, active, one);
        include(group, body, n, blocks);
        include(proof.scope.source, phase, matches, visits);
        include(proof.seek, self.tail(proof.seek).ok_or(bad)?, n, calls);
        include(proof.lazy, self.tail(proof.lazy).ok_or(bad)?, n, matches);
        self.tally(seeks, proof, &mut include, n, visits).ok_or((
            first.scope.header,
            "tail tally must cover just the terminal seek interval",
        ))?;
        Ok(Blocks {
            maximum_span: proof.maximum_span,
            maximum: proof.maximum,
            scopes,
            tokens,
            port,
            begin,
            end: length,
            next,
            last,
            block: group,
            phase: proof.scope.source,
            minimum_advance,
            recalc,
        })
    }
}
