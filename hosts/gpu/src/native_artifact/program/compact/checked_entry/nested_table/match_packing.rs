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
use crate::native_artifact::compact_runtime::RelativeFields;
use serde::Serialize;

/// Field boundaries proved to be shared by every path that feeds one row.
/// The two upper fields store a lookup result and a slot ordinal. The
/// relative offset in between must cover the actual block extent.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(in super::super) struct Layout {
    pub(in super::super) lower: RelativeFields,
    pub(in super::super) recipe: u64,
    pub(in super::super) slot: u64,
}

impl Layout {
    pub(super) fn new(distance: u64, position: u64, recipe: u64, slot: u64) -> Option<Self> {
        let lower = RelativeFields::new(distance, position)?;
        (position < recipe && recipe < slot && slot < u64::from(u64::BITS))
            .then_some(Self { lower, recipe, slot })
    }

    pub(in super::super) fn position_mask(self) -> u64 {
        (1 << (self.recipe - self.lower.shifts()[1])) - 1
    }

    pub(in super::super) fn recipe_mask(self) -> u64 {
        (1 << (self.slot - self.recipe)) - 1
    }

    fn fits(self, width: u64, distance: u64, span: u64, recipe: u64, slot: u64) -> bool {
        width <= self.lower.length_mask()
            && distance <= self.lower.distance_mask()
            && span <= self.position_mask()
            && recipe <= self.recipe_mask()
            && slot <= (u64::MAX >> self.slot)
    }
}

#[derive(Serialize)]
pub(in super::super) struct Fields {
    pub(in super::super) site: Site,
    pub(in super::super) recipe_row: RowVersion,
    pub(in super::super) recipe_table: Value,
    pub(in super::super) recipe_initialized: u64,
    pub(in super::super) layout: Layout,
    pub(super) recipe_maximum: u64,
    pub(super) distance_slot_maximum: u64,
}

pub(super) fn prove(shape: &Shape<'_, '_>, at: Site, appended: Value, (width, window): (u64, u64), span: u64) -> Option<Fields> {
    let (_, [_, token]) = operands_for(shape, appended, Primitive::SequenceAppend, at)?;
    let [lower, upper] = binary(shape, token, Op::U64BitOr, at)?;
    let [position, match_data] = binary(shape, lower, Op::U64BitOr, at)?;
    let [_, position_shift] = binary(shape, position, Op::U64ShlWrap, at)?;
    let [length, shifted_distance] = binary(shape, match_data, Op::U64BitOr, at)?;
    let [distance, distance_shift] = binary(shape, shifted_distance, Op::U64ShlWrap, at)?;
    let [recipe, slot] = binary(shape, upper, Op::U64BitOr, at)?;
    let [recipe, recipe_shift] = binary(shape, recipe, Op::U64ShlWrap, at)?;
    let [slot, slot_shift] = binary(shape, slot, Op::U64ShlWrap, at)?;
    let layout = Layout::new(
        shape.u64(distance_shift)?, shape.u64(position_shift)?,
        shape.u64(recipe_shift)?, shape.u64(slot_shift)?,
    )?;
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
    let [maximum, _, initialized] = masked_extent(shape, row, width, 0)?;
    let distance_slot_maximum = slot_bound(shape, slot, distance, at, window)?;
    if !layout.fits(width, window, span, maximum, distance_slot_maximum) {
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
        layout,
        recipe_maximum: maximum,
        distance_slot_maximum,
    })
}

// Relative matches have a positive distance in the admitted halfword
// half-range. Packed searches also provide their actual, often smaller cap.
pub(in super::super) const HALF_RANGE: u64 = 1 << (u16::BITS - 1);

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

