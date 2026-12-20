//! The match-block outer traversal, shared by its sampled and ordinary parsers.
//! The interval proof is independent of subsequent token and writer effects.
use super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::{
    Action, CompactPortKind, Loop, Missing, Op, Primitive, Scalar, Tail, Value,
    header_runs::branches,
    huffman_tree::binary,
    latest_write::{Place, Resolver},
    shapes::{Shape, Site},
    stored_writer::{self, operands_for},
};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use mech_engine::native_artifact::NativeScalarAggregateAction as Aggregate;
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "match_consumers.rs"]
pub(super) mod consumers;
#[path = "match_output.rs"]
pub(super) mod output;
#[path = "match_packing.rs"]
pub(super) mod packing;
#[path = "match_tokens.rs"]
mod tokens;
pub(super) use tokens::dense::{DenseWindow, ProducerArm, direct, limits::ProbeLimit};
pub(super) use tokens::wide::WideWindow;
pub(super) use tokens::{extend_byte, extend_words};


#[derive(Serialize)]
pub(super) struct Geometry {
    pub(super) iteration: u32,
    pub(super) header: Site,
    pub(super) latch: Site,
    pub(super) exit: Site,
    pub(super) input_port: usize,
    pub(super) input: RowFact,
    pub(super) begin: Value,
    pub(super) end: Value,
    pub(super) large_span: LargeSpan,
    pub(super) length: Value,
    pub(super) terminal: Value,
    pub(super) maximum_span: u64,
    pub(super) block_bytes: Expr,
    pub(super) blocks: Expr,
    pub(super) active_blocks: Expr,
    pub(super) searches: [Boundary; 2],
    pub(super) stored: Option<Stored>,
    pub(super) reset: Reset,
    pub(super) writers: BTreeMap<u32, Result<consumers::Writer, Missing>>,
    pub(super) token_budget: Option<TokenBudget>,
    pub(super) parser_paths: Option<Result<tokens::handoff::ParserPaths, Missing>>,
    pub(super) dense: BTreeMap<u32, Result<tokens::dense::DenseWindow, Missing>>,
    pub(super) wide: BTreeMap<u32, Result<tokens::wide::WideWindow, Missing>>,
    pub(super) sampled_backwards: BTreeMap<u32, Result<tokens::BackwardExtension, Missing>>,
}

/// Correlated source budget for the exact parser row. Every token covers a
/// disjoint interval of at least `minimum_match` bytes. The actual covered
/// count is the sum of those lengths, so literal bytes are at most K−4T.
#[derive(Serialize)]
pub(super) struct TokenBudget {
    pub(super) row: RowVersion,
    pub(super) field: usize,
    pub(super) minimum_match: u64,
    pub(super) maximum_match: u64,
    pub(super) layout: packing::Layout,
    pub(super) packing: BTreeMap<u32, packing::Fields>,
    pub(super) per_block_tokens: Expr,
    pub(super) whole_call_tokens: Expr,
    pub(super) per_block_literal_runs: Expr,
    pub(super) whole_call_literal_runs: Expr,
}

/// The short arm sets the uniform field to false. A true field therefore
/// comes from a clipped span with at least one complete grid interval.
#[derive(Serialize)]
pub(super) struct LargeSpan {
    pub(super) frame: Value,
    pub(super) minimum_bytes: u64,
}

