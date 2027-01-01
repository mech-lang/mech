//! An adaptive cursor can enter at a clipped position and advance by
//! one of two positive strides. Check the remaining width on the edge
//! that actually selects each stride, and again at every load.
use super::super::{
    CompactPortKind,
    writer_scope_coverage::Coverage,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Guard, Guards, Loop, Op, Place, Primitive, Shape, Site, Tail, Transport, Value, binary,
    operands_for, repeat_scan,
};
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Cursor {
    public: Value,
    limit: Value,
    position: Value,
    entry: Site,
    advance: Site,
    minimum: u64,
    strides: [(Guard, u64); 2],
    pub(in super::super) scope: WriterScope,
}

#[derive(Serialize)]
pub(in super::super) struct Access {
    offset: u64,
    guard: Guard,
}

impl Cursor {
    pub(in super::super) fn access(
        &self,
        shape: &Shape<'_, '_>,
        guards: &Guards,
        row: Value,
        selector: Value,
        at: Site,
    ) -> Option<Access> {
        if shape.borrowed_row(row, at)? != self.public {
            return None;
        }
        let offset = repeat_scan::offset(shape, selector, self.position, at)?;
        if offset == 0 {
            return None;
        }
        let guard = guards
            .within(shape.scope(at))
            .find(|g| room(shape, *g, self.limit, self.position, offset) && g.reaches(shape, at))?;
        Some(Access { offset, guard })
    }
}

fn room(shape: &Shape<'_, '_>, guard: Guard, limit: Value, cursor: Value, needed: u64) -> bool {
    guard
        .minimum(shape, guard.upper)
        .is_some_and(|width| width >= needed)
        && binary(shape, guard.upper, Op::U64Sub, guard.comparison) == Some([limit, cursor])
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    coverage: &Coverage,
) -> BTreeMap<u32, Cursor> {
    let shape = rows.shape;
    coverage
        .uncovered(shape)
        .into_iter()
        .filter_map(|(id, _)| {
            let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            Some((id, prove(rows, guards, dag, id, body)?))
        })
        .collect()
}

pub(super) fn prove(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    id: u32,
    body: &Tail,
) -> Option<Cursor> {
    let shape = rows.shape;
    shape.tail_geometry(id, body)?;
    let init = body.initialize();
    let latch = body.latch();
    let seed = shape.pack(body.seed(), init)?;
    let next = shape.pack(body.next(), latch)?;
    next.iter().enumerate().find_map(|(lane, &output)| {
        let [position, step] = binary(shape, output, Op::U64Add, latch)?;
        if shape.lane(body.carrier(), position)? as usize != lane {
            return None;
        }
        let advance = shape.site(output)?;
        let (choice, _, [large, small]) = shape.boolean_selection(step, advance)?;
        let [large, small] = [shape.u64(large)?, shape.u64(small)?];
        if small == 0 || large < small {
            return None;
        }
        let (entry, test, [start, end]) = shape.boolean_selection(*seed.get(lane)?, init)?;
        if binary(shape, test, Op::U64Lt, entry)? != [start, end] {
            return None;
        }
        let upper = seed.iter().position(|&v| v == end)?;
        let limit = *next.get(upper)?;
        if !shape.invariant_lane(body, upper as u32) {
            return None;
        }
        let mut input = None;
        for source in rows.sources(Place::value(end, init))? {
            let (at, [row]) =
                operands_for(shape, source.value, Primitive::SequenceLength, source.at)?;
            let public = shape.borrowed_row(row, at)?;
            if !source.fields.is_empty() || input.replace(public).is_some_and(|p| p != public) {
                return None;
            }
        }
        let public = input?;
        let port = shape
            .plan()
            .inputs()
            .iter()
            .position(|p| p.value() == public)?;
        let fast = guards
            .within(Some(id))
            .find(|g| g.branch == choice && g.taken && room(shape, *g, limit, position, large))?;
        let slow = guards.within(Some(id)).find(|g| {
            room(shape, *g, limit, position, small)
                && g.reaches(shape, advance)
                && g.reaches(shape, latch)
        })?;
        let active = dag.row_length(port, CompactPortKind::U8)?;
        let scope = WriterScope {
            source: id,
            header: body.header(),
            latch,
            parent: body.parent(),
            active,
            terminal: dag.constant(1),
            domain: VisitDomain::PerActivation,
        };
        Some(Cursor {
            public,
            limit,
            position,
            entry,
            advance,
            minimum: small,
            strides: [(fast, large), (slow, small)],
            scope,
        })
    })
}
