//! Bound the descending tree walk and the search for a length to split.
use super::{
    Action, CompactPortKind, Kind, Loop, Missing, Op, Primitive, Tail, Value, huffman_tree,
    huffman_tree::{add_is, add_left, binary, replacement, scalar},
    latest_write::{Place, Resolver},
    phases,
    shapes::{Initializer, Shape, Site},
};
use mech_engine::native_artifact::NativeCollectionSource;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const PACKED: u64 = 10;
const SYMBOL: u64 = (1 << PACKED) - 1;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    tree: u32,
    pub(super) visits: Vec<u64>,
    depth_limits: Vec<u64>,
    maximum_active_visits: Vec<u64>,
    terminal_visits: u64,
    maximum_slots: Vec<u64>,
    pub(super) clamp: Clamp,
    pub(super) initializer: Initializer,
    pub(super) initializer_visits: Vec<u64>,
    pub(super) writes: [(Site, u64, u64); 5],
    read_sites: BTreeSet<Site>,
}

#[derive(Serialize)]
pub(super) struct Clamp {
    pub(super) tail: u32,
    backedge: [Site; 2],
    pub(super) maximum_visits: u64,
    read: Site,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    trees: &BTreeMap<u32, Result<huffman_tree::Proof, Missing>>,
) -> BTreeMap<u32, Proof> {
    if trees.is_empty() {
        return BTreeMap::new();
    }
    let resolver = Resolver::new(shape);
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            let phase = phases.get(&tail.parent()?)?.as_ref().ok()?;
            prove(shape, &resolver, id as u32, tail, phase, trees).map(|proof| (id as u32, proof))
        })
        .collect()
}

fn initialized_counts(
    shape: &Shape<'_, '_>,
    scope: Option<u32>,
    counts: Value,
    at: Site,
    maximum: Value,
    largest: u64,
) -> Option<(Initializer, Site)> {
    let (first_write, row, two, selector) = write_u64(shape, counts, at)?;
    let [one, unit] = binary(shape, selector, Op::U64WrappingAdd, first_write)?;
    if shape.u64(two) != Some(2) || shape.u64(one) != Some(1) || shape.u64(unit) != Some(1) {
        return None;
    }
    let id = shape
        .plan()
        .collections()
        .iter()
        .position(|builder| builder.output() == row)?;
    let &[generator] = shape.plan().collections()[id].generators() else {
        return None;
    };
    let Loop::Collection(cursor) = &shape.plan().iterations()[generator as usize] else {
        return None;
    };
    let NativeCollectionSource::U64Range(range) = cursor.source() else {
        return None;
    };
    let end = range.operands()[1];
    if !add_is(shape, end, maximum, 2, range.prepare()) {
        return None;
    }
    let initializer =
        shape.bounded_zero_row(id, CompactPortKind::U64Row, scope, at, end, largest + 2)?;
    (initializer.yields == largest + 2 && initializer.filter_sites == [1, 1])
        .then_some((initializer, first_write))
}

