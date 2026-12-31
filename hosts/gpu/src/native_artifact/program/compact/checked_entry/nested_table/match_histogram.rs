//! Exact row initialization and updates for the literal-only match block.

use super::super::{
    Initializer, Kind, Loop, Tail, collection,
    huffman_tree::{add_is, add_left, scalar},
    latest_write::{Place, Resolver},
    match_blocks::{Geometry, consumers::token_value, packing, project},
};
use super::{
    Action, ActionProof, Backing, CompactPortKind, Missing, Op, Primitive, Region, RowExtent,
    RowFact, RowVersion, Scalar, Shape, Site, Value, VisitDomain, WorkDag, WriterScope,
    backing_requests, binary, cover_actions, cover_initializer, header_runs::branches, length,
    one_operation, operands_for, operation, record, row_fact, row_kind, tail, version,
};
use crate::native_artifact::program::{
    compact_invocation::production_work::{Expr, Op as WorkOp},
    prepare::collection_progress::CollectionProgress,
};
use mech_engine::native_artifact::NativeCollectionSource;
use serde::Serialize;
use std::collections::BTreeMap;

const BYTE_COUNT: u64 = 1 << u8::BITS;
const SEED: &str = "literal histogram must seed the exact zeroed row for the current clipped block";
const PARSED_SEED: &str =
    "parsed histogram must seed one end symbol in the current token traversal";
const COUNT: &str = "literal histogram must update the current byte bucket and carry its exact row";
const RESULT: &str = "literal histogram must add the end symbol to the current result";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    caller: u32,
    initial: RowFact,
    tally: Tally,
    end_symbol: Increment,
    pub(in super::super) output: RowFact,
    consumer: RowVersion,
    maximum_frequency: Expr,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

#[derive(Serialize)]
struct Tally {
    scope: u32,
    interval: [Value; 2],
    rank: RowVersion,
    byte: Read,
    step: Increment,
    carried: RowVersion,
    output: RowFact,
}

#[derive(Serialize)]
struct Increment {
    row: RowFact,
    before: Read,
    ordinal: Value,
    update: Site,
    result: RowFact,
    maximum_selector: u64,
}

