//! Connect the scan's conditional skip fact to its actual production caller.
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
}

impl Production {
    pub(super) fn outstanding(&self) -> &'static str {
        if self.ordinary.is_none() {
            "checked packed-skip scan requires both ordinary continuation bounds"
        } else if self.caller.is_none() {
            "checked packed-skip scan requires public entry and scanned cursor transport"
        } else if self.allocation.is_none() {
            "checked packed-skip scan requires the production cache allocation"
        } else {
            "checked packed-skip scan requires bounded match appends, rewind and whole-entry work"
        }
    }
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
}

#[derive(Serialize)]
struct Caller {
    outer_header: Site,
    outer_backedge: [Site; 2],
    public_minimum_length: u64,
    public_edge: [Site; 2],
    outer_position_lane: u32,
    outer_cache_lane: u32,
    outer_pointer_lane: u32,
    outer_begin_lane: u32,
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
    initializer: Initializer,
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
    Some(Production {
        ordinary,
        caller,
        allocation,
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
                && threshold == 1_500_000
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
    if !shape
        .plan()
        .inputs()
        .iter()
        .any(|port| port.value() == input)
        || !shape.invariant_lane(parent, input_lane)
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
        outer_header: parent.header(),
        outer_backedge: [parent.latch(), parent.header()],
        public_minimum_length: 8,
        public_edge,
        outer_position_lane: position,
        outer_cache_lane: cache,
        outer_pointer_lane: pointer,
        outer_begin_lane: begin_lane,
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
    let row = seed[caller.outer_cache_lane as usize];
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
    let (outer_guard, compare, [cap, product]) = shape.boolean_selection(end, range.prepare())?;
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
    if position_cap != 6_000 || chunk != 257 || cap != 1_500_513 {
        return None;
    }
    let maximum_product = position_cap.checked_mul(chunk)?;
    let first_fixed_length = cap.div_ceil(chunk);
    if first_fixed_length > position_cap {
        return None;
    }
    let initializer =
        shape.bounded_zero_row(collection, CompactPortKind::U32Row, None, init, end, cap)?;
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
        initializer,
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
