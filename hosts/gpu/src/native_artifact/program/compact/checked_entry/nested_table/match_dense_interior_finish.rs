//! Preserve the ordered token and exact history across either accepted probe.

use super::super::super::{
    latest_write::Place,
    match_blocks::{DenseWindow, Geometry, project},
    repeat_scan::offset,
};
use super::super::{
    ActionProof, Missing, Op, Primitive, RowFact, RowVersion, Shape, Site, Tail, Value, WorkDag,
    binary,
    header_runs::branches,
    match_refill::{self, HistoryRows, Window},
    match_sampled_complete::{
        Flow, PlaceAt, Recipe, bounded_append, fast_interval, recipe_row, used,
    },
    one_operation, operation, version,
};
use super::Choice;
use serde::Serialize;
use std::collections::BTreeMap;

const CARRY: &str = "interior dense parser must carry the ordered token and current history";
const REINDEX: &str = "interior reindex must retain one or two positions from the accepted match";

#[derive(Serialize)]
pub(super) struct Closed {
    pub(super) result: RowVersion,
    current: RowFact,
    appended: RowFact,
    position: Value,
    coverage: RowVersion,
    end: RowVersion,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) recipe: Option<Recipe>,
    pub(super) reindex: Reindex,
}

#[derive(Serialize)]
pub(super) struct Reindex {
    history: RowFact,
    selected: Site,
    short_write: Site,
    interval: [Value; 2],
    fast: Site,
    fast_writes: [Site; 2],
    pub(super) slow: u32,
    slow_write: Site,
    slow_returned: RowFact,
    pub(super) inactive: Vec<Site>,
}

#[derive(Clone, Copy)]
pub(super) enum Encoding<'a> {
    Packed(&'a Geometry),
    Relative(super::super::Expr),
}

pub(super) struct InteriorResult<'a, 'p> {
    pub(super) shape: &'a Shape<'a, 'p>,
    pub(super) encoding: Encoding<'a>,
    pub(super) window: &'a DenseWindow,
    pub(super) body: &'p Tail,
    pub(super) choice: &'a Choice,
    pub(super) flow: &'a Flow<'a, 'p>,
    pub(super) rows: HistoryRows,
    pub(super) indexed: RowVersion,
    pub(super) history: RowVersion,
    pub(super) word: Value,
}

