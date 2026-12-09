//! Prove the cache group carried by the backward path scan and bound its
//! record traversal.
use super::{
    Action, Loop, Op, Place, Primitive, Production, Resolver, Shape, Site, SourceValue as Value,
    Step, Tail, binary, parse_passes, parse_path, scan_values,
};
use crate::native_artifact::program::prepare::numeric_phase::{Forest, flow::Flow};
use mech_core::{SchemaBody, ValueData};
use mech_engine::native_artifact::{
    NativeScalarAggregateAction as AggregateAction, NativeScalarAggregates,
    NativeStructuralObservation as Observation, NativeStructuralStep as Projection,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    backedge: [Site; 2],
    group: LiveGroups,
    try_entry: Site,
    done_entry: Site,
    record_guard: Site,
    record_increment: Site,
    lengths: Lengths,
    pub(super) header_reads: [Site; 2],
    pub(super) record_reads: [Site; 2],
    pub(super) maximum_visits: u64,
}

#[derive(Serialize)]
struct LiveGroups {
    initial_cache: u32,
    match_appends: [Site; 2],
    header_write: Site,
    checkpoint_peel: [Site; 2],
    carry_copy: [Site; 2],
    reset_pointer: u64,
    maximum_records: u64,
}

impl LiveGroups {
    fn prove(production: &Production, step: &Step) -> Option<Self> {
        let ordinary = production.ordinary.as_ref()?;
        let caller = production.caller.as_ref()?;
        let allocation = production.allocation.as_ref()?;
        let appends = production.append_budget.as_ref()?;
        let peel = production.rewind_header_walk.as_ref()?;
        let carry = production.block_carry.as_ref()?;
        let skip = step.skip_transition.as_ref()?;
        production.cursor_work.as_ref()?;
        let (carry_copy, _, _) = carry.resource_sites();
        if caller.initial_pointer != 0
            || caller.initial_position != caller.initial_block_begin
            || caller.initial_skip != 0
            || appends.maximum_header_records != 1
            || appends.maximum_skipped_advance != 1
            || appends.maximum_fresh_advance != appends.maximum_match_records.checked_add(1)?
            || appends.maximum_fresh_advance != allocation.records_per_position
            || peel.maximum_match_count != appends.maximum_match_records
            || peel.match_count_mask != u64::from(u16::MAX)
            || peel.maximum_match_count > peel.match_count_mask
            || !peel.terminal_preserves_pointer
            || allocation.first_fixed_length
                != allocation
                    .capacity_cap
                    .div_ceil(allocation.records_per_position)
            || allocation.first_fixed_length > allocation.position_cap
            || ordinary
                .exclusive_pointer_bound
                .checked_sub(1)?
                .checked_add(appends.maximum_fresh_advance)?
                .checked_add(skip.maximum_count)?
                != allocation.capacity_cap
        {
            return None;
        }

        // At scanned position p the live prefix of the current row consists
        // of p - begin groups. It starts empty. The matched row/pointer writes
        // extend it by one group per unit cursor step. The last word of a
        // group stores the exact number of preceding records in that group.
        //
        // With the proportional allocation, the endpoint is at most
        // p * records_per_position <= N * records_per_position. With the
        // fixed allocation, a fresh step starts below the continuation
        // limit and reserves the whole ensuing skip burst. A rewind also
        // finishes below that limit. The carry copies forward from the
        // peeled endpoint, so its writes preserve the unread suffix.
        //
        // A checkpoint belongs to the current collection. Peeling p - c
        // groups selects the prefix for [begin, c); the remaining groups
        // become the prefix at the next begin. A reset starts an empty
        // prefix at p. Thus the selected cache-end has one group for every
        // byte between the exact begin and block-end used by the path scan.
        Some(Self {
            initial_cache: allocation.initializer.collection,
            match_appends: [appends.short, appends.long],
            header_write: peel.header_write,
            checkpoint_peel: peel.backedge,
            carry_copy,
            reset_pointer: caller.initial_pointer,
            maximum_records: appends.maximum_match_records,
        })
    }
}

