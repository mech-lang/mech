//! Exact comparison after the compiler fixes the two representations.
//! Converting either operand to its neighbour's scale can collapse distinct
//! stored floats. Keep the binary exponent separate from the cross product.
use super::*;
use core::cmp::Ordering;

pub(in crate::resident::numeric) fn bind_compare(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    // Two magnitudes, one ordering mask and the reduced scale ratio.
    if !scale_ports(request, 3)
        || !matches!(
            lanes::element(request, &request.output),
            Some(SchemaBody::Bool)
        )
        || !(request.output.kind == ResidentValueKind::Bool
            || lanes::snapshot_matrix(request, &request.output))
        || !matches!(
            request
                .schemas
                .get(request.inputs[2].schema_id)
                .map(|s| s.body()),
            Some(SchemaBody::UnsignedInteger(IntegerWidth::W64))
        )
        || !numeric_inputs(request, 2)
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    validate_full_write(
        request,
        5,
        ShapeRule::Declared,
        ChangeDetectionPolicy::KernelReported,
    )?;
    // Every invocation admits both work and comparison demand before
    // reading the operands, including inside a collection body.
    lanes::bind(request, 2, compare)
}

pub(super) fn numeric_inputs(request: &ResidentKernelBindRequest<'_>, count: usize) -> bool {
    request.inputs.get(..count).is_some_and(|xs| {
        xs.iter().all(|port| match lanes::element(request, port) {
            Some(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)) => {
                port.kind == ResidentValueKind::F64 || lanes::snapshot_matrix(request, port)
            }
            Some(
                SchemaBody::UnsignedInteger(_)
                | SchemaBody::SignedInteger(_)
                | SchemaBody::IntegerInterval(_)
                | SchemaBody::Rational64
                | SchemaBody::FloatingPoint(mech_core::FloatWidth::W32),
            ) => port.kind == ResidentValueKind::Snapshot,
            _ => false,
        })
    })
}

pub(super) struct Magnitude {
    pub(super) negative: bool,
    pub(super) numerator: u128,
    pub(super) denominator: u64,
    pub(super) exponent: i32,
}

impl Magnitude {
    fn float(value: f64) -> Result<Self, ResidentKernelError> {
        let (numerator, exponent) =
            ratio::binary_parts(value).ok_or(ResidentKernelError::Arithmetic)?;
        Ok(Self {
            negative: value.is_sign_negative(),
            numerator,
            denominator: 1,
            exponent,
        })
    }

    pub(super) fn read(data: ValueDataDraft) -> Result<Self, ResidentKernelError> {
        match data {
            ValueDataDraft::F32(x) => Self::float(x.to_f32().into()),
            ValueDataDraft::F64(x) => Self::float(x.to_f64()),
            value => {
                let (negative, numerator, denominator) = ratio_parts(&value)?;
                if denominator == 0 {
                    return Err(ResidentKernelError::Arithmetic);
                }
                Ok(Self {
                    negative,
                    numerator,
                    denominator,
                    exponent: 0,
                })
            }
        }
    }

    pub(super) fn pair(
        left: ValueDataDraft,
        right: Option<ValueDataDraft>,
    ) -> Result<(Self, Self), ResidentKernelError> {
        Ok((
            Self::read(left)?,
            Self::read(right.ok_or(ResidentKernelError::InvalidInput)?)?,
        ))
    }

    /// At most 128 + 64 + 64 bits. The exponent of the leading bit,
    /// followed by the left-aligned limbs, gives a lexicographic key.
    fn product(&self, scale: u64, other_denominator: u64) -> (i32, [u64; 4]) {
        if self.numerator == 0 {
            return (i32::MIN, [0; 4]);
        }
        let mut words = [0, 0, (self.numerator >> 64) as u64, self.numerator as u64];
        for factor in [scale, other_denominator] {
            let mut carry = 0u128;
            for word in words.iter_mut().rev() {
                let part = u128::from(*word) * u128::from(factor) + carry;
                *word = part as u64;
                carry = part >> 64;
            }
            debug_assert_eq!(carry, 0);
        }
        let vacant = words.iter().take_while(|&&x| x == 0).count();
        words.rotate_left(vacant);
        let shift = words[0].leading_zeros();
        if shift > 0 {
            for i in 0..3 {
                words[i] = (words[i] << shift) | (words[i + 1] >> (64 - shift));
            }
            words[3] <<= shift;
        }
        (self.exponent - 64 * vacant as i32 - shift as i32, words)
    }

    fn order(&self, rhs: &Self, n: u64, d: u64) -> Ordering {
        if self.numerator == 0 && rhs.numerator == 0 {
            return Ordering::Equal;
        }
        if self.negative != rhs.negative {
            return rhs.negative.cmp(&self.negative);
        }
        let order = self
            .product(n, rhs.denominator)
            .cmp(&rhs.product(d, self.denominator));
        if self.negative {
            order.reverse()
        } else {
            order
        }
    }
}

fn compare(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let (n, d) = scale_inputs(inputs, 3)?;
    let ValueData::U64(mask @ 1..=6) = scalar_input(inputs, 2)?.data() else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let compare = |x, y| {
        let (a, b) = Magnitude::pair(x, y)?;
        let bit = match a.order(&b, n, d) {
            Ordering::Less => 1,
            Ordering::Equal => 2,
            Ordering::Greater => 4,
        };
        Ok::<_, ResidentKernelError>(*mask & bit != 0)
    };
    if !kernel.parameters().is_empty() {
        return lanes::matrix(kernel, inputs, output, 32, 1, |x, y| {
            compare(x, y).map(ValueDataDraft::Bool)
        });
    }
    PreparedKernel::new(
        (),
        budget::resident_cost! {
            compute_work: 32, comparison_work: 1, ..budget::KernelCostEstimate::default()
        },
    )
    .admit()?
    .into_plan();
    write_bool(
        output,
        compare(lanes::scalar(inputs, 0)?, Some(lanes::scalar(inputs, 1)?))?,
    )
}

#[path = "quantity_float.rs"]
mod float;
pub(super) use float::quantity_float;

#[cfg(all(test, feature = "compiler", not(feature = "no_std")))]
#[test]
fn scale_products_agree_with_the_exact_checker() {
    use mech_core::type_system::quantity::{BigInt, BigRational};
    for x in [
        0.0,
        -0.0,
        0.1778,
        f64::from_bits(1),
        f64::MAX,
        -7.0,
        7.000000000000001,
    ] {
        for y in [0.0, 7.0, -7.0, f64::from_bits(1), f64::MAX] {
            for (n, d) in [(127, 5000), (5000, 127), (u64::MAX, 1), (1, u64::MAX)] {
                let expected = (BigRational::from_float(x).unwrap() * BigInt::from(n))
                    .cmp(&(BigRational::from_float(y).unwrap() * BigInt::from(d)));
                assert_eq!(
                    Magnitude::float(x)
                        .unwrap()
                        .order(&Magnitude::float(y).unwrap(), n, d),
                    expected
                );
            }
        }
    }
    let full = Magnitude {
        negative: false,
        numerator: u128::MAX,
        denominator: u64::MAX,
        exponent: 0,
    };
    assert_eq!(full.order(&full, u64::MAX, u64::MAX - 1), Ordering::Greater);
}
