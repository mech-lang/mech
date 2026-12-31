use super::{EnumVariantSchema, Schema, SchemaBody, SchemaDraft, SchemaField};
use crate::dimension::{
    canonicalize_dimension_environment, collect_dimension_references, normalize_dimension,
    rewrite_dimension_references,
};
use crate::{
    DimensionEnvironmentBuilder, DimensionParameterDeclaration, DimensionParameterId,
    SchemaNameCategory, SemanticModelError,
};

/// Clone a declared schema's dimension parameters into a consuming annotation.
/// Each use receives fresh parameter IDs while preserving bounds and repeated
/// references within that use.
pub fn rebase_schema_draft_dimensions(
    draft: &SchemaDraft,
    into: &mut DimensionEnvironmentBuilder,
) -> Result<SchemaBody, SemanticModelError> {
    if draft.dimension_parameters.is_empty() && dimension_free(&draft.body) {
        return Ok(draft.body.clone());
    }
    let mut old_to_new = Vec::with_capacity(draft.dimension_parameters.len());
    for parameter in &draft.dimension_parameters {
        let lower = rewrite_dimension_references(&parameter.lower_bound, &old_to_new)?;
        let upper = parameter
            .upper_bound
            .as_ref()
            .map(|bound| rewrite_dimension_references(bound, &old_to_new))
            .transpose()?;
        let id = into.declare(parameter.origin, parameter.lifetime, lower, upper)?;
        old_to_new.push(Some(id));
    }
    rewrite_body_dimensions(&draft.body, &old_to_new)
}

#[cfg(feature = "no_std")]
use alloc::{boxed::Box, collections::BTreeSet, string::String, vec::Vec};
#[cfg(not(feature = "no_std"))]
use std::{boxed::Box, collections::BTreeSet, string::String, vec::Vec};

// No dimension expressions exist below scalar products, options and
// tagged alternatives. Keep those subtrees shared through normalization
// and rebasing while retaining the normal name, key and interval checks.
fn dimension_free(body: &SchemaBody) -> bool {
    match body {
        SchemaBody::Enum { variants, .. } => variants
            .iter()
            .all(|v| v.payload.as_ref().is_none_or(dimension_free)),
        SchemaBody::Tuple(items) => items.iter().all(dimension_free),
        SchemaBody::Option(inner) => dimension_free(inner),
        SchemaBody::Record(fields) => fields.iter().all(|f| dimension_free(&f.schema)),
        // Constant axes are already normal and have no parameter to rebase.
        // A hole, arithmetic expression or parameter still needs the full walk.
        SchemaBody::Matrix {
            element,
            dimensions,
        } => {
            dimensions
                .iter()
                .all(|axis| matches!(axis, crate::DimensionExpr::Constant(_)))
                && dimension_free(element)
        }
        SchemaBody::Table { .. } | SchemaBody::Map { .. } | SchemaBody::Set { .. } => false,
        _ => true,
    }
}

pub(super) fn finalize_schema(
    body: SchemaBody,
    dimension_parameters: &[DimensionParameterDeclaration],
) -> Result<Schema, SemanticModelError> {
    validate_names_and_keyability(&body)?;
    let closed = dimension_free(&body);
    let body = if closed {
        body
    } else {
        normalize_body_dimensions(body, dimension_parameters.len())?
    };
    let mut references = Vec::new();
    if !closed {
        collect_body_dimension_references(&body, &mut references);
    }
    let environment = canonicalize_dimension_environment(dimension_parameters, &references)?;
    let body = if closed {
        body
    } else {
        let body = rewrite_body_dimensions(&body, &environment.old_to_new)?;
        let body = normalize_body_dimensions(body, environment.parameters.len())?;
        validate_names_and_keyability(&body)?;
        body
    };
    let mut schema = Schema {
        dimension_parameters: environment.parameters,
        body,
        canonical_key: crate::SchemaKey::from_bytes([0; 32]),
    };
    // The temporary is private until its complete canonical identity is set.
    schema.canonical_key = Schema::key_for_canonical_bytes(&schema.canonical_bytes());
    Ok(schema)
}

