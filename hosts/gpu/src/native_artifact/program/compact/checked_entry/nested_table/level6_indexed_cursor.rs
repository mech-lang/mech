//! Advance an indexed seek by one plus an optional number of dead
//! links. The trailing-zero count can skip a full group only on an
//! edge that established room in both the input and the link row.
use super::super::{
    CompactPortKind, Missing,
    header_runs::branches,
    huffman_tree::{add_is, scalar},
    level6_scopes::Coverage,
    match_blocks::project,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Action, Guard, Guards, Kind, Loop, Op, Place, Primitive, Shape, Site, Tail, Transport, Value,
    binary, operands_for, repeat_scan, seek,
};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use serde::Serialize;
use std::collections::BTreeMap;
#[path = "level6_indexed_ending.rs"]
mod endings;

#[path = "level6_indexed_links.rs"]
pub(in super::super) mod links;

#[derive(Serialize)]
pub(in super::super) struct Indexed {
    pub(super) chains: BTreeMap<u32, links::Chain>,
    endings: BTreeMap<u32, endings::Ending>,
    pub(super) position: Value,
    pub(super) stop: Value,
    pub(super) length: Value,
    pub(super) loan: Value,
    pub(super) test: Value,
    pub(super) more: Guard,
    group: [Guard; 2],
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) reads: BTreeMap<Site, Access>,
}

#[derive(Clone, Copy, Serialize)]
pub(in super::super) struct Access {
    offset: u64,
    guard: Guard,
    #[serde(serialize_with = "super::super::super::production_entry::serialize_kind")]
    pub(in super::super) kind: CompactPortKind,
    pub(in super::super) length: Expr,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    coverage: &Coverage,
) -> BTreeMap<u32, Result<Indexed, Missing>> {
    let shape = rows.shape;
    coverage
        .uncovered(shape)
        .into_iter()
        .filter_map(|(id, _)| {
            let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            let &[_, _, advance, stop, length, _] = shape.pack(body.next(), body.latch())? else {
                return None;
            };
            let [after, extra] = binary(shape, advance, Op::U64WrappingAdd, body.latch())?;
            let [position, one] = binary(shape, after, Op::U64WrappingAdd, body.latch())?;
            if shape.u64(one)? != 1 || shape.lane(body.carrier(), position) != Some(2) {
                return None;
            }
            let check = Check {
                shape,
                rows,
                guards,
            };
            Some((
                id,
                check.prove(dag, id, body, position, stop, length, after, extra),
            ))
        })
        .collect()
}

struct Check<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    rows: &'a Transport<'a, 'p>,
    guards: &'a Guards,
}

impl<'a, 'p> Check<'a, 'p> {
    fn prove(
        &self,
        dag: &mut WorkDag,
        id: u32,
        body: &Tail,
        position: Value,
        stop: Value,
        length: Value,
        after: Value,
        extra: Value,
    ) -> Result<Indexed, Missing> {
        let shape = self.shape;
        let latch = body.latch();
        let bad = (latch, "indexed seek must stop within the captured input");
        shape.tail_geometry(id, body).ok_or(bad)?;
        let &[_, _, start, _, _, _] = shape.pack(body.seed(), body.initialize()).ok_or(bad)? else {
            return Err(bad);
        };
        if shape.lane(body.carrier(), stop) != Some(3)
            || !shape.invariant_lane(body, 3)
            || shape.lane(body.carrier(), length) != Some(4)
            || !shape.invariant_lane(body, 4)
        {
            return Err(bad);
        }
        let after_site = shape.site(after).ok_or(bad)?;
        let more = self
            .guards
            .within(Some(id))
            .find(|g| {
                g.lower == position
                    && g.upper == stop
                    && g.strict
                    && g.reaches(shape, latch)
                    && g.reaches(shape, after_site)
            })
            .ok_or(bad)?;
        let sources = self.rows.sources(Place::value(length, latch)).ok_or(bad)?;
        let [n] = sources.as_slice() else {
            return Err(bad);
        };
        let (measure, [row]) =
            operands_for(shape, n.value, Primitive::SequenceLength, n.at).ok_or(bad)?;
        let loan = shape.borrowed_row(row, measure).ok_or(bad)?;
        if !n.fields.is_empty() {
            return Err(bad);
        }
        seek::bounded(self.rows, Place::value(stop, latch), n.value).ok_or(bad)?;
        let port = shape
            .plan()
            .inputs()
            .iter()
            .position(|p| p.value() == loan)
            .ok_or(bad)?;
        let bytes = dag.row_length(port, CompactPortKind::U8).ok_or(bad)?;
        let links = dag
            .with_constant(WorkOp::SaturatingSubtract, bytes, 3)
            .ok_or(bad)?;
        let group = self
            .group(body, after, extra, stop, length)
            .ok_or((latch, "a grouped link skip needs room at both limits"))?;
        let &[_, _, returned, _, distance] =
            shape.pack(body.returned(), body.finish()).ok_or(bad)?
        else {
            return Err(bad);
        };
        if position != returned {
            return Err(bad);
        }
        let (step, 3) = project(shape, distance).ok_or(bad)? else {
            return Err(bad);
        };
        let (_, test, [_, (empty, used)]) = shape
            .conditional_copies(step, shape.site(distance).ok_or(bad)?)
            .ok_or(bad)?;
        let &[_, _, _, zero] = shape.pack(empty, used).ok_or(bad)? else {
            return Err(bad);
        };
        if shape.u64(zero) != Some(0)
            || binary(shape, test, Op::U64Lt, used) != Some([position, stop])
        {
            return Err(bad);
        }
        let mut proof = Indexed {
            chains: BTreeMap::new(),
            endings: BTreeMap::new(),
            position,
            stop,
            length,
            loan,
            test,
            more,
            group,
            scopes: vec![scope(id, body, bytes, dag)],
            reads: BTreeMap::new(),
        };
        self.reads(&mut proof, id, position, length, bytes, links, None);
        for (i, cycle) in shape.plan().iterations().iter().enumerate() {
            let Loop::Tail(sibling) = cycle else { continue };
            if sibling.parent() != body.parent() {
                continue;
            }
            let child = i as u32;
            if self.tally(child, sibling, body, start).is_some() {
                proof.scopes.push(scope(child, sibling, bytes, dag));
            } else if let Some((after, end, guard, decision)) =
                self.deferred(child, sibling, body, n.value)
            {
                proof.scopes.push(scope(child, sibling, bytes, dag));
                self.reads(
                    &mut proof,
                    child,
                    after,
                    end,
                    bytes,
                    links,
                    Some((guard, decision)),
                );
            }
        }
        Ok(proof)
    }