#[derive(Serialize)]
pub(super) struct Boundary {
    pub(super) iteration: u32,
    pub(super) initialize: Site,
    pub(super) header: Site,
    pub(super) latch: Site,
    pub(super) parent: u32,
    pub(super) active_visits: u64,
    pub(super) terminal_visits: u64,
    pub(super) result: Value,
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct Reset {
    pub(super) seed: RowFact,
    pub(super) site: Site,
    pub(super) source: RowVersion,
    pub(super) result: RowFact,
    pub(super) block: RowVersion,
    pub(super) block_field: usize,
    pub(super) next_lane: usize,
}

#[derive(Serialize)]
pub(super) struct Stored {
    pub(super) iteration: u32,
    pub(super) span: Site,
    pub(super) headers: [Site; 4],
    pub(super) total_chunks: u64,
    pub(super) maximum_header_bytes: u64,
    pub(super) maximum_chunk_bytes: Expr,
    pub(super) prefix: RowVersion,
    pub(super) result: RowVersion,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
) -> BTreeMap<u32, Result<Geometry, Missing>> {
    let resolve = Resolver::new(shape);
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let site = site as Site;
            let id = block.iteration()?;
            let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
                return None;
            };
            let Action::LibraryCall {
                template,
                operands,
                output: reset,
            } = block.action()
            else {
                return None;
            };
            let &[old] = operands.as_ref() else {
                return None;
            };
            if template.primitive() != Primitive::SequenceClear
                || shape.facts.is_reachable(site) != Ok(true)
                || !shape.definition_precedes(site, tail.latch())
            {
                return None;
            }
            let next = shape.pack(tail.next(), tail.latch())?;
            let token_lane = next
                .iter()
                .position(|&v| shape.packed_source(v, tail.latch()) == *reset)?;
            let seed = shape.pack(tail.seed(), tail.initialize())?;
            let (_, [value, _]) = operands_for(
                shape,
                *seed.get(token_lane)?,
                Primitive::SequenceWithCapacity,
                tail.initialize(),
            )?;
            if shape.u64(value) != Some(0) {
                return None;
            }
            Some((
                id,
                prove(
                    shape, &resolve, dag, id, tail, site, old, *reset, token_lane,
                ),
            ))
        })
        .collect()
}

