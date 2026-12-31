//! Join the two parser results and the empty-token route at the match block.

use super::super::match_blocks::{Geometry, project};
use super::{
    ActionProof, CompactPortKind, Missing, Primitive, RowExtent, RowFact, RowVersion, Shape, Site,
    Value, WorkDag, frame_or_scalar, header_runs::branches, match_dense_continuation,
    match_dense_interior, match_refill, operation, record, row_fact, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::Expr;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const JOIN: &str =
    "match block must use one current parser output for history, tokens and coverage";
const RESET: &str = "match block must carry the current history and cleared token row";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    frame: RowVersion,
    parse: Site,
    sample: Site,
    parsed: [Returned; 2],
    skipped: [RowVersion; 3],
    indexed_through: RowVersion,
    history: RowFact,
    pub(in super::super) clear: Clear,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

#[derive(Serialize)]
struct Returned {
    frame: RowVersion,
    fields: [RowVersion; 3],
}

/// Source-side clear feeds the outer backedge with an exact zero extent.
/// The backing remains an owned transition to be checked after selection.
#[derive(Serialize)]
pub(in super::super) struct Clear {
    pub(in super::super) before: RowFact,
    pub(in super::super) after: RowFact,
    pub(in super::super) copied: Expr,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    refill: &match_refill::Certificate,
    sampled: &match_dense_continuation::Certificate,
    clipped: &match_dense_interior::Certificate,
) -> Result<Certificate, Missing> {
    let reset = &blocks.reset;
    let frame = reset.block;
    let bad = (frame.at, JOIN);
    let sample_result = sampled.returned();
    let clipped_result = clipped.clipped_return().ok_or(bad)?;
    let outer = tail(shape, blocks.iteration).ok_or(bad)?;
    let latch = outer.latch();
    let fields = shape.pack(outer.next(), latch).ok_or(bad)?;
    let &[_, _, _, _, history, tokens, _, end, indexed, _, _] = fields else {
        return Err(bad);
    };
    let reset_bad = (reset.site, RESET);
    let ([before], after) =
        operation(shape, reset.site, Primitive::SequenceClear).ok_or(reset_bad)?;
    let history_at = shape.site(history).ok_or(reset_bad)?;
    if project(shape, history) != Some((frame.value, 0))
        || project(shape, before) != Some((frame.value, 1))
        || version(before, reset.site) != reset.source
        || version(after, reset.site) != reset.result.row
        || tokens != after
        || reset.next_lane != 5
        || !shape.definition_precedes(history_at, reset.site)
        || end != blocks.end
    {
        return Err(reset_bad);
    }

    let (parse, parse_test, [active, skipped]) = branches(shape, blocks.iteration)
        .find_map(|(_, test)| {
            let (guard, outputs) = shape.values_selected_by(frame.value, test, frame.at)?;
            let (_, [(mark, _), (unchanged, at)]) =
                shape.values_selected_by(indexed, test, latch)?;
            (mark == blocks.end && shape.same_row(outer.carrier(), 8, unchanged, at))
                .then_some((guard, test, outputs))
        })
        .ok_or(bad)?;
    let (index_guard, index_routes) = shape
        .values_selected_by(indexed, parse_test, latch)
        .ok_or(bad)?;
    let (sample, parsed) = branches(shape, blocks.iteration)
        .find_map(|(_, test)| shape.values_selected_by(active.0, test, active.1))
        .ok_or(bad)?;
    let mut sites = BTreeSet::from([
        parse,
        sample,
        index_guard,
        active.1,
        skipped.1,
        parsed[0].1,
        parsed[1].1,
        index_routes[0].1,
        index_routes[1].1,
        history_at,
        frame.at,
        shape.site(outer.next()).ok_or(reset_bad)?,
        shape
            .site(shape.packed_source(outer.next(), latch))
            .ok_or(reset_bad)?,
    ]);
    let [sampled, clipped] = parsed;
    let sampled = check_return(shape, sample_result, sampled, &mut sites)?;
    let clipped = check_return(shape, clipped_result, clipped, &mut sites)?;
    let &[old_history, old_tokens, covered] = shape.pack(skipped.0, skipped.1).ok_or(bad)? else {
        return Err(bad);
    };
    if old_history != refill.joined.row.value
        || !shape.definition_precedes(refill.joined.row.at, skipped.1)
        || shape.u64(covered) != Some(0)
        || !shape.same_row(outer.carrier(), 5, old_tokens, skipped.1)
    {
        return Err(bad);
    }
    let skipped_at = shape.site(skipped.0).ok_or(bad)?;
    sites.insert(skipped_at);
    let mut actions = BTreeMap::new();
    for site in sites {
        record(
            &mut actions,
            site,
            frame_or_scalar(shape, site).ok_or((site, JOIN))?,
        )?;
    }
    let before = row_fact(
        before,
        reset.site,
        CompactPortKind::U64Row,
        RowExtent {
            exact: None,
            minimum: 0,
            upper: blocks.token_budget.as_ref().ok_or(bad)?.per_block_tokens,
            reservation: None,
        },
    );
    let zero = dag.constant(0);
    if reset.result.extent.exact != Some(zero) {
        return Err(reset_bad);
    }
    Ok(Certificate {
        frame,
        parse,
        sample,
        parsed: [sampled, clipped],
        skipped: [old_history, old_tokens, covered].map(|value| version(value, skipped_at)),
        indexed_through: version(indexed, latch),
        history: row_fact(
            history,
            history_at,
            CompactPortKind::U64Row,
            refill.joined.extent,
        ),
        clear: Clear {
            before,
            after: reset.result,
            copied: zero,
        },
        actions,
    })
}

fn check_return(
    shape: &Shape<'_, '_>,
    expected: RowVersion,
    (value, at): (Value, Site),
    sites: &mut BTreeSet<Site>,
) -> Result<Returned, Missing> {
    let bad = (at, JOIN);
    let &[history, tokens, covered] = shape.pack(value, at).ok_or(bad)? else {
        return Err(bad);
    };
    let site = shape.site(value).ok_or(bad)?;
    if !shape.definition_precedes(expected.at, site) {
        return Err(bad);
    }
    let values = [history, tokens, covered];
    for (index, value) in values.into_iter().enumerate() {
        if project(shape, value) != Some((expected.value, index)) {
            return Err(bad);
        }
        sites.insert(shape.site(value).ok_or(bad)?);
    }
    sites.insert(site);
    Ok(Returned {
        frame: expected,
        fields: values.map(|value| version(value, site)),
    })
}
