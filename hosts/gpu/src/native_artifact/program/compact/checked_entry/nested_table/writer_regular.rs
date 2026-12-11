//! Join both adaptive token encodings and every stored chunk to the
//! current three-field output frame of a regular block traversal.
use super::super::{
    Planning,
    header_runs::precode::writer::state_frame,
    level6_progress::regular::Blocks,
    match_blocks::{
        consumers::{Writer, relative},
        output::{self, Caller, MatchOutput},
    },
};
use super::{
    CompactPortKind, LiteralPublication, Missing, Resolver, Serialize, Shape, VisitDomain, WorkDag,
    WorkOp, WriterEffect, WriterScope, exact, frame, literal_publication, matched, scope,
    standalone, stored_writer, tail,
};
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Report {
    writers: BTreeMap<u32, Result<Writer, Missing>>,
    pub(in super::super) result: Result<Joined, Missing>,
}

#[derive(Serialize)]
pub(in super::super) struct Joined {
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) effects: Vec<WriterEffect>,
    output: MatchOutput,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    blocks: &Blocks,
    planning: &Planning,
) -> Report {
    let writers = relative::derive(shape, parent, blocks);
    let result = join(shape, dag, parent, blocks, planning, &writers);
    Report { writers, result }
}

fn join(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    blocks: &Blocks,
    planning: &Planning,
    writers: &BTreeMap<u32, Result<Writer, Missing>>,
) -> Result<Joined, Missing> {
    let missing = (
        shape.plan().iterations()[parent as usize].as_ref().header(),
        "match traversal requires the complete latest stored or compressed frame",
    );
    let outer = tail(shape, parent).ok_or(missing)?;
    let init = outer.initialize();
    let seed = shape.pack(outer.seed(), init).ok_or(missing)?;
    let next = shape.pack(outer.next(), outer.latch()).ok_or(missing)?;
    let state = state_frame(shape, [next[1], next[2], next[3]]).ok_or(missing)?;
    if shape.packed_source(outer.returned(), outer.finish()) != state
        || shape.u64(seed[2]) != Some(0)
        || shape.u64(seed[3]) != Some(0)
    {
        return Err(missing);
    }
    let geometry = &blocks.geometry;
    let (stored_id, span, step) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(index, block)| {
            let id = block.iteration()?;
            if shape.plan().iterations()[id as usize].as_ref().parent() != Some(parent)
                || !matches!(block.action(), super::Action::LibraryCall {template, ..}
                if template.primitive() == super::Primitive::SequenceAppendSublist)
            {
                return None;
            }
            let site = index as u32;
            Some((id, site, stored_writer::nested_step(shape, id, site)?))
        })
        .ok_or(missing)?;
    if [step.initial_prefix, step.bits, step.count]
        .into_iter()
        .zip(1..=3)
        .any(|(value, lane)| shape.lane(outer.carrier(), value) != Some(lane))
    {
        return Err(missing);
    }
    let n = dag
        .row_length(geometry.port, CompactPortKind::U8)
        .ok_or(missing)?;
    let last = dag
        .with_constant(WorkOp::SaturatingSubtract, n, 1)
        .ok_or(missing)?;
    let active = dag
        .with_constant(WorkOp::FloorDivide, last, geometry.minimum_advance)
        .ok_or(missing)?;
    let one = dag.constant(1);
    let visits = dag.binary(WorkOp::Add, active, one).ok_or(missing)?;
    let maximum = dag.constant(geometry.maximum_span);
    let block_bytes = dag.binary(WorkOp::Minimum, maximum, n).ok_or(missing)?;
    let caller = Caller {
        iteration: parent,
        input_port: geometry.port,
        input: exact(n, 0),
        begin: geometry.begin,
        end: geometry.end,
        terminal: geometry.last,
        maximum_span: geometry.maximum_span,
        block_bytes,
        blocks: visits,
        prefix: step.initial_prefix,
        token_limit: dag.constant(blocks.maximum_tokens),
        writers,
    };
    let output = output::compose(shape, dag, &caller, &planning.header_length_writers)?;
    let [stored] = output.stored.as_slice() else {
        return Err(missing);
    };
    if stored.scope != stored_id
        || stored.appends[4] != span
        || stored.chunks == 0
        || output.compressed.len() != writers.len()
    {
        return Err(missing);
    }
    let mut effects = matched::compose(shape, dag, &caller, &output, planning)?;
    standalone::chunks(shape, dag, span, &step, n, output.initialized, &mut effects)?;
    let mut scopes = vec![scope(
        stored_id,
        tail(shape, stored_id).ok_or(missing)?,
        dag.constant(stored.chunks - 1),
        one,
        VisitDomain::PerActivation,
    )];
    // Complete matches consume WIDTH bytes, and only the last block
    // can add a single short match. Each writer gets one terminal per
    // block. The disjoint literal runs share the entire input budget.
    let full = dag
        .with_constant(WorkOp::FloorDivide, n, 258)
        .ok_or(missing)?;
    let total = dag.binary(WorkOp::Add, full, one).ok_or(missing)?;
    let gaps = dag.binary(WorkOp::Add, total, visits).ok_or(missing)?;
    let quads = dag
        .with_constant(WorkOp::FloorDivide, n, 4)
        .ok_or(missing)?;
    for writer in writers.values() {
        let writer = writer.as_ref().map_err(|&reason| reason)?;
        let token = tail(shape, writer.iteration).ok_or(missing)?;
        let literals = tail(shape, writer.literal_run).ok_or(missing)?;
        scopes.push(scope(
            writer.iteration,
            token,
            total,
            visits,
            VisitDomain::WholeCall,
        ));
        scopes.push(scope(
            writer.literal_run,
            literals,
            quads,
            gaps,
            VisitDomain::WholeCall,
        ));
    }
    let publication = literal_publication(
        shape,
        &Resolver::new(shape),
        dag,
        frame(output.result.value, output.result.at),
        output.initialized,
    )
    .map_err(|at| (at, "match output lost the final public flush"))?;
    let LiteralPublication::SharedFlush {
        other_streams,
        final_append,
        ..
    } = publication
    else {
        return Err(missing);
    };
    if !other_streams.is_empty() {
        return Err(missing);
    }
    effects.push(final_append);
    Ok(Joined {
        scopes,
        effects,
        output,
    })
}
