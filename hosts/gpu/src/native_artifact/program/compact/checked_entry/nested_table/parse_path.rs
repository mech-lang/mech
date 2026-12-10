//! Count one backward step and one node append per byte of a collected block.
use super::{
    Action, CollectedBlock, CompactPortKind, Kind, Loop, Op, Place, Primitive, Production, Resolver,
    RowVersion, Scalar, Shape, Site, SourceValue as Value, Step, Tail, binary, binds, parse_passes, scan_rows,
    scan_values::Transport,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    backedge: [Site; 2],
    remaining_lane: usize,
    block_length: Site,
    active_test: Site,
    decrement: Site,
    pub(super) block_cap: u64,
    maximum_visits: u64,
    pub(super) passes_per_block: u64,
    pub(super) cache: Cache,
    pub(super) nodes: Nodes,
    outer_nodes: OuterNodes,
}

#[derive(Serialize)]
struct OuterNodes {
    backedge: [Site; 2],
    lane: u32,
    initial: RowVersion,
    planner_result: RowVersion,
    carried: RowVersion,
}

#[derive(Serialize)]
pub(super) struct Nodes {
    pub(super) capacity: Site,
    pub(super) clear: Site,
    pub(super) prefix: Site,
    pub(super) append: Site,
    pub(super) prefix_elements: u64,
    pub(super) returned: Site,
    #[serde(skip)]
    pub(super) current: Value,
}

