//! Close the sampled parser's carried token row and both reindex paths.

use super::super::{
    Kind,
    latest_write::{Place, Resolver},
    match_blocks::{Geometry, project},
    repeat_scan::offset,
};
use super::{
    ActionProof, Backing, CompactPortKind, Missing, Op, Primitive, Region, RowExtent, RowFact,
    RowVersion, Shape, Site, Tail, Value, WorkDag, WriterScope, backing_requests, binary,
    cover_actions, exact,
    header_runs::branches,
    length, local_scope, match_history_keys,
    match_refill::{self, HistoryRows, Window},
    match_sampled_bounds, one_operation, operands_for, operation, record, row_fact, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op as WorkOp};
use serde::Serialize;
use std::collections::BTreeMap;

const TOKEN: &str = "sampled token must append the current ordered match to the carried row";
const RECIPE: &str = "sampled token needs the actual initialized length recipe row";
const HISTORY: &str =
    "sampled parser must carry the history from the current probe and reindex path";
const REINDEX: &str = "sampled reindex needs the current match end and guarded key interval";
const ROW: &str = "sampled reindex must replace the current history at its certified slot";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    parser: u32,
    token: Token,
    history: History,
    pub(super) returned: RowVersion,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

#[derive(Serialize)]
struct Token {
    initial: RowFact,
    reset: RowFact,
    current: RowFact,
    appended: RowFact,
    carried: RowVersion,
    word: RowVersion,
    count_upper: Expr,
    previous_end: Value,
    match_start: Value,
    block_begin: Value,
    relative_position: Value,
    end: RowVersion,
    recipe: Recipe,
}

#[derive(Serialize)]
pub(super) struct Recipe {
    table: Value,
    measured: RowVersion,
    read: RowVersion,
    initialized: u64,
    guard: Site,
}

#[derive(Serialize)]
struct History {
    initial_write: Site,
    initial_result: RowVersion,
    long_guard: Site,
    short_guard: Site,
    short_write: Site,
    interval: [Value; 2],
    fast_guard: Site,
    fast_count: Value,
    fast_writes: [Site; 2],
    inactive_keys: Vec<Site>,
    slow: u32,
    slow_write: Site,
    slow_returned: RowFact,
    joined: RowFact,
    carried: RowVersion,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    bounds: &match_sampled_bounds::Certificate,
) -> Result<Certificate, Missing> {
    let parser = bounds.parser;
    let at = bounds.token_write;
    let sampled = tail(shape, parser).ok_or((at, TOKEN))?;
    let mut actions = bounds.actions.clone();
    let token = token_append(shape, dag, blocks, bounds, sampled, &mut actions)?;
    let rows = HistoryRows::derive(dag, bounds.input, bounds.history.row.row)
        .ok_or((bounds.history.row.row.row.at, HISTORY))?;
    let flow = Flow::new(shape, parser, at, &bounds.history, rows);
    let history = flow.history(bounds, sampled, &token, &mut actions)?;
    let remaining = dag
        .with_constant(
            WorkOp::SaturatingSubtract,
            blocks.block_bytes,
            bounds.maximum_length,
        )
        .ok_or((sampled.header(), TOKEN))?;
    let mut scopes = bounds.scopes.clone();
    scopes.push(WriterScope {
        source: parser,
        header: sampled.header(),
        latch: sampled.latch(),
        parent: sampled.parent(),
        active: remaining,
        terminal: dag.constant(1),
        domain: super::VisitDomain::PerActivation,
    });
    let slow = tail(shape, history.slow).ok_or((history.slow_returned.row.at, REINDEX))?;
    scopes.push(local_scope(
        dag,
        history.slow,
        slow.header(),
        slow.latch(),
        slow.parent(),
        2,
    ));
    cover_actions(
        shape,
        &scopes,
        &history.inactive_keys,
        Some(Region::loops(&[parser])),
        &mut actions,
    )?;

    actions.retain(|site, _| !bounds.actions.contains_key(site));
    scopes.retain(|scope| {
        !bounds
            .scopes
            .iter()
            .any(|known| known.source == scope.source)
    });
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        parser,
        token,
        history,
        returned: version(sampled.result(), sampled.exit()),
        scopes,
        actions,
        backing,
    })
}

