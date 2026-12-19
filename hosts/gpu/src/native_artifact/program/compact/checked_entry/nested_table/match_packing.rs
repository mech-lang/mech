//! Check that the packed length, distance and block-relative position cannot
//! overlap the recipe and distance-slot fields read by the token writers.
use super::super::{
    Kind, Op, Primitive, Value,
    huffman_tree::{binary, scalar},
    shapes::{Shape, Site},
    stored_writer::operands_for,
};
use super::{RowVersion, project};
use mech_core::{ValueData, snapshot::SequenceView};
use serde::Serialize;

#[derive(Serialize)]
pub(in super::super) struct Fields {
    pub(in super::super) site: Site,
    pub(in super::super) recipe_row: RowVersion,
    pub(in super::super) recipe_table: Value,
    pub(in super::super) recipe_initialized: u64,
    pub(in super::super) maximum_length_symbol: u64,
    pub(super) recipe_maximum: u64,
    pub(super) distance_slot_maximum: u64,
}

pub(super) fn prove(shape: &Shape<'_, '_>, at: Site, appended: Value, (width, window): (u64, u64)) -> Option<Fields> {
    let (_, [_, token]) = operands_for(shape, appended, Primitive::SequenceAppend, at)?;
    let [lower, upper] = binary(shape, token, Op::U64BitOr, at)?;
    let [position, match_data] = binary(shape, lower, Op::U64BitOr, at)?;
    let [_, position_shift] = binary(shape, position, Op::U64ShlWrap, at)?;
    let [length, shifted_distance] = binary(shape, match_data, Op::U64BitOr, at)?;
    let [distance, distance_shift] = binary(shape, shifted_distance, Op::U64ShlWrap, at)?;
    let [recipe, slot] = binary(shape, upper, Op::U64BitOr, at)?;
    let [recipe, recipe_shift] = binary(shape, recipe, Op::U64ShlWrap, at)?;
    let [slot, slot_shift] = binary(shape, slot, Op::U64ShlWrap, at)?;
    if [position_shift, distance_shift, recipe_shift, slot_shift].map(|value| shape.u64(value))
        != [Some(25), Some(9), Some(42), Some(59)]
    {
        return None;
    }
    let recipe_at = shape.site(recipe)?;
    let &[read] = scalar(shape, recipe, Op::U32ToU64, at)? else {
        return None;
    };
    let (row, selector, loading) = shape.guarded_integer(read, recipe_at, Kind::U32)?;
    if selector != length
        && !project(shape, selector).is_some_and(|source| project(shape, length) == Some(source))
    {
        return None;
    }
    let super::super::Action::LibraryCall { operands, .. } = shape.action(loading) else {
        return None;
    };
    let &[actual, _] = operands.as_ref() else {
        return None;
    };
    let [maximum, symbols, initialized] = recipe_extent(shape, row, width)?;
    if maximum >= 1 << 17 || !slot_formula(shape, slot, distance, at) {
        return None;
    }
    Some(Fields {
        site: at,
        recipe_row: RowVersion {
            value: actual,
            at: loading,
        },
        recipe_table: row,
        recipe_initialized: initialized,
        maximum_length_symbol: symbols,
        recipe_maximum: maximum,
        distance_slot_maximum: slot_maximum(window)?,
    })
}

// A positive distance in the admitted halfword half-range has at
// most 15 significant bits after subtracting one. Two slots per bit.
pub(in super::super) const MAX_SLOT: u64 = 2 * (u16::BITS as u64 - 1) - 1;

// Both branches of the checked slot formula are monotone.
pub(in super::super) fn slot_maximum(distance: u64) -> Option<u64> {
    let offset = distance.checked_sub(1)?;
    if offset < 4 { return Some(offset); }
    let high = offset.ilog2();
    Some(2 * u64::from(high) + ((offset >> (high - 1)) & 1))
}

pub(in super::super) fn row_length(shape: &Shape<'_, '_>, row: Value) -> Option<u64> {
    let entry = shape.plan().constants().iter().find(|entry| entry.value() == row)?;
    let ValueData::Matrix(matrix) = entry.constant().data() else { return None; };
    match matrix.elements() {
        SequenceView::U32(values) => u64::try_from(values.len()).ok(),
        SequenceView::Values(values) if values.iter().all(|v| matches!(v, ValueData::U32(_))) =>
            u64::try_from(values.len()).ok(),
        _ => None,
    }
}

pub(in super::super) fn recipe_extent(shape: &Shape<'_, '_>, row: Value, width: u64) -> Option<[u64; 3]> {
    let width = usize::try_from(width).ok()?;
    let table = shape
        .plan()
        .constants()
        .iter()
        .find(|entry| entry.value() == row)?
        .constant();
    let ValueData::Matrix(matrix) = table.data() else {
        return None;
    };
    let stats = |[maximum, symbol]: [u64; 2], word: u32| {
        let word = u64::from(word);
        [maximum.max(word), symbol.max(word & 511)]
    };
    let ([maximum, symbol], initialized) = match matrix.elements() {
        SequenceView::U32(values) => (
            values.get(3..=width)?.iter().copied().fold([0; 2], stats),
            values.len(),
        ),
        SequenceView::Values(values) => (
            values
                .get(3..=width)?
                .iter()
                .try_fold([0; 2], |maximum, value| {
                    let ValueData::U32(value) = value else {
                        return None;
                    };
                    Some(stats(maximum, *value))
                })?,
            values.len(),
        ),
        _ => return None,
    };
    Some([maximum, symbol, u64::try_from(initialized).ok()?])
}

pub(in super::super) fn slot_formula(shape: &Shape<'_, '_>, slot: Value, distance: Value, at: Site) -> bool {
    let check = || {
        let (decision, test, _) = shape.boolean_selection(slot, at)?;
        let (_, [(small, _), (coded, used)]) = shape.values_selected_by(slot, test, at)?;
        let [observed_distance, four] = binary(shape, test, Op::U64Le, decision)?;
        let [source_distance, one] = binary(shape, small, Op::U64WrappingSub, decision)?;
        let [high_bit, fraction] = binary(shape, coded, Op::U64BitOr, used)?;
        let [high, times_two] = binary(shape, high_bit, Op::U64ShlWrap, used)?;
        let [fraction, mask] = binary(shape, fraction, Op::U64BitAnd, used)?;
        let [offset, shift] = binary(shape, fraction, Op::U64ShrWrap, used)?;
        let [base, delta] = binary(shape, shift, Op::U64WrappingSub, used)?;
        let [top, leading] = binary(shape, high, Op::U64WrappingSub, used)?;
        let &[leading_offset] = scalar(shape, leading, Op::U64Clz, used)? else {
            return None;
        };
        (observed_distance == source_distance
            && (source_distance == distance
                || project(shape, source_distance)
                    .is_some_and(|source| project(shape, distance) == Some(source)))
            && [four, one, times_two, mask, delta, top].map(|value| shape.u64(value))
                == [Some(4), Some(1), Some(1), Some(1), Some(1), Some(63)]
            && base == high
            && offset == small
            && leading_offset == small)
            .then_some(())
    };
    check().is_some()
}
