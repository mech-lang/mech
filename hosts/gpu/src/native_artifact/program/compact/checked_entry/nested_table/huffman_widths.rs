//! Place bounded length counts into the original symbol slots.
use super::{
    Kind, Loop, Missing, Op, Tail, Value, huffman_lengths,
    huffman_tree::{add_is, add_left, binary, masked_read, replacement},
    latest_write::{Place, Resolver},
    phases,
    shapes::{Shape, Site},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) count_walk: u32,
    pub(super) visits: Vec<u64>,
    pub(super) symbols: Symbols,
    pub(super) open_row: Option<Site>,
    count_read: Site,
    maximum_total_symbol_updates: Vec<u64>,
}

#[derive(Serialize)]
pub(super) struct Symbols {
    pub(super) tail: u32,
    backedge: [Site; 2],
    pub(super) visits: u64,
    pub(super) write: Site,
    pub(super) copy_bytes: u64,
    pub(super) read: Site,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    counts: &BTreeMap<u32, huffman_lengths::Proof>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
) -> BTreeMap<u32, Proof> {
    if counts.is_empty() {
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
            let phase = phases.get(&tail.parent()?)?.as_ref().ok()?;
            let id = id as u32;
            proof(shape, &resolve, id, tail, Destination::Phase(phase), counts).map(|proof| (id, proof))
        })
        .collect()
}

pub(super) enum Destination<'a> {
    Phase(&'a phases::Proof),
    Direct { initialized: u64 },
}

pub(super) fn proof(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    id: u32,
    tail: &Tail,
    destination: Destination<'_>,
    counts: &BTreeMap<u32, huffman_lengths::Proof>,
) -> Option<Proof> {
    let init = tail.initialize();
    let &[sorted, entries, lengths, maximum, position, ref base @ ..] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    let source = resolve.resolve(Place::value(sorted, init));
    let histogram = resolve.resolve(Place::value(lengths, init));
    let &(count_walk, counter) = resolve.tails.get(&source.value.get())?;
    let count = counts.get(&count_walk)?;
    let counter_seed = shape.pack(counter.seed(), counter.initialize())?;
    let (entries, before) = shape.row_source(entries, tail)?;
    let copy_bytes = match (destination, base) {
        (Destination::Phase(phase), []) => {
            let blank_row = phase.rows.iter().find(|row| {
                let builder = &shape.plan().collections()[row.initializer.collection as usize];
                builder.output() == entries && shape.definition_precedes(builder.finish(), before)
            })?;
            if blank_row.lengths != count.maximum_slots {
                return None;
            }
            blank_row.initializer.maximum_copy_bytes_per_push
        }
        (Destination::Direct { initialized }, &[offset]) => {
            let &[symbols] = count.maximum_slots.as_slice() else { return None };
            if shape.u64(offset)?.checked_add(symbols)? > initialized || !shape.invariant_lane(tail, 5) {
                return None;
            }
            initialized.checked_mul(4)?
        }
        _ => return None,
    };
    if source.value != histogram.value
        || source.fields != [0]
        || histogram.fields != [1]
        || counter.parent() != tail.parent()
        || counter_seed.get(3) != Some(&maximum)
        || shape.u64(position) != Some(0)
        || !shape.definition_precedes(counter.exit(), source.at)
        || !shape.definition_precedes(counter.exit(), histogram.at)
    {
        return None;
    }

    shape.tail_geometry(id, tail)?;
    let &[
        next_sorted,
        next_entries,
        next_lengths,
        next_width,
        next_position,
        ref next_base @ ..
    ] = shape.pack(tail.next(), tail.latch())?
    else {
        return None;
    };
    let (predicate, width) = positive_guard(shape, id, tail, Op::U64Ge, 3, 1)?;
    if next_base.len() != base.len()
        || shape.lane(tail.carrier(), next_sorted) != Some(0)
        || shape.lane(tail.carrier(), next_lengths) != Some(2)
        || !subtract_one(shape, next_width, width, tail.latch())
        || shape.packed_source(tail.returned(), tail.finish()) != next_entries
    {
        return None;
    }
    let (frame, 0) = shape.frame_projection(next_entries)? else {
        return None;
    };
    if shape.frame_projection(next_position) != Some((frame, 1)) {
        return None;
    }
    let (active, [(from_child, child_use), (unchanged, idle_use)]) =
        shape.values_selected_by(frame, predicate, shape.site(next_entries)?)?;
    let child = resolve.resolve(Place::value(from_child, child_use));
    let &(symbol_id, symbols) = resolve.tails.get(&child.value.get())?;
    let &[idle_entries, idle_position] = shape.pack(unchanged, idle_use)? else {
        return None;
    };
    if !child.fields.is_empty()
        || symbols.parent() != Some(id)
        || shape.lane(tail.carrier(), idle_entries) != Some(1)
        || shape.lane(tail.carrier(), idle_position) != Some(4)
        || !shape.definition_precedes(symbols.exit(), child_use)
        || !shape.true_edge_precedes(active, symbols.initialize())
    {
        return None;
    }
    let child_seed = shape.pack(symbols.seed(), symbols.initialize())?;
    let &[seed_sorted, seed_entries, seed_width, seed_position, left, ref seed_base @ ..] = child_seed else {
        return None;
    };
    let (counts, count_width, count_read) =
        shape.guarded_integer(left, symbols.initialize(), Kind::U64)?;
    if seed_base != next_base
        || seed_sorted != next_sorted
        || seed_entries != idle_entries
        || seed_width != width
        || seed_position != idle_position
        || counts != next_lengths
        || count_width != width
        || !shape.only_row_effects(
            id,
            &BTreeSet::from([count_read]),
            &BTreeSet::new(),
            Some(active),
        )
    {
        return None;
    }

    // The tree walk ends with exactly k slots at widths 1..maximum and
    // preserves every active symbol. The child advances through the next
    // count slots, so the sum of child updates is k and every ordinal is
    // within the initialized entries row.
    let maximum_symbols = count.maximum_slots.iter().copied().max()?;
    let symbols = symbol_loop(
        shape,
        symbol_id,
        symbols,
        maximum_symbols,
        copy_bytes,
        !base.is_empty(),
    )?;
    Some(Proof {
        header: tail.header(),
        backedge: [tail.latch(), tail.header()],
        count_walk,
        visits: count.depth_limits.iter().map(|depth| depth + 1).collect(),
        symbols,
        open_row: (before != init).then_some(before),
        count_read,
        maximum_total_symbol_updates: count.maximum_slots.clone(),
    })
}

