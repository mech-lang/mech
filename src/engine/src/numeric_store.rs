//! Storage obligations shared by graph construction and updates that
//! perform their destination conversion within a single resident operation.
use mech_core::{SchemaBody, ValueDataDraft};

pub(crate) fn leaf(mut body: &SchemaBody) -> &SchemaBody {
    while let SchemaBody::Matrix { element, .. }
    | SchemaBody::Set { element, .. }
    | SchemaBody::Option(element) = body
    {
        body = element;
    }
    body
}

pub(crate) fn requires_whole(from: &SchemaBody, to: &SchemaBody) -> bool {
    matches!(
        leaf(to),
        SchemaBody::UnsignedInteger(_)
            | SchemaBody::SignedInteger(_)
            | SchemaBody::IntegerInterval(_)
    ) && matches!(
        leaf(from),
        SchemaBody::Rational64 | SchemaBody::FloatingPoint(_) | SchemaBody::Complex(_)
    )
}

pub(crate) fn whole(v: &ValueDataDraft) -> bool {
    match v {
        ValueDataDraft::Option(option) => option.value.as_deref().is_none_or(whole),
        ValueDataDraft::Matrix(cells) | ValueDataDraft::Set(cells) => cells.iter().all(whole),
        ValueDataDraft::Rational64 { denominator, .. } => *denominator == 1,
        ValueDataDraft::F32(v) => v.to_f32().fract() == 0.0,
        ValueDataDraft::F64(v) => v.to_f64().fract() == 0.0,
        ValueDataDraft::Complex32(v) => {
            v.imaginary().to_f32() == 0.0 && v.real().to_f32().fract() == 0.0
        }
        ValueDataDraft::Complex64(v) => {
            v.imaginary().to_f64() == 0.0 && v.real().to_f64().fract() == 0.0
        }
        _ => false,
    }
}
