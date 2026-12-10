//! Reuse the match traversal's current prefixes and code-table read proofs.

use super::{
    ReadBound, Shape, WorkDag, WriterEffect, append, header_lengths, header_runs,
    exact, read, read_operands, row,
};
use super::super::{
    Missing, match_blocks::{Geometry, output::MatchOutput},
    scanned_cursor::induction::resources::scan_rows,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    output: &MatchOutput,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
    items: &BTreeMap<u32, header_runs::writer::Proof>,
) -> Result<Vec<WriterEffect>, Missing> {
    let mut effects = Vec::new();
    for proof in blocks.writers.values() {
        let writer = proof.as_ref().map_err(|&missing| missing)?;
        for site in [writer.run_effects.append, writer.append, writer.terminal_flush] {
            append(shape, dag, &mut effects, site, output.initialized, 8)?;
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
            if let Some(initialized) = proof.initialized.filter(|&extent| proof.maximum_selector <= extent) {
                let extent = exact(dag.constant(initialized), initialized);
                effects.push(read(shape, dag, site, row(source, site, width, extent), selector,
                    ReadBound::Initialized { maximum_selector: proof.maximum_selector }));
            }
        }
    }
    // Several matched writers can dispatch through the same checked header.
    // Bind each shared source write once, with its maximum across the callers.
    let mut fixed = BTreeMap::<_, u64>::new();
    let mut dynamic = BTreeSet::new();
    for compressed in &output.compressed {
        if let Some(site) = compressed.fixed_header {
            let maximum = fixed.entry(site).or_default();
            *maximum = (*maximum).max(compressed.maximum_header_growth.min(8));
        }
        dynamic.extend(compressed.dynamic_header);
    }
    for (site, bytes) in fixed {
        append(shape, dag, &mut effects, site, output.initialized, bytes)?;
    }
    for scope in dynamic {
        let proof = lengths.get(&scope)
            .ok_or((output.result.at, "match header lost its checked length writer"))?;
        let item = items.get(&proof.item_writer)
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