pub(in super::super) fn masked_extent(
    shape: &Shape<'_, '_>,
    row: Value,
    width: u64,
    mask: u64,
) -> Option<[u64; 3]> {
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
        [maximum.max(word), symbol.max(word & mask)]
    };
    let ([maximum, symbol], initialized) = match matrix.elements() {
        SequenceView::U32(values) => (
            values.get(..=width)?.iter().copied().fold([0; 2], stats),
            values.len(),
        ),
        SequenceView::Values(values) => (
            values
                .get(..=width)?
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

pub(in super::super) fn slot_bound(
    shape: &Shape<'_, '_>, slot: Value, distance: Value, at: Site, maximum: u64,
) -> Option<u64> {
    let (decision, test, _) = shape.boolean_selection(slot, at)?;
    let (_, [(small, _), (coded, used)]) = shape.values_selected_by(slot, test, at)?;
    let [observed, split] = binary(shape, test, Op::U64Le, decision)?;
    let [input, subtract] = binary(shape, small, Op::U64WrappingSub, decision)?;
    let [high_bit, fraction] = binary(shape, coded, Op::U64BitOr, used)?;
    let [high, scale] = binary(shape, high_bit, Op::U64ShlWrap, used)?;
    let [fraction, mask] = binary(shape, fraction, Op::U64BitAnd, used)?;
    let [offset, shift] = binary(shape, fraction, Op::U64ShrWrap, used)?;
    let [base, delta] = binary(shape, shift, Op::U64WrappingSub, used)?;
    let [top, leading] = binary(shape, high, Op::U64WrappingSub, used)?;
    let &[leading_offset] = scalar(shape, leading, Op::U64Clz, used)? else {
        return None;
    };
    if observed != input || (input != distance
        && !project(shape, input).is_some_and(|source| project(shape, distance) == Some(source)))
        || base != high || offset != small || leading_offset != small
    {
        return None;
    }
    bound(maximum, shape.u64(split)?, shape.u64(subtract)?, shape.u64(scale)?,
          shape.u64(mask)?, shape.u64(delta)?, shape.u64(top)?)
}

// Leading zero count decreases as the positive offset grows. Check both
// endpoints to exclude underflow and wrapping shifts. OR is bounded by
// addition, even when the selected mask is not a contiguous low field.
fn bound(maximum: u64, split: u64, subtract: u64, scale: u64, mask: u64, delta: u64, top: u64) -> Option<u64> {
    if maximum == 0 || subtract > 1 {
        return None;
    }
    let small = maximum.min(split).saturating_sub(subtract);
    if maximum <= split {
        return Some(small);
    }
    let high = |n: u64| top.checked_sub(u64::from((n - subtract).leading_zeros()));
    high(split + 1)?.checked_sub(delta)?;
    let last = high(maximum)?;
    if last.checked_sub(delta)? >= u64::from(u64::BITS) {
        return None;
    }
    let step = 1u64.checked_shl(scale.try_into().ok()?)?;
    Some(small.max(last.checked_mul(step)?.checked_add(mask)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bucket_bounds_follow_the_source_split_and_fraction() {
        for cap in 1u64..=1024 {
            let upper = bound(cap, 8, 1, 2, 3, 2, 63).unwrap();
            let n = cap - 1;
            let actual = if cap <= 8 { n } else {
                let high = n.ilog2();
                (u64::from(high) << 2) | ((n >> (high - 2)) & 3)
            };
            assert!(actual <= upper);
        }
        assert_eq!(bound(100, 2, 1, 2, 3, 2, 63), None);
        assert_eq!(bound(100, 8, 1, 63, 3, 2, 63), None);
    }

    #[test]
    fn independently_sized_fields_must_all_fit() {
        let fields = Layout::new(7, 23, 39, 56).unwrap();
        assert!(fields.fits(127, 616, 65_535, 131_071, 255));
        assert!(!fields.fits(128, 616, 65_535, 131_071, 255));
        assert!(!fields.fits(127, 616, 65_536, 131_071, 255));
        assert!(!fields.fits(127, 616, 65_535, 131_072, 255));
        assert!(!fields.fits(127, 616, 65_535, 131_071, 256));
        assert!(Layout::new(9, 24, 41, 59).is_none());
        assert!(Layout::new(7, 23, 23, 56).is_none());
        assert!(Layout::new(7, 23, 39, 64).is_none());
    }
}
