//! Prove ordinary and one-byte-deferred matching in the two dense windows.

use super::super::match_blocks::{DenseWindow, Geometry, ProbeLimit, ProducerArm, project};
use super::{
    ActionProof, Backing, Missing, Op, Primitive, Region, RowFact, RowVersion, Shape, Site, Tail,
    Value, VisitDomain, WorkDag, WriterScope, backing_requests, binary, cover_actions,
    header_runs::branches,
    local_scope,
    match_dense_continuation::{certify_pairs, idle_floor, prior_prefix},
    match_history_keys, match_history_seed,
    match_refill::{self, HistoryRows},
    match_sampled_bounds::{Reads, extension_bytes, extension_words},
    match_sampled_complete::{Flow, plus_one_base},
    match_wide_resources, operands_for, record, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::Op as WorkOp;
use crate::native_artifact::compact_runtime::RelativeFields;
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "match_dense_interior_finish.rs"]
mod finish;

#[path = "match_direct_window.rs"]
pub(in super::super) mod direct;

const ENTRY: &str = "interior dense parsing needs the current clipped block and refilled history";
const JOIN: &str = "clipped dense parsing must start with the chosen parser's current output";
const PROBE: &str = "deferred probe must use the next byte and the just-indexed history";
const PREFIX: &str =
    "deferred comparison needs the seven-byte suffix and its earlier eight-byte window";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    pub(in super::super) fields: RelativeFields,
    pub(in super::super) minimum: u64,
    pub(in super::super) maximum: u64,
    activation: Site,
    incoming: RowFact,
    #[serde(skip_serializing_if = "Option::is_none")]
    predecessors: Option<[RowVersion; 2]>,
    active: Site,
    ordinary: ProbeProof,
    deferred: ProbeProof,
    choice: Choice,
    indexed: RowVersion,
    index_write: Site,
    result: finish::Closed,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

impl Certificate {
    pub(in super::super) fn direct_result(&self) -> Option<RowVersion> {
        (self.predecessors.is_none() && self.result.recipe.is_none()).then_some(self.result.result)
    }

    pub(super) fn clipped_return(&self) -> Option<RowVersion> {
        self.predecessors.map(|_| self.result.result)
    }
}

#[derive(Serialize)]
struct ProbeProof {
    position: Value,
    candidate: Value,
    distance: Value,
    word: Value,
    precheck: Site,
    history: match_history_keys::Certificate,
}

#[derive(Serialize)]
struct Choice {
    current: Value,
    deferred: Value,
    length: usize,
    probe: Site,
    choose: Site,
    #[serde(skip_serializing_if = "Option::is_none")]
    room_for_next: Option<Value>,
}

enum Entry {
    Refilled(RowFact),
    Joined([RowVersion; 2]),
}

impl Entry {
    fn clipped(&self) -> bool {
        matches!(self, Self::Joined(_))
    }
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &match_history_seed::Certificate,
    refill: &match_refill::Certificate,
) -> Result<Certificate, Missing> {
    let mut interiors = blocks.dense.values().filter_map(|proof| {
        let window = proof.as_ref().ok()?;
        let body = tail(shape, window.parser)?;
        let seed = shape.pack(body.seed(), body.initialize())?;
        (shape.boolean(*seed.get(10)?) == Some(true)).then_some((window, body))
    });
    let bad = (blocks.header, ENTRY);
    let (window, body) = interiors.next().ok_or(bad)?;
    if interiors.next().is_some() {
        return Err(bad);
    }
    prove(
        shape,
        dag,
        blocks,
        seed,
        window,
        body,
        Entry::Refilled(refill.joined),
    )
}

pub(in super::super) fn derive_clipped(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &match_history_seed::Certificate,
    wide: &match_wide_resources::Certificate,
    interior: &Certificate,
) -> Result<Certificate, Missing> {
    let bad = (blocks.header, JOIN);
    if interior.predecessors.is_some() {
        return Err(bad);
    }
    let returned = [wide.returned(), interior.result.result];
    let mut clipped = blocks.dense.values().filter_map(|proof| {
        let window = proof.as_ref().ok()?;
        let body = tail(shape, window.parser)?;
        let initialize = body.initialize();
        let &[_, history, tokens, covered, position, _, _, _, _, _, mode] =
            shape.pack(body.seed(), initialize)?
        else {
            return None;
        };
        if shape.boolean(mode) != Some(false) {
            return None;
        }
        let (frame, 0) = project(shape, history)? else {
            return None;
        };
        if [tokens, covered, position]
            .into_iter()
            .enumerate()
            .any(|(index, value)| project(shape, value) != Some((frame, index + 1)))
        {
            return None;
        }
        let [chosen_wide, chosen_interior] = joined_result(shape, blocks, frame, initialize)?;
        for (expected, (value, at)) in returned.into_iter().zip([chosen_wide, chosen_interior]) {
            if value != expected.value || !shape.definition_precedes(expected.at, at) {
                return None;
            }
        }
        Some((window, body))
    });
    let (window, body) = clipped.next().ok_or(bad)?;
    if clipped.next().is_some() {
        return Err(bad);
    }
    prove(
        shape,
        dag,
        blocks,
        seed,
        window,
        body,
        Entry::Joined(returned),
    )
}