fn prove(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    dag: &mut WorkDag,
    id: u32,
    tail: &Tail,
    clear: Site,
    old_tokens: Value,
    new_tokens: Value,
    token_lane: usize,
) -> Result<Geometry, Missing> {
    let missing = (
        tail.header(),
        "match block span must clip to the input and advance by its proved grid",
    );
    shape.tail_geometry(id, tail).ok_or(missing)?;
    let begin = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
                return None;
            }
            let Action::Scalar(Scalar::Primitive {
                op: Op::U64Ge,
                operands,
                output: large,
            }) = block.action()
            else {
                return None;
            };
            let &[remaining, threshold] = operands.as_ref() else {
                return None;
            };
            let [length, begin] = binary(shape, remaining, Op::U64Sub, site)?;
            shape.lane(tail.carrier(), begin)?;
            shape.lane(tail.carrier(), length)?;
            Some((length, begin, remaining, *large, shape.u64(threshold)?))
        })
        .ok_or(missing)?;
    let (length, begin, remaining, large, threshold) = begin;
    let init = tail.initialize();
    let latch = tail.latch();
    let finish = tail.finish();
    let seeds = shape.pack(tail.seed(), init).ok_or(missing)?;
    let next = shape.pack(tail.next(), latch).ok_or(missing)?;
    let begin_lane = shape.lane(tail.carrier(), begin).ok_or(missing)? as usize;
    let length_lane = shape.lane(tail.carrier(), length).ok_or(missing)?;
    if shape.u64(*seeds.get(begin_lane).ok_or(missing)?) != Some(0)
        || !shape.invariant_lane(tail, length_lane)
    {
        return Err(missing);
    }
    let (_, [seed_input]) = operands_for(
        shape,
        seeds[length_lane as usize],
        Primitive::SequenceLength,
        init,
    )
    .ok_or(missing)?;
    let public_input = shape.borrowed_row(seed_input, init).ok_or(missing)?;
    let input_port = shape
        .plan()
        .inputs()
        .iter()
        .position(|port| port.value() == public_input)
        .ok_or(missing)?;
    let n = dag
        .row_length(input_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let end = shape.packed_source(*next.get(begin_lane).ok_or(missing)?, latch);
    let end_site = shape.site(end).ok_or(missing)?;
    let end_missing = (
        end_site,
        "match block end must be the current clipped span result",
    );
    let (frame, 0) = project(shape, end).ok_or(end_missing)? else {
        return Err(end_missing);
    };
    let (_, [(interior, interior_at), (short, short_at)]) = shape
        .values_selected_by(frame, large, end_site)
        .ok_or(end_missing)?;
    let &[adjusted, first] = shape.pack(interior, interior_at).ok_or(missing)? else {
        return Err(missing);
    };
    let &[limit, uniform] = shape.pack(short, short_at).ok_or(missing)? else {
        return Err(missing);
    };
    if shape.boolean(uniform) != Some(false) {
        return Err(missing);
    }
    let limit_missing = (
        shape.site(limit).unwrap_or(short_at),
        "match block limit must clip its current remaining span",
    );
    let [from, clipped] = binary(shape, limit, Op::U64Add, short_at).ok_or((
        limit_missing.0,
        "match block requires addition from its current origin",
    ))?;
    let (minimum_guard, minimum_test, [shorter, cap]) = shape
        .boolean_selection(clipped, shape.site(limit).ok_or(limit_missing)?)
        .ok_or((limit_missing.0, "match block requires a two-arm minimum"))?;
    let (_, [(small, _), (wide, _)]) =
        shape.values_selected_by(cap, first, minimum_guard).ok_or((
            minimum_guard,
            "match block needs the actual small and wide cap alternatives",
        ))?;
    let small = shape.u64(small).ok_or(limit_missing)?;
    let maximum_span = shape.u64(wide).ok_or(limit_missing)?;
    if from != begin
        || shorter != remaining
        || binary(shape, minimum_test, Op::U64Lt, minimum_guard) != Some([remaining, cap])
        || small < threshold
        || small > maximum_span
        || maximum_span > isize::MAX as u64
    {
        return Err(limit_missing);
    }
    let search_missing = (
        shape.site(adjusted).unwrap_or(interior_at),
        "match block grid requires a positive narrowing cut or the original clipped end",
    );
    let (grid, searches) = cuts(
        shape,
        resolve,
        id,
        begin,
        limit,
        first,
        adjusted,
        interior_at,
        large,
        threshold,
        maximum_span,
    )
    .ok_or(search_missing)?;
    let finalized = branches(shape, id)
        .find_map(|(site, test)| {
            (binary(shape, test, Op::U64Eq, site) == Some([end, length])
                && shape.branch_edge_precedes(site, false, latch)
                && shape.branch_edge_precedes(site, true, finish))
            .then_some(test)
        })
        .ok_or((end_site, "match block must stop at the public input length"))?;
    // Only the short arm can cover fewer than one grid step without making an
    // interior cut. It uses the remaining public length and terminates.
    let last = dag
        .with_constant(WorkOp::SaturatingSubtract, n, 1)
        .ok_or(missing)?;
    let active_blocks = dag
        .with_constant(WorkOp::FloorDivide, last, grid)
        .ok_or(missing)?;
    let one = dag.constant(1);
    let blocks = dag.binary(WorkOp::Add, active_blocks, one).ok_or(missing)?;
    let cap = dag.constant(maximum_span);
    let block_bytes = dag.binary(WorkOp::Minimum, n, cap).ok_or(missing)?;
    let reset = cleared_tokens(
        shape,
        dag,
        tail,
        n,
        clear,
        old_tokens,
        new_tokens,
        token_lane,
        finalized,
        maximum_span,
    )
    .ok_or((
        clear,
        "match tokens must carry the exact cleared result from the current block",
    ))?;
    let stored = stored(
        shape,
        resolve,
        dag,
        id,
        tail,
        begin,
        end,
        finalized,
        public_input,
        maximum_span,
        block_bytes,
    );
    let mut geometry = Geometry {
        iteration: id,
        header: tail.header(),
        latch,
        exit: tail.exit(),
        input_port,
        input: RowFact {
            row: RowVersion {
                value: seed_input,
                at: init,
            },
            kind: CompactPortKind::U8,
            extent: RowExtent {
                exact: Some(n),
                minimum: 0,
                upper: n,
                reservation: None,
            },
        },
        begin,
        end,
        large_span: LargeSpan {
            frame,
            minimum_bytes: grid,
        },
        length,
        terminal: finalized,
        maximum_span,
        block_bytes,
        blocks,
        active_blocks,
        searches,
        stored,
        reset,
        writers: BTreeMap::new(),
        token_budget: None,
        parser_paths: None,
        dense: BTreeMap::new(),
        wide: BTreeMap::new(),
        sampled_backwards: BTreeMap::new(),
    };
    geometry.dense = tokens::dense::derive(shape, resolve, &geometry);
    geometry.wide = tokens::wide::derive(shape, resolve, &geometry);
    geometry.sampled_backwards = tokens::sampled(shape, resolve, &geometry);
    geometry.parser_paths = Some(tokens::handoff::derive(shape, resolve, &geometry));
    geometry.token_budget = token_budget(shape, dag, &geometry, n);
    geometry.writers = consumers::derive(shape, resolve, &geometry);
    Ok(geometry)
}

