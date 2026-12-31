//! Trace the binary-tree table's extent through its immutable row updates.
use super::{
    Action, CompactPortKind, Kind, Loop, Op, Primitive, Scalar, Tail, Value, admission,
    latest_write::{Place, Resolver},
    shapes::{Shape, Site},
};
use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;
use mech_engine::{
    ComprehensionKind,
    native_artifact::{NativeCollectionResult, NativeCollectionSource as Source},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(super) struct Proof {
    collection: u32,
    cursor_backedge: [Site; 2],
    source_lane: usize,
    initializers: BTreeSet<Site>,
    #[serde(skip)]
    replacements: BTreeSet<Site>,
    #[serde(skip)]
    row_values: BTreeSet<u32>,
    initialized_elements: u64,
    emissions_per_rebase: u64,
    visits_per_rebase: u64,
    maximum_materialized_bytes: u64,
    schedule: Option<Schedule>,
}

impl Proof {
    pub(super) fn resource_domain(&self) -> Option<RebaseDomain> {
        let schedule = self.schedule.as_ref()?;
        let slide = schedule.advance_cap;
        if slide == 0 || schedule.first_slide_cap != slide || !schedule.outer_keeps_next_slide {
            return None;
        }
        Some(RebaseDomain {
            collection: self.collection,
            backedge: self.cursor_backedge,
            slide,
            visits: self.visits_per_rebase,
            elements: self.initialized_elements,
            bytes: self.maximum_materialized_bytes,
            replacements: self.replacements.clone(),
            row_values: self.row_values.clone(),
        })
    }
}

pub(super) struct RebaseDomain {
    pub collection: u32,
    pub backedge: [Site; 2],
    pub slide: u64,
    pub visits: u64,
    pub elements: u64,
    pub bytes: u64,
    pub replacements: BTreeSet<Site>,
    pub row_values: BTreeSet<u32>,
}

#[derive(Serialize)]
struct Schedule {
    slide_lane: u32,
    rebase_guard: Site,
    first_slide_cap: u64,
    advance_cap: u64,
    outer_keeps_next_slide: bool,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    scan_id: u32,
    scan: &Tail,
    position: Value,
    remaining: Value,
    input_lane: u32,
) -> Option<Proof> {
    let resolver = Resolver::new(shape);
    let carried: BTreeMap<_, _> = resolver
        .tails
        .values()
        .map(|&(id, tail)| (tail.carrier().get(), (id, tail)))
        .collect();
    let maps: BTreeMap<_, _> = shape
        .plan()
        .collections()
        .iter()
        .enumerate()
        .filter_map(|(id, builder)| {
            let id = id as u32;
            let (progress, input) = row_map(shape, id)?;
            Some((builder.output().get(), (id, progress, input)))
        })
        .collect();
    let (&_, &(collection, progress, input)) = maps.iter().find(|(_, (id, _, input))| {
        let at = shape.plan().collections()[*id as usize].begin();
        shape.scope(at) == Some(scan_id) && shape.lane(scan.carrier(), *input).is_some()
    })?;
    let start = shape.plan().collections()[collection as usize].begin();
    let source_lane = shape.lane(scan.carrier(), input)? as usize;
    let mut pending = vec![Place::value(input, start)];
    let mut seen = BTreeSet::new();
    let mut initializers = BTreeSet::new();
    let mut replacements = BTreeSet::new();
    let mut row_values = BTreeSet::new();
    let mut extent = None;
    while let Some(place) = pending.pop() {
        let is_word_row = |place: &Place| {
            place.fields.is_empty()
                && admission::LayoutDomain::UnsignedRows.row(shape.plan().values()
                    [place.value.get() as usize].definition().body()) == Some(CompactPortKind::U16Row)
        };
        if is_word_row(&place) {
            row_values.insert(place.value.get());
        }
        let place = resolver.resolve(place);
        if is_word_row(&place) {
            row_values.insert(place.value.get());
        }
        if !seen.insert((place.value.get(), place.at, place.fields.clone())) {
            continue;
        }
        if let Some(&(_, tail)) = carried.get(&place.value.get()) {
            let (&ordinal, rest) = place.fields.split_first()?;
            let start = tail.initialize();
            let end = tail.latch();
            let seed = *shape.pack(tail.seed(), start)?.get(ordinal)?;
            let next = *shape.pack(tail.next(), end)?.get(ordinal)?;
            pending.push(Place {
                value: seed,
                at: start,
                fields: rest.to_vec(),
            });
            pending.push(Place {
                value: next,
                at: end,
                fields: rest.to_vec(),
            });
            continue;
        }
        if let Some(&(_, tail)) = resolver.tails.get(&place.value.get()) {
            if !shape.definition_precedes(tail.exit(), place.at) {
                return None;
            }
            pending.push(place.copy_from(tail.returned(), tail.finish()));
            continue;
        }
        if let Some(joins) = resolver.copies(&place) {
            pending.extend(joins);
            continue;
        }
        if !place.fields.is_empty() {
            return None;
        }
        // A checked row view keeps the element and owner. Account for
        // both values and prove the initializer dominates the view.
        let (row, at) = shape.row_input(place.value, place.at, shape.scope(place.at))?;
        if row != place.value {
            pending.push(Place::value(row, at));
            continue;
        }
        if let Some((id, builder)) = shape
            .plan()
            .collections()
            .iter()
            .enumerate()
            .find(|(_, builder)| builder.output() == place.value)
        {
            if !shape.definition_precedes(builder.finish(), place.at) {
                return None;
            }
            if let Some(&(_, _, input)) = maps.get(&place.value.get()) {
                pending.push(Place::value(input, builder.begin()));
                continue;
            }
            let &[cursor] = builder.generators() else {
                return None;
            };
            let Loop::Collection(cursor) = &shape.plan().iterations()[cursor as usize] else {
                return None;
            };
            let Source::U64Range(range) = cursor.source() else {
                return None;
            };
            let last = shape.u64(range.operands()[1])?;
            let initial = shape.zero_row(
                id,
                CompactPortKind::U16Row,
                builder.parent(),
                place.at,
                last,
            )?;
            if extent
                .replace(initial.yields)
                .is_some_and(|old| old != initial.yields)
            {
                return None;
            }
            initializers.insert(initial.finish);
            continue;
        }
        let site = shape.site(place.value)?;
        if let Action::LibraryCall {
            template,
            operands,
            output,
        } = shape.action(site)
            && template.primitive() == Primitive::MatrixIndexedReplace
            && *output == place.value
            && shape.definition_precedes(site, place.at)
            && let [source, _, _] = operands.as_ref()
        {
            replacements.insert(site);
            pending.push(Place::value(*source, site));
        } else {
            return None;
        }
    }
    let extent = extent?;
    Some(Proof {
        collection,
        cursor_backedge: [progress.latch, progress.header],
        source_lane,
        initializers,
        replacements,
        row_values,
        initialized_elements: extent,
        emissions_per_rebase: extent,
        visits_per_rebase: extent.checked_add(1)?,
        maximum_materialized_bytes: extent.checked_mul(2)?,
        schedule: schedule(
            shape, &resolver, scan, position, remaining, input_lane, start,
        ),
    })
}

/// A fence either advances by the fixed stride or ends at the input length.
/// The comparison can send a final partial window directly to the end.
fn slide_step(
    shape: &Shape<'_, '_>,
    value: Value,
    at: Site,
) -> Option<(Value, u64, u64)> {
    let (branch, predicate, [available, step]) = shape.boolean_selection(value, at)?;
    let (compare, &[tested, cutoff]) = shape.primitive(predicate, Op::U64Lt)? else {
        return None;
    };
    let stride = shape.u64(step)?;
    let cutoff = shape.u64(cutoff)?;
    (available == tested
        && stride != 0
        && stride <= cutoff
        && shape.current_precedes(&[compare], branch, shape.scope(at)))
        .then_some((available, stride, cutoff))
}

fn schedule(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    scan: &Tail,
    position: Value,
    remaining: Value,
    input_lane: u32,
    builder: Site,
) -> Option<Schedule> {
    let parent = scan.parent()?;
    let Loop::Tail(outer) = &shape.plan().iterations()[parent as usize] else {
        return None;
    };
    let (guard, test, lane, slide) =
        shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .find_map(|(site, _)| {
                let site = site as Site;
                let (test, _, _) = shape.branch(site)?;
                let (compare, &[cursor, slide]) = shape.primitive(test, Op::U64Eq)? else {
                    return None;
                };
                let lane = shape.lane(scan.carrier(), slide)?;
                (cursor == position
                    && shape.definition_precedes(compare, site)
                    && shape.true_edge_precedes(site, builder))
                .then_some((site, test, lane, slide))
            })?;
    let next = shape.pack(scan.next(), scan.latch())?;
    let carried = shape.packed_source(*next.get(lane as usize)?, scan.latch());
    let (_, [(advanced, at), (unchanged, _)]) =
        shape.values_selected_by(carried, test, scan.latch())?;
    let (add, &[advanced_from, increment]) = shape.primitive(advanced, Op::U64WrappingAdd)? else {
        return None;
    };
    let (available, step, cutoff) = slide_step(shape, increment, add)?;
    if unchanged != slide
        || advanced_from != position
        || available != remaining
        || !shape.definition_precedes(add, at)
    {
        return None;
    }
    let init = scan.initialize();
    let seed = shape.pack(scan.seed(), init)?;
    let outer_slide = shape.lane(outer.carrier(), seed[lane as usize])?;
    let outer_input = shape.lane(outer.carrier(), seed[input_lane as usize])?;
    let outer_init = outer.initialize();
    let outer_seed = shape.pack(outer.seed(), outer_init)?;
    let initial_slide = outer_seed[outer_slide as usize];
    let (length, cap, first_cutoff) = slide_step(shape, initial_slide, outer_init)?;
    let length_site = shape.site(length)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(length_site)
    else {
        return None;
    };
    if template.primitive() != Primitive::SequenceLength
        || *output != length
        || operands.as_ref() != [outer_seed[outer_input as usize]]
        || cap == 0
        || cap != step
        || cutoff != first_cutoff
        || shape.lane(scan.carrier(), slide) != Some(lane)
    {
        return None;
    }
    let scan_return = shape.pack(scan.returned(), scan.finish())?;
    let slot = scan_return
        .iter()
        .position(|&value| shape.packed_source(value, scan.finish()) == carried)?;
    let outer_next = shape.pack(outer.next(), outer.latch())?[outer_slide as usize];
    let source = resolve.resolve(Place::value(outer_next, outer.latch()));
    if source.value != scan.result()
        || source.fields != [slot]
        || !shape.definition_precedes(scan.exit(), source.at)
    {
        return None;
    }
    // A rebase occurs only at a positive multiple of cap strictly before N.
    // The last partial interval sets the slide to N, where no visit occurs.
    Some(Schedule {
        slide_lane: lane,
        rebase_guard: guard,
        first_slide_cap: cap,
        advance_cap: step,
        outer_keeps_next_slide: true,
    })
}

pub(super) fn row_map(shape: &Shape<'_, '_>, id: u32) -> Option<(CollectionProgress, Value)> {
    let builder = &shape.plan().collections()[id as usize];
    let &[generator] = builder.generators() else {
        return None;
    };
    let Loop::Collection(cursor) = &shape.plan().iterations()[generator as usize] else {
        return None;
    };
    let Source::Value(input) = *cursor.source() else {
        return None;
    };
    let row = shape.plan().values()[input.get() as usize]
        .definition()
        .body();
    let progress = CollectionProgress::derive(shape.facts, generator).ok()?;
    let result = shape.plan().values()[builder.output().get() as usize]
        .definition()
        .body();
    let Action::CollectionPush { value, .. } = shape.action(builder.push()) else {
        return None;
    };
    let layout = admission::LayoutDomain::UnsignedRows;
    if layout.row(row) != Some(CompactPortKind::U16Row)
        || layout.row(result) != Some(CompactPortKind::U16Row)
        || builder.kind() != ComprehensionKind::MatrixPreserveShape
        || !matches!(builder.result(), NativeCollectionResult::Materialized)
        || shape.kind(*value) != Some(Kind::U16)
        || builder.parent() != cursor.parent()
        || !shape.definition_precedes(builder.begin(), progress.initialize)
        || !shape.definition_precedes(progress.exit, builder.finish())
        || !shape.definition_precedes(builder.push(), progress.latch)
        || shape
            .plan()
            .iterations()
            .iter()
            .any(|cycle| cycle.as_ref().parent() == Some(generator))
    {
        return None;
    }
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .all(|(site, block)| {
            block.iteration() != Some(generator)
                || match block.action() {
                    Action::CollectionElement { iteration } => {
                        *iteration == generator && site as Site == progress.body
                    }
                    Action::CollectionPush { collection, .. } => {
                        *collection == id && site as Site == builder.push()
                    }
                    Action::Latch { iteration } => {
                        *iteration == generator && site as Site == progress.latch
                    }
                    Action::Scalar(
                        Scalar::None | Scalar::Primitive { .. } | Scalar::Copy { .. },
                    ) => true,
                    _ => false,
                }
        })
        .then_some((progress, input))
}

pub(super) fn halfword_epoch_map(
    shape: &Shape<'_, '_>,
    mapped: Value,
    use_site: Site,
    window: u64,
) -> Option<(Value, Site)> {
    // Locate the row through the builder that publishes it at collection finish.
    let (index, builder) = shape
        .plan()
        .collections()
        .iter()
        .enumerate()
        .find(|(_, builder)| builder.output() == mapped)?;
    let finish = builder.finish();
    let Action::CollectionFinish { collection } = shape.action(finish) else {
        return None;
    };
    if *collection as usize != index {
        return None;
    }
    let &[cursor] = builder.generators() else {
        return None;
    };
    let Loop::Collection(generator) = shape.plan().iterations().get(cursor as usize)? else {
        return None;
    };
    let (progress, input) = row_map(shape, *collection)?;
    let push = builder.push();
    let Action::CollectionPush {
        value,
        collection: id,
    } = shape.action(push)
    else {
        return None;
    };
    let &[choice] = super::huffman_tree::scalar(shape, *value, Op::U64ToU16, push)? else {
        return None;
    };
    let (gate, test, [(zero, _), (decreased, no)]) =
        shape.conditional_copies(choice, shape.site(*value)?)?;
    let [old, width] = super::huffman_tree::binary(shape, test, Op::U64Lt, gate)?;
    let [prior, decrement] = super::huffman_tree::binary(shape, decreased, Op::U64Sub, no)?;
    if shape.u64(width) != Some(window) || prior != old || shape.u64(decrement) != Some(window) {
        return None;
    }
    let &[element] = super::huffman_tree::scalar(shape, old, Op::U16ToU64, gate)? else {
        return None;
    };
    (collection == id
        && generator.element() == Some(element)
        && shape.u64(zero) == Some(0)
        && shape.definition_precedes(progress.body, gate)
        && shape.definition_precedes(finish, use_site))
    .then_some((input, finish))
}
