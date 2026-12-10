//! Carry the current seek result through the token append and both reindex paths.

use super::super::super::{
    latest_write::Place,
    match_blocks::{Geometry, WideWindow, project},
    repeat_scan::offset,
};
use super::super::{
    ActionProof, CompactPortKind, Missing, Op, Primitive, RowExtent, RowFact, RowVersion, Shape,
    Site, Tail, Value, WorkDag, binary,
    header_runs::branches,
    match_history_keys,
    match_refill::{self, HistoryRows, Window},
    match_sampled_complete::{
        Flow, PlaceAt, Recipe, bounded_append, fast_interval, recipe_row, used,
    },
    one_operation, operation, row_fact, version,
};
use super::Seek;
use serde::Serialize;
use std::collections::BTreeMap;

const CARRY: &str = "wide parser must return the token and history from the current seek";
const INDEX: &str = "wide reindex must use the current match end and history";

#[derive(Serialize)]
pub(super) struct Closed {
    pub(super) result: RowVersion,
    current_tokens: RowFact,
    appended_tokens: RowFact,
    returned_history: RowFact,
    returned_tokens: RowFact,
    covered: RowVersion,
    match_end: RowVersion,
    recipe: Recipe,
    pub(super) reindex: Reindex,
}

#[derive(Serialize)]
pub(super) struct Reindex {
    row: RowFact,
    short: Site,
    short_write: Site,
    long: Site,
    fast: Site,
    interval: [Value; 2],
    fast_writes: [Site; 2],
    pub(super) slow: u32,
    slow_write: Site,
    slow_returned: RowFact,
    pub(super) inactive: Vec<Site>,
}

pub(super) struct WideResult<'a, 'p> {
    pub(super) shape: &'a Shape<'a, 'p>,
    pub(super) blocks: &'a Geometry,
    pub(super) window: &'a WideWindow,
    pub(super) parser: &'p Tail,
    pub(super) seek: &'a Seek,
    pub(super) keys: &'a match_history_keys::Certificate,
}

