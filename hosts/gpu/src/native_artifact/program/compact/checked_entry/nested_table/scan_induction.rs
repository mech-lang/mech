//! Connect the scan's conditional skip fact to its actual production caller.
#[path = "scan_carry.rs"]
mod carry;
#[path = "scan_resources.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod resources;
use super::super::{
    Action, CompactPortKind, Loop, Op, Primitive, Tail, Value,
    latest_write::{Place, Resolver},
    shapes::Initializer,
};
use super::{Shape, Site, Step};
use mech_engine::native_artifact::NativeCollectionSource;
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Production {
    ordinary: Option<Ordinary>,
    caller: Option<Caller>,
    allocation: Option<Allocation>,
    append_budget: Option<AppendBudget>,
    rewind_header_walk: Option<RewindHeaderWalk>,
    block_carry: Option<carry::Proof>,
    entry_premises_discharged: bool,
    cursor_work: Option<CursorWork>,
    match_table_rebase: Option<super::super::scan_rebase::Proof>,
}

impl Production {
    pub(super) fn outstanding(&self) -> &'static str {
        if self.ordinary.is_none() {
            "checked packed-skip scan requires both ordinary continuation bounds"
        } else if self.caller.is_none() {
            "checked packed-skip scan requires public entry and scanned cursor transport"
        } else if self.allocation.is_none() {
            "checked packed-skip scan requires the production cache allocation"
        } else if self.append_budget.is_none() {
            "checked packed-skip scan requires strictly increasing match appends"
        } else if self.block_carry.is_none() {
            "checked packed-skip scan requires rewind checkpoint ordering and cache carry"
        } else if self
            .match_table_rebase
            .as_ref()
            .and_then(super::super::scan_rebase::Proof::resource_domain)
            .is_none()
        {
            "checked packed-skip scan requires the production match-table rebase schedule"
        } else {
            "checked packed-skip scan requires whole-entry work and heap ownership"
        }
    }

    pub(super) fn resource_facts(
        &self,
        step: &Step,
        facts: &super::super::Facts<'_>,
        frames: Option<&mech_engine::native_artifact::NativeBufferFrames>,
        scan: u32,
        members: &super::super::ResourceMembers<'_>,
    ) -> resources::scan_inventory::Inventory {
        resources::derive_inventory(self, step, facts, frames, scan, members)
    }


}

#[derive(Serialize)]
struct CursorWork {
    scan_position_lane: u32,
    public_input_lane: u32,
    advances_per_input_byte: u64,
    rewind_groups_per_input_byte: u64,
    carry_entries_per_input_byte: u64,
}

#[derive(Serialize)]
struct Ordinary {
    zero_edge: [Site; 2],
    keep_going: Site,
    position_limit: Site,
    maximum_end_lane: u32,
    pointer_limit: Site,
    exclusive_pointer_bound: u64,
    conditional_checks: [Site; 2],
    at_limit: Value,
}

#[derive(Serialize)]
struct Caller {
    #[serde(skip)]
    public_input: usize,
    outer_header: Site,
    outer_backedge: [Site; 2],
    public_minimum_length: u64,
    public_edge: [Site; 2],
    outer_position_lane: u32,
    outer_cache_lane: u32,
    outer_pointer_lane: u32,
    outer_begin_lane: u32,
    #[serde(skip)]
    scan_begin_lane: u32,
    initial_position: u64,
    initial_skip: u64,
    initial_pointer: u64,
    initial_block_begin: u64,
    maximum_end_guard: Site,
    maximum_end_range_test: u64,
    maximum_end_extension: u64,
    reentry_uses_tail_next_position: bool,
    reentry_checks_length: Site,
}

#[derive(Serialize)]
struct Allocation {
    range_end: Value,
    input_length: Value,
    position_cap: u64,
    records_per_position: u64,
    capacity_cap: u64,
    first_fixed_length: u64,
    maximum_product: u64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    triangular_bound: bool,
    initializer: Initializer,
}

