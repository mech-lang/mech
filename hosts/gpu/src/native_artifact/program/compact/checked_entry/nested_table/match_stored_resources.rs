//! Source resources for each stored result of the current match block.

use super::super::{
    match_blocks::{
        Geometry,
        output::{MatchOutput, StoredOutput},
        project,
    },
    stored_writer,
    writer_resources::{EffectKind, FrameRow, InputSpan, WriterEffect, append, write},
};
use super::{
    ActionProof, Backing, CompactPortKind, Missing, Op, Primitive, Region, RowFact, RowVersion,
    Shape, Site, Tail, Value, VisitDomain, WorkDag, WriterScope, backing_requests, binary,
    cover_actions, operation, record, row_fact, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op as WorkOp};
use serde::Serialize;
use std::collections::BTreeMap;

const CARRY: &str = "stored block must use its current output and bit state";
const CHUNK: &str = "stored block must append its complete header and current clipped input span";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    caller: u32,
    joined: RowVersion,
    arms: Vec<Arm>,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) effects: Vec<WriterEffect>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

#[derive(Serialize)]
struct Arm {
    scope: u32,
    initialized: Site,
    incoming: RowFact,
    bit_buffer: RowVersion,
    bit_count: RowVersion,
    maximum_pending_bits: u64,
    interval: [Value; 2],
    final_flag: Value,
    headers: [Site; 4],
    payload: Site,
    chunk: u64,
    maximum_chunks: u64,
    maximum_growth: Expr,
    initialized_output: RowFact,
    returned: FrameRow,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    output: &MatchOutput,
) -> Result<Certificate, Missing> {
    let bad = (blocks.header, CARRY);
    let caller = tail(shape, blocks.iteration).ok_or(bad)?;
    let next = shape.pack(caller.next(), caller.latch()).ok_or(bad)?;
    let prefix = output.carried.row.value;
    let prefix_lane = next.iter().position(|&value| value == prefix).ok_or(bad)?;
    let (joined, 0) = project(shape, prefix).ok_or(bad)? else {
        return Err(bad);
    };
    let &[bits, count] = next.get(prefix_lane + 1..prefix_lane + 3).ok_or(bad)? else {
        return Err(bad);
    };
    let init = caller.initialize();
    let seed = shape.pack(caller.seed(), init).ok_or(bad)?;
    // The joined outputs have either a zero stored bit count or the
    // compressed flush's residual count masked to three bits.
    if output.scope != blocks.iteration
        || output.field != 0
        || output.result != version(caller.result(), caller.exit())
        || output.carried.row.at != caller.latch()
        || output.carried.kind != CompactPortKind::U8
        || shape.packed_source(caller.returned(), caller.finish()) != joined
        || project(shape, bits) != Some((joined, 1))
        || project(shape, count) != Some((joined, 2))
        || seed.get(prefix_lane) != Some(&output.initial.row.value)
        || !seed
            .get(prefix_lane + 1..prefix_lane + 3)
            .is_some_and(|fields| fields.iter().all(|&value| shape.u64(value) == Some(0)))
    {
        return Err(bad);
    }
    let public_input = shape
        .plan()
        .inputs()
        .get(blocks.input_port)
        .ok_or(bad)?
        .value();
    let primary = blocks.stored.as_ref().ok_or(bad)?;
    if !output
        .stored
        .iter()
        .any(|arm| arm.scope == primary.iteration && arm.appends[4] == primary.span)
    {
        return Err(bad);
    }
    let plan = Block {
        shape,
        blocks,
        output,
        caller,
        prefix_lane,
        public_input,
    };
    let mut arms = Vec::new();
    let mut scopes = Vec::new();
    let mut effects = Vec::new();
    for variant in &output.stored {
        let (arm, scope) = plan.bind(dag, variant, &mut effects)?;
        arms.push(arm);
        scopes.push(scope);
    }
    let roots: Vec<_> = scopes.iter().map(|scope| scope.source).collect();
    let mut actions = BTreeMap::new();
    for effect in &effects {
        record(&mut actions, effect.site, ActionProof::Writer)?;
    }
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&roots)),
        &mut actions,
    )?;
    let backing = backing_requests(shape, &effects, &actions)?;
    let joined_at = shape.site(prefix).ok_or(bad)?;
    Ok(Certificate {
        caller: blocks.iteration,
        joined: version(joined, joined_at),
        arms,
        scopes,
        effects,
        actions,
        backing,
    })
}

struct Block<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    blocks: &'a Geometry,
    output: &'a MatchOutput,
    caller: &'p Tail,
    prefix_lane: usize,
    public_input: Value,
}