#[derive(Serialize)]
struct Read {
    row: Value,
    result: RowVersion,
    selector: Value,
    ordinal: Value,
    measured: RowVersion,
    guard: Site,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
) -> Result<Certificate, Missing> {
    let bad = (blocks.header, SEED);
    let input = shape
        .plan()
        .inputs()
        .get(blocks.input_port)
        .ok_or(bad)?
        .value();
    let candidates = shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, _)| {
            let id = id as u32;
            let scope = tail(shape, id)?;
            let init = scope.initialize();
            let &[source, begin, count, rank, row] = shape.pack(scope.seed(), init)? else {
                return None;
            };
            (scope.parent() == Some(blocks.iteration)
                && begin == blocks.begin
                && row_kind(shape, row) == Some(CompactPortKind::U32Row)
                && shape.borrowed_row(source, init) == Some(input))
            .then_some((id, scope, [begin, count, rank, row]))
        });
    let mut candidates = candidates;
    let (id, scope, [begin, count, rank, row]) = candidates.next().ok_or(bad)?;
    let init = scope.initialize();
    let bad = (init, SEED);
    if candidates.next().is_some()
        || binary(shape, count, Op::U64Sub, init) != Some([blocks.end, begin])
        || shape.u64(rank) != Some(0)
    {
        return Err(bad);
    }

    let parent = Some(blocks.iteration);
    let initializer = shape
        .plan()
        .collections()
        .iter()
        .enumerate()
        .find_map(|(index, builder)| {
            if builder.output() != row {
                return None;
            }
            let &[id] = builder.generators() else {
                return None;
            };
            let Loop::Collection(cursor) = shape.plan().iterations().get(id as usize)? else {
                return None;
            };
            let NativeCollectionSource::U64Range(range) = cursor.source() else {
                return None;
            };
            let count = shape.u64(range.operands()[1])?;
            if count <= BYTE_COUNT {
                return None;
            }
            count.checked_mul(4)?;
            shape.zero_row(index, CompactPortKind::U32Row, parent, init, count)
        })
        .ok_or(bad)?;
    if initializer.yields <= BYTE_COUNT
        || initializer.yields.checked_add(1) != Some(initializer.visits)
    {
        return Err(bad);
    }
    let mut scopes = Vec::new();
    let mut actions = BTreeMap::new();
    let initial = cover_initializer(
        shape,
        dag,
        &mut scopes,
        &mut actions,
        &initializer,
        CompactPortKind::U32Row,
    )?;
    let tally = tally_literals(
        shape,
        dag,
        id,
        scope,
        blocks,
        initial,
        &mut scopes,
        &mut actions,
    )?;
    let bad = (scope.exit(), RESULT);
    let write = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            let ([row, _, _], _) = operation(shape, site, Primitive::MatrixIndexedReplace)?;
            (block.iteration() == parent
                && shape
                    .identity_before(row, site, Some(tally.output.row.value))
                    .0
                    == tally.output.row.value
                && shape.definition_precedes(scope.exit(), site))
            .then_some(site)
        })
        .ok_or(bad)?;
    let end_symbol = increment(shape, write).ok_or((write, RESULT))?;
    let ordinal = shape.u64(end_symbol.ordinal).ok_or((write, RESULT))?;
    if !(BYTE_COUNT..initializer.yields).contains(&ordinal) {
        return Err((write, RESULT));
    }
    let end_symbol = fund_increment(dag, end_symbol, initial.extent, ordinal, &mut actions)?;
    let output = end_symbol.result;
    let consumer = shape
        .plan()
        .iterations()
        .iter()
        .find_map(|iteration| {
            let Loop::Tail(consumer) = iteration else {
                return None;
            };
            let init = consumer.initialize();
            if consumer.parent() != parent || !shape.definition_precedes(write, init) {
                return None;
            }
            let seed = shape.pack(consumer.seed(), init)?;
            seed.get(2..7)?
                .iter()
                .all(|&row| shape.packed_source(row, init) == output.row.value)
                .then_some(version(consumer.seed(), init))
        })
        .ok_or((write, RESULT))?;
    // Each active visit increments one byte bucket, and the separate
    // end symbol is 1. The clipped block has at most 131,072 bytes.
    let one = dag.constant(1);
    let maximum_frequency = dag
        .binary(WorkOp::Maximum, blocks.block_bytes, one)
        .ok_or(bad)?;
    let roots = [initializer.cursor, id];
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&roots)),
        &mut actions,
    )?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        caller: blocks.iteration,
        initial,
        tally,
        end_symbol,
        output,
        consumer,
        maximum_frequency,
        scopes,
        actions,
        backing,
    })
}

/// The parsed route has the same row extent, but includes the end symbol
/// in its initializer before the first token is consumed.
#[derive(Serialize)]
pub(in super::super) struct ParsedSeed {
    pub(in super::super) initial: RowFact,
    pub(in super::super) consumer: u32,
    activation: Site,
    token_row: RowVersion,
    token_count: RowVersion,
    sentinel: u64,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

pub(in super::super) fn derive_parsed_seed(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
) -> Result<ParsedSeed, Missing> {
    let bad = (blocks.header, PARSED_SEED);
    let token_budget = blocks.token_budget.as_ref().ok_or(bad)?;
    let input = shape
        .plan()
        .inputs()
        .get(blocks.input_port)
        .ok_or(bad)?
        .value();
    let parent = Some(blocks.iteration);
    let mut candidates = shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, _)| {
            let id = id as u32;
            let consumer = tail(shape, id)?;
            let init = consumer.initialize();
            let &[source, tokens, freqs, pos, begin, end, rank, count] =
                shape.pack(consumer.seed(), init)?
            else {
                return None;
            };
            (consumer.parent() == parent
                && begin == blocks.begin
                && end == blocks.end
                && row_kind(shape, freqs) == Some(CompactPortKind::U32Row)
                && shape.borrowed_row(source, init) == Some(input))
            .then_some((id, consumer, [tokens, freqs, pos, rank, count]))
        });
    let (consumer, scope, [tokens, freqs, pos, rank, count]) = candidates.next().ok_or(bad)?;
    let init = scope.initialize();
    let bad = (init, PARSED_SEED);
    let count = shape.packed_source(count, init);
    let (measure, [counted]) =
        operands_for(shape, count, Primitive::SequenceLength, init).ok_or(bad)?;
    let from_block = |row, at| {
        project(shape, shape.packed_source(row, at))
            == Some((token_budget.row.value, token_budget.field))
    };
    if candidates.next().is_some()
        || !from_block(tokens, init)
        || !from_block(counted, measure)
        || pos != blocks.begin
        || shape.u64(rank) != Some(0)
    {
        return Err(bad);
    }
    let (initializer, sentinel) = sentinel_initializer(shape, freqs, parent, init).ok_or(bad)?;
    let mut scopes = Vec::new();
    let mut actions = BTreeMap::new();
    let initial = cover_initializer(
        shape,
        dag,
        &mut scopes,
        &mut actions,
        &initializer,
        CompactPortKind::U32Row,
    )?;
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[initializer.cursor])),
        &mut actions,
    )?;
    Ok(ParsedSeed {
        initial,
        consumer,
        activation: init,
        token_row: version(tokens, init),
        token_count: version(count, measure),
        sentinel,
        scopes,
        actions,
    })
}

