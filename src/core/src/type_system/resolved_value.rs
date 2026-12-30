//! Storage-blind certificates connecting resolved types to canonical schemas.

use super::{BuiltinScalarKind, ResolvedType, TypeConstraintFailure, TypeResolutionError};
use crate::{
    CardinalitySpec, DimensionExpr, DimensionParameterDeclaration, DimensionParameterId,
    DimensionParameterOrigin, KindExpr, KindField, Schema, SchemaBody, SchemaDraft, SchemaField,
    SemanticModelError, ShapeInstance, exact_type_equal,
};

#[path = "conversion_axis_witness.rs"]
mod conversion_axes;
use conversion_axes::ConversionAxisWitnesses;

#[cfg(feature = "no_std")]
use alloc::{boxed::Box, collections::BTreeSet, format, string::String, sync::Arc, vec, vec::Vec};
#[cfg(not(feature = "no_std"))]
use std::{boxed::Box, collections::BTreeSet, format, string::String, sync::Arc, vec, vec::Vec};

#[cfg(test)]
#[path = "resolved_value_witness_tests.rs"]
mod witness_tests;

#[cfg(test)]
#[path = "resolved_value_storage_tests.rs"]
mod storage_tests;

/// Semantic authority for constructing one resolved output schema. These
/// rules are selected with the source overload and never by a runtime factory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedOutputSchemaRule {
    FromResolvedType,
    FromInput(usize),
    TransposeOfInput(usize),
    Declared(SchemaBody),
    DynamicMap,
    DynamicSetCartesianProduct,
    DynamicSetPowerset,
}

/// A validated semantic type, canonical schema, and current shape.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedValueDescriptor {
    contract: Arc<ResolvedValueContract>,
    shape: ShapeInstance,
}

// Only the association certified by the constructors is shared. Runtime
// extents, publication footprints and admission remain local to each use.
#[derive(Debug, Eq, PartialEq)]
struct ResolvedValueContract {
    resolved_type: ResolvedType,
    schema: Schema,
}

impl ResolvedValueDescriptor {
    /// Restore immutable neutral-shape metadata emitted by the checked compiler.
    /// Current Values must still pass ordinary fresh-shape construction and all
    /// runtime admission; this constructor grants neither.
    ///
    /// # Safety
    /// The complete normalized type, including predicate evidence, must be
    /// established as this exact canonical schema's compiler-derived type under
    /// the same genuine checked Object provenance as the enclosing descriptor.
    /// Confine both inputs until that association is established. An ID, digest
    /// or successful wire parse is not semantic authority.
    pub unsafe fn from_build_owned_neutral_type(
        schema: Schema,
        resolved_type: ResolvedType,
    ) -> Result<Self, TypeResolutionError> {
        let shape = schema
            .instantiate_shape(vec![0; schema.dimension_parameters().len()].into())
            .map_err(TypeResolutionError::semantic)?;
        Ok(Self {
            contract: Arc::new(ResolvedValueContract {
                resolved_type,
                schema,
            }),
            shape,
        })
    }

    pub fn new(
        resolved_type: ResolvedType,
        schema: Schema,
        shape: ShapeInstance,
    ) -> Result<Self, TypeResolutionError> {
        let derived = ResolvedType::from_schema(&schema, &shape)?;
        if !exact_type_equal(&resolved_type, &derived) {
            return Err(descriptor_mismatch(&resolved_type, &derived));
        }
        Ok(Self {
            contract: Arc::new(ResolvedValueContract {
                resolved_type,
                schema,
            }),
            shape,
        })
    }

    pub fn from_schema(schema: Schema, shape: ShapeInstance) -> Result<Self, TypeResolutionError> {
        // from_schema validates all shape parameters against this schema.
        // Only new also needs to compare an independently supplied type.
        let resolved_type = ResolvedType::from_schema(&schema, &shape)?;
        Ok(Self {
            contract: Arc::new(ResolvedValueContract {
                resolved_type,
                schema,
            }),
            shape,
        })
    }

    /// Reuse this schema's validated semantic type with a fresh shape. Type
    /// derivation depends on the immutable schema and its declarations, never
    /// on current parameter values. Bounds and all body extents are checked
    /// again; this retains no value or execution admission.
    pub fn with_current_shape(&self, shape: ShapeInstance) -> Result<Self, TypeResolutionError> {
        self.schema()
            .validate_shape(&shape)
            .map_err(TypeResolutionError::semantic)?;
        Ok(Self {
            contract: self.contract.clone(),
            shape,
        })
    }

    pub fn resolved_type(&self) -> &ResolvedType {
        &self.contract.resolved_type
    }

    pub fn schema(&self) -> &Schema {
        &self.contract.schema
    }

    pub const fn shape(&self) -> &ShapeInstance {
        &self.shape
    }

    /// Returns whether both descriptors prove the same semantic value
    /// contract. Turn-scoped extents may carry different current values at
    /// adjacent nodes; program-scoped extents remain invariant.
    pub fn has_same_type_contract(&self, other: &Self) -> bool {
        exact_type_equal(self.resolved_type(), other.resolved_type())
            && self.schema() == other.schema()
            && self.shape().parameter_values().len() == other.shape().parameter_values().len()
            && self
                .schema()
                .dimension_parameters()
                .iter()
                .zip(
                    self.shape()
                        .parameter_values()
                        .iter()
                        .zip(other.shape().parameter_values()),
                )
                .all(|(parameter, (left, right))| {
                    parameter.lifetime() == crate::DimensionLifetime::Turn || left == right
                })
    }

    pub fn current_extents(&self) -> Result<Box<[u64]>, SemanticModelError> {
        let mut dimensions = Vec::new();
        match self.schema().body() {
            SchemaBody::Matrix {
                dimensions: matrix_dimensions,
                ..
            } => dimensions.extend(matrix_dimensions.iter()),
            SchemaBody::Table {
                rows: CardinalitySpec::Exact(rows),
                ..
            } => dimensions.push(rows),
            SchemaBody::Set {
                cardinality: CardinalitySpec::Exact(cardinality),
                ..
            }
            | SchemaBody::Map {
                cardinality: CardinalitySpec::Exact(cardinality),
                ..
            } => dimensions.push(cardinality),
            _ => {}
        }
        dimensions
            .into_iter()
            .map(|dimension| self.shape.resolve_dimension(dimension))
            .collect::<Result<Vec<_>, _>>()
            .map(Vec::into_boxed_slice)
    }
}