#[derive(Serialize)]
pub(super) struct Cache {
    row_field: usize,
    end_field: usize,
    pointer_lane: usize,
    header_index: Site,
    pub(super) header_read: Site,
    pub(super) match_count: Value,
    pub(super) match_scope: u32,
    preceding_pointer: Site,
    #[serde(skip)]
    pub(super) row: Value,
    #[serde(skip)]
    pub(super) header: Value,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    scan: u32,
    production: &Production,
    step: &Step,
    pass: &parse_passes::Proof,
) -> Option<Proof> {
    if pass.path_scope() != id {
        return None;
    }
    let parent_id = tail.parent()?;
    let Loop::Tail(parent) = shape.plan().iterations().get(parent_id as usize)? else {
        return None;
    };
    let caller = production.caller.as_ref()?;
    let carry = production.block_carry.as_ref()?;
    production.cursor_work.as_ref()?;
    let interval = CollectedBlock::derive(shape, parent, scan, caller, carry.block_end_field())?;
    let parent_seed = shape.pack(parent.seed(), parent.initialize())?;
    let length = *parent_seed.get(pass.length_lane as usize)?;
    let block_length = interval.length(shape, length, parent.initialize())?;

    let block_cap = CollectedBlock::maximum_length(caller, step)?;

    shape.tail_geometry(id, tail)?;
    let init = tail.initialize();
    let latch = tail.latch();
    let &[prefix, rank_seed, pointer_seed, cache_seed, costs, slots] =
        shape.pack(tail.seed(), init)?
    else {
        return None;
    };
    let &[next_nodes, next_rank, next_pointer, _, _, _] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [node_lane, remaining_lane, pointer_lane, cache_lane] = [0, 1, 2, 3];
    let carrier = tail.carrier();
    let (step_frame, node_field) = shape.frame_projection(next_nodes)?;
    let (rank_frame, rank_field) = shape.frame_projection(next_rank)?;
    let (pointer_frame, pointer_field) = shape.frame_projection(next_pointer)?;
    if rank_frame != step_frame
        || pointer_frame != step_frame
        || [node_field, rank_field, pointer_field] != [0, 1, 2]
        || shape.lane(parent.carrier(), rank_seed) != Some(pass.length_lane)
        || !shape.invariant_lane(parent, pass.length_lane)
        || !(cache_lane..6).all(|invariant| shape.invariant_lane(tail, invariant as u32))
        || scan_rows::kind(shape, cache_seed) != Some(CompactPortKind::U32Row)
        || scan_rows::kind(shape, costs) != Some(CompactPortKind::U32Row)
        || scan_rows::kind(shape, slots) != Some(CompactPortKind::U8)
    {
        return None;
    }
    let (active_test, active, rank) =
        super::super::branches(shape, Some(id)).find_map(|(site, predicate, _, _)| {
            let [rank, zero] = binary(shape, predicate, Op::U64Ne, site)?;
            (shape.lane(carrier, rank) == Some(remaining_lane as u32) && shape.u64(zero) == Some(0))
                .then_some((site, predicate, rank))
        })?;
    let (_, [(updated, update_at), (unchanged, unchanged_at)]) =
        shape.values_selected_by(step_frame, active, shape.site(next_nodes)?)?;
    let &[old_nodes, same_rank, pointer] = shape.pack(unchanged, unchanged_at)? else {
        return None;
    };
    let &[appended, advanced, pointer_update] = shape.pack(updated, update_at)? else {
        return None;
    };
    let (decrement, &[before, one]) = shape.primitive(advanced, Op::U64WrappingSub)? else {
        return None;
    };
    let terminal = super::super::branches(shape, Some(id)).any(|(site, predicate, _, _)| {
        predicate == active && shape.branch_edge_precedes(site, false, tail.finish())
    });
    let reenter = super::super::branches(shape, Some(id)).any(|(site, predicate, _, _)| {
        predicate == active && shape.true_edge_precedes(site, latch)
    });
    if !terminal
        || !reenter
        || !shape.true_edge_precedes(active_test, decrement)
        || !shape.definition_precedes(decrement, update_at)
        || before != rank
        || same_rank != rank
        || shape.u64(one) != Some(1)
        || shape.lane(carrier, old_nodes) != Some(node_lane as u32)
        || shape.lane(carrier, pointer) != Some(pointer_lane as u32)
        || shape.packed_source(tail.returned(), tail.finish()) != old_nodes
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output })
            if (*source, *output) == (tail.returned(), tail.result()))
    {
        return None;
    }
    let (append, [from, entry]) =
        parse_passes::call(shape, appended, Primitive::SequenceAppend, update_at)?;
    if from != old_nodes
        || !shape.true_edge_precedes(active_test, append)
        || shape.kind(entry) != Some(Kind::U64)
        || scan_rows::kind(shape, appended) != Some(CompactPortKind::U64Row)
        || !only_node_append(shape, id, append)
    {
        return None;
    }
    let (prefix_at, [cleared, _, _, count]) =
        parse_passes::call(shape, prefix, Primitive::SequenceAppendSublist, init)?;
    let (clear, [before_clear]) =
        parse_passes::call(shape, cleared, Primitive::SequenceClear, prefix_at)?;
    let prefix_elements = shape.u64(count)?;
    block_cap.checked_add(prefix_elements)?;
    if shape.lane(parent.carrier(), before_clear) != Some(pass.node_lane()) {
        return None;
    }
    // The seed has P initialized nodes and L remaining bytes. The backedge
    // extends the row once and decrements the rank, giving initialized
    // length P + (L - remaining) and a terminal row of P + L.
    let capacity = node_capacity(
        shape,
        before_clear,
        clear,
        prefix,
        appended,
        caller.public_input,
        block_cap,
        prefix_elements,
    )?;
    let outer_nodes = outer_nodes(shape, parent, pass, capacity, caller.outer_backedge)?;
    let [row_field, end_field] = carry.cache_fields();
    let cache = cache_transport(
        shape,
        id,
        tail,
        parent,
        &interval,
        [row_field, end_field],
        cache_seed,
        pointer_seed,
        pointer,
        pointer_lane,
        pointer_update,
        update_at,
        active_test,
    )?;
    Some(Proof {
        backedge: [latch, tail.header()],
        remaining_lane,
        block_length,
        active_test,
        decrement,
        block_cap,
        maximum_visits: block_cap.checked_add(1)?,
        passes_per_block: pass.maximum,
        cache,
        nodes: Nodes {
            capacity,
            clear,
            prefix: prefix_at,
            append,
            prefix_elements,
            returned: tail.exit(),
            current: old_nodes,
        },
        outer_nodes,
    })
}