/// Bound both traversals over the same disjoint parsed token intervals.
pub(in super::super) struct ParsedTraversal {
    pub(in super::super) scopes: [WriterScope; 2],
    pub(in super::super) selectors: BTreeMap<Site, u64>,
}

#[derive(Clone, Copy)]
enum Layout {
    Packed(packing::Layout),
    Relative(crate::native_artifact::compact_runtime::RelativeFields),
}

fn intervals(
    shape: &Shape<'_, '_>, id: u32, parent: Option<u32>, layout: Layout,
) -> Option<(u32, Value, Value)> {
    let consumer = tail(shape, id)?;
    let latch = consumer.latch();
    let finish = consumer.finish();
    shape.tail_geometry(id, consumer)?;
    let (rank, count) = shape.rank_guard(id, consumer)?;
    let next = shape.pack(consumer.next(), latch)?;
    let &[input, row, _, first, second, end, advanced, _] = next else {
        return None;
    };
    let lane = |value| shape.lane(consumer.carrier(), value);
    let (begin, next_position, begin_lane, position_lane) = match layout {
        Layout::Packed(_) => (second, first, 4, 3),
        Layout::Relative(_) => (first, second, 3, 4),
    };
    if consumer.parent() != parent
        || lane(rank) != Some(6) || lane(count) != Some(7)
        || ![0, 1, begin_lane, 5, 7].into_iter().all(|lane| shape.invariant_lane(consumer, lane))
        || !add_is(shape, advanced, rank, 1, latch)
    {
        return None;
    }
    let lower = match layout {
        Layout::Packed(fields) => fields.lower,
        Layout::Relative(fields) => fields,
    };
    let (loaded, more, _, _) = token_value(shape, id, consumer, rank, count, row, 1, lower.length_mask())?;
    for (taken, site) in [(true, latch), (false, finish)] {
        if !branches(shape, id).any(|(guard, test)| test == more
            && shape.branch_edge_precedes(guard, taken, site))
        {
            return None;
        }
    }

    let mut children = shape.plan().iterations().iter().enumerate()
        .filter_map(|(child, _)| {
            let child = u32::try_from(child).ok()?;
            let loop_ = tail(shape, child)?;
            (loop_.parent() == Some(id)).then_some((child, loop_))
        });
    let (child, run) = children.next()?;
    if children.next().is_some() {
        return None;
    }
    let init = run.initialize();
    let &[source, from, extent, zero, _] = shape.pack(run.seed(), init)? else {
        return None;
    };
    let [stop, subtract] = binary(shape, extent, Op::U64Sub, init)?;
    let (guard, [(matched, match_at), (terminal, _)]) = shape.values_selected_by(stop, more, init)?;
    let [base, offset] = binary(shape, matched, Op::U64Add, match_at)?;
    let shifted = match layout {
        Layout::Packed(fields) => {
            let [shifted, mask] = binary(shape, offset, Op::U64BitAnd, match_at)?;
            if shape.u64(mask) != Some(fields.position_mask()) { return None; }
            shifted
        }
        Layout::Relative(_) => offset,
    };
    let [token, shift] = binary(shape, shifted, Op::U64ShrWrap, match_at)?;
    let [position, length] = binary(shape, next_position, Op::U64Add, latch)?;
    let [length_token, length_mask] = binary(shape, length, Op::U64BitAnd, latch)?;
    if source != input || lane(source) != Some(0)
        || from != subtract || lane(from) != Some(position_lane)
        || base != begin || terminal != end
        || token != loaded || length_token != loaded
        || shape.u64(shift) != Some(lower.shifts()[1])
        || shape.u64(length_mask) != Some(lower.length_mask()) || shape.u64(zero) != Some(0)
        || shape.packed_source(position, latch) != shape.packed_source(stop, init)
        || shape.scope(guard) != Some(id)
    {
        return None;
    }
    Some((child, loaded, more))
}

