//! Transport unbounded unsigned matrices through control using their word
//! buffer. Only operations that depend on the flat element extent consume
//! these buffers until a separate shape witness is available.
use super::{D, I64, Result, S, Schema, U64, U128, backend, set_buffer, wide, words};
use mech_core::{CardinalitySpec, DimensionLifetime};

/// A virtual row must have one builder and one publication. A second
/// producer on a different branch could otherwise bypass its private
/// storage. Keep fixed extents and constrained shapes on the ordinary path.
pub(super) fn single_dynamic_row(facts: &super::NativeProgramFacts<'_>, index: u32) -> bool {
    let plan = facts.plan();
    let collection = &plan.collections()[index as usize];
    let row = collection.output();
    let schema = plan.values()[row.get() as usize].definition();
    let S::Matrix { dimensions, .. } = schema.body() else { return false };
    let [D::Constant(1), D::Parameter(columns)] = dimensions.as_ref() else { return false };
    let [extent] = schema.dimension_parameters() else { return false };
    let Ok([begin, end]) = facts.definition_sites(row.get()) else { return false };
    columns.get() == 0
        && extent.lifetime() == DimensionLifetime::Turn
        && extent.lower_bound() == &D::Constant(0)
        && extent.upper_bound().is_none()
        && begin.role() == super::Producer::CollectionBuilder
        && begin.site() == Some(collection.begin())
        && end.role() == super::Producer::MaterializedCollection
        && end.site() == Some(collection.finish())
}

pub(super) fn open_words(body: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if matches!(element.as_ref(), &I64 | &U64 | &U128)
            && matches!(dimensions.as_ref(), [D::Parameter(rows), D::Parameter(columns)]
                        if rows != columns))
}

fn contains_open_words(body: &S) -> bool {
    match body {
        S::Tuple(fields) => fields.iter().any(contains_open_words),
        S::Enum { variants, .. } => variants
            .iter()
            .filter_map(|variant| variant.payload.as_ref())
            .any(contains_open_words),
        S::Matrix { element, .. } => open_words(body) || contains_open_words(element),
        S::Option(payload) => contains_open_words(payload),
        _ => false,
    }
}

pub(super) fn validate_schema(schema: &Schema) -> Result<()> {
    if !contains_open_words(schema.body()) {
        return Ok(());
    }
    let mut used = vec![false; schema.dimension_parameters().len()];
    let unconstrained = schema.dimension_parameters().iter().all(|parameter| {
        parameter.lifetime() == DimensionLifetime::Turn
            && parameter.lower_bound() == &D::Constant(0)
            && parameter.upper_bound().is_none()
    });
    if !unconstrained
        || !independent_axes(schema.body(), &mut used)
        || used.iter().any(|used| !used)
    {
        return Err(backend(
            "thin open word matrices need independent turn dimensions",
        ));
    }
    Ok(())
}

fn independent_axes(body: &S, used: &mut [bool]) -> bool {
    match body {
        S::Tuple(fields) => fields.iter().all(|field| independent_axes(field, used)),
        S::Enum { variants, .. } => variants
            .iter()
            .filter_map(|variant| variant.payload.as_ref())
            .all(|field| independent_axes(field, used)),
        S::Matrix {
            element,
            dimensions,
        } => {
            !contains_open_words(element)
                && (open_words(body) || words(body) || wide::is_word_row(body, &U128))
                && dimensions.iter().all(|axis| use_axis(axis, used))
        }
        S::Set { cardinality, .. } if set_buffer(body) => match cardinality {
            CardinalitySpec::Exact(count) => use_axis(count, used),
            CardinalitySpec::Dynamic { upper_bound: None } => true,
            _ => false,
        },
        S::String
        | S::Bool
        | S::Index
        | S::UnsignedInteger(_)
        | S::SignedInteger(_)
        | S::FloatingPoint(_) => true,
        S::Option(item) => independent_axes(item, used),
        _ => false,
    }
}

fn use_axis(axis: &D, used: &mut [bool]) -> bool {
    match axis {
        D::Constant(_) => true,
        D::Parameter(id) => used
            .get_mut(id.get() as usize)
            .is_some_and(|used| !std::mem::replace(used, true)),
        _ => false,
    }
}

pub(super) fn validate_move(actual: &S, expected: &S) -> Result<()> {
    if permits_move(actual, expected) {
        Ok(())
    } else {
        Err(backend(
            "thin word transport cannot establish the required matrix shape",
        ))
    }
}

fn permits_move(actual: &S, expected: &S) -> bool {
    if matches!(actual, S::Map { .. }) && matches!(expected, S::Map { .. }) {
        if super::maps::coordinate_word_map(actual) || super::maps::coordinate_word_map(expected) {
            // Sharing the backing index does not make one- and two-axis keys interchangeable.
            return actual == expected;
        }
        let a = super::maps::pair_map_set_lanes(actual);
        let b = super::maps::pair_map_set_lanes(expected);
        if a.is_some() || b.is_some() {
            return a == b;
        }
        return super::maps::payload(actual).is_some() == super::maps::payload(expected).is_some();
    }
    if let (S::Tuple(actual), S::Tuple(expected)) = (actual, expected) {
        return actual.len() == expected.len()
            && actual.iter().zip(expected).all(|(a, b)| permits_move(a, b));
    }
    if actual == expected || !(contains_open_words(actual) || contains_open_words(expected)) {
        return true;
    }
    if open_words(expected)
        && let S::Matrix { element, .. } = expected
    {
        return wide::is_flat_word_matrix(actual, element);
    }
    match (actual, expected) {
        (S::Option(actual), S::Option(expected)) => permits_move(actual, expected),
        _ => false,
    }
}