#[derive(Serialize)]
struct AppendBudget {
    short: Site,
    long: Site,
    long_backedge: [Site; 2],
    strict_length_test: Site,
    search_guard: Site,
    initial_best_length: u64,
    maximum_length: u64,
    maximum_match_records: u64,
    maximum_header_records: u64,
    maximum_fresh_advance: u64,
    maximum_skipped_advance: u64,
    fixed_fresh_reserved_endpoint: u64,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    step: &Step,
) -> Option<Production> {
    let transition = step.skip_transition.as_ref()?;
    let read = step.cache_read.as_ref()?;
    let write = step.header_write.as_ref()?;
    let cache_lane = write.returned_cache_lane?;
    let resolve = Resolver::new(shape);
    let ordinary = ordinary(
        shape,
        &resolve,
        id,
        tail,
        step,
        write.returned_pointer,
        transition.edge,
    );
    let caller = ordinary.as_ref().and_then(|ordinary| {
        caller(
            shape,
            &resolve,
            id,
            tail,
            step,
            cache_lane,
            read.previous_pointer_lane,
            ordinary,
        )
    });
    let allocation = caller
        .as_ref()
        .and_then(|caller| allocation(shape, tail, caller, step));
    let append_budget =
        ordinary
            .as_ref()
            .zip(allocation.as_ref())
            .and_then(|(ordinary, allocation)| {
                append_budget(
                    shape,
                    &resolve,
                    id,
                    step,
                    ordinary,
                    allocation,
                    transition.maximum_count,
                )
            });
    let rewind_header_walk = append_budget
        .as_ref()
        .and_then(|append| rewind_header_walk(shape, id, tail, step, append));
    let block_carry = ordinary
        .as_ref()
        .zip(caller.as_ref())
        .zip(rewind_header_walk.as_ref())
        .and_then(|((ordinary, caller), rewind)| {
            carry::derive(shape, &resolve, tail, step, ordinary, caller, rewind)
        });
    // Each collection advances the same scanned cursor before returning or
    // recursing. A checkpoint is made in the current collection, so rewind
    // suffixes from different collections do not overlap in scanned positions.
    let cursor_work = block_carry
        .as_ref()
        .zip(append_budget.as_ref())
        .map(|(_, append)| CursorWork {
            scan_position_lane: step.cursor_lane,
            public_input_lane: step.input_lane,
            advances_per_input_byte: 1,
            rewind_groups_per_input_byte: 1,
            carry_entries_per_input_byte: append.maximum_fresh_advance,
        });
    let entry_premises_discharged = cursor_work.is_some();
    let match_table_rebase = entry_premises_discharged
        .then(|| {
            super::super::scan_rebase::derive(
                shape,
                id,
                tail,
                step.cursor,
                step.remaining,
                step.input_lane,
            )
        })
        .flatten();
    Some(Production {
        ordinary,
        caller,
        allocation,
        append_budget,
        rewind_header_walk,
        block_carry,
        entry_premises_discharged,
        cursor_work,
        match_table_rebase,
    })
}