fn validate_names_and_keyability(body: &SchemaBody) -> Result<(), SemanticModelError> {
    match body {
        SchemaBody::IntegerInterval(interval) => {
            if !interval.is_valid() {
                return Err(SemanticModelError::InvalidIntegerIntervalV1);
            }
        }
        SchemaBody::Enum { variants, .. } => {
            validate_unique_names(
                variants.iter().map(|variant| &variant.name),
                SchemaNameCategory::EnumVariant,
            )?;
            for variant in variants.iter() {
                if let Some(payload) = &variant.payload {
                    validate_names_and_keyability(payload)?;
                }
            }
        }
        SchemaBody::Option(element) => validate_names_and_keyability(element)?,
        SchemaBody::Tuple(elements) => {
            for element in elements {
                validate_names_and_keyability(element)?;
            }
        }
        SchemaBody::Record(fields) => {
            validate_unique_names(
                fields.iter().map(|field| &field.name),
                SchemaNameCategory::RecordField,
            )?;
            for field in fields {
                validate_names_and_keyability(&field.schema)?;
            }
        }
        SchemaBody::Matrix { element, .. } => validate_names_and_keyability(element)?,
        SchemaBody::Table { columns, .. } => {
            validate_unique_names(
                columns.iter().map(|field| &field.name),
                SchemaNameCategory::TableColumn,
            )?;
            for column in columns {
                validate_names_and_keyability(&column.schema)?;
            }
        }
        SchemaBody::Set { element, .. } => {
            validate_names_and_keyability(element)?;
            if !is_body_keyable(element) {
                return Err(SemanticModelError::SchemaNotKeyableV1);
            }
        }
        SchemaBody::Map { key, value, .. } => {
            validate_names_and_keyability(key)?;
            if !is_body_keyable(key) {
                return Err(SemanticModelError::SchemaNotKeyableV1);
            }
            validate_names_and_keyability(value)?;
        }
        SchemaBody::Dynamic
        | SchemaBody::Bool
        | SchemaBody::UnsignedInteger(_)
        | SchemaBody::SignedInteger(_)
        | SchemaBody::FloatingPoint(_)
        | SchemaBody::Complex(_)
        | SchemaBody::Rational64
        | SchemaBody::String
        | SchemaBody::Id
        | SchemaBody::Index
        | SchemaBody::Atom(_)
        | SchemaBody::ReifiedType => {}
    }
    Ok(())
}

fn validate_unique_names<'a>(
    names: impl ExactSizeIterator<Item = &'a String> + Clone,
    category: SchemaNameCategory,
) -> Result<(), SemanticModelError> {
    // Short products and binary choices have at most three comparisons.
    // Keep the same first duplicate and source order for every arity.
    let small = names.len() <= 3;
    let mut seen = BTreeSet::new();
    for (i, name) in names.clone().enumerate() {
        let duplicate = if small {
            names.clone().take(i).any(|prior| prior == name)
        } else {
            !seen.insert(name)
        };
        if duplicate {
            return Err(SemanticModelError::DuplicateSchemaNameV1 {
                category,
                name: name.clone(),
            });
        }
    }
    Ok(())
}

pub(crate) fn is_body_keyable(body: &SchemaBody) -> bool {
    match body {
        SchemaBody::IntegerInterval(_) => true,
        SchemaBody::Bool
        | SchemaBody::UnsignedInteger(_)
        | SchemaBody::SignedInteger(_)
        | SchemaBody::FloatingPoint(_)
        | SchemaBody::Rational64
        | SchemaBody::String
        | SchemaBody::Id
        | SchemaBody::Index
        | SchemaBody::Atom(_) => true,
        SchemaBody::Enum { variants, .. } => variants
            .iter()
            .all(|variant| variant.payload.as_ref().is_none_or(is_body_keyable)),
        SchemaBody::Option(element) => is_body_keyable(element),
        SchemaBody::Tuple(elements) => elements.iter().all(is_body_keyable),
        SchemaBody::Record(fields) => fields.iter().all(|field| is_body_keyable(&field.schema)),
        SchemaBody::Dynamic | SchemaBody::Complex(_) => false,
        SchemaBody::Matrix { element, .. } => is_body_keyable(element),
        SchemaBody::Set { element, .. } => is_body_keyable(element),
        SchemaBody::Table { .. } | SchemaBody::Map { .. } | SchemaBody::ReifiedType => false,
    }
}

