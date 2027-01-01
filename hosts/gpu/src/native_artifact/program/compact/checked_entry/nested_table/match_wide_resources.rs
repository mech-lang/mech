//! Prove the wide parser's current seek, guarded comparison and row transport.

use super::super::match_blocks::{Geometry, WideWindow};
use super::{
    ActionProof, Backing, Missing, Op, Primitive, Region, RowFact, RowVersion, Shape, Site, Tail,
    Value, VisitDomain, WorkDag, WriterScope, backing_requests, binary, cover_actions,
    header_runs::branches,
    local_scope, match_history_keys, match_history_seed, match_refill,
    match_refill::HistoryRows,
    match_sampled_bounds::{Reads, extension_bytes, extension_words},
    match_sampled_complete::{Flow, plus_one_base},
    operands_for, record, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op as WorkOp};
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "match_wide_finish.rs"]
mod finish;

const ENTRY: &str = "wide parsing needs the current block, reset tokens and refilled history";
const SEEK: &str = "wide seek must probe and return the current bounded history and input";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    parser: u32,
    activation: Site,
    input_history: RowFact,
    seek: Seek,
    pub(in super::super) seek_budget: SeekBudget,
    history_keys: match_history_keys::Certificate,
    result: finish::Closed,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

impl Certificate {
    pub(super) fn returned(&self) -> RowVersion {
        self.result.result
    }
}

#[derive(Serialize)]
struct Seek {
    result: RowVersion,
    row: RowFact,
    position: Value,
    stop: Value,
    more: Site,
    probe: Site,
    position_before_candidate: Value,
    replace: Site,
}

/// The seek cursors never repeat across activations in the same block.
/// Keep this relationship in addition to the individual source budgets.
#[derive(Serialize)]
pub(in super::super) struct SeekBudget {
    pub(in super::super) scope: u32,
    pub(in super::super) ancestor: u32,
    pub(in super::super) visits: Expr,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &match_history_seed::Certificate,
    refill: &match_refill::Certificate,
) -> Result<Certificate, Missing> {
    let mut windows = blocks.wide.values().filter_map(|proof| proof.as_ref().ok());
    let bad = (blocks.header, ENTRY);
    let window = windows.next().ok_or(bad)?;
    if windows.next().is_some() {
        return Err(bad);
    }
    let parser = tail(shape, window.parser).ok_or(bad)?;
    let seek = tail(shape, window.seek).ok_or(bad)?;
    let owner = tail(shape, blocks.iteration).ok_or(bad)?;
    let init = parser.initialize();
    let bad = (init, ENTRY);
    let &[source, history, tokens, covered, begin, origin, length, _] =
        shape.pack(parser.seed(), init).ok_or(bad)?
    else {
        return Err(bad);
    };
    if parser.parent() != Some(blocks.iteration)
        || seek.parent() != Some(window.parser)
        || [begin, origin, length] != [blocks.begin, blocks.begin, blocks.length]
        || shape.u64(covered) != Some(0)
        || history != refill.joined.row.value
        || !shape.definition_precedes(refill.joined.row.at, init)
        || !shape.same_row(owner.carrier(), 0, source, init)
        || !shape.same_row(owner.carrier(), blocks.reset.next_lane as u32, tokens, init)
        || ![0, 5, 6, 7]
            .into_iter()
            .all(|lane| shape.invariant_lane(parser, lane))
        || seed.caller != blocks.iteration
    {
        return Err(bad);
    }
    let seek_init = seek.initialize();
    let &[input, current, position, stop] = shape.pack(seek.seed(), seek_init).ok_or(bad)? else {
        return Err(bad);
    };
    if ![input, current, position, stop]
        .into_iter()
        .enumerate()
        .all(|(lane, value)| shape.same_row(parser.carrier(), [0, 1, 4, 7][lane], value, seek_init))
        || stop != window.stop
    {
        return Err((seek_init, ENTRY));
    }

    let mut actions = BTreeMap::new();
    let plan = SeekPlan {
        shape,
        blocks,
        window,
        seek,
    };
    let (resources, keys) = plan.prove(dag, seed, &mut actions)?;
    let finished = finish::WideResult {
        shape,
        blocks,
        window,
        parser,
        seek: &resources,
        keys: &keys,
    }
    .prove(dag, &mut actions)?;
    let word = tail(shape, window.forward_range.word_extension).ok_or(bad)?;
    let byte = tail(shape, window.forward_range.byte_extension).ok_or(bad)?;
    let reindex = tail(shape, finished.reindex.slow).ok_or(bad)?;
    let budget = blocks.token_budget.as_ref().ok_or(bad)?;
    let cursor_span = dag
        .with_constant(
            WorkOp::SaturatingSubtract,
            blocks.block_bytes,
            window.forward_range.maximum_accepted,
        )
        .ok_or(bad)?;
    let terminal = dag.constant(1);
    let visit_budget = dag.binary(WorkOp::Add, cursor_span, terminal).ok_or(bad)?;
    let lifted = SeekBudget {
        scope: window.seek,
        ancestor: blocks.iteration,
        visits: visit_budget,
    };
    let mut scopes = vec![
        WriterScope {
            source: window.parser,
            header: parser.header(),
            latch: parser.latch(),
            parent: parser.parent(),
            active: budget.per_block_tokens,
            terminal,
            domain: VisitDomain::PerActivation,
        },
        WriterScope {
            source: window.seek,
            header: seek.header(),
            latch: seek.latch(),
            parent: seek.parent(),
            active: cursor_span,
            terminal,
            domain: VisitDomain::PerActivation,
        },
    ];
    let max = window
        .forward_range
        .maximum_accepted
        .checked_sub(8)
        .ok_or(bad)?;
    for (scope, child, visits) in [
        (window.forward_range.word_extension, word, max / 8),
        (window.forward_range.byte_extension, byte, max % 8),
        (finished.reindex.slow, reindex, 2),
    ] {
        scopes.push(local_scope(
            dag,
            scope,
            child.header(),
            child.latch(),
            child.parent(),
            visits,
        ));
    }
    cover_actions(
        shape,
        &scopes,
        &finished.reindex.inactive,
        Some(Region::loops(&[window.parser])),
        &mut actions,
    )?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        parser: window.parser,
        activation: init,
        input_history: refill.joined,
        seek: resources,
        seek_budget: lifted,
        history_keys: keys,
        result: finished,
        scopes,
        actions,
        backing,
    })
}

