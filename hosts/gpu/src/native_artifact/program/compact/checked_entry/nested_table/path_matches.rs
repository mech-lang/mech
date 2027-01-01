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
    pub(super) lengths: Lengths,
    pub(super) header_reads: [Site; 2],
    pub(super) record_reads: [Site; 2],
    pub(super) maximum_visits: u64,
}

impl Proof {
    pub(super) fn maximum_records(&self) -> u64 {
        self.group.maximum_records
    }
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
        // The optional triangular bound uses the checked length limit N - p.
        // At remaining length r, the lengths 3 through min(r, maximum) are
        // distinct and the header is one record. A skipped group is also one
        // record. Thus each group uses at most max(1, r - 1). Summed from
        // r = 1 through N, this is 1 + N*(N-1)/2. Checkpoint and carry preserve
        // a subset of the same groups. If N exceeds the clamped position
        // count, the triangle at the clamp already exceeds the fixed cap.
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

/// The live prefix contains exactly one bounded group per position since
/// the current block began, including groups preserved by a checkpoint peel.
pub(super) fn minimum_cache_span(production: &Production, step: &Step) -> Option<u64> {
    let groups = LiveGroups::prove(production, step)?;
    let threshold = production.ordinary.as_ref()?.exclusive_pointer_bound;
    Some(threshold.div_ceil(groups.maximum_records.checked_add(1)?))
}

#[derive(Serialize)]
pub(super) struct Lengths {
    pub(super) minimum_length: u64,
    pub(super) iteration: u32,
    pub(super) check: Site,
    pub(super) maximum_count: u64,
    carried_fields: [Site; 3],
    #[serde(skip)]
    pub(super) rank_start: Value,
    #[serde(skip)]
    pub(super) rank_limit: Value,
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
    let init = tail.initialize();
    let latch = tail.latch();
    let cycle = EnumCycle::derive(shape, id, tail)?;
    let &[first, zero, _, _] = cycle.seed else {
        return None;
    };
    if shape.u64(zero) != Some(0)
        || binary(shape, first, Op::U64WrappingSub, init) != Some([cache.header, cache.match_count])
    {
        return None;
    }
    let (step_at, &[advance, next_count, next_best, next_item]) = cycle.advance else {
        return None;
    };
    let (stop_at, &[best, item]) = cycle.stop else {
        return None;
    };
    let (record_increment, &[rank, one]) = shape.primitive(advance, Op::U64WrappingAdd)? else {
        return None;
    };
    let (record_guard, more_records) =
        super::super::branches(shape, Some(id)).find_map(|(site, condition, _, _)| {
            (binary(shape, condition, Op::U64Ne, site) == Some([rank, cache.header])
                && shape.true_edge_precedes(site, step_at))
            .then_some((site, condition))
        })?;
    let &[best_out, item_out, _] = cycle.returned else {
        return None;
    };
    if shape.u64(one) != Some(1)
        || !shape.definition_precedes(record_increment, step_at)
        || !payload_field(shape, tail.carrier(), cycle.try_tag, 0, rank, record_guard)
        || !payload_field(shape, tail.carrier(), cycle.try_tag, 2, best, stop_at)
        || !payload_field(shape, tail.carrier(), cycle.try_tag, 3, item, stop_at)
        || !payload_field(
            shape,
            tail.carrier(),
            cycle.done_tag,
            0,
            best_out,
            tail.finish(),
        )
        || !payload_field(
            shape,
            tail.carrier(),
            cycle.done_tag,
            1,
            item_out,
            tail.finish(),
        )
    {
        return None;
    }

    let aggregates = shape.facts.scalar_aggregates();
    let [try_entry, done_entry] =
        cycle.routes(shape, id, tail, record_guard, more_records, aggregates)?;

