//! Canonical positional-selector semantics shared by every execution target.

mod positional;
pub use positional::*;
use positional::{checked_ordinal, float_ordinal};

use crate::{
    SchemaBody, ValueData,
    snapshot::{SequenceView, ValueDataDraft},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CanonicalSelectorVisitError<E> {
    Selector(CanonicalSelectorError),
    Visitor(E),
}

pub fn is_positional_selector_schema(schema: &SchemaBody) -> bool {
    if let SchemaBody::IntegerInterval(interval) = schema {
        return is_positional_selector_schema(&interval.base_body());
    }
    matches!(
        schema,
        SchemaBody::Index
            | SchemaBody::UnsignedInteger(_)
            | SchemaBody::SignedInteger(_)
            | SchemaBody::FloatingPoint(_)
    )
}

/// A matrix of coordinate pairs supplies one row and column per occurrence.
pub fn is_coordinate_pair_selector_schema(schema: &SchemaBody) -> bool {
    matches!(schema, SchemaBody::Matrix { element, dimensions }
        if dimensions.len() == 2 && matches!(element.as_ref(), SchemaBody::Tuple(fields)
            if fields.len() == 2 && fields.iter().all(is_positional_selector_schema)))
}

/// Converts one scalar selector to its canonical one-based portable value.
///
/// Floating-point selectors preserve the established source behavior: they
/// must be finite and positive and are truncated toward zero.
pub fn canonical_positional_ordinal(value: &ValueData) -> Result<u64, CanonicalSelectorError> {
    let value = match value {
        ValueData::Index(value) => u128::from(*value),
        ValueData::U8(value) => u128::from(*value),
        ValueData::U16(value) => u128::from(*value),
        ValueData::U32(value) => u128::from(*value),
        ValueData::U64(value) => u128::from(*value),
        ValueData::U128(value) => *value,
        ValueData::I8(value) => signed_ordinal(i128::from(*value))?,
        ValueData::I16(value) => signed_ordinal(i128::from(*value))?,
        ValueData::I32(value) => signed_ordinal(i128::from(*value))?,
        ValueData::I64(value) => signed_ordinal(i128::from(*value))?,
        ValueData::I128(value) => signed_ordinal(*value)?,
        ValueData::F32(value) => return float_ordinal(f64::from(value.to_f32())),
        ValueData::F64(value) => return float_ordinal(value.to_f64()),
        _ => return Err(CanonicalSelectorError::UnsupportedSchema),
    };
    checked_ordinal(value)
}

/// Converts a draft scalar through the same canonical selector rules used by
/// finalized resident values.
pub fn canonical_positional_ordinal_draft(
    value: &ValueDataDraft,
) -> Result<u64, CanonicalSelectorError> {
    let value = match value {
        ValueDataDraft::Index(value) => u128::from(*value),
        ValueDataDraft::U8(value) => u128::from(*value),
        ValueDataDraft::U16(value) => u128::from(*value),
        ValueDataDraft::U32(value) => u128::from(*value),
        ValueDataDraft::U64(value) => u128::from(*value),
        ValueDataDraft::U128(value) => *value,
        ValueDataDraft::I8(value) => signed_ordinal(i128::from(*value))?,
        ValueDataDraft::I16(value) => signed_ordinal(i128::from(*value))?,
        ValueDataDraft::I32(value) => signed_ordinal(i128::from(*value))?,
        ValueDataDraft::I64(value) => signed_ordinal(i128::from(*value))?,
        ValueDataDraft::I128(value) => signed_ordinal(*value)?,
        ValueDataDraft::F32(value) => return float_ordinal(f64::from(value.to_f32())),
        ValueDataDraft::F64(value) => return float_ordinal(value.to_f64()),
        _ => return Err(CanonicalSelectorError::UnsupportedSchema),
    };
    checked_ordinal(value)
}

fn signed_ordinal(value: i128) -> Result<u128, CanonicalSelectorError> {
    if value <= 0 {
        return Err(CanonicalSelectorError::NonPositive);
    }
    Ok(value as u128)
}

/// Convert the represented coordinate before resolving it against a live axis.
pub fn signed_float_ordinal(value: f64) -> Result<i64, CanonicalSelectorError> {
    if value < 0.0 {
        float_ordinal(-value).map(|n| -(n as i64))
    } else {
        float_ordinal(value).map(|n| n as i64)
    }
}

/// Flatten two validated zero-based positions in column-major order. The
/// resulting one-based selector must itself fit the portable index domain.
pub fn coordinate_ordinal(
    row: usize,
    column: usize,
    rows: usize,
) -> Result<u64, CanonicalSelectorError> {
    let index = column
        .checked_mul(rows)
        .and_then(|start| start.checked_add(row))
        .filter(|_| row < rows)
        .ok_or(CanonicalSelectorError::OutOfRange)?;
    checked_ordinal(index as u128 + 1)
}

/// Retains the sign of a positional selector until the selected extent is known.
pub fn signed_positional_ordinal(value: &ValueData) -> Result<i64, CanonicalSelectorError> {
    let magnitude = match value {
        ValueData::I8(n) if *n < 0 => u128::from(n.unsigned_abs()),
        ValueData::I16(n) if *n < 0 => u128::from(n.unsigned_abs()),
        ValueData::I32(n) if *n < 0 => u128::from(n.unsigned_abs()),
        ValueData::I64(n) if *n < 0 => u128::from(n.unsigned_abs()),
        ValueData::I128(n) if *n < 0 => n.unsigned_abs(),
        ValueData::F32(n) => return signed_float_ordinal(f64::from(n.to_f32())),
        ValueData::F64(n) => return signed_float_ordinal(n.to_f64()),
        _ => return canonical_positional_ordinal(value).map(|v| v as i64),
    };
    checked_ordinal(magnitude).map(|v| -(v as i64))
}

/// Resolves a numeric selector against the current extent, including positions from the end.
pub fn canonical_positional_index(
    value: &ValueData,
    upper: usize,
) -> Result<usize, CanonicalSelectorError> {
    relative_positional_index(signed_positional_ordinal(value)?, upper)
}

/// Converts one element of a canonical numeric sequence without allocating an
/// intermediate selector vector.
pub fn canonical_positional_ordinal_at(
    sequence: SequenceView<'_>,
    ordinal: usize,
) -> Result<u64, CanonicalSelectorError> {
    positional_value_at(sequence, ordinal, canonical_positional_ordinal)
}

pub fn canonical_positional_index_at(
    sequence: SequenceView<'_>,
    ordinal: usize,
    upper: usize,
) -> Result<usize, CanonicalSelectorError> {
    positional_value_at(sequence, ordinal, |value| {
        canonical_positional_index(value, upper)
    })
}

fn positional_value_at<T>(
    sequence: SequenceView<'_>,
    ordinal: usize,
    convert: impl FnOnce(&ValueData) -> Result<T, CanonicalSelectorError>,
) -> Result<T, CanonicalSelectorError> {
    macro_rules! at {
        ($values:expr, $variant:ident) => {
            $values
                .get(ordinal)
                .cloned()
                .map(ValueData::$variant)
                .ok_or(CanonicalSelectorError::OutOfRange)
                .and_then(|value| convert(&value))
        };
    }
    match sequence {
        SequenceView::U8(values) => at!(values, U8),
        SequenceView::U16(values) => at!(values, U16),
        SequenceView::U32(values) => at!(values, U32),
        SequenceView::U64(values) => at!(values, U64),
        SequenceView::U128(values) => at!(values, U128),
        SequenceView::I8(values) => at!(values, I8),
        SequenceView::I16(values) => at!(values, I16),
        SequenceView::I32(values) => at!(values, I32),
        SequenceView::I64(values) => at!(values, I64),
        SequenceView::I128(values) => at!(values, I128),
        SequenceView::F32(values) => at!(values, F32),
        SequenceView::F64(values) => at!(values, F64),
        SequenceView::Index(values) => at!(values, Index),
        SequenceView::Values(values) => values
            .get(ordinal)
            .ok_or(CanonicalSelectorError::OutOfRange)
            .and_then(convert),
        _ => Err(CanonicalSelectorError::UnsupportedSchema),
    }
}

/// Visits a canonical numeric sequence using the same scalar conversion and
/// portable bounds as every source and target path.
pub fn visit_canonical_positional_sequence<E>(
    sequence: SequenceView<'_>,
    upper: usize,
    mut visit: impl FnMut(usize) -> Result<(), E>,
) -> Result<(), CanonicalSelectorVisitError<E>> {
    for ordinal in 0..sequence.len() {
        let index = canonical_positional_index_at(sequence, ordinal, upper)
            .map_err(CanonicalSelectorVisitError::Selector)?;
        visit(index).map_err(CanonicalSelectorVisitError::Visitor)?;
    }
    Ok(())
}

/// Visits a scalar or matrix of positional selectors without materializing a
/// converted index vector.
pub fn visit_canonical_positional_indices<E>(
    schema: &SchemaBody,
    data: &ValueData,
    upper: usize,
    mut visit: impl FnMut(usize) -> Result<(), E>,
) -> Result<(), CanonicalSelectorVisitError<E>> {
    match (schema, data) {
        (schema, data) if is_positional_selector_schema(schema) => {
            if !scalar_matches_schema(schema, data) {
                return Err(CanonicalSelectorVisitError::Selector(
                    CanonicalSelectorError::UnsupportedSchema,
                ));
            }
            let index = canonical_positional_index(data, upper)
                .map_err(CanonicalSelectorVisitError::Selector)?;
            visit(index).map_err(CanonicalSelectorVisitError::Visitor)
        }
        (SchemaBody::Matrix { element, .. }, ValueData::Matrix(matrix))
            if is_positional_selector_schema(element) =>
        {
            visit_sequence(element, matrix.elements(), upper, &mut visit)
        }
        _ => Err(CanonicalSelectorVisitError::Selector(
            CanonicalSelectorError::UnsupportedSchema,
        )),
    }
}

fn scalar_matches_schema(schema: &SchemaBody, data: &ValueData) -> bool {
    if let SchemaBody::IntegerInterval(interval) = schema {
        return scalar_matches_schema(&interval.base_body(), data);
    }
    matches!(
        (schema, data),
        (SchemaBody::Index, ValueData::Index(_))
            | (
                SchemaBody::UnsignedInteger(crate::IntegerWidth::W8),
                ValueData::U8(_)
            )
            | (
                SchemaBody::UnsignedInteger(crate::IntegerWidth::W16),
                ValueData::U16(_)
            )
            | (
                SchemaBody::UnsignedInteger(crate::IntegerWidth::W32),
                ValueData::U32(_)
            )
            | (
                SchemaBody::UnsignedInteger(crate::IntegerWidth::W64),
                ValueData::U64(_)
            )
            | (
                SchemaBody::UnsignedInteger(crate::IntegerWidth::W128),
                ValueData::U128(_)
            )
            | (
                SchemaBody::SignedInteger(crate::IntegerWidth::W8),
                ValueData::I8(_)
            )
            | (
                SchemaBody::SignedInteger(crate::IntegerWidth::W16),
                ValueData::I16(_)
            )
            | (
                SchemaBody::SignedInteger(crate::IntegerWidth::W32),
                ValueData::I32(_)
            )
            | (
                SchemaBody::SignedInteger(crate::IntegerWidth::W64),
                ValueData::I64(_)
            )
            | (
                SchemaBody::SignedInteger(crate::IntegerWidth::W128),
                ValueData::I128(_)
            )
            | (
                SchemaBody::FloatingPoint(crate::FloatWidth::W32),
                ValueData::F32(_)
            )
            | (
                SchemaBody::FloatingPoint(crate::FloatWidth::W64),
                ValueData::F64(_)
            )
    )
}

fn visit_sequence<E>(
    schema: &SchemaBody,
    sequence: SequenceView<'_>,
    upper: usize,
    visit: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<(), CanonicalSelectorVisitError<E>> {
    macro_rules! visit_values {
        ($values:expr, $variant:ident) => {{
            for value in $values {
                let value = ValueData::$variant(value.clone());
                if !scalar_matches_schema(schema, &value) {
                    return Err(CanonicalSelectorVisitError::Selector(
                        CanonicalSelectorError::UnsupportedSchema,
                    ));
                }
                let index = canonical_positional_index(&value, upper)
                    .map_err(CanonicalSelectorVisitError::Selector)?;
                visit(index).map_err(CanonicalSelectorVisitError::Visitor)?;
            }
            Ok(())
        }};
    }
    match sequence {
        SequenceView::U8(values) => visit_values!(values, U8),
        SequenceView::U16(values) => visit_values!(values, U16),
        SequenceView::U32(values) => visit_values!(values, U32),
        SequenceView::U64(values) => visit_values!(values, U64),
        SequenceView::U128(values) => visit_values!(values, U128),
        SequenceView::I8(values) => visit_values!(values, I8),
        SequenceView::I16(values) => visit_values!(values, I16),
        SequenceView::I32(values) => visit_values!(values, I32),
        SequenceView::I64(values) => visit_values!(values, I64),
        SequenceView::I128(values) => visit_values!(values, I128),
        SequenceView::F32(values) => visit_values!(values, F32),
        SequenceView::F64(values) => visit_values!(values, F64),
        SequenceView::Index(values) => visit_values!(values, Index),
        SequenceView::Values(values) => {
            for value in values {
                if !scalar_matches_schema(schema, value) {
                    return Err(CanonicalSelectorVisitError::Selector(
                        CanonicalSelectorError::UnsupportedSchema,
                    ));
                }
                let index = canonical_positional_index(value, upper)
                    .map_err(CanonicalSelectorVisitError::Selector)?;
                visit(index).map_err(CanonicalSelectorVisitError::Visitor)?;
            }
            Ok(())
        }
        _ => Err(CanonicalSelectorVisitError::Selector(
            CanonicalSelectorError::UnsupportedSchema,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::{F32Bits, F64Bits};

    #[test]
    fn coordinate_ordinal_checks_the_flattened_portable_limit() {
        let last = PORTABLE_SELECTOR_INDEX_MAX as usize;
        assert_eq!(coordinate_ordinal(1, 2, 2), Ok(6));
        assert_eq!(coordinate_ordinal(0, last - 1, 1), Ok(last as u64));
        for (row, column, rows) in [(0, last, 1), (2, 0, 2), (0, usize::MAX, 2)] {
            assert_eq!(
                coordinate_ordinal(row, column, rows),
                Err(CanonicalSelectorError::OutOfRange)
            );
        }
    }

    #[test]
    fn relative_positions_use_the_current_extent_and_preserve_gather_order() {
        assert_eq!(
            canonical_positional_index(&ValueData::I128(i128::MIN), 5),
            Err(CanonicalSelectorError::OutOfRange)
        );
        assert_eq!(canonical_positional_index(&ValueData::I64(-1), 5), Ok(4));
        assert_eq!(
            canonical_positional_index(&ValueData::F64(F64Bits::from_f64(-1.9)), 5),
            Ok(4)
        );
        assert_eq!(
            canonical_positional_index(&ValueData::F64(F64Bits::from_f64(-0.5)), 5),
            Err(CanonicalSelectorError::NonPositive)
        );
        let mut positions = Vec::new();
        visit_canonical_positional_sequence(SequenceView::I64(&[-1, 2, -4, -1]), 4, |index| {
            positions.push(index);
            Ok::<_, ()>(())
        })
        .unwrap();
        assert_eq!(positions, [3, 1, 0, 3]);
    }

    #[test]
    fn directed_selector_range_bounds_and_steps_are_checked_before_iteration() {
        let positions = |first, step, last, inclusive| {
            canonical_selector_range(5, first, step, last, inclusive)
                .map(|range| range.one_based_positions().collect::<Vec<_>>())
        };
        assert_eq!(positions(-1, None, -3, true).unwrap(), [5, 4, 3]);
        assert_eq!(positions(2, None, -1, false).unwrap(), [2, 3, 4]);
        assert_eq!(positions(-1, Some(-2), 1, true).unwrap(), [5, 3, 1]);
        assert_eq!(positions(-1, Some(-3), 1, true).unwrap(), [5, 2]);
        assert!(positions(-1, Some(1), 1, true).unwrap().is_empty());
        assert!(positions(-1, None, 5, false).unwrap().is_empty());
        for (first, step, last) in [
            (0, None, -1),
            (-6, None, 1),
            (1, None, 7),
            (1, Some(0), 2),
            (1, Some(i64::MIN), 2),
        ] {
            assert!(positions(first, step, last, false).is_err());
        }
    }

    #[test]
    fn canonical_selector_conversion_has_one_portable_boundary() {
        for value in [
            ValueData::Index(1),
            ValueData::U8(1),
            ValueData::U16(1),
            ValueData::U32(1),
            ValueData::U64(1),
            ValueData::U128(1),
            ValueData::I8(1),
            ValueData::I16(1),
            ValueData::I32(1),
            ValueData::I64(1),
            ValueData::I128(1),
            ValueData::F32(F32Bits::from_f32(1.9)),
            ValueData::F64(F64Bits::from_f64(1.9)),
        ] {
            assert_eq!(canonical_positional_ordinal(&value), Ok(1), "{value:?}");
        }
        assert_eq!(
            canonical_positional_index(&ValueData::F64(F64Bits::from_f64(1.9)), 3),
            Ok(0),
        );
        assert_eq!(
            canonical_positional_index(&ValueData::F32(F32Bits::from_f32(2.5)), 3),
            Ok(1),
        );
        assert_eq!(
            canonical_positional_ordinal(&ValueData::U32(u32::MAX)),
            Ok(PORTABLE_SELECTOR_INDEX_MAX),
        );
        for value in [0.0, 0.5, -1.0] {
            assert_eq!(
                canonical_positional_ordinal(&ValueData::F64(F64Bits::from_f64(value))),
                Err(CanonicalSelectorError::NonPositive),
            );
        }
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                canonical_positional_ordinal(&ValueData::F64(F64Bits::from_f64(value))),
                Err(CanonicalSelectorError::NonFinite),
            );
        }
        assert_eq!(
            canonical_positional_ordinal(&ValueData::U64(PORTABLE_SELECTOR_INDEX_MAX + 1)),
            Err(CanonicalSelectorError::OutOfRange),
        );
        assert_eq!(
            canonical_positional_ordinal(&ValueData::I64(-1)),
            Err(CanonicalSelectorError::NonPositive),
        );
        assert_eq!(
            canonical_positional_ordinal(&ValueData::Bool(true)),
            Err(CanonicalSelectorError::UnsupportedSchema),
        );
        assert_eq!(
            canonical_positional_ordinal_draft(&ValueDataDraft::F64(F64Bits::from_f64(1.9))),
            Ok(1),
        );
        assert_eq!(
            canonical_positional_ordinal_draft(&ValueDataDraft::U64(
                PORTABLE_SELECTOR_INDEX_MAX + 1,
            )),
            Err(CanonicalSelectorError::OutOfRange),
        );
    }
}