impl InteriorResult<'_, '_> {
    pub(super) fn prove(
        &self,
        dag: &mut WorkDag,
        active: Site,
        [input, length, width]: [Value; 3],
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Closed, Missing> {
        let Self {
            shape,
            encoding,
            window,
            body,
            choice,
            flow,
            indexed,
            history,
            ..
        } = *self;
        let latch = body.latch();
        let bad = (latch, CARRY);
        let &[_, row, tokens, coverage, position, ..] =
            shape.pack(body.next(), latch).ok_or(bad)?
        else {
            return Err(bad);
        };
        let (frame, 0) = project(shape, row).ok_or(bad)? else {
            return Err(bad);
        };
        if [tokens, coverage, position]
            .into_iter()
            .enumerate()
            .any(|(index, value)| project(shape, value) != Some((frame, index + 1)))
            || shape.packed_source(body.returned(), body.finish()) != frame
        {
            return Err(bad);
        }
        let more = flow
            .choice(used(frame, latch), |guard, _| guard == active)
            .ok_or(bad)?;
        let found = flow
            .choice(more.taken, |guard, test| {
                binary(shape, test, Op::U64Ne, guard).is_some_and(|[measured, zero]| {
                    project(shape, measured) == Some((choice.current, choice.length))
                        && shape.u64(zero) == Some(0)
                })
            })
            .ok_or(bad)?;
        let &[accepted_history, appended, covered, end] = flow.frame(found.taken).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[updated, retained, prior_coverage, next] = flow.frame(found.inactive).ok_or(bad)?
        else {
            return Err(bad);
        };
        let at = window.write;
        let ([old, word], new) = operation(shape, at, Primitive::SequenceAppend).ok_or(bad)?;
        let [before, one] = binary(shape, next, Op::U64Add, found.inactive.at).ok_or(bad)?;
        if [updated, retained, appended, before] != [indexed.value, old, new, window.cursor]
            || shape.u64(one) != Some(1)
            || !shape.same_row(body.carrier(), 2, old, at)
            || !shape.same_row(body.carrier(), 3, prior_coverage, found.inactive.at)
            || !shape.true_edge_precedes(found.guard, at)
            || flow.frame(more.inactive)
                != Some(&[history.value, old, prior_coverage, window.cursor])
        {
            return Err(bad);
        }
        let (count, recipe) = match encoding {
            Encoding::Packed(blocks) => {
                let budget = blocks.token_budget.as_ref().ok_or((at, CARRY))?;
                let packing = budget.packing.get(&window.parser)
                    .filter(|pack| pack.site == at).ok_or((at, CARRY))?;
                (budget.per_block_tokens, Some(recipe_row(shape, dag, window.parser, packing, actions)?))
            }
            Encoding::Relative(count) => (count, None),
        };
        // Both starts are at or after the previous token's end. The
        // current probe starts at P; deferring makes that P+1. Each
        // actual append covers at least four previously uncovered bytes.
        let (current, appended, _) =
            bounded_append(dag, at, count, [old, new, word], actions)?;
        let reindex = self.reindex(
            used(accepted_history, found.taken.at),
            [input, length, width, end],
            actions,
        )?;
        Ok(Closed {
            result: window.result,
            current,
            appended,
            position: window.start,
            coverage: version(covered, found.taken.at),
            end: version(end, found.taken.at),
            recipe,
            reindex,
        })
    }

    fn reindex(
        &self,
        result: PlaceAt,
        [input, length, width, end]: [Value; 4],
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Reindex, Missing> {
        let Self {
            shape,
            window,
            flow,
            indexed,
            rows,
            word,
            ..
        } = *self;
        let bad = (result.at, REINDEX);
        let long = flow
            .choice(result, |at, test| {
                binary(shape, test, Op::BoolOr, at).is_some()
            })
            .ok_or(bad)?;
        let short = flow.choice(long.inactive, |_, _| true).ok_or(bad)?;
        let short_write = shape.site(short.taken.value).ok_or(bad)?;
        let effect = flow.write(short.taken.value, actions)?;
        let [source, shift] = binary(shape, effect.key, Op::U64ShrWrap, short_write).ok_or(bad)?;
        if short.inactive.value != indexed.value
            || effect.old != indexed.value
            || offset(shape, effect.position, window.cursor, short_write) != Some(1)
            || source != word
            || shape.u64(shift) != Some(8)
            || !shape.true_edge_precedes(short.guard, short_write)
        {
            return Err((short_write, REINDEX));
        }
        let (fast, from, count) = branches(shape, window.parser)
            .find_map(|(at, test)| {
                let (from, count) = fast_interval(shape, test, at, end, length, |size| {
                    retained_count(shape, window.parser, size, at)
                })?;
                let selected = flow.choice(long.taken, |guard, _| guard == at)?;
                (selected.guard == at).then_some((selected, from, count))
            })
            .ok_or(bad)?;
        let slow = flow
            .resolve
            .resolve(Place::value(fast.inactive.value, fast.inactive.at));
        let &(slow_id, linear) = flow.resolve.tails.get(&slow.value.get()).ok_or(bad)?;
        let init = linear.initialize();
        if shape.pack(linear.seed(), init)
            != Some(&[indexed.value, input, from, end, length, width])
            || linear.parent() != Some(window.parser)
            || !slow.fields.is_empty()
            || !shape.definition_precedes(linear.exit(), slow.at)
            || !shape.branch_edge_precedes(fast.guard, false, init)
        {
            return Err((init, REINDEX));
        }
        let slow_write =
            one_operation(shape, slow_id, Primitive::MatrixIndexedReplace).ok_or(bad)?;
        let ([_, _, selector], _) =
            operation(shape, slow_write, Primitive::MatrixIndexedReplace).ok_or(bad)?;
        if !flow.recognizes(slow_write, selector) {
            return Err((slow_write, REINDEX));
        }
        let slow_returned = match_refill::finish_keys(shape, slow_id, linear, rows, actions)?;
        let fast_keys = flow.fast_keys(fast, [indexed.value, from, count], actions)?;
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
            history: rows.row(result.value, result.at),
            selected: long.guard,
            short_write,
            interval: [from, end],
            fast: fast.guard,
            fast_writes: fast_keys.writes,
            slow: slow_id,
            slow_write,
            slow_returned,
            inactive: fast_keys.inactive,
        })
    }
}

fn retained_count(shape: &Shape<'_, '_>, parser: u32, value: Value, at: Site) -> bool {
    let valid = |value| matches!(shape.u64(value), Some(1 | 2));
    valid(value)
        || branches(shape, parser).any(|(_, test)| {
            shape
                .values_selected_by(value, test, at)
                .is_some_and(|(_, [yes, no])| valid(yes.0) && valid(no.0))
        })
}
