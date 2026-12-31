//! Disjoint runs of fixed-width matches. The last block rounds down.
//! An interior block may finish beyond its soft limit only when the
//! checked input reserve accommodates the last complete match.
use super::super::super::production_entry::RowExtent;
use super::super::{
    Branch, CompactPortKind, Initializer, Term, collection,
    header_runs::branches,
    huffman_tree::add_is,
    reduced_literal_entry::{
        ActionProof, InitializerBudget, cover_counted_initializer,
        match_sampled_complete::bounded_append,
    },
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Action, Guards, Loop, Op, Primitive, Shape, Site, Tail, Transport, Value, binary, operands_for,
    windows,
};
use crate::native_artifact::program::{
    compact_invocation::production_work::{Op as WorkOp, WorkDag},
    prepare::collection_progress::CollectionProgress,
};
use mech_engine::native_artifact::NativeCollectionSource;
use crate::native_artifact::compact_runtime::RelativeFields;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};


#[derive(Serialize)]
pub(in super::super) struct Blocks {
    pub(in super::super) fields: RelativeFields,
    pub(in super::super) geometry: Geometry,
    pub(in super::super) tokens: Value,
    append: Site,
    pub(in super::super) maximum_tokens: u64,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

#[derive(Serialize)]
pub(in super::super) struct Geometry {
    pub(in super::super) width: u64,
    pub(in super::super) port: usize,
    pub(in super::super) begin: Value,
    length: Value,
    first: Value,
    prefix_maximum: u64,
    full: Value,
    next: Value,
    pub(in super::super) last: Value,
    pub(in super::super) end: Value,
    period: Option<Value>,
    pub(in super::super) minimum_advance: u64,
    pub(in super::super) maximum_span: u64,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
) -> BTreeMap<u32, Blocks> {
    let rows = Transport::new(shape);
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            let id = id as u32;
            let geometry = geometry(&rows, guards, id, tail)?;
            let proof = tokens(shape, dag, id, tail, geometry)?;
            Some((id, proof))
        })
        .collect()
}

