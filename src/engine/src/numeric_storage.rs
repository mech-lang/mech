//! Physical scalar encoding shared by source constants and resident results.
//! The pair layout for cr64 is selected only by a checked complex operation.
//! Ordinary tuples do not acquire arithmetic or promotion by structural match.
#[cfg(all(feature = "compiler", not(feature = "no_std")))]
use mech_core::SchemaBody;
use mech_core::{
    ValueDataDraft as Data,
    snapshot::{Complex32Bits, Complex64Bits, F32Bits, F64Bits},
    type_system::quantity::{Number, Repr},
};

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
pub(crate) fn schema(repr: Repr) -> SchemaBody {
    if let Some(scalar) = repr.builtin() {
        scalar.schema_body()
    } else {
        debug_assert_eq!(repr, Repr::Cr64);
        SchemaBody::Tuple(Box::new([SchemaBody::Rational64, SchemaBody::Rational64]))
    }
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
    let float = |x| Number::from_f64(x);
    let single = |x| Number::from_f32(x);
    match data {
        Data::Complex64(c) => pair(
            Repr::C64,
            float(c.real().to_f64())?,
            float(c.imaginary().to_f64())?,
        ),
        Data::Complex32(c) => pair(
            Repr::C32,
            single(c.real().to_f32())?,
            single(c.imaginary().to_f32())?,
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
        Data::F32(f) => single(f.to_f32()),
        Data::F64(f) => float(f.to_f64()),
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
