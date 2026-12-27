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
        ValueDataDraft::Option(option) => match (option.present, option.value.as_deref()) {
            (false, None) => true,
            (true, Some(inner)) => whole(inner),
            _ => false,
        },
        ValueDataDraft::Matrix(cells) | ValueDataDraft::Set(cells) => cells.iter().all(whole),
        _ => mech_core::integral_magnitude(v),
    }
}