fn joined_result(
    shape: &Shape<'_, '_>,
    blocks: &Geometry,
    frame: Value,
    initialize: Site,
) -> Option<[(Value, Site); 2]> {
    branches(shape, blocks.iteration).find_map(|(at, test)| {
        let [length, cutoff] = binary(shape, test, Op::U64Gt, at)?;
        let (_, rows) = shape.values_selected_by(frame, test, initialize)?;
        (length == blocks.length && shape.u64(cutoff).is_some()).then_some(rows)
    })
}

fn prove<'p>(
    shape: &Shape<'_, 'p>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &match_history_seed::Certificate,
    window: &DenseWindow,
    body: &'p Tail,
    entry: Entry,
) -> Result<Certificate, Missing> {
    let init = body.initialize();
    let clipped = entry.clipped();
    let bad = (init, if clipped { JOIN } else { ENTRY });
    let owner = tail(shape, blocks.iteration).ok_or(bad)?;
    let &[
        source,
        history,
        tokens,
        covered,
        cursor,
        begin,
        end,
        length,
        width,
        _,
        _,
    ] = shape.pack(body.seed(), init).ok_or(bad)?
    else {
        return Err(bad);
    };
    let (policy, _, _) = seed.hash_policy();
    if body.parent() != Some(blocks.iteration)
        || [begin, end, length] != [blocks.begin, blocks.end, blocks.length]
        || !shape.same_row(owner.carrier(), 10, width, init)
        || !shape.invariant_lane(owner, 10)
        || shape
            .pack(owner.seed(), owner.initialize())
            .and_then(|seed| seed.get(10))
            != Some(&policy.value)
        || !shape.current_precedes(&[policy.at], owner.initialize(), shape.scope(policy.at))
        || !shape.same_row(owner.carrier(), 0, source, init)
        || ![0, 5, 6, 7, 8, 9, 10]
            .into_iter()
            .all(|lane| shape.invariant_lane(body, lane))
        || seed.caller != blocks.iteration
    {
        return Err(bad);
    }
    if let Entry::Refilled(incoming) = entry {
        if cursor != blocks.begin
            || shape.u64(covered) != Some(0)
            || history != incoming.row.value
            || !shape.definition_precedes(incoming.row.at, init)
            || !shape.same_row(owner.carrier(), blocks.reset.next_lane as u32, tokens, init)
        {
            return Err(bad);
        }
    }
    let &[input, _, _, _, _, _, _, length, width, stop, mode] =
        shape.pack(body.next(), body.latch()).ok_or(bad)?
    else {
        return Err(bad);
    };
    if stop != window.stop
        || shape.lane(body.carrier(), window.cursor) != Some(4)
        || shape.lane(body.carrier(), window.block_end) != Some(6)
    {
        return Err(bad);
    }
    let [first] = window.first_match.as_slice() else {
        return Err(bad);
    };
    let [second] = window.deferred_match.as_slice() else {
        return Err(bad);
    };
    let first = Probe::inspect(shape, first, input)?;
    let second = Probe::inspect(shape, second, input)?;
    let active = branches(shape, window.parser)
        .find_map(|(site, test)| {
            (binary(shape, test, Op::U64Lt, site) == Some([window.cursor, stop])
                && shape.true_edge_precedes(site, first.read)
                && shape.true_edge_precedes(site, second.read))
            .then_some(site)
        })
        .ok_or(bad)?;
    if first.position != window.cursor || shape.u64(first.arm.floor) != Some(0) {
        return Err(bad);
    }
    let room = clipped.then_some(mode);
    let choice = verify_deferred_choice(shape, window, &second, room)?;
    let mut actions = BTreeMap::new();
    let mut scopes = Vec::new();
    let first_keys = first.history(shape, dag, blocks, seed, None, &mut actions)?;
    let first_idle = certify_pairs(
        body,
        first.limit,
        first.arm.floor,
        input,
        [first.position, first.candidate],
        active,
        &mut Reads {
            shape,
            input: blocks.input,
            actions: &mut actions,
        },
    )?;
    first.extensions(
        shape,
        dag,
        blocks.input,
        8,
        clipped,
        &mut scopes,
        &mut actions,
    )?;
    let rows = HistoryRows::derive(dag, blocks.input, first_keys.row.row).ok_or(bad)?;
    let flow = Flow::new(shape, window.parser, window.write, &first_keys, rows);
    let update = record_update(
        shape,
        &flow,
        &first_keys,
        &second,
        [mode, length, first.position, first.key],
        &mut actions,
    )?;
    let second_keys = second.history(
        shape,
        dag,
        blocks,
        seed,
        Some(update.row.value),
        &mut actions,
    )?;
    let second_idle = second.prefix(
        shape,
        blocks.input,
        [mode, first.limit.comparison.current],
        choice.probe,
        &mut actions,
    )?;
    second.extensions(
        shape,
        dag,
        blocks.input,
        7,
        clipped,
        &mut scopes,
        &mut actions,
    )?;

    let result = finish::InteriorResult {
        shape,
        encoding: finish::Encoding::Packed(blocks),
        window,
        body,
        choice: &choice,
        flow: &flow,
        rows,
        indexed: update.row,
        history: first_keys.row.row.row,
        word: first.limit.comparison.current,
    }
    .prove(dag, active, [input, length, width], &mut actions)?;
    let slow = tail(shape, result.reindex.slow).ok_or(bad)?;
    scopes.push(local_scope(
        dag,
        result.reindex.slow,
        slow.header(),
        slow.latch(),
        slow.parent(),
        2,
    ));
    // Both joined producers finish at or beyond their common reserved cut.
    // The continuation can only visit bytes in the common reserved suffix.
    let maximum = blocks.token_budget.as_ref().ok_or(bad)?.maximum_match;
    if window.bounds().ok_or(bad)?.0 != maximum {
        return Err(bad);
    }
    let active_visits = if clipped {
        let reserve = dag.constant(maximum);
        dag.binary(WorkOp::Minimum, blocks.block_bytes, reserve)
    } else {
        dag.with_constant(WorkOp::SaturatingSubtract, blocks.block_bytes, maximum)
    }
    .ok_or(bad)?;
    scopes.push(WriterScope {
        source: window.parser,
        header: body.header(),
        latch: body.latch(),
        parent: body.parent(),
        active: active_visits,
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    });
    let mut inactive = result.reindex.inactive.clone();
    inactive.extend([first_idle, second_idle]);
    cover_actions(
        shape,
        &scopes,
        &inactive,
        Some(Region::loops(&[window.parser])),
        &mut actions,
    )?;
    let backing = backing_requests(shape, &[], &actions)?;
    let (incoming, predecessors) = match entry {
        Entry::Refilled(row) => (row, None),
        Entry::Joined(results) => (rows.row(history, init), Some(results)),
    };
    Ok(Certificate {
        fields: window.fields,
        minimum: window.minimum().ok_or(bad)?,
        maximum,
        activation: init,
        incoming,
        predecessors,
        active,
        ordinary: first.finish(first_keys, first_idle),
        deferred: second.finish(second_keys, second_idle),
        choice,
        indexed: update.row,
        index_write: update.site,
        result,
        scopes,
        actions,
        backing,
    })
}

