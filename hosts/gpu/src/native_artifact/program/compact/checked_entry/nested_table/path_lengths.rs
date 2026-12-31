//! Count the increasing length rank across the records of one cache group.
use super::{
    Action, CompactPortKind, Kind, Op, Primitive, Shape, Site, SourceValue as Value, Tail, binary,
    guarded_read, parse_passes, parse_path,
    path_matches::{self, EnumCycle, payload_field},
    scan_rows,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    backedge: [Site; 2],
    try_entry: Site,
    done_entry: Site,
    rank_guard: Site,
    rank_increment: Site,
    match_length_check: Site,
    match_length_read: Site,
    selection: [Site; 2],
    #[serde(skip)]
    pub(super) candidate: Candidate,
    maximum_count: u64,
    maximum_group_records: u64,
    pub(super) maximum_group_visits: u64,
    pub(super) window: Window,
}

#[derive(Serialize)]
pub(super) struct Window {
    pub(super) read: Site,
    selector: Site,
    current_length: Site,
    pub(super) match_length: Site,
    minimum_match_length: u64,
    pub(super) maximum_match_length: u64,
    pub(super) minimum_nodes: u64,
    pub(super) maximum_selector: u64,
}

pub(super) struct Candidate {
    pub(super) cost: Value,
    pub(super) item: Value,
    pub(super) cost_at: Site,
    pub(super) item_at: Site,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    group: &path_matches::Proof,
    path: &parse_path::Proof,
) -> Option<Proof> {
    let clip = &group.lengths;
    if clip.iteration != id || tail.parent() != Some(path.cache.match_scope) {
        return None;
    }
    let cycle = EnumCycle::derive(shape, id, tail)?;
    let &[initial, _, _] = cycle.seed else {
        return None;
    };
    let (step, &[next_rank, next_best, next_item]) = cycle.advance else {
        return None;
    };
    let (stop, &[stopped, best, item]) = cycle.stop else {
        return None;
    };
    let &[returned_best, returned_item, returned_rank] = cycle.returned else {
        return None;
    };
    let (increment, &[rank, one]) = shape.primitive(next_rank, Op::U64WrappingAdd)? else {
        return None;
    };
    let (guard, test) =
        super::super::branches(shape, Some(id)).find_map(|(site, predicate, _, _)| {
            (binary(shape, predicate, Op::U64Lt, site) == Some([rank, clip.rank_limit])
                && shape.true_edge_precedes(site, increment))
            .then_some((site, predicate))
        })?;
    let carrier = tail.carrier();
    let finish = tail.finish();
    if initial != clip.rank_start
        || shape.u64(one) != Some(1)
        || shape.kind(rank) != Some(Kind::U64)
        || !shape.definition_precedes(increment, step)
        || !payload_field(shape, carrier, cycle.try_tag, 0, rank, guard)
        || !payload_field(shape, carrier, cycle.try_tag, 0, stopped, stop)
        || !payload_field(shape, carrier, cycle.try_tag, 1, best, stop)
        || !payload_field(shape, carrier, cycle.try_tag, 2, item, stop)
        || !payload_field(shape, carrier, cycle.done_tag, 1, returned_best, finish)
        || !payload_field(shape, carrier, cycle.done_tag, 2, returned_item, finish)
        || !payload_field(shape, carrier, cycle.done_tag, 0, returned_rank, finish)
    {
        return None;
    }
    let aggregates = shape.facts.scalar_aggregates();
    let [try_entry, done_entry] = cycle.routes(shape, id, tail, guard, test, aggregates)?;
    let (selection, candidate) = current_choice(shape, &cycle, tail, next_best, next_item)?;
    let window = node_window(shape, id, guard, rank, clip, path)?;
    let maximum_group_records = group.maximum_records();
    // A group seeds the rank at zero. Every record passes the current
    // child's returned rank to the next call. Every active visit consumes
    // one unit of the shared clipped budget; each record adds two terminal
    // visits, including a record whose limit was already exhausted.
    let maximum_group_visits = maximum_group_records
        .checked_mul(2)?
        .checked_add(clip.maximum_count)?;
    Some(Proof {
        backedge: [tail.latch(), tail.header()],
        try_entry,
        done_entry,
        rank_guard: guard,
        rank_increment: increment,
        match_length_check: clip.check,
        match_length_read: group.record_reads[1],
        selection,
        candidate,
        maximum_count: clip.maximum_count,
        maximum_group_records,
        maximum_group_visits,
        window,
    })
}

