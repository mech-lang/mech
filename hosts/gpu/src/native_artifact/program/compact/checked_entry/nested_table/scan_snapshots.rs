//! Bind the previous block's observation row to its own carried coordinates.
use super::{
    CompactPortKind, Loop, Place, Resolver, RowVersion, Shape, SourceValue as Value, Tail,
    scan_rows, scan_values::Transport,
};
use serde::Serialize;

#[derive(Clone, Serialize)]
pub(super) struct Proof {
    pub(super) comparison: u32,
    previous: [Lane; 3],
    previous_count_lane: u32,
    collected: RowVersion,
    collected_fields: [usize; 2],
    initializer: u32,
    initialized_elements: u64,
}

#[derive(Clone, Serialize)]
struct Lane {
    scope: u32,
    carrier: Value,
    field: u32,
}

impl Proof {
    pub(super) fn retains(&self, transport: &Transport<'_, '_>, place: &Place) -> bool {
        let shape = transport.shape;
        self.previous.iter().any(|lane| {
            shape
                .facts
                .lexical_ancestor(Some(lane.scope), shape.scope(place.at))
                && ((place.value == lane.carrier && place.fields == [lane.field as usize])
                    || (place.fields.is_empty()
                        && shape.lane(lane.carrier, place.value) == Some(lane.field)
                        && shape
                            .site(place.value)
                            .is_some_and(|site| transport.available(site, place.at))))
        })
    }
}

pub(super) fn derive(shape: &Shape<'_, '_>, scan: u32, plan: u32) -> Option<Proof> {
    let iterations = shape.plan().iterations();
    let Loop::Tail(collector) = iterations.get(scan as usize)? else {
        return None;
    };
    let Loop::Tail(planner) = iterations.get(plan as usize)? else {
        return None;
    };
    let outer_id = collector.parent()?;
    let Loop::Tail(outer) = iterations.get(outer_id as usize)? else {
        return None;
    };
    if planner.parent() != Some(outer_id) {
        return None;
    }
    shape.tail_geometry(scan, collector)?;
    shape.tail_geometry(plan, planner)?;
    shape.tail_geometry(outer_id, outer)?;
    let resolver = Resolver::new(shape);
    iterations.iter().enumerate().find_map(|(id, iteration)| {
        let Loop::Tail(compare) = iteration else {
            return None;
        };
        if compare.parent() != Some(plan) {
            return None;
        }
        let id = id as u32;
        shape.tail_geometry(id, compare)?;
        let &[
            current,
            previous,
            current_count,
            previous_count,
            zero,
            total,
        ] = shape.pack(compare.seed(), compare.initialize())?
        else {
            return None;
        };
        let (rank, limit) = shape.rank_guard(id, compare)?;
        let initialized_elements = shape.u64(limit)?;
        let kind = CompactPortKind::U32Row;
        if scan_rows::kind(shape, current) != Some(kind)
            || scan_rows::kind(shape, previous) != Some(kind)
            || shape.lane(compare.carrier(), rank) != Some(4)
            || [zero, total]
                .into_iter()
                .any(|value| shape.u64(value) != Some(0))
            || !(0..4).all(|lane| shape.invariant_lane(compare, lane))
        {
            return None;
        }

        let (prior, row_field) = carried(
            shape, &resolver, outer, planner, collector, previous, current,
        )?;
        let (prior_count, count_field) = carried(
            shape,
            &resolver,
            outer,
            planner,
            collector,
            previous_count,
            current_count,
        )?;
        let (outer_lane, planner_lane) = prior;
        let collector_init = collector.initialize();
        if shape
            .pack(collector.seed(), collector_init)?
            .iter()
            .any(|&value| {
                let source = resolver.resolve(Place::value(value, collector_init));
                source.value == outer.carrier()
                    && source.fields.first() == Some(&(outer_lane as usize))
            })
        {
            return None;
        }
        let outer_seed = shape.pack(outer.seed(), outer.initialize())?;
        if shape.u64(*outer_seed.get(prior_count.0 as usize)?) != Some(0) {
            return None;
        }
        let initial = *outer_seed.get(outer_lane as usize)?;
        let initial = shape.packed_source(initial, outer.initialize());
        let initializer = shape
            .plan()
            .collections()
            .iter()
            .position(|builder| builder.output() == initial)?;
        let zero = shape.zero_row(
            initializer,
            kind,
            outer.parent(),
            outer.initialize(),
            initialized_elements,
        )?;
        if zero.yields != initialized_elements {
            return None;
        }
        Some(Proof {
            comparison: id,
            previous: [
                Lane {
                    scope: outer_id,
                    carrier: outer.carrier(),
                    field: outer_lane,
                },
                Lane {
                    scope: plan,
                    carrier: planner.carrier(),
                    field: planner_lane,
                },
                Lane {
                    scope: id,
                    carrier: compare.carrier(),
                    field: 1,
                },
            ],
            previous_count_lane: prior_count.0,
            collected: RowVersion {
                value: collector.result(),
                at: collector.exit(),
            },
            collected_fields: [row_field, count_field],
            initializer: zero.collection,
            initialized_elements,
        })
    })
}

fn carried(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    outer: &Tail,
    planner: &Tail,
    collector: &Tail,
    previous: Value,
    current: Value,
) -> Option<((u32, u32), usize)> {
    let previous_lane = shape.lane(planner.carrier(), previous)?;
    let current_lane = shape.lane(planner.carrier(), current)?;
    if previous_lane == current_lane
        || !shape.invariant_lane(planner, previous_lane)
        || !shape.invariant_lane(planner, current_lane)
    {
        return None;
    }
    let init = planner.initialize();
    let seed = shape.pack(planner.seed(), init)?;
    let previous = shape.lane(outer.carrier(), *seed.get(previous_lane as usize)?)?;
    let current = resolver.resolve(Place::value(*seed.get(current_lane as usize)?, init));
    let carried = *shape
        .pack(outer.next(), outer.latch())?
        .get(previous as usize)?;
    let carried = resolver.resolve(Place::value(carried, outer.latch()));
    let &[field] = current.fields.as_slice() else {
        return None;
    };
    (current.value == collector.result()
        && carried.same(&current)
        && [carried.at, current.at]
            .into_iter()
            .all(|at| shape.definition_precedes(collector.exit(), at)))
    .then_some(((previous, previous_lane), field))
}