impl Block<'_, '_> {
    fn bind(
        &self,
        dag: &mut WorkDag,
        variant: &StoredOutput,
        effects: &mut Vec<WriterEffect>,
    ) -> Result<(Arm, WriterScope), Missing> {
        let Self {
            shape,
            blocks,
            output,
            caller,
            prefix_lane,
            public_input,
        } = *self;
        let id = variant.scope;
        let [first, pad, len, complement, payload] = variant.appends;
        let headers = [first, pad, len, complement];
        let bad = (payload, CHUNK);
        let body = tail(shape, id).ok_or(bad)?;
        let initialized = body.initialize();
        let carry = (initialized, CARRY);
        let stored = stored_writer::nested_step(shape, id, payload).ok_or(bad)?;
        let (flag, [(yes, _), (no, _)]) = shape
            .values_selected_by(stored.final_flag, blocks.terminal, initialized)
            .ok_or(bad)?;
        if body.parent() != Some(blocks.iteration)
            || stored.headers != headers
            || variant.result != version(stored.result, stored.exit)
            || [stored.begin, stored.end] != [blocks.begin, blocks.end]
            || shape.borrowed_row(stored.input, initialized) != Some(public_input)
            || !shape.definition_precedes(flag, initialized)
            || [yes, no].map(|value| shape.u64(value)) != [Some(1), Some(0)]
        {
            return Err(bad);
        }
        let state = [stored.initial_prefix, stored.bits, stored.count];
        if !state.into_iter().enumerate().all(|(index, value)| {
            shape.same_row(
                caller.carrier(),
                (prefix_lane + index) as u32,
                value,
                initialized,
            )
        }) {
            return Err(carry);
        }
        let ([carried, source, start, size], result) =
            operation(shape, payload, Primitive::SequenceAppendSublist).ok_or(bad)?;
        let (left, chunk, _) = shape.clipped_limit(size, Some(id), payload).ok_or(bad)?;
        let [end, same_start] = binary(shape, left, Op::U64Sub, payload).ok_or(bad)?;
        if same_start != start || chunk != stored.chunk {
            return Err(bad);
        }
        let chunk_bytes = dag.constant(chunk);
        let span_bytes = dag
            .binary(WorkOp::Minimum, blocks.block_bytes, chunk_bytes)
            .ok_or(bad)?;
        if span_bytes != variant.maximum_chunk {
            return Err(bad);
        }

        // The split recurrence consumes all K bytes once, including an
        // empty terminal chunk. Each successful visit adds at most six
        // header bytes. Thus its output fits the already proved shared
        // match-block extent; temporary prefixes only grow toward it.
        let before_last = dag
            .with_constant(WorkOp::SaturatingSubtract, blocks.block_bytes, 1)
            .ok_or(bad)?;
        let active = dag
            .with_constant(WorkOp::FloorDivide, before_last, chunk)
            .ok_or(bad)?;
        let terminal = dag.constant(1);
        let visits = dag.binary(WorkOp::Add, active, terminal).ok_or(bad)?;
        let header_bytes = dag.constant(stored_writer::MAXIMUM_HEADER_BYTES);
        let extra = dag
            .binary(WorkOp::Multiply, visits, header_bytes)
            .ok_or(bad)?;
        let maximum_growth = dag
            .binary(WorkOp::Add, blocks.block_bytes, extra)
            .ok_or(bad)?;
        let extent = output.initialized;
        for (site, bytes) in headers.into_iter().zip([1, 1, 2, 2]) {
            append(shape, dag, effects, site, extent, bytes)?;
        }
        let input = InputSpan {
            row: row_fact(source, payload, CompactPortKind::U8, blocks.input.extent),
            begin: start,
            end,
            maximum_bytes: span_bytes,
            whole_call_maximum_bytes: blocks.input.extent.upper,
        };
        effects.push(write(
            shape,
            payload,
            carried,
            result,
            extent,
            extent,
            span_bytes,
            EffectKind::AppendSpan {
                source: input,
                start,
                count: size,
            },
        ));
        Ok((
            Arm {
                scope: id,
                initialized,
                incoming: row_fact(
                    stored.initial_prefix,
                    initialized,
                    CompactPortKind::U8,
                    extent,
                ),
                bit_buffer: version(stored.bits, initialized),
                bit_count: version(stored.count, initialized),
                maximum_pending_bits: 7,
                interval: [stored.begin, stored.end],
                final_flag: stored.final_flag,
                headers,
                payload,
                chunk,
                maximum_chunks: variant.chunks,
                maximum_growth,
                initialized_output: row_fact(result, payload, CompactPortKind::U8, extent),
                returned: FrameRow {
                    frame: variant.result,
                    field: output.field,
                },
            },
            WriterScope {
                source: id,
                header: body.header(),
                latch: body.latch(),
                parent: body.parent(),
                active,
                terminal,
                domain: VisitDomain::PerActivation,
            },
        ))
    }
}