pub(super) fn collect_body_dimension_references(
    body: &SchemaBody,
    references: &mut Vec<DimensionParameterId>,
) {
    match body {
        SchemaBody::IntegerInterval(_) => {}
        SchemaBody::Enum { variants, .. } => {
            for variant in variants.iter() {
                if let Some(payload) = &variant.payload {
                    collect_body_dimension_references(payload, references);
                }
            }
        }
        SchemaBody::Option(element) => collect_body_dimension_references(element, references),
        SchemaBody::Tuple(elements) => {
            for element in elements {
                collect_body_dimension_references(element, references);
            }
        }
        SchemaBody::Record(fields) => collect_field_dimension_references(fields, references),
        SchemaBody::Matrix {
            element,
            dimensions,
        } => {
            collect_body_dimension_references(element, references);
            for dimension in dimensions {
                collect_dimension_references(dimension, references);
            }
        }
        SchemaBody::Table { columns, rows } => {
            collect_field_dimension_references(columns, references);
            collect_cardinality_references(rows, references);
        }
        SchemaBody::Set {
            element,
            cardinality,
        } => {
            collect_body_dimension_references(element, references);
            collect_cardinality_references(cardinality, references);
        }
        SchemaBody::Map {
            key,
            value,
            cardinality,
        } => {
            collect_body_dimension_references(key, references);
            collect_body_dimension_references(value, references);
            collect_cardinality_references(cardinality, references);
        }
        SchemaBody::Dynamic
        | SchemaBody::Bool
        | SchemaBody::UnsignedInteger(_)
        | SchemaBody::SignedInteger(_)
        | SchemaBody::FloatingPoint(_)
        | SchemaBody::Complex(_)
        | SchemaBody::Rational64
        | SchemaBody::String
        | SchemaBody::Id
        | SchemaBody::Index
        | SchemaBody::Atom(_)
        | SchemaBody::ReifiedType => {}
    }
}

fn collect_field_dimension_references(
    fields: &[SchemaField],
    references: &mut Vec<DimensionParameterId>,
) {
    for field in fields {
        collect_body_dimension_references(&field.schema, references);
    }
}

