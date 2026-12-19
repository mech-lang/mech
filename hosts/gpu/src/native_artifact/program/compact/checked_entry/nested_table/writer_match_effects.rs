//! Reuse the match traversal's current prefixes and code-table read proofs.

use super::{
    InputSpan, ReadBound, RowExtent, Shape, WorkDag, WriterEffect, append,
    exact, read, read_operands, row,
};
use super::super::{
    Action, CompactPortKind, Loop, Missing, Planning, Primitive, Value,
    latest_write::Resolver,
    literal_quad,
    match_blocks::{Geometry, consumers::Writer, output::{Caller, CompressedOutput, MatchOutput}},
    scanned_cursor::induction::resources::{scan_rows, scan_selectors, scan_values::Transport},
};
use mech_engine::native_artifact::NativeIterationValueScope;
use std::collections::{BTreeMap, BTreeSet};

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    output: &MatchOutput,
    planning: &Planning,
) -> Result<Vec<WriterEffect>, Missing> {
    compose(shape, dag, &Caller::parsed(blocks)?, output, planning)
}

pub(in super::super) fn compose(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Caller<'_>,
    output: &MatchOutput,
    planning: &Planning,
) -> Result<Vec<WriterEffect>, Missing> {
    emit(shape, dag, planning, Encoding {
        input: blocks.input, block_bytes: blocks.block_bytes,
        token_limit: blocks.token_limit, writers: blocks.writers,
        initialized: output.initialized, compressed: &output.compressed, at: output.result.at,
    })
}

/// Both block traversals and one-shot writers have these same
/// obligations at the point where the token row is consumed.
pub(super) struct Encoding<'a> {
    pub(super) input: RowExtent,
    pub(super) block_bytes: super::Expr,
    pub(super) token_limit: super::Expr,
    pub(super) writers: &'a BTreeMap<u32, Result<Writer, Missing>>,
    pub(super) initialized: RowExtent,
    pub(super) compressed: &'a [CompressedOutput],
    pub(super) at: super::Site,
}