fn token_budget(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    geometry: &Geometry,
    input: Expr,
) -> Option<TokenBudget> {
    let paths = geometry.parser_paths.as_ref()?.as_ref().ok()?;
    let mut encoded = BTreeMap::new();
    let mut layout = None;
    let mut common = None;
    for path in &paths.alternatives {
        let Some(last) = path.last else { continue };
        for &scope in path.first.iter().chain([&last]) {
            let (append, bounds) = if let Some(backwards) = geometry.sampled_backwards.get(&scope) {
                let backwards = backwards.as_ref().ok()?;
                let range = backwards.forward_range.as_ref()?;
                (
                    backwards.appended_tokens,
                    (range.maximum_accepted, range.maximum_distance),
                )
            } else if let Some(wide) = geometry.wide.get(&scope) {
                let wide = wide.as_ref().ok()?;
                let range = &wide.forward_range;
                (
                    wide.appended_tokens,
                    (range.maximum_accepted, range.maximum_distance),
                )
            } else {
                let dense = geometry.dense.get(&scope)?.as_ref().ok()?;
                (dense.appended_tokens, dense.bounds()?)
            };
            // A continuation can inherit any preceding producer's cut.
            if common
                .replace(bounds)
                .is_some_and(|previous| previous != bounds)
            {
                return None;
            }
            if let std::collections::btree_map::Entry::Vacant(entry) = encoded.entry(scope) {
                let proof = packing::prove(shape, append.at, append.value, bounds, geometry.maximum_span)?;
                if layout.replace(proof.layout).is_some_and(|previous| previous != proof.layout) {
                    return None;
                }
                entry.insert(proof);
            }
        }
    }
    let per_block_tokens = dag.with_constant(WorkOp::FloorDivide, geometry.block_bytes, 4)?;
    let whole_call_tokens = dag.with_constant(WorkOp::FloorDivide, input, 4)?;
    let one = dag.constant(1);
    let per_block_literal_runs = dag.binary(WorkOp::Add, per_block_tokens, one)?;
    let whole_call_literal_runs = dag.binary(WorkOp::Add, whole_call_tokens, geometry.blocks)?;
    Some(TokenBudget {
        row: paths.block,
        field: paths.token_field,
        minimum_match: 4,
        maximum_match: common?.0,
        layout: layout?,
        packing: encoded,
        per_block_tokens,
        whole_call_tokens,
        per_block_literal_runs,
        whole_call_literal_runs,
    })
}

