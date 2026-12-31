//! A sliding parser can request either a fixed full lookahead or
//! a clipped tail. Both use the same capture of the public input,
//! sometimes shortened at a verified interior interval.
use super::super::{
    CompactPortKind, Missing,
    header_runs::branches,
    huffman_tree::add_is,
    match_blocks::project,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Action, Guard, Guards, Kind, Loop, Op, Place, Primitive, Shape, Site, Tail, Transport, Value,
    binary, fill::saturating_sub, interval::Interval, repeat_scan, seek,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, WorkDag};
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "sliding_blocks.rs"]
pub(in super::super) mod blocks;
#[path = "sliding_history.rs"]
pub(in super::super) mod history;
#[path = "sliding_counts.rs"]
mod counts;
#[path = "sliding_phase.rs"]
pub(in super::super) mod phase;
#[path = "sliding_probe.rs"]
pub(in super::super) mod probe;

#[derive(Serialize)]
pub(in super::super) struct Route {
    pub(super) root: u32,
    pub(super) block: u32,
    pub(super) phase: u32,
    pub(super) public: Value,
    pub(super) extent: Value,
    pub(super) port: usize,
    pub(super) cursor: Value,
    pub(super) limit: Value,
    pub(super) word: Value,
    pub(super) reserve: u64,
    pub(super) gate: Guard,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) reads: BTreeMap<Site, Access>,
}

#[derive(Clone, Copy, Serialize)]
pub(in super::super) struct Access {
    guard: Site,
    offset: u64,
    pub(in super::super) length: Expr,
}

struct Check<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    rows: &'a Transport<'a, 'p>,
    guards: &'a Guards,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    intervals: &BTreeMap<u32, Interval>,
) -> BTreeMap<u32, Result<Route, Missing>> {
    let shape = rows.shape;
    let check = Check {
        shape,
        rows,
        guards,
    };
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(i, cycle)| {
            let Loop::Tail(body) = cycle else { return None };
            let parent = check.tail(body.parent()?)?;
            let args = shape.pack(body.seed(), body.initialize())?;
            if !matches!(args.len(), 7 | 8)
                || shape.pack(parent.seed(), parent.initialize())?.len() != 12
                || shape.lane(parent.carrier(), args[4]) != Some(7)
                || shape.lane(parent.carrier(), args[5]) != Some(9)
            {
                return None;
            }
            let block = check.tail(parent.parent()?)?;
            let root = check.tail(block.parent()?)?;
            let seed = shape.pack(root.seed(), root.initialize())?;
            let extent = *seed.get(10)?;
            let (_, choice, [first, all]) = shape.boolean_selection(extent, root.initialize())?;
            let interval = intervals
                .values()
                .find(|p| p.begin == first && p.length == all && p.selected == choice)?;
            Some((
                i as u32,
                check.seek(dag, i as u32, body, parent, extent, interval),
            ))
        })
        .collect()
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