    let (lengths, record_reads) = lengths(
        shape,
        id,
        tail,
        cycle.try_tag,
        record_guard,
        rank,
        cache.row,
        [(next_count, 2), (next_best, 0), (next_item, 1)],
        step_at,
        production.append_budget.as_ref()?.maximum_length,
        aggregates,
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

pub(super) struct EnumCycle<'p> {
    pub(super) try_tag: u32,
    pub(super) done_tag: u32,
    pub(super) seed: &'p [Value],
    pub(super) advance: (Site, &'p [Value]),
    pub(super) stop: (Site, &'p [Value]),
    pub(super) returned: &'p [Value],
}

impl<'p> EnumCycle<'p> {
    pub(super) fn derive(shape: &Shape<'_, 'p>, id: u32, tail: &Tail) -> Option<Self> {
        shape.tail_geometry(id, tail)?;
        let (try_tag, seed) = variant(shape, tail.seed(), tail.initialize())?;
        let resolver = Resolver::new(shape);
        let next = resolver.resolve(Place::value(tail.next(), tail.latch()));
        let [first, second] = resolver.copies(&next)?.try_into().ok()?;
        let mut arms = [
            (first.at, variant(shape, first.value, first.at)?),
            (second.at, variant(shape, second.value, second.at)?),
        ];
        if arms[1].1.0 == try_tag {
            arms.swap(0, 1);
        }
        let [(step_at, (on_step, advance)), (stop_at, (done_tag, stop))] = arms;
        if on_step != try_tag || done_tag == try_tag {
            return None;
        }
        Some(Self {
            try_tag,
            done_tag,
            seed,
            advance: (step_at, advance),
            stop: (stop_at, stop),
            returned: shape.pack(tail.returned(), tail.finish())?,
        })
    }

    pub(super) fn routes(
        &self,
        shape: &Shape<'_, 'p>,
        id: u32,
        tail: &Tail,
        guard: Site,
        test: Value,
        aggregates: &NativeScalarAggregates,
    ) -> Option<[Site; 2]> {
        let try_entry = variant_branch(shape, id, tail.carrier(), self.try_tag)?;
        let done_entry = variant_branch(shape, id, tail.carrier(), self.done_tag)?;
        if !shape.true_edge_precedes(try_entry, guard)
            || !shape.true_edge_precedes(done_entry, tail.finish())
        {
            return None;
        }
        let forest = Forest::derive(shape.facts, shape.source_maps()?, tail).ok()?;
        let flow = Flow {
            plan: shape.plan(),
            facts: shape.facts,
            frames: shape.frames?,
            aggregates,
            forest: &forest,
            loop_: forest.loops.iter().find(|member| member.iteration == id)?,
        };
        let active_tag = Some(u64::from(self.try_tag));
        let terminal_tag = Some(u64::from(self.done_tag));
        let producer = shape.site(test)? as usize;
        for (site, truth) in [(self.advance.0, true), (self.stop.0, false)] {
            let site = site as usize;
            if !flow.reaches(site, None, active_tag)
                || flow.reaches(site, Some((producer, usize::MAX)), active_tag)
                || flow.reaches_with(site, None, active_tag, Some((test.get(), !truth)))
            {
                return None;
            }
        }
        if flow.reaches(tail.finish() as usize, None, active_tag)
            || flow.reaches(tail.latch() as usize, None, terminal_tag)
            || !flow.reaches(tail.finish() as usize, None, terminal_tag)
        {
            return None;
        }
        Some([try_entry, done_entry])
    }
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

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn payload_field(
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
    let [length, skipped] = binary(shape, length_limit, Op::U64Sub, init)?;
    let skipped = shape.u64(skipped)?;
    let minimum_length = skipped.checked_add(1)?;
    // The existing triangular cache envelope permits one header and
    // at most r - 2 lengths at a position with r remaining bytes.
    if skipped < 2 || minimum_length > maximum_length {
        return None;
    }
    let check = super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
        let [bounded, minimum] = binary(shape, test, Op::BoolAnd, site)?;
        let [a, upper] = binary(shape, bounded, Op::U64Le, site)?;
        let [b, lower] = binary(shape, minimum, Op::U64Ge, site)?;
        (a == length
            && b == length
            && shape.u64(upper) == Some(maximum_length)
            && shape.u64(lower) == Some(minimum_length)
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
            minimum_length,
            maximum_count: maximum_length.checked_sub(skipped)?,
            carried_fields,
            rank_start: start,
            rank_limit: length_limit,
        },
        [high, low],
    ))
}

pub(super) fn child_field(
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
