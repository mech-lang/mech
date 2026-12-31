//! Bound the actual prices used by the packed path's unsigned cost comparison.
use super::{
    Action, CompactPortKind, Kind, Loop, Op, Place, Primitive, ResourceMembers, Shape, Site,
    SourceValue as Value, Tail, binary, parse_passes, scan_rows, scan_selectors,
    scan_values::{Transport, available},
};
use mech_core::ValueData;
use mech_engine::native_artifact::NativeScalarAggregateAction as AggregateAction;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) maximum_price: u64,
    fixed: Site,
    blend: Site,
    rebuild: Site,
    canonical: Vec<u32>,
    maximum_width: u64,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    pass: &parse_passes::Proof,
    path: &Tail,
    members: &ResourceMembers<'_>,
) -> Option<Proof> {
    let rows = &pass.rows;
    let (blend, blend_active) = price_write(shape, rows.initialized_model, rows.price_elements)?;
    let (rebuild, more) = price_write(shape, rows.updated_model, rows.price_elements)?;
    let initialize = tail(shape, rows.initialized_model)?;
    let update = tail(shape, rows.updated_model)?;
    let blend_seed = shape.pack(initialize.seed(), initialize.initialize())?;
    let update_seed = shape.pack(update.seed(), update.initialize())?;
    let &[_, words, _, _] = update_seed else {
        return None;
    };
    if shape.frame_projection(words) != Some((rows.tallied, 1))
        || shape.pack(path.seed(), path.initialize())?.get(4) != Some(&rows.current_model)
    {
        return None;
    }
    let (maximum_width, canonical) = code_widths(shape, rows.code_scope, members)?;
    let blend_max = blend_price(shape, initialize, blend, blend_active)?;
    let rebuild_max = rebuild_price(shape, update, rebuild, more, maximum_width)?;
    let Action::LibraryCall { operands, .. } = shape.action(rows.fixed_model) else {
        return None;
    };
    let fixed = *operands.first()?;
    let fixed_max = constant_words(shape, fixed)?;
    let maximum_price = blend_max.max(rebuild_max).max(fixed_max);
    // The current price row and both input rows may come from prior
    // blocks. Check each logical root and both preserving producers.
    let values = Transport::new(shape);
    let updates = BTreeMap::from([
        (
            initialize.result().get(),
            (initialize.exit(), maximum_price),
        ),
        (update.result().get(), (update.exit(), maximum_price)),
    ]);
    for (row, at) in [
        (rows.current_model, path.initialize()),
        (*blend_seed.first()?, initialize.initialize()),
        (*update_seed.first()?, update.initialize()),
    ] {
        if row_maximum(&values, Place::value(row, at), &updates, false)? > maximum_price {
            return None;
        }
    }
    Some(Proof {
        maximum_price,
        fixed: rows.fixed_model,
        blend,
        rebuild,
        canonical,
        maximum_width,
    })
}

fn tail<'p>(shape: &Shape<'_, 'p>, id: u32) -> Option<&'p Tail> {
    let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
        return None;
    };
    Some(tail)
}

fn price_write(shape: &Shape<'_, '_>, id: u32, elements: u64) -> Option<(Site, Value)> {
    let walk = tail(shape, id)?;
    shape.tail_geometry(id, walk)?;
    let latch = walk.latch();
    let next = *shape.pack(walk.next(), latch)?.first()?;
    let (guard, more, _) = shape.boolean_selection(next, latch)?;
    let (_, [(updated, at), (idle, _)]) = shape.values_selected_by(next, more, latch)?;
    let (write, [old, _, _]) =
        parse_passes::call(shape, updated, Primitive::MatrixIndexedReplace, at)?;
    let [rank, limit] = binary(shape, more, Op::U64Lt, guard)?;
    let lane = shape.lane(walk.carrier(), rank)? as usize;
    let fields = shape.pack(walk.seed(), walk.initialize())?;
    let advanced = *shape.pack(walk.next(), latch)?.get(lane)?;
    if shape.u64(*fields.get(lane)?) != Some(3)
        || shape.u64(limit) != Some(elements)
        || shape.lane(walk.carrier(), old) != Some(0)
        || idle != old
        || binary(shape, advanced, Op::U64Add, latch)
            .is_none_or(|[position, one]| position != rank || shape.u64(one) != Some(1))
        || shape.packed_source(walk.returned(), walk.finish()) != old
        || !shape.true_edge_precedes(guard, write)
    {
        return None;
    }
    Some((write, more))
}