struct SeekPlan<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    blocks: &'a Geometry,
    window: &'a WideWindow,
    seek: &'p Tail,
}

impl SeekPlan<'_, '_> {
    fn prove(
        &self,
        dag: &mut WorkDag,
        seed: &match_history_seed::Certificate,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<(Seek, match_history_keys::Certificate), Missing> {
        let Self {
            shape,
            blocks,
            window,
            seek,
        } = *self;
        let latch = seek.latch();
        let bad = (latch, SEEK);
        let &[input, next_row, _, stop] = shape.pack(seek.next(), latch).ok_or(bad)? else {
            return Err(bad);
        };
        let &[returned_row, position, current, _, distance] =
            shape.pack(seek.returned(), seek.finish()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let distance_at = shape.site(distance).ok_or(bad)?;
        let [packed, entry] =
            binary(shape, distance, Op::U64WrappingSub, distance_at).ok_or(bad)?;
        let (key, coordinate) =
            match_history_keys::packed(shape, packed, distance_at).ok_or(bad)?;
        let (more, chosen) = branches(shape, window.seek)
            .find_map(|(site, test)| {
                let alternatives = shape.values_selected_by(entry, test, distance_at)?;
                (binary(shape, test, Op::U64Lt, site) == Some([position, stop]))
                    .then_some((test, alternatives))
            })
            .ok_or(bad)?;
        let (more_guard, [read, unprobed]) = chosen;
        let (probe, [carried_history, selector]) =
            operands_for(shape, read.0, Primitive::MatrixScalarAccess, read.1).ok_or(bad)?;
        let (prefix_guard, [prefix, empty]) = shape
            .values_selected_by(key, more, distance_at)
            .ok_or(bad)?;
        if coordinate != position
            || shape.u64(unprobed.0) != Some(0)
            || !shape.is_zero_u32(empty.0)
            || !shape.true_edge_precedes(more_guard, probe)
            || returned_row != next_row
        {
            return Err(bad);
        }
        let keys = match_history_keys::derive(shape, dag, blocks, seed, window.seek, probe, key)?;
        let rows = HistoryRows::derive(dag, blocks.input, keys.row.row).ok_or(bad)?;
        record(
            actions,
            probe,
            ActionProof::Read {
                row: keys.row.row,
                result: version(read.0, probe),
                selector,
                length_guard: None,
            },
        )?;

        let (update_guard, [updated, untouched]) =
            shape.values_selected_by(next_row, more, latch).ok_or(bad)?;
        let update = shape.site(updated.0).ok_or(bad)?;
        let flow = Flow::new(shape, window.seek, probe, &keys, rows);
        let write = flow.write(updated.0, actions)?;
        if write.old != carried_history
            || write.key != key
            || write.position != position
            || untouched.0 != carried_history
            || !shape.true_edge_precedes(update_guard, update)
            || plus_one_base(shape, selector, probe) != plus_one_base(shape, write.selector, update)
        {
            return Err((update, SEEK));
        }
        let range = &window.forward_range;
        let word = tail(shape, range.word_extension).ok_or(bad)?;
        let byte = tail(shape, range.byte_extension).ok_or(bad)?;
        let &[loan, now, prior, _, _] = shape.pack(word.seed(), word.initialize()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let [a, b] = binary(shape, range.difference, Op::U64BitXor, range.comparison).ok_or(bad)?;
        let (window_guard, [full, none]) = shape
            .values_selected_by(current, range.probe, range.comparison)
            .ok_or(bad)?;
        let comparison_guard = branches(shape, window.seek)
            .find_map(|(at, test)| {
                let prior_at = shape.site(b)?;
                (test == range.probe && shape.true_edge_precedes(at, prior_at)).then_some(at)
            })
            .ok_or(bad)?;
        if [loan, now] != [input, position] || a != current || shape.u64(none.0) != Some(0) {
            return Err(bad);
        }
        let mut reads = Reads {
            shape,
            input: blocks.input,
            actions,
        };
        reads.prefix32(prefix.0, prefix.1, input, position, prefix_guard)?;
        reads.prefix(full.0, full.1, input, position, window_guard, 8)?;
        reads.prefix(b, range.comparison, input, prior, comparison_guard, 8)?;
        let words = extension_words(
            shape,
            range.word_extension,
            word,
            byte.initialize(),
            &mut reads,
        )?;
        let bytes = extension_bytes(shape, range.byte_extension, byte, &mut reads)?;
        if words.seed != input || bytes.seed != words.carried {
            return Err(bad);
        }
        Ok((
            Seek {
                result: version(seek.result(), seek.exit()),
                row: rows.row(returned_row, seek.finish()),
                position,
                stop,
                more: prefix_guard,
                probe,
                position_before_candidate: prior,
                replace: update,
            },
            keys,
        ))
    }
}