fn cuts(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    owner: u32,
    begin: Value,
    limit: Value,
    first: Value,
    end: Value,
    at: Site,
    large: Value,
    threshold: u64,
    maximum_span: u64,
) -> Option<(u64, [Boundary; 2])> {
    let (end_guard, test, _) = shape.boolean_selection(end, at)?;
    let (_, [(moved, moved_at), (no_change, _)]) = shape.values_selected_by(end, test, at)?;
    let [cut, upper] = binary(shape, test, Op::U64Lt, end_guard)?;
    let [from, delta] = binary(shape, moved, Op::U64Add, moved_at)?;
    let [steps, stride] = binary(shape, delta, Op::U64Mul, moved_at)?;
    if begin != from || cut != steps || no_change != limit {
        return None;
    }
    let [quotient, one] = binary(shape, upper, Op::U64Add, end_guard)?;
    let [sampled, grid] = binary(shape, quotient, Op::U64Div, end_guard)?;
    let [span, sample] = binary(shape, sampled, Op::U64Sub, end_guard)?;
    let grid = shape.u64(grid)?;
    let sample = shape.u64(sample)?;
    if binary(shape, span, Op::U64Sub, end_guard)? != [limit, begin]
        || shape.u64(one) != Some(1)
        || shape.u64(stride)? != grid
        || grid == 0
        || sample == 0
        || threshold < sample.checked_add(grid)?
    {
        return None;
    }
    let (guard, compare, [(earlier, earlier_at), (later, later_at)]) = branches(shape, owner)
        .find_map(|(branch, test)| {
            let [left, _] = binary(shape, test, Op::BoolNe, branch)?;
            let (guard, arms) = shape.values_selected_by(cut, test, end_guard)?;
            (left == first).then_some((guard, test, arms))
        })?;
    if !branches(shape, owner)
        .any(|(branch, test)| test == large && shape.true_edge_precedes(branch, guard))
    {
        return None;
    }
    let [_, middle] = binary(shape, compare, Op::BoolNe, guard)?;
    let half = |value, at| {
        let [base, divisor] = binary(shape, value, Op::U64Div, at)?;
        (base == upper && shape.u64(divisor) == Some(2)).then_some(())
    };
    // The upper sentinel is at least two, even at the smallest
    // clipped span. Every nonterminal cut therefore advances a full step.
    let maximum_grid = maximum_span
        .checked_sub(sample)?
        .checked_div(grid)?
        .checked_add(1)?;
    let earlier = boundary(
        shape,
        resolve,
        owner,
        begin,
        first,
        earlier,
        earlier_at,
        maximum_grid,
        |high, at| half(high, at).is_some(),
    )?;
    // The narrow activity has a bounded activation regardless of sample values.
    let checked_wide_arm = branches(shape, owner).any(|(branch, test)| {
        let Some([width, cutoff]) = binary(shape, test, Op::U64Gt, branch) else {
            return false;
        };
        binary(shape, width, Op::U64Sub, branch) == Some([limit, begin])
            && shape.u64(cutoff).is_some()
            && shape
                .values_selected_by(middle, test, guard)
                .is_some_and(|(_, [_, (unchanged, _)])| unchanged == first)
    });
    if !checked_wide_arm {
        return None;
    }
    let boundary_value = resolve.resolve(Place::value(later, later_at));
    let (last_guard, _, [(stay, _), (narrower, use_narrower)]) =
        branches(shape, owner).find_map(|(site, test)| {
            let [left, _] = binary(shape, test, Op::BoolEq, site)?;
            let (guard, arms) =
                shape.values_selected_by(boundary_value.value, test, boundary_value.at)?;
            (left == first).then_some((guard, test, arms))
        })?;
    if stay != upper
        || boundary_value.fields.len() != 0
        || !shape.branch_edge_precedes(guard, false, last_guard)
    {
        return None;
    }
    let later = boundary(
        shape,
        resolve,
        owner,
        begin,
        first,
        narrower,
        use_narrower,
        maximum_grid,
        |high, _| high == upper,
    )?;
    Some((grid, [earlier, later]))
}

fn boundary(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    owner: u32,
    begin: Value,
    uniform: Value,
    returned: Value,
    used: Site,
    maximum_grid: u64,
    valid_high: impl FnOnce(Value, Site) -> bool,
) -> Option<Boundary> {
    let place = resolve.resolve(Place::value(returned, used));
    let &(iteration, tail) = resolve.tails.get(&place.value.get())?;
    if tail.parent() != Some(owner)
        || !place.fields.is_empty()
        || !shape.definition_precedes(tail.exit(), place.at)
    {
        return None;
    }
    let init = tail.initialize();
    let &[_, from, _, high, prior] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    if from != begin
        || uniform != prior
        || !valid_high(high, init)
        || ![0, 1, 4]
            .into_iter()
            .all(|lane| shape.invariant_lane(tail, lane))
    {
        return None;
    }
    bisect(shape, iteration, tail)?;
    Some(Boundary {
        iteration,
        initialize: init,
        header: tail.header(),
        latch: tail.latch(),
        parent: owner,
        active_visits: maximum_grid.checked_next_power_of_two()?.ilog2().into(),
        terminal_visits: 1,
        result: tail.result(),
    })
}