pub(super) fn narrow(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<Value> {
    let (convert, &[masked]) = shape.primitive(value, Op::U64ToU32)? else {
        return None;
    };
    let [word, mask] = binary(shape, masked, Op::U64BitAnd, convert)?;
    (shape.u64(mask) == Some(u64::from(u32::MAX)) && shape.definition_precedes(convert, at))
        .then_some(word)
}

pub(super) fn widen(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<Value> {
    let (convert, &[word]) = shape.primitive(value, Op::U32ToU64)? else {
        return None;
    };
    available(shape, convert, at).then_some(word)
}

fn blend_price(shape: &Shape<'_, '_>, walk: &Tail, write: Site, more: Value) -> Option<u64> {
    let Action::LibraryCall { operands, .. } = shape.action(write) else {
        return None;
    };
    let &[row, word, _] = operands.as_ref() else {
        return None;
    };
    let result = narrow(shape, word, write)?;
    let [weighted, divisor] = binary(shape, result, Op::U64Div, write)?;
    let [left, right] = binary(shape, weighted, Op::U64Add, write)?;
    let [default, weight] = binary(shape, left, Op::U64Mul, write)?;
    let [current, residual] = binary(shape, right, Op::U64Mul, write)?;
    let [units, same_weight] = binary(shape, residual, Op::U64Sub, write)?;
    let old = widen(shape, current, write)?;
    let (_, [(live, live_at), (empty, _)]) = shape.values_selected_by(old, more, write)?;
    let (source, _, _) = shape.guarded_u32(live, live_at)?;
    let lane = shape.lane(walk.carrier(), weight)?;
    let start = *shape
        .pack(walk.seed(), walk.initialize())?
        .get(lane as usize)?;
    let values = Transport::new(shape);
    let maximum_weight = scan_selectors::range(&values, start, walk.initialize(), None)?.maximum;
    if shape.u64(divisor) != Some(8)
        || shape.u64(units) != Some(8)
        || same_weight != weight
        || maximum_weight > 8
        || !shape.invariant_lane(walk, lane)
        || !shape.is_zero_u32(empty)
        || source != row
    {
        return None;
    }
    let [base, scaled_extra] = binary(shape, default, Op::U64Add, write)?;
    let [extra, scale] = binary(shape, scaled_extra, Op::U64Mul, write)?;
    if shape.u64(scale) != Some(16) {
        return None;
    }
    let mut maximum_base = 0;
    let inherited = values.sources_until(
        Place::value(base, write),
        |p| p.value == walk.carrier(),
        |_| Some(()),
    )?;
    let seed = shape.pack(walk.seed(), walk.initialize())?;
    for source in inherited {
        let ceiling = if source.value == walk.carrier() {
            let &[lane] = source.fields.as_slice() else {
                return None;
            };
            if !shape.invariant_lane(walk, lane as u32) {
                return None;
            }
            let price = *seed.get(lane)?;
            scan_selectors::range(&values, price, walk.initialize(), None)
                .map(|range| range.maximum)
                .or_else(|| byte_price(shape, price, walk.initialize()))?
        } else {
            if !source.fields.is_empty() {
                return None;
            }
            shape.u64(source.value)?
        };
        maximum_base = maximum_base.max(ceiling);
    }
    // The two coefficients are nonnegative and sum to the divisor.
    maximum_base.checked_add(extra_upper(shape, extra, more, write)?.checked_mul(16)?)
}

fn byte_price(shape: &Shape<'_, '_>, price: Value, use_site: Site) -> Option<u64> {
    let site = shape.site(price)?;
    let AggregateAction::Observe {
        source,
        offset,
        ordinal: None,
        guards,
        output,
    } = shape.facts.scalar_aggregates().action(site as usize)?
    else {
        return None;
    };
    if *output != price || !guards.is_empty() || !available(shape, site, use_site) {
        return None;
    }
    let fields = shape.pack(*source, site)?;
    if fields
        .iter()
        .any(|&field| shape.kind(field) != Some(Kind::U64))
    {
        return None;
    }
    let (widen, &[byte]) = shape.primitive(*fields.get(*offset)?, Op::U8ToU64)? else {
        return None;
    };
    (shape.kind(byte) == Some(Kind::U8) && available(shape, widen, site))
        .then_some(u64::from(u8::MAX))
}

fn rebuild_price(
    shape: &Shape<'_, '_>,
    walk: &Tail,
    write: Site,
    more: Value,
    maximum_width: u64,
) -> Option<u64> {
    let Action::LibraryCall { operands, .. } = shape.action(write) else {
        return None;
    };
    let &[_, word, _] = operands.as_ref() else {
        return None;
    };
    let result = narrow(shape, word, write)?;
    let [total, scale] = binary(shape, result, Op::U64Mul, write)?;
    let [price, extra] = binary(shape, total, Op::U64Add, write)?;
    let (test, nonzero, [width, fallback]) = shape.boolean_selection(price, write)?;
    let [checked, zero] = binary(shape, nonzero, Op::U64Ne, test)?;
    let (_, [(live, before), (empty, _)]) = shape.values_selected_by(width, more, test)?;
    let [raw, shift] = binary(shape, live, Op::U64ShrWrap, before)?;
    let (input, _, _) = shape.guarded_u32(widen(shape, raw, before)?, shape.site(raw)?)?;
    if width != checked
        || shape.u64(zero) != Some(0)
        || shape.u64(empty) != Some(0)
        || shape.u64(shift) != Some(16)
        || shape.u64(scale) != Some(16)
        || shape.lane(walk.carrier(), input) != Some(1)
        || !shape.invariant_lane(walk, 1)
    {
        return None;
    }
    let values = Transport::new(shape);
    let fallback = scan_selectors::range(&values, fallback, write, None)?.maximum;
    let extra = extra_upper(shape, extra, more, write)?;
    maximum_width
        .max(fallback)
        .checked_add(extra)?
        .checked_mul(16)
}

fn extra_upper(shape: &Shape<'_, '_>, extra: Value, more: Value, at: Site) -> Option<u64> {
    let [word, shift] = binary(shape, extra, Op::U64ShrWrap, at)?;
    let (_, entry, _) = shape.guarded_widening(word, more, shape.site(extra)?, Kind::U16)?;
    (shape.kind(entry) == Some(Kind::U16) && shape.u64(shift) == Some(9))
        .then_some(u64::from(u16::MAX) >> 9)
}

fn code_widths(
    shape: &Shape<'_, '_>,
    id: u32,
    members: &ResourceMembers<'_>,
) -> Option<(u64, Vec<u32>)> {
    let phase = tail(shape, id)?;
    let latch = phase.latch();
    let progress = members.phases.get(&id)?.as_ref().ok()?;
    let rank_lane = progress.phase_lane() as usize;
    let next = shape.pack(phase.next(), latch)?;
    let [rank, one] = binary(shape, *next.get(rank_lane)?, Op::U64Add, latch)?;
    if progress.body_visits != 3 || shape.u64(one) != Some(1) {
        return None;
    }
    let &[tally, _] = shape.pack(phase.returned(), phase.finish())? else {
        return None;
    };
    let &[_, current] = shape.pack(tally, phase.finish())? else {
        return None;
    };
    let words_lane = shape.lane(phase.carrier(), current)? as usize;
    let updated = *next.get(words_lane)?;
    let select = |value, at, tag| {
        super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
            let [position, literal] = binary(shape, test, Op::U64Eq, site)?;
            if position != rank || shape.u64(literal) != Some(tag) {
                return None;
            }
            Some(shape.values_selected_by(value, test, at)?.1)
        })
    };
    let [(code, _), (other, other_at)] = select(updated, latch, 0)?;
    let [(append, append_at), (unchanged, _)] = select(other, other_at, 1)?;
    let (append_site, [before, offset_code, first, length]) =
        parse_passes::call(shape, append, Primitive::SequenceAppendSublist, append_at)?;
    if offset_code != code
        || before != current
        || unchanged != current
        || shape.u64(first) != Some(0)
        || shape.u64(length) != Some(32)
        || !progress.reaches(1, append_site)
        || progress.reaches(0, append_site)
    {
        return None;
    }

    // Phase zero replaces the scratch word row. Phase one appends its
    // current offset code and phase two returns those combined words.
    let mut known = BTreeMap::new();
    let mut canonical = Vec::new();
    for (&child, proof) in members.canonical_words {
        let other = tail(shape, child)?;
        if other.parent() == Some(id) && proof.maximum_width <= 16 {
            let high = proof.maximum_width.checked_shl(16)?;
            known.insert(other.result().get(), (other.exit(), high | 65535));
            canonical.push(child);
        }
    }
    if canonical.is_empty() {
        return None;
    }
    let values = Transport::new(shape);
    let maximum = row_maximum(&values, Place::value(code, append_site), &known, true)?;
    Some((maximum >> 16, canonical))
}

