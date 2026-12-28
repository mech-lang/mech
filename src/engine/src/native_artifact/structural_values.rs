//! Canonical child trees covered by the native projection's construction witness.
//! Word matrices use their typed packed constructor with admitted shape closure.
//! Field-label drafts and foreign Dynamic roots still require their own witnesses.
use mech_core::SchemaBody;

pub(crate) use crate::resident::structural_values::{carrier_component_matches, carrier_matrix};

pub(crate) fn sequence_pattern_element(body: &SchemaBody) -> Option<&SchemaBody> {
    use mech_core::IntegerWidth;
    const U64: SchemaBody = SchemaBody::UnsignedInteger(IntegerWidth::W64);
    let element = match body {
        SchemaBody::Matrix { element, dimensions } if dimensions.len() == 2 => element,
        SchemaBody::Set { element, .. } => element,
        _ => return None,
    };
    let signed_sequence = matches!(body, SchemaBody::Matrix { dimensions, .. }
        if dimensions.contains(&mech_core::DimensionExpr::Constant(1)))
        && matches!(element.as_ref(), SchemaBody::SignedInteger(IntegerWidth::W64));
    let supported = element.as_ref() == &U64
        || signed_sequence
        || (matches!(body, SchemaBody::Set { .. }) && crate::artifact::is_u64_row_key(element))
        || matches!(element.as_ref(), SchemaBody::Tuple(fields) if fields.as_ref() == [U64, U64]);
    supported.then_some(element.as_ref())
}

pub(crate) fn supported(body: &SchemaBody) -> bool {
    fn visit(body: &SchemaBody, depth: usize) -> bool {
        if depth >= 32 {
            return false;
        }
        match body {
            SchemaBody::Bool
            | SchemaBody::Id
            | SchemaBody::Index
            | SchemaBody::Atom(_)
            | SchemaBody::String
            | SchemaBody::UnsignedInteger(_)
            | SchemaBody::SignedInteger(_)
            | SchemaBody::FloatingPoint(_)
            | SchemaBody::Complex(_)
            | SchemaBody::Rational64 => true,
            SchemaBody::Matrix { .. } => carrier_matrix(body),
            SchemaBody::Tuple(items) => items.iter().all(|item| visit(item, depth + 1)),
            SchemaBody::Option(item) | SchemaBody::Set { element: item, .. } => {
                visit(item, depth + 1)
            }
            SchemaBody::Map { key, value, .. } => visit(key, depth + 1) && visit(value, depth + 1),
            SchemaBody::Enum { variants, .. } => variants.iter().all(|variant| {
                variant
                    .payload
                    .as_ref()
                    .is_none_or(|item| visit(item, depth + 1))
            }),
            _ => false,
        }
    }
    visit(body, 0)
}
