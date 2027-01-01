//! Join the exact stored and compressed writer results for the match caller.
use super::super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::super::{
    CompactPortKind, Loop, Missing, Primitive, Value, header_runs,
    latest_write::{Place, Resolver},
    literal_terminal,
    shapes::{Shape, Site},
    stored_writer,
};
use super::{Geometry, consumers};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op, WorkDag};
use header_runs::precode::writer as header_lengths;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(in super::super) struct MatchOutput {
    pub(in super::super) scope: u32,
    pub(in super::super) prefix_port: usize,
    pub(in super::super) initial: RowFact,
    pub(in super::super) carried: RowFact,
    pub(in super::super) result: RowVersion,
    pub(in super::super) field: usize,
    pub(in super::super) initialized: RowExtent,
    pub(in super::super) stored: Vec<StoredOutput>,
    pub(in super::super) compressed: Vec<CompressedOutput>,
}

#[derive(Serialize)]
pub(in super::super) struct StoredOutput {
    pub(in super::super) scope: u32,
    pub(in super::super) result: RowVersion,
    pub(in super::super) appends: [Site; 5],
    pub(in super::super) chunks: u64,
    pub(in super::super) maximum_chunk: Expr,
}

#[derive(Serialize)]
pub(in super::super) struct CompressedOutput {
    pub(in super::super) scope: u32,
    pub(in super::super) source: RowVersion,
    pub(in super::super) returned: RowVersion,
    pub(in super::super) fixed_header: Option<Site>,
    pub(in super::super) dynamic_header: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in super::super) direct_writes: Option<[Site; 3]>,
    pub(in super::super) maximum_header_growth: u64,
}

/// The current parser establishes the lower bound on the consumed
/// input for each accepted token, independently of its encoding.
pub(in super::super) struct Caller<'a> {
    pub(in super::super) minimum_match: u64,
    pub(in super::super) iteration: u32,
    pub(in super::super) input_port: usize,
    pub(in super::super) input: RowExtent,
    pub(in super::super) begin: Value,
    pub(in super::super) end: Value,
    pub(in super::super) terminal: Value,
    pub(in super::super) maximum_span: u64,
    pub(in super::super) block_bytes: Expr,
    pub(in super::super) blocks: Expr,
    pub(in super::super) prefix: Value,
    pub(in super::super) token_limit: Expr,
    pub(in super::super) writers: &'a BTreeMap<u32, Result<consumers::Writer, Missing>>,
}

impl<'a> Caller<'a> {
    pub(in super::super) fn parsed(blocks: &'a Geometry) -> Result<Self, Missing> {
        let missing = (blocks.header, "match output requires a current counted row and a stored prefix");
        let tokens = blocks.token_budget.as_ref().ok_or(missing)?;
        if tokens.field != blocks.reset.block_field || tokens.minimum_match < 4 {
            return Err(missing);
        }
        Ok(Self {
            minimum_match: tokens.minimum_match,
            iteration: blocks.iteration,
            input_port: blocks.input_port,
            input: blocks.input.extent,
            begin: blocks.begin,
            end: blocks.end,
            terminal: blocks.terminal,
            maximum_span: blocks.maximum_span,
            block_bytes: blocks.block_bytes,
            blocks: blocks.blocks,
            prefix: blocks.stored.as_ref().ok_or(missing)?.prefix.value,
            token_limit: tokens.per_block_tokens, writers: &blocks.writers,
        })
    }
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
) -> Result<MatchOutput, Missing> {
    compose(shape, dag, &Caller::parsed(blocks)?, lengths)
}

pub(in super::super) fn compose(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Caller<'_>,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
) -> Result<MatchOutput, Missing> {
    compose_headers(shape, dag, blocks, lengths, None)
}