fn outer_nodes(
    shape: &Shape<'_, '_>,
    planner: &Tail,
    pass: &parse_passes::Proof,
    capacity: Site,
    backedge: [Site; 2],
) -> Option<OuterNodes> {
    let id = planner.parent()?;
    let Loop::Tail(outer) = shape.plan().iterations().get(id as usize)? else {
        return None;
    };
    shape.tail_geometry(id, outer)?;
    if backedge != [outer.latch(), outer.header()] {
        return None;
    }
    let input = *shape
        .pack(planner.seed(), planner.initialize())?
        .get(pass.node_lane() as usize)?;
    let lane = shape.lane(outer.carrier(), input)?;
    let seed = *shape.pack(outer.seed(), outer.initialize())?.get(lane as usize)?;
    let initial = shape.packed_source(seed, outer.initialize());
    if shape.site(initial) != Some(capacity) {
        return None;
    }

    // The pass checks both returned arms use the current node row at
    // selected.nodes. The enclosing block must carry that exact projection.
    let carried = *shape.pack(outer.next(), outer.latch())?.get(lane as usize)?;
    let source = Resolver::new(shape).resolve(Place::value(carried, outer.latch()));
    if source.value != planner.result()
        || source.fields != [0, 0]
        || !shape.definition_precedes(planner.exit(), source.at)
    {
        return None;
    }
    Some(OuterNodes {
        backedge,
        lane,
        initial: RowVersion { value: initial, at: capacity },
        planner_result: RowVersion { value: source.value, at: planner.exit() },
        carried: RowVersion { value: carried, at: shape.site(carried)? },
    })
}

fn only_node_append(shape: &Shape<'_, '_>, id: u32, append: Site) -> bool {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .all(|(site, block)| {
            let site = site as Site;
            if site == append
                || !shape.facts.lexical_ancestor(Some(id), block.iteration())
                || shape.facts.is_reachable(site) != Ok(true)
            {
                return true;
            }
            let Action::LibraryCall {
                template, output, ..
            } = block.action()
            else {
                return true;
            };
            if scan_rows::kind(shape, *output) != Some(CompactPortKind::U64Row) {
                return true;
            }
            matches!(
                template.primitive(),
                Primitive::CompositePack(_) | Primitive::RecordFieldAccess
            )
        })
}

fn node_capacity(
    shape: &Shape<'_, '_>,
    before_clear: Value,
    at: Site,
    prefix: Value,
    appended: Value,
    input: usize,
    block_cap: u64,
    prefix_elements: u64,
) -> Option<Site> {
    let values = Transport::new(shape);
    let is_path =
        |place: &Place| place.fields.is_empty() && [prefix, appended].contains(&place.value);
    let sources = values.sources_until(Place::value(before_clear, at), is_path, |_| Some(()))?;
    let mut capacity = None;
    for source in sources.iter().filter(|source| !is_path(source)) {
        if !source.fields.is_empty() {
            return None;
        }
        let (site, [element, amount]) = parse_passes::call(
            shape,
            source.value,
            Primitive::SequenceWithCapacity,
            source.at,
        )?;
        let (add, &[bounded, extra]) = shape.primitive(amount, Op::U64WrappingAdd)? else {
            return None;
        };
        let (bound, compare, [length, cap]) = shape.boolean_selection(bounded, add)?;
        let (_, [row]) = parse_passes::call(shape, length, Primitive::SequenceLength, bound)?;
        if shape.u64(element) != Some(0)
            || scan_rows::kind(shape, source.value) != Some(CompactPortKind::U64Row)
            || shape.u64(extra) != Some(prefix_elements)
            || !values.available(add, site)
            || row != shape.plan().inputs().get(input)?.value()
            || shape.u64(cap) != Some(block_cap)
            || binary(shape, compare, Op::U64Lt, bound) != Some([length, cap])
            || capacity.is_some_and(|other| site != other)
        {
            return None;
        }
        capacity = Some(site);
    }
    capacity
}

