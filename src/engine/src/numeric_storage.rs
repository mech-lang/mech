//! Physical scalar encoding shared by source constants and resident results.
//! The pair layout for cr64 is selected only by a checked complex operation.
//! Ordinary tuples do not acquire arithmetic or promotion by structural match.
#[cfg(all(feature = "no_std", not(feature = "std")))]
use alloc::{boxed::Box, string::String};
use mech_core::SchemaBody;
use mech_core::{
    ValueDataDraft as Data,
    snapshot::{Complex32Bits, Complex64Bits, F32Bits, F64Bits},
    type_system::quantity::{Number, Repr},
};

#[cfg(feature = "semantic-compiler")]
pub(crate) fn schema(repr: Repr) -> SchemaBody {
    if let Some(scalar) = repr.builtin() {
        scalar.schema_body()
    } else {
        debug_assert_eq!(repr, Repr::Cr64);
        SchemaBody::Tuple(Box::new([SchemaBody::Rational64, SchemaBody::Rational64]))
    }
}

/// A mixed-scale key has no single lossless scalar store. Use the normal
/// tuple codec and key ordering for both reduced components. Each has a
/// sign, binary exponent, three numerator limbs and an odd denominator.
#[cfg(any(
    all(feature = "semantic-compiler", not(feature = "no_std")),
    all(feature = "resident-artifact", feature = "quantity-arithmetic")
))]
pub(crate) fn quantity_key_schema() -> SchemaBody {
    use SchemaBody::{Bool, SignedInteger as I, UnsignedInteger as U};
    use mech_core::IntegerWidth::{W32, W64, W128};
    let part = || SchemaBody::Tuple(Box::new([Bool, I(W32), U(W64), U(W64), U(W64), U(W128)]));
    SchemaBody::Tuple(Box::new([part(), part()]))
}

#[cfg(feature = "resident-artifact")]
pub(crate) fn quantity_key(x: &Number, scale: (u64, u64)) -> Option<Data> {
    use mech_core::type_system::quantity::BigRational;
    fn component(q: BigRational) -> Option<Data> {
        // Removing powers of two keeps even a subnormal in the same
        // layout. At most 128+64 numerator and 64+64 denominator bits
        // remain after multiplying by the scale. Reduced zero is 0/1.
        let negative = q.numer() < &0.into();
        let n = q.numer().magnitude();
        let d = q.denom().magnitude();
        let a = i32::try_from(n.trailing_zeros().unwrap_or(0)).ok()?;
        let b = i32::try_from(d.trailing_zeros()?).ok()?;
        let coefficient = n >> a as usize;
        let denominator = u128::try_from(d >> b as usize).ok()?;
        let mut words = coefficient.iter_u64_digits();
        let [lo, mid, hi] = core::array::from_fn(|_| Data::U64(words.next().unwrap_or(0)));
        if words.next().is_some() {
            return None;
        }
        Some(Data::Tuple(Box::new([
            Data::Bool(negative),
            Data::I32(a - b),
            hi,
            mid,
            lo,
            Data::U128(denominator),
        ])))
    }
    let [real, imaginary] = x.represented_key(scale)?;
    Some(Data::Tuple(Box::new([
        component(real)?,
        component(imaginary)?,
    ])))
}