fn ordinary(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
    step: &Step,
    next_pointer: Value,
    nonzero: [Site; 2],
) -> Option<Ordinary> {
    let (skip_zero, _, _) = shape.branch(nonzero[0])?;
    let (keep_going, keep) = branches(shape, Some(id)).find_map(|(site, test, _, _)| {
        shape
            .true_edge_precedes(site, tail.latch())
            .then_some((site, test))
    })?;
    if !branches(shape, Some(id)).any(|(site, test, _, _)| {
        test == keep && shape.branch_edge_precedes(site, false, tail.finish())
    }) {
        return None;
    }
    let selected = resolve.resolve(Place::value(keep, keep_going));
    let (branch, [(when_zero, zero_at), (when_nonzero, nonzero_at)]) =
        shape.values_selected_by(selected.value, skip_zero, selected.at)?;
    let (_, _, zero) = shape.branch(branch)?;
    let (position_limit, maximum_end_lane, pointer_limit, threshold, outside) =
        super::outputs_in_scope(shape, id).find_map(|(site, test)| {
            let (_, &[position_test, pointer_test]) = shape.primitive(test, Op::BoolOr)? else {
                return None;
            };
            let (position_at, &[position, end]) = shape.primitive(position_test, Op::U64Ge)? else {
                return None;
            };
            let (pointer_at, &[pointer, cap]) = shape.primitive(pointer_test, Op::U64Ge)? else {
                return None;
            };
            let lane = shape.lane(tail.carrier(), end)?;
            let threshold = shape.u64(cap)?;
            (shape.packed_source(position, position_at) == step.next_cursor
                && shape.packed_source(pointer, pointer_at) == next_pointer
                && shape.invariant_lane(tail, lane)
                && threshold > 0
                && shape.definition_precedes(position_at, site)
                && shape.definition_precedes(pointer_at, site)
                && shape.true_edge_precedes(branch, site))
            .then_some((position_at, lane, pointer_at, threshold, test))
        })?;
    let nonzero_keep = resolve.resolve(selected.copy_from(when_nonzero, nonzero_at));
    if !nonzero_keep.fields.is_empty() || shape.boolean(nonzero_keep.value) != Some(true) {
        return None;
    }
    let zero_keep = resolve.resolve(selected.copy_from(when_zero, zero_at));
    let alternatives = resolve.copies(&zero_keep)?;
    let [_, _] = alternatives.as_slice() else {
        return None;
    };
    let mut checks = [None; 2];
    for (check, alternative) in checks.iter_mut().zip(alternatives) {
        let choice = resolve.resolve(alternative);
        if !choice.fields.is_empty() {
            return None;
        }
        if implies_inside(shape, choice.value, choice.at, outside) {
            *check = shape.site(choice.value);
        } else if shape.boolean(choice.value) == Some(true) {
            *check = branches(shape, Some(id)).find_map(|(site, test, _, _)| {
                (shape.true_edge_precedes(site, choice.at)
                    && implies_inside(shape, test, site, outside))
                .then_some(site)
            });
        }
        check.as_ref()?;
    }
    Some(Ordinary {
        zero_edge: [branch, zero],
        keep_going,
        position_limit,
        maximum_end_lane,
        pointer_limit,
        exclusive_pointer_bound: threshold,
        conditional_checks: [checks[0]?, checks[1]?],
        at_limit: outside,
    })
}

fn implies_inside(shape: &Shape<'_, '_>, test: Value, at: Site, outside: Value) -> bool {
    let mut pending = vec![(test, at)];
    let mut seen = std::collections::BTreeSet::new();
    while let Some((test, at)) = pending.pop() {
        if !seen.insert((test.get(), at)) {
            continue;
        }
        if operands(shape, test, Op::BoolNot, at) == Some(&[outside])
            && shape
                .site(outside)
                .is_some_and(|site| shape.definition_precedes(site, at))
        {
            return true;
        }
        if let Some(values) = operands(shape, test, Op::BoolAnd, at) {
            let Some(site) = shape.site(test) else {
                continue;
            };
            pending.extend(values.iter().copied().map(|value| (value, site)));
        }
    }
    false
}