/// With a zero low seed, the U64 interval is always ordered. Whenever
/// midpoint differs from low, either replacement halves the distance
/// (rounding up). At most 64 updates suffice even for the full U64 domain.
/// Validating a particular grid against the input is a separate obligation.
pub(super) fn bisect(shape: &Shape<'_, '_>, iteration: u32, tail: &Tail) -> Option<Value> {
    shape.tail_geometry(iteration, tail)?;
    let &[_, _, low, _, _] = shape.pack(tail.seed(), tail.initialize())? else { return None };
    if shape.u64(low) != Some(0) {
        return None;
    }
    let latch = tail.latch();
    let finish = tail.finish();
    let high = shape.packed_source(tail.returned(), finish);
    if shape.lane(tail.carrier(), high) != Some(3)
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if *source == tail.returned() && *output == tail.result())
    {
        return None;
    }
    let (actual_low, midpoint) = branches(shape, iteration).find_map(|(site, test)| {
        let [midpoint, low] = binary(shape, test, Op::U64Ne, site)?;
        let [from, half] = binary(shape, midpoint, Op::U64Add, site)?;
        let [interval, two] = binary(shape, half, Op::U64Div, site)?;
        let [upper, lower] = binary(shape, interval, Op::U64Sub, site)?;
        (shape.u64(two) == Some(2)
            && low == from
            && low == lower
            && upper == high
            && shape.lane(tail.carrier(), low) == Some(2)
            && shape.branch_edge_precedes(site, true, latch)
            && shape.branch_edge_precedes(site, false, finish))
        .then_some((low, midpoint))
    })?;
    let &[_, _, next_low, next_high, _] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let (_, lower_choice, [up, same_low]) = shape.boolean_selection(next_low, latch)?;
    let (_, upper_choice, [same_high, down]) = shape.boolean_selection(next_high, latch)?;
    if lower_choice != upper_choice
        || [up, down] != [midpoint; 2]
        || [same_low, same_high] != [actual_low, high]
    {
        return None;
    }
    Some(midpoint)
}

fn cleared_tokens(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    tail: &Tail,
    n: Expr,
    at: Site,
    old: Value,
    result: Value,
    lane: usize,
    last: Value,
    maximum_span: u64,
) -> Option<Reset> {
    let init = tail.initialize();
    let seed = *shape.pack(tail.seed(), init)?.get(lane)?;
    let (seed_at, [element, capacity]) =
        operands_for(shape, seed, Primitive::SequenceWithCapacity, init)?;
    let (frame, field) = shape.frame_projection(old)?;
    let projection = shape.site(old)?;
    if frame == tail.carrier()
        || !matches!(shape.action(projection), Action::LibraryCall { template, .. } if template.primitive() == Primitive::RecordFieldAccess)
    {
        return None;
    }
    let next = shape.pack(tail.next(), tail.latch())?;
    // The history lane is returned from the very same parser result. Its
    // type alone would also admit the previous activation's token vector.
    if !next.iter().copied().any(|value| {
        shape
            .frame_projection(value)
            .is_some_and(|(candidate, ordinal)| candidate == frame && ordinal != field)
    }) {
        return None;
    }
    let [clipped, divisor] = binary(shape, capacity, Op::U64Div, seed_at)?;
    let (length, cap, _) = shape.clipped_limit(clipped, shape.scope(seed_at), seed_at)?;
    let (_, [public]) = operands_for(shape, length, Primitive::SequenceLength, seed_at)?;
    if shape.borrowed_row(public, seed_at)?
        != shape.borrowed_row(shape.plan().inputs().first()?.value(), seed_at)?
        || shape.u64(element) != Some(0)
        || shape.u64(divisor) != Some(4)
        || cap != maximum_span
        || !branches(shape, shape.scope(at)?)
            .any(|(branch, test)| test == last && shape.branch_edge_precedes(branch, false, at))
        || !shape.definition_precedes(shape.site(old)?, at)
    {
        return None;
    }
    let cap = dag.constant(cap);
    let clipped = dag.binary(WorkOp::Minimum, n, cap)?;
    let requested = dag.with_constant(WorkOp::FloorDivide, clipped, 4)?;
    let zero = dag.constant(0);
    let extent = RowExtent {
        exact: Some(zero),
        minimum: 0,
        upper: zero,
        reservation: None,
    };
    Some(Reset {
        seed: RowFact {
            row: RowVersion {
                value: seed,
                at: seed_at,
            },
            kind: CompactPortKind::U64Row,
            extent: RowExtent {
                reservation: Some(requested),
                ..extent
            },
        },
        site: at,
        source: RowVersion { value: old, at },
        result: RowFact {
            row: RowVersion { value: result, at },
            kind: CompactPortKind::U64Row,
            extent,
        },
        block: RowVersion {
            value: frame,
            at: projection,
        },
        block_field: field,
        next_lane: lane,
    })
}

