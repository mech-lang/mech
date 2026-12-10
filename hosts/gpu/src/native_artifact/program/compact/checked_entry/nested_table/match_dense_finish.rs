//! Publish the exact carried token and history after ordinary dense matches.

use super::super::super::{
    latest_write::Place,
    match_blocks::{DenseWindow, Geometry, project},
};
use super::super::{
    ActionProof, Missing, Op, Primitive, Region, RowFact, RowVersion, Shape, Site, Tail, Value,
    VisitDomain, WorkDag, WriterScope, binary, cover_actions,
    header_runs::branches,
    local_scope, match_history_keys,
    match_refill::{self, HistoryRows, Window},
    match_sampled_bounds::InactiveDeferred,
    match_sampled_complete::{
        Flow, Recipe, bounded_append, fast_interval, plus_one_base, recipe_row, used,
    },
    one_operation, operation, record, tail, version,
};
use serde::Serialize;
use std::collections::BTreeMap;

const CARRY: &str = "dense continuation must carry the token and history from the current match";
const REINDEX: &str = "dense continuation must reindex the last two positions of its current match";

#[derive(Serialize)]
pub(super) struct Closed {
    pub(super) result: RowVersion,
    token: RowFact,
    appended: RowFact,
    recipe: Recipe,
    position: Value,
    coverage: RowVersion,
    end: RowVersion,
    indexed: RowVersion,
    reindex: Reindex,
}

#[derive(Serialize)]
struct Reindex {
    history: RowFact,
    interval: [Value; 2],
    selected: Site,
    fast: Site,
    fast_writes: [Site; 2],
    slow: u32,
    slow_write: Site,
    slow_returned: RowFact,
    inactive: Vec<Site>,
}

pub(super) struct Continuation<'a, 'p> {
    pub(super) shape: &'a Shape<'a, 'p>,
    pub(super) blocks: &'a Geometry,
    pub(super) window: &'a DenseWindow,
    pub(super) dense: &'p Tail,
    pub(super) keys: &'a match_history_keys::Certificate,
    pub(super) deferred: &'a InactiveDeferred,
}

struct HistoryCarry {
    initial: Value,
    returned: Value,
    at: Site,
    input: Value,
    length: Value,
    width: Value,
    mode: Value,
    end: Value,
}

