//! Shared canonical witness regressions, not a native span shape evaluator.
use super::{
    DimensionExpr, DimensionParameterDeclaration, DimensionParameterId, DimensionParameterOrigin,
    Schema, SchemaBody, SchemaDraft, SemanticModelError, TypeConstraintFailure,
    TypeResolutionError, assign_unique_dimension_witness, dimension_witness_mismatch, invalid_rule,
    shape_for_resolved_extents,
};
use crate::{DimensionLifetime, IntegerWidth};

#[cfg(feature = "no_std")]
use alloc::{boxed::Box, format, vec, vec::Vec};
#[cfg(not(feature = "no_std"))]
use std::{boxed::Box, format, vec, vec::Vec};

// Test-only exact reference for the pre-optimization search. It is never a
// runtime alternative, and deliberately retains the original error verifier.
fn searched_witness(
    expression: &DimensionExpr,
    target: u64,
    parameter: DimensionParameterId,
    values: &mut [u64],
) -> Result<(), TypeResolutionError> {
    let index = parameter.get() as usize;
    if index >= values.len() {
        return Err(invalid_rule(format!("unknown dimension {parameter:?}")));
    }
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

fn assert_reference(
    expression: &DimensionExpr,
    target: u64,
    parameter: DimensionParameterId,
    initial: &[u64],
) {
    let mut expected_values = initial.to_vec();
    let mut actual_values = initial.to_vec();
    let expected = searched_witness(expression, target, parameter, &mut expected_values);
    let actual = assign_unique_dimension_witness(expression, target, parameter, &mut actual_values);
    assert_eq!(actual, expected, "{expression:?}, target={target}");
    assert_eq!(
        actual_values, expected_values,
        "{expression:?}, target={target}"
    );
}

fn parameter(index: u32) -> DimensionExpr {
    DimensionExpr::Parameter(DimensionParameterId::new(index))
}

fn declaration(
    index: u32,
    lower_bound: DimensionExpr,
    upper_bound: Option<DimensionExpr>,
) -> DimensionParameterDeclaration {
    DimensionParameterDeclaration {
        id: DimensionParameterId::new(index),
        origin: DimensionParameterOrigin::Explicit,
        lifetime: DimensionLifetime::Turn,
        lower_bound,
        upper_bound,
    }
}

fn matrix(
    dimensions: Vec<DimensionExpr>,
    declarations: Vec<DimensionParameterDeclaration>,
) -> Schema {
    SchemaDraft {
        dimension_parameters: declarations.into_boxed_slice(),
        body: SchemaBody::Matrix {
            element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W64)),
            dimensions: dimensions.into_boxed_slice(),
        },
    }
    .finalize()
    .unwrap()
}

// Retain the independently supplied type path as the original constructor
// oracle. It still checks the full contract, including evidence and shape.
fn independently_checked_descriptor(
    schema: &Schema,
    shape: crate::ShapeInstance,
) -> Result<super::ResolvedValueDescriptor, TypeResolutionError> {
    let resolved = crate::ResolvedType::from_schema(schema, &shape)?;
    super::ResolvedValueDescriptor::new(resolved, schema.clone(), shape)
}

#[test]
fn schema_authoritative_constructor_matches_full_type_and_nested_shape_validation() {
    let leaf = SchemaBody::Matrix {
        element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W64)),
        dimensions: vec![DimensionExpr::Constant(1), parameter(0)].into_boxed_slice(),
    };
    for lifetime in [DimensionLifetime::Turn, DimensionLifetime::Activation] {
        for body in [
            leaf.clone(),
            SchemaBody::Tuple(vec![SchemaBody::Bool, leaf.clone()].into_boxed_slice()),
            SchemaBody::Record(
                vec![crate::SchemaField {
                    name: "payload".into(),
                    schema: leaf.clone(),
                }]
                .into_boxed_slice(),
            ),
            SchemaBody::Map {
                key: Box::new(SchemaBody::String),
                value: Box::new(leaf.clone()),
                cardinality: crate::CardinalitySpec::Dynamic {
                    upper_bound: Some(DimensionExpr::Constant(12)),
                },
            },
        ] {
            let mut parameter = declaration(
                0,
                DimensionExpr::Constant(0),
                Some(DimensionExpr::Constant(8)),
            );
            parameter.lifetime = lifetime;
            let schema = SchemaDraft {
                dimension_parameters: vec![parameter].into_boxed_slice(),
                body,
            }
            .finalize()
            .unwrap();
            for extent in [0, 1, 3, 8] {
                let shape = schema.instantiate_shape([extent].into()).unwrap();
                let expected = independently_checked_descriptor(&schema, shape.clone()).unwrap();
                let actual =
                    super::ResolvedValueDescriptor::from_schema(schema.clone(), shape).unwrap();
                assert_eq!(actual, expected);
                // ResolvedType equality intentionally ignores predicate
                // evidence. Check its complete immutable representation too.
                assert_eq!(
                    format!("{:?}", actual.resolved_type()),
                    format!("{:?}", expected.resolved_type())
                );
            }
        }
    }
    for body in [
        SchemaBody::Bool,
        SchemaBody::String,
        SchemaBody::UnsignedInteger(IntegerWidth::W32),
        SchemaBody::Tuple(vec![SchemaBody::Bool, SchemaBody::String].into_boxed_slice()),
    ] {
        let schema = SchemaDraft {
            dimension_parameters: Box::new([]),
            body,
        }
        .finalize()
        .unwrap();
        let shape = schema.instantiate_shape(Box::new([])).unwrap();
        assert_eq!(
            super::ResolvedValueDescriptor::from_schema(schema.clone(), shape.clone()),
            independently_checked_descriptor(&schema, shape),
        );
    }
}