fn symbol_loop(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    maximum: u64,
    copy_bytes: u64,
    shifted: bool,
) -> Option<Symbols> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let &[sorted, updated, width, next_position, next_left, ref base @ ..] = shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    let &[entries, position] = shape.pack(tail.returned(), tail.finish())? else {
        return None;
    };
    let (test, left) = positive_guard(shape, id, tail, Op::U64Gt, 4, 0)?;
    let (write, from, packed, selector) = replacement(shape, updated, latch)?;
    let [width_to_encode, shift] = binary(shape, packed, Op::U64ShlWrap, write)?;
    let slot = add_left(shape, selector, 1, write)?;
    let symbol = match (shifted, base) {
        (false, []) => slot,
        (true, &[offset]) => {
            let [actual, symbol] = binary(shape, slot, Op::U64WrappingAdd, write)?;
            if actual != offset || shape.lane(tail.carrier(), offset)? != 5 {
                return None;
            }
            symbol
        }
        _ => return None,
    };
    let (read_row, read_position, read) = masked_read(shape, symbol, 1023, write)?;
    let active = branches(shape, id).find_map(|(site, predicate)| {
        (predicate == test && shape.true_edge_precedes(site, write)).then_some(site)
    })?;
    if from != entries
        || position != read_position
        || sorted != read_row
        || shape.lane(tail.carrier(), sorted) != Some(0)
        || shape.lane(tail.carrier(), entries) != Some(1)
        || shape.lane(tail.carrier(), width) != Some(2)
        || shape.lane(tail.carrier(), position) != Some(3)
        || width_to_encode != width
        || shape.u64(shift) != Some(16)
        || !add_is(shape, next_position, position, 1, latch)
        || !subtract_one(shape, next_left, left, latch)
        || !shape.only_row_effects(
            id,
            &BTreeSet::from([read]),
            &BTreeSet::from([write]),
            Some(active),
        )
    {
        return None;
    }
    Some(Symbols {
        tail: id,
        backedge: [latch, tail.header()],
        visits: maximum + 1,
        write,
        copy_bytes,
        read,
    })
}

fn positive_guard(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    op: Op,
    lane: u32,
    floor: u64,
) -> Option<(Value, Value)> {
    let (test, rank) = branches(shape, id).find_map(|(site, test)| {
        let [rank, minimum] = binary(shape, test, op, site)?;
        (shape.lane(tail.carrier(), rank) == Some(lane)
            && shape.u64(minimum) == Some(floor)
            && shape.true_edge_precedes(site, tail.latch()))
        .then_some((test, rank))
    })?;
    branches(shape, id)
        .any(|(site, other)| {
            other == test && shape.branch_edge_precedes(site, false, tail.finish())
        })
        .then_some((test, rank))
}

fn subtract_one(shape: &Shape<'_, '_>, value: Value, rank: Value, at: Site) -> bool {
    binary(shape, value, Op::U64Sub, at)
        .is_some_and(|[from, unit]| from == rank && shape.u64(unit) == Some(1))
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
