//! Exact scalar stores. Keep the binary exponent out of the numerator and
//! denominator until the magnitude and all scale factors have been reduced.

/// Return the unsigned significand and power of two of a finite float.
/// Widening a binary32 value to binary64 here is exact.
pub fn binary_parts(value: f64) -> Option<(u128, i32)> {
    if !value.is_finite() {
        return None;
    }
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 2047) as i32;
    let mantissa = (bits & ((1 << 52) - 1)) | (u64::from(exponent != 0) << 52);
    Some((mantissa.into(), exponent.max(1) - 1075))
}

pub(crate) fn gcd(mut left: u128, mut right: u128) -> u128 {
    while right != 0 {
        (left, right) = (right, left % right);
    }
    left
}

/// Compute `product(top) / product(bottom) * 2^exponent` in lowest terms.
/// Reject a zero divisor before canonicalizing zero. An intermediate input
/// need not fit in the destination, including a subnormal's denominator.
pub fn reduce<const N: usize>(
    mut top: [u128; N],
    mut bottom: [u128; N],
    exponent: i32,
) -> Option<(u128, u128)> {
    if bottom.contains(&0) {
        return None;
    }
    if top.contains(&0) {
        return Some((0, 1));
    }
    for a in &mut top {
        for b in &mut bottom {
            let x = gcd(*a, *b);
            *a /= x;
            *b /= x;
        }
    }
    let mut shift = exponent.unsigned_abs();
    let opposite = if exponent < 0 { &mut top } else { &mut bottom };
    for factor in opposite {
        let cancel = shift.min(factor.trailing_zeros());
        *factor >>= cancel;
        shift -= cancel;
    }
    let product = |xs: [u128; N]| xs.into_iter().try_fold(1u128, u128::checked_mul);
    let (mut n, mut d) = (product(top)?, product(bottom)?);
    let shifted = if exponent < 0 { &mut d } else { &mut n };
    // checked_shl only validates the shift count. It can discard high bits.
    if shift > shifted.leading_zeros() {
        return None;
    }
    *shifted <<= shift;
    Some((n, d))
}

/// Check the two signed 64-bit limits only after reduction. The snapshot
/// wire format uses unsigned storage for the positive denominator.
pub fn rational64<const N: usize>(
    negative: bool,
    top: [u128; N],
    bottom: [u128; N],
    exponent: i32,
) -> Option<(i64, u64)> {
    let (n, d) = reduce(top, bottom, exponent)?;
    let numerator = if negative && n == 1 << 63 {
        i64::MIN
    } else {
        let magnitude = i64::try_from(n).ok()?;
        if negative { -magnitude } else { magnitude }
    };
    Some((numerator, i64::try_from(d).ok()? as u64))
}

#[cfg(any(test, not(feature = "selective-convert"), feature = "r64"))]
pub(super) fn from_float(value: f64) -> Option<(i64, u64)> {
    let (n, exponent) = binary_parts(value)?;
    rational64(value.is_sign_negative(), [n], [1], exponent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_scaling_reduces_before_checks() {
        assert_eq!(from_float(0.1), Some((3602879701896397, 36028797018963968)));
        assert_eq!(from_float(f64::from(0.1f32)), Some((13421773, 134217728)));
        assert_eq!(from_float(-0.0), Some((0, 1)));
        assert_eq!(from_float(i64::MIN as f64), Some((i64::MIN, 1)));
        assert_eq!(from_float(-(i64::MIN as f64)), None);
        for x in [f64::from_bits(1), f64::MAX, f64::INFINITY, f64::NAN] {
            assert!(from_float(x).is_none());
        }
        assert_eq!(rational64(false, [1], [1], -63), None);
        assert_eq!(rational64(false, [100], [1], -64), Some((25, 1 << 62)));
        assert_eq!(reduce([u128::MAX, 3], [3, 1], 0), Some((u128::MAX, 1)));
        assert_eq!(reduce([0], [0], 0), None);
        assert_eq!(reduce([3], [1], 127), None);
        assert_eq!(reduce([1], [1], 127), Some((1 << 127, 1)));
        assert_eq!(reduce([1], [1], i32::MIN), None);
    }
}
