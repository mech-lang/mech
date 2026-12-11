//! A returned grid interval is usable only on the success edge of
//! its own record. Both outer choices must exclude the bypass record.
use super::super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::super::{
    CompactPortKind, Kind, Loop, Shape, Site, Value,
    header_runs::scoped_branches,
    huffman_tree::binary,
    latest_write::{Place, Resolver},
    reduced_literal_entry::ActionProof,
    stored_writer,
    writer_resources::{VisitDomain, WriterScope},
};
use super::{Guards, Op, Primitive};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Interval {
    pub(in super::super) port: usize,
    pub(in super::super) begin: Value,
    pub(in super::super) end: Value,
    pub(in super::super) length: Value,
    pub(in super::super) selected: Value,
    record: Value,
    ready_guard: Site,
    pub(in super::super) entry: Site,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) allocations: BTreeMap<Site, ActionProof>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
) -> BTreeMap<u32, Interval> {
    let stored: BTreeMap<_, _> = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(index, block)| {
            let id = block.iteration()?;
            Some((id, stored_writer::standalone(shape, id, index as Site)?))
        })
        .collect();
    stored
        .iter()
        .filter_map(|(&id, step)| {
            let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            if shape.u64(step.final_flag) != Some(0) {
                return None;
            }
            let init = body.initialize();
            let public = shape.borrowed_row(step.input, init)?;
            let port = shape
                .plan()
                .inputs()
                .iter()
                .position(|p| p.value() == public)?;
            let (record, 0) = shape.scalar_record_field(step.begin)? else {
                return None;
            };
            if shape.scalar_record_field(step.end) != Some((record, 1)) {
                return None;
            }
            let (entry, selected) = scoped_branches(shape, None).find(|&(site, test)| {
                let Some([ready, _]) = binary(shape, test, Op::BoolAnd, site) else {
                    return false;
                };
                shape.scalar_record_field(ready) == Some((record, 2))
                    && shape.true_edge_precedes(site, init)
            })?;
            let resolver = Resolver::new(shape);
            let mut accepted = None;
            for source in resolver.copies(&Place::value(record, entry))? {
                let &[begin, end, ready] = shape.pack(source.value, source.at)? else {
                    return None;
                };
                if shape.boolean(ready) == Some(false) {
                    continue;
                }
                let (_, _, [(_, at), (absent, _)]) = shape.conditional_copies(ready, source.at)?;
                if shape.boolean(absent) != Some(false) {
                    return None;
                }
                let (length, _, guard) = guards.interior(shape, public, begin, end, 1, at)?;
                if accepted.replace((length, guard)).is_some() {
                    return None;
                }
            }
            let (length, ready_guard) = accepted?;
            let n = dag.row_length(port, CompactPortKind::U8)?;
            let mut proof = Interval {
                port,
                begin: step.begin,
                end: step.end,
                length,
                selected,
                record,
                ready_guard,
                entry,
                scopes: Vec::new(),
                allocations: BTreeMap::new(),
            };
            for (&part, chunk) in &stored {
                let Loop::Tail(tail) = &shape.plan().iterations()[part as usize] else {
                    continue;
                };
                let at = tail.initialize();
                if (id == part || (chunk.begin == proof.end && chunk.end == length))
                    && shape.true_edge_precedes(entry, at)
                    && shape.borrowed_row(chunk.input, at) == Some(public)
                {
                    let last = dag.with_constant(WorkOp::SaturatingSubtract, n, 1)?;
                    let active = dag.with_constant(WorkOp::FloorDivide, last, chunk.chunk)?;
                    proof.scopes.push(WriterScope {
                        source: part,
                        header: tail.header(),
                        latch: tail.latch(),
                        parent: None,
                        active,
                        terminal: dag.constant(1),
                        domain: VisitDomain::WholeCall,
                    });
                }
            }
            for (index, block) in shape.plan().blocks().iter().enumerate() {
                let site = index as Site;
                let super::Action::LibraryCall {
                    template,
                    operands,
                    output,
                } = block.action()
                else {
                    continue;
                };
                if block.iteration().is_some()
                    || template.primitive() != Primitive::SequenceWithCapacity
                {
                    continue;
                }
                let &[word, requested] = operands.as_ref() else {
                    continue;
                };
                if shape.kind(word) != Some(Kind::U64)
                    || super::super::scanned_cursor::induction::resources::scan_rows::kind(
                        shape, *output,
                    ) != Some(CompactPortKind::U64Row)
                {
                    continue;
                }
                let Some(maximum) = proof.request(shape, dag, n, requested, site) else {
                    continue;
                };
                let zero = dag.constant(0);
                let result = RowFact {
                    row: RowVersion {
                        value: *output,
                        at: site,
                    },
                    kind: CompactPortKind::U64Row,
                    extent: RowExtent {
                        exact: Some(zero),
                        minimum: 0,
                        upper: zero,
                        reservation: Some(maximum),
                    },
                };
                proof
                    .allocations
                    .insert(site, ActionProof::AllocateObserved { result, requested });
            }
            Some((id, proof))
        })
        .collect()
}

impl Interval {
    /// The maximum is a storage budget. The exact requested word is
    /// tracked through selection independently of this upper bound.
    fn request(
        &self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        n: Expr,
        value: Value,
        at: Site,
    ) -> Option<Expr> {
        if let Some((amount, cap, clip)) = shape.clipped_limit(value, None, at) {
            let [stop, by] = binary(shape, amount, Op::U64Div, clip)?;
            let (_, test, [before, entire]) = shape.boolean_selection(stop, shape.site(amount)?)?;
            if test != self.selected || before != self.begin || entire != self.length {
                return None;
            }
            let upper = dag.with_constant(WorkOp::FloorDivide, n, shape.u64(by)?)?;
            let ceiling = dag.constant(cap);
            return dag.binary(WorkOp::Minimum, upper, ceiling);
        }
        let [remaining, by] = binary(shape, value, Op::U64Div, at)?;
        if binary(shape, remaining, Op::U64Sub, shape.site(value)?) != Some([self.length, self.end])
            || !shape.true_edge_precedes(self.entry, shape.site(remaining)?)
        {
            return None;
        }
        dag.with_constant(WorkOp::FloorDivide, n, shape.u64(by)?)
    }
}