fn cache_transport(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    parent: &Tail,
    interval: &CollectedBlock<'_>,
    [row_field, end_field]: [usize; 2],
    cache_seed: Value,
    pointer_seed: Value,
    pointer: Value,
    pointer_lane: usize,
    pointer_update: Value,
    update_at: Site,
    active: Site,
) -> Option<Cache> {
    let values = Transport::new(shape);
    let seed = shape.pack(parent.seed(), parent.initialize())?;
    for (value, field) in [(cache_seed, row_field), (pointer_seed, end_field)] {
        let lane = shape.lane(parent.carrier(), value)?;
        if !shape.invariant_lane(parent, lane)
            || !binds(
                &values,
                *seed.get(lane as usize)?,
                parent.initialize(),
                interval.scanner.result(),
                field,
            )
        {
            return None;
        }
    }
    let (projection, [result, _]) = parse_passes::call(
        shape,
        pointer_update,
        Primitive::RecordFieldAccess,
        update_at,
    )?;
    let (match_scope, matches) =
        shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(child, cycle)| {
                let Loop::Tail(matches) = cycle else {
                    return None;
                };
                (matches.parent() == Some(id) && matches.result() == result)
                    .then_some((child as u32, matches))
            })?;
    let child_init = matches.initialize();
    let (seed_at, [_, fields]) =
        parse_passes::call(shape, matches.seed(), Primitive::EnumPack, child_init)?;
    let &[first, _, _, _] = shape.pack(fields, seed_at)? else {
        return None;
    };
    let [header, match_count] = binary(shape, first, Op::U64WrappingSub, seed_at)?;
    let (header_index, &[old, one]) = shape.primitive(header, Op::U64WrappingSub)? else {
        return None;
    };
    let count_at = shape.site(match_count)?;
    let [word, mask] = binary(shape, match_count, Op::U64BitAnd, seed_at)?;
    let widen = shape.site(word)?;
    let (_, &[raw]) = shape.primitive(word, Op::U32ToU64)? else {
        return None;
    };
    let (row, index, header_read) = shape.guarded_u32(raw, widen)?;
    let &[best, item, preceding] = shape.pack(matches.returned(), matches.finish())? else {
        return None;
    };
    let preceding_pointer = shape.site(preceding)?;
    // A U64 selector of this typed three-field record observes its only
    // U64 field. Both boundaries use the same header and record count.
    // A separate cache invariant must show that the count belongs to a
    // live group and that subtracting it stays inside the current buffer.
    if !values.available(matches.exit(), projection)
        || !values.available(header_index, child_init)
        || !shape.true_edge_precedes(active, header_index)
        || !values.available(widen, count_at)
        || old != pointer
        || shape.u64(one) != Some(1)
        || shape.u64(mask) != Some(u64::from(u16::MAX))
        || shape.lane(tail.carrier(), row) != Some(3)
        || index != header
        || shape.kind(best) != Some(Kind::U32)
        || shape.kind(item) != Some(Kind::U32)
        || shape.kind(preceding) != Some(Kind::U64)
        || shape.kind(pointer_update) != Some(Kind::U64)
        || !values.available(preceding_pointer, matches.finish())
        || binary(shape, preceding, Op::U64WrappingSub, matches.finish())
            != Some([header, match_count])
    {
        return None;
    }
    Some(Cache {
        row_field,
        end_field,
        pointer_lane,
        header_index,
        header_read,
        match_count,
        match_scope,
        preceding_pointer,
        row,
        header,
    })
}
