//! Specialize a checked scalar upper-bound filter to ordinary collection control.
//! The generator's input width is a capacity proof only. The result gets its
//! own turn-local dimension, measured by the existing comprehension publisher.
use super::comprehension::{
    PendingCollectionValue as Value, PendingComprehensionOperation,
    PendingComprehensionStep as Step, dynamic_row_schema,
};
use super::*;

impl SemanticBuilder {
    /// The caller has already checked unit algebra and resolved the scale of
    /// the result. Here we check the physical representation independently.
    pub(super) fn typed_row_filter(
        &mut self,
        source: PendingValue,
        upper: u16,
        factor: u16,
        fold_unit: bool,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let scalar = builtin_schema_draft(BuiltinSchema::U16);
        let input = self.schema_draft_of(source)?;
        if !matches!(&input.body, SchemaBody::Matrix { element, dimensions }
            if **element == scalar.body && dimensions.len() == 2)
        {
            return Err(SourceSemanticError {
                code: "source-semantics/unsupported-typed-filter",
                message: "expected a matrix of u16 magnitudes".into(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let output = dynamic_row_schema(&scalar, syntax)?;
        let id = self.collection_block_id(syntax)?;
        let mut operation = |op, local, literal, schema| {
            let (name, _) = operator_name(op);
            let contract = self
                .source_operation_contract(name, 2, &schema)
                .ok_or_else(|| SourceSemanticError {
                    code: "source-semantics/missing-operation-contract",
                    message: format!("filter requires {name}"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                })?;
            let PendingValue::Constant(rhs) =
                self.constant(BuiltinSchema::U16, ValueDataDraft::U16(literal))
            else {
                unreachable!("scalar literal")
            };
            Ok::<_, SourceSemanticError>(Step::Operation(PendingComprehensionOperation {
                local,
                body: PendingControlOperationBody::Operation {
                    operation: operation_reference(name),
                    contract,
                },
                inputs: Box::new([Value::Local(0), Value::Constant(rhs)]),
                schema,
            }))
        };
        let mut steps = vec![
            Step::Generator {
                source: Value::Input(0),
                pattern: crate::CollectionPattern::Bind {
                    local: 0,
                    schema: scalar.clone(),
                },
            },
            operation(
                CanonicalOperator::LessThanEqual,
                1,
                upper,
                builtin_schema_draft(BuiltinSchema::Bool),
            )?,
            Step::Filter(Value::Local(1)),
        ];
        // A multiplication by exactly one at the checked u16 representation
        // cannot overflow or change the magnitude. All other factors must be
        // evaluated after the guard, including in the optimized graph.
        let yield_value = if fold_unit && factor == 1 {
            Value::Local(0)
        } else {
            steps.push(operation(CanonicalOperator::Multiply, 2, factor, scalar)?);
            Value::Local(2)
        };
        Ok(self.emit_collection(
            syntax,
            "matrix/comprehension",
            vec![source],
            output.into(),
            PendingComprehension {
                id,
                kind: crate::ComprehensionKind::Matrix,
                steps: steps.into_boxed_slice(),
                yield_value,
            },
        ))
    }
}

#[cfg(all(test, feature = "resident-artifact"))]
#[test]
fn typed_row_filter_rechecks_capacity_and_width_across_decoded_turns() {
    use crate::resident::{ActivationFacts, CapturedSignalInput, activate, with_filter_options};
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ResidentValueRef};

    let mut catalog = FunctionCatalogBuilder::new();
    crate::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let document = mech_syntax::draft16::parse_document("sample").unwrap();
    let syntax = document.syntax();
    let data = |row: &[u16]| {
        ValueDataDraft::Matrix(row.iter().copied().map(ValueDataDraft::U16).collect())
    };
    for fold in [false, true] {
        let mut builder = SemanticBuilder::new(SourceSemanticAnchor::for_node(syntax));
        let schema = dynamic_row_schema(&builtin_schema_draft(BuiltinSchema::U16), syntax).unwrap();
        builder
            .input_schema_overrides
            .insert("sample".into(), schema.clone());
        let raw = builder.input_for_node(syntax).unwrap();
        let filtered = builder
            .typed_row_filter(raw, 30_000, 1, fold, syntax)
            .unwrap();
        let initializer = builder.constant_draft(schema.clone(), data(&[]));
        builder.states.push(PendingState {
            initializer,
            producer_node: builder.nodes.len() as u32,
        });
        builder.emit_with_schema_draft(
            "core/assign",
            vec![filtered],
            schema,
            syntax,
            "state-definition",
            Some("kept".into()),
        );
        builder.nodes.last_mut().unwrap().state = Some(0);
        builder.publish("kept", None, PendingValue::State(0), syntax);

        let artifact = builder.finish().unwrap().compile_artifact().unwrap();
        let bytes = crate::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = crate::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        let crate::ExecutableNodeBody::Comprehension(control) = &decoded.nodes()[0].body else {
            panic!("expected ordinary collection control")
        };
        assert_eq!(control.steps.len(), if fold { 3 } else { 4 });
        for (reserve, packed) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut instance = activate(
                ReactiveInstanceId::new(832, 901),
                &decoded,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap();
            let state = instance
                .plan
                .slots
                .iter()
                .find(|s| s.role == crate::SlotRole::State)
                .unwrap();
            assert!(!state.activation_fixed_shape);
            let slot = instance.plan.inputs[0].slot;
            // A compiler quota covers the lexical calls, even if activation
            // has certified a faster physical implementation.
            if packed {
                let input = ValueDraft {
                    schema: decoded.inputs()[0].schema,
                    shape_values: Box::new([2]),
                    data: data(&[1, 30_001]),
                }
                .finalize(&SnapshotValidationContext::new(decoded.schemas()))
                .unwrap();
                let (result, stats) = with_filter_options(reserve, true, || {
                    crate::resident::budget::with_planning_step_limit(1024, || {
                        instance.turn(&[CapturedSignalInput {
                            slot,
                            value: ResidentValueRef::Snapshot(&[Some(input)]),
                        }])
                    })
                });
                result.unwrap().unwrap();
                assert_eq!(stats.packed_filters, 0);
                assert_eq!(stats.visited, 2);
                assert_eq!(
                    instance
                        .copied_output(0)
                        .unwrap()
                        .canonical_data_draft()
                        .unwrap(),
                    data(&[1])
                );
            }
            for (row, expected) in [
                (&[0u16, 30_000, 30_001, 65_535][..], &[0u16, 30_000][..]),
                (&[30_001, 30_002][..], &[][..]),
                (&[][..], &[][..]),
                (&[1, 2, 3][..], &[1, 2, 3][..]),
            ] {
                let input = ValueDraft {
                    schema: decoded.inputs()[0].schema,
                    shape_values: Box::new([row.len() as u64]),
                    data: data(row),
                }
                .finalize(&SnapshotValidationContext::new(decoded.schemas()))
                .unwrap();
                let (result, stats) = with_filter_options(reserve, packed, || {
                    instance.turn(&[CapturedSignalInput {
                        slot,
                        value: ResidentValueRef::Snapshot(&[Some(input)]),
                    }])
                });
                result.unwrap();
                let output = instance.copied_output(0).unwrap();
                assert_eq!(output.shape().parameter_values(), &[expected.len() as u64]);
                assert_eq!(output.canonical_data_draft().unwrap(), data(expected));
                assert_eq!(
                    stats.packed_filters,
                    u64::from(packed && cfg!(feature = "convert"))
                );
                assert_eq!(stats.visited, row.len() as u64);
                assert_eq!(stats.emitted, expected.len() as u64);
                assert_eq!(
                    stats.reserved_elements,
                    if reserve { row.len() as u64 } else { 0 }
                );
                assert_eq!(stats.growths > 0, !reserve && !expected.is_empty());
                if reserve {
                    assert_eq!(stats.growth_slots, 0);
                }
            }
        }
    }
}