#[test]
fn schema_authoritative_constructor_keeps_foreign_shape_errors_and_retry() {
    let schema = matrix(
        vec![DimensionExpr::Constant(1), parameter(0)],
        vec![declaration(
            0,
            DimensionExpr::Constant(2),
            Some(DimensionExpr::Constant(8)),
        )],
    );
    let loose = matrix(
        vec![DimensionExpr::Constant(1), parameter(0)],
        vec![declaration(0, DimensionExpr::Constant(0), None)],
    );
    let empty = SchemaDraft {
        dimension_parameters: Box::new([]),
        body: SchemaBody::Bool,
    }
    .finalize()
    .unwrap();
    for invalid in [
        empty.instantiate_shape(Box::new([])).unwrap(),
        loose.instantiate_shape([0].into()).unwrap(),
        loose.instantiate_shape([9].into()).unwrap(),
        loose.instantiate_shape([u64::MAX].into()).unwrap(),
    ] {
        let expected = independently_checked_descriptor(&schema, invalid.clone());
        assert!(expected.is_err());
        assert_eq!(
            super::ResolvedValueDescriptor::from_schema(schema.clone(), invalid),
            expected
        );
        let retry = schema.instantiate_shape([3].into()).unwrap();
        assert_eq!(
            super::ResolvedValueDescriptor::from_schema(schema.clone(), retry.clone()),
            independently_checked_descriptor(&schema, retry),
        );
    }
}

#[test]
fn prepared_descriptor_semantics_keep_current_shape_checks_and_retry() {
    let schema = matrix(
        vec![DimensionExpr::Constant(1), parameter(0)],
        vec![declaration(
            0,
            DimensionExpr::Constant(2),
            Some(DimensionExpr::Constant(4)),
        )],
    );
    let prototype = super::ResolvedValueDescriptor::from_schema(
        schema.clone(),
        schema.instantiate_shape([2].into()).unwrap(),
    )
    .unwrap();
    let original = prototype.clone();
    let loose = matrix(
        vec![DimensionExpr::Constant(1), parameter(0)],
        vec![declaration(0, DimensionExpr::Constant(0), None)],
    );
    for extent in [2, 4, 3] {
        let current = prototype
            .with_current_shape(loose.instantiate_shape([extent].into()).unwrap())
            .unwrap();
        let independently_derived = super::ResolvedValueDescriptor::from_schema(
            schema.clone(),
            schema.instantiate_shape([extent].into()).unwrap(),
        )
        .unwrap();
        assert_eq!(current, independently_derived);
        assert!(core::ptr::eq(current.schema(), original.schema()));
        assert!(core::ptr::eq(
            current.resolved_type(),
            prototype.resolved_type()
        ));
        assert_eq!(current.current_extents().unwrap().as_ref(), &[1, extent]);
        assert_eq!(prototype, original);
        assert_eq!(prototype.shape().parameter_values(), &[2]);
        assert_eq!(
            prototype.with_current_shape(loose.instantiate_shape([5].into()).unwrap()),
            Err(TypeResolutionError::semantic(
                SemanticModelError::ShapeBoundViolationV1 {
                    parameter: DimensionParameterId::new(0),
                    value: 5,
                    lower: 2,
                    upper: Some(4),
                }
            ))
        );
        assert_eq!(prototype, original);
    }
    let survivor = prototype
        .with_current_shape(schema.instantiate_shape([3].into()).unwrap())
        .unwrap();
    drop((prototype, original, schema));
    assert_eq!(survivor.current_extents().unwrap().as_ref(), &[1, 3]);
}