fn row_maximum(
    values: &Transport<'_, '_>,
    start: Place,
    summary: &BTreeMap<u32, (Site, u64)>,
    constant_replacements: bool,
) -> Option<u64> {
    let shape = values.shape;
    let mut pending = vec![start];
    let mut finished = BTreeSet::new();
    let mut maximum = 0;
    while let Some(start) = pending.pop() {
        for source in values.sources_until(
            start,
            |p| summary.contains_key(&p.value.get()),
            |_| Some(()),
        )? {
            let value = source.value;
            if !source.fields.is_empty()
                || scan_rows::kind(shape, value) != Some(CompactPortKind::U32Row)
            {
                return None;
            }
            if !finished.insert((value.get(), source.at)) {
                continue;
            }
            if let Some(&(at, limit)) = summary.get(&value.get()) {
                if !values.available(at, source.at) {
                    return None;
                }
                maximum = maximum.max(limit);
            } else if let Some(limit) = constant_words(shape, value) {
                maximum = maximum.max(limit);
            } else if zero_collection(values, value, source.at) {
                continue;
            } else if let Some((site, [old, extra])) =
                parse_passes::call(shape, value, Primitive::SequenceReserve, source.at)
            {
                if shape.u64(extra) != Some(0) {
                    return None;
                }
                pending.push(Place::value(old, site));
            } else if constant_replacements
                && let Some((site, [old, word, _])) =
                    parse_passes::call(shape, value, Primitive::MatrixIndexedReplace, source.at)
            {
                maximum = maximum.max(u64::from(shape.u32(word)?));
                pending.push(Place::value(old, site));
            } else {
                return None;
            }
        }
    }
    Some(maximum)
}

fn zero_collection(values: &Transport<'_, '_>, row: Value, at: Site) -> bool {
    let shape = values.shape;
    let Some((id, collection)) = shape
        .plan()
        .collections()
        .iter()
        .enumerate()
        .find(|(_, builder)| builder.output() == row)
    else {
        return false;
    };
    if !values.available(collection.finish(), at) {
        return false;
    }
    let mut writes = shape.plan().blocks().iter().filter_map(|block| {
        if let Action::CollectionPush { collection, value } = block.action()
            && *collection == id as u32
        {
            return Some(*value);
        }
        None
    });
    writes.next().is_some_and(|word| shape.is_zero_u32(word))
        && writes.all(|word| shape.is_zero_u32(word))
}

fn constant_words(shape: &Shape<'_, '_>, value: Value) -> Option<u64> {
    let constant = shape
        .plan()
        .constants()
        .iter()
        .find(|c| c.value() == value)?;
    let ValueData::Matrix(rows) = constant.constant().data() else {
        return None;
    };
    let mut maximum = 0;
    let elements = rows.elements();
    for index in 0..elements.len() {
        let ValueData::U32(word) = elements.value_at(index)? else {
            return None;
        };
        maximum = maximum.max(u64::from(word));
    }
    Some(maximum)
}