fn prove(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
    phase: &phases::Proof,
    trees: &BTreeMap<u32, Result<huffman_tree::Proof, Missing>>,
) -> Option<Proof> {
    let init = tail.initialize();
    let &[rooted, initial_counts, root, maximum] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    let (root_write, source, symbol, selector) = replacement(shape, rooted, init)?;
    let tree_row = resolve.resolve(Place::value(source, root_write));
    let &(tree, built) = resolve.tails.get(&tree_row.value.get())?;
    let tree_proof = trees.get(&tree)?.as_ref().ok()?;
    let [used, two] = binary(shape, root, Op::U64Sub, root_write)?;
    let (read_row, read_root, _) = huffman_tree::masked_read(shape, symbol, SYMBOL, root_write)?;
    if !tree_row.fields.is_empty()
        || built.parent() != tail.parent()
        || used != tree_proof.used
        || shape.u64(two) != Some(2)
        || read_row != shape.packed_source(source, root_write)
        || read_root != root
        || !add_is(shape, selector, root, 1, root_write)
        || !shape.definition_precedes(built.exit(), tree_row.at)
    {
        return None;
    }

    let depths = phase.constants(shape, maximum, init)?;
    let largest = depths.iter().copied().max()?;
    if depths.len() != tree_proof.initialized_lengths.len()
        || depths
            .iter()
            .zip(&tree_proof.initialized_lengths)
            .any(|(&depth, &length)| !(2..=31).contains(&depth) || length > 1_u64 << depth)
    {
        return None;
    }
    let (initializer, first_counts_write) =
        initialized_counts(shape, tail.parent(), initial_counts, init, maximum, largest)?;
    shape.tail_geometry(id, tail)?;

    let &[next_row, next_counts, next_rank, limit] = shape.pack(tail.next(), tail.latch())? else {
        return None;
    };
    let (frame, _) = shape.frame_projection(next_row)?;
    let (more, rank) = branches(shape, id).find_map(|(site, test)| {
        let [rank, one] = binary(shape, test, Op::U64Ge, site)?;
        (shape.lane(tail.carrier(), rank) == Some(2)
            && shape.u64(one) == Some(1)
            && shape.true_edge_precedes(site, tail.latch()))
        .then_some((test, rank))
    })?;
    if !branches(shape, id)
        .any(|(site, test)| test == more && shape.branch_edge_precedes(site, false, tail.finish()))
        || shape.lane(tail.carrier(), limit) != Some(3)
    {
        return None;
    }
    for (field, value) in [next_row, next_counts, next_rank].into_iter().enumerate() {
        if shape.frame_projection(value) != Some((frame, field))
            || !shape.definition_precedes(shape.site(value)?, tail.latch())
        {
            return None;
        }
    }
    let (body, [(step, step_at), (idle, idle_at)]) =
        shape.values_selected_by(frame, more, shape.site(next_row)?)?;
    let &[row, counts, same_rank] = shape.pack(idle, idle_at)? else {
        return None;
    };
    let terminal = shape.pack(tail.returned(), tail.finish())?;
    if terminal != [row, counts]
        || rank != same_rank
        || shape.lane(tail.carrier(), row) != Some(0)
        || shape.lane(tail.carrier(), counts) != Some(1)
    {
        return None;
    }
    let &[updated, counted, node] = shape.pack(step, step_at)? else {
        return None;
    };
    if !subtract_one(shape, node, rank, step_at) {
        return None;
    }

    let (node_write, depth_row, packed, selector) = replacement(shape, updated, step_at)?;
    let [ordinal, shifted] = binary(shape, packed, Op::U64BitOr, node_write)?;
    let [narrowed_depth, bits] = binary(shape, shifted, Op::U64ShlWrap, node_write)?;
    let [depth32] = scalar(shape, narrowed_depth, Op::U32ToU64, node_write)? else {
        return None;
    };
    let [depth_mask] = scalar(shape, *depth32, Op::U64ToU32, node_write)? else {
        return None;
    };
    let [depth, mask] = binary(shape, *depth_mask, Op::U64BitAnd, node_write)?;
    let parent_depth = add_left(shape, depth, 1, node_write)?;
    let (parent_row, parent, parent_read) = shifted_read(shape, parent_depth, node_write)?;
    let (node_row, node_rank, node_read) = shifted_read(shape, parent, node_write)?;
    if depth_row != row
        || parent_row != row
        || node_row != row
        || node_rank != node
        || shape.u64(bits) != Some(PACKED)
        || shape.u64(mask) != Some(u64::from(u32::MAX))
        || huffman_tree::masked_read(shape, ordinal, SYMBOL, node_write)
            != Some((row, node, node_read))
        || !add_is(shape, selector, node, 1, node_write)
    {
        return None;
    }

    let (count_write, decremented, plus, after_selector) = write_u64(shape, counted, step_at)?;
    let (minus_write, counts_row, minus, selector) = write_u64(shape, decremented, count_write)?;
    let effective = add_left(shape, selector, 1, minus_write)?;
    let incremented_depth = add_left(shape, after_selector, 1, count_write)?;
    let prior = add_left(shape, plus, 2, count_write)?;
    let (previous_counts, previous_depth, prior_read) =
        shape.guarded_integer(prior, count_write, Kind::U64)?;
    let (below, &[before, one]) = shape.primitive(minus, Op::U64Sub)? else {
        return None;
    };
    let (same_counts, same_depth, count_read) = shape.guarded_integer(before, below, Kind::U64)?;
    if counts_row != counts
        || same_counts != counts
        || previous_counts != decremented
        || same_depth != effective
        || !add_is(shape, previous_depth, effective, 1, prior_read)
        || shape.u64(one) != Some(1)
        || !add_is(shape, incremented_depth, effective, 1, count_write)
        || !shape.definition_precedes(below, minus_write)
    {
        return None;
    }
    let (clamp_id, clamp_tail) =
        shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(child, l)| {
                let Loop::Tail(child_tail) = l else {
                    return None;
                };
                (child_tail.parent() == Some(id)).then_some((child as u32, child_tail))
            })?;
    let selected = branches(shape, id).any(|(site, test)| {
        if scalar(shape, test, Op::U64Ge, site) != Some(&[depth, limit])
            || !shape.true_edge_precedes(site, clamp_tail.initialize())
        {
            return false;
        }
        shape
            .values_selected_by(effective, test, minus_write)
            .is_some_and(|(_, [(adjusted, at), (untouched, _)])| {
                let value = resolve.resolve(Place::value(adjusted, at));
                untouched == depth
                    && value.value == clamp_tail.result()
                    && value.fields.is_empty()
                    && shape.definition_precedes(clamp_tail.exit(), at)
            })
    });
    if !selected {
        return None;
    }
    let clamp = prove_clamp(shape, clamp_id, clamp_tail, counts, limit, largest)?;
    let read_sites = BTreeSet::from([node_read, parent_read, count_read, prior_read]);
    let step_writes = BTreeSet::from([node_write, minus_write, count_write]);
    if !row_effects(shape, id, &read_sites, &step_writes, Some(body)) {
        return None;
    }

    // The tree's FIFO branch queue makes parent indices nondecreasing.
    // Following the parent links in reverse makes true depths nondecreasing.
    // Before reaching the limit, counts describe the exact remaining slots.
    // After that point every step splits a slot below maximum and conserves
    // sum(count[d] * 2^(maximum-d)). There are fewer than 2^maximum slots
    // before any active split, so the downward search finds a positive count.
    let visits = tree_proof
        .initialized_lengths
        .iter()
        .map(|n| n - 1)
        .collect();
    let word_bytes = tree_proof.copy_bytes;
    let count_bytes = initializer.maximum_copy_bytes_per_push;
    let initializer_visits = depths.iter().map(|d| d + 4).collect();
    Some(Proof {
        header: tail.header(),
        backedge: [tail.latch(), tail.header()],
        tree,
        visits,
        maximum_active_visits: tree_proof
            .initialized_lengths
            .iter()
            .map(|n| n - 2)
            .collect(),
        terminal_visits: 1,
        maximum_slots: tree_proof.initialized_lengths.clone(),
        depth_limits: depths,
        clamp,
        initializer,
        initializer_visits,
        read_sites,
        writes: [
            (root_write, word_bytes, 4),
            (first_counts_write, count_bytes, 8),
            (node_write, word_bytes, 4),
            (minus_write, count_bytes, 8),
            (count_write, count_bytes, 8),
        ],
    })
}