fn stored(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    outer: &Tail,
    begin: Value,
    end: Value,
    last: Value,
    loan: Value,
    maximum_span: u64,
    bytes: Expr,
) -> Option<Stored> {
    let next = shape.pack(outer.next(), outer.latch())?;
    let frame = shape.packed_source(outer.returned(), outer.finish());
    let active = next
        .iter()
        .copied()
        .find(|&value| shape.frame_projection(value) == Some((frame, 0)))?;
    let write = branches(shape, parent).find_map(|(_, test)| {
        let (_, [(value, at), _]) = shape.values_selected_by(frame, test, shape.site(active)?)?;
        let value = resolve.resolve(Place::value(value, at));
        let &(id, tail) = resolve.tails.get(&value.value.get())?;
        (tail.parent() == Some(parent)
            && value.fields.is_empty()
            && shape.definition_precedes(tail.exit(), value.at))
        .then_some((id, tail))
    })?;
    let (id, tail) = write;
    let (span, step) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| (block.iteration() == Some(id)).then_some(site as Site))
        .find_map(|span| Some((span, stored_writer::nested_step(shape, id, span)?)))?;
    let init = tail.initialize();
    let (_, flag, [yes, no]) = shape.boolean_selection(step.final_flag, init)?;
    let lane = shape.lane(outer.carrier(), step.initial_prefix)? as usize;
    if next.get(lane) != Some(&active)
        || shape.borrowed_row(step.input, init)? != loan
        || [step.begin, step.end, flag] != [begin, end, last]
        || shape.u64(yes) != Some(1)
        || shape.u64(no) != Some(0)
    {
        return None;
    }
    let chunk = dag.constant(step.chunk);
    let maximum_chunk_bytes = dag.binary(WorkOp::Minimum, bytes, chunk)?;
    let total_chunks = maximum_span.div_ceil(step.chunk);
    Some(Stored {
        iteration: id,
        span,
        headers: step.headers,
        total_chunks,
        maximum_chunk_bytes,
        maximum_header_bytes: total_chunks.checked_mul(stored_writer::MAXIMUM_HEADER_BYTES)?,
        prefix: RowVersion {
            value: step.initial_prefix,
            at: init,
        },
        result: RowVersion {
            value: step.result,
            at: step.exit,
        },
    })
}

pub(super) fn project(shape: &Shape<'_, '_>, value: Value) -> Option<(Value, usize)> {
    if let Some(owned) = shape.frame_projection(value) {
        return Some(owned);
    }
    let site = shape.site(value)?;
    let Aggregate::Observe {
        source,
        output,
        offset,
        ordinal: None,
        guards,
    } = shape.facts.scalar_aggregates().action(site as usize)?
    else {
        return None;
    };
    (guards.is_empty() && *output == value).then_some((*source, *offset))
}
