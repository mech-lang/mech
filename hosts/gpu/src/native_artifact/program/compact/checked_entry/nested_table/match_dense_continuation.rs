//! Tie forward dense matching to the sampled parser's actual outgoing frame.

use super::super::match_blocks::{Geometry, ProbeLimit, project};
use super::{
    ActionProof, Backing, Missing, Op, Primitive, RowVersion, Shape, Site, Tail, Value, WorkDag,
    WriterScope, binary,
    header_runs::branches,
    local_scope, match_history_keys, match_history_seed,
    match_sampled_bounds::{self, Reads, extension_bytes, extension_words},
    match_sampled_complete, operands_for, operation, record, tail, version,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "match_dense_finish.rs"]
mod finish;

const ENTRY: &str = "dense continuation must start from the current sampled result and block";
const READ: &str = "dense continuation must compare the current and earlier bounded windows";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    parser: u32,
    activation: Site,
    incoming: RowVersion,
    current_tokens: RowVersion,
    current_position: Value,
    prior_position: Value,
    distance: Value,
    current_word: Value,
    active: Site,
    idle_precheck: Site,
    history: match_history_keys::Certificate,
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

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &match_history_seed::Certificate,
    sampled: &match_sampled_bounds::Certificate,
    complete: &match_sampled_complete::Certificate,
) -> Result<Certificate, Missing> {
    let dormant = sampled
        .deferred
        .as_ref()
        .ok_or((complete.returned.at, ENTRY))?;
    let initialize = dormant.initialize;
    let entry = (initialize, ENTRY);
    let parser = dormant.parser;
    let dense = tail(shape, parser).ok_or(entry)?;
    let owner = tail(shape, blocks.iteration).ok_or(entry)?;
    let window = blocks
        .dense
        .get(&parser)
        .ok_or(entry)?
        .as_ref()
        .map_err(|&bad| bad)?;
    let &[
        source,
        history,
        tokens,
        covered,
        cursor,
        begin,
        end,
        length,
        _,
        stop,
        mode,
    ] = shape.pack(dense.seed(), initialize).ok_or(entry)?
    else {
        return Err(entry);
    };
    if dense.initialize() != initialize
        || dense.parent() != Some(blocks.iteration)
        || !shape.definition_precedes(complete.returned.at, initialize)
        || ![history, tokens, covered, cursor]
            .into_iter()
            .enumerate()
            .all(|(field, value)| project(shape, value) == Some((complete.returned.value, field)))
        || !shape.same_row(owner.carrier(), 0, source, initialize)
        || [begin, end, length, stop] != [blocks.begin, blocks.end, blocks.length, blocks.end]
        || shape.boolean(mode) != Some(false)
        || ![0, 5, 6, 7, 8, 9, 10]
            .into_iter()
            .all(|lane| shape.invariant_lane(dense, lane))
    {
        return Err(entry);
    }

    let bad = (window.write, READ);
    let [first] = window.first_match.as_slice() else {
        return Err(bad);
    };
    let limit = first.limit.as_ref().ok_or(bad)?;
    let comparison = &limit.comparison;
    let word = tail(shape, limit.word_walk).ok_or(bad)?;
    let remainder = tail(shape, limit.remainder_after_word).ok_or(bad)?;
    let direct = tail(shape, limit.byte_walk).ok_or(bad)?;
    let &[input, now, prior, _, _] = shape.pack(word.seed(), word.initialize()).ok_or(bad)? else {
        return Err(bad);
    };
    let [packed, old] =
        binary(shape, first.distance, Op::U64WrappingSub, comparison.at).ok_or(bad)?;
    let (key, position) = match_history_keys::packed(shape, packed, comparison.at).ok_or(bad)?;
    let (probe, [_, selector]) =
        operands_for(shape, old, Primitive::MatrixScalarAccess, comparison.at).ok_or(bad)?;
    if !shape.same_row(dense.carrier(), 0, input, word.initialize())
        || remainder.parent() != Some(limit.word_walk)
        || shape.lane(dense.carrier(), window.cursor) != Some(4)
        || shape.lane(dense.carrier(), window.stop) != Some(9)
        || shape.lane(dense.carrier(), window.block_end) != Some(6)
        || [now, position] != [window.cursor; 2]
        || match_history_keys::key(shape, comparison.current, comparison.at) != Some(key)
        || shape.u64(first.floor) != Some(0)
    {
        return Err(bad);
    }
    let row = match_history_keys::derive(shape, dag, blocks, seed, parser, probe, key)?;
    let active = branches(shape, parser)
        .find_map(|(site, test)| {
            (binary(shape, test, Op::U64Lt, site) == Some([now, window.stop])
                && shape.true_edge_precedes(site, probe)
                && shape.true_edge_precedes(site, comparison.at))
            .then_some(site)
        })
        .ok_or(bad)?;
    let mut actions = BTreeMap::new();
    record(
        &mut actions,
        probe,
        ActionProof::Read {
            row: row.row.row,
            result: version(old, probe),
            selector,
            length_guard: None,
        },
    )?;
    let mut reads = Reads {
        shape,
        input: blocks.input,
        actions: &mut actions,
    };
    let idle_precheck = certify_pairs(
        dense,
        limit,
        first.floor,
        input,
        [now, prior],
        active,
        &mut reads,
    )?;
    let words = extension_words(
        shape,
        limit.word_walk,
        word,
        remainder.initialize(),
        &mut reads,
    )?;
    let bytes = extension_bytes(shape, limit.remainder_after_word, remainder, &mut reads)?;
    let direct_bytes = extension_bytes(shape, limit.byte_walk, direct, &mut reads)?;
    if words.seed != input || bytes.seed != words.carried || direct_bytes.seed != input {
        return Err(bad);
    }
    // The dense probe is clipped to the proved maximum and starts its word and byte walks
    // at eight and four. The clipped word remainder may have any length < 8.
    let mut scopes = [
        (limit.word_walk, word, (limit.maximum - 8) / 8),
        (limit.remainder_after_word, remainder, 7),
        (limit.byte_walk, direct, limit.maximum - 4),
    ]
    .map(|(id, child, visits)| {
        local_scope(
            dag,
            id,
            child.header(),
            child.latch(),
            child.parent(),
            visits,
        )
    })
    .to_vec();
    let result = finish::Continuation {
        shape,
        blocks,
        window,
        dense,
        keys: &row,
        deferred: dormant,
    }
    .prove(dag, [active, idle_precheck], &mut scopes, &mut actions)?;
    let backing = super::backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        parser,
        activation: initialize,
        incoming: complete.returned,
        current_tokens: window.current_tokens,
        current_position: now,
        prior_position: prior,
        distance: first.distance,
        current_word: comparison.current,
        active,
        idle_precheck,
        history: row,
        result,
        scopes,
        actions,
        backing,
    })
}

