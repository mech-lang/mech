//! A leading word scan can stop on a mismatch or enter a final scalar
//! scan. The only entry to the scalar scan is the short-remainder edge.
//! Its visits are bounded once over the call, even for a very long row.
use super::{
    ActionProof, CompactPortKind, Op, Primitive, Region, RowFact, Shape, Site, Tail, Value,
    VisitDomain, WorkDag, WriterScope, binary, cover_actions, exact, header_runs, operands_for,
    row_fact, screening_samples::stride_reads, tail,
};
use crate::native_artifact::program::compact_invocation::production_work::Op as WorkOp;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Scan {
    input: RowFact,
    width: u64,
    words_guard: Site,
    continuation: Site,
    tail_guard: Site,
    pub(in super::super) scopes: [WriterScope; 2],
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

struct Step {
    cursor: Value,
    end: Value,
    width: u64,
    update: Site,
}

impl Step {
    fn derive(shape: &Shape<'_, '_>, scan: &Tail) -> Option<Self> {
        let latch = scan.latch();
        let &[_, _, next, end] = shape.pack(scan.next(), latch)? else {
            return None;
        };
        let [cursor, amount] = binary(shape, next, Op::U64Add, latch)
            .or_else(|| binary(shape, next, Op::U64WrappingAdd, latch))?;
        let width = shape.u64(amount)?;
        let update = shape.site(next)?;
        (width > 0
            && shape.lane(scan.carrier(), cursor) == Some(2)
            && shape.lane(scan.carrier(), end) == Some(3)
            && shape.invariant_lane(scan, 0)
            && shape.invariant_lane(scan, 3)
            && shape.definition_precedes(shape.site(cursor)?, update))
        .then_some(Self {
            cursor,
            end,
            width,
            update,
        })
    }

    fn continues(&self, shape: &Shape<'_, '_>, scan: &Tail, guard: Site) -> bool {
        shape.true_edge_precedes(guard, self.update)
            && shape.true_edge_precedes(guard, scan.latch())
    }
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    root: u32,
) -> Option<Scan> {
    let outer = tail(shape, root)?;
    let init = outer.initialize();
    let &[source, _, zero, length] = shape.pack(outer.seed(), init)? else {
        return None;
    };
    if outer.parent().is_some() || shape.u64(zero) != Some(0) {
        return None;
    }
    let input = shape.borrowed_row(source, init)?;
    let (measure, [row]) = operands_for(shape, length, Primitive::SequenceLength, init)?;
    if shape.borrowed_row(row, measure) != Some(input) {
        return None;
    }
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == input)?;
    let n = dag.row_length(port, CompactPortKind::U8)?;
    let input = row_fact(input, measure, CompactPortKind::U8, exact(n, 0, None));
    let words = Step::derive(shape, outer)?;
    let width = words.width;
    // Starting at zero, the guard proves that the next cursor is still
    // in [0, length]. Therefore neither subtraction nor advance can wrap.
    let (words_guard, test) = header_runs::branches(shape, root).find(|&(branch, test)| {
        let Some([remaining, amount]) = binary(shape, test, Op::U64Ge, branch) else {
            return false;
        };
        shape.u64(amount) == Some(width)
            && binary(shape, remaining, Op::U64Sub, branch) == Some([words.end, words.cursor])
    })?;
    let (continuation, _) = header_runs::branches(shape, root)
        .find(|&(branch, value)| value == test && words.continues(shape, outer, branch))?;
    let (child, inner) =
        shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(id, region)| {
                if region.as_ref().parent() != Some(root) {
                    return None;
                }
                let inner = tail(shape, id as u32)?;
                let init = inner.initialize();
                let &[row, _, cursor, end] = shape.pack(inner.seed(), init)? else {
                    return None;
                };
                (shape.lane(outer.carrier(), row) == Some(0)
                    && cursor == words.cursor
                    && end == words.end
                    && shape.branch_edge_precedes(continuation, false, init))
                .then_some((id as u32, inner))
            })?;
    let bytes = Step::derive(shape, inner)?;
    if bytes.width != 1 {
        return None;
    }
    let (tail_guard, _) = header_runs::branches(shape, child).find(|&(branch, test)| {
        binary(shape, test, Op::U64Lt, branch) == Some([bytes.cursor, bytes.end])
            && bytes.continues(shape, inner, branch)
    })?;
    let mut actions = BTreeMap::new();
    stride_reads(
        shape,
        root,
        words.cursor,
        width,
        words_guard,
        input,
        &mut actions,
    )?;
    stride_reads(
        shape,
        child,
        bytes.cursor,
        1,
        tail_guard,
        input,
        &mut actions,
    )?;
    let terminal = dag.constant(1);
    let scopes = [
        WriterScope {
            source: root,
            header: outer.header(),
            latch: outer.latch(),
            parent: None,
            active: dag.with_constant(WorkOp::FloorDivide, n, width)?,
            terminal,
            domain: VisitDomain::WholeCall,
        },
        WriterScope {
            source: child,
            header: inner.header(),
            latch: inner.latch(),
            parent: Some(root),
            active: dag.constant(width - 1),
            terminal,
            domain: VisitDomain::WholeCall,
        },
    ];
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[root])),
        &mut actions,
    )
    .ok()?;
    Some(Scan {
        input,
        width,
        words_guard,
        continuation,
        tail_guard,
        scopes,
        actions,
    })
}