fn caller(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
    step: &Step,
    cache_lane: usize,
    pointer_lane: u32,
    ordinary: &Ordinary,
) -> Option<Caller> {
    let parent_id = tail.parent()?;
    let Loop::Tail(parent) = shape.plan().iterations().get(parent_id as usize)? else {
        return None;
    };
    if parent.parent().is_some() {
        return None;
    }
    shape.tail_geometry(id, tail)?;
    shape.tail_geometry(parent_id, parent)?;
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    let outer_seed = shape.pack(parent.seed(), parent.initialize())?;
    let outer_next = shape.pack(parent.next(), parent.latch())?;
    let outer_lane = |child_lane| shape.lane(parent.carrier(), seed[child_lane as usize]);
    let input_lane = outer_lane(step.input_lane)?;
    let position = outer_lane(step.cursor_lane)?;
    let cache = outer_lane(cache_lane as u32)?;
    let pointer = outer_lane(pointer_lane)?;
    let input = outer_seed[input_lane as usize];
    let public_input = shape
        .plan()
        .inputs()
        .iter()
        .position(|port| port.value() == input)?;
    if !shape.invariant_lane(parent, input_lane)
        || shape.u64(seed[step.skip_lane as usize]) != Some(0)
        || shape.u64(outer_seed[position as usize]) != Some(0)
        || shape.u64(outer_seed[pointer as usize]) != Some(0)
    {
        return None;
    }
    let public_edge = branches(shape, None).find_map(|(site, test, no, _)| {
        let &[length, seven] = operands(shape, test, Op::U64Le, site)? else {
            return None;
        };
        (shape.u64(seven) == Some(7)
            && sequence_length(shape, length, site) == Some(input)
            && shape.branch_edge_precedes(site, false, parent.initialize()))
        .then_some([site, no])
    })?;
    let (guard, test, [input_length, extended]) =
        shape.boolean_selection(seed[ordinary.maximum_end_lane as usize], tail.initialize())?;
    let &[remaining, range] = operands(shape, test, Op::U64Lt, guard)? else {
        return None;
    };
    let &[length, begin] = operands(shape, remaining, Op::U64Sub, guard)? else {
        return None;
    };
    let (extension_at, &[same_begin, addition]) = shape.primitive(extended, Op::U64Add)? else {
        return None;
    };
    let (range, addition) = (shape.u64(range)?, shape.u64(addition)?);
    let begin_lane = shape.lane(parent.carrier(), begin)?;
    let [scan_begin]: [u32; 1] = seed
        .iter()
        .enumerate()
        .filter_map(|(lane, &value)| (value == begin).then_some(lane as u32))
        .collect::<Vec<_>>()
        .as_slice()
        .try_into()
        .ok()?;

    if length != input_length
        || sequence_length(shape, length, guard) != Some(seed[step.input_lane as usize])
        || same_begin != begin
        || addition > range
        || !shape.branch_edge_precedes(guard, false, extension_at)
        || !shape.invariant_lane(tail, scan_begin)
        || shape.u64(outer_seed[begin_lane as usize]) != Some(0)
    {
        return None;
    }

    let next_position = outer_next[position as usize];
    let returned = resolve.resolve(Place::value(next_position, parent.latch()));
    let [position_field] = returned.fields.as_slice() else {
        return None;
    };
    if returned.value != tail.result()
        || !step.returned_cursor_fields.contains(position_field)
        || !shape.definition_precedes(tail.exit(), returned.at)
    {
        return None;
    }
    let reentry_checks_length =
        branches(shape, Some(parent_id)).find_map(|(site, test, _, _)| {
            let &[next, length] = operands(shape, test, Op::U64Eq, site)? else {
                return None;
            };
            (next == next_position
                && sequence_length(shape, length, site) == Some(seed[step.input_lane as usize])
                && shape.branch_edge_precedes(site, false, parent.latch()))
            .then_some(site)
        })?;
    // When begin <= p < N, the false arm of N-begin < range
    // guarantees begin+addition <= N. The later-caller proof still owes
    // that begin ordering and the cache/rewind state at every activation.
    Some(Caller {
        public_input,
        outer_header: parent.header(),
        outer_backedge: [parent.latch(), parent.header()],
        public_minimum_length: 8,
        public_edge,
        outer_position_lane: position,
        outer_cache_lane: cache,
        outer_pointer_lane: pointer,
        outer_begin_lane: begin_lane,
        scan_begin_lane: scan_begin,
        initial_position: 0,
        initial_skip: 0,
        initial_pointer: 0,
        initial_block_begin: 0,
        maximum_end_guard: guard,
        maximum_end_range_test: range,
        maximum_end_extension: addition,
        reentry_uses_tail_next_position: true,
        reentry_checks_length,
    })
}

// Match the optional tighter capacity against the same clamped position
// count as the linear allocation. The shape describes T(p) = 1 + p*(p-1)/2.
fn triangular_allocation(
    shape: &Shape<'_, '_>,
    end: Value,
    at: Site,
) -> Option<(Value, Value)> {
    let (site, condition, [linear, triangular]) = shape.boolean_selection(end, at)?;
    if operands(shape, condition, Op::U64Lt, site) != Some(&[linear, triangular]) {
        return None;
    }
    let (add, &[half, one]) = shape.primitive(triangular, Op::U64WrappingAdd)? else {
        return None;
    };
    let &[product, shift] = operands(shape, half, Op::U64ShrWrap, add)? else {
        return None;
    };
    let (multiply, &[positions, previous]) = shape.primitive(product, Op::U64WrappingMul)? else {
        return None;
    };
    let &[same, decrement] = operands(shape, previous, Op::U64WrappingSub, multiply)? else {
        return None;
    };
    (positions == same
        && [one, shift, decrement].map(|value| shape.u64(value)) == [Some(1); 3]
        && shape.definition_precedes(add, site))
    .then_some((linear, positions))
}