    fn group(
        &self,
        body: &Tail,
        after: Value,
        extra: Value,
        stop: Value,
        length: Value,
    ) -> Option<[Guard; 2]> {
        let shape = self.shape;
        let (edge, _, [(offset, used), (zero, _)]) =
            shape.conditional_copies(extra, body.latch())?;
        let [count, shift] = binary(shape, offset, Op::U64ShrWrap, used)?;
        let &[_] = scalar(shape, count, Op::U64Ctz, used)? else {
            return None;
        };
        if shape.u64(shift)? != 4 || shape.u64(zero)? != 0 {
            return None;
        }
        let guard = |limit, delta| {
            self.guards.within(shape.scope(edge)).find(|g| {
                g.branch == edge
                    && g.taken
                    && g.upper == limit
                    && repeat_scan::offset(shape, g.lower, after, g.comparison) == Some(delta)
            })
        };
        Some([guard(stop, 4)?, guard(length, 8)?])
    }

    fn tally(&self, id: u32, body: &Tail, seek: &Tail, start: Value) -> Option<()> {
        let shape = self.shape;
        let init = body.initialize();
        let &[_, _, count, zero, _] = shape.pack(body.seed(), init)? else {
            return None;
        };
        let &[_, _, limit, next, _] = shape.pack(body.next(), body.latch())? else {
            return None;
        };
        let [end, base] = binary(shape, count, Op::U64Sub, init)?;
        shape.tail_geometry(id, body)?;
        let (rank, upper) = shape.rank_guard(id, body)?;
        if shape.u64(zero)? != 0
            || base != start
            || project(shape, end) != Some((seek.result(), 2))
            || !shape.definition_precedes(seek.exit(), shape.site(end)?)
            || upper != limit
            || shape.lane(body.carrier(), limit) != Some(2)
            || !shape.invariant_lane(body, 2)
            || shape.lane(body.carrier(), rank) != Some(3)
            || !add_is(shape, next, rank, 1, body.latch())
            || !self.guards.within(Some(id)).any(|g| {
                g.strict && g.lower == rank && g.upper == limit && g.reaches(shape, body.latch())
            })
        {
            return None;
        }
        Some(())
    }

    fn deferred(
        &self,
        id: u32,
        body: &Tail,
        seek: &Tail,
        length: Value,
    ) -> Option<(Value, Value, Guard, Site)> {
        let shape = self.shape;
        let init = body.initialize();
        let &[_, _, _, _, _, start, _, _, _, _] = shape.pack(body.seed(), init)? else {
            return None;
        };
        let &[_, _, _, _, _, after, _, end, _, gap] = shape.pack(body.next(), body.latch())? else {
            return None;
        };
        shape.tail_geometry(id, body)?;
        let [cursor, one] = binary(shape, after, Op::U64WrappingAdd, body.latch())?;
        let (result, 3) = project(shape, gap)? else {
            return None;
        };
        if project(shape, start) != Some((seek.result(), 2))
            || !shape.definition_precedes(seek.exit(), shape.site(start)?)
            || shape.u64(one)? != 1
            || shape.lane(body.carrier(), cursor) != Some(5)
            || shape.lane(body.carrier(), end) != Some(7)
            || !shape.invariant_lane(body, 7)
            || !self.guards.within(body.parent()).any(|g| {
                g.strict
                    && g.reaches(shape, init)
                    && project(shape, g.upper) == Some((seek.result(), 4))
            })
        {
            return None;
        }
        shape.row_origin(end, body.latch(), |v, _| v == length)?;
        let (decision, gate) = branches(shape, id).find_map(|(branch, predicate)| {
            shape
                .true_edge_precedes(branch, body.latch())
                .then_some(())?;
            let (test, live, [_, (absent, _)]) = shape.conditional_copies(predicate, branch)?;
            let [selected, zero] = binary(shape, live, Op::U64Ne, test)?;
            if shape.boolean(absent)?
                || shape.u64(zero)? != 0
                || project(shape, selected) != Some((result, 3))
            {
                return None;
            }
            let (gate, _, [_, (empty, at)]) =
                shape.conditional_copies(result, shape.site(selected)?)?;
            let &[_, _, _, none] = shape.pack(empty, at)? else {
                return None;
            };
            (shape.u64(none)? == 0).then_some((branch, gate))
        })?;
        let enough = self.guards.within(Some(id)).find(|g| {
            g.branch == gate
                && g.taken
                && g.minimum(shape, g.upper).is_some_and(|n| n >= 6)
                && binary(shape, g.upper, Op::U64WrappingSub, g.comparison) == Some([end, cursor])
        })?;
        Some((after, end, enough, decision))
    }