#[test]
fn shared_descriptor_semantics_do_not_share_current_lifetime_witnesses() {
    for lifetime in [DimensionLifetime::Turn, DimensionLifetime::Activation] {
        let mut dimension = declaration(0, DimensionExpr::Constant(0), None);
        dimension.lifetime = lifetime;
        let schema = matrix(
            vec![DimensionExpr::Constant(1), parameter(0)],
            vec![dimension],
        );
        let first = super::ResolvedValueDescriptor::from_schema(
            schema.clone(),
            schema.instantiate_shape([2].into()).unwrap(),
        )
        .unwrap();
        let second = first
            .with_current_shape(schema.instantiate_shape([3].into()).unwrap())
            .unwrap();
        assert_eq!(first.schema(), second.schema());
        assert_eq!(first.resolved_type(), second.resolved_type());
        assert_ne!(first, second);
        assert_eq!(
            first.has_same_type_contract(&second),
            lifetime == DimensionLifetime::Turn
        );
        let retained = first.clone();
        drop(first);
        assert_eq!(retained.shape().parameter_values(), &[2]);
        assert_eq!(second.shape().parameter_values(), &[3]);
    }
}

#[test]
fn direct_parameter_matches_old_search_for_zero_max_and_binary_boundaries() {
    let mut targets = vec![0, 1, 2, 3, u64::MAX];
    for shift in 0..u64::BITS {
        let power = 1u64 << shift;
        targets.extend([power.saturating_sub(1), power, power.saturating_add(1)]);
    }
    targets.sort_unstable();
    targets.dedup();
    for target in targets {
        assert_reference(
            &parameter(0),
            target,
            DimensionParameterId::new(0),
            &[19, 73],
        );
        assert_reference(
            &parameter(1),
            target,
            DimensionParameterId::new(1),
            &[19, 73],
        );
    }
}

#[test]
fn direct_parameter_keeps_index_errors_and_nonmatching_parameter_fallback() {
    for target in [0, 3, 4, u64::MAX] {
        assert_reference(&parameter(0), target, DimensionParameterId::new(0), &[]);
        assert_reference(&parameter(1), target, DimensionParameterId::new(1), &[3]);
        assert_reference(
            &parameter(0),
            target,
            DimensionParameterId::new(1),
            &[3, 73],
        );
    }
}

#[test]
fn dynamic_set_can_recover_a_capacity_with_dependent_bounds() {
    use crate::{CardinalitySpec, ValueDataDraft};

    let zero = DimensionExpr::Constant(0);
    let bound = DimensionExpr::Add(vec![parameter(1), parameter(2)].into_boxed_slice());
    let schema = SchemaDraft {
        dimension_parameters: vec![
            declaration(0, zero.clone(), Some(DimensionExpr::Constant(2))),
            declaration(1, zero.clone(), Some(parameter(0))),
            declaration(2, zero, Some(DimensionExpr::Constant(1))),
        ]
        .into_boxed_slice(),
        body: SchemaBody::Set {
            element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W64)),
            cardinality: CardinalitySpec::Dynamic {
                upper_bound: Some(bound.clone()),
            },
        },
    }
    .finalize()
    .unwrap();
    let data = |length| {
        ValueDataDraft::Set(
            (0..length)
                .map(ValueDataDraft::U64)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        )
    };

    let shape = super::shape_for_value_data(&schema, &data(3), &[], None).unwrap();
    assert_eq!(shape.resolve_dimension(&bound).unwrap(), 3);
    assert!(super::shape_for_value_data(&schema, &data(4), &[], None).is_err());
}