impl Continuation<'_, '_> {
    pub(super) fn prove(
        &self,
        dag: &mut WorkDag,
        [active, idle_precheck]: [Site; 2],
        scopes: &mut Vec<WriterScope>,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Closed, Missing> {
        let Self {
            shape,
            blocks,
            window,
            dense,
            keys,
            deferred,
        } = *self;
        let (parser, at, cursor) = (window.parser, window.write, window.cursor);
        let latch = dense.latch();
        let bad = (latch, CARRY);
        let rows = HistoryRows::derive(dag, blocks.input, keys.row.row).ok_or(bad)?;
        let flow = Flow::new(shape, parser, at, keys, rows);
        let &[
            input,
            history,
            tokens,
            covered,
            position,
            _,
            _,
            input_length,
            width,
            _,
            mode,
        ] = shape.pack(dense.next(), latch).ok_or(bad)?
        else {
            return Err(bad);
        };
        let (frame, 0) = project(shape, history).ok_or(bad)? else {
            return Err(bad);
        };
        if [tokens, covered, position]
            .into_iter()
            .enumerate()
            .any(|(index, value)| project(shape, value) != Some((frame, index + 1)))
            || shape.packed_source(dense.returned(), dense.finish()) != frame
        {
            return Err(bad);
        }
        let more = flow
            .choice(used(frame, latch), |guard, _| guard == active)
            .ok_or(bad)?;
        let (choice, length_field) = project(shape, window.length).ok_or(bad)?;
        let (defer, defer_predicate, [_, ordinary_start]) =
            shape.boolean_selection(window.start, at).ok_or(bad)?;
        let [next_length, current_length] =
            binary(shape, defer_predicate, Op::U64Gt, defer).ok_or(bad)?;
        let (next_probe, _) = project(shape, next_length).ok_or(bad)?;
        let (current_probe, _) = project(shape, current_length).ok_or(bad)?;
        let (probe, _, _) = shape.branch(deferred.probe).ok_or(bad)?;
        let (_, [_, empty]) = shape
            .values_selected_by(next_probe, probe, defer)
            .ok_or(bad)?;
        let none = flow.frame(used(empty.0, empty.1)).ok_or(bad)?;
        let (_, [_, ordinary]) = shape
            .values_selected_by(choice, defer_predicate, at)
            .ok_or(bad)?;
        if ordinary_start != cursor
            || ordinary.0 != current_probe
            || project(shape, next_length) != Some((next_probe, length_field))
            || project(shape, current_length) != Some((current_probe, length_field))
            || none.get(length_field).and_then(|&value| shape.u64(value)) != Some(0)
        {
            return Err(bad);
        }
        let accepted = flow
            .choice(more.taken, |guard, test| {
                binary(shape, test, Op::U64Ne, guard).is_some_and(|[value, zero]| {
                    project(shape, value) == Some((current_probe, length_field))
                        && shape.u64(zero) == Some(0)
                })
            })
            .ok_or(bad)?;
        let &[accepted_history, appended, next_covered, end] =
            flow.frame(accepted.taken).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[indexed, no_append, no_match_coverage, next_position] =
            flow.frame(accepted.inactive).ok_or(bad)?
        else {
            return Err(bad);
        };
        let ([current_tokens, word], actual_append) =
            operation(shape, at, Primitive::SequenceAppend).ok_or((at, CARRY))?;
        let current_history = keys.row.row.row;
        let terminal = flow.frame(more.inactive).ok_or(bad)?;
        let [previous_coverage, _] =
            binary(shape, next_covered, Op::U64WrappingAdd, accepted.taken.at).ok_or(bad)?;
        let [last_position, one] = binary(shape, next_position, Op::U64Add, accepted.inactive.at)
            .or_else(|| {
                binary(
                    shape,
                    next_position,
                    Op::U64WrappingAdd,
                    accepted.inactive.at,
                )
            })
            .ok_or(bad)?;
        if [appended, no_append, last_position] != [actual_append, current_tokens, cursor]
            || terminal
                != [
                    current_history.value,
                    current_tokens,
                    previous_coverage,
                    cursor,
                ]
            || no_match_coverage != previous_coverage
            || shape.u64(one) != Some(1)
            || shape.lane(dense.carrier(), previous_coverage) != Some(3)
            || !shape.true_edge_precedes(accepted.guard, at)
        {
            return Err(bad);
        }

        let put = flow
            .choice(used(indexed, accepted.inactive.at), |guard, test| {
                let Some([interior, read]) = binary(shape, test, Op::BoolOr, guard) else {
                    return false;
                };
                let Some([three, remaining]) = binary(shape, read, Op::U64Lt, guard) else {
                    return false;
                };
                interior == mode
                    && shape.u64(three) == Some(3)
                    && binary(shape, remaining, Op::U64WrappingSub, guard)
                        == Some([input_length, cursor])
            })
            .ok_or(bad)?;
        let effect = flow.write(put.taken.value, actions)?;
        let put_at = shape.site(put.taken.value).ok_or(bad)?;
        if effect.old != current_history.value
            || effect.position != cursor
            || put.inactive.value != current_history.value
            || !shape.true_edge_precedes(put.guard, put_at)
            || plus_one_base(shape, effect.selector, put_at)
                != plus_one_base(shape, keys.selector, current_history.at)
            || !shape.definition_precedes(put.guard, accepted.guard)
        {
            return Err((put_at, CARRY));
        }

        let budget = blocks.token_budget.as_ref().ok_or((at, CARRY))?;
        let packing = budget
            .packing
            .get(&parser)
            .filter(|pack| pack.site == at)
            .ok_or((at, CARRY))?;
        let (token, appended, _) = bounded_append(
            dag,
            at,
            budget.per_block_tokens,
            [current_tokens, actual_append, word],
            actions,
        )?;
        let recipe = recipe_row(shape, dag, parser, packing, actions)?;

        let history = HistoryCarry {
            initial: indexed,
            returned: accepted_history,
            at: accepted.taken.at,
            input,
            length: input_length,
            width,
            mode,
            end,
        };
        let reindex = self.reindex(&flow, rows, history, actions)?;
        let linear = tail(shape, reindex.slow).ok_or((reindex.slow_write, REINDEX))?;
        scopes.push(local_scope(
            dag,
            reindex.slow,
            linear.header(),
            linear.latch(),
            linear.parent(),
            2,
        ));
        scopes.push(WriterScope {
            source: parser,
            header: dense.header(),
            latch,
            parent: dense.parent(),
            active: blocks.block_bytes,
            terminal: dag.constant(1),
            domain: VisitDomain::PerActivation,
        });
        dormant(shape, dag, deferred, scopes, actions)?;
        let mut inactive = reindex.inactive.clone();
        inactive.push(idle_precheck);
        inactive.extend(
            branches(shape, parser)
                .filter_map(|(site, test)| (test == defer_predicate).then_some(site)),
        );
        cover_actions(
            shape,
            scopes,
            &inactive,
            Some(Region::loops(&[parser])),
            actions,
        )?;
        Ok(Closed {
            result: version(dense.result(), dense.exit()),
            token,
            appended,
            recipe,
            position: cursor,
            coverage: version(next_covered, accepted.taken.at),
            end: version(end, accepted.taken.at),
            indexed: version(indexed, accepted.inactive.at),
            reindex,
        })
    }

    fn reindex(
        &self,
        flow: &Flow<'_, '_>,
        rows: HistoryRows,
        carry: HistoryCarry,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Reindex, Missing> {
        let Self {
            shape,
            blocks,
            window,
            dense,
            keys,
            ..
        } = *self;
        let HistoryCarry {
            initial,
            returned,
            at,
            input,
            length,
            width,
            mode,
            end,
        } = carry;
        let parser = window.parser;
        let bad = (at, REINDEX);
        let selected = flow.choice(used(returned, at), |_, _| true).ok_or(bad)?;
        let idle = flow
            .choice(selected.inactive, |guard, test| {
                match_history_keys::conjunct(
                    shape,
                    test,
                    guard,
                    &|value| (value == mode).then_some(()),
                    0,
                )
                .is_some()
            })
            .ok_or(bad)?;
        if idle.inactive.value != initial {
            return Err(bad);
        }
        let (fast, from, count) = branches(shape, parser)
            .find_map(|(at, test)| {
                let (from, count) = fast_interval(shape, test, at, end, length, |retained| {
                    retains_two(shape, blocks, dense, parser, retained, length, at)
                })?;
                let fast = flow.choice(selected.taken, |found, _| found == at)?;
                (fast.guard == at).then_some((fast, from, count))
            })
            .ok_or(bad)?;
        let slow = flow
            .resolve
            .resolve(Place::value(fast.inactive.value, fast.inactive.at));
        let &(slow_id, linear) = flow.resolve.tails.get(&slow.value.get()).ok_or(bad)?;
        let init = linear.initialize();
        if !slow.fields.is_empty()
            || linear.parent() != Some(parser)
            || shape.pack(linear.seed(), init) != Some(&[initial, input, from, end, length, width])
            || !shape.branch_edge_precedes(fast.guard, false, init)
            || !shape.definition_precedes(linear.exit(), slow.at)
        {
            return Err((init, REINDEX));
        }
        let slow_write =
            one_operation(shape, slow_id, Primitive::MatrixIndexedReplace).ok_or(bad)?;
        let ([_, _, selector], _) =
            operation(shape, slow_write, Primitive::MatrixIndexedReplace).ok_or(bad)?;
        if !keys.recognizes(slow_write, selector) {
            return Err((slow_write, REINDEX));
        }
        let slow_returned = match_refill::finish_keys(shape, slow_id, linear, rows, actions)?;
        let keys = flow.fast_keys(fast, [initial, from, count], actions)?;
        match_refill::read_window(
            shape,
            parser,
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
        let mut inactive = keys.inactive;
        inactive.push(idle.guard);
        Ok(Reindex {
            history: rows.row(returned, at),
            interval: [from, end],
            selected: selected.guard,
            fast: fast.guard,
            fast_writes: keys.writes,
            slow: slow_id,
            slow_write,
            slow_returned,
            inactive,
        })
    }
}

fn retains_two(
    shape: &Shape<'_, '_>,
    blocks: &Geometry,
    dense: &Tail,
    parser: u32,
    retained: Value,
    length: Value,
    at: Site,
) -> bool {
    branches(shape, parser).any(|(guard, test)| {
        let Some((_, [_, two])) = shape.values_selected_by(retained, test, at) else {
            return false;
        };
        let upper = |test| {
            let [value, cap] = binary(shape, test, Op::U64Le, guard)?;
            (value == length).then_some(shape.u64(cap)?.checked_add(1)?)
        };
        shape.u64(two.0) == Some(2)
            && match_history_keys::conjunct(shape, test, guard, &upper, 0)
                .and_then(|lower| {
                    match_history_keys::long_branch(shape, blocks, dense.initialize(), lower)
                })
                .is_some()
    })
}

fn dormant(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    deferred: &InactiveDeferred,
    scopes: &mut Vec<WriterScope>,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    let parser = deferred.parser;
    let guard = deferred.probe;
    let never = dag.constant(0);
    for &id in &deferred.children {
        let child = tail(shape, id).ok_or((guard, CARRY))?;
        scopes.push(WriterScope {
            source: id,
            header: child.header(),
            latch: child.latch(),
            parent: child.parent(),
            active: never,
            terminal: never,
            domain: VisitDomain::PerActivation,
        });
    }
    for (at, block) in shape.plan().blocks().iter().enumerate() {
        let at = at as Site;
        let inactive = block
            .iteration()
            .is_some_and(|id| deferred.children.contains(&id))
            || (block.iteration() == Some(parser) && shape.true_edge_precedes(guard, at));
        if inactive && shape.facts.is_reachable(at).map_err(|reason| (at, reason))? {
            record(actions, at, ActionProof::Inactive { guard })?;
        }
    }
    Ok(())
}