fn prove_clamp(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    counts: Value,
    limit: Value,
    largest: u64,
) -> Option<Clamp> {
    shape.tail_geometry(id, tail)?;
    if shape.pack(tail.seed(), tail.initialize())? != [counts, limit] {
        return None;
    }
    let &[row, next] = shape.pack(tail.next(), tail.latch())? else {
        return None;
    };
    if shape.lane(tail.carrier(), row) != Some(0) {
        return None;
    }
    let [current, _] = binary(shape, next, Op::U64Sub, tail.latch())?;
    if shape.lane(tail.carrier(), current) != Some(1)
        || !subtract_one(shape, next, current, tail.latch())
        || !subtract_one(
            shape,
            shape.packed_source(tail.returned(), tail.finish()),
            current,
            tail.finish(),
        )
    {
        return None;
    }
    let read = branches(shape, id).find_map(|(site, condition)| {
        let [count, zero] = binary(shape, condition, Op::U64Ne, site)?;
        let (from, rank, read) = shape.guarded_integer(count, site, Kind::U64)?;
        let checked =
            shape.u64(zero) == Some(0) && from == row && subtract_one(shape, rank, current, site);
        let is_terminal = shape.branch_edge_precedes(site, true, tail.finish())
            && branches(shape, id).any(|(other, alternate)| {
                binary(shape, alternate, Op::U64Ne, other) == Some([count, zero])
                    && shape.branch_edge_precedes(other, false, tail.latch())
            });
        (checked && is_terminal).then_some(read)
    })?;
    if !row_effects(shape, id, &BTreeSet::from([read]), &BTreeSet::new(), None) {
        return None;
    }
    Some(Clamp {
        tail: id,
        backedge: [tail.latch(), tail.header()],
        maximum_visits: largest - 1,
        read,
    })
}

fn subtract_one(shape: &Shape<'_, '_>, value: Value, rank: Value, at: Site) -> bool {
    binary(shape, value, Op::U64Sub, at)
        .is_some_and(|[current, unit]| current == rank && shape.u64(unit) == Some(1))
}

fn shifted_read(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, Value, Site)> {
    let (shift, &[widened, bits]) = shape.primitive(value, Op::U64ShrWrap)? else {
        return None;
    };
    let (widen, &[word]) = shape.primitive(widened, Op::U32ToU64)? else {
        return None;
    };
    if shape.u64(bits) != Some(PACKED)
        || !shape.definition_precedes(shift, at)
        || !shape.definition_precedes(widen, shift)
    {
        return None;
    }
    shape.guarded_u32(word, widen)
}

fn write_u64(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Site, Value, Value, Value)> {
    let site = shape.site(value)?;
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
    (template.primitive() == Primitive::MatrixIndexedReplace
        && *output == value
        && shape.kind(word) == Some(Kind::U64)
        && shape.definition_precedes(site, at))
    .then_some((site, row, word, selector))
}

fn row_effects(
    shape: &Shape<'_, '_>,
    id: u32,
    reads: &BTreeSet<Site>,
    writes: &BTreeSet<Site>,
    active: Option<Site>,
) -> bool {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .all(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
                return true;
            }
            let Action::LibraryCall { template, .. } = block.action() else {
                return true;
            };
            let accounted = match template.primitive() {
                Primitive::MatrixScalarAccess => reads.contains(&site),
                Primitive::MatrixIndexedReplace => writes.contains(&site),
                _ => return true,
            };
            accounted && active.is_none_or(|fork| shape.true_edge_precedes(fork, site))
        })
}

fn branches<'a>(shape: &'a Shape<'_, '_>, id: u32) -> impl Iterator<Item = (Site, Value)> + 'a {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(move |(site, block)| {
            if block.iteration() != Some(id) {
                return None;
            }
            let site = site as Site;
            let (test, _, _) = shape.branch(site)?;
            Some((site, test))
        })
}