#[derive(Serialize)]
struct Lengths {
    iteration: u32,
    check: Site,
    maximum_count: u64,
    carried_fields: [Site; 3],
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    production: &Production,
    step: &Step,
    path: &parse_path::Proof,
) -> Option<Proof> {
    let cache = &path.cache;
    if cache.match_scope != id {
        return None;
    }
    let group = LiveGroups::prove(production, step)?;
    shape.tail_geometry(id, tail)?;
    let init = tail.initialize();
    let latch = tail.latch();
    let (try_tag, &[first, zero, _, _]) = variant(shape, tail.seed(), init)? else {
        return None;
    };
    if shape.u64(zero) != Some(0)
        || binary(shape, first, Op::U64WrappingSub, init) != Some([cache.header, cache.match_count])
    {
        return None;
    }
    let resolver = Resolver::new(shape);
    let next = resolver.resolve(Place::value(tail.next(), latch));
    let [a, b] = resolver.copies(&next)?.try_into().ok()?;
    let mut arms = [
        (a.at, variant(shape, a.value, a.at)?),
        (b.at, variant(shape, b.value, b.at)?),
    ];
    if arms[1].1.0 == try_tag {
        arms.swap(0, 1);
    }
    let [
        (step_at, (on_step, &[advance, next_count, next_best, next_item])),
        (stop_at, (done_tag, &[best, item])),
    ] = arms
    else {
        return None;
    };
    if on_step != try_tag || done_tag == try_tag {
        return None;
    }
    let (record_increment, &[rank, one]) = shape.primitive(advance, Op::U64WrappingAdd)? else {
        return None;
    };
    let try_entry = variant_branch(shape, id, tail.carrier(), try_tag)?;
    let done_entry = variant_branch(shape, id, tail.carrier(), done_tag)?;
    let (record_guard, more_records) =
        super::super::branches(shape, Some(id)).find_map(|(site, condition, _, _)| {
            (binary(shape, condition, Op::U64Ne, site) == Some([rank, cache.header])
                && shape.true_edge_precedes(site, step_at))
            .then_some((site, condition))
        })?;
    let &[best_out, item_out, _] = shape.pack(tail.returned(), tail.finish())? else {
        return None;
    };
    if shape.u64(one) != Some(1)
        || !shape.definition_precedes(record_increment, step_at)
        || !shape.true_edge_precedes(try_entry, record_guard)
        || !shape.true_edge_precedes(done_entry, tail.finish())
        || !payload_field(shape, tail.carrier(), try_tag, 0, rank, record_guard)
        || !payload_field(shape, tail.carrier(), try_tag, 2, best, stop_at)
        || !payload_field(shape, tail.carrier(), try_tag, 3, item, stop_at)
        || !payload_field(shape, tail.carrier(), done_tag, 0, best_out, tail.finish())
        || !payload_field(shape, tail.carrier(), done_tag, 1, item_out, tail.finish())
    {
        return None;
    }

    let aggregates = shape.plan().scalar_aggregates();
    let forest = Forest::derive(shape.plan(), tail).ok()?;
    let flow = Flow {
        plan: shape.plan(),
        facts: shape.facts,
        frames: shape.frames?,
        aggregates: &aggregates,
        forest: &forest,
        loop_: forest.loops.iter().find(|member| member.iteration == id)?,
    };
    let try_tag_value = Some(u64::from(try_tag));
    let done_tag_value = Some(u64::from(done_tag));
    let test_producer = shape.site(more_records)? as usize;
    for (site, truth) in [(step_at, true), (stop_at, false)] {
        let site = site as usize;
        if !flow.reaches(site, None, try_tag_value)
            || flow.reaches(site, Some((test_producer, usize::MAX)), try_tag_value)
            || flow.reaches_with(
                site,
                None,
                try_tag_value,
                Some((more_records.get(), !truth)),
            )
        {
            return None;
        }
    }
    if flow.reaches(tail.finish() as usize, None, try_tag_value)
        || flow.reaches(latch as usize, None, done_tag_value)
        || !flow.reaches(tail.finish() as usize, None, done_tag_value)
    {
        return None;
    }

    let (lengths, record_reads) = lengths(
        shape,
        id,
        tail,
        try_tag,
        record_guard,
        rank,
        cache.row,
        [(next_count, 2), (next_best, 0), (next_item, 1)],
        step_at,
        production.append_budget.as_ref()?.maximum_length,
        &aggregates,
    )?;
    let header_literal = high_word(shape, tail.parent()?, cache.row, cache.header, None)?;
    Some(Proof {
        backedge: [latch, tail.header()],
        try_entry,
        done_entry,
        record_guard,
        record_increment,
        // A nonempty rank visits each record once. At the header a single
        // final Try visits the boundary, followed by one Done visit.
        maximum_visits: group.maximum_records.checked_add(2)?,
        group,
        lengths,
        header_reads: [cache.header_read, header_literal],
        record_reads,
    })
}

