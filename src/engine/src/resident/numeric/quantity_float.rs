//! One rounding point for a scaled quotient or product. Reuse the exact
//! comparison cross products, including their separate binary exponents.
//! Each significand is left aligned. Long division needs at most 54 bits
//! of quotient and a carry, even for subnormal operands and u64 scales.
use super::*;

pub(in crate::resident::numeric::checked_boundary) fn quantity_float<
    'a,
    const PRODUCT: bool,
    const SINGLE: bool,
>(
    kernel: &BoundResidentKernel,
    inputs: &'a dyn ResidentKernelInputs,
    output: ResidentValueMut<'a>,
) -> Result<bool, ResidentKernelError> {
    let (n, d) = scale_inputs(inputs, 2)?;
    let work = if SINGLE { 25 } else { 54 };
    if SINGLE {
        let schemas = kernel
            .snapshot_schemas()
            .ok_or(ResidentKernelError::InvalidOutput)?;
        // Dense f64 inputs have no snapshot footprint. Account for every
        // snapshot operand, including the scale, before starting arithmetic.
        let mut snapshots = [scalar_input(inputs, 2)?; 4];
        snapshots[1] = scalar_input(inputs, 3)?;
        let mut count = 2;
        for i in 0..2 {
            if let ResidentValueRef::Snapshot([Some(value)]) = input(inputs, i)? {
                snapshots[count] = value;
                count += 1;
            }
        }
        preflight_snapshot_arithmetic(kernel, schemas, &snapshots[..count], &output, 4, 1, work)?;
    } else {
        PreparedKernel::new(
            (),
            budget::resident_cost! {
                compute_work: work as u64, ..budget::KernelCostEstimate::default()
            },
        )
        .admit()?
        .into_plan();
    }
    let a = Magnitude::read(inputs, 0)?;
    let b = Magnitude::read(inputs, 1)?;
    let bits = rounded(&a, &b, n, d, PRODUCT, SINGLE)?;
    if SINGLE {
        let data = ValueDataDraft::F32(F32Bits::from_f32(f32::from_bits(bits as u32)));
        write_snapshot_data_with_work_budget(kernel, output, data, Some(0))
    } else {
        let output = f64_output(output)?;
        if output.len() != 1 {
            return Err(ResidentKernelError::InvalidShape);
        }
        Ok(replace_f64(output, |_| f64::from_bits(bits)))
    }
}

fn rounded(
    a: &Magnitude,
    b: &Magnitude,
    n: u64,
    d: u64,
    product: bool,
    single: bool,
) -> Result<u64, ResidentKernelError> {
    let (precision, bias, sign_bit) = if single {
        (24, 127, 31)
    } else {
        (53, 1023, 63)
    };
    let sign = u64::from(a.negative != b.negative) << sign_bit;
    if !product && b.numerator == 0 {
        return Err(ResidentKernelError::Arithmetic);
    }
    if a.numerator == 0 || (product && b.numerator == 0) {
        return Ok(sign);
    }
    let (top, bottom) = if product {
        // A floating product's promoted inputs each have at most 53 bits.
        // The compiler accepts only integer domains that fit that precision.
        let combined = Magnitude {
            negative: false,
            numerator: a
                .numerator
                .checked_mul(b.numerator)
                .ok_or(ResidentKernelError::Arithmetic)?,
            denominator: 1,
            exponent: a.exponent + b.exponent,
        };
        let denominator = Magnitude {
            negative: false,
            numerator: u128::from(a.denominator) * u128::from(b.denominator),
            denominator: 1,
            exponent: 0,
        };
        (combined.product(n, 1), denominator.product(d, 1))
    } else {
        (a.product(n, b.denominator), b.product(d, a.denominator))
    };
    let (x, mut rem) = top;
    let (y, divisor) = bottom;
    let exponent = x - y - i32::from(rem < divisor);
    if exponent > bias {
        return Err(ResidentKernelError::Arithmetic);
    }
    // Below the normal range, the last retained bit stays at the
    // subnormal spacing. Zero retained bits still requires a tie check.
    let field = exponent.max(1 - bias);
    let digits = precision + x - y - field;
    if digits < 0 {
        return Ok(sign);
    }
    let mut carry = false;
    let mut q = 0u64;
    for _ in 0..digits {
        let take = carry || rem >= divisor;
        if take {
            let mut borrow = false;
            for (word, part) in rem.iter_mut().zip(divisor).rev() {
                let (diff, b1) = word.overflowing_sub(part);
                let (diff, b2) = diff.overflowing_sub(u64::from(borrow));
                *word = diff;
                borrow = b1 || b2;
            }
            debug_assert_eq!(borrow, carry);
        }
        q = (q << 1) | u64::from(take);
        carry = false;
        for word in rem.iter_mut().rev() {
            let bit = *word >> 63;
            *word = (*word << 1) | u64::from(carry);
            carry = bit != 0;
        }
    }
    q += u64::from(carry || rem > divisor || (rem == divisor && q & 1 == 1));
    // The implicit leading bit and any carry advance the encoded exponent.
    let bits = (((field + bias - 1) as u64) << (precision - 1)) + q;
    if bits >> (precision - 1) >= (2 * bias + 1) as u64 {
        return Err(ResidentKernelError::Arithmetic);
    }
    Ok(sign | bits)
}

#[cfg(all(test, feature = "compiler", not(feature = "no_std")))]
#[test]
fn scaled_arithmetic_rounds_once_even_at_normal_and_subnormal_boundaries() {
    use mech_core::type_system::quantity::{Number, NumericKind, Repr, Unit};
    let unit = Unit::base("length");
    for single in [false, true] {
        let repr = if single { Repr::F32 } else { Repr::F64 };
        let numbers = if single {
            [
                0.0,
                -0.0,
                f32::from_bits(1),
                f32::from_bits(3),
                f32::MIN_POSITIVE,
                1.0,
                -2.0,
                5.0,
                f32::MAX,
            ]
            .map(f64::from)
        } else {
            [
                0.0,
                -0.0,
                f64::from_bits(1),
                f64::from_bits(3),
                f64::MIN_POSITIVE,
                1.0,
                -2.0,
                5.0,
                f64::MAX,
            ]
        };
        for (n, d) in [(1, 1), (381, 1250), (1, u64::MAX), (u64::MAX, 1)] {
            let a = NumericKind::new(repr, unit.scaled(&format!("{n}/{d}")).unwrap()).unwrap();
            for product in [true, false] {
                let b = NumericKind::new(
                    repr,
                    if product {
                        unit.power(-1).unwrap()
                    } else {
                        unit.clone()
                    },
                )
                .unwrap();
                for x in numbers {
                    let left = Number::from_float_lane(a.clone(), x).unwrap();
                    for y in numbers {
                        let right = Number::from_float_lane(b.clone(), y).unwrap();
                        let expected = left
                            .binary(if product { "*" } else { "/" }, &right, None)
                            .ok()
                            .and_then(|v| v.as_f64())
                            .map(|v| {
                                if single {
                                    u64::from((v as f32).to_bits())
                                } else {
                                    v.to_bits()
                                }
                            });
                        let actual = rounded(
                            &Magnitude::float(x).unwrap(),
                            &Magnitude::float(y).unwrap(),
                            n,
                            d,
                            product,
                            single,
                        );
                        assert_eq!(
                            actual.ok(),
                            expected,
                            "{repr:?}: x={x}, y={y}, {n}/{d}, product={product}"
                        );
                    }
                }
            }
        }
    }
}