#[test]
fn direct_parameter_shape_keeps_full_u64_extents_and_fixed_axis_mismatch() {
    let dynamic = matrix(
        vec![DimensionExpr::Constant(1), parameter(0)],
        vec![declaration(0, DimensionExpr::Constant(0), None)],
    );
    for extent in [0, 1, 2, 3, u64::MAX] {
        assert_eq!(
            shape_for_resolved_extents(&dynamic, &[1, extent])
                .unwrap()
                .parameter_values(),
            &[extent]
        );
    }
    assert!(shape_for_resolved_extents(&dynamic, &[2, 3]).is_err());
    assert!(shape_for_resolved_extents(&dynamic, &[3]).is_err());
    let fixed = matrix(
        vec![DimensionExpr::Constant(1), DimensionExpr::Constant(4)],
        vec![],
    );
    assert!(shape_for_resolved_extents(&fixed, &[1, 4]).is_ok());
    assert_eq!(
        shape_for_resolved_extents(&fixed, &[1, 3]),
        Err(TypeResolutionError::incompatible(
            "resolved output descriptor",
            TypeConstraintFailure::IncompatibleDimensions {
                expected: "4".into(),
                actual: "3".into(),
            },
        ))
    );
}

#[test]
fn direct_parameter_shape_preserves_bounds_shared_witnesses_and_overflow() {
    let bounded = matrix(
        vec![DimensionExpr::Constant(1), parameter(0)],
        vec![declaration(
            0,
            DimensionExpr::Constant(2),
            Some(DimensionExpr::Constant(4)),
        )],
    );
    for extent in [2, 3, 4] {
        assert_eq!(
            shape_for_resolved_extents(&bounded, &[1, extent])
                .unwrap()
                .parameter_values(),
            &[extent]
        );
    }
    for extent in [0, 1, 5, u64::MAX] {
        assert_eq!(
            shape_for_resolved_extents(&bounded, &[1, extent]),
            Err(TypeResolutionError::semantic(
                SemanticModelError::ShapeBoundViolationV1 {
                    parameter: DimensionParameterId::new(0),
                    value: extent,
                    lower: 2,
                    upper: Some(4),
                }
            ))
        );
    }
    let shared = matrix(
        vec![parameter(0), parameter(0)],
        vec![declaration(0, DimensionExpr::Constant(0), None)],
    );
    assert_eq!(
        shape_for_resolved_extents(&shared, &[2, 2])
            .unwrap()
            .parameter_values(),
        &[2]
    );
    assert_eq!(
        shape_for_resolved_extents(&shared, &[2, 3]),
        Err(TypeResolutionError::incompatible(
            "resolved output descriptor",
            TypeConstraintFailure::IncompatibleDimensions {
                expected: "2".into(),
                actual: "3".into(),
            },
        ))
    );
    assert_eq!(
        shape_for_resolved_extents(&shared, &[u64::MAX, u64::MAX]),
        Err(TypeResolutionError::semantic(
            SemanticModelError::DimensionOverflowV1
        ))
    );
    let dependent = matrix(
        vec![parameter(0), parameter(1)],
        vec![
            declaration(0, DimensionExpr::Constant(0), None),
            declaration(
                1,
                DimensionExpr::Add(
                    vec![parameter(0), DimensionExpr::Constant(1)].into_boxed_slice(),
                ),
                None,
            ),
        ],
    );
    assert_eq!(
        shape_for_resolved_extents(&dependent, &[3, 5])
            .unwrap()
            .parameter_values(),
        &[3, 5]
    );
    assert!(shape_for_resolved_extents(&dependent, &[3, 3]).is_err());
}

#[test]
fn direct_parameter_keeps_compound_search_and_ambiguous_witness_regressions() {
    let expressions = [
        DimensionExpr::Add(vec![parameter(0), DimensionExpr::Constant(2)].into_boxed_slice()),
        DimensionExpr::Multiply(vec![parameter(0), DimensionExpr::Constant(2)].into_boxed_slice()),
        DimensionExpr::Min(vec![parameter(0), DimensionExpr::Constant(5)].into_boxed_slice()),
        DimensionExpr::Max(vec![parameter(0), DimensionExpr::Constant(2)].into_boxed_slice()),
    ];
    for expression in &expressions {
        for target in [0, 1, 2, 3, 6, u64::MAX] {
            assert_reference(expression, target, DimensionParameterId::new(0), &[0]);
        }
    }
    for (expression, extent, witness) in [
        (expressions[0].clone(), 5, 3),
        (expressions[1].clone(), 6, 3),
        (expressions[2].clone(), 4, 4),
        (expressions[3].clone(), 4, 4),
    ] {
        let schema = matrix(
            vec![DimensionExpr::Constant(1), expression],
            vec![declaration(0, DimensionExpr::Constant(0), None)],
        );
        assert_eq!(
            shape_for_resolved_extents(&schema, &[1, extent])
                .unwrap()
                .parameter_values(),
            &[witness]
        );
    }
}