/// A single parsed block visits the token row once, then processes
/// its final literal gap. Every child runs from zero up to that gap.
pub(in super::super) fn direct_visits(
    shape: &Shape<'_, '_>, dag: &mut WorkDag, input: Value, [start, end]: [Value; 2], bytes: Expr,
    fields: crate::native_artifact::compact_runtime::RelativeFields,
    current: impl Fn(Value, Site) -> bool,
) -> Option<[WriterScope; 2]> {
    let mut candidates = shape.plan().iterations().iter().enumerate().filter_map(|(id, cycle)| {
        let Loop::Tail(body) = cycle else { return None };
        let init = body.initialize();
        let &[source, row, _, begin, position, limit, zero, count] = shape.pack(body.seed(), init)?
            else { return None };
        let (at, [measured]) = operands_for(shape, count, Primitive::SequenceLength, init)?;
        (body.parent().is_none() && shape.borrowed_row(source, init) == Some(input)
            && [begin, position] == [start; 2] && shape.u64(zero) == Some(0)
            && end == limit && current(row, init) && current(measured, at))
            .then_some((id as u32, body))
    });
    let (id, body) = candidates.next()?;
    if candidates.next().is_some() { return None; }
    let (child, _, _) = intervals(shape, id, None, Layout::Relative(fields))?;
    let run = tail(shape, child)?;
    shape.tail_geometry(child, run)?;
    let (rank, limit) = shape.rank_guard(child, run)?;
    let &[_, _, _, after, _] = shape.pack(run.next(), run.latch())? else { return None };
    if shape.lane(run.carrier(), rank) != Some(3)
        || shape.lane(run.carrier(), limit) != Some(2)
        || !shape.invariant_lane(run, 2) || !add_is(shape, after, rank, 1, run.latch())
        || !branches(shape, child).any(|(site, test)| {
            binary(shape, test, Op::U64Lt, site) == Some([rank, limit])
                && shape.true_edge_precedes(site, run.latch())
        })
    {
        return None;
    }
    let tokens = dag.with_constant(WorkOp::FloorDivide, bytes, 4)?;
    let terminal = dag.constant(1);
    let gaps = dag.binary(WorkOp::Add, tokens, terminal)?;
    Some([
        WriterScope { source: id, header: body.header(), latch: body.latch(), parent: None,
            active: tokens, terminal, domain: VisitDomain::WholeCall },
        WriterScope { source: child, header: run.header(), latch: run.latch(), parent: Some(id),
            active: bytes, terminal: gaps, domain: VisitDomain::WholeCall },
    ])
}