fn geometry(rows: &Transport<'_, '_>, guards: &Guards, id: u32, tail: &Tail) -> Option<Geometry> {
    let shape = rows.shape;
    let init = tail.initialize();
    let latch = tail.latch();
    if tail.parent().is_some() {
        return None;
    }
    let seed = shape.pack(tail.seed(), init)?;
    if !matches!(seed.len(), 8 | 9) {
        return None;
    }
    let rank = seed.len() - 2;
    let next_fields = shape.pack(tail.next(), latch)?;
    let &[end, length] = next_fields.get(rank..)? else {
        return None;
    };
    if shape.u64(seed[rank])? != 0 || shape.lane(tail.carrier(), length)? as usize != rank + 1 {
        return None;
    }
    shape.tail_geometry(id, tail)?;
    let (_, last, [(final_end, _), (next, next_at)]) = shape.conditional_copies(end, latch)?;
    let [limit, total] = binary(shape, last, Op::U64Eq, next_at)?;
    let (test, near, [(all, _), (soft, soft_at)]) =
        shape.conditional_copies(limit, shape.site(last)?)?;
    let [remaining, threshold] = binary(shape, near, Op::U64Lt, test)?;
    let [size, begin] = binary(shape, remaining, Op::U64Sub, test)?;
    let [origin, advance] = binary(shape, soft, Op::U64Add, soft_at)?;
    let minimum_advance = shape.u64(advance)?;
    let cutoff = shape.u64(threshold)?;
    if [total, all, size, final_end] != [length; 4]
        || origin != begin
        || shape.lane(tail.carrier(), begin)? as usize != rank
        || minimum_advance == 0
        || !branches(shape, id).any(|(site, predicate)| {
            predicate == last
                && shape.true_edge_precedes(site, tail.finish())
                && shape.branch_edge_precedes(site, false, latch)
        })
    {
        return None;
    }
    let [first, covered] = binary(shape, next, Op::U64Add, next_at)?;
    let [full, unit] = binary(shape, covered, Op::U64Mul, next_at)?;
    let (_, [(rounded_down, floor_at), (rounded_up, ceil_at)]) =
        shape.values_selected_by(full, last, shape.site(covered)?)?;
    let [available, divisor] = binary(shape, rounded_down, Op::U64Div, floor_at)?;
    let [rounded, by] = binary(shape, rounded_up, Op::U64Div, ceil_at)?;
    let width = shape.u64(unit)?;
    if width < u64::from(u32::BITS / u8::BITS)
        || cutoff.checked_sub(minimum_advance)? < width
        || [divisor, by].map(|v| shape.u64(v)) != [Some(width); 2]
        || !add_is(shape, rounded, available, width - 1, ceil_at)
        || binary(shape, available, Op::U64Sub, floor_at)? != [limit, first]
    {
        return None;
    }
    let (branch, initial, [(prefix, at), (again, _)]) =
        shape.conditional_copies(first, shape.site(available)?)?;
    let [position, zero] = binary(shape, initial, Op::U64Eq, branch)?;
    if position != begin || again != begin || shape.u64(zero)? != 0 {
        return None;
    }
    let (_, _, [(a, _), (b, right_at)]) = shape.conditional_copies(prefix, at)?;
    let (prefix_maximum, period) = if let (Some(x), Some(y)) = (shape.u64(a), shape.u64(b)) {
        if x.min(y) == 0 {
            return None;
        }
        (x.max(y), None)
    } else {
        let lane = shape.lane(tail.carrier(), a)?;
        let candidate = *seed.get(lane as usize)?;
        let cap = guards.ceiling(rows, candidate, init)?;
        if !add_is(shape, b, a, 1, right_at)
            || !shape.invariant_lane(tail, lane)
            || cap > 1 << (u16::BITS - 1)
            || !guards.within(None).any(|guard| {
                guard
                    .minimum(shape, candidate)
                    .is_some_and(|floor| floor >= 1)
                    && guard.reaches(shape, init)
            })
        {
            return None;
        }
        (cap.checked_add(1)?, Some(a))
    };
    let (measure, [measured]) =
        operands_for(shape, seed[rank + 1], Primitive::SequenceLength, init)?;
    let input = shape.borrowed_row(measured, measure)?;
    if prefix_maximum > minimum_advance
        || shape.borrowed_row(seed[0], init)? != input
        || !shape.invariant_lane(tail, 0)
    {
        return None;
    }
    windows::minimum(shape, guards, input, init, prefix_maximum)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == input)?;
    // From a zero seed every nonterminal step covers at least advance
    // and stops strictly before length. The cutoff includes space for
    // rounding and the last block is strictly shorter than the cutoff.
    Some(Geometry {
        width,
        port,
        begin,
        length,
        first,
        prefix_maximum,
        full,
        next,
        last,
        end,
        period,
        minimum_advance,
        maximum_span: cutoff - 1,
    })
}

// Match a packed relative start, distance and length. The distance is
// positive and no larger than the first match position. A full token
// starts exactly where the preceding token ended.
fn packed(
    shape: &Shape<'_, '_>,
    geometry: &Geometry,
    value: Value,
    at: Site,
) -> Option<(Value, Value, RelativeFields)> {
    let [high, low] = binary(shape, value, Op::U64BitOr, at)?;
    let [position, offset] = binary(shape, high, Op::U64ShlWrap, at)?;
    let [distance, length] = binary(shape, low, Op::U64BitOr, at)?;
    let shift = if let Some(period) = geometry.period {
        let [actual, shift] = binary(shape, distance, Op::U64ShlWrap, at)?;
        (actual == period).then_some(shape.u64(shift)?)?
    } else {
        // A constant unit distance has exactly one bit set in the field.
        let unit = shape.u64(distance)?;
        unit.is_power_of_two().then_some(u64::from(unit.trailing_zeros()))?
    };
    let fields = RelativeFields::new(shift, shape.u64(offset)?)?;
    (geometry.width <= fields.length_mask()
        && geometry.maximum_span <= fields.position_limit())
        .then_some((position, length, fields))
}