fn variant<'p>(shape: &Shape<'_, 'p>, value: Value, at: Site) -> Option<(u32, &'p [Value])> {
    let (pack, [selector, tuple]) = parse_passes::call(shape, value, Primitive::EnumPack, at)?;
    let plan = shape.plan();
    let constant = plan
        .constants()
        .iter()
        .find(|entry| entry.value() == selector)?;
    let ValueData::Index(one_based) = constant.constant().data() else {
        return None;
    };
    let ordinal = u32::try_from(one_based.checked_sub(1)?).ok()?;
    let SchemaBody::Enum { variants, .. } = plan.values()[value.get() as usize].definition().body()
    else {
        return None;
    };
    if variants.len() != 2
        || variants.get(ordinal as usize)?.payload.as_ref()
            != Some(plan.values()[tuple.get() as usize].definition().body())
    {
        return None;
    }
    Some((ordinal, shape.pack(tuple, pack)?))
}

fn variant_branch(shape: &Shape<'_, '_>, id: u32, carrier: Value, ordinal: u32) -> Option<Site> {
    super::super::branches(shape, Some(id)).find_map(|(site, condition, _, _)| {
        matches!(shape.action(site),
            Action::Structural { source, path, observation: Observation::EnumOrdinal { ordinal: tag }, output }
                if *source == carrier && path.is_empty() && *tag == ordinal && *output == condition)
        .then_some(site)
    })
}

fn payload_field(
    shape: &Shape<'_, '_>,
    carrier: Value,
    variant: u32,
    field: u32,
    value: Value,
    at: Site,
) -> bool {
    let Some(site) = shape.site(value) else {
        return false;
    };
    matches!(shape.action(site), Action::Structural { source, path, output, .. }
        if *source == carrier
            && *output == value
            && path.as_ref() == [Projection::EnumPayload { ordinal: variant }, Projection::TupleItem { ordinal: field }]
            && shape.definition_precedes(site, at))
}