pub(in super::super) fn parsed_visits(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &ParsedSeed,
) -> Option<ParsedTraversal> {
    let tokens = blocks.token_budget.as_ref()?;
    let id = seed.consumer;
    let (child, loaded, more) = intervals(shape, id, Some(blocks.iteration), Layout::Packed(tokens.layout))?;
    let consumer = tail(shape, id)?;
    let latch = consumer.latch();
    let run = tail(shape, child)?;
    // Check the actual unit traversal and current carried counter row. The
    // ordered parser intervals then bound the total active child visits by K.
    let mut scopes = Vec::new();
    let mut actions = BTreeMap::new();
    tally_literals(shape, dag, child, run, blocks, seed.initial, &mut scopes, &mut actions).ok()?;
    let selectors = shape.plan().blocks().iter().enumerate().filter_map(|(site, block)| {
        let site = site as Site;
        if block.iteration() != Some(id) || !branches(shape, id).any(|(guard, test)| {
            test == more && shape.true_edge_precedes(guard, site)
        }) {
            return None;
        }
        let ([_, _, selector], _) = operation(shape, site, Primitive::MatrixIndexedReplace)?;
        let symbol = add_left(shape, selector, 1, site)?;
        let [recipe, mask] = binary(shape, symbol, Op::U64BitAnd, site)?;
        let [shifted, recipe_mask] = binary(shape, recipe, Op::U64BitAnd, site)?;
        let [word, shift] = binary(shape, shifted, Op::U64ShrWrap, site)?;
        if word != loaded || shape.u64(recipe_mask)? != tokens.layout.recipe_mask()
            || shape.u64(shift)? != tokens.layout.recipe {
            return None;
        }
        let mask = shape.u64(mask)?;
        let maximum_symbol = tokens.packing.values().try_fold(0u64, |max, part| {
            let [_, symbol, _] = packing::masked_extent(shape, part.recipe_table, tokens.maximum_match, mask)?;
            Some(max.max(symbol))
        })?;
        Some((site, maximum_symbol.checked_add(1)?))
    }).collect();
    let terminal = dag.constant(1);
    let scopes = [
        WriterScope {
            source: id,
            header: consumer.header(),
            latch,
            parent: Some(blocks.iteration),
            active: tokens.per_block_tokens,
            terminal,
            domain: VisitDomain::PerActivation,
        },
        WriterScope {
            source: child,
            header: run.header(),
            latch: run.latch(),
            parent: Some(id),
            active: blocks.block_bytes,
            terminal: tokens.per_block_literal_runs,
            domain: VisitDomain::PerAncestorVisit(blocks.iteration),
        },
    ];
    Some(ParsedTraversal { scopes, selectors })
}

fn sentinel_initializer(
    shape: &Shape<'_, '_>,
    row: Value,
    parent: Option<u32>,
    init: Site,
) -> Option<(Initializer, u64)> {
    let plan = shape.plan();
    let (id, builder) = plan
        .collections()
        .iter()
        .enumerate()
        .find(|(_, b)| b.output() == row)?;
    let id = id as u32;
    let &[cursor] = builder.generators() else {
        return None;
    };
    let Loop::Collection(generator) = plan.iterations().get(cursor as usize)? else {
        return None;
    };
    let NativeCollectionSource::U64Range(range) = generator.source() else {
        return None;
    };
    let progress = CollectionProgress::derive(shape.facts, cursor).ok()?;
    let [start, end] = *range.operands();
    let push = builder.push();
    let Action::CollectionPush {
        collection: assigned,
        value,
    } = shape.action(push)
    else {
        return None;
    };
    let (guard, condition, [yes, no]) = shape.boolean_selection(*value, push)?;
    let [ordinal, sentinel] = binary(shape, condition, Op::U64Eq, guard)?;
    let count = shape.u64(end)?.checked_add(1)?;
    if builder.parent() != parent
        || generator.parent() != parent
        || collection::verify_builder(plan, id).ok() != Some(CompactPortKind::U32Row)
        || *assigned != id
        || range.template().primitive() != Primitive::RangeInclusive
        || shape.u64(start) != Some(0)
        || count <= BYTE_COUNT
        || count > crate::native_artifact::program::prepare::collection_progress::range_maximum()
        || generator.element() != Some(ordinal)
        || !(BYTE_COUNT..count).contains(&shape.u64(sentinel)?)
        || shape.u32(yes) != Some(1)
        || shape.u32(no) != Some(0)
        || shape.facts.predecessors(progress.exit).ok() != Some(&[progress.header])
        || !shape.current_precedes(&[builder.begin()], range.prepare(), parent)
        || !shape.current_precedes(&[range.prepare()], progress.initialize, parent)
        || !shape.current_precedes(&[progress.body], push, Some(cursor))
        || !shape.current_precedes(&[push], progress.latch, Some(cursor))
        || !shape.current_precedes(&[progress.exit], builder.finish(), parent)
        || !shape.current_precedes(&[builder.finish()], init, parent)
    {
        return None;
    }
    Some((
        Initializer {
            collection: id,
            cursor,
            begin: builder.begin(),
            header: progress.header,
            push,
            finish: builder.finish(),
            open_row: None,
            yields: count,
            visits: count,
            maximum_copy_bytes_per_push: count.checked_mul(4)?,
            filter_sites: [0; 2],
        },
        shape.u64(sentinel)?,
    ))
}