fn token_append(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    bounds: &match_sampled_bounds::Certificate,
    sampled: &Tail,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<Token, Missing> {
    let at = bounds.token_write;
    let bad = (at, TOKEN);
    let first = blocks
        .sampled_backwards
        .get(&bounds.parser)
        .ok_or(bad)?
        .as_ref()
        .map_err(|&error| error)?;
    let budget = blocks.token_budget.as_ref().ok_or(bad)?;
    let packing = budget
        .packing
        .get(&bounds.parser)
        .filter(|packing| packing.site == at)
        .ok_or(bad)?;
    let ([row, word], result) = operation(shape, at, Primitive::SequenceAppend).ok_or(bad)?;
    let [data, _] = binary(shape, word, Op::U64BitOr, at).ok_or(bad)?;
    let [pos, _] = binary(shape, data, Op::U64BitOr, at).ok_or(bad)?;
    let [relative, shift] = binary(shape, pos, Op::U64ShlWrap, at).ok_or(bad)?;
    let [start, origin] = binary(shape, relative, Op::U64Sub, at).ok_or(bad)?;
    let [_, _, _, _, _, block, ..] = shape
        .pack(sampled.seed(), sampled.initialize())
        .ok_or(bad)?
    else {
        return Err(bad);
    };
    let next = shape.pack(sampled.next(), sampled.latch()).ok_or(bad)?;
    let (frame, 1) = project(shape, next[2]).ok_or(bad)? else {
        return Err(bad);
    };
    let (position, 3) = project(shape, next[4]).ok_or(bad)? else {
        return Err(bad);
    };
    if frame != position
        || start != first.start
        || *block != blocks.begin
        || shape.u64(shift) != Some(packing.layout.lower.shifts()[1])
        || !shape.same_row(sampled.carrier(), 2, row, at)
        || shape.lane(sampled.carrier(), origin) != Some(5)
        || !shape.invariant_lane(sampled, 5)
        || first.current_tokens != version(row, at)
        || first.appended_tokens != version(result, at)
        || budget.minimum_match != bounds.minimum_length
        || budget.maximum_match != bounds.maximum_length
        || blocks.reset.seed.extent.minimum != 0
        || blocks.reset.result.extent.minimum != 0
        || blocks.reset.seed.extent.exact != blocks.reset.result.extent.exact
    {
        return Err(bad);
    }
    let count = budget.per_block_tokens;
    // The earlier sampled proof carries end as the next previous-end only
    // after this append. Backward extension is capped by the gap to that
    // end, so each append consumes at least four previously uncovered bytes.
    let (row, result, element) =
        bounded_append(dag, at, count, [row, result, word], actions)?;
    let recipe = recipe_row(shape, dag, bounds.parser, packing, actions)?;
    Ok(Token {
        initial: blocks.reset.seed,
        reset: blocks.reset.result,
        current: row,
        appended: result,
        carried: version(next[2], sampled.latch()),
        word: element,
        count_upper: count,
        previous_end: first.previous_end,
        match_start: start,
        block_begin: origin,
        relative_position: relative,
        end: first.end,
        recipe,
    })
}

pub(in super::super) fn bounded_append(
    dag: &mut WorkDag,
    at: Site,
    count: Expr,
    [row, result, word]: [Value; 3],
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(RowFact, RowFact, RowVersion), Missing> {
    let bad = (at, TOKEN);
    let before = dag
        .with_constant(WorkOp::SaturatingSubtract, count, 1)
        .ok_or(bad)?;
    let element_width = dag.constant(8);
    let copy_bytes = dag
        .binary(WorkOp::Multiply, before, element_width)
        .ok_or(bad)?;
    let extent = |upper, minimum| RowExtent {
        exact: None,
        minimum,
        upper,
        reservation: None,
    };
    let row = row_fact(row, at, CompactPortKind::U64Row, extent(before, 0));
    let result = row_fact(result, at, CompactPortKind::U64Row, extent(count, 1));
    let element = version(word, at);
    record(
        actions,
        at,
        ActionProof::AppendElement {
            row,
            result,
            element,
            copy_bytes,
        },
    )?;
    Ok((row, result, element))
}

pub(super) fn recipe_row(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parser: u32,
    packing: &super::super::match_blocks::packing::Fields,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<Recipe, Missing> {
    let at = packing.recipe_row.at;
    let bad = (at, RECIPE);
    let ([actual, selector], value) =
        operation(shape, at, Primitive::MatrixScalarAccess).ok_or(bad)?;
    let (guard, measure, measured) = branches(shape, parser)
        .find_map(|(guard, test)| {
            let [index, measured] = binary(shape, test, Op::U64Lt, guard)?;
            let (measure, [row]) = operands_for(shape, measured, Primitive::SequenceLength, guard)?;
            (actual == row
                && shape.true_edge_precedes(guard, at)
                && offset(shape, selector, index, at) == Some(1))
            .then_some((guard, measure, measured))
        })
        .ok_or(bad)?;
    if packing.recipe_row.value != actual
        || shape.kind(value) != Some(Kind::U32)
        || shape.packed_source(actual, measure) != packing.recipe_table
    {
        return Err(bad);
    }
    let width = packing.recipe_initialized;
    let extent = exact(dag.constant(width), width, None);
    record(
        actions,
        measure,
        length(actual, measured, measure, CompactPortKind::U32Row, extent),
    )?;
    record(
        actions,
        at,
        ActionProof::Read {
            row: row_fact(actual, at, CompactPortKind::U32Row, extent),
            result: version(value, at),
            selector,
            length_guard: Some(guard),
        },
    )?;
    Ok(Recipe {
        table: packing.recipe_table,
        measured: version(measured, measure),
        read: version(value, at),
        initialized: width,
        guard,
    })
}

#[derive(Clone, Copy)]
pub(super) struct Pair {
    pub(super) guard: Site,
    pub(super) taken: PlaceAt,
    pub(super) inactive: PlaceAt,
}

#[derive(Clone, Copy)]
pub(super) struct PlaceAt {
    pub(super) value: Value,
    pub(super) at: Site,
}

pub(super) fn used(value: Value, at: Site) -> PlaceAt {
    PlaceAt { value, at }
}

pub(super) struct Flow<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    pub(super) resolve: Resolver<'a, 'p>,
    parser: u32,
    token_write: Site,
    keys: &'a match_history_keys::Certificate,
    rows: HistoryRows,
}

impl<'a, 'p> Flow<'a, 'p> {
    pub(super) fn new(
        shape: &'a Shape<'a, 'p>,
        parser: u32,
        token_write: Site,
        keys: &'a match_history_keys::Certificate,
        rows: HistoryRows,
    ) -> Self {
        Self { shape, resolve: Resolver::new(shape), parser, token_write, keys, rows }
    }

    pub(super) fn choice(&self, place: PlaceAt, wanted: impl Fn(Site, Value) -> bool) -> Option<Pair> {
        let location = self.resolve.resolve(Place::value(place.value, place.at));
        if !location.fields.is_empty() {
            return None;
        }
        branches(self.shape, self.parser).find_map(|(at, test)| {
            if !wanted(at, test) {
                return None;
            }
            let (guard, [yes, no]) =
                self.shape
                    .values_selected_by(location.value, test, location.at)?;
            Some(Pair {
                guard,
                taken: used(yes.0, yes.1),
                inactive: used(no.0, no.1),
            })
        })
    }

    pub(super) fn frame(&self, from: PlaceAt) -> Option<&'p [Value]> {
        let found = self.resolve.resolve(Place::value(from.value, from.at));
        found
            .fields
            .is_empty()
            .then(|| self.shape.pack(found.value, found.at))
            .flatten()
    }

    pub(super) fn recognizes(&self, site: Site, selector: Value) -> bool {
        self.keys.recognizes(site, selector)
    }

    fn history(
        &self,
        bounds: &match_sampled_bounds::Certificate,
        sampled: &Tail,
        token: &Token,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<History, Missing> {
        let shape = self.shape;
        let parser = bounds.parser;
        let latch = sampled.latch();
        let bad = (latch, HISTORY);
        let source = bounds.history.row.row.row;
        let hash = bounds.history.selector;
        let next = shape.pack(sampled.next(), latch).ok_or(bad)?;
        let (frame, 0) = project(shape, next[1]).ok_or(bad)? else {
            return Err(bad);
        };
        if project(shape, next[2]) != Some((frame, 1))
            || ![0, 5, 6, 7, 9]
                .into_iter()
                .all(|lane| shape.invariant_lane(sampled, lane))
            || shape.packed_source(sampled.returned(), sampled.finish()) != frame
        {
            return Err(bad);
        }
        let more = self
            .choice(used(frame, latch), |at, test| {
                binary(shape, test, Op::U64Lt, at) == Some([bounds.position, bounds.cut])
            })
            .ok_or(bad)?;
        let selected = self
            .choice(more.taken, |at, _| shape.true_edge_precedes(at, source.at))
            .ok_or(bad)?;
        let accepted = self
            .choice(selected.taken, |at, test| {
                binary(shape, test, Op::U64Ne, at).is_some_and(|[length, zero]| {
                    length == bounds.raw_length.value && shape.u64(zero) == Some(0)
                })
            })
            .ok_or(bad)?;
        let &[row, tokens, _, end] = self.frame(accepted.taken).ok_or(bad)? else {
            return Err(bad);
        };
        let [_, _, _, _, _, _, input_length, ..] = next else {
            return Err(bad);
        };
        if tokens != token.appended.row.value
            || end != token.end.value
            || !shape.true_edge_precedes(accepted.guard, token.current.row.at)
            || [more.inactive, selected.inactive].into_iter().any(|step| {
                self.frame(step).and_then(|fields| fields.first()).copied() != Some(source.value)
            })
        {
            return Err(bad);
        }
        let initial = *self
            .frame(accepted.inactive)
            .and_then(|fields| fields.first())
            .ok_or(bad)?;
        let initial_at = shape.site(initial).ok_or(bad)?;
        let put = self.write(initial, actions)?;
        let read_slot = plus_one_base(shape, hash, source.at).ok_or(bad)?;
        let input = next[0];
        if put.old != source.value
            || put.position != bounds.position
            || plus_one_base(shape, put.selector, initial_at) != Some(read_slot)
            || !shape.true_edge_precedes(selected.guard, initial_at)
            || !shape.definition_precedes(initial_at, accepted.guard)
            || !shape.same_row(sampled.carrier(), 0, input, initial_at)
        {
            return Err((initial_at, HISTORY));
        }
        let chosen = used(row, accepted.taken.at);
        let long = self
            .choice(chosen, |at, test| {
                binary(shape, test, Op::U64Ge, at).is_some_and(|[value, min]| {
                    value == bounds.raw_length.value && shape.u64(min).is_some()
                })
            })
            .ok_or((initial_at, REINDEX))?;
        let short = self
            .choice(long.inactive, |at, test| {
                binary(shape, test, Op::U64Le, at).is_some_and(|[value, max]| {
                    value == bounds.raw_length.value && shape.u64(max).is_some()
                })
            })
            .ok_or((long.guard, REINDEX))?;
        let short_at = shape.site(short.taken.value).ok_or((short.guard, ROW))?;
        let update = self.write(short.taken.value, actions)?;
        if update.old != initial
            || short.inactive.value != initial
            || offset(shape, update.position, bounds.position, short_at) != Some(1)
            || !shape.true_edge_precedes(short.guard, short_at)
        {
            return Err((short_at, HISTORY));
        }

        let (fast, interval) = branches(shape, parser)
            .find_map(|(at, test)| {
                let interval = fast_interval(shape, test, at, end, *input_length, |pair| {
                    shape.u64(pair) == Some(2)
                })?;
                let branch = self.choice(long.taken, |_, other| other == test)?;
                (branch.guard == at).then_some((branch, interval))
            })
            .ok_or((long.guard, REINDEX))?;
        let (from, count) = interval;
        let slow = self
            .resolve
            .resolve(Place::value(fast.inactive.value, fast.inactive.at));
        let &(slow_id, linear) = self
            .resolve
            .tails
            .get(&slow.value.get())
            .ok_or((fast.guard, REINDEX))?;
        let linear_at = linear.initialize();
        let end_bad = (linear_at, REINDEX);
        let &[current, loan, begin, stop, size, bits] =
            shape.pack(linear.seed(), linear_at).ok_or(end_bad)?
        else {
            return Err(end_bad);
        };
        if current != initial
            || [loan, begin, stop, size] != [input, from, end, *input_length]
            || shape.u64(bits) != bounds.history.width.map(u64::from)
            || !slow.fields.is_empty()
            || linear.parent() != Some(parser)
            || !shape.definition_precedes(linear.exit(), slow.at)
            || !shape.branch_edge_precedes(fast.guard, false, linear_at)
        {
            return Err(end_bad);
        }
        shape.tail_geometry(slow_id, linear).ok_or(end_bad)?;
        let slow_write =
            one_operation(shape, slow_id, Primitive::MatrixIndexedReplace).ok_or(end_bad)?;
        let ([_, _, selector], _) =
            operation(shape, slow_write, Primitive::MatrixIndexedReplace).ok_or(end_bad)?;
        if !bounds.history.recognizes(slow_write, selector) {
            return Err((slow_write, ROW));
        }
        let slow_returned = match_refill::finish_keys(shape, slow_id, linear, self.rows, actions)?;
        let keys = self.fast_keys(fast, [initial, from, count], actions)?;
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
            self.rows,
            actions,
        )?;
        Ok(History {
            initial_write: initial_at,
            initial_result: version(initial, initial_at),
            long_guard: long.guard,
            short_guard: short.guard,
            short_write: short_at,
            interval: [from, end],
            fast_guard: fast.guard,
            fast_count: count,
            fast_writes: keys.writes,
            inactive_keys: keys.inactive,
            slow: slow_id,
            slow_write,
            slow_returned,
            joined: self.rows.row(row, accepted.taken.at),
            carried: version(next[1], latch),
        })
    }

    pub(super) fn write(
        &self,
        value: Value,
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<Write, Missing> {
        let shape = self.shape;
        let at = shape.site(value).ok_or((self.token_write, ROW))?;
        let bad = (at, ROW);
        let ([old, payload, selector], result) =
            operation(shape, at, Primitive::MatrixIndexedReplace).ok_or(bad)?;
        let (key, position) = match_history_keys::packed(shape, payload, at).ok_or(bad)?;
        if result != value || !self.keys.recognizes(at, selector) {
            return Err(bad);
        }
        self.rows
            .record_replace(at, [old, result, selector], actions)?;
        Ok(Write {
            old,
            key,
            position,
            selector,
        })
    }

    pub(super) fn fast_keys(
        &self,
        branch: Pair,
        [initial, from, count]: [Value; 3],
        actions: &mut BTreeMap<Site, ActionProof>,
    ) -> Result<FastKeys, Missing> {
        let shape = self.shape;
        let mut incoming = branch.taken;
        let mut inactive = Vec::new();
        let mut writes = [0, 0];
        // The source's complete fast matcher has four guarded lanes. This
        // Callers supply one or two keys; the later lanes must take their prior rows.
        for threshold in (2..=4).rev() {
            let pick = self
                .choice(incoming, |at, test| {
                    binary(shape, test, Op::U64Ge, at).is_some_and(|[actual, minimum]| {
                        actual == count && shape.u64(minimum) == Some(threshold)
                    })
                })
                .ok_or((incoming.at, ROW))?;
            if threshold == 2 {
                let site = shape.site(pick.taken.value).ok_or((pick.guard, ROW))?;
                let write = self.write(pick.taken.value, actions)?;
                if write.old != pick.inactive.value
                    || offset(shape, write.position, from, site) != Some(1)
                    || !shape.true_edge_precedes(pick.guard, site)
                    || !shape.true_edge_precedes(branch.guard, site)
                {
                    return Err((site, ROW));
                }
                writes[1] = site;
            } else {
                inactive.push(pick.guard);
            }
            incoming = pick.inactive;
        }
        let location = self
            .resolve
            .resolve(Place::value(incoming.value, incoming.at));
        let first = shape.site(location.value).ok_or((incoming.at, ROW))?;
        let effect = self.write(location.value, actions)?;
        if !location.fields.is_empty()
            || effect.old != initial
            || effect.position != from
            || !shape.true_edge_precedes(branch.guard, first)
        {
            return Err((first, ROW));
        }
        writes[0] = first;
        Ok(FastKeys { writes, inactive })
    }
}

pub(super) struct Write {
    pub(super) old: Value,
    pub(super) key: Value,
    pub(super) position: Value,
    pub(super) selector: Value,
}

pub(super) struct FastKeys {
    pub(super) writes: [Site; 2],
    pub(super) inactive: Vec<Site>,
}

pub(super) fn fast_interval(
    shape: &Shape<'_, '_>,
    test: Value,
    at: Site,
    end: Value,
    length: Value,
    at_most_two: impl FnOnce(Value) -> bool,
) -> Option<(Value, Value)> {
    let [position_and_count, readable] = binary(shape, test, Op::BoolAnd, at)?;
    let [before, measured] = binary(shape, position_and_count, Op::BoolAnd, at)?;
    let [from, limit] = binary(shape, before, Op::U64Lt, at)?;
    let [count, four] = binary(shape, measured, Op::U64Le, at)?;
    let [remaining, eight] = binary(shape, readable, Op::U64Ge, at)?;
    let [origin, pair] = binary(shape, from, Op::U64Sub, at)?;
    (limit == end
        && origin == end
        && at_most_two(pair)
        && shape.u64(four) == Some(4)
        && shape.u64(eight) == Some(8)
        && binary(shape, count, Op::U64WrappingSub, at) == Some([end, from])
        && binary(shape, remaining, Op::U64Sub, at) == Some([length, from]))
    .then_some((from, count))
}

pub(super) fn plus_one_base(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<Value> {
    let [origin, one] = binary(shape, value, Op::U64WrappingAdd, at)
        .or_else(|| binary(shape, value, Op::U64Add, at))?;
    (shape.u64(one) == Some(1)).then_some(origin)
}
