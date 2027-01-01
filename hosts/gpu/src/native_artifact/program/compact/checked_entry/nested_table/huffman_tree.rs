//! Check the two monotone queues of an in-place packed Huffman tree.
use super::{
    Action, Loop, Missing, Op, Primitive, Tail, Value,
    latest_write::{Place, Resolver},
    phase_gather, phase_sort,
    shapes::{Shape, Site},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const ENTRY: &str =
    "checked Huffman tree requires a sorted initialized row and a guarded used count";
const QUEUES: &str = "checked Huffman tree requires the two-queue merge guards and cursor advances";
const ROW: &str = "checked Huffman tree requires the guarded reads and exact tree row updates";
const ORDINAL_BITS: u64 = 10;
const LOW: u64 = (1 << ORDINAL_BITS) - 1;
const HIGH: u64 = u32::MAX as u64 ^ LOW;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    sort: u32,
    pub(super) gather: u32,
    minimum_used: u64,
    pub(super) initialized_lengths: Vec<u64>,
    pub(super) used: Value,
    ordinal_upper_bounds: Vec<u64>,
    pub(super) visits: Vec<u64>,
    maximum_active_merges: Vec<u64>,
    maximum_reads_per_merge: usize,
    maximum_writes_per_merge: usize,
    root: &'static str,
    terminal_visits: u64,
    terminal_reads: u64,
    terminal_writes: u64,
    pub(super) writes: BTreeSet<Site>,
    pub(super) read_sites: BTreeSet<Site>,
    copy_bytes_by_phase: Vec<u64>,
    pub(super) copy_bytes: u64,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    gathers: &BTreeMap<u32, Result<phase_gather::Proof, Missing>>,
    sorts: &BTreeMap<u32, phase_sort::Proof>,
) -> BTreeMap<u32, Result<Proof, Missing>> {
    if sorts.is_empty() {
        return BTreeMap::new();
    }
    let resolve = Resolver::new(shape);
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            let [row, leaf, branch, built, last] = shape.pack(tail.seed(), tail.initialize())?
            else {
                return None;
            };
            let (subtract, &[used, one]) = shape.primitive(*last, Op::U64Sub)? else {
                return None;
            };
            if [leaf, branch, built]
                .into_iter()
                .any(|&seed| shape.u64(seed) != Some(0))
                || shape.u64(one) != Some(1)
                || !shape.definition_precedes(subtract, tail.initialize())
                || !gathers.values().any(|gather| {
                    gather
                        .as_ref()
                        .is_ok_and(|g| Some(g.phase) == tail.parent())
                })
            {
                return None;
            }
            let id = id as u32;
            Some((
                id,
                prove(shape, &resolve, id, tail, *row, used, sorts, gathers),
            ))
        })
        .collect()
}

fn sorted_input(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    tail: &Tail,
    row: Value,
    used: Value,
    sorts: &BTreeMap<u32, phase_sort::Proof>,
) -> Option<(u32, u32)> {
    let init = tail.initialize();
    let guarded = shape.plan().blocks().iter().enumerate().any(|(site, _)| {
        let site = site as Site;
        let Some((predicate, _, _)) = shape.branch(site) else {
            return false;
        };
        scalar(shape, predicate, Op::U64Lt, site).is_some_and(|args| {
            matches!(args, &[value, minimum] if value == used && shape.u64(minimum) == Some(2))
                && shape.branch_edge_precedes(site, false, init)
        })
    });
    if !guarded {
        return None;
    }

    let row = resolve.resolve(Place::value(row, init));
    let used = resolve.resolve(Place::value(used, init));
    let alternatives = if row.value == used.value && row.fields == [0] && used.fields == [1] {
        // Empty dispatch and gathered/sorted dispatch join in a single pack.
        resolve
            .copies(&row)?
            .into_iter()
            .map(|arm| {
                let count = Place::field(arm.value, 1, arm.at);
                (resolve.resolve(arm), resolve.resolve(count))
            })
            .collect()
    } else {
        vec![(row, used)]
    };
    let mut result = None;
    for (row, used) in alternatives {
        if used.fields.is_empty() && shape.u64(used.value).is_some_and(|count| count < 2) {
            continue;
        }
        let &(sort, sorted) = resolve.tails.get(&row.value.get())?;
        let &(gather, gathered) = resolve.tails.get(&used.value.get())?;
        let proof = sorts.get(&sort)?;
        if !row.fields.is_empty()
            || used.fields != [1]
            || sorted.parent() != tail.parent()
            || gathered.parent() != tail.parent()
            || !shape.definition_precedes(sorted.exit(), row.at)
            || !shape.definition_precedes(gathered.exit(), used.at)
            || !proof.preserves_ordinals
            || gather != proof.gather
            || result
                .replace((sort, gather))
                .is_some_and(|old| old != (sort, gather))
        {
            return None;
        }
    }
    result
}