fn allocation(
    shape: &Shape<'_, '_>,
    tail: &Tail,
    caller: &Caller,
    step: &Step,
) -> Option<Allocation> {
    let Loop::Tail(parent) = shape.plan().iterations().get(tail.parent()? as usize)? else {
        return None;
    };
    let init = parent.initialize();
    let seed = shape.pack(parent.seed(), init)?;
    // Check the allocation that produced the selected cache. A shape
    // conversion can expose a fixed row through the open recursive port.
    let (row, at) = shape.row_input(seed[caller.outer_cache_lane as usize], init, parent.parent())?;
    let collection = shape
        .plan()
        .collections()
        .iter()
        .position(|builder| builder.output() == row)?;
    let builder = &shape.plan().collections()[collection];
    let &[generator] = builder.generators() else {
        return None;
    };
    let Loop::Collection(cursor) = &shape.plan().iterations()[generator as usize] else {
        return None;
    };
    let NativeCollectionSource::U64Range(range) = cursor.source() else {
        return None;
    };
    let end = range.operands()[1];
    let (linear, triangular_positions) = triangular_allocation(shape, end, range.prepare())
        .map_or((end, None), |(linear, positions)| (linear, Some(positions)));
    let (outer_guard, compare, [cap, product]) = shape.boolean_selection(linear, range.prepare())?;
    let (product_at, &[positions, chunk]) = shape.primitive(product, Op::U64WrappingMul)? else {
        return None;
    };
    let (inner_guard, test, [length, position_cap]) =
        shape.boolean_selection(positions, product_at)?;
    let collection_seed = shape.pack(tail.seed(), tail.initialize())?;
    let input_lane = shape.lane(parent.carrier(), collection_seed[step.input_lane as usize])?;
    if operands(shape, compare, Op::U64Lt, outer_guard) != Some(&[cap, product])
        || operands(shape, test, Op::U64Lt, inner_guard) != Some(&[length, position_cap])
        || sequence_length(shape, length, inner_guard) != Some(seed[input_lane as usize])
        || !shape.definition_precedes(product_at, outer_guard)
    {
        return None;
    }
    let (position_cap, chunk, cap) = (shape.u64(position_cap)?, shape.u64(chunk)?, shape.u64(cap)?);
    // AppendBudget below checks the record stride and the exact last
    // reachable pointer against these same source allocation operands.
    if position_cap == 0
        || chunk == 0
        || cap == 0
        || triangular_positions.is_some_and(|value| value != positions)
    {
        return None;
    }
    if triangular_positions.is_some() {
        // Both bounds refer to this scan with lengths at most N - cursor.
        // The clamped count keeps multiplication below the wrapping limit.
        step.match_lengths.as_ref()?;
        let product = position_cap.checked_mul(position_cap.checked_sub(1)?)?;
        let triangle_at_clamp = (product / 2).checked_add(1)?;
        if triangle_at_clamp < cap {
            return None;
        }
    }
    let maximum_product = position_cap.checked_mul(chunk)?;
    let first_fixed_length = cap.div_ceil(chunk);
    if first_fixed_length > position_cap {
        return None;
    }
    let mut initializer =
        shape.bounded_zero_row(collection, CompactPortKind::U32Row, None, at, end, cap)?;
    initializer.open_row = (at != init).then_some(at);
    if initializer.yields != cap || initializer.filter_sites.contains(&0) {
        return None;
    }
    Some(Allocation {
        range_end: end,
        input_length: length,
        position_cap,
        records_per_position: chunk,
        capacity_cap: cap,
        first_fixed_length,
        maximum_product,
        triangular_bound: triangular_positions.is_some(),
        initializer,
    })
}