pub(super) fn certify_pairs(
    dense: &Tail,
    limit: &ProbeLimit,
    floor: Value,
    input: Value,
    [position, prior]: [Value; 2],
    active: Site,
    reads: &mut Reads<'_, '_, '_>,
) -> Result<Site, Missing> {
    let shape = reads.shape;
    let comparison = &limit.comparison;
    let at = comparison.at;
    let wide = comparison.wide;
    let bad = (at, READ);
    let parser = shape.scope(at).ok_or(bad)?;
    let (wide_guard, [word, narrow]) = shape
        .values_selected_by(comparison.current, wide, at)
        .ok_or(bad)?;
    let [mode, predicate] = binary(shape, wide, Op::BoolOr, wide_guard).ok_or(bad)?;
    let [left, eight] = binary(shape, predicate, Op::U64Ge, wide_guard).ok_or(bad)?;
    if shape.lane(dense.carrier(), mode) != Some(10)
        || left != limit.available
        || shape.u64(eight) != Some(8)
        || !shape.true_edge_precedes(active, wide_guard)
    {
        return Err(bad);
    }
    let narrow_value = shape.packed_source(narrow.0, narrow.1);
    let (readable, prefix) = branches(shape, parser)
        .find_map(|(site, test)| {
            let [same, predicate] = binary(shape, test, Op::BoolOr, site)?;
            let [three, remaining] = binary(shape, predicate, Op::U64Lt, site)?;
            let [length, begin] = binary(shape, remaining, Op::U64WrappingSub, site)?;
            let (guard, [prefix, empty]) =
                shape.values_selected_by(narrow_value, test, narrow.1)?;
            (same == mode
                && shape.lane(dense.carrier(), length) == Some(7)
                && begin == position
                && shape.u64(three) == Some(3)
                && shape.u64(empty.0) == Some(0)
                && shape.branch_edge_precedes(wide_guard, false, guard))
            .then_some((guard, prefix))
        })
        .ok_or(bad)?;
    reads.prefix(word.0, word.1, input, position, wide_guard, 8)?;
    reads.prefix(prefix.0, prefix.1, input, position, readable, 4)?;
    prior_prefix(limit, 8, [input, prior], active, reads)?;
    idle_floor(shape, parser, floor, limit.in_window, 0, reads.actions)
}

pub(super) fn prior_prefix(
    limit: &ProbeLimit,
    long_width: u64,
    [input, prior]: [Value; 2],
    active: Site,
    reads: &mut Reads<'_, '_, '_>,
) -> Result<(), Missing> {
    let shape = reads.shape;
    let comparison = &limit.comparison;
    let at = comparison.at;
    let full = comparison.full;
    let wide = comparison.wide;
    let bad = (at, READ);
    let (prior_guard, [word, prefix]) = shape
        .values_selected_by(comparison.previous, full, at)
        .ok_or(bad)?;
    if ![active, limit.ready, limit.in_window]
        .into_iter()
        .all(|guard| shape.true_edge_precedes(guard, prior_guard))
    {
        return Err(bad);
    }
    let [width, seven] = binary(shape, full, Op::U64Ge, prior_guard).ok_or(bad)?;
    let (_, [long, short]) = shape
        .values_selected_by(width, wide, prior_guard)
        .ok_or(bad)?;
    if [long.0, short.0, seven].map(|value| shape.u64(value)) != [Some(long_width), Some(4), Some(7)] {
        return Err(bad);
    }
    reads.prefix(word.0, word.1, input, prior, prior_guard, 8)?;
    // The other arm uses the same ready and distance checks. Its own
    // certificate records the chosen edge of the width test.
    reads.prefix_on(prefix.0, prefix.1, input, prior, (prior_guard, false), 4)
}

pub(super) fn idle_floor(
    shape: &Shape<'_, '_>,
    parser: u32,
    floor: Value,
    in_window: Site,
    upper: u64,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<Site, Missing> {
    let idle = branches(shape, parser)
        .find_map(|(site, test)| {
            let [best, threshold] = binary(shape, test, Op::U64Ge, site)?;
            (best == floor
                && shape.u64(threshold).is_some_and(|threshold| threshold > upper)
                && shape.true_edge_precedes(in_window, site))
            .then_some(site)
        })
        .ok_or((in_window, READ))?;
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration() == Some(parser)
            && shape.true_edge_precedes(idle, site)
            && operation::<2>(shape, site, Primitive::MatrixScalarAccess).is_some()
        {
            record(actions, site, ActionProof::Inactive { guard: idle })?;
        }
    }
    Ok(idle)
}