fn current_choice(
    shape: &Shape<'_, '_>,
    cycle: &EnumCycle<'_>,
    tail: &Tail,
    next_best: Value,
    next_item: Value,
) -> Option<([Site; 2], Candidate)> {
    let step = cycle.advance.0;
    let (choose_best, better, [cost, old_best]) = shape.boolean_selection(next_best, step)?;
    let (choose_item, same_test, [_, old_item]) = shape.boolean_selection(next_item, step)?;
    let (_, [(new_item, item_at), _]) = shape.values_selected_by(next_item, same_test, step)?;
    let [candidate, comparison_best] = binary(shape, better, Op::U32Lt, choose_best)?;
    if cost != candidate
        || !payload_field(
            shape,
            tail.carrier(),
            cycle.try_tag,
            1,
            old_best,
            choose_best,
        )
        || old_best != comparison_best
        || !payload_field(
            shape,
            tail.carrier(),
            cycle.try_tag,
            2,
            old_item,
            choose_item,
        )
        || binary(shape, same_test, Op::U32Lt, choose_item) != Some([cost, comparison_best])
    {
        return None;
    }
    Some((
        [choose_best, choose_item],
        Candidate {
            cost,
            item: new_item,
            cost_at: choose_best,
            item_at,
        },
    ))
}

fn node_window(
    shape: &Shape<'_, '_>,
    id: u32,
    active: Site,
    rank: Value,
    clip: &path_matches::Lengths,
    path: &parse_path::Proof,
) -> Option<Window> {
    let mut node_reads = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
                return None;
            }
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                return None;
            };
            let &[row, selector] = operands.as_ref() else {
                return None;
            };
            (template.primitive() == Primitive::MatrixScalarAccess
                && shape.kind(*output) == Some(Kind::U64)
                && scan_rows::kind(shape, row) == Some(CompactPortKind::U64Row))
            .then_some((site, row, selector))
        });
    let (read, row, selector) = node_reads.next()?;
    if node_reads.next().is_some() || !shape.true_edge_precedes(active, read) {
        return None;
    }
    let nodes = path.nodes.current;
    if shape.packed_source(row, read) != nodes {
        return None;
    }
    let (one_based, &[relative, one]) = shape.primitive(selector, Op::U64WrappingAdd)? else {
        return None;
    };
    if shape.u64(one) != Some(1) || !shape.definition_precedes(one_based, read) {
        return None;
    }
    let relative = shape.packed_source(relative, one_based);
    let (index, &[extent, length]) = shape.primitive(relative, Op::U64WrappingSub)? else {
        return None;
    };
    let (current_length, [current]) =
        parse_passes::call(shape, extent, Primitive::SequenceLength, index)?;
    let match_length = shape.site(length)?;
    let [position, base] = binary(shape, length, Op::U64WrappingAdd, index)?;
    let minimum_match_length = shape.u64(base)?;
    let maximum_match_length = clip
        .maximum_count
        .checked_sub(1)?
        .checked_add(minimum_match_length)?;
    let minimum_nodes = path.nodes.prefix_elements;
    if current != nodes
        || position != rank
        || minimum_match_length != clip.minimum_length
        || maximum_match_length > minimum_nodes
        || !shape.definition_precedes(index, one_based)
        || guarded_read(shape, read, row, selector).is_none()
    {
        return None;
    }
    // Before the append the active byte has at most prefix + block_cap - 1
    // nodes. The active length is k + base, with 0 < length <= prefix. Thus
    // the one-based selector length(nodes) - length + 1 is initialized.
    let maximum_selector = minimum_nodes
        .checked_add(path.block_cap)?
        .checked_sub(minimum_match_length)?;
    Some(Window {
        read,
        selector: one_based,
        current_length,
        match_length,
        minimum_match_length,
        maximum_match_length,
        minimum_nodes,
        maximum_selector,
    })
}