fn append_budget(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    step: &Step,
    ordinary: &Ordinary,
    allocation: &Allocation,
    maximum_skip: u64,
) -> Option<AppendBudget> {
    let latest = step.latest_write.as_ref()?;
    let packing = step.packing.as_ref()?;
    let (search_id, search) = latest.child_tails.iter().copied().next().and_then(|id| {
        let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
            return None;
        };
        Some((id, tail))
    })?;
    if latest.child_tails.len() != 1 || search.parent() != Some(id) || latest.writes.len() != 2 {
        return None;
    }
    shape.tail_geometry(search_id, search)?;
    let (&short, short_write) = latest
        .writes
        .iter()
        .find(|(site, _)| shape.scope(**site) == Some(id))?;
    let (&long, long_write) = latest
        .writes
        .iter()
        .find(|(site, _)| shape.scope(**site) == Some(search_id))?;
    let initial_best_length = shape.u64(short_write.length)?;
    if initial_best_length != 3 {
        return None;
    }
    let search_gate = |at| {
        branches(shape, Some(id)).find_map(|(site, condition, _, _)| {
            (condition == packing.searching
                && shape
                    .site(condition)
                    .is_some_and(|at| shape.definition_precedes(at, site))
                && shape.true_edge_precedes(site, at))
            .then_some(site)
        })
    };
    let search_guard = search_gate(search.initialize())?;
    search_gate(short)?;

    let extended = long_write.length;
    let (record, strict_length_test, best_lane, best) =
        branches(shape, Some(search_id)).find_map(|(site, test, _, _)| {
            let &[_, improves] = operands(shape, test, Op::BoolAnd, site)? else {
                return None;
            };
            let (at, &[length, best]) = shape.primitive(improves, Op::U64Gt)? else {
                return None;
            };
            let lane = shape.lane(search.carrier(), best)?;
            (length == extended
                && shape.true_edge_precedes(site, long)
                && shape.definition_precedes(at, shape.site(test)?))
            .then_some((test, at, lane, best))
        })?;
    let seed = shape.pack(search.seed(), search.initialize())?;
    if shape.u64(*seed.get(best_lane as usize)?) != Some(initial_best_length) {
        return None;
    }
    let (active, _) = shape.rank_guard(search_id, search)?;
    let active_test = branches(shape, Some(search_id)).find_map(|(site, test, _, _)| {
        let &[rank, _] = operands(shape, test, Op::U64Lt, site)? else {
            return None;
        };
        (rank == active && shape.true_edge_precedes(site, long)).then_some(test)
    })?;

    let next = shape.pack(search.next(), search.latch())?[best_lane as usize];
    let mut pending = vec![Place::value(next, search.latch())];
    let mut has_transition = false;
    let mut seen = std::collections::BTreeSet::new();
    while let Some(choice) = pending.pop() {
        let use_at = choice.at;
        let choice = resolve.resolve(choice);
        if !seen.insert((choice.value.get(), choice.at, use_at, choice.fields.clone())) {
            continue;
        }
        if choice.fields.is_empty() {
            if let Some((_, [(updated, _), (unchanged, _)])) =
                shape.values_selected_by(choice.value, record, choice.at)
            {
                if updated != extended || unchanged != best {
                    return None;
                }
                has_transition = true;
                continue;
            }
        }
        if choice.value == search.carrier() && choice.fields == [best_lane as usize] {
            let no_search_step = branches(shape, Some(search_id)).any(|(site, test, _, _)| {
                test == active_test && shape.branch_edge_precedes(site, false, use_at)
            });
            if !no_search_step {
                return None;
            }
        } else {
            pending.extend(resolve.copies(&choice)?);
        }
    }
    if !has_transition {
        return None;
    }
    let maximum_length = step.limit_cap;
    let maximum_match_records = maximum_length
        .checked_sub(initial_best_length)?
        .checked_add(1)?;
    let maximum_fresh_advance = maximum_match_records.checked_add(1)?;
    let fixed_fresh_reserved_endpoint = ordinary
        .exclusive_pointer_bound
        .checked_sub(1)?
        .checked_add(maximum_fresh_advance)?
        .checked_add(maximum_skip)?;
    if maximum_fresh_advance != allocation.records_per_position
        || fixed_fresh_reserved_endpoint != allocation.capacity_cap
    {
        return None;
    }

    // Latest-write analysis pairs each row replacement with the one-based
    // pointer advance leading to the carried row. There is one short record
    // and a bounded sequence of strict improvements. A skip adds one header.
    // Below the split the product covers each position. Above it, a fresh
    // iteration reserves all of its writes and skipped headers at once.
    Some(AppendBudget {
        short,
        long,
        long_backedge: [search.latch(), search.header()],
        strict_length_test,
        search_guard,
        initial_best_length,
        maximum_length,
        maximum_match_records,
        maximum_header_records: 1,
        maximum_fresh_advance,
        maximum_skipped_advance: 1,
        fixed_fresh_reserved_endpoint,
    })
}