fn prove(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
    seed_row: Value,
    used: Value,
    sorts: &BTreeMap<u32, phase_sort::Proof>,
    gathers: &BTreeMap<u32, Result<phase_gather::Proof, Missing>>,
) -> Result<Proof, Missing> {
    let header = tail.header();
    let entry = (header, ENTRY);
    let (sort, gather) = sorted_input(shape, resolve, tail, seed_row, used, sorts).ok_or(entry)?;
    let gathered = gathers
        .get(&gather)
        .and_then(|g| g.as_ref().ok())
        .ok_or(entry)?;
    if gathered.ordinal_bits != ORDINAL_BITS
        || !gathered.symbols.iter().all(|&n| (2..=LOW + 1).contains(&n))
    {
        return Err(entry);
    }
    queues(shape, id, tail, QueueInput {
        sort, gather, used, lengths: gathered.symbols.clone(), copy_bytes: gathered.copy_bytes,
    })
}

/// A sorted row can have additional initialized workspace after the
/// active alphabet. Only the logical prefix may enter the merge queues.
pub(super) struct QueueInput {
    pub(super) sort: u32,
    pub(super) gather: u32,
    pub(super) used: Value,
    pub(super) lengths: Vec<u64>,
    pub(super) copy_bytes: u64,
}

pub(super) fn queues(
    shape: &Shape<'_, '_>, id: u32, tail: &Tail, input: QueueInput,
) -> Result<Proof, Missing> {
    let header = tail.header();
    let queues = (header, QUEUES);
    let row_error = (header, ROW);
    let QueueInput { sort, gather, used, lengths, copy_bytes } = input;
    shape.tail_geometry(id, tail).ok_or(queues)?;
    if shape
        .plan()
        .iterations()
        .iter()
        .any(|cycle| cycle.as_ref().parent() == Some(id))
    {
        return Err(queues);
    }

    let &[next_row, next_leaf, next_branch, next_built, last] =
        shape.pack(tail.next(), tail.latch()).ok_or(queues)?
    else {
        return Err(queues);
    };
    let (frame, _) = shape.frame_projection(next_row).ok_or(row_error)?;
    for (lane, value) in [next_row, next_leaf, next_branch, next_built]
        .into_iter()
        .enumerate()
    {
        if shape.frame_projection(value) != Some((frame, lane))
            || !shape.definition_precedes(shape.site(value).ok_or(queues)?, tail.latch())
        {
            return Err(queues);
        }
    }
    if shape.lane(tail.carrier(), last) != Some(4)
        || shape.packed_source(tail.returned(), tail.finish()) != next_row
    {
        return Err(row_error);
    }

    let (active, built) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, _)| {
            let site = site as Site;
            let (test, _, _) = shape.branch(site)?;
            let &[built, cap] = scalar(shape, test, Op::U64Lt, site)? else {
                return None;
            };
            (cap == last
                && shape.lane(tail.carrier(), built) == Some(3)
                && shape.true_edge_precedes(site, tail.latch()))
            .then_some((test, built))
        })
        .ok_or(queues)?;
    if !shape.plan().blocks().iter().enumerate().any(|(site, _)| {
        let site = site as Site;
        shape
            .branch(site)
            .is_some_and(|(test, _, _)| test == active)
            && shape.branch_edge_precedes(site, false, tail.finish())
    }) {
        return Err(queues);
    }

    let (body, [(updated, update_at), (idle, idle_at)]) = shape
        .values_selected_by(frame, active, shape.site(next_row).ok_or(row_error)?)
        .ok_or(row_error)?;
    let &[row, leaf, branch, same_built] = shape.pack(idle, idle_at).ok_or(row_error)? else {
        return Err(row_error);
    };
    for (lane, value) in [row, leaf, branch, same_built].into_iter().enumerate() {
        if shape.lane(tail.carrier(), value) != Some(lane as u32) {
            return Err(row_error);
        }
    }
    let &[updated, leaf_next, branch_next, built_next] =
        shape.pack(updated, update_at).ok_or(row_error)?
    else {
        return Err(row_error);
    };
    if same_built != built || !add_is(shape, built_next, built, 1, update_at) {
        return Err(queues);
    }

    let (next_write, second, combined, selector) =
        replacement(shape, updated, update_at).ok_or(row_error)?;
    let (_, two_branches, _) = shape
        .boolean_selection(second, next_write)
        .ok_or(row_error)?;
    let (second_guard, [(second_changed, second_at), (first, _)]) = shape
        .values_selected_by(second, two_branches, next_write)
        .ok_or(row_error)?;
    let (second_write, second_input, parent_next, second_selector) =
        replacement(shape, second_changed, second_at).ok_or(row_error)?;
    let (_, two_leaves, _) = shape
        .boolean_selection(first, second_guard)
        .ok_or(row_error)?;
    let (first_guard, [(unchanged, _), (first_changed, first_at)]) = shape
        .values_selected_by(first, two_leaves, second_guard)
        .ok_or(row_error)?;
    let (first_write, first_input, parent_first, first_selector) =
        replacement(shape, first_changed, first_at).ok_or(row_error)?;
    let second_ordinal = add_left(shape, second_selector, 1, second_write).ok_or(row_error)?;
    if unchanged != row
        || first_input != row
        || second_input != first
        || !add_is(shape, first_selector, branch, 1, first_write)
        || !add_is(shape, second_ordinal, branch, 1, second_write)
        || !add_is(shape, selector, built, 1, next_write)
        || !shape.branch_edge_precedes(first_guard, false, first_write)
        || !shape.true_edge_precedes(second_guard, second_write)
    {
        return Err(row_error);
    }

    let [parent, first_symbol] =
        binary(shape, parent_first, Op::U64BitOr, first_write).ok_or(row_error)?;
    let [same_parent, second_symbol] =
        binary(shape, parent_next, Op::U64BitOr, second_write).ok_or(row_error)?;
    let [rank, bits] = binary(shape, parent, Op::U64ShlWrap, first_write).ok_or(row_error)?;
    if rank != built || shape.u64(bits) != Some(ORDINAL_BITS) || same_parent != parent {
        return Err(row_error);
    }
    let [frequency, preserved] =
        binary(shape, combined, Op::U64BitOr, next_write).ok_or(row_error)?;
    let (root_row, root_ordinal, root_read) =
        masked_read(shape, preserved, LOW, next_write).ok_or(row_error)?;
    let (branch_row, branch_ordinal, branch_read) =
        masked_read(shape, first_symbol, LOW, first_write).ok_or(row_error)?;
    let (next_branch_row, next_branch_ordinal, next_branch_read) =
        masked_read(shape, second_symbol, LOW, second_write).ok_or(row_error)?;
    if root_row != second
        || root_ordinal != built
        || branch_row != row
        || branch_ordinal != branch
        || next_branch_row != row
        || !add_is(shape, next_branch_ordinal, branch, 1, next_branch_read)
    {
        return Err(row_error);
    }

    let [leaf_room, choice] = binary(shape, two_leaves, Op::BoolAnd, first_guard).ok_or(queues)?;
    let [next_leaf_ordinal, leaf_end] =
        binary(shape, leaf_room, Op::U64Le, first_guard).ok_or(queues)?;
    let [no_branches, leaf_priority] =
        binary(shape, choice, Op::BoolOr, first_guard).ok_or(queues)?;
    let [excluded, branch_case] =
        binary(shape, two_branches, Op::BoolAnd, second_guard).ok_or(queues)?;
    let [branch_room, choice] =
        binary(shape, branch_case, Op::BoolAnd, second_guard).ok_or(queues)?;
    let [second_branch_ordinal, branch_end] =
        binary(shape, branch_room, Op::U64Le, second_guard).ok_or(queues)?;
    let [no_leaves, branch_priority] =
        binary(shape, choice, Op::BoolOr, second_guard).ok_or(queues)?;
    let [fi1, fb] = binary(shape, leaf_priority, Op::U64Le, first_guard).ok_or(queues)?;
    let [fb1, fi] = binary(shape, branch_priority, Op::U64Lt, second_guard).ok_or(queues)?;
    if leaf_end != last
        || branch_end != built
        || !add_is(shape, next_leaf_ordinal, leaf, 1, first_guard)
        || !add_is(shape, second_branch_ordinal, branch, 2, second_guard)
        || scalar(shape, no_branches, Op::U64Eq, first_guard) != Some(&[branch, built])
        || scalar(shape, no_leaves, Op::U64Gt, second_guard) != Some(&[leaf, last])
        || scalar(shape, excluded, Op::BoolNot, second_guard) != Some(&[two_leaves])
    {
        return Err(queues);
    }

    let (leaf_row, leaf_ordinal, leaf_read) =
        masked_read(shape, fi, HIGH, second_guard).ok_or(row_error)?;
    let (next_leaf_row, next_leaf_ordinal, next_leaf_read) =
        masked_read(shape, fi1, HIGH, first_guard).ok_or(row_error)?;
    if leaf_row != row
        || leaf_ordinal != leaf
        || next_leaf_row != row
        || !add_is(shape, next_leaf_ordinal, leaf, 1, next_leaf_read)
        || masked_read(shape, fb, HIGH, first_guard) != Some((row, branch, branch_read))
        || masked_read(shape, fb1, HIGH, second_guard)
            != Some((row, next_branch_ordinal, next_branch_read))
    {
        return Err(row_error);
    }

    let select = |value, predicate, at| {
        shape
            .values_selected_by(value, predicate, at)
            .map(|(_, arms)| arms)
    };
    let [(leaf_idle, _), (leaf_moving, leaf_at)] =
        select(leaf_next, two_branches, update_at).ok_or(queues)?;
    let [(leaf_two, leaf_two_at), (leaf_one, leaf_one_at)] =
        select(leaf_moving, two_leaves, leaf_at).ok_or(queues)?;
    let [(branch_idle, _), (branch_moving, branch_at)] =
        select(branch_next, two_leaves, update_at).ok_or(queues)?;
    let [(branch_two, branch_two_at), (branch_one, branch_one_at)] =
        select(branch_moving, two_branches, branch_at).ok_or(queues)?;
    let [(sum_leaves, leaves_at), (other_sum, sum_at)] =
        select(frequency, two_leaves, next_write).ok_or(queues)?;
    let [(sum_branches, branches_at), (mixed, mixed_at)] =
        select(other_sum, two_branches, sum_at).ok_or(queues)?;
    if leaf_idle != leaf
        || branch_idle != branch
        || !add_is(shape, leaf_two, leaf, 2, leaf_two_at)
        || !add_is(shape, leaf_one, leaf, 1, leaf_one_at)
        || !add_is(shape, branch_two, branch, 2, branch_two_at)
        || !add_is(shape, branch_one, branch, 1, branch_one_at)
        || scalar(shape, sum_leaves, Op::U64WrappingAdd, leaves_at) != Some(&[fi, fi1])
        || scalar(shape, sum_branches, Op::U64WrappingAdd, branches_at) != Some(&[fb, fb1])
        || scalar(shape, mixed, Op::U64WrappingAdd, mixed_at) != Some(&[fi, fb])
    {
        return Err(queues);
    }

    let reads = BTreeSet::from([
        leaf_read,
        next_leaf_read,
        branch_read,
        next_branch_read,
        root_read,
    ]);
    let writes = BTreeSet::from([first_write, second_write, next_write]);
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if shape.scope(site) != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
            continue;
        }
        if let Action::LibraryCall { template, .. } = block.action() {
            let accounted = match template.primitive() {
                Primitive::MatrixScalarAccess => reads.contains(&site),
                Primitive::MatrixIndexedReplace => writes.contains(&site),
                _ => continue,
            };
            if !accounted || !shape.true_edge_precedes(body, site) {
                return Err((site, ROW));
            }
        }
    }

    // l + q = 2b initially and after each case. With b < k-1 the
    // queues contain k-b >= 2 children. If q=b, the two-leaf guard
    // holds. If l=k, the two-branch guard holds. Excluding both thus
    // gives the two mixed-case selectors. Branch writes are below b;
    // the root write at b preserves that slot's symbol bits as well.
    let initialized_lengths = lengths;
    let maximum_active_merges: Vec<_> = initialized_lengths.iter().map(|n| n - 1).collect();
    let copy_bytes_by_phase = if initialized_lengths.len() == 1 {
        vec![copy_bytes]
    } else {
        initialized_lengths.iter().map(|n| n * 4).collect()
    };
    // The final active rank is k-2, even though the terminal cursor is k-1.
    Ok(Proof {
        header,
        backedge: [tail.latch(), header],
        sort,
        gather,
        minimum_used: 2,
        ordinal_upper_bounds: maximum_active_merges.clone(),
        visits: initialized_lengths.clone(),
        initialized_lengths,
        used,
        maximum_active_merges,
        maximum_reads_per_merge: reads.len(),
        maximum_writes_per_merge: writes.len(),
        root: "used - 2",
        terminal_visits: 1,
        terminal_reads: 0,
        terminal_writes: 0,
        writes,
        read_sites: reads,
        copy_bytes_by_phase,
        copy_bytes,
    })
}