fn tally_literals(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    id: u32,
    scope: &Tail,
    blocks: &Geometry,
    initial: RowFact,
    scopes: &mut Vec<WriterScope>,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<Tally, Missing> {
    let latch = scope.latch();
    let finish = scope.finish();
    let bad = (latch, COUNT);
    shape.tail_geometry(id, scope).ok_or(bad)?;
    let (rank, cap) = shape.rank_guard(id, scope).ok_or(bad)?;
    let &[_, _, _, advance, next_row] = shape.pack(scope.next(), latch).ok_or(bad)? else {
        return Err(bad);
    };
    let carrier = scope.carrier();
    let current = shape.packed_source(scope.returned(), finish);
    if shape.lane(carrier, rank) != Some(3)
        || shape.lane(carrier, cap) != Some(2)
        || !add_is(shape, advance, rank, 1, latch)
        || ![0, 1, 2]
            .into_iter()
            .all(|lane| shape.invariant_lane(scope, lane))
        || !shape.same_row(carrier, 4, current, finish)
        || !matches!(shape.action(scope.exit()), Action::Scalar(Scalar::Copy { source, output })
            if (*source, *output) == (scope.returned(), scope.result()))
    {
        return Err(bad);
    }

    let write = one_operation(shape, id, Primitive::MatrixIndexedReplace).ok_or(bad)?;
    let step = increment(shape, write).ok_or((write, COUNT))?;
    if !shape.same_row(carrier, 4, step.row, write) {
        return Err((write, COUNT));
    }
    let gate = branches(shape, id)
        .find_map(|(site, test)| {
            (binary(shape, test, Op::U64Lt, site) == Some([rank, cap])
                && shape.true_edge_precedes(site, write))
            .then_some(test)
        })
        .ok_or(bad)?;
    let (_, [(changed, used), (unchanged, unused)]) =
        shape.values_selected_by(next_row, gate, latch).ok_or(bad)?;
    if ![true, false].into_iter().all(|taken| {
        branches(shape, id).any(|(site, test)| {
            test == gate
                && shape.branch_edge_precedes(site, taken, if taken { latch } else { finish })
        })
    }) || shape.packed_source(changed, used) != step.result
        || !shape.definition_precedes(write, used)
        || !shape.same_row(carrier, 4, unchanged, unused)
    {
        return Err(bad);
    }

    let &[symbol] = scalar(shape, step.ordinal, Op::U8ToU64, write).ok_or((write, COUNT))? else {
        return Err((write, COUNT));
    };
    let widen = shape.site(step.ordinal).ok_or(bad)?;
    let byte = guarded_read(shape, symbol, widen, Kind::U8).ok_or((write, COUNT))?;
    let [begin, offset] = binary(shape, byte.ordinal, Op::U64Add, byte.result.at).ok_or(bad)?;
    if offset != rank
        || !shape.same_row(carrier, 1, begin, byte.result.at)
        || !shape.same_row(
            carrier,
            0,
            shape.packed_source(byte.row, byte.result.at),
            byte.result.at,
        )
    {
        return Err((byte.result.at, COUNT));
    }

    fund_read(&byte, CompactPortKind::U8, blocks.input.extent, actions)?;
    let step = fund_increment(dag, step, initial.extent, u64::from(u8::MAX), actions)?;
    scopes.push(WriterScope {
        source: id,
        header: scope.header(),
        latch,
        parent: scope.parent(),
        active: blocks.block_bytes,
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    });
    Ok(Tally {
        scope: id,
        interval: [blocks.begin, blocks.end],
        rank: version(rank, shape.site(rank).ok_or(bad)?),
        byte,
        step,
        carried: version(next_row, latch),
        output: row_fact(
            scope.result(),
            scope.exit(),
            CompactPortKind::U32Row,
            initial.extent,
        ),
    })
}

struct Increase {
    at: Site,
    row: Value,
    ordinal: Value,
    selector: Value,
    previous: Read,
    result: Value,
}

pub(in super::super) fn row_increment(
    shape: &Shape<'_, '_>,
    output: Value,
    use_site: Site,
) -> Option<(Site, Value, Value)> {
    let output = shape.packed_source(output, use_site);
    let at = shape.site(output)?;
    let step = increment(shape, at)?;
    (step.result == output && shape.definition_precedes(at, use_site))
        .then_some((at, step.row, step.ordinal))
}

fn increment(shape: &Shape<'_, '_>, at: Site) -> Option<Increase> {
    let ([row, value, selector], result) = operation(shape, at, Primitive::MatrixIndexedReplace)?;
    let ordinal = shape.packed_source(add_left(shape, selector, 1, at)?, at);
    let (previous, used) = previous_count(shape, value, at)?;
    let previous = guarded_read(shape, previous, used, Kind::U32)?;
    // Stop at a Tail result. A terminal row is a distinct version from
    // the same row lane in the active loop body.
    let resolve = Resolver::new(shape);
    let current = resolve.resolve(Place::value(row, at));
    let counted = resolve.resolve(Place::value(previous.row, previous.result.at));
    (current.same(&counted) && previous.ordinal == ordinal).then_some(Increase {
        at,
        row,
        ordinal,
        selector,
        previous,
        result,
    })
}

fn previous_count(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, Site)> {
    if let Some([old, one]) = binary(shape, value, Op::U32Add, at) {
        return (shape.u32(one) == Some(1)).then_some((old, shape.site(value)?));
    }
    let &[masked] = scalar(shape, value, Op::U64ToU32, at)? else {
        return None;
    };
    let [incremented, mask] = binary(shape, masked, Op::U64BitAnd, at)?;
    let wide = add_left(shape, incremented, 1, at)?;
    let &[old] = scalar(shape, wide, Op::U32ToU64, at)? else {
        return None;
    };
    (shape.u64(mask) == Some(u64::from(u32::MAX))).then_some((old, shape.site(wide)?))
}

fn guarded_read(shape: &Shape<'_, '_>, selected: Value, at: Site, kind: Kind) -> Option<Read> {
    let selected = shape.packed_source(selected, at);
    let (guard, condition, _) = shape.boolean_selection(selected, at)?;
    let [_, len] = binary(shape, condition, Op::U64Lt, guard)?;
    let (measure, [_]) = operands_for(shape, len, Primitive::SequenceLength, guard)?;
    let (_, ordinal, read) = shape.guarded_integer(selected, at, kind)?;
    let ([row, selector], result) = operation(shape, read, Primitive::MatrixScalarAccess)?;
    Some(Read {
        row,
        result: version(result, read),
        selector,
        ordinal,
        measured: version(len, measure),
        guard,
    })
}

fn fund_read(
    read: &Read,
    kind: CompactPortKind,
    extent: RowExtent,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    let at = read.result.at;
    record(
        actions,
        read.measured.at,
        length(
            read.row,
            read.measured.value,
            read.measured.at,
            kind,
            extent,
        ),
    )?;
    record(
        actions,
        at,
        ActionProof::Read {
            row: row_fact(read.row, at, kind, extent),
            result: read.result,
            selector: read.selector,
            length_guard: Some(read.guard),
        },
    )
}

fn fund_increment(
    dag: &mut WorkDag,
    step: Increase,
    extent: RowExtent,
    maximum_ordinal: u64,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<Increment, Missing> {
    let kind = CompactPortKind::U32Row;
    let maximum_selector = maximum_ordinal + 1;
    if maximum_selector > extent.minimum {
        return Err((step.at, COUNT));
    }
    fund_read(&step.previous, kind, extent, actions)?;
    let row = row_fact(step.row, step.at, kind, extent);
    let result = row_fact(step.result, step.at, kind, extent);
    let copy_bytes = dag
        .with_constant(WorkOp::Multiply, extent.upper, 4)
        .ok_or((step.at, COUNT))?;
    record(
        actions,
        step.at,
        ActionProof::Replace {
            row,
            result,
            selector: step.selector,
            maximum_selector,
            copy_bytes,
        },
    )?;
    Ok(Increment {
        row,
        before: step.previous,
        ordinal: step.ordinal,
        update: step.at,
        result,
        maximum_selector,
    })
}