fn lengths(
    shape: &Shape<'_, '_>,
    id: u32,
    matches: &Tail,
    try_tag: u32,
    active: Site,
    rank: Value,
    cache: Value,
    updates: [(Value, usize); 3],
    at: Site,
    maximum_length: u64,
    aggregates: &NativeScalarAggregates,
) -> Option<(Lengths, [Site; 2])> {
    let (id_child, child) =
        shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(id_child, loop_)| {
                let Loop::Tail(child) = loop_ else {
                    return None;
                };
                (child.parent() == Some(id) && shape.true_edge_precedes(active, child.initialize()))
                    .then_some((id_child as u32, child))
            })?;
    shape.tail_geometry(id_child, child)?;
    let init = child.initialize();
    let (child_try, &[start, best, item]) = variant(shape, child.seed(), init)? else {
        return None;
    };
    for (field, value) in [(1, start), (2, best), (3, item)] {
        if !payload_field(shape, matches.carrier(), try_tag, field, value, init) {
            return None;
        }
    }
    let length_limit =
        super::super::branches(shape, Some(id_child)).find_map(|(site, test, _, _)| {
            let [length, limit] = binary(shape, test, Op::U64Lt, site)?;
            payload_field(shape, child.carrier(), child_try, 0, length, site).then_some(limit)
        })?;
    let [length, two] = binary(shape, length_limit, Op::U64Sub, init)?;
    if shape.u64(two) != Some(2) {
        return None;
    }
    let check = super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
        let [bounded, minimum] = binary(shape, test, Op::BoolAnd, site)?;
        let [a, upper] = binary(shape, bounded, Op::U64Le, site)?;
        let [b, lower] = binary(shape, minimum, Op::U64Ge, site)?;
        (a == length
            && b == length
            && shape.u64(upper) == Some(maximum_length)
            && shape.u64(lower) == Some(3)
            && shape.true_edge_precedes(site, shape.site(length_limit)?)
            && shape.true_edge_precedes(site, init))
        .then_some(site)
    })?;
    let low = word_half(
        shape,
        length,
        Op::U64BitAnd,
        u64::from(u16::MAX),
        cache,
        rank,
    )?;
    let high = high_word(shape, id, cache, rank, Some(active))?;
    if low == high || !shape.true_edge_precedes(active, low) {
        return None;
    }
    let [count, best, item] = updates;
    let carried_fields = [
        child_field(shape, aggregates, child, count, at)?,
        child_field(shape, aggregates, child, best, at)?,
        child_field(shape, aggregates, child, item, at)?,
    ];
    Some((
        Lengths {
            iteration: id_child,
            check,
            maximum_count: maximum_length.checked_sub(2)?,
            carried_fields,
        },
        [high, low],
    ))
}

fn child_field(
    shape: &Shape<'_, '_>,
    aggregates: &NativeScalarAggregates,
    child: &Tail,
    (value, expected): (Value, usize),
    at: Site,
) -> Option<Site> {
    let (site, [_, _]) = parse_passes::call(shape, value, Primitive::RecordFieldAccess, at)?;
    let AggregateAction::Observe {
        source,
        offset,
        ordinal: None,
        guards,
        output,
    } = aggregates.action(site as usize)?
    else {
        return None;
    };
    (*source == child.result()
        && *output == value
        && *offset == expected
        && guards.is_empty()
        && shape.definition_precedes(child.exit(), site))
    .then_some(site)
}

fn high_word(
    shape: &Shape<'_, '_>,
    id: u32,
    row: Value,
    rank: Value,
    active: Option<Site>,
) -> Option<Site> {
    shape
        .facts
        .direct_action_outputs()
        .iter()
        .find_map(|&(_, value)| {
            let at = shape.site(value)?;
            if shape.scope(at) != Some(id) {
                return None;
            }
            let read = word_half(
                shape,
                value,
                Op::U64ShrWrap,
                u64::from(u16::BITS),
                row,
                rank,
            )?;
            active
                .is_none_or(|guard| shape.true_edge_precedes(guard, read))
                .then_some(read)
        })
}

fn word_half(
    shape: &Shape<'_, '_>,
    value: Value,
    op: Op,
    constant: u64,
    row: Value,
    rank: Value,
) -> Option<Site> {
    let (at, &[wide, mask]) = shape.primitive(value, op)? else {
        return None;
    };
    let (widen, &[word]) = shape.primitive(wide, Op::U32ToU64)? else {
        return None;
    };
    let (read_row, index, read) = shape.guarded_u32(word, widen)?;
    (shape.u64(mask) == Some(constant)
        && read_row == row
        && index == rank
        && scan_values::available(shape, widen, at))
    .then_some(read)
}