pub(super) fn scalar<'p>(shape: &Shape<'_, 'p>, value: Value, op: Op, at: Site) -> Option<&'p [Value]> {
    let (site, args) = shape.primitive(value, op)?;
    shape.definition_precedes(site, at).then_some(args)
}

pub(super) fn binary(shape: &Shape<'_, '_>, value: Value, op: Op, at: Site) -> Option<[Value; 2]> {
    scalar(shape, value, op, at)?.try_into().ok()
}

pub(super) fn add_left(shape: &Shape<'_, '_>, value: Value, delta: u64, at: Site) -> Option<Value> {
    let [input, amount] = binary(shape, value, Op::U64Add, at)
        .or_else(|| binary(shape, value, Op::U64WrappingAdd, at))?;
    (shape.u64(amount) == Some(delta)).then_some(input)
}

pub(super) fn add_is(shape: &Shape<'_, '_>, value: Value, input: Value, delta: u64, at: Site) -> bool {
    add_left(shape, value, delta, at) == Some(input)
}

pub(super) fn replacement(
    shape: &Shape<'_, '_>,
    updated: Value,
    at: Site,
) -> Option<(Site, Value, Value, Value)> {
    let site = shape.site(updated)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    let &[row, word, selector] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != Primitive::MatrixIndexedReplace
        || *output != updated
        || !shape.definition_precedes(site, at)
    {
        return None;
    }
    let [masked] = scalar(shape, word, Op::U64ToU32, site)? else {
        return None;
    };
    let [combined, mask] = binary(shape, *masked, Op::U64BitAnd, site)?;
    (shape.u64(mask) == Some(u64::from(u32::MAX))).then_some((site, row, combined, selector))
}

pub(super) fn masked_read(
    shape: &Shape<'_, '_>,
    value: Value,
    mask: u64,
    at: Site,
) -> Option<(Value, Value, Site)> {
    let (mask_site, &[widened, bits]) = shape.primitive(value, Op::U64BitAnd)? else {
        return None;
    };
    let (widen, &[word]) = shape.primitive(widened, Op::U32ToU64)? else {
        return None;
    };
    if shape.u64(bits) != Some(mask)
        || !shape.definition_precedes(mask_site, at)
        || !shape.definition_precedes(widen, mask_site)
    {
        return None;
    }
    shape.guarded_u32(word, widen)
}
