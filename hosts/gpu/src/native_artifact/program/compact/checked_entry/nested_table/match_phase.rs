//! Compose one literal seek, zero or more successful lazy deferrals,
//! and a whole match. An exhausted seek publishes the phase limit,
//! so a latch always consumes at least the minimum match width.
use super::super::{
    CompactPortKind, Missing,
    match_blocks::project,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Guard, Guards, Loop, Op, Place, Shape, Site, Tail, Transport, Value, binary, packets::Packet,
    seek::Seek,
};
use crate::native_artifact::program::compact_invocation::production_work::{Op as WorkOp, WorkDag};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Phase {
    pub(in super::super) maximum_span: u64,
    pub(super) maximum: u64,
    pub(super) maximum_start: u64,
    pub(in super::super) scope: WriterScope,
    pub(super) seek: u32,
    pub(super) lazy: u32,
    cursor: Value,
    limit: Value,
    stop: Value,
    choice: Site,
    continuation: Guard,
    pub(super) result: Value,
    pub(super) recorded: Value,
    pub(super) written: Site,
}

struct Check<'a, 'p> {
    rows: &'a Transport<'a, 'p>,
    shape: &'a Shape<'a, 'p>,
    guards: &'a Guards,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    seeks: &BTreeMap<u32, Seek>,
    packets: &BTreeMap<u32, Result<Packet, Missing>>,
) -> BTreeMap<u32, Result<Phase, Missing>> {
    let shape = rows.shape;
    let check = Check {
        rows,
        shape,
        guards,
    };
    packets
        .iter()
        .filter_map(|(&lazy, result)| {
            let follow = seeks.get(&lazy)?;
            let first = follow.deferred_from()?;
            let search = seeks.get(&first)?;
            let parent = search.scope.parent?;
            let left = packets.get(&first)?;
            let proof = check.prove(
                dag,
                parent,
                search,
                follow,
                left.as_ref().ok()?,
                result.as_ref().ok()?,
            );
            Some((parent, proof))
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

    fn low_nonzero(&self, test: Value, at: Site) -> Option<Value> {
        let shape = self.shape;
        let [masked, zero] = binary(shape, test, Op::U64Ne, at)?;
        let [word, mask] = binary(shape, masked, Op::U64BitAnd, at)?;
        (shape.u64(zero)? == 0 && shape.u64(mask)? == u64::from(u16::MAX)).then_some(word)
    }

    fn packets(&self, packet: &Packet, value: Value, at: Site) -> Option<()> {
        let shape = self.shape;
        let a = self.tail(packet.wide)?;
        let b = self.tail(packet.narrow)?;
        let leaves = self.rows.sources_until(
            Place::value(value, at),
            |p| p.value == a.result() || p.value == b.result(),
            |_| Some(()),
        )?;
        for leaf in leaves {
            if !leaf.fields.is_empty() {
                return None;
            }
            if shape.u64(leaf.value) == Some(0) {
                continue;
            }
            let body = if leaf.value == a.result() {
                a
            } else if leaf.value == b.result() {
                b
            } else {
                return None;
            };
            if !shape.definition_precedes(body.exit(), leaf.at) {
                return None;
            }
        }
        Some(())
    }

    fn minimum(&self, body: &Tail, packet: &Packet, cursor: Value, limit: Value) -> Option<()> {
        let shape = self.shape;
        let init = body.initialize();
        let &[_, _, start, _, stop, _, bound] = shape.pack(body.seed(), init)? else {
            return None;
        };
        if start != cursor
            || stop != limit
            || shape.lane(body.carrier(), packet.floor) != Some(6)
            || shape.lane(body.carrier(), packet.position) != Some(2)
            || !shape.invariant_lane(body, 6)
            || !shape.invariant_lane(body, 4)
        {
            return None;
        }
        let parent = self.tail(body.parent()?)?;
        let lane = shape.lane(parent.carrier(), bound)?;
        if !shape.invariant_lane(parent, lane) {
            return None;
        }
        let seed = shape.pack(parent.seed(), parent.initialize())?;
        let [minimum, one] = binary(
            shape,
            *seed.get(lane as usize)?,
            Op::U64Sub,
            parent.initialize(),
        )?;
        if shape.u64(one)? != 1 {
            return None;
        }
        raised(self.rows, minimum, parent.initialize())
    }

    fn seek(&self, body: &Tail, seek: &Seek, packet: &Packet) -> Option<()> {
        let shape = self.shape;
        // The active arm can recurse while the exhausted arm performs
        // a nested tally. Bind both exits to the original rank test.
        let (result, at) = shape.identity_before(body.returned(), body.finish(), None);
        let test = shape.branch(seek.guard.branch)?.0;
        let (_, [(found, yes), (empty, no)]) = shape.values_selected_by(result, test, at)?;
        let &[_, position, word] = shape.pack(found, yes)? else {
            return None;
        };
        let &[_, end, zero] = shape.pack(empty, no)? else {
            return None;
        };
        if position != seek.cursor
            || shape.lane(body.carrier(), end) != Some(4)
            || shape.u64(zero)? != 0
        {
            return None;
        }
        seek.active(shape, self.guards, yes)?;
        self.packets(packet, word, yes)?;
        let (_, site) = shape.identity_before(found, yes, None);
        self.guards.within(Some(seek.scope.source)).find(|g| {
            g.minimum(shape, g.upper) == Some(1)
                && g.reaches(shape, site)
                && binary(shape, g.upper, Op::U64BitAnd, g.comparison)
                    .is_some_and(|[v, m]| v == word && shape.u64(m) == Some(u64::from(u16::MAX)))
        })?;
        Some(())
    }

    fn lazy(&self, body: &Tail, packet: &Packet, found: Value) -> Option<()> {
        let shape = self.shape;
        let init = body.initialize();
        let &[_, _, pos, _, word] = shape.pack(body.seed(), init)? else {
            return None;
        };
        let &[_, _, _, _, next] = shape.pack(body.next(), body.latch())? else {
            return None;
        };
        let &[_, cursor, previous] = shape.pack(body.returned(), body.finish())? else {
            return None;
        };
        if project(shape, pos) != Some((found, 1))
            || project(shape, word) != Some((found, 2))
            || shape.lane(body.carrier(), cursor) != Some(2)
            || shape.lane(body.carrier(), previous) != Some(4)
        {
            return None;
        }
        let wide = self.tail(packet.wide)?;
        let (test, _, [(length, _), (lower, arm)]) =
            shape.conditional_copies(packet.floor, wide.initialize())?;
        let [old, bits] = binary(shape, length, Op::U64ShrWrap, test)?;
        let [base, one] = binary(shape, lower, Op::U64WrappingSub, arm)?;
        if old != previous || shape.u64(bits)? != 16 || base != length || shape.u64(one)? != 1 {
            return None;
        }
        self.packets(packet, next, body.latch())
    }
    fn prove(
        &self,
        dag: &mut WorkDag,
        id: u32,
        search: &Seek,
        look: &Seek,
        first: &Packet,
        lazy: &Packet,
    ) -> Result<Phase, Missing> {
        let shape = self.shape;
        let bad = (
            search.scope.header,
            "phase must carry the current position, input limit and match floor",
        );
        let body = self.tail(id).ok_or(bad)?;
        shape.tail_geometry(id, body).ok_or(bad)?;
        let seek = self.tail(search.scope.source).ok_or(bad)?;
        let follow = self.tail(look.scope.source).ok_or(bad)?;
        let latch = body.latch();
        let &[_, _, _, _, stop, _, limit, _, _] = shape.pack(body.next(), latch).ok_or(bad)? else {
            return Err(bad);
        };
        let (step, 3) = project(shape, stop).ok_or(bad)? else {
            return Err(bad);
        };
        let &[_, _, cursor, _, _, _, _] = shape.pack(seek.seed(), seek.initialize()).ok_or(bad)?
        else {
            return Err(bad);
        };
        if shape.lane(body.carrier(), cursor) != Some(4)
            || shape.lane(body.carrier(), limit) != Some(6)
            || !shape.invariant_lane(body, 6)
            || step != shape.packed_source(body.returned(), body.finish())
            || search.length != look.length
            || search.public != look.public
        {
            return Err(bad);
        }
        self.minimum(seek, first, cursor, limit).ok_or((
            seek.initialize(),
            "initial match floor must be at least three in every phase",
        ))?;
        self.seek(seek, search, first).ok_or((
            seek.initialize(),
            "phase seek must return a live position or the exact stop",
        ))?;
        self.lazy(follow, lazy, seek.result()).ok_or((
            follow.initialize(),
            "each deferred position must carry its matching word",
        ))?;
        let bad = (
            latch,
            "a continuing phase requires a complete match from its own seek",
        );
        let continuation = self
            .guards
            .within(Some(id))
            .find(|g| {
                g.upper == limit
                    && g.strict
                    && g.reaches(shape, latch)
                    && project(shape, g.lower) == Some((step, 3))
            })
            .ok_or(bad)?;
        if !shape.branch_edge_precedes(continuation.branch, !continuation.taken, body.finish())
            || shape.site(shape.branch(continuation.branch).ok_or(bad)?.0)
                != Some(continuation.comparison)
        {
            return Err(bad);
        }
        let (choice, test, [(matched, yes), (exhausted, no)]) = shape
            .conditional_copies(step, shape.site(stop).ok_or(bad)?)
            .ok_or(bad)?;
        let tested = self.low_nonzero(test, choice).ok_or(bad)?;
        let &[_, _, tokens, advance] = shape.pack(matched, yes).ok_or(bad)? else {
            return Err(bad);
        };
        let &[_, _, _, end] = shape.pack(exhausted, no).ok_or(bad)? else {
            return Err(bad);
        };
        let [position, length] = binary(shape, advance, Op::U64WrappingAdd, yes).ok_or(bad)?;
        let [word, by] = binary(shape, length, Op::U64ShrWrap, yes).ok_or(bad)?;
        if project(shape, tested) != Some((seek.result(), 2))
            || project(shape, end) != Some((seek.result(), 1))
            || !shape.true_edge_precedes(choice, follow.initialize())
            || !shape.definition_precedes(seek.exit(), choice)
            || !shape.definition_precedes(follow.exit(), shape.site(word).ok_or(bad)?)
            || project(shape, position) != Some((follow.result(), 1))
            || project(shape, word) != Some((follow.result(), 2))
            || shape.u64(by) != Some(16)
        {
            return Err(bad);
        }
        let (pair, 1) = project(shape, tokens).ok_or(bad)? else {
            return Err(bad);
        };
        let &[_, recorded] = shape
            .pack(pair, shape.site(tokens).ok_or(bad)?)
            .ok_or(bad)?
        else {
            return Err(bad);
        };
        let written = shape.site(recorded).ok_or(bad)?;
        let port = shape
            .plan()
            .inputs()
            .iter()
            .position(|p| p.value() == search.public)
            .ok_or(bad)?;
        let bytes = dag.row_length(port, CompactPortKind::U8).ok_or(bad)?;
        let scope = WriterScope {
            source: id,
            header: body.header(),
            latch,
            parent: body.parent(),
            active: dag
                .with_constant(WorkOp::FloorDivide, bytes, 4)
                .ok_or(bad)?,
            terminal: dag.constant(1),
            domain: VisitDomain::PerActivation,
        };
        if first.maximum != lazy.maximum || first.maximum_span != lazy.maximum_span {
            return Err(bad);
        }
        // A token records either the first hit or a deferred hit. Both
        // require an active seek on this input, with its own clipped limit.
        let maximum_start = first.maximum_span
            .checked_sub(search.room.min(look.room))
            .ok_or(bad)?;
        Ok(Phase {
            maximum_start,
            maximum_span: first.maximum_span,
            maximum: first.maximum,
            scope,
            seek: search.scope.source,
            lazy: look.scope.source,
            cursor,
            limit,
            stop,
            choice,
            continuation,
            result: step,
            recorded,
            written,
        })
    }
}

pub(super) fn raised(rows: &Transport<'_, '_>, value: Value, at: Site) -> Option<()> {
    let shape = rows.shape;
    let raised = |p: &Place| {
        if shape.u64(p.value).is_some_and(|n| n >= 4) {
            return true;
        }
        let Some((branch, test, [raised, raw])) = shape.boolean_selection(p.value, p.at) else {
            return false;
        };
        shape.u64(raised).is_some_and(|n| n >= 4)
            && binary(shape, test, Op::U64Lt, branch) == Some([raw, raised])
    };
    let leaves = rows.sources_until(
        Place::value(value, at),
        |p| p.fields.is_empty() && raised(p),
        |_| Some(()),
    )?;
    leaves
        .iter()
        .all(|p| p.fields.is_empty() && raised(p))
        .then_some(())
}