fn full_tokens(
    shape: &Shape<'_, '_>,
    id: u32,
    geometry: &Geometry,
) -> Option<(Initializer, Value, RelativeFields)> {
    let (index, builder) = shape.plan().collections().iter().enumerate().find(|(_, builder)| {
        if builder.parent() != Some(id) { return false; }
        let &[cursor] = builder.generators() else { return false };
        let Loop::Collection(c) = &shape.plan().iterations()[cursor as usize] else { return false };
        matches!(c.source(), NativeCollectionSource::U64Range(range) if range.operands()[1] == geometry.full)
    })?;
    let &[cursor] = builder.generators() else {
        return None;
    };
    let Loop::Collection(c) = &shape.plan().iterations()[cursor as usize] else {
        return None;
    };
    let NativeCollectionSource::U64Range(range) = c.source() else {
        return None;
    };
    let collection = index as u32;
    let progress = CollectionProgress::derive(shape.facts, cursor).ok()?;
    let push = builder.push();
    let rank = c.element()?;
    if collection::verify_builder(shape.plan(), collection).ok()? != CompactPortKind::U64Row
        || c.parent() != Some(id)
        || range.template().primitive() != Primitive::RangeInclusive
        || shape.u64(range.operands()[0])? != 0
        || shape
            .conditional_copies(geometry.full, range.prepare())
            .is_none()
        || !shape.current_precedes(&[builder.begin()], progress.initialize, Some(id))
        || !shape.current_precedes(&[progress.exit], builder.finish(), Some(id))
        || shape.facts.predecessors(progress.exit).ok()? != [progress.header]
    {
        return None;
    }
    // Follow the actual push corridor. The false filter edge goes
    // directly to the latch and every true edge pushes exactly once.
    let mut at = progress.body;
    let mut seen = BTreeSet::new();
    let mut filter = false;
    let mut emitted = false;
    while at != progress.latch {
        if !seen.insert(at) || shape.scope(at) != Some(cursor) {
            return None;
        }
        match shape.action(at) {
            Action::CollectionElement { iteration }
                if at == progress.body && *iteration == cursor =>
            {
                ()
            }
            Action::Scalar(_) => (),
            Action::CollectionPush {
                collection: target, ..
            } if *target == collection && at == push && filter => {
                emitted = true;
            }
            _ => return None,
        }
        match shape.term(at) {
            Term::Scalar(Branch::Jump(next)) => at = next,
            Term::Scalar(Branch::Branch { condition, yes, no })
                if !filter && no == progress.latch =>
            {
                let (compare, args) = shape.primitive(condition, Op::U64Lt)?;
                if !seen.contains(&compare) || args != [rank, geometry.full] {
                    return None;
                }
                filter = true;
                at = yes;
            }
            _ => return None,
        }
    }
    if !emitted {
        return None;
    }
    let Action::CollectionPush { value, .. } = shape.action(push) else {
        return None;
    };
    let (position, length, fields) = packed(shape, geometry, *value, push)?;
    let [prefix, stride] = binary(shape, position, Op::U64Add, push)?;
    let [index, width] = binary(shape, stride, Op::U64Mul, push)?;
    if index != rank
        || shape.u64(length)? != geometry.width
        || shape.u64(width)? != geometry.width
        || binary(shape, prefix, Op::U64Sub, push)? != [geometry.first, geometry.begin]
    {
        return None;
    }
    let yields = geometry.maximum_span / geometry.width;
    let visits = yields.checked_add(1)?;
    if visits > crate::native_artifact::program::prepare::collection_progress::range_maximum() {
        return None;
    }
    Some((
        Initializer {
            collection,
            cursor,
            begin: builder.begin(),
            header: progress.header,
            push,
            finish: builder.finish(),
            open_row: None,
            yields,
            visits,
            maximum_copy_bytes_per_push: yields.checked_mul(8)?,
            filter_sites: [1, 1],
        },
        builder.output(),
        fields,
    ))
}