pub(crate) fn data(number: &Number) -> Option<Data> {
    let repr = number.kind()?.repr;
    match repr {
        Repr::F32 => Some(Data::F32(F32Bits::from_f32(number.as_f64()? as f32))),
        Repr::F64 => Some(Data::F64(F64Bits::from_f64(number.as_f64()?))),
        Repr::R64 => {
            let q = number.as_rational()?;
            Some(Data::Rational64 {
                numerator: i64::try_from(q.numer()).ok()?,
                denominator: u64::try_from(q.denom()).ok()?,
            })
        }
        Repr::C32 | Repr::C64 | Repr::Cr64 => {
            let re = data(&number.real().ok()?)?;
            let im = data(&number.imag().ok()?)?;
            Some(match (re, im) {
                (Data::F32(a), Data::F32(b)) => Data::Complex32(Complex32Bits::new(a, b)),
                (Data::F64(a), Data::F64(b)) => Data::Complex64(Complex64Bits::new(a, b)),
                (a @ Data::Rational64 { .. }, b @ Data::Rational64 { .. }) => {
                    Data::Tuple(Box::new([a, b]))
                }
                _ => return None,
            })
        }
        Repr::I8 => Some(Data::I8(i8::try_from(number.as_integer()?).ok()?)),
        Repr::I16 => Some(Data::I16(i16::try_from(number.as_integer()?).ok()?)),
        Repr::I32 => Some(Data::I32(i32::try_from(number.as_integer()?).ok()?)),
        Repr::I64 => Some(Data::I64(i64::try_from(number.as_integer()?).ok()?)),
        Repr::I128 => Some(Data::I128(i128::try_from(number.as_integer()?).ok()?)),
        Repr::U8 => Some(Data::U8(u8::try_from(number.as_integer()?).ok()?)),
        Repr::U16 => Some(Data::U16(u16::try_from(number.as_integer()?).ok()?)),
        Repr::U32 => Some(Data::U32(u32::try_from(number.as_integer()?).ok()?)),
        Repr::U64 => Some(Data::U64(u64::try_from(number.as_integer()?).ok()?)),
        Repr::U128 => Some(Data::U128(u128::try_from(number.as_integer()?).ok()?)),
    }
}

pub(crate) fn number(data: &Data) -> Result<Number, String> {
    use mech_core::type_system::quantity::NumericKind;
    let pair = |repr, a, b| Number::complex(&a, &b, &NumericKind::scalar(repr));
    match data {
        Data::Complex64(c) => pair(
            Repr::C64,
            Number::from_f64(c.real().to_f64())?,
            Number::from_f64(c.imaginary().to_f64())?,
        ),
        Data::Complex32(c) => pair(
            Repr::C32,
            Number::from_f32(c.real().to_f32())?,
            Number::from_f32(c.imaginary().to_f32())?,
        ),
        Data::Tuple(items) => {
            let [a @ Data::Rational64 { .. }, b @ Data::Rational64 { .. }] = items.as_ref() else {
                return Err("expected numeric scalar storage".into());
            };
            pair(Repr::Cr64, number(a)?, number(b)?)
        }
        Data::Rational64 {
            numerator,
            denominator,
        } => Number::from_rational(*numerator, *denominator),
        Data::F32(f) => Number::from_f32(f.to_f32()),
        Data::F64(f) => Number::from_f64(f.to_f64()),
        Data::I8(x) => Number::from_integer(*x, Repr::I8),
        Data::I16(x) => Number::from_integer(*x, Repr::I16),
        Data::I32(x) => Number::from_integer(*x, Repr::I32),
        Data::I64(x) => Number::from_integer(*x, Repr::I64),
        Data::I128(x) => Number::from_integer(*x, Repr::I128),
        Data::U8(x) => Number::from_integer(*x, Repr::U8),
        Data::U16(x) => Number::from_integer(*x, Repr::U16),
        Data::U32(x) => Number::from_integer(*x, Repr::U32),
        Data::U64(x) => Number::from_integer(*x, Repr::U64),
        Data::U128(x) => Number::from_integer(*x, Repr::U128),
        _ => Err("expected numeric scalar storage".into()),
    }
}

/// Source intrinsics resolve after local declarations and explicit imports.
/// The checked call names the same operation for both semantic entry points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Component {
    Real,
    Imag,
    Conj,
    Abs2,
}
impl Component {
    #[cfg(feature = "semantic-compiler")]
    pub(crate) fn resolve(name: &str) -> Option<(&'static str, Self)> {
        [
            ("real", Self::Real),
            ("imag", Self::Imag),
            ("conj", Self::Conj),
            ("abs2", Self::Abs2),
        ]
        .into_iter()
        .find(|(source, _)| *source == name)
    }

    #[cfg(feature = "semantic-compiler")]
    pub(crate) fn operation(self) -> &'static str {
        match self {
            Self::Real => "core/complex-real",
            Self::Imag => "core/complex-imag",
            Self::Conj => "core/complex-conj",
            Self::Abs2 => "core/complex-abs2",
        }
    }

    pub(crate) fn apply(self, n: &Number) -> Result<Number, String> {
        match self {
            Self::Real => n.real(),
            Self::Imag => n.imag(),
            Self::Conj => n.conj(),
            Self::Abs2 => n.abs2(),
        }
    }
}