impl WideResult<'_, '_> {
    pub(super) fn prove(
        &self,
        dag: &mut WorkDag,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Closed, Missing> {
        let Self {
            shape,
            blocks,
            window,
            parser,
            seek,
            keys,
        } = *self;
        let bad = (parser.latch(), CARRY);
        let at = window.write;
        let rows = HistoryRows::derive(dag, blocks.input, keys.row.row).ok_or(bad)?;
        let flow = Flow::new(shape, window.parser, at, keys, rows);
        let &[input, history, tokens, covered, position, _, length, _] =
            shape.pack(parser.next(), parser.latch()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let (frame, 0) = project(shape, history).ok_or(bad)? else {
            return Err(bad);
        };
        let seek_frame = seek.result.value;
        if [tokens, covered, position]
            .into_iter()
            .enumerate()
            .any(|(lane, value)| project(shape, value) != Some((frame, lane + 1)))
            || shape.packed_source(parser.returned(), parser.finish()) != frame
        {
            return Err(bad);
        }
        let found = flow
            .choice(used(frame, parser.latch()), |guard, test| {
                binary(shape, test, Op::U64Ne, guard).is_some_and(|[measured, zero]| {
                    project(shape, measured) == Some((seek_frame, 3)) && shape.u64(zero) == Some(0)
                })
            })
            .ok_or(bad)?;
        let &[picked, append, covered, end] = flow.frame(found.taken).ok_or(bad)? else {
            return Err(bad);
        };
        let &[retained, keep, unchanged, next] = flow.frame(found.inactive).ok_or(bad)? else {
            return Err(bad);
        };
        let ([current, word], written) =
            operation(shape, at, Primitive::SequenceAppend).ok_or(bad)?;
        if keep != current
            || append != written
            || window.current_tokens != version(current, at)
            || window.appended_tokens != version(written, at)
            || !shape.same_row(parser.carrier(), 2, current, at)
            || !shape.same_row(parser.carrier(), 3, unchanged, found.inactive.at)
            || project(shape, retained) != Some((seek_frame, 0))
            || project(shape, next) != Some((seek_frame, 1))
            || !shape.definition_precedes(seek.result.at, found.guard)
            || !shape.true_edge_precedes(found.guard, at)
        {
            return Err(bad);
        }
        let budget = blocks.token_budget.as_ref().ok_or((at, CARRY))?;
        let packing = budget
            .packing
            .get(&window.parser)
            .filter(|p| p.site == at)
            .ok_or((at, CARRY))?;
        let (current_tokens, appended_tokens, _) = bounded_append(
            dag,
            at,
            budget.per_block_tokens,
            [current, written, word],
            actions,
        )?;
        let recipe = recipe_row(shape, dag, window.parser, packing, actions)?;
        let reindex = self.reindex(
            &flow,
            rows,
            used(picked, found.taken.at),
            [input, end, length],
            actions,
        )?;
        let returned_at = found.inactive.at;
        let returned_tokens = row_fact(
            keep,
            returned_at,
            CompactPortKind::U64Row,
            RowExtent {
                exact: None,
                minimum: 0,
                upper: budget.per_block_tokens,
                reservation: None,
            },
        );
        Ok(Closed {
            result: window.result,
            current_tokens,
            appended_tokens,
            returned_history: rows.row(retained, returned_at),
            returned_tokens,
            covered: version(covered, found.taken.at),
            match_end: version(end, found.taken.at),
            recipe,
            reindex,
        })
    }

    fn reindex(
        &self,
        flow: &Flow<'_, '_>,
        rows: HistoryRows,
        returned: PlaceAt,
        [input, end, length]: [Value; 3],
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Reindex, Missing> {
        let Self {
            shape,
            window,
            seek,
            keys,
            ..
        } = *self;
        let bad = (returned.at, INDEX);
        let measured = |op, at, test| {
            binary(shape, test, op, at).is_some_and(|[value, limit]| {
                project(shape, value) == Some((seek.result.value, 3)) && shape.u64(limit).is_some()
            })
        };
        let long = flow
            .choice(returned, |at, test| measured(Op::U64Ge, at, test))
            .ok_or(bad)?;
        let short = flow
            .choice(long.inactive, |at, test| measured(Op::U64Le, at, test))
            .ok_or(bad)?;
        let initial = short.inactive.value;
        if project(shape, initial) != Some((seek.result.value, 0)) {
            return Err(bad);
        }
        let short_write = shape.site(short.taken.value).ok_or(bad)?;
        let entry = flow.write(short.taken.value, actions)?;
        let [word, eight] = binary(shape, entry.key, Op::U64ShrWrap, short_write).ok_or(bad)?;
        if entry.old != initial
            || offset(shape, entry.position, window.start, short_write) != Some(1)
            || project(shape, word) != Some((seek.result.value, 2))
            || shape.u64(eight) != Some(8)
            || !shape.true_edge_precedes(short.guard, short_write)
        {
            return Err((short_write, INDEX));
        }
        let (fast, from, count) = branches(shape, window.parser)
            .find_map(|(at, test)| {
                let (from, count) = fast_interval(shape, test, at, end, length, |retain| {
                    shape.u64(retain) == Some(2)
                })?;
                let choice = flow.choice(long.taken, |guard, _| guard == at)?;
                (choice.guard == at).then_some((choice, from, count))
            })
            .ok_or(bad)?;
        let slow = flow
            .resolve
            .resolve(Place::value(fast.inactive.value, fast.inactive.at));
        let &(slow_id, linear) = flow.resolve.tails.get(&slow.value.get()).ok_or(bad)?;
        let init = linear.initialize();
        let &[row, loan, begin, stop, size, width] = shape.pack(linear.seed(), init).ok_or(bad)?
        else {
            return Err(bad);
        };
        if [row, loan, begin, stop, size] != [initial, input, from, end, length]
            || shape.u64(width) != keys.width.map(u64::from)
            || linear.parent() != Some(window.parser)
            || !slow.fields.is_empty()
            || !shape.definition_precedes(linear.exit(), slow.at)
            || !shape.branch_edge_precedes(fast.guard, false, init)
        {
            return Err((init, INDEX));
        }
        let slow_write =
            one_operation(shape, slow_id, Primitive::MatrixIndexedReplace).ok_or(bad)?;
        let ([_, _, selector], _) =
            operation(shape, slow_write, Primitive::MatrixIndexedReplace).ok_or(bad)?;
        if !keys.recognizes(slow_write, selector) {
            return Err((slow_write, INDEX));
        }
        let slow_returned = match_refill::finish_keys(shape, slow_id, linear, rows, actions)?;
        let fast_keys = flow.fast_keys(fast, [initial, from, count], actions)?;
        match_refill::read_window(
            shape,
            window.parser,
            Window {
                row: input,
                base: from,
                slots: 8,
                guard: fast.guard,
                taken: true,
            },
            rows,
            actions,
        )?;
        Ok(Reindex {
            row: rows.row(returned.value, returned.at),
            short: short.guard,
            short_write,
            long: long.guard,
            fast: fast.guard,
            interval: [from, end],
            fast_writes: fast_keys.writes,
            slow: slow_id,
            slow_write,
            slow_returned,
            inactive: fast_keys.inactive,
        })
    }
}