pub(super) fn emit(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    planning: &Planning,
    output: Encoding<'_>,
) -> Result<Vec<WriterEffect>, Missing> {
    let mut effects = Vec::new();
    let resolver = Resolver::new(shape);
    let transport = Transport::new(shape);
    for proof in output.writers.values() {
        let writer = proof.as_ref().map_err(|&missing| missing)?;
        for site in [writer.run_effects.append, writer.append, writer.terminal_flush] {
            append(shape, dag, &mut effects, site, output.initialized, 8)?;
        }
        if let Some(arms) = &writer.split {
            for site in [arms.single_append, arms.empty_append].into_iter()
                .chain(arms.pair.iter().flat_map(|pair| pair.appends))
            {
                append(shape, dag, &mut effects, site, output.initialized, 8)?;
            }
        }
        let (tokens, selector) = read_operands(shape, writer.token_read)?;
        if tokens != writer.token_row.value {
            return Err((writer.token_read, "matched writer changed its counted token row"));
        }
        let token_extent = RowExtent {
            exact: None, minimum: 0, upper: output.token_limit, reservation: None,
        };
        effects.push(read(shape, dag, writer.token_read,
            row(tokens, writer.token_read, CompactPortKind::U64Row, token_extent), selector, writer.token_bound));
        for &site in writer.run_effects.input.iter()
            .chain(writer.split.iter().flat_map(|arms| {
                    std::iter::once(&arms.input_read).chain(arms.pair.iter().flat_map(|pair| &pair.input))
                }))
        {
            let (input, selector) = read_operands(shape, site)?;
            let current = row(input, site, CompactPortKind::U8, output.input);
            let span = InputSpan {
                row: current, begin: writer.start, end: writer.next_match,
                maximum_bytes: output.block_bytes, whole_call_maximum_bytes: output.input.upper,
            };
            effects.push(read(shape, dag, site, current, selector, ReadBound::Clipped(span)));
        }
        let Loop::Tail(tail) = &shape.plan().iterations()[writer.iteration as usize] else {
            return Err((writer.header, "matched writer lost its checked Tail"));
        };
        let words = shape.pack(tail.seed(), tail.initialize()).and_then(|lanes| lanes.get(8))
            .ok_or((writer.header, "matched writer lost its current codebook seed"))?;
        let codebook = literal_quad::codebook(
            shape, &resolver, &planning.phases, &planning.header_runs, tail, *words,
        ).map(|[minimum, maximum]| {
            let upper = dag.constant(maximum);
            RowExtent { exact: (minimum == maximum).then_some(upper), minimum, upper, reservation: None }
        }).or_else(|| {
            // Separate alphabet builders return the final fixed-size
            // code row directly. Trace both choices through replacements.
            let at = tail.initialize();
            let current = scan_rows::derive(dag, &transport, super::RowVersion { value: *words, at },
                super::Place::value(*words, at), &BTreeMap::new())?;
            (current.row.kind == CompactPortKind::U32Row).then_some(current.row.extent)
        });
        if let Some(extent) = codebook.filter(|extent| extent.minimum >= 1 << u8::BITS) {
            for &site in writer.run_effects.codes.iter()
                .chain(writer.split.iter().flat_map(|arms| {
                    std::iter::once(&arms.code_read).chain(arms.pair.iter().flat_map(|pair| &pair.codes))
                }))
            {
                let (table, selector) = read_operands(shape, site)?;
                if scan_rows::kind(shape, table) != Some(CompactPortKind::U32Row) {
                    return Err((site, "matched writer code read changed the current element kind"));
                }
                effects.push(read(
                    shape,
                    dag,
                    site,
                    row(table, site, CompactPortKind::U32Row, extent),
                    selector,
                    ReadBound::Initialized {
                        maximum_selector: 1 << u8::BITS,
                    },
                ));
            }
        }
        if let Some(extent) = codebook {
            codebook_seed_reads(shape, &transport, dag, writer, *words, extent, &mut effects);
        }
        if let Some(extent) = codebook.filter(|extent| extent.minimum >= writer.terminal_selector) {
            let (table, selector) = read_operands(shape, writer.terminal_symbol)?;
            effects.push(read(
                shape,
                dag,
                writer.terminal_symbol,
                row(
                    table,
                    writer.terminal_symbol,
                    CompactPortKind::U32Row,
                    extent,
                ),
                selector,
                ReadBound::Initialized {
                    maximum_selector: writer.terminal_selector,
                },
            ));
        }
        for proof in &writer.coded_reads {
            let site = proof.current.at;
            let (source, selector) = read_operands(shape, site)?;
            if source != proof.current.value || selector != proof.index {
                return Err((site, "precomputed code read changed its certified row or selector"));
            }
            let width = scan_rows::kind(shape, source).ok_or((site, "code read has no unsigned row"))?;
            let extent = exact(dag.constant(proof.initialized), proof.initialized);
            effects.push(read(shape, dag, site, row(source, site, width, extent), selector,
                ReadBound::Initialized { maximum_selector: proof.initialized }));
        }
        for proof in &writer.ordinary_reads {
            let site = proof.current.at;
            let (source, selector) = read_operands(shape, site)?;
            if source != proof.current.value || selector != proof.selector {
                return Err((site, "ordinary code read changed its certified row or selector"));
            }
            let width = scan_rows::kind(shape, source).ok_or((site, "code read has no unsigned row"))?;
            let extent = if let Some(initialized) = proof.initialized {
                Some(exact(dag.constant(initialized), initialized))
            } else {
                // The matched writer verified that these reads use its
                // invariant codebook lane, including both seed alternatives.
                codebook
            };
            if let Some(extent) = extent.filter(|extent| proof.maximum_selector <= extent.minimum) {
                effects.push(read(shape, dag, site, row(source, site, width, extent), selector,
                    ReadBound::Initialized { maximum_selector: proof.maximum_selector }));
            }
        }
    }
    // Several matched writers can dispatch through the same checked header.
    // Bind each shared source write once, with its maximum across the callers.
    let mut fixed = BTreeMap::<_, u64>::new();
    let mut dynamic = BTreeSet::new();
    for compressed in output.compressed {
        if let Some(site) = compressed.fixed_header {
            let maximum = fixed.entry(site).or_default();
            *maximum = (*maximum).max(compressed.maximum_header_growth.min(8));
        }
        if let Some(writes) = compressed.direct_writes {
            for (site, bytes) in writes.into_iter().zip([8, 7, 2]) {
                let maximum = fixed.entry(site).or_default();
                *maximum = (*maximum).max(bytes);
            }
        }
        dynamic.extend(compressed.dynamic_header);
    }
    for (site, bytes) in fixed {
        append(shape, dag, &mut effects, site, output.initialized, bytes)?;
    }
    for scope in dynamic {
        let proof = planning.header_length_writers.get(&scope)
            .ok_or((output.at, "match header lost its checked length writer"))?;
        let item = planning.header_item_writers.get(&proof.item_writer)
            .ok_or((proof.header, "match header lost its checked precode items"))?;
        for (site, bytes) in proof.flush_appends.into_iter().zip(proof.maximum_flush_bytes) {
            append(shape, dag, &mut effects, site, output.initialized, bytes)?;
        }
        append(shape, dag, &mut effects, item.append, output.initialized, item.maximum_append_bytes)?;
    }
    effects.sort_by_key(|effect| effect.site);
    if let Some(pair) = effects.windows(2).find(|pair| pair[0].site == pair[1].site) {
        return Err((pair[0].site, "match writer effects overlap at the same source action"));
    }
    Ok(effects)
}


fn codebook_seed_reads(
    shape: &Shape<'_, '_>, transport: &Transport<'_, '_>, dag: &mut WorkDag,
    writer: &super::super::match_blocks::consumers::Writer,
    codebook: Value, extent: RowExtent, effects: &mut Vec<WriterEffect>,
) {
    let Some(&NativeIterationValueScope::Immutable { iteration }) = shape.plan().value_scopes().get(codebook.get() as usize)
    else { return };
    let Ok(definitions) = shape.facts.definition_sites(codebook.get()) else { return };
    let Some(sites) = definitions.iter().map(|definition| definition.site()).collect::<Option<Vec<_>>>()
    else { return };
    if sites.is_empty() {
        return;
    }
    for proof in &writer.coded_reads {
        let Some(builder) = shape.plan().collections().get(proof.collection as usize) else { continue };
        let &[generator] = builder.generators() else { continue };
        for (site, block) in shape.plan().blocks().iter().enumerate() {
            let site = site as u32;
            if block.iteration() != Some(generator)
                || !shape.facts.lexical_ancestor(iteration, Some(generator))
            {
                continue;
            }
            let Action::LibraryCall { template, operands, .. } = block.action() else { continue };
            let &[source, selector] = operands.as_ref() else { continue };
            if template.primitive() != Primitive::MatrixScalarAccess || source != codebook
                || !shape.current_precedes(&sites, site, iteration)
                || effects.iter().any(|effect| effect.site == site)
            {
                continue;
            }
            let Some(range) = scan_selectors::range(transport, selector, site, None) else { continue };
            if range.minimum == 0 || range.maximum > extent.minimum {
                continue;
            }
            let current = row(source, site, CompactPortKind::U32Row, extent);
            effects.push(read(shape, dag, site, current, selector,
                ReadBound::Initialized { maximum_selector: range.maximum }));
        }
    }
}