    fn reads(
        &self,
        proof: &mut Indexed,
        id: u32,
        position: Value,
        length: Value,
        bytes: Expr,
        links: Expr,
        deferred: Option<(Guard, Site)>,
    ) {
        let shape = self.shape;
        for (i, block) in shape.plan().blocks().iter().enumerate() {
            if block.iteration() != Some(id) {
                continue;
            }
            let at = i as Site;
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            let &[row, selector] = operands.as_ref() else {
                continue;
            };
            if template.primitive() != Primitive::MatrixScalarAccess {
                continue;
            }
            let (kind, extent) = match shape.kind(*output) {
                Some(Kind::U8) => (CompactPortKind::U8, bytes),
                Some(Kind::U16) => (CompactPortKind::U16Row, links),
                _ => continue,
            };
            if kind == CompactPortKind::U8
                && !self
                    .rows
                    .sources(Place::value(row, at))
                    .is_some_and(|leaves| {
                        leaves
                            .iter()
                            .all(|p| p.fields.is_empty() && p.value == proof.loan)
                    })
            {
                continue;
            }
            let Some((offset, guard)) =
                self.access(proof, id, position, length, selector, at, kind, deferred)
            else {
                continue;
            };
            proof.reads.insert(
                at,
                Access {
                    offset,
                    guard,
                    kind,
                    length: extent,
                },
            );
        }
        self.endings(proof, id, position, length, bytes, links);
    }

    fn access(
        &self,
        proof: &Indexed,
        id: u32,
        position: Value,
        length: Value,
        selector: Value,
        at: Site,
        kind: CompactPortKind,
        deferred: Option<(Guard, Site)>,
    ) -> Option<(u64, Guard)> {
        let shape = self.shape;
        let byte = kind == CompactPortKind::U8;
        if let Some((guard, decision)) = deferred {
            let [cursor, _] = binary(shape, position, Op::U64WrappingAdd, at)?;
            if byte
                && shape.true_edge_precedes(decision, at)
                && add_is(shape, selector, cursor, 1, at)
            {
                return Some((1, guard));
            }
            let offset = repeat_scan::offset(shape, selector, position, at)?;
            if guard.reaches(shape, at) && (1..=if byte { 5 } else { 2 }).contains(&offset) {
                return Some((offset, guard));
            }
            return None;
        }
        let offset = repeat_scan::offset(shape, selector, position, at)?;
        if !byte && (2..=5).contains(&offset) && proof.group[1].reaches(shape, at) {
            return Some((offset, proof.group[1]));
        }
        if offset == 0
            || offset > if byte { 5 } else { 2 }
            || !branches(shape, id)
                .any(|(site, test)| test == proof.test && shape.true_edge_precedes(site, at))
        {
            return None;
        }
        let guard = self.guards.within(Some(id)).find(|g| {
            if !g.minimum(shape, g.upper).is_some_and(|n| n >= 5) {
                return false;
            }
            let Some((span, _, edge)) = shape.clipped_limit(g.upper, Some(id), g.comparison) else {
                return false;
            };
            if binary(shape, span, Op::U64WrappingSub, edge) != Some([length, position]) {
                return false;
            }
            if g.reaches(shape, at) {
                return true;
            }
            // A rejected distance has a sentinel value. A successful
            // comparison below that sentinel implies the guarded load.
            self.guards.within(Some(id)).any(|live| {
                let Some((gate, _, [_, (absent, _)])) =
                    shape.conditional_copies(live.lower, live.comparison)
                else {
                    return false;
                };
                g.taken
                    && g.branch == gate
                    && live.strict
                    && live.reaches(shape, at)
                    && shape
                        .u64(live.upper)
                        .zip(shape.u64(absent))
                        .is_some_and(|(limit, n)| limit <= n)
            })
        })?;
        Some((offset, guard))
    }
}

fn scope(id: u32, body: &Tail, active: Expr, dag: &mut WorkDag) -> WriterScope {
    WriterScope {
        source: id,
        parent: body.parent(),
        header: body.header(),
        latch: body.latch(),
        active,
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    }
}
