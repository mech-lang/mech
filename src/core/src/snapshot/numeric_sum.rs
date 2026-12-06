use super::{
    Complex32Bits, Complex64Bits, F32Bits, F64Bits, Rational64Value, SequenceView, ValueDataDraft,
};
use crate::SchemaBody;

pub fn numeric_sum_element(body: &SchemaBody) -> bool {
    matches!(
        body,
        SchemaBody::UnsignedInteger(_)
            | SchemaBody::SignedInteger(_)
            | SchemaBody::FloatingPoint(crate::FloatWidth::W32 | crate::FloatWidth::W64)
            | SchemaBody::Complex(crate::FloatWidth::W32 | crate::FloatWidth::W64)
            | SchemaBody::Rational64
    )
}

/// Reduce a packed numeric sequence in its stored order. Integer and rational
/// partial sums must fit the element kind. Empty inputs return the typed zero.
pub fn checked_numeric_sum(values: SequenceView<'_>) -> Option<ValueDataDraft> {
    macro_rules! integer_sum {
        ($values:expr, $kind:ident, $type:ty) => {
            $values
                .iter()
                .copied()
                .try_fold(0 as $type, <$type>::checked_add)
                .map(ValueDataDraft::$kind)
        };
    }
    macro_rules! complex_sum {
        ($values:expr, $data:ident, $complex:ident, $bits:ident, $to:ident, $from:ident) => {{
            // Start a nonempty complex sum with its first term to preserve zero signs.
            let (first, rest) = $values
                .split_first()
                .map_or(((0.0, 0.0), &[][..]), |(first, rest)| {
                    ((first.real().$to(), first.imaginary().$to()), rest)
                });
            let (real, imaginary) = rest.iter().fold(first, |(real, imaginary), value| {
                (
                    real + value.real().$to(),
                    imaginary + value.imaginary().$to(),
                )
            });
            Some(ValueDataDraft::$data($complex::new(
                $bits::$from(real),
                $bits::$from(imaginary),
            )))
        }};
    }
    match values {
        SequenceView::U8(values) => integer_sum!(values, U8, u8),
        SequenceView::U16(values) => integer_sum!(values, U16, u16),
        SequenceView::U32(values) => integer_sum!(values, U32, u32),
        SequenceView::U64(values) => integer_sum!(values, U64, u64),
        SequenceView::U128(values) => integer_sum!(values, U128, u128),
        SequenceView::I8(values) => integer_sum!(values, I8, i8),
        SequenceView::I16(values) => integer_sum!(values, I16, i16),
        SequenceView::I32(values) => integer_sum!(values, I32, i32),
        SequenceView::I64(values) => integer_sum!(values, I64, i64),
        SequenceView::I128(values) => integer_sum!(values, I128, i128),
        SequenceView::F32(values) => Some(ValueDataDraft::F32(F32Bits::from_f32(
            values.iter().fold(0.0, |sum, value| sum + value.to_f32()),
        ))),
        SequenceView::F64(values) => Some(ValueDataDraft::F64(F64Bits::from_f64(
            values.iter().fold(0.0, |sum, value| sum + value.to_f64()),
        ))),
        SequenceView::Complex32(values) => {
            complex_sum!(values, Complex32, Complex32Bits, F32Bits, to_f32, from_f32)
        }
        SequenceView::Complex64(values) => {
            complex_sum!(values, Complex64, Complex64Bits, F64Bits, to_f64, from_f64)
        }
        SequenceView::Rational64(values) => {
            let (numerator, denominator) = values.iter().try_fold((0, 1), add_rational)?;
            Some(ValueDataDraft::Rational64 {
                numerator,
                denominator,
            })
        }
        _ => None,
    }
}

fn gcd(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}

fn add_rational((left, left_den): (i64, u64), right: &Rational64Value) -> Option<(i64, u64)> {
    checked_rational_combine(
        (left, left_den),
        (right.numerator(), right.denominator()),
        false,
    )
}

#[doc(hidden)]
pub fn checked_rational_combine(
    (left, left_den): (i64, u64),
    (right, right_den): (i64, u64),
    subtract: bool,
) -> Option<(i64, u64)> {
    if left_den == 0 || right_den == 0 {
        return None;
    }
    let left_den = u128::from(left_den);
    let right_den = u128::from(right_den);
    let common = gcd(left_den, right_den);
    let left_magnitude = u128::from(left.unsigned_abs()) * (right_den / common);
    let right_magnitude = u128::from(right.unsigned_abs()) * (left_den / common);
    let denominator = left_den * (right_den / common);
    // Use separate magnitudes so a reducible intermediate above i128::MAX
    // can still produce an in-range rational.
    let right_negative = (right < 0) ^ subtract;
    let (negative, magnitude) = if (left < 0) == right_negative {
        (left < 0, left_magnitude.checked_add(right_magnitude)?)
    } else if left_magnitude >= right_magnitude {
        (left < 0, left_magnitude - right_magnitude)
    } else {
        (right_negative, right_magnitude - left_magnitude)
    };
    let divisor = gcd(magnitude, denominator);
    let magnitude = i128::try_from(magnitude / divisor).ok()?;
    let numerator = i64::try_from(if negative { -magnitude } else { magnitude }).ok()?;
    Some((numerator, u64::try_from(denominator / divisor).ok()?))
}