fn tokens(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    id: u32,
    tail: &Tail,
    geometry: Geometry,
) -> Option<Blocks> {
    let (init, row, fields) = full_tokens(shape, id, &geometry)?;
    let (append, updated, token) =
        shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .find_map(|(site, block)| {
                let Action::LibraryCall {
                    template,
                    operands,
                    output,
                } = block.action()
                else {
                    return None;
                };
                let &[prior, word] = operands.as_ref() else {
                    return None;
                };
                (block.iteration() == Some(id)
                    && template.primitive() == Primitive::SequenceAppend
                    && prior == row)
                    .then_some((site as Site, *output, word))
            })?;
    let (position, length, last_fields) = packed(shape, &geometry, token, append)?;
    if last_fields != fields
        || binary(shape, position, Op::U64Sub, append)? != [geometry.next, geometry.begin]
        || !shape.definition_precedes(init.finish, append)
    {
        return None;
    }
    let (_, [(remainder, at), (absent, _)]) =
        shape.values_selected_by(length, geometry.last, append)?;
    if binary(shape, remainder, Op::U64Sub, at)? != [geometry.length, geometry.next]
        || shape.u64(absent)? != 0
    {
        return None;
    }
    let ready = branches(shape, id).find_map(|(branch, test)| {
        if !shape.true_edge_precedes(branch, append) {
            return None;
        }
        let eligible = binary(shape, test, Op::BoolAnd, branch).map_or(test, |pair| pair[1]);
        let [actual, minimum] = binary(shape, eligible, Op::U64Ge, branch)?;
        (actual == length && shape.u64(minimum)? >= 4).then_some(test)
    })?;
    let tokens = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let Action::LibraryCall {
                template, operands, ..
            } = block.action()
            else {
                return None;
            };
            let &[joined] = operands.as_ref() else {
                return None;
            };
            if block.iteration() != Some(id) || template.primitive() != Primitive::SequenceLength {
                return None;
            }
            let (_, [(new, used), (prior, idle)]) =
                shape.values_selected_by(joined, ready, site as Site)?;
            (new == updated
                && prior == row
                && shape.definition_precedes(append, used)
                && shape.definition_precedes(init.finish, idle))
            .then_some(joined)
        })?;
    let input = dag.row_length(geometry.port, CompactPortKind::U8)?;
    let last = dag.with_constant(WorkOp::SaturatingSubtract, input, 1)?;
    let active = dag.with_constant(WorkOp::FloorDivide, last, geometry.minimum_advance)?;
    let mut scopes = vec![WriterScope {
        source: id,
        parent: None,
        header: tail.header(),
        latch: tail.latch(),
        active,
        terminal: dag.constant(1),
        domain: VisitDomain::WholeCall,
    }];
    let mut actions = BTreeMap::new();
    let budget = InitializerBudget {
        extent: RowExtent {
            exact: None,
            minimum: 0,
            upper: dag.constant(init.yields),
            reservation: None,
        },
        visits: dag.constant(init.visits),
        copy_bytes: dag.constant(init.maximum_copy_bytes_per_push),
    };
    cover_counted_initializer(
        shape,
        dag,
        &mut scopes,
        &mut actions,
        &init,
        CompactPortKind::U64Row,
        budget,
    )
    .ok()?;
    let maximum_tokens = init.yields.checked_add(1)?;
    let count = dag.constant(maximum_tokens);
    bounded_append(dag, append, count, [row, updated, token], &mut actions).ok()?;
    for (child_id, cycle) in shape.plan().iterations().iter().enumerate() {
        let Loop::Tail(child) = cycle else { continue };
        if child.parent() == Some(id)
            && let Some(proof) = histogram(shape, dag, &geometry, child_id as u32, child)
        {
            scopes.push(proof);
        }
    }
    Some(Blocks {
        fields,
        geometry,
        tokens,
        append,
        maximum_tokens,
        scopes,
        actions,
    })
}

/// These two literal histograms cover the initial prefix and the final
/// remainder. Their sibling match intervals cannot extend their visits.
fn histogram(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    geometry: &Geometry,
    id: u32,
    child: &Tail,
) -> Option<WriterScope> {
    let init = child.initialize();
    let &[_, start, count, zero, _] = shape.pack(child.seed(), init)? else {
        return None;
    };
    let &[_, _, limit, next, _] = shape.pack(child.next(), child.latch())? else {
        return None;
    };
    let (rank, cap) = shape.rank_guard(id, child)?;
    if shape.u64(zero)? != 0
        || shape.lane(child.carrier(), rank)? != 3
        || cap != limit
        || shape.lane(child.carrier(), limit)? != 2
        || !add_is(shape, next, rank, 1, child.latch())
        || !branches(shape, id).any(|(guard, test)| {
            binary(shape, test, Op::U64Lt, guard) == Some([rank, limit])
                && shape.true_edge_precedes(guard, child.latch())
        })
    {
        return None;
    }
    shape.tail_geometry(id, child)?;
    let maximum = if start == geometry.begin
        && binary(shape, count, Op::U64Sub, init)? == [geometry.first, geometry.begin]
    {
        geometry.prefix_maximum
    } else if start == geometry.next {
        let (_, [(remainder, at), (empty, _)]) =
            shape.values_selected_by(count, geometry.last, init)?;
        if shape.u64(empty)? != 0
            || binary(shape, remainder, Op::U64Sub, at)? != [geometry.length, geometry.next]
        {
            return None;
        }
        geometry.width - 1
    } else {
        return None;
    };
    Some(WriterScope {
        source: id,
        parent: child.parent(),
        header: child.header(),
        latch: child.latch(),
        active: dag.constant(maximum),
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    })
}