impl<'a, 'p> Check<'a, 'p> {
    fn tail(&self, id: u32) -> Option<&'p Tail> {
        let Loop::Tail(body) = &self.shape.plan().iterations()[id as usize] else {
            return None;
        };
        Some(body)
    }

    fn seek(
        &self,
        dag: &mut WorkDag,
        id: u32,
        body: &Tail,
        parent: &Tail,
        extent: Value,
        interval: &Interval,
    ) -> Result<Route, Missing> {
        let shape = self.shape;
        let init = body.initialize();
        let latch = body.latch();
        let bad = (
            init,
            "sliding seek needs a phase limit inside its current borrowed span",
        );
        shape.tail_geometry(id, body).ok_or(bad)?;
        let args = shape.pack(body.seed(), init).ok_or(bad)?;
        let next = shape.pack(body.next(), latch).ok_or(bad)?;
        let &[_, cursor, word] = shape.pack(body.returned(), body.finish()).ok_or(bad)? else {
            return Err(bad);
        };
        let phase = body.parent().ok_or(bad)?;
        let block = parent.parent().ok_or(bad)?;
        let root = self.tail(block).and_then(|t| t.parent()).ok_or(bad)?;
        let gate = self
            .guards
            .within(Some(id))
            .find(|g| {
                g.lower == cursor
                    && g.strict
                    && shape.lane(body.carrier(), g.upper) == Some(5)
                    && g.reaches(shape, latch)
            })
            .ok_or(bad)?;
        let public = shape.plan().inputs()[interval.port].value();
        let length = dag
            .row_length(interval.port, CompactPortKind::U8)
            .ok_or(bad)?;
        let seed = shape.pack(parent.seed(), parent.initialize()).ok_or(bad)?;
        if shape.borrowed_row(args[0], init) != Some(public)
            || !shape.invariant_lane(body, 0)
            || !shape.invariant_lane(body, 5)
            || shape.lane(body.carrier(), cursor) != Some(4)
            || !add_is(shape, *next.get(4).ok_or(bad)?, cursor, 1, latch)
            || !gate.reaches(shape, shape.site(next[4]).ok_or(bad)?)
            || !shape.invariant_lane(parent, 9)
            || !shape.invariant_lane(parent, 10)
            || shape
                .row_origin(seed[10], parent.initialize(), |v, _| v == extent)
                .is_none()
        {
            return Err(bad);
        }
        seek::bounded(
            self.rows,
            Place::value(seed[9], parent.initialize()),
            extent,
        )
        .ok_or(bad)?;
        let reserve = if args.len() == 7 {
            let entry = parent.initialize();
            self.guards.within(parent.parent()).find_map(|g| {
                let (length, reserved) =
                    super::fill::saturating_difference(shape, g.upper, g.comparison)?;
                (g.lower == seed[9] && g.reaches(shape, entry)
                    && length == seed[10] && (u64::from(u32::BITS / u8::BITS)..=(u64::MAX >> u16::BITS)).contains(&reserved)
                    && self.guards.within(parent.parent()).any(|room| {
                        room.reaches(shape, entry)
                            && room.minimum(shape, length).is_some_and(|n| n >= reserved)
                    })).then_some(reserved)
            }).ok_or(bad)?
        } else {
            0
        };
        let (edge, _, [_, (zero, _)]) = shape
            .conditional_copies(word, body.finish())
            .ok_or((body.finish(), "seek miss needs the zero match word"))?;
        if shape.u64(zero) != Some(0)
            || !self.guards.within(Some(id)).any(|g| {
                g.branch == edge
                    && g.taken
                    && g.strict
                    && g.lower == cursor
                    && g.upper == gate.upper
            })
        {
            return Err(bad);
        }
        let mut proof = Route {
            root,
            block,
            phase,
            public,
            extent,
            port: interval.port,
            cursor,
            limit: gate.upper,
            word,
            reserve,
            gate,
            scopes: vec![scope(id, body, length, dag)],
            reads: BTreeMap::new(),
        };
        self.reads(&mut proof, id, cursor, length, |at, offset| {
            self.guards
                .within(Some(id))
                .find(|g| {
                    g.strict
                        && g.lower == cursor
                        && g.upper == gate.upper
                        && g.reaches(shape, at)
                        && offset <= 1 + reserve
                })
                .map(|g| g.branch)
        });
        self.full_ending(&mut proof, id, length);
        self.lazy(&mut proof, body, length, dag);
        Ok(proof)
    }

    fn reads(
        &self,
        proof: &mut Route,
        id: u32,
        cursor: Value,
        length: Expr,
        check: impl Fn(Site, u64) -> Option<Site>,
    ) {
        let shape = self.shape;
        for (i, block) in shape.plan().blocks().iter().enumerate() {
            if block.iteration() != Some(id) {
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
            let &[row, index] = operands.as_ref() else {
                continue;
            };
            let at = i as Site;
            if template.primitive() != Primitive::MatrixScalarAccess
                || shape.kind(*output) != Some(Kind::U8)
                || shape.borrowed_row(row, at) != Some(proof.public)
            {
                continue;
            }
            let Some(offset) = repeat_scan::offset(shape, index, cursor, at) else {
                continue;
            };
            if offset > 0
                && let Some(guard) = check(at, offset)
            {
                proof.reads.insert(
                    at,
                    Access {
                        guard,
                        offset,
                        length,
                    },
                );
            }
        }
    }

    fn lazy(&self, proof: &mut Route, seek: &Tail, length: Expr, dag: &mut WorkDag) {
        let shape = self.shape;
        let mut parent = proof.phase;
        for prepared in [true, false] {
            if prepared && proof.reserve == 0 {
                continue;
            }
            let Some((id, body, cursor, decision)) = shape
                .plan()
                .iterations()
                .iter()
                .enumerate()
                .find_map(|(i, cycle)| {
                    let Loop::Tail(tail) = cycle else { return None };
                    if tail.parent() != Some(parent) {
                        return None;
                    }
                    let id = i as u32;
                    shape.tail_geometry(id, tail)?;
                    let (cursor, decision) = if prepared {
                        self.prepared(seek, tail, id)?
                    } else {
                        self.deferred(tail, id, proof.extent)?
                    };
                    Some((id, tail, cursor, decision))
                })
            else {
                break;
            };
            proof.scopes.push(scope(id, body, length, dag));
            self.reads(proof, id, cursor, length, |at, offset| {
                if offset != 1 {
                    return None;
                }
                branches(shape, id).find_map(|(edge, test)| {
                    (test == decision && shape.true_edge_precedes(edge, at)).then_some(edge)
                })
            });
            parent = id;
        }
    }

    fn prepared(&self, seek: &Tail, body: &Tail, id: u32) -> Option<(Value, Value)> {
        let shape = self.shape;
        let init = body.initialize();
        let seed = shape.pack(body.seed(), init)?;
        let next = shape.pack(body.next(), body.latch())?;
        if seed.len() != 13
            || next.len() != 13
            || project(shape, seed[7]) != Some((seek.result(), 1))
            || !shape.invariant_lane(body, 10)
            || seed[10] != shape.pack(seek.seed(), seek.initialize())?[5]
            || !shape.definition_precedes(seek.exit(), init)
        {
            return None;
        }
        let [position, one] = binary(shape, next[7], Op::U64Add, body.latch())?;
        if shape.u64(one)? != 1
            || shape.lane(body.carrier(), position) != Some(7)
            || shape.lane(body.carrier(), next[10]) != Some(10)
        {
            return None;
        }
        self.guards.within(body.parent()).find(|g| {
            g.strict
                && g.reaches(shape, init)
                && binary(shape, g.upper, Op::U64BitAnd, g.comparison)
                    .is_some_and(|[source, _]| project(shape, source) == Some((seek.result(), 2)))
        })?;
        self.guards.within(Some(id)).find(|g| {
            g.strict && g.lower == next[7] && g.upper == next[10] && g.reaches(shape, body.latch())
        })?;
        let (_, defer) =
            branches(shape, id).find(|(site, _)| shape.true_edge_precedes(*site, body.latch()))?;
        Some((position, defer))
    }

    fn deferred(&self, body: &Tail, id: u32, extent: Value) -> Option<(Value, Value)> {
        let shape = self.shape;
        let latch = body.latch();
        let next = shape.pack(body.next(), latch)?;
        if next.len() != 12
            || !shape.invariant_lane(body, 9)
            || shape
                .row_origin(next[9], latch, |v, _| v == extent)
                .is_none()
        {
            return None;
        }
        let (record, 6) = project(shape, next[7])? else {
            return None;
        };
        let (choice, defer) =
            branches(shape, id).find(|(edge, _)| shape.true_edge_precedes(*edge, latch))?;
        let (_, [(updated, at), _]) =
            shape.values_selected_by(record, defer, shape.site(next[7])?)?;
        let cursor = *shape.pack(updated, at)?.get(6)?;
        let [position, one] = binary(shape, cursor, Op::U64Add, at)?;
        if shape.u64(one)? != 1 || shape.lane(body.carrier(), position) != Some(7) {
            return None;
        }
        // A nonzero distance excludes the bypass frame and implies
        // that length < min(end - position, nice) on this very visit.
        let (test, live, [_, (no, _)]) = shape.conditional_copies(defer, choice)?;
        let [_, hit] = binary(shape, live, Op::BoolAnd, test)?;
        let [distance, zero] = binary(shape, hit, Op::U64Ne, test)?;
        let (source, 4) = project(shape, distance)? else {
            return None;
        };
        let (gate, _, [_, (miss, used)]) =
            shape.conditional_copies(source, shape.site(distance)?)?;
        if shape.boolean(no)?
            || shape.u64(zero)? != 0
            || shape.u64(*shape.pack(miss, used)?.get(4)?)? != 0
        {
            return None;
        }
        self.guards.within(Some(id)).find(|g| {
            let Some((span, _, clip)) = shape.clipped_limit(g.upper, Some(id), g.comparison) else {
                return false;
            };
            g.branch == gate
                && g.taken
                && g.strict
                && binary(shape, span, Op::U64Sub, clip) == Some([next[9], position])
        })?;
        Some((position, defer))
    }

    // The suffix must end at or before the byte following best. A
    // continued candidate can only carry best < nice: the high rank
    // certificate alone does not establish that bound.
    fn full_ending(&self, proof: &mut Route, id: u32, bytes: Expr) {
        let shape = self.shape;
        if proof.reserve == 0 {
            return;
        }
        for (child, cycle) in shape.plan().iterations().iter().enumerate() {
            let Loop::Tail(tail) = cycle else { continue };
            if tail.parent() != Some(id) {
                continue;
            }
            let child = child as u32;
            let Some((gate, position, best)) = self.ending_rank(proof, id, child, tail) else {
                continue;
            };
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
                let &[row, selector] = operands.as_ref() else {
                    continue;
                };
                if template.primitive() != Primitive::MatrixScalarAccess
                    || shape.kind(*output) != Some(Kind::U8)
                {
                    continue;
                }
                let at = i as Site;
                let Some((base, offset, used)) = seek::address(shape, selector, at) else {
                    continue;
                };
                let Some([start, delta]) = binary(shape, base, Op::U64WrappingAdd, used) else {
                    continue;
                };
                if start == position
                    && (1..=proof.reserve).contains(&offset)
                    && super::fill::saturating_difference(shape, delta, used)
                        .is_some_and(|(n, back)| n == best && back >= offset - 1)
                    && shape.borrowed_row(row, at) == Some(proof.public)
                {
                    proof.reads.insert(
                        at,
                        Access {
                            guard: gate,
                            offset,
                            length: bytes,
                        },
                    );
                }
            }
        }
    }

    fn ending_rank(
        &self,
        proof: &Route,
        id: u32,
        child: u32,
        tail: &Tail,
    ) -> Option<(Site, Value, Value)> {
        let shape = self.shape;
        let init = tail.initialize();
        shape.tail_geometry(child, tail)?;
        let &[_, _, start, _, _, _, floor, _, _] = shape.pack(tail.seed(), init)? else {
            return None;
        };
        let &[_, _, cursor, _, next, _, length, _, _] = shape.pack(tail.next(), tail.latch())?
        else {
            return None;
        };
        if start != proof.cursor
            || !shape.invariant_lane(tail, 2)
            || shape.lane(tail.carrier(), cursor) != Some(2)
        {
            return None;
        }
        let gate = self.guards.within(Some(id)).find(|g| {
            g.lower == start && g.upper == proof.limit && g.strict && g.reaches(shape, init)
        })?;
        let (_, _, [(initial, _), (threshold, _)]) = shape.conditional_copies(floor, init)?;
        let within = |g: Guard, value| {
            g.lower == value && g.strict && shape.u64(g.upper).is_some_and(|n| n <= proof.reserve)
        };
        if shape.u64(initial)? >= proof.reserve
            || !self
                .guards
                .within(Some(id))
                .any(|g| within(g, threshold) && g.reaches(shape, init))
        {
            return None;
        }
        let (frame, 2) = shape.scalar_record_field(next)? else {
            return None;
        };
        if shape.scalar_record_field(length) != Some((frame, 0))
            || !self.guards.within(Some(child)).any(|g| {
                g.strict
                    && shape.scalar_record_field(g.upper) == Some((frame, 2))
                    && g.reaches(shape, tail.latch())
            })
        {
            return None;
        }
        let (_, _, [(hit, yes), (miss, no)]) =
            shape.conditional_copies(frame, shape.site(next)?)?;
        let &[best, _, absent] = shape.pack(miss, no)? else {
            return None;
        };
        let &[improved, _, follow] = shape.pack(hit, yes)? else {
            return None;
        };
        let (edge, _, [_, (zero, _)]) = shape.conditional_copies(follow, shape.site(hit)?)?;
        if shape.u64(absent)? != 0
            || shape.u64(zero)? != 0
            || shape.lane(tail.carrier(), best) != Some(6)
            || !self
                .guards
                .within(Some(child))
                .any(|g| g.branch == edge && g.taken && within(g, improved))
        {
            return None;
        }
        Some((gate.branch, cursor, best))
    }
}