#[derive(Serialize)]
struct RewindHeaderWalk {
    header: Site,
    backedge: [Site; 2],
    entry_arguments: Site,
    header_write: Site,
    header_read: Site,
    match_count_mask: u64,
    maximum_match_count: u64,
    terminal_preserves_pointer: bool,
    requires_checkpoint_within_header_suffix: bool,
}

fn rewind_header_walk(
    shape: &Shape<'_, '_>,
    scan_id: u32,
    scan: &Tail,
    step: &Step,
    append: &AppendBudget,
) -> Option<RewindHeaderWalk> {
    let read = step.cache_read.as_ref()?;
    let header = step.header_write.as_ref()?;
    let Action::LibraryCall { operands: args, .. } = shape.action(header.site) else {
        return None;
    };
    let &[cache, word, _] = args.as_ref() else {
        return None;
    };
    if cache != read.cache {
        return None;
    }
    let &[counted] = operands(shape, word, Op::U64ToU32, header.site)? else {
        return None;
    };
    let &[bits, mask] = operands(shape, counted, Op::U64BitAnd, header.site)? else {
        return None;
    };
    let &[records, upper] = operands(shape, bits, Op::U64BitOr, header.site)? else {
        return None;
    };
    let &[count, count_mask] = operands(shape, records, Op::U64BitAnd, header.site)? else {
        return None;
    };
    let &[_, shift] = operands(shape, upper, Op::U64ShlWrap, header.site)? else {
        return None;
    };
    let &[advanced, previous] = operands(shape, count, Op::U64WrappingSub, header.site)? else {
        return None;
    };
    let count_mask = shape.u64(count_mask)?;
    if shape.u64(mask) != Some(u64::from(u32::MAX))
        || count_mask != u64::from(u16::MAX)
        || shape.u64(shift) != Some(u64::from(u16::BITS))
        || advanced != read.read_pointer
        || shape.lane(scan.carrier(), previous) != Some(read.previous_pointer_lane)
        || append.maximum_match_records > count_mask
    {
        return None;
    }

    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .find_map(|(id, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            if tail.parent() != Some(scan_id) {
                return None;
            }
            let init = tail.initialize();
            let &[seed_row, seed_end, count] = shape.pack(tail.seed(), init)? else {
                return None;
            };
            let &[position, _] = operands(shape, count, Op::U64Sub, init)? else {
                return None;
            };
            if shape.packed_source(position, init) != step.next_cursor
                || shape.packed_source(seed_row, init) != header.row
                || shape.packed_source(seed_end, init) != header.returned_pointer
            {
                return None;
            }
            let id = id as u32;
            shape.tail_geometry(id, tail)?;
            let &[row, chosen, next] = shape.pack(tail.next(), tail.latch())? else {
                return None;
            };
            let (predicate_at, &[rank, delta]) = shape.primitive(next, Op::U64Sub)? else {
                return None;
            };
            let (branch, checked_rank, zero, previous, unchanged) = branches(shape, Some(id))
                .find_map(|(site, test, _, _)| {
                    let &[checked_rank, zero] = operands(shape, test, Op::U64Ne, site)? else {
                        return None;
                    };
                    let (branch, [(previous, _), (unchanged, _)]) =
                        shape.values_selected_by(chosen, test, tail.latch())?;
                    Some((branch, checked_rank, zero, previous, unchanged))
                })?;
            if shape.lane(tail.carrier(), row) != Some(0)
                || shape.lane(tail.carrier(), unchanged) != Some(1)
                || shape.lane(tail.carrier(), rank) != Some(2)
                || checked_rank != rank
                || shape.u64(delta) != Some(1)
                || shape.u64(zero) != Some(0)
                || shape.packed_source(tail.returned(), tail.finish()) != chosen
                || !branches(shape, Some(id)).any(|(site, test, _, _)| {
                    operands(shape, test, Op::U64Ne, site) == Some(&[rank, zero])
                        && shape.true_edge_precedes(site, predicate_at)
                        && shape.true_edge_precedes(site, tail.latch())
                })
                || !branches(shape, Some(id)).any(|(site, test, _, _)| {
                    operands(shape, test, Op::U64Ne, site) == Some(&[rank, zero])
                        && shape.branch_edge_precedes(site, false, tail.finish())
                })
            {
                return None;
            }
            let (header_sub, &[header_index, amount]) = shape.primitive(previous, Op::U64Sub)?
            else {
                return None;
            };
            let &[wide, mask] = operands(shape, amount, Op::U64BitAnd, header_sub)? else {
                return None;
            };
            let (widen, &[word]) = shape.primitive(wide, Op::U32ToU64)? else {
                return None;
            };
            let (read_row, index, header_read) = shape.guarded_u32(word, widen)?;
            let (_, test, [last, start]) = shape.boolean_selection(header_index, header_read)?;
            let (last_at, &[pointer, one]) = shape.primitive(last, Op::U64Sub)? else {
                return None;
            };
            let test_at = shape.site(test)?;
            if shape.u64(mask) != Some(count_mask)
                || read_row != row
                || index != header_index
                || pointer != unchanged
                || start != unchanged
                || shape.u64(one) != Some(1)
                || operands(shape, test, Op::U64Ne, last_at) != Some(&[rank, zero])
                || !shape.definition_precedes(test_at, header_read)
                || !shape.true_edge_precedes(branch, header_read)
            {
                return None;
            }
            if shape
                .plan()
                .blocks()
                .iter()
                .enumerate()
                .any(|(site, block)| {
                    let Action::LibraryCall { template, .. } = block.action() else {
                        return false;
                    };
                    block.iteration() == Some(id)
                        && site as Site != header_read
                        && matches!(
                            template.primitive(),
                            Primitive::MatrixScalarAccess | Primitive::MatrixIndexedReplace
                        )
                })
            {
                return None;
            }
            Some(RewindHeaderWalk {
                header: tail.header(),
                backedge: [tail.latch(), tail.header()],
                entry_arguments: init,
                header_write: header.site,
                header_read,
                match_count_mask: count_mask,
                maximum_match_count: append.maximum_match_records,
                terminal_preserves_pointer: true,
                requires_checkpoint_within_header_suffix: true,
            })
        })
}

fn branches<'a>(
    shape: &'a Shape<'_, '_>,
    scope: Option<u32>,
) -> impl Iterator<Item = (Site, Value, Site, Site)> + 'a {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(move |(site, block)| {
            if block.iteration() != scope {
                return None;
            }
            let site = site as Site;
            let (test, no, yes) = shape.branch(site)?;
            Some((site, test, no, yes))
        })
}

fn operands<'p>(shape: &Shape<'_, 'p>, value: Value, op: Op, at: Site) -> Option<&'p [Value]> {
    let (site, args) = shape.primitive(value, op)?;
    shape.definition_precedes(site, at).then_some(args)
}

fn sequence_length(shape: &Shape<'_, '_>, length: Value, at: Site) -> Option<Value> {
    let site = shape.site(length)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    let &[input] = operands.as_ref() else {
        return None;
    };
    (template.primitive() == Primitive::SequenceLength
        && *output == length
        && shape.definition_precedes(site, at))
    .then_some(input)
}
