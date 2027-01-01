//! Pair a word comparator with its terminal scalar comparator. Only the
//! edge with an incomplete word can enter the scalar walk.
use super::super::{
    CompactPortKind,
    writer_scope_coverage::Coverage,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Guard, Guards, Loop, Op, Place, Primitive, Shape, Step, Tail, Transport, Value, binary,
    operands_for, windows,
};
use crate::native_artifact::program::compact_invocation::production_work::{Op as WorkOp, WorkDag};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Suffix {
    port: usize,
    length: Value,
    start: Value,
    remaining: Value,
    word: Step,
    continuation: Guard,
    terminal: u32,
    byte: Step,
    byte_guard: Guard,
    pub(in super::super) scope: WriterScope,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    coverage: &Coverage,
) -> BTreeMap<u32, Suffix> {
    let shape = rows.shape;
    coverage
        .uncovered(shape)
        .into_iter()
        .filter_map(|(child, _)| {
            let Loop::Tail(inner) = &shape.plan().iterations()[child as usize] else {
                return None;
            };
            let parent = inner.parent()?;
            if coverage.covers(parent) {
                return None;
            }
            let Loop::Tail(outer) = &shape.plan().iterations()[parent as usize] else {
                return None;
            };
            let proof = prove(rows, guards, dag, (parent, outer), (child, inner))?;
            Some((parent, proof))
        })
        .collect()
}

fn advancing(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<(Step, Value)> {
    shape.tail_geometry(id, tail)?;
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    let &[_, _, _, next, end] = shape.pack(tail.next(), tail.latch())? else {
        return None;
    };
    let step = Step::derive(shape, tail, 3, next, *seed.get(3)?)?;
    (!step.decreasing
        && shape.lane(tail.carrier(), end) == Some(4)
        && shape.invariant_lane(tail, 4))
    .then_some((step, end))
}

fn prove(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    (parent, outer): (u32, &Tail),
    (child, inner): (u32, &Tail),
) -> Option<Suffix> {
    let shape = rows.shape;
    let (word, end) = advancing(shape, parent, outer)?;
    let (byte, byte_end) = advancing(shape, child, inner)?;
    let init = outer.initialize();
    let remaining = *shape.pack(outer.seed(), init)?.get(4)?;
    let child_end = *shape.pack(inner.seed(), inner.initialize())?.get(4)?;
    if byte.stride != 1 || byte.initial != word.cursor || child_end != end {
        return None;
    }
    let continuation = guards.within(Some(parent)).find(|guard| {
        let Some([base, width]) = binary(shape, guard.lower, Op::U64Add, guard.comparison) else {
            return false;
        };
        // The opposite edge must negate this comparison itself. A failed
        // conjunction would not imply fewer than one word remains.
        !guard.strict
            && guard.taken
            && guard.upper == end
            && base == word.cursor
            && shape.u64(width) == Some(word.stride)
            && shape
                .branch(guard.branch)
                .is_some_and(|(value, _, _)| shape.site(value) == Some(guard.comparison))
            && guard.reaches(shape, word.update)
            && guard.reaches(shape, outer.latch())
            && shape.branch_edge_precedes(guard.branch, false, inner.initialize())
    })?;
    let byte_guard = guards.within(Some(child)).find(|guard| {
        guard.strict
            && guard.lower == byte.cursor
            && guard.upper == byte_end
            && guard.reaches(shape, byte.update)
            && guard.reaches(shape, inner.latch())
    })?;
    let [total, start] = binary(shape, remaining, Op::U64Sub, init)?;
    let subtraction = shape.site(remaining)?;
    let sources = rows.sources(Place::value(total, subtraction))?;
    let [measure] = sources.as_slice() else {
        return None;
    };
    if !measure.fields.is_empty() {
        return None;
    }
    let length = measure.value;
    let (at, [loan]) = operands_for(shape, length, Primitive::SequenceLength, measure.at)?;
    let public = shape.borrowed_row(loan, at)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == public)?;
    let maximum = guards.ceiling(rows, start, subtraction)?;
    windows::minimum(shape, guards, public, subtraction, maximum)?;
    // Both the native loan and public C adapter check addressable byte
    // capacity. This covers the failed lookahead on the terminal visit too.
    let initial = shape.u64(word.initial)?;
    initial.max(isize::MAX as u64).checked_add(word.stride)?;
    let n = dag.row_length(port, CompactPortKind::U8)?;
    let scope = WriterScope {
        source: parent,
        parent: outer.parent(),
        header: outer.header(),
        latch: outer.latch(),
        active: dag.with_constant(WorkOp::FloorDivide, n, word.stride)?,
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    };
    Some(Suffix {
        port,
        length,
        start,
        remaining,
        word,
        continuation,
        terminal: child,
        byte,
        byte_guard,
        scope,
    })
}

impl Suffix {
    pub(in super::super) fn include(
        &self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        scopes: &mut Coverage,
    ) {
        scopes.include(shape, dag, [self.scope]);
        // The non-latching edge runs once per parent activation. It can
        // advance at most stride - 1 times, followed by its terminal test.
        scopes.include_terminal(
            shape,
            dag,
            self.terminal,
            self.scope.source,
            self.word.stride,
        );
    }
}