/// Materializes a canonical output descriptor from semantic authority only.
pub fn materialize_resolved_output(
    resolved: &ResolvedType,
    rule: &ResolvedOutputSchemaRule,
    inputs: &[ResolvedValueDescriptor],
    current_extents: Box<[u64]>,
) -> Result<ResolvedValueDescriptor, TypeResolutionError> {
    if let ResolvedOutputSchemaRule::TransposeOfInput(index) = rule {
        let input = inputs
            .get(*index)
            .ok_or_else(|| invalid_rule(format!("input {index} is unavailable")))?;
        let SchemaBody::Matrix {
            element,
            dimensions,
        } = input.schema().body()
        else {
            return Err(invalid_rule(format!(
                "transpose input {index} is not a matrix"
            )));
        };
        let [rows, columns] = dimensions.as_ref() else {
            return Err(invalid_rule(format!(
                "transpose input {index} does not have two dimensions"
            )));
        };
        let schema = SchemaDraft {
            dimension_parameters: input
                .schema()
                .dimension_parameters()
                .iter()
                .enumerate()
                .map(|(index, parameter)| DimensionParameterDeclaration {
                    id: DimensionParameterId::new(index as u32),
                    origin: DimensionParameterOrigin::Inferred,
                    lifetime: parameter.lifetime(),
                    lower_bound: parameter.lower_bound().clone(),
                    upper_bound: parameter.upper_bound().cloned(),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            body: SchemaBody::Matrix {
                element: element.clone(),
                dimensions: vec![columns.clone(), rows.clone()].into_boxed_slice(),
            },
        }
        .finalize()
        .map_err(TypeResolutionError::semantic)?;
        let shape = shape_for_resolved_extents(&schema, &current_extents)?;
        return ResolvedValueDescriptor::new(resolved.clone(), schema, shape);
    }
    let template = match rule {
        ResolvedOutputSchemaRule::FromResolvedType => {
            schema_body_from_resolved(resolved.kind(), resolved.dimension_parameters())?
        }
        ResolvedOutputSchemaRule::FromInput(index) => inputs
            .get(*index)
            .map(|input| input.schema().body().clone())
            .ok_or_else(|| invalid_rule(format!("input {index} is unavailable")))?,
        ResolvedOutputSchemaRule::TransposeOfInput(_) => unreachable!("handled above"),
        ResolvedOutputSchemaRule::Declared(body) => body.clone(),
        ResolvedOutputSchemaRule::DynamicMap => {
            let SchemaBody::Map { key, value, .. } =
                schema_body_from_resolved(resolved.kind(), resolved.dimension_parameters())?
            else {
                return Err(invalid_rule("dynamic map output requires a map kind"));
            };
            SchemaBody::Map {
                key,
                value,
                cardinality: CardinalitySpec::Dynamic { upper_bound: None },
            }
        }
        ResolvedOutputSchemaRule::DynamicSetCartesianProduct => {
            if inputs.len() != 2 {
                return Err(invalid_rule(format!(
                    "set Cartesian product requires two inputs, received {}",
                    inputs.len()
                )));
            }
            SchemaBody::Set {
                element: Box::new(SchemaBody::Tuple(
                    vec![set_element(&inputs[0])?, set_element(&inputs[1])?].into_boxed_slice(),
                )),
                cardinality: CardinalitySpec::Dynamic { upper_bound: None },
            }
        }
        ResolvedOutputSchemaRule::DynamicSetPowerset => {
            let input = inputs
                .first()
                .ok_or_else(|| invalid_rule("set powerset requires one input"))?;
            let SchemaBody::Set {
                element,
                cardinality,
            } = input.schema().body()
            else {
                return Err(invalid_rule("set powerset input is not a set"));
            };
            let upper_bound = match cardinality {
                CardinalitySpec::Exact(cardinality) => Some(cardinality.clone()),
                CardinalitySpec::Dynamic { upper_bound } => upper_bound.clone(),
            };
            SchemaBody::Set {
                element: Box::new(SchemaBody::Set {
                    element: element.clone(),
                    cardinality: CardinalitySpec::Dynamic { upper_bound },
                }),
                cardinality: CardinalitySpec::Dynamic { upper_bound: None },
            }
        }
    };
    let schema = schema_for_resolved(resolved, &template)?;
    let shape = shape_for_resolved_extents(&schema, &current_extents)?;
    ResolvedValueDescriptor::new(resolved.clone(), schema, shape)
}

fn set_element(input: &ResolvedValueDescriptor) -> Result<SchemaBody, TypeResolutionError> {
    match input.schema().body() {
        SchemaBody::Set { element, .. } => Ok(element.as_ref().clone()),
        _ => Err(invalid_rule("set operation input is not a set")),
    }
}

fn schema_for_resolved(
    resolved: &ResolvedType,
    template: &SchemaBody,
) -> Result<Schema, TypeResolutionError> {
    let mut dynamic_parameters = BTreeSet::new();
    collect_dynamic_extent_parameters(
        resolved.kind(),
        template,
        resolved.dimension_parameters(),
        &mut dynamic_parameters,
    )?;
    let mut old_to_new = vec![None; resolved.dimension_parameters().len()];
    let mut next = 0_u32;
    for old in 0..resolved.dimension_parameters().len() {
        let old = crate::DimensionParameterId::new(old as u32);
        if !dynamic_parameters.contains(&old) {
            old_to_new[old.get() as usize] = Some(crate::DimensionParameterId::new(next));
            next = next
                .checked_add(1)
                .ok_or_else(|| invalid_rule("too many output dimensions"))?;
        }
    }
    let dimension_parameters = resolved
        .dimension_parameters()
        .iter()
        .filter(|declaration| !dynamic_parameters.contains(&declaration.id))
        .map(|declaration| {
            let id = old_to_new[declaration.id.get() as usize]
                .ok_or_else(|| invalid_rule(format!("unknown dimension {:?}", declaration.id)))?;
            Ok(DimensionParameterDeclaration {
                id,
                origin: declaration.origin,
                lifetime: declaration.lifetime,
                lower_bound: crate::rewrite_dimension_references(
                    &declaration.lower_bound,
                    &old_to_new,
                )
                .map_err(TypeResolutionError::semantic)?,
                upper_bound: declaration
                    .upper_bound
                    .as_ref()
                    .map(|bound| crate::rewrite_dimension_references(bound, &old_to_new))
                    .transpose()
                    .map_err(TypeResolutionError::semantic)?,
            })
        })
        .collect::<Result<Vec<_>, TypeResolutionError>>()?
        .into_boxed_slice();
    let body = resolved_schema_body(
        resolved.kind(),
        template,
        resolved.dimension_parameters(),
        &old_to_new,
    )?;
    SchemaDraft {
        dimension_parameters,
        body,
    }
    .finalize()
    .map_err(TypeResolutionError::semantic)
}

fn collect_dynamic_extent_parameters(
    kind: &KindExpr,
    template: &SchemaBody,
    declarations: &[DimensionParameterDeclaration],
    parameters: &mut BTreeSet<crate::DimensionParameterId>,
) -> Result<(), TypeResolutionError> {
    match (kind, template) {
        (
            KindExpr::Matrix { element, .. },
            SchemaBody::Matrix {
                element: template, ..
            },
        )
        | (KindExpr::Option(element), SchemaBody::Option(template)) => {
            collect_dynamic_extent_parameters(element, template, declarations, parameters)?;
        }
        (KindExpr::Tuple(elements), SchemaBody::Tuple(templates)) => {
            if elements.len() != templates.len() {
                return Err(invalid_rule(
                    "tuple output does not match its schema template",
                ));
            }
            for (element, template) in elements.iter().zip(templates) {
                collect_dynamic_extent_parameters(element, template, declarations, parameters)?;
            }
        }
        (KindExpr::Record(fields), SchemaBody::Record(templates)) => {
            collect_dynamic_field_parameters(fields, templates, declarations, parameters)?;
        }
        (
            KindExpr::Table { columns, rows },
            SchemaBody::Table {
                columns: templates,
                rows: extent,
            },
        ) => {
            collect_dynamic_field_parameters(columns, templates, declarations, parameters)?;
            collect_dynamic_extent_parameter(rows, extent, declarations, parameters)?;
        }
        (
            KindExpr::Set {
                element,
                cardinality,
            },
            SchemaBody::Set {
                element: template,
                cardinality: extent,
            },
        ) => {
            collect_dynamic_extent_parameters(element, template, declarations, parameters)?;
            collect_dynamic_extent_parameter(cardinality, extent, declarations, parameters)?;
        }
        (
            KindExpr::Map {
                key,
                value,
                cardinality,
            },
            SchemaBody::Map {
                key: key_template,
                value: value_template,
                cardinality: extent,
            },
        ) => {
            collect_dynamic_extent_parameters(key, key_template, declarations, parameters)?;
            collect_dynamic_extent_parameters(value, value_template, declarations, parameters)?;
            collect_dynamic_extent_parameter(cardinality, extent, declarations, parameters)?;
        }
        _ => {}
    }
    Ok(())
}

fn collect_dynamic_field_parameters(
    fields: &[KindField],
    templates: &[SchemaField],
    declarations: &[DimensionParameterDeclaration],
    parameters: &mut BTreeSet<crate::DimensionParameterId>,
) -> Result<(), TypeResolutionError> {
    if fields.len() != templates.len() {
        return Err(invalid_rule(
            "record output does not match its schema template",
        ));
    }
    for (field, template) in fields.iter().zip(templates) {
        if field.name != template.name {
            return Err(invalid_rule(
                "record field does not match its schema template",
            ));
        }
        collect_dynamic_extent_parameters(&field.kind, &template.schema, declarations, parameters)?;
    }
    Ok(())
}

fn collect_dynamic_extent_parameter(
    dimension: &DimensionExpr,
    extent: &CardinalitySpec,
    declarations: &[DimensionParameterDeclaration],
    parameters: &mut BTreeSet<crate::DimensionParameterId>,
) -> Result<(), TypeResolutionError> {
    if collection_extent_is_dynamic(dimension, extent, declarations) {
        let DimensionExpr::Parameter(parameter) = dimension else {
            return Err(invalid_rule(format!(
                "dynamic collection extent requires one dimension parameter, received {dimension:?}"
            )));
        };
        parameters.insert(*parameter);
    }
    Ok(())
}

fn collection_extent_is_dynamic(
    dimension: &DimensionExpr,
    template: &CardinalitySpec,
    declarations: &[DimensionParameterDeclaration],
) -> bool {
    if matches!(template, CardinalitySpec::Dynamic { .. }) {
        return true;
    }
    let DimensionExpr::Parameter(parameter) = dimension else {
        return false;
    };
    declarations
        .get(parameter.get() as usize)
        .is_some_and(|declaration| declaration.lifetime == crate::DimensionLifetime::Turn)
}

pub(super) fn schema_body_from_resolved(
    kind: &KindExpr,
    declarations: &[DimensionParameterDeclaration],
) -> Result<SchemaBody, TypeResolutionError> {
    Ok(match kind {
        KindExpr::IntegerInterval(interval) => SchemaBody::IntegerInterval(*interval),
        KindExpr::Wildcard => SchemaBody::Dynamic,
        KindExpr::Named(id) => BuiltinScalarKind::from_kind_id(*id)
            .map(BuiltinScalarKind::schema_body)
            .ok_or_else(|| invalid_rule(format!("named kind {id:?} has no canonical schema")))?,
        KindExpr::Id => SchemaBody::Id,
        KindExpr::Index => SchemaBody::Index,
        KindExpr::Atom(key) => SchemaBody::Atom(*key),
        KindExpr::Matrix {
            element,
            dimensions,
        } => SchemaBody::Matrix {
            element: Box::new(schema_body_from_resolved(element, declarations)?),
            dimensions: dimensions.clone(),
        },
        KindExpr::Option(payload) => {
            SchemaBody::Option(Box::new(schema_body_from_resolved(payload, declarations)?))
        }
        KindExpr::Tuple(elements) => SchemaBody::Tuple(
            elements
                .iter()
                .map(|element| schema_body_from_resolved(element, declarations))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        KindExpr::Record(fields) => SchemaBody::Record(schema_fields(fields, declarations)?),
        KindExpr::Table { columns, rows } => SchemaBody::Table {
            columns: schema_fields(columns, declarations)?,
            rows: CardinalitySpec::Exact(rows.clone()),
        },
        KindExpr::Set {
            element,
            cardinality,
        } => SchemaBody::Set {
            element: Box::new(schema_body_from_resolved(element, declarations)?),
            cardinality: CardinalitySpec::Exact(cardinality.clone()),
        },
        KindExpr::Map {
            key,
            value,
            cardinality,
        } => SchemaBody::Map {
            key: Box::new(schema_body_from_resolved(key, declarations)?),
            value: Box::new(schema_body_from_resolved(value, declarations)?),
            cardinality: CardinalitySpec::Exact(cardinality.clone()),
        },
        KindExpr::TypeOf(_) => SchemaBody::ReifiedType,
        KindExpr::Enum(_) => {
            return Err(invalid_rule(
                "nominal enum output requires FromInput or Declared schema authority",
            ));
        }
        KindExpr::Never | KindExpr::Hole | KindExpr::Parameter(_) | KindExpr::Reference(_) => {
            return Err(invalid_rule(format!(
                "closed output kind cannot be materialized: {kind:?}"
            )));
        }
    })
}

fn schema_fields(
    fields: &[KindField],
    declarations: &[DimensionParameterDeclaration],
) -> Result<Box<[SchemaField]>, TypeResolutionError> {
    fields
        .iter()
        .map(|field| {
            Ok(SchemaField {
                name: field.name.clone(),
                schema: schema_body_from_resolved(&field.kind, declarations)?,
            })
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Vec::into_boxed_slice)
}

fn resolved_schema_body(
    kind: &KindExpr,
    template: &SchemaBody,
    declarations: &[DimensionParameterDeclaration],
    old_to_new: &[Option<crate::DimensionParameterId>],
) -> Result<SchemaBody, TypeResolutionError> {
    match (kind, template) {
        (KindExpr::Named(id), _) => BuiltinScalarKind::from_kind_id(*id)
            .map(BuiltinScalarKind::schema_body)
            .ok_or_else(|| invalid_rule(format!("named kind {id:?} has no canonical schema"))),
        (KindExpr::Id, _) => Ok(SchemaBody::Id),
        (KindExpr::Index, _) => Ok(SchemaBody::Index),
        (KindExpr::IntegerInterval(expected), SchemaBody::IntegerInterval(actual))
            if expected == actual =>
        {
            Ok(template.clone())
        }
        (KindExpr::Atom(expected), SchemaBody::Atom(actual)) if expected == actual => {
            Ok(template.clone())
        }
        (KindExpr::Enum(expected), SchemaBody::Enum { key, .. }) if expected == key => {
            Ok(template.clone())
        }
        (
            KindExpr::Matrix {
                element,
                dimensions,
            },
            SchemaBody::Matrix {
                element: template_element,
                ..
            },
        ) => Ok(SchemaBody::Matrix {
            element: Box::new(resolved_schema_body(
                element,
                template_element,
                declarations,
                old_to_new,
            )?),
            dimensions: dimensions
                .iter()
                .map(|dimension| crate::rewrite_dimension_references(dimension, old_to_new))
                .collect::<Result<Vec<_>, _>>()
                .map_err(TypeResolutionError::semantic)?
                .into_boxed_slice(),
        }),
        (KindExpr::Option(payload), SchemaBody::Option(template_payload)) => {
            Ok(SchemaBody::Option(Box::new(resolved_schema_body(
                payload,
                template_payload,
                declarations,
                old_to_new,
            )?)))
        }
        (KindExpr::Tuple(elements), SchemaBody::Tuple(templates))
            if elements.len() == templates.len() =>
        {
            Ok(SchemaBody::Tuple(
                elements
                    .iter()
                    .zip(templates)
                    .map(|(element, template)| {
                        resolved_schema_body(element, template, declarations, old_to_new)
                    })
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            ))
        }
        (KindExpr::Record(fields), SchemaBody::Record(templates))
            if fields.len() == templates.len() =>
        {
            Ok(SchemaBody::Record(resolved_template_fields(
                fields,
                templates,
                declarations,
                old_to_new,
            )?))
        }
        (
            KindExpr::Table { columns, rows },
            SchemaBody::Table {
                columns: templates,
                rows: extent,
            },
        ) if columns.len() == templates.len() => Ok(SchemaBody::Table {
            columns: resolved_template_fields(columns, templates, declarations, old_to_new)?,
            rows: resolved_extent(rows, extent, declarations, old_to_new)?,
        }),
        (
            KindExpr::Set {
                element,
                cardinality,
            },
            SchemaBody::Set {
                element: template_element,
                cardinality: extent,
            },
        ) => Ok(SchemaBody::Set {
            element: Box::new(resolved_schema_body(
                element,
                template_element,
                declarations,
                old_to_new,
            )?),
            cardinality: resolved_extent(cardinality, extent, declarations, old_to_new)?,
        }),
        (
            KindExpr::Map {
                key,
                value,
                cardinality,
            },
            SchemaBody::Map {
                key: template_key,
                value: template_value,
                cardinality: extent,
            },
        ) => Ok(SchemaBody::Map {
            key: Box::new(resolved_schema_body(
                key,
                template_key,
                declarations,
                old_to_new,
            )?),
            value: Box::new(resolved_schema_body(
                value,
                template_value,
                declarations,
                old_to_new,
            )?),
            cardinality: resolved_extent(cardinality, extent, declarations, old_to_new)?,
        }),
        (KindExpr::TypeOf(_), SchemaBody::ReifiedType) => Ok(SchemaBody::ReifiedType),
        (KindExpr::Wildcard, SchemaBody::Dynamic) => Ok(SchemaBody::Dynamic),
        _ => Err(invalid_rule(format!(
            "resolved kind {kind:?} does not match schema template {template:?}"
        ))),
    }
}

fn resolved_template_fields(
    fields: &[KindField],
    templates: &[SchemaField],
    declarations: &[DimensionParameterDeclaration],
    old_to_new: &[Option<crate::DimensionParameterId>],
) -> Result<Box<[SchemaField]>, TypeResolutionError> {
    fields
        .iter()
        .zip(templates)
        .map(|(field, template)| {
            if field.name != template.name {
                return Err(invalid_rule(format!(
                    "field {:?} does not match template field {:?}",
                    field.name, template.name
                )));
            }
            Ok(SchemaField {
                name: field.name.clone(),
                schema: resolved_schema_body(
                    &field.kind,
                    &template.schema,
                    declarations,
                    old_to_new,
                )?,
            })
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Vec::into_boxed_slice)
}

fn resolved_extent(
    dimension: &DimensionExpr,
    template: &CardinalitySpec,
    declarations: &[DimensionParameterDeclaration],
    old_to_new: &[Option<crate::DimensionParameterId>],
) -> Result<CardinalitySpec, TypeResolutionError> {
    if !collection_extent_is_dynamic(dimension, template, declarations) {
        return Ok(CardinalitySpec::Exact(
            crate::rewrite_dimension_references(dimension, old_to_new)
                .map_err(TypeResolutionError::semantic)?,
        ));
    }
    let DimensionExpr::Parameter(parameter) = dimension else {
        return Err(invalid_rule(format!(
            "dynamic collection extent requires one dimension parameter, received {dimension:?}"
        )));
    };
    let declaration = declarations
        .get(parameter.get() as usize)
        .ok_or_else(|| invalid_rule(format!("unknown dimension {parameter:?}")))?;
    Ok(CardinalitySpec::Dynamic {
        upper_bound: declaration
            .upper_bound
            .as_ref()
            .map(|bound| crate::rewrite_dimension_references(bound, old_to_new))
            .transpose()
            .map_err(TypeResolutionError::semantic)?,
    })
}

/// Instantiates a schema shape from the operation's concrete logical output
/// extents. Compiler and target planners share this witness solver so compound
/// dimensions retain one semantic authority.
#[doc(hidden)]
pub fn shape_for_resolved_extents(
    schema: &Schema,
    current_extents: &[u64],
) -> Result<ShapeInstance, TypeResolutionError> {
    let mut values = shape_for_declared_lower_bounds(schema)?.into_parameter_values();
    let declared = match schema.body() {
        SchemaBody::Matrix { dimensions, .. } => dimensions.as_ref(),
        SchemaBody::Table {
            rows: CardinalitySpec::Exact(rows),
            ..
        }
        | SchemaBody::Set {
            cardinality: CardinalitySpec::Exact(rows),
            ..
        }
        | SchemaBody::Map {
            cardinality: CardinalitySpec::Exact(rows),
            ..
        } => core::slice::from_ref(rows),
        _ => &[],
    };
    if declared.len() != current_extents.len() {
        return Err(invalid_rule(format!(
            "output declares {} current extents but {} were supplied",
            declared.len(),
            current_extents.len()
        )));
    }
    let witnesses = declared.iter().zip(current_extents.iter().copied());
    assign_dimension_witnesses(witnesses, &mut values)?;
    let shape = schema
        .instantiate_shape(values)
        .map_err(TypeResolutionError::semantic)?;
    for (dimension, extent) in declared.iter().zip(current_extents.iter().copied()) {
        dimension_witness_mismatch(dimension, extent, shape.parameter_values())?;
    }
    Ok(shape)
}

/// Resolves embedded component schemas using the same dimension witnesses as
/// top-level outputs. Component bodies on the right are already closed against
/// their own schema arenas; parameter indices never cross those arenas.
#[doc(hidden)]
pub fn shape_for_schema_components(
    schema: &Schema,
    components: &[(&SchemaBody, SchemaBody)],
    cardinality: Option<(&CardinalitySpec, usize)>,
) -> Result<ShapeInstance, TypeResolutionError> {
    let mut witnesses = Vec::new();
    for (expected, actual) in components {
        // A Dynamic component retains the child's independent schema and shape.
        if !matches!(expected, SchemaBody::Dynamic) {
            collect_schema_extent_witnesses(expected, actual, &mut witnesses)?;
        }
    }
    if let Some((CardinalitySpec::Exact(dimension), count)) = cardinality {
        witnesses.push((dimension, count as u64));
    }
    let mut values = shape_for_declared_lower_bounds(schema)?.into_parameter_values();
    assign_dimension_witnesses(witnesses.iter().copied(), &mut values)?;
    if let Some((extent, count)) = cardinality {
        assign_extent_witness(extent, count as u64, &mut values)?;
    }
    let shape = schema
        .instantiate_shape(values)
        .map_err(TypeResolutionError::semantic)?;
    // One parameter may constrain several children. Check every witness again
    // after assignment, so later children cannot silently replace earlier ones.
    for (dimension, extent) in witnesses {
        dimension_witness_mismatch(dimension, extent, shape.parameter_values())?;
    }
    for (expected, actual) in components {
        if matches!(expected, SchemaBody::Dynamic) {
            continue;
        }
        let expected = crate::cell_binding::close_schema_body(expected, &shape)
            .map_err(|_| invalid_rule("invalid component shape"))?;
        if expected != *actual && !accepts_unbounded_set_component(&expected, actual) {
            return Err(invalid_rule(
                "component schema does not match its declared output",
            ));
        }
    }
    Ok(shape)
}

// An unbounded Set field retains the canonical elements of a compatible
// child. The child's particular cardinality or upper bound is not a field
// constraint, and it cannot stand in for an extent elsewhere in the tuple.
pub(crate) fn accepts_unbounded_set_component(expected: &SchemaBody, actual: &SchemaBody) -> bool {
    matches!((expected, actual), (
        SchemaBody::Set {
            element: expected,
            cardinality: CardinalitySpec::Dynamic { upper_bound: None },
        },
        SchemaBody::Set { element: actual, .. },
    ) if expected == actual)
}

fn collect_schema_extent_witnesses<'a>(
    expected: &'a SchemaBody,
    actual: &SchemaBody,
    witnesses: &mut Vec<(&'a DimensionExpr, u64)>,
) -> Result<(), TypeResolutionError> {
    let extent = |expected: &'a CardinalitySpec,
                  actual: &CardinalitySpec,
                  witnesses: &mut Vec<(&'a DimensionExpr, u64)>| {
        match (expected, actual) {
            (CardinalitySpec::Exact(expected), CardinalitySpec::Exact(actual))
            | (
                CardinalitySpec::Dynamic {
                    upper_bound: Some(expected),
                },
                CardinalitySpec::Dynamic {
                    upper_bound: Some(actual),
                },
            ) => {
                witnesses.push((
                    expected,
                    crate::evaluate_dimension(actual, &[])
                        .map_err(TypeResolutionError::semantic)?,
                ));
                Ok(())
            }
            (
                CardinalitySpec::Dynamic { upper_bound: None },
                CardinalitySpec::Dynamic { upper_bound: None },
            ) => Ok(()),
            _ => Err(invalid_rule(
                "component cardinality differs from its declaration",
            )),
        }
    };
    match (expected, actual) {
        (SchemaBody::Option(expected), SchemaBody::Option(actual)) => {
            collect_schema_extent_witnesses(expected, actual, witnesses)?
        }
        (SchemaBody::Tuple(expected), SchemaBody::Tuple(actual))
            if expected.len() == actual.len() =>
        {
            for (expected, actual) in expected.iter().zip(actual) {
                collect_schema_extent_witnesses(expected, actual, witnesses)?;
            }
        }
        (SchemaBody::Record(expected), SchemaBody::Record(actual))
            if expected.len() == actual.len() =>
        {
            for (expected, actual) in expected.iter().zip(actual) {
                collect_schema_extent_witnesses(&expected.schema, &actual.schema, witnesses)?;
            }
        }
        (
            SchemaBody::Matrix {
                element: expected,
                dimensions,
            },
            SchemaBody::Matrix {
                element: actual,
                dimensions: actual_dimensions,
            },
        ) if dimensions.len() == actual_dimensions.len() => {
            for (expected, actual) in dimensions.iter().zip(actual_dimensions) {
                witnesses.push((
                    expected,
                    crate::evaluate_dimension(actual, &[])
                        .map_err(TypeResolutionError::semantic)?,
                ));
            }
            collect_schema_extent_witnesses(expected, actual, witnesses)?;
        }
        (
            SchemaBody::Set {
                element: expected,
                cardinality,
            },
            SchemaBody::Set {
                element: actual,
                cardinality: actual_cardinality,
            },
        ) => {
            if !matches!(cardinality, CardinalitySpec::Dynamic { upper_bound: None }) {
                extent(cardinality, actual_cardinality, witnesses)?;
            }
            collect_schema_extent_witnesses(expected, actual, witnesses)?;
        }
        (
            SchemaBody::Map {
                key,
                value,
                cardinality,
            },
            SchemaBody::Map {
                key: actual_key,
                value: actual_value,
                cardinality: actual_cardinality,
            },
        ) => {
            extent(cardinality, actual_cardinality, witnesses)?;
            collect_schema_extent_witnesses(key, actual_key, witnesses)?;
            collect_schema_extent_witnesses(value, actual_value, witnesses)?;
        }
        (
            SchemaBody::Table { columns, rows },
            SchemaBody::Table {
                columns: actual_columns,
                rows: actual_rows,
            },
        ) if columns.len() == actual_columns.len() => {
            extent(rows, actual_rows, witnesses)?;
            for (expected, actual) in columns.iter().zip(actual_columns) {
                collect_schema_extent_witnesses(&expected.schema, &actual.schema, witnesses)?;
            }
        }
        (
            SchemaBody::Enum { variants, .. },
            SchemaBody::Enum {
                variants: actual_variants,
                ..
            },
        ) if variants.len() == actual_variants.len() => {
            for (expected, actual) in variants.iter().zip(actual_variants.iter()) {
                match (&expected.payload, &actual.payload) {
                    (Some(expected), Some(actual)) => {
                        collect_schema_extent_witnesses(expected, actual, witnesses)?
                    }
                    (None, None) => {}
                    _ => {
                        return Err(invalid_rule(
                            "component enum payload differs from its declaration",
                        ));
                    }
                }
            }
        }
        _ if expected == actual => {}
        _ => {
            return Err(invalid_rule(
                "component schema differs from its declaration",
            ));
        }
    }
    Ok(())
}

/// Instantiates a schema using the declared lower bound of every dimension.
/// Targets use this as the initial shape of snapshot-backed aggregates whose
/// current cardinality is carried by each published value.
#[doc(hidden)]
pub fn shape_for_declared_lower_bounds(
    schema: &Schema,
) -> Result<ShapeInstance, TypeResolutionError> {
    let mut values = vec![0; schema.dimension_parameters().len()];
    for (index, parameter) in schema.dimension_parameters().iter().enumerate() {
        values[index] = crate::evaluate_dimension(parameter.lower_bound(), &values[..index])
            .map_err(TypeResolutionError::semantic)?;
    }
    schema
        .instantiate_shape(values.into_boxed_slice())
        .map_err(TypeResolutionError::semantic)
}

/// Instantiates the canonical shape witness for a newly materialized value.
/// Dynamic aggregate cardinalities are derived from the draft itself so a
/// durable artifact does not need compilation-instance shape sidecars.
pub fn shape_for_value_data(
    schema: &Schema,
    data: &crate::snapshot::ValueDataDraft,
    current_extents: &[u64],
    seed: Option<&ShapeInstance>,
) -> Result<ShapeInstance, TypeResolutionError> {
    if matches!(schema.body(), SchemaBody::Matrix { .. }) {
        return shape_for_resolved_extents(schema, current_extents);
    }
    let mut values = match seed {
        Some(seed) => schema
            .instantiate_shape(seed.parameter_values().to_vec().into_boxed_slice())
            .map_err(TypeResolutionError::semantic)?
            .parameter_values()
            .to_vec(),
        None => shape_for_declared_lower_bounds(schema)?
            .parameter_values()
            .to_vec(),
    };
    let shape = assign_data_extent_witness(schema.body(), data, &mut values)
        .and_then(|()| {
            schema
                .instantiate_shape(values.into_boxed_slice())
                .map_err(TypeResolutionError::semantic)
        });
    match shape {
        Err(error) if seed.is_none() => unseeded_set_capacity(schema, data).ok_or(error),
        result => result,
    }
}

/// A chained set operation can bound its output by the capacities of earlier
/// sets. Assigning the entire size to one term of that expression can exceed
/// that term's bound. Reconstruct capacities in declaration order, respecting
/// their dependencies. Only turn dimensions of a closed-key set are
/// eligible here, so a key shape or a supplied witness cannot change.
fn unseeded_set_capacity(
    schema: &Schema,
    data: &crate::snapshot::ValueDataDraft,
) -> Option<ShapeInstance> {
    let (
        SchemaBody::Set {
            element,
            cardinality: CardinalitySpec::Dynamic { upper_bound: Some(bound) },
        },
        crate::snapshot::ValueDataDraft::Set(elements),
    ) = (schema.body(), data) else {
        return None;
    };
    if !(SchemaDraft {
        dimension_parameters: Box::new([]),
        body: element.as_ref().clone(),
    }).finalize().is_ok() {
        return None;
    }
    let cardinality = u64::try_from(elements.len()).ok()?;
    let mut values = Vec::with_capacity(schema.dimension_parameters().len());
    for parameter in schema.dimension_parameters() {
        if parameter.lifetime() != crate::DimensionLifetime::Turn {
            return None;
        }
        let lower = crate::evaluate_dimension(parameter.lower_bound(), &values).ok()?;
        let upper = parameter.upper_bound()
            .map(|bound| crate::evaluate_dimension(bound, &values))
            .transpose().ok()?.unwrap_or(u64::MAX);
        values.push(cardinality.max(lower).min(upper));
    }
    let capacity = crate::evaluate_dimension(bound, &values).ok()?;
    if capacity < cardinality {
        return None;
    }
    schema.instantiate_shape(values.into_boxed_slice()).ok()
}

/// Refreshes data-dependent extents of actual declared components while keeping
/// the current schema's independently witnessed Matrix axes. This is only a
/// prospective shape; canonical finalization still validates every component.
#[doc(hidden)]
pub fn shape_for_value_components<'a>(
    schema: &Schema,
    components: impl IntoIterator<Item = (&'a SchemaBody, &'a crate::snapshot::ValueDataDraft)>,
    seed: &ShapeInstance,
) -> Result<ShapeInstance, TypeResolutionError> {
    let mut values = schema
        .instantiate_shape(seed.parameter_values().to_vec().into_boxed_slice())
        .map_err(TypeResolutionError::semantic)?
        .parameter_values()
        .to_vec();
    // Record only axes of actual present Matrix data during the SAME pass.
    // Always evaluate against the immutable seed, including when an earlier
    // component has already assigned a shared cardinality parameter.
    let mut axes = ConversionAxisWitnesses::new(seed.parameter_values());
    for (body, data) in components {
        assign_data_extent_witness_impl(body, data, &mut values, true, Some(&mut axes))?;
    }
    let shape = schema
        .instantiate_shape(values.into_boxed_slice())
        .map_err(TypeResolutionError::semantic)?;
    axes.validate(shape.parameter_values())?;
    Ok(shape)
}

fn assign_data_extent_witness(
    schema: &SchemaBody,
    data: &crate::snapshot::ValueDataDraft,
    values: &mut [u64],
) -> Result<(), TypeResolutionError> {
    assign_data_extent_witness_impl(schema, data, values, false, None)
}

fn assign_data_extent_witness_impl<'a>(
    schema: &'a SchemaBody,
    data: &crate::snapshot::ValueDataDraft,
    values: &mut [u64],
    traverse_matrix: bool,
    mut axes: Option<&mut ConversionAxisWitnesses<'a, '_>>,
) -> Result<(), TypeResolutionError> {
    use crate::snapshot::ValueDataDraft;
    match (schema, data) {
        (
            SchemaBody::Matrix {
                element,
                dimensions,
            },
            ValueDataDraft::Matrix(elements),
        ) if traverse_matrix => {
            if let Some(axes) = axes.as_deref_mut() {
                axes.record(dimensions)?;
            }
            // Matrix axes never come from flat payload length. Only inspect
            // the actual nested elements for data-dependent cardinalities.
            for data in elements {
                assign_data_extent_witness_impl(
                    element,
                    data,
                    values,
                    traverse_matrix,
                    axes.as_deref_mut(),
                )?;
            }
        }
        (
            SchemaBody::Set {
                element,
                cardinality,
            },
            ValueDataDraft::Set(elements),
        ) => {
            assign_extent_witness(cardinality, elements.len() as u64, values)?;
            for element_data in elements {
                assign_data_extent_witness_impl(
                    element,
                    element_data,
                    values,
                    traverse_matrix,
                    axes.as_deref_mut(),
                )?;
            }
        }
        (
            SchemaBody::Map {
                key,
                value,
                cardinality,
            },
            ValueDataDraft::Map(entries),
        ) => {
            assign_extent_witness(cardinality, entries.len() as u64, values)?;
            for entry in entries {
                if let [key_data, value_data] = entry.items.as_ref() {
                    assign_data_extent_witness_impl(
                        key,
                        key_data,
                        values,
                        traverse_matrix,
                        axes.as_deref_mut(),
                    )?;
                    assign_data_extent_witness_impl(
                        value,
                        value_data,
                        values,
                        traverse_matrix,
                        axes.as_deref_mut(),
                    )?;
                }
            }
        }
        (
            SchemaBody::Table {
                columns,
                rows: row_extent,
            },
            ValueDataDraft::Table(column_data),
        ) => {
            let row_count = column_data
                .first()
                .map(|column| column.values.len() as u64)
                .unwrap_or(0);
            assign_extent_witness(row_extent, row_count, values)?;
            for (column, data) in columns.iter().zip(column_data) {
                for value in &data.values {
                    assign_data_extent_witness_impl(
                        &column.schema,
                        value,
                        values,
                        traverse_matrix,
                        axes.as_deref_mut(),
                    )?;
                }
            }
        }
        (SchemaBody::Option(element), ValueDataDraft::Option(option)) => {
            if let Some(data) = option.value.as_deref() {
                assign_data_extent_witness_impl(
                    element,
                    data,
                    values,
                    traverse_matrix,
                    axes.as_deref_mut(),
                )?;
            }
        }
        (SchemaBody::Enum { variants, .. }, ValueDataDraft::Enum(data)) if traverse_matrix => {
            let variant = variants
                .get(data.ordinal as usize)
                .ok_or_else(|| invalid_rule("conversion enum ordinal is invalid"))?;
            match (&variant.payload, data.payload.as_deref()) {
                (Some(body), Some(data)) => assign_data_extent_witness_impl(
                    body,
                    data,
                    values,
                    traverse_matrix,
                    axes.as_deref_mut(),
                )?,
                (None, None) => {}
                _ => {
                    return Err(invalid_rule(
                        "conversion enum payload differs from its declaration",
                    ));
                }
            }
        }
        (SchemaBody::Tuple(elements), ValueDataDraft::Tuple(data)) => {
            for (element, data) in elements.iter().zip(data) {
                assign_data_extent_witness_impl(
                    element,
                    data,
                    values,
                    traverse_matrix,
                    axes.as_deref_mut(),
                )?;
            }
        }
        (SchemaBody::Record(fields), ValueDataDraft::Record(data)) => {
            for (field, data) in fields.iter().zip(data) {
                assign_data_extent_witness_impl(
                    &field.schema,
                    &data.value,
                    values,
                    traverse_matrix,
                    axes.as_deref_mut(),
                )?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn assign_extent_witness(
    extent: &CardinalitySpec,
    cardinality: u64,
    values: &mut [u64],
) -> Result<(), TypeResolutionError> {
    match extent {
        CardinalitySpec::Exact(expression) => {
            assign_dimension_witness(expression, cardinality, values)
        }
        CardinalitySpec::Dynamic {
            upper_bound: Some(upper),
        } if crate::evaluate_dimension(upper, values).map_err(TypeResolutionError::semantic)?
            < cardinality =>
        {
            assign_dimension_witness(upper, cardinality, values)
        }
        CardinalitySpec::Dynamic { .. } => Ok(()),
    }
}

/// Solve uniquely determined dimensions first. Compound witnesses can become
/// uniquely solvable as other axes or components establish their parameters.
/// Ambiguous min/max witnesses do not freeze an arbitrary candidate value.
fn assign_dimension_witnesses<'a>(
    witnesses: impl Clone + Iterator<Item = (&'a DimensionExpr, u64)>,
    values: &mut [u64],
) -> Result<(), TypeResolutionError> {
    // This is a storage cutoff, not a dimension limit. Larger tapes retain
    // the same general solver and independently allocated Boolean scratch.
    let mut inline_fixed = [false; 16];
    let mut heap_fixed;
    let fixed: &mut [bool] = if values.len() <= inline_fixed.len() {
        &mut inline_fixed[..values.len()]
    } else {
        heap_fixed = vec![false; values.len()];
        &mut heap_fixed
    };
    loop {
        let mut progress = false;
        for (expression, target) in witnesses.clone() {
            let mut parameter = None;
            if !unique_unfixed_dimension_parameter(expression, fixed, &mut parameter) {
                continue;
            }
            let Some(parameter) = parameter else { continue };
            if dimension_is_injective(expression, parameter, values)? {
                assign_unique_dimension_witness(expression, target, parameter, values)?;
                *fixed
                    .get_mut(parameter.get() as usize)
                    .ok_or_else(|| invalid_rule(format!("unknown dimension {parameter:?}")))? =
                    true;
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    for (expression, target) in witnesses {
        assign_dimension_witness_preserving(expression, target, values, fixed)?;
    }
    Ok(())
}

// The unique-witness pass needs only zero/one/many distinct unresolved
// parameters. Visiting the existing expression avoids a temporary reference
// Vec and BTreeSet without changing candidate order or constraint semantics.
fn unique_unfixed_dimension_parameter(
    expression: &DimensionExpr,
    fixed: &[bool],
    selected: &mut Option<DimensionParameterId>,
) -> bool {
    match expression {
        DimensionExpr::Parameter(parameter)
            if !fixed
                .get(parameter.get() as usize)
                .copied()
                .unwrap_or(false) =>
        {
            if selected.is_some_and(|previous| previous != *parameter) {
                return false;
            }
            *selected = Some(*parameter);
            true
        }
        DimensionExpr::Add(children)
        | DimensionExpr::Multiply(children)
        | DimensionExpr::Min(children)
        | DimensionExpr::Max(children) => children
            .iter()
            .all(|child| unique_unfixed_dimension_parameter(child, fixed, selected)),
        _ => true,
    }
}

fn dimension_contains_parameter(
    expression: &DimensionExpr,
    parameter: DimensionParameterId,
) -> bool {
    match expression {
        DimensionExpr::Parameter(actual) => *actual == parameter,
        DimensionExpr::Add(children)
        | DimensionExpr::Multiply(children)
        | DimensionExpr::Min(children)
        | DimensionExpr::Max(children) => children
            .iter()
            .any(|child| dimension_contains_parameter(child, parameter)),
        _ => false,
    }
}

/// All dimension operators are monotone over natural numbers. A sum with an
/// injective operand is injective; a product of positive constant factors and
/// injective factors is injective. Clamping with min/max is not a uniqueness
/// proof and remains part of the ordinary candidate-and-verification path.
fn dimension_is_injective(
    expression: &DimensionExpr,
    parameter: DimensionParameterId,
    values: &[u64],
) -> Result<bool, TypeResolutionError> {
    match expression {
        DimensionExpr::Parameter(actual) => Ok(*actual == parameter),
        DimensionExpr::Add(operands) => operands.iter().try_fold(false, |injective, operand| {
            Ok(injective || dimension_is_injective(operand, parameter, values)?)
        }),
        DimensionExpr::Multiply(operands) => {
            let mut injective = false;
            for operand in operands {
                if dimension_is_injective(operand, parameter, values)? {
                    injective = true;
                } else {
                    if dimension_contains_parameter(operand, parameter)
                        || crate::evaluate_dimension(operand, values)
                            .map_err(TypeResolutionError::semantic)?
                            == 0
                    {
                        return Ok(false);
                    }
                }
            }
            Ok(injective)
        }
        _ => Ok(false),
    }
}

fn assign_unique_dimension_witness(
    expression: &DimensionExpr,
    target: u64,
    parameter: DimensionParameterId,
    values: &mut [u64],
) -> Result<(), TypeResolutionError> {
    let index = parameter.get() as usize;
    if index >= values.len() {
        return Err(invalid_rule(format!("unknown dimension {parameter:?}")));
    }
    // Identity witnesses need no monotone search. Keep the ordinary index
    // check and final verifier; compound expressions use the same search below.
    if matches!(expression, DimensionExpr::Parameter(actual) if *actual == parameter) {
        values[index] = target;
        return dimension_witness_mismatch(expression, target, values);
    }
    // A strictly increasing natural-valued expression has f(n) >= n. Search
    // the bounded interval using the canonical evaluator; overflow lies above
    // every representable target, and never becomes a fabricated witness.
    let mut lower = 0u64;
    let mut upper = target;
    while lower < upper {
        let candidate = lower + (upper - lower) / 2;
        values[index] = candidate;
        match crate::evaluate_dimension(expression, values) {
            Ok(actual) if actual < target => lower = candidate + 1,
            Ok(_) | Err(SemanticModelError::DimensionOverflowV1) => upper = candidate,
            Err(error) => return Err(TypeResolutionError::semantic(error)),
        }
    }
    values[index] = lower;
    dimension_witness_mismatch(expression, target, values)
}

fn assign_dimension_witness(
    expression: &DimensionExpr,
    target: u64,
    values: &mut [u64],
) -> Result<(), TypeResolutionError> {
    assign_dimension_witness_preserving(expression, target, values, &[])
}

fn assign_dimension_witness_preserving(
    expression: &DimensionExpr,
    target: u64,
    values: &mut [u64],
    fixed: &[bool],
) -> Result<(), TypeResolutionError> {
    if crate::evaluate_dimension(expression, values).is_ok_and(|actual| actual == target) {
        return Ok(());
    }
    match expression {
        DimensionExpr::Constant(expected) if *expected == target => Ok(()),
        DimensionExpr::Parameter(parameter) => {
            if fixed
                .get(parameter.get() as usize)
                .copied()
                .unwrap_or(false)
            {
                return dimension_witness_mismatch(expression, target, values);
            }
            let value = values
                .get_mut(parameter.get() as usize)
                .ok_or_else(|| invalid_rule(format!("unknown dimension {parameter:?}")))?;
            *value = target;
            Ok(())
        }
        DimensionExpr::Add(operands) => {
            let Some((selected_index, selected)) = operands
                .iter()
                .enumerate()
                .find(|(_, operand)| dimension_has_unfixed_parameter(operand, fixed))
            else {
                return dimension_witness_mismatch(expression, target, values);
            };
            let rest = operands
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != selected_index)
                .try_fold(0_u64, |sum, (_, operand)| {
                    crate::evaluate_dimension(operand, values)
                        .map_err(TypeResolutionError::semantic)
                        .and_then(|value| {
                            sum.checked_add(value).ok_or_else(|| {
                                TypeResolutionError::semantic(
                                    SemanticModelError::DimensionOverflowV1,
                                )
                            })
                        })
                })?;
            let selected_target = target.checked_sub(rest).ok_or_else(|| {
                TypeResolutionError::semantic(SemanticModelError::DimensionOverflowV1)
            })?;
            assign_dimension_witness_preserving(selected, selected_target, values, fixed)?;
            dimension_witness_mismatch(expression, target, values)
        }
        DimensionExpr::Multiply(operands) => {
            if target == 0
                && crate::evaluate_dimension(expression, values)
                    .map_err(TypeResolutionError::semantic)?
                    == 0
            {
                return Ok(());
            }
            let Some(selected_index) = operands
                .iter()
                .position(|operand| dimension_has_unfixed_parameter(operand, fixed))
            else {
                return dimension_witness_mismatch(expression, target, values);
            };
            for index in (selected_index + 1..operands.len())
                .filter(|index| dimension_has_unfixed_parameter(&operands[*index], fixed))
            {
                if crate::evaluate_dimension(&operands[index], values)
                    .map_err(TypeResolutionError::semantic)?
                    == 0
                {
                    assign_dimension_witness_preserving(&operands[index], 1, values, fixed)?;
                }
            }
            let rest = operands
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != selected_index)
                .try_fold(1_u64, |product, (_, operand)| {
                    crate::evaluate_dimension(operand, values)
                        .map_err(TypeResolutionError::semantic)
                        .and_then(|value| {
                            product.checked_mul(value).ok_or_else(|| {
                                TypeResolutionError::semantic(
                                    SemanticModelError::DimensionOverflowV1,
                                )
                            })
                        })
                })?;
            if rest == 0 || target % rest != 0 {
                return dimension_witness_mismatch(expression, target, values);
            }
            assign_dimension_witness_preserving(
                &operands[selected_index],
                target / rest,
                values,
                fixed,
            )?;
            dimension_witness_mismatch(expression, target, values)
        }
        DimensionExpr::Min(operands) => {
            for operand in operands {
                let actual = crate::evaluate_dimension(operand, values)
                    .map_err(TypeResolutionError::semantic)?;
                if actual < target {
                    assign_dimension_witness_preserving(operand, target, values, fixed)?;
                }
            }
            dimension_witness_mismatch(expression, target, values)
        }
        DimensionExpr::Max(operands) => {
            if operands.iter().any(|operand| {
                crate::evaluate_dimension(operand, values).is_ok_and(|actual| actual > target)
            }) {
                return dimension_witness_mismatch(expression, target, values);
            }
            let Some(selected) = operands
                .iter()
                .find(|operand| dimension_has_unfixed_parameter(operand, fixed))
            else {
                return dimension_witness_mismatch(expression, target, values);
            };
            assign_dimension_witness_preserving(selected, target, values, fixed)?;
            dimension_witness_mismatch(expression, target, values)
        }
        _ => dimension_witness_mismatch(expression, target, values),
    }
}

fn dimension_witness_mismatch(
    expression: &DimensionExpr,
    target: u64,
    values: &[u64],
) -> Result<(), TypeResolutionError> {
    let actual =
        crate::evaluate_dimension(expression, values).map_err(TypeResolutionError::semantic)?;
    if actual == target {
        Ok(())
    } else {
        Err(TypeResolutionError::incompatible(
            "resolved output descriptor",
            TypeConstraintFailure::IncompatibleDimensions {
                expected: format!("{actual}"),
                actual: format!("{target}"),
            },
        ))
    }
}

fn dimension_has_unfixed_parameter(expression: &DimensionExpr, fixed: &[bool]) -> bool {
    match expression {
        DimensionExpr::Parameter(parameter) => !fixed
            .get(parameter.get() as usize)
            .copied()
            .unwrap_or(false),
        DimensionExpr::Add(operands)
        | DimensionExpr::Multiply(operands)
        | DimensionExpr::Min(operands)
        | DimensionExpr::Max(operands) => operands
            .iter()
            .any(|operand| dimension_has_unfixed_parameter(operand, fixed)),
        DimensionExpr::Hole | DimensionExpr::Constant(_) => false,
    }
}

fn descriptor_mismatch(expected: &ResolvedType, actual: &ResolvedType) -> TypeResolutionError {
    TypeResolutionError::incompatible(
        "resolved value descriptor",
        TypeConstraintFailure::OutputTypeMismatch {
            expected: expected.semantic_name(),
            actual: actual.semantic_name(),
        },
    )
}

fn invalid_rule(reason: impl Into<String>) -> TypeResolutionError {
    TypeResolutionError::incompatible(
        "resolved output descriptor",
        TypeConstraintFailure::InvalidScheme {
            reason: reason.into(),
        },
    )
}