pub(in super::super) fn compose_headers(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Caller<'_>,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
    direct: Option<&super::super::fixed_alphabets::Alphabets>,
) -> Result<MatchOutput, Missing> {
    let Loop::Tail(outer) = &shape.plan().iterations()[blocks.iteration as usize] else {
        return Err((
            shape.plan().entry(),
            "match output requires its clipped block traversal",
        ));
    };
    let missing = (
        outer.finish(),
        "match block must return each current stored or compressed output",
    );
    let seed = shape
        .pack(outer.seed(), outer.initialize())
        .ok_or(missing)?;
    let next = shape.pack(outer.next(), outer.latch()).ok_or(missing)?;
    let returned = shape.packed_source(outer.returned(), outer.finish());
    let (prefix_lane, &carried) = next
        .iter()
        .enumerate()
        .find(|(_, value)| shape.frame_projection(**value) == Some((returned, 0)))
        .ok_or(missing)?;
    let carrier_prefix = blocks.prefix;
    if shape.lane(outer.carrier(), carrier_prefix) != Some(prefix_lane as u32) {
        return Err(missing);
    }
    let taken = *seed.get(prefix_lane).ok_or(missing)?;
    let (reserve, [public, _]) =
        stored_writer::operands_for(shape, taken, Primitive::SequenceReserve, outer.initialize())
            .ok_or(missing)?;
    let prefix = shape.borrowed_row(public, reserve).ok_or(missing)?;
    let prefix_port = shape
        .plan()
        .inputs()
        .iter()
        .position(|argument| argument.value() == prefix)
        .ok_or(missing)?;
    let p = dag
        .row_length(prefix_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let loan = shape.plan().inputs()[blocks.input_port].value();
    let n = blocks.input.upper;
    let resolve = Resolver::new(shape);
    let mut pending = vec![Place::value(returned, shape.site(carried).ok_or(missing)?)];
    let mut seen = BTreeSet::new();
    let mut stored = Vec::new();
    let mut compressed = Vec::new();
    while let Some(place) = pending.pop() {
        let place = resolve.resolve(place);
        if !seen.insert((place.value.get(), place.at)) {
            continue;
        }
        if let Some(&(id, writer)) = resolve.tails.get(&place.value.get()) {
            if !place.fields.is_empty()
                || writer.parent() != Some(blocks.iteration)
                || !shape.definition_precedes(writer.exit(), place.at)
            {
                return Err((place.at, missing.1));
            }
            if let Some(result) = blocks.writers.get(&id) {
                let certificate = result.as_ref().map_err(|failure| *failure)?;
                compressed.push(header(shape, writer, certificate, carrier_prefix, lengths, direct)
                    .ok_or((writer.initialize(), "compressed match writer must start from its current fixed or dynamic header"))?);
            } else {
                stored.push(stored_arm(shape, dag, blocks, id, writer, carrier_prefix, loan)?);
            }
        } else {
            pending.extend(resolve.copies(&place).ok_or((place.at, missing.1))?);
        }
    }
    if stored.is_empty() || compressed.is_empty() {
        return Err(missing);
    }
    // Either arm can be chosen independently on every block.
    let (rate, coded) = growth(&compressed, blocks.minimum_match).ok_or(missing)?;
    let raw = stored
        .iter()
        .map(|arm| arm.chunks)
        .max()
        .ok_or(missing)?
        .checked_mul(stored_writer::MAXIMUM_HEADER_BYTES)
        .ok_or(missing)?;
    let rate = dag.constant(rate.max(1));
    let extras = dag.constant(coded.max(raw));
    let payload = dag.binary(Op::Multiply, n, rate).ok_or(missing)?;
    let extras = dag
        .binary(Op::Multiply, blocks.blocks, extras)
        .ok_or(missing)?;
    let bytes = dag.binary(Op::Add, payload, extras).ok_or(missing)?;
    let upper = dag.binary(Op::Add, p, bytes).ok_or(missing)?;
    let initialized = RowExtent {
        exact: None,
        minimum: 0,
        upper,
        reservation: None,
    };
    let row = |value, at, extent| RowFact {
        row: RowVersion { value, at },
        kind: CompactPortKind::U8,
        extent,
    };
    Ok(MatchOutput {
        scope: blocks.iteration,
        prefix_port,
        initial: row(
            taken,
            reserve,
            RowExtent {
                exact: Some(p),
                minimum: 0,
                upper: p,
                reservation: None,
            },
        ),
        carried: row(carried, outer.latch(), initialized),
        result: RowVersion {
            value: outer.result(),
            at: outer.exit(),
        },
        field: 0,
        initialized,
        stored,
        compressed,
    })
}

// Each proved literal quad emits at most a word. Rounding a run up
// to a whole quad costs at most three more literals. T matches leave
// at most T+1 runs. Each match can emit one word, then the block ends
// with at most two flushes. Account for the actual largest header.
pub(in super::super) fn growth(headers: &[CompressedOutput], minimum: u64) -> Option<(u64, u64)> {
    envelope(
        headers.iter().map(|h| h.maximum_header_growth).max()?,
        minimum,
    )
}

fn envelope(header: u64, minimum: u64) -> Option<(u64, u64)> {
    let word = size_of::<u64>() as u64;
    let lanes = 4;
    let literal = word.div_ceil(lanes);
    let rounding = (lanes - 1) * literal;
    // L + minimum*T <= N. This rate pays for every input literal
    // and every disjoint token, including its preceding run's rounding.
    if minimum == 0 {
        return None;
    }
    let token = (word + rounding).div_ceil(minimum);
    let fixed = header.checked_add(rounding)?.checked_add(2 * word)?;
    Some((literal.max(token), fixed))
}

pub(in super::super) fn header(
    shape: &Shape<'_, '_>,
    writer: &super::super::Tail,
    proof: &consumers::Writer,
    prefix: Value,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
    direct: Option<&super::super::fixed_alphabets::Alphabets>,
) -> Option<CompressedOutput> {
    let init = writer.initialize();
    let seed = shape.pack(writer.seed(), init)?;
    let initial = seed.get(..3)?.try_into().ok()?;
    let state = header_lengths::state_frame(shape, initial)?;
    let (fixed_header, dynamic_header, maximum_header_growth) =
        if let Some(fixed) = header_lengths::flush(shape, state, init) {
            if fixed.prefix != prefix {
                return None;
            }
            (Some(fixed.site), None, 8)
        } else {
            let [fixed, dynamic] = if let Some(alphabet) = direct {
                literal_terminal::select_headers(shape, writer.parent(), initial, prefix, init,
                    |result, at| alphabet.header(shape, prefix, result, at))?
            } else {
                literal_terminal::headers(shape, writer.parent(), initial, prefix, init, lengths)?
            };
            let (fixed, fixed_bytes) = fixed?;
            let (dynamic, dynamic_bytes) = dynamic?;
            (Some(fixed), Some(dynamic), fixed_bytes.max(dynamic_bytes))
        };
    Some(CompressedOutput {
        scope: proof.iteration,
        source: RowVersion {
            value: prefix,
            at: init,
        },
        returned: proof.output,
        fixed_header,
        dynamic_header: dynamic_header.filter(|_| direct.is_none()),
        direct_writes: match (direct, dynamic_header) {
            (Some(alphabet), Some(id)) => Some(alphabet.flushes(id)?),
            _ => None,
        },
        maximum_header_growth,
    })
}

fn stored_arm(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Caller<'_>,
    id: u32,
    writer: &super::super::Tail,
    prefix: Value,
    loan: Value,
) -> Result<StoredOutput, Missing> {
    let init = writer.initialize();
    let (span, step) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(id) {
                return None;
            }
            Some((site, stored_writer::nested_step(shape, id, site)?))
        }).ok_or((init, "stored block lost its current chunk traversal"))?;
    let (_, [(yes, _), (no, _)]) = shape.values_selected_by(step.final_flag, blocks.terminal, init)
        .ok_or((init, "stored block final flag must follow its own terminal comparison"))?;
    if step.initial_prefix != prefix {
        return Err((span, "stored block must consume the current prefix"));
    }
    // Resolve the original field at the call. Its packed source can
    // still belong to a child activation which ended before this call.
    if shape.borrowed_row(step.input, init) != Some(loan) {
        let rows = super::super::scanned_cursor::induction::resources::scan_values::Transport::new(shape);
        let origins = rows.sources(Place::value(step.input_seed, init))
            .ok_or((span, "stored input must trace every returned frame field"))?;
        if origins.iter().any(|p| !p.fields.is_empty() || p.value != loan) {
            return Err((span, "stored input must have the same loan on every path"));
        }
    }
    // The stored step resolves the seed projections before recording
    // them. Compare both endpoints at this same activation frontier.
    let endpoints = [blocks.begin, blocks.end].map(|v| shape.packed_source(v, init));
    if [step.begin,step.end] != endpoints {
        return Err((span, "stored span differs from the current token block"));
    }
    if shape.u64(yes) != Some(1) || shape.u64(no) != Some(0) {
        return Err((init, "stored block must signal the final chunk only at the end"));
    }
    let chunk = dag.constant(step.chunk);
    let maximum_chunk = dag.binary(Op::Minimum, blocks.block_bytes, chunk)
        .ok_or((span, "stored block lost its clipped chunk size"))?;
    let [header, pad, len, nlen] = step.headers;
    Ok(StoredOutput {
        scope: id,
        result: RowVersion {
            value: step.result,
            at: step.exit,
        },
        appends: [header, pad, len, nlen, span],
        chunks: blocks.maximum_span.div_ceil(step.chunk),
        maximum_chunk,
    })
}

#[cfg(test)]
mod envelope_tests {
    use super::envelope;

    #[test]
    fn account_for_every_run_and_every_header() {
        for header in [0, 13, 1049, 8123] {
            for minimum in 1..=15 {
                let (rate, extra) = envelope(header, minimum).unwrap();
                for matches in 0..=8 {
                    for literals in 0..=64u64 {
                        let n = literals + matches * minimum;
                        let words = (literals + 3 * (matches + 1)) / 4;
                        assert!(rate * n + extra >= header + 8 * (words + matches + 2));
                    }
                }
            }
        }
        assert_eq!(envelope(1, 0), None);
        assert_eq!(envelope(u64::MAX, 1), None);
    }
}