fn rewrite_body_dimensions(
    body: &SchemaBody,
    old_to_new: &[Option<DimensionParameterId>],
) -> Result<SchemaBody, SemanticModelError> {
    Ok(match body {
        SchemaBody::IntegerInterval(interval) => SchemaBody::IntegerInterval(*interval),
        SchemaBody::Dynamic => SchemaBody::Dynamic,
        SchemaBody::Bool => SchemaBody::Bool,
        SchemaBody::UnsignedInteger(width) => SchemaBody::UnsignedInteger(*width),
        SchemaBody::SignedInteger(width) => SchemaBody::SignedInteger(*width),
        SchemaBody::FloatingPoint(width) => SchemaBody::FloatingPoint(*width),
        SchemaBody::Complex(width) => SchemaBody::Complex(*width),
        SchemaBody::Rational64 => SchemaBody::Rational64,
        SchemaBody::String => SchemaBody::String,
        SchemaBody::Id => SchemaBody::Id,
        SchemaBody::Index => SchemaBody::Index,
        SchemaBody::Atom(key) => SchemaBody::Atom(*key),
        SchemaBody::Enum { key, variants } => SchemaBody::Enum {
            key: *key,
            variants: variants
                .iter()
                .map(|variant| {
                    Ok(EnumVariantSchema {
                        name: variant.name.clone(),
                        payload: variant
                            .payload
                            .as_ref()
                            .map(|payload| rewrite_body_dimensions(payload, old_to_new))
                            .transpose()?,
                    })
                })
                .collect::<Result<Vec<_>, _>>()?
                .into(),
        },
        SchemaBody::Option(element) => {
            SchemaBody::Option(Box::new(rewrite_body_dimensions(element, old_to_new)?))
        }
        SchemaBody::Tuple(elements) => SchemaBody::Tuple(
            elements
                .iter()
                .map(|element| rewrite_body_dimensions(element, old_to_new))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        SchemaBody::Record(fields) => SchemaBody::Record(rewrite_fields(fields, old_to_new)?),
        SchemaBody::Matrix {
            element,
            dimensions,
        } => SchemaBody::Matrix {
            element: Box::new(rewrite_body_dimensions(element, old_to_new)?),
            dimensions: dimensions
                .iter()
                .map(|dimension| rewrite_dimension_references(dimension, old_to_new))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        },
        SchemaBody::Table { columns, rows } => SchemaBody::Table {
            columns: rewrite_fields(columns, old_to_new)?,
            rows: rewrite_cardinality_references(rows, old_to_new)?,
        },
        SchemaBody::Set {
            element,
            cardinality,
        } => SchemaBody::Set {
            element: Box::new(rewrite_body_dimensions(element, old_to_new)?),
            cardinality: rewrite_cardinality_references(cardinality, old_to_new)?,
        },
        SchemaBody::Map {
            key,
            value,
            cardinality,
        } => SchemaBody::Map {
            key: Box::new(rewrite_body_dimensions(key, old_to_new)?),
            value: Box::new(rewrite_body_dimensions(value, old_to_new)?),
            cardinality: rewrite_cardinality_references(cardinality, old_to_new)?,
        },
        SchemaBody::ReifiedType => SchemaBody::ReifiedType,
    })
}

fn rewrite_fields(
    fields: &[SchemaField],
    old_to_new: &[Option<DimensionParameterId>],
) -> Result<Box<[SchemaField]>, SemanticModelError> {
    fields
        .iter()
        .map(|field| {
            Ok(SchemaField {
                name: field.name.clone(),
                schema: rewrite_body_dimensions(&field.schema, old_to_new)?,
            })
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Vec::into_boxed_slice)
}

fn normalize_body_dimensions(
    body: SchemaBody,
    parameter_count: usize,
) -> Result<SchemaBody, SemanticModelError> {
    Ok(match body {
        SchemaBody::Enum { key, variants } => SchemaBody::Enum {
            key,
            variants: variants
                .iter()
                .cloned()
                .map(|variant| {
                    Ok(EnumVariantSchema {
                        name: variant.name,
                        payload: variant
                            .payload
                            .map(|payload| normalize_body_dimensions(payload, parameter_count))
                            .transpose()?,
                    })
                })
                .collect::<Result<Vec<_>, _>>()?
                .into(),
        },
        SchemaBody::Option(element) => SchemaBody::Option(Box::new(normalize_body_dimensions(
            *element,
            parameter_count,
        )?)),
        SchemaBody::Tuple(elements) => SchemaBody::Tuple(
            elements
                .into_vec()
                .into_iter()
                .map(|element| normalize_body_dimensions(element, parameter_count))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        SchemaBody::Record(fields) => {
            SchemaBody::Record(normalize_fields(fields, parameter_count)?)
        }
        SchemaBody::Matrix {
            element,
            dimensions,
        } => SchemaBody::Matrix {
            element: Box::new(normalize_body_dimensions(*element, parameter_count)?),
            dimensions: dimensions
                .iter()
                .map(|dimension| normalize_dimension(dimension, parameter_count))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        },
        SchemaBody::Table { columns, rows } => SchemaBody::Table {
            columns: normalize_fields(columns, parameter_count)?,
            rows: normalize_cardinality(rows, parameter_count)?,
        },
        SchemaBody::Set {
            element,
            cardinality,
        } => SchemaBody::Set {
            element: Box::new(normalize_body_dimensions(*element, parameter_count)?),
            cardinality: normalize_cardinality(cardinality, parameter_count)?,
        },
        SchemaBody::Map {
            key,
            value,
            cardinality,
        } => SchemaBody::Map {
            key: Box::new(normalize_body_dimensions(*key, parameter_count)?),
            value: Box::new(normalize_body_dimensions(*value, parameter_count)?),
            cardinality: normalize_cardinality(cardinality, parameter_count)?,
        },
        other => other,
    })
}

fn collect_cardinality_references(
    cardinality: &crate::CardinalitySpec,
    references: &mut Vec<crate::DimensionParameterId>,
) {
    match cardinality {
        crate::CardinalitySpec::Exact(value)
        | crate::CardinalitySpec::Dynamic {
            upper_bound: Some(value),
        } => collect_dimension_references(value, references),
        crate::CardinalitySpec::Dynamic { upper_bound: None } => {}
    }
}

fn rewrite_cardinality_references(
    cardinality: &crate::CardinalitySpec,
    old_to_new: &[Option<crate::DimensionParameterId>],
) -> Result<crate::CardinalitySpec, SemanticModelError> {
    Ok(match cardinality {
        crate::CardinalitySpec::Exact(value) => {
            crate::CardinalitySpec::Exact(rewrite_dimension_references(value, old_to_new)?)
        }
        crate::CardinalitySpec::Dynamic { upper_bound } => crate::CardinalitySpec::Dynamic {
            upper_bound: upper_bound
                .as_ref()
                .map(|value| rewrite_dimension_references(value, old_to_new))
                .transpose()?,
        },
    })
}

fn normalize_cardinality(
    cardinality: crate::CardinalitySpec,
    parameter_count: usize,
) -> Result<crate::CardinalitySpec, SemanticModelError> {
    Ok(match cardinality {
        crate::CardinalitySpec::Exact(value) => {
            crate::CardinalitySpec::Exact(normalize_dimension(&value, parameter_count)?)
        }
        crate::CardinalitySpec::Dynamic { upper_bound } => crate::CardinalitySpec::Dynamic {
            upper_bound: upper_bound
                .as_ref()
                .map(|value| normalize_dimension(value, parameter_count))
                .transpose()?,
        },
    })
}

fn normalize_fields(
    fields: Box<[SchemaField]>,
    parameter_count: usize,
) -> Result<Box<[SchemaField]>, SemanticModelError> {
    fields
        .into_vec()
        .into_iter()
        .map(|field| {
            Ok(SchemaField {
                name: field.name,
                schema: normalize_body_dimensions(field.schema, parameter_count)?,
            })
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Vec::into_boxed_slice)
}
