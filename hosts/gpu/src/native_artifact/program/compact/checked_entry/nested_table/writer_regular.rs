//! Join both adaptive token encodings and every stored chunk to the
//! current three-field output frame of a regular block traversal.
use super::super::{
    Planning, Value,
    header_runs::precode::writer::state_frame,
    fixed_alphabets::Alphabets,
    cursor_progress::regular::Blocks,
    cursor_progress::{indexed_blocks, medium},
    match_blocks::{
        consumers::{Writer, indexed, relative, slots},
        output::{self, Caller, MatchOutput},
    },
};
use super::{
    CompactPortKind, LiteralPublication, Missing, Resolver, Serialize, Shape, VisitDomain, WorkDag,
    WorkOp, WriterEffect, WriterScope, exact, frame, literal_publication, matched, scope,
    standalone, stored_writer, tail,
};
use std::collections::BTreeMap;

#[path = "writer_sliding.rs"]
pub(in super::super) mod sliding;

#[derive(Serialize)]
pub(in super::super) struct Report {
    pub(in super::super) writers: BTreeMap<u32, Result<Writer, Missing>>,
    pub(in super::super) result: Result<Joined, Missing>,
}

#[derive(Serialize)]
pub(in super::super) struct Joined {
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) effects: Vec<WriterEffect>,
    pub(super) output: MatchOutput,
    #[serde(skip)]
    pub(super) input_port: usize,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    blocks: &Blocks,
    planning: &Planning,
) -> Report {
    let writers = relative::derive(shape, parent, blocks);
    let geometry = &blocks.geometry;
    let traversal = Traversal {
        port: geometry.port,
        begin: geometry.begin,
        end: geometry.end,
        last: geometry.last,
        minimum_advance: geometry.minimum_advance,
        maximum_span: geometry.maximum_span,
        prefix: 1,
        token_limit: dag.constant(blocks.maximum_tokens),
        match_width: geometry.width,
        direct: None,
    };
    let result = join(shape, dag, parent, &traversal, planning, &writers);
    Report { writers, result }
}

struct Traversal<'a> {
    port: usize,
    begin: Value,
    end: Value,
    last: Value,
    minimum_advance: u64,
    maximum_span: u64,
    prefix: usize,
    token_limit: super::Expr,
    match_width: u64,
    direct: Option<&'a Alphabets>,
}

pub(in super::super) fn counted(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    blocks: &medium::Blocks,
    planning: &Planning,
    alphabet: &Alphabets,
) -> Report {
    let writers = slots::derive(shape, parent, blocks);
    let result = (|| {
        let missing = (
            blocks.tokens.site,
            "current token block needs one counted writer",
        );
        if writers.len() != 1 {
            return Err(missing);
        }
        let id = *writers.keys().next().ok_or(missing)?;
        let body = tail(shape, id).ok_or(missing)?;
        let seed = shape.pack(body.seed(), body.initialize()).ok_or(missing)?;
        let traversal = Traversal {
            port: blocks.port,
            begin: blocks.begin,
            end: seed[5],
            last: blocks.last,
            minimum_advance: blocks.minimum_advance,
            maximum_span: blocks.maximum_span,
            prefix: 2,
            token_limit: blocks.tokens.extent,
            match_width: 4,
            direct: Some(alphabet),
        };
        join(shape, dag, parent, &traversal, planning, &writers)
    })();
    Report { writers, result }
}

pub(in super::super) fn indexed_output(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    blocks: &indexed_blocks::Blocks,
    planning: &Planning,
) -> Report {
    let writers = indexed::derive(shape, parent, blocks);
    let result = (|| {
        let missing = (
            blocks.tokens.site,
            "indexed output requires both current token writers",
        );
        let mut writer_ids = writers.keys();
        let first = tail(shape, *writer_ids.next().ok_or(missing)?).ok_or(missing)?;
        let second = tail(shape, *writer_ids.next().ok_or(missing)?).ok_or(missing)?;
        let seed = shape
            .pack(first.seed(), first.initialize())
            .ok_or(missing)?;
        let other = shape
            .pack(second.seed(), second.initialize())
            .ok_or(missing)?;
        if writer_ids.next().is_some() || seed.len() == other.len() || seed[5] != other[5] {
            return Err(missing);
        }
        let traversal = Traversal {
            port: blocks.port,
            begin: blocks.begin,
            end: seed[5],
            last: blocks.last,
            minimum_advance: blocks.minimum_advance,
            maximum_span: blocks.maximum_span,
            prefix: 1,
            token_limit: blocks.tokens.extent,
            match_width: 4,
            direct: None,
        };
        join(shape, dag, parent, &traversal, planning, &writers)
    })();
    Report { writers, result }
}

fn join(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    geometry: &Traversal<'_>,
    planning: &Planning,
    writers: &BTreeMap<u32, Result<Writer, Missing>>,
) -> Result<Joined, Missing> {
    let mut joined = traverse(shape, dag, parent, geometry, planning, writers)?;
    let output = &joined.output;
    let missing = (output.result.at, "the traversal needs its own final flush");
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
    joined.effects.push(final_append);
    Ok(joined)
}

fn traverse(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    geometry: &Traversal<'_>,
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
    let lane = geometry.prefix;
    let state = state_frame(shape, [next[lane], next[lane + 1], next[lane + 2]]).ok_or(missing)?;
    if shape.packed_source(outer.returned(), outer.finish()) != state
        || shape.u64(seed[lane + 1]) != Some(0)
        || shape.u64(seed[lane + 2]) != Some(0)
    {
        return Err(missing);
    }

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
        .zip(lane as u32..)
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
        minimum_match: geometry.match_width.min(4),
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
        token_limit: geometry.token_limit,
        writers,
    };
    let output = output::compose_headers(
        shape,
        dag,
        &caller,
        &planning.header_length_writers,
        geometry.direct,
    )?;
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
    let total = if geometry.match_width <= 4 {
        // The high count advances only on complete, disjoint matches.
        dag.with_constant(WorkOp::FloorDivide, n, geometry.match_width)
            .ok_or(missing)?
    } else {
        // Complete matches consume WIDTH bytes. Only the final block
        // can add one short match.
        let full = dag
            .with_constant(WorkOp::FloorDivide, n, geometry.match_width)
            .ok_or(missing)?;
        dag.binary(WorkOp::Add, full, one).ok_or(missing)?
    };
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
    Ok(Joined {
        input_port: geometry.port,
        scopes,
        effects,
        output,
    })
}