struct Probe<'a> {
    arm: &'a ProducerArm,
    limit: &'a ProbeLimit,
    input: Value,
    position: Value,
    candidate: Value,
    key: Value,
    read: Site,
    row: Value,
    entry: Value,
    selector: Value,
}

impl<'a> Probe<'a> {
    fn inspect(shape: &Shape<'_, '_>, arm: &'a ProducerArm, input: Value) -> Result<Self, Missing> {
        let bad = (arm.probe_length.at, PROBE);
        let limit = arm.limit.as_ref().ok_or(bad)?;
        let word = tail(shape, limit.word_walk).ok_or(bad)?;
        let &[loan, position, candidate, _, _] =
            shape.pack(word.seed(), word.initialize()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let at = limit.comparison.at;
        let [packed, entry] = binary(shape, arm.distance, Op::U64WrappingSub, at).ok_or(bad)?;
        let (key, coordinate) = match_history_keys::packed(shape, packed, at).ok_or(bad)?;
        let (read, [row, selector]) =
            operands_for(shape, entry, Primitive::MatrixScalarAccess, at).ok_or(bad)?;
        if loan != input
            || coordinate != position
            || match_history_keys::key(shape, limit.comparison.current, at) != Some(key)
        {
            return Err(bad);
        }
        Ok(Self {
            arm,
            limit,
            input,
            position,
            candidate,
            key,
            read,
            row,
            entry,
            selector,
        })
    }

    fn history(
        &self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        blocks: &Geometry,
        seed: &match_history_seed::Certificate,
        latest: Option<Value>,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<match_history_keys::Certificate, Missing> {
        let keys = match_history_keys::policy_lookup(
            shape,
            dag,
            blocks,
            seed,
            match_history_keys::Probe {
                parser: shape.scope(self.read).ok_or((self.read, PROBE))?,
                read: self.read,
                key: self.key,
                latest,
            },
        )?;
        record(
            actions,
            self.read,
            ActionProof::Read {
                row: keys.row.row,
                result: version(self.entry, self.read),
                selector: self.selector,
                length_guard: None,
            },
        )?;
        Ok(keys)
    }

    fn extensions(
        &self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        input: RowFact,
        width: u64,
        clipped: bool,
        scopes: &mut Vec<WriterScope>,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<(), Missing> {
        let limit = self.limit;
        let bad = (limit.comparison.at, PROBE);
        let word = tail(shape, limit.word_walk).ok_or(bad)?;
        let byte = tail(shape, limit.remainder_after_word).ok_or(bad)?;
        let direct = tail(shape, limit.byte_walk).ok_or(bad)?;
        let mut reads = Reads {
            shape,
            input,
            actions,
        };
        let words = extension_words(shape, limit.word_walk, word, byte.initialize(), &mut reads)?;
        let bytes = extension_bytes(shape, limit.remainder_after_word, byte, &mut reads)?;
        let partial = extension_bytes(shape, limit.byte_walk, direct, &mut reads)?;
        if words.seed != self.input || bytes.seed != words.carried || partial.seed != self.input {
            return Err(bad);
        }
        let remaining = limit.maximum.checked_sub(width).ok_or(bad)?;
        for (scope, body, visits) in [
            (limit.word_walk, word, remaining / 8),
            (
                limit.remainder_after_word,
                byte,
                if clipped { 7 } else { remaining % 8 },
            ),
            (limit.byte_walk, direct, limit.maximum - 4),
        ] {
            scopes.push(local_scope(
                dag,
                scope,
                body.header(),
                body.latch(),
                body.parent(),
                visits,
            ));
        }
        Ok(())
    }

    fn prefix(
        &self,
        shape: &Shape<'_, '_>,
        input: RowFact,
        [mode, preceding_word]: [Value; 2],
        probe: Site,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Site, Missing> {
        let comparison = &self.limit.comparison;
        let at = comparison.at;
        let bad = (at, PREFIX);
        let (wide, [reused, partial]) = shape
            .values_selected_by(comparison.current, comparison.wide, at)
            .ok_or(bad)?;
        let [interior, enough] = binary(shape, comparison.wide, Op::BoolOr, wide).ok_or(bad)?;
        let [available, seven] = binary(shape, enough, Op::U64Ge, wide).ok_or(bad)?;
        let [word, eight] = binary(shape, reused.0, Op::U64ShrWrap, reused.1).ok_or(bad)?;
        if [interior, available, word] != [mode, self.limit.available, preceding_word]
            || [seven, eight].map(|value| shape.u64(value)) != [Some(7), Some(8)]
            || !shape.true_edge_precedes(probe, wide)
        {
            return Err(bad);
        }
        let mut reads = Reads {
            shape,
            input,
            actions,
        };
        reads.prefix_on(
            partial.0,
            partial.1,
            self.input,
            self.position,
            (wide, false),
            4,
        )?;
        // The deferred cursor is P+1. Its seven-byte suffix comes from
        // the ordinary word at P. The reuse test E-(P+1) >= 7 implies
        // the ordinary wide test E-P >= 8 on a clipped visit. A positive,
        // non-borrowing distance gives C <= P, so C+8 <= (P+1)+7.
        prior_prefix(
            self.limit,
            7,
            [self.input, self.candidate],
            probe,
            &mut reads,
        )?;
        idle_floor(
            shape,
            shape.scope(at).ok_or(bad)?,
            self.arm.floor,
            self.limit.in_window,
            4,
            actions,
        )
    }

    fn finish(&self, history: match_history_keys::Certificate, precheck: Site) -> ProbeProof {
        ProbeProof {
            position: self.position,
            candidate: self.candidate,
            distance: self.arm.distance,
            word: self.limit.comparison.current,
            precheck,
            history,
        }
    }
}

fn verify_deferred_choice(
    shape: &Shape<'_, '_>,
    window: &DenseWindow,
    second: &Probe<'_>,
    mode: Option<Value>,
) -> Result<Choice, Missing> {
    let at = window.write;
    let bad = (at, PROBE);
    let (choose, test, _) = shape.boolean_selection(window.start, at).ok_or(bad)?;
    let (_, [after, (current_start, _)]) = shape
        .values_selected_by(window.start, test, at)
        .ok_or(bad)?;
    let [next_length, current_length] = binary(shape, test, Op::U64Gt, choose).ok_or(bad)?;
    let (deferred, length) = project(shape, next_length).ok_or(bad)?;
    let (current, current_field) = project(shape, current_length).ok_or(bad)?;
    let next_byte = |value, at| {
        binary(shape, value, Op::U64Add, at)
            .is_some_and(|[cursor, one]| cursor == window.cursor && shape.u64(one) == Some(1))
    };
    if current_start != window.cursor
        || current_field != length
        || !next_byte(after.0, after.1)
        || !next_byte(second.position, second.read)
        || project(shape, second.arm.floor) != Some((current, length))
    {
        return Err(bad);
    }
    let (probe, room_for_next) = branches(shape, window.parser)
        .find_map(|(at, condition)| {
            let (probe, [_, absent]) = shape.values_selected_by(deferred, condition, choose)?;
            let equal_four = |value| {
                let [measured, four] = binary(shape, value, Op::U64Eq, at)?;
                (project(shape, measured) == Some((current, length)) && shape.u64(four) == Some(4))
                    .then_some(())
            };
            let room_for_next = if let Some(mode) = mode {
                let room = |predicate| {
                    let [interior, test] = binary(shape, predicate, Op::BoolOr, at)?;
                    let [available, measured] = binary(shape, test, Op::U64Gt, at)?;
                    (interior == mode
                        && project(shape, measured) == Some((current, length))
                        && binary(shape, available, Op::U64Sub, at)?
                            == [window.block_end, window.cursor])
                    .then_some(predicate)
                };
                Some(match_history_keys::conjunct(
                    shape, condition, at, &room, 0,
                )?)
            } else {
                None
            };
            let empty = shape.pack(absent.0, absent.1)?;
            (shape.u64(*empty.get(length)?) == Some(0)
                && shape.true_edge_precedes(probe, second.read)
                && shape.true_edge_precedes(probe, second.arm.probe_length.at)
                && match_history_keys::conjunct(shape, condition, at, &equal_four, 0).is_some())
            .then_some((probe, room_for_next))
        })
        .ok_or(bad)?;
    Ok(Choice {
        current,
        deferred,
        length,
        probe,
        choose,
        room_for_next,
    })
}

struct Update {
    row: RowVersion,
    site: Site,
}

fn record_update(
    shape: &Shape<'_, '_>,
    flow: &Flow<'_, '_>,
    initial: &match_history_keys::Certificate,
    second: &Probe<'_>,
    [mode, length, cursor, key]: [Value; 4],
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<Update, Missing> {
    let bad = (second.read, PROBE);
    let current = initial.row.row.row;
    let parser = shape.scope(second.read).ok_or(bad)?;
    let (guard, [updated, old]) = branches(shape, parser)
        .find_map(|(at, test)| {
            let [interior, readable] = binary(shape, test, Op::BoolOr, at)?;
            let [three, available] = binary(shape, readable, Op::U64Lt, at)?;
            (interior == mode
                && shape.u64(three) == Some(3)
                && binary(shape, available, Op::U64WrappingSub, at) == Some([length, cursor]))
            .then_some(shape.values_selected_by(second.row, test, second.read)?)
        })
        .ok_or(bad)?;
    let site = shape.site(updated.0).ok_or(bad)?;
    let effect = flow.write(updated.0, actions)?;
    if effect.old != current.value
        || old.0 != current.value
        || effect.key != key
        || effect.position != cursor
        || !shape.true_edge_precedes(guard, site)
        || plus_one_base(shape, effect.selector, site)
            != plus_one_base(shape, initial.selector, current.at)
    {
        return Err(bad);
    }
    Ok(Update {
        row: version(second.row, second.read),
        site,
    })
}
