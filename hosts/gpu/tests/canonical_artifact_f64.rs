//! Bitwise F64 qualification of the actual dense canonical scalar semantics.
#![cfg(feature = "canonical-native")]
use mech_core::{
    ReactiveInstanceId, ValueData, ValueDataDraft,
    snapshot::{F64Bits, SnapshotValidationContext, ValueDraft},
};
use mech_engine::native_artifact::{
    NativeScalarKind, NativeScalarOp, NativeScalarValue, lower_pure_native_artifact,
};
use mech_engine::resident::{ActivationFacts, CapturedValueInput, activate};
use mech_engine::{CanonicalSourceFrontend, ProgramArtifact, SourceDocumentOutputKind};
use mech_gpu::native_artifact::{
    JitArtifact, NativeExecutionError, NativeExecutionLimits, NativeExecutionPhase, emit_object,
};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
fn compile(source: &str) -> (ProgramArtifact, usize) {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x434e4154), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(
        parsed.is_strictly_clean(),
        "{source}: {:?}",
        parsed.diagnostics
    );
    let syntax = DocumentSyntax::cast(parsed.syntax()).unwrap();
    let product = CanonicalSourceFrontend
        .compile_document_with_catalog(&syntax, mech_stdlib::source_catalog())
        .unwrap();
    let output = product
        .document_outputs()
        .iter()
        .rev()
        .find(|v| v.kind == SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    (product.compile_artifact().unwrap(), output)
}
fn source_artifacts(source: &str) -> ([ProgramArtifact; 2], usize) {
    let (original, output) = compile(source);
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    assert_eq!(original.revision(), decoded.revision());
    ([original, decoded], output)
}
fn inputs(
    artifact: &ProgramArtifact,
    named: &[(&str, NativeScalarValue)],
) -> Vec<NativeScalarValue> {
    artifact
        .inputs()
        .iter()
        .map(|input| {
            let name = mech_engine::decode_source_input_name(&input.name).unwrap();
            named
                .iter()
                .find(|(key, _)| *key == name)
                .unwrap_or_else(|| panic!("missing input {name}"))
                .1
        })
        .collect()
}
fn reference(
    artifact: &ProgramArtifact,
    args: &[NativeScalarValue],
) -> Result<Vec<NativeScalarValue>, String> {
    let mut instance = activate(
        ReactiveInstanceId::new(0x434e4154, 0),
        artifact,
        &mech_stdlib::source_catalog(),
        &ActivationFacts::default(),
    )
    .map_err(|e| format!("{e:?}"))?;
    let values = artifact
        .inputs()
        .iter()
        .zip(args)
        .map(|(input, value)| {
            ValueDraft {
                schema: input.schema,
                shape_values: Box::new([]),
                data: match value {
                    NativeScalarValue::Bool(v) => ValueDataDraft::Bool(*v),
                    NativeScalarValue::U8(v) => ValueDataDraft::U8(*v),
                    NativeScalarValue::U16(v) => ValueDataDraft::U16(*v),
                    NativeScalarValue::U32(v) => ValueDataDraft::U32(*v),

                    NativeScalarValue::U64(v) => ValueDataDraft::U64(*v),
                    NativeScalarValue::I64(v) => ValueDataDraft::I64(*v),
                    NativeScalarValue::F64(v) => ValueDataDraft::F64(*v),
                },
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap()
        })
        .collect::<Vec<_>>();
    let captured = instance
        .plan
        .inputs
        .iter()
        .map(|input| {
            let ordinal = artifact
                .inputs()
                .iter()
                .position(|v| v.slot == input.artifact_slot)
                .unwrap();
            CapturedValueInput {
                slot: input.slot,
                value: &values[ordinal],
            }
        })
        .collect::<Vec<_>>();
    instance
        .prepare_turn_values(&captured)
        .and_then(|prepared| prepared.publish())
        .map_err(|e| format!("{e:?}"))?;
    Ok((0..artifact.outputs().len())
        .map(
            |index| match instance.copied_output(index).unwrap().data() {
                ValueData::Bool(v) => NativeScalarValue::Bool(*v),
                ValueData::U8(v) => NativeScalarValue::U8(*v),
                ValueData::U16(v) => NativeScalarValue::U16(*v),
                ValueData::U32(v) => NativeScalarValue::U32(*v),

                ValueData::U64(v) => NativeScalarValue::U64(*v),
                ValueData::I64(v) => NativeScalarValue::I64(*v),
                ValueData::F64(v) => NativeScalarValue::F64(*v),
                v => panic!("unexpected scalar {v:?}"),
            },
        )
        .collect())
}

#[path = "support/canonical_f64_cases.rs"]
mod cases;
fn fp(bits: u64) -> NativeScalarValue {
    NativeScalarValue::F64(F64Bits::from_bits(bits))
}
fn evaluate(jit: &JitArtifact, arguments: &[NativeScalarValue]) -> Vec<NativeScalarValue> {
    let mut output = vec![NativeScalarValue::U64(0xfeed); jit.descriptor().outputs().len()];
    jit.evaluate_into(
        arguments,
        &mut output,
        NativeExecutionLimits::default(),
        None,
    )
    .unwrap();
    output
}

fn rejects_nonfinite_input(
    artifact: &ProgramArtifact,
    jit: &JitArtifact,
    arguments: &[NativeScalarValue],
) -> bool {
    let Some(input) = arguments
        .iter()
        .position(|v| matches!(v, NativeScalarValue::F64(n) if !n.to_f64().is_finite()))
    else {
        return false;
    };
    assert!(
        reference(artifact, arguments)
            .unwrap_err()
            .contains("InputLayout")
    );
    let mut output = vec![fp(17); jit.descriptor().outputs().len()];
    let before = output.clone();
    assert_eq!(
        jit.evaluate_into(
            arguments,
            &mut output,
            NativeExecutionLimits::default(),
            None
        )
        .unwrap_err(),
        NativeExecutionError::NonFiniteInput { input }
    );
    assert_eq!(output, before);
    true
}

fn checked_result(
    artifact: &ProgramArtifact,
    jit: &JitArtifact,
    arguments: &[NativeScalarValue],
    result: usize,
    expected: f64,
) {
    if rejects_nonfinite_input(artifact, jit, arguments) {
        return;
    }
    let resident = reference(artifact, arguments);
    if expected.is_finite() {
        let values = resident.unwrap();
        assert_eq!(values[result], fp(expected.to_bits()));
        assert_eq!(evaluate(jit, arguments), values);
    } else {
        assert!(resident.unwrap_err().contains("Arithmetic"));
        let mut output = vec![fp(17); jit.descriptor().outputs().len()];
        let before = output.clone();
        let &(guard, op) = jit.descriptor().lets().last().unwrap();
        assert_eq!(op, NativeScalarOp::F64RequireFinite);
        assert!(matches!(
            jit.evaluate_into(arguments, &mut output, NativeExecutionLimits::default(), None),
            Err(NativeExecutionError::Arithmetic { node }) if node == guard
        ));
        assert_eq!(output, before);
    }
}

/// Lift the three constant ports of a real checked conversion into host
/// inputs so one emitted function exercises the entire scale domain.
fn live_scale() -> ProgramArtifact {
    use mech_core::{CellSlotId, InputId};
    use mech_engine::{
        ArtifactSource, BindingDeclaration, InputDeclaration, ProducerReference,
        ProgramArtifactDraft, SlotDeclaration, SlotRole, draft16::Program,
    };
    let document = mech_syntax::draft16::parse_document("x<ft> := 3\ny<m> := x").unwrap();
    let mut program = Program::default();
    let frontend = CanonicalSourceFrontend;
    program
        .link(frontend.check_module(&document, "main", &[], None).unwrap())
        .unwrap();
    let base = frontend
        .compile_resolved_sources(
            &[(0, "main", document.clone())],
            1,
            &program,
            mech_stdlib::source_catalog(),
            Default::default(),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let mut inputs = Vec::new();
    let mut slots = base.slots().to_vec();
    let mut bindings = base.bindings().to_vec();
    for binding in &mut bindings {
        let BindingDeclaration::Input { source, .. } = binding else {
            continue;
        };
        let ArtifactSource::Constant(c) = *source else {
            continue;
        };
        let schema = base.constants().get(c).unwrap().schema();
        let slot = CellSlotId(slots.len() as u32);
        let input = InputId(inputs.len() as u32);
        inputs.push(InputDeclaration {
            input,
            slot,
            schema,
            name: format!("arg{}", inputs.len()),
        });
        slots.push(SlotDeclaration {
            slot,
            schema,
            role: SlotRole::Input,
            producer: ProducerReference::Input(input),
            initializer: None,
        });
        *source = ArtifactSource::Slot(slot);
    }
    assert_eq!(inputs.len(), 3);
    ProgramArtifactDraft {
        schemas: base.schemas().clone(),
        constants: base.constants().clone(),
        contracts: base.contracts().clone(),
        requirements: base.requirements().clone(),
        inputs: inputs.into(),
        slots: slots.into(),
        nodes: base.nodes().into(),
        bindings: bindings.into(),
        outputs: base.outputs().into(),
        constraints: base.constraints().into(),
        compute_regions: base.compute_regions().into(),
    }
    .finalize()
    .unwrap()
}

#[test]
fn native_scale_rounds_once_and_checks_before_publication() {
    let original = live_scale();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    for graph in [
        original,
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap(),
    ] {
        let plan = lower_pure_native_artifact(&graph, &mech_stdlib::source_catalog()).unwrap();
        let jit = JitArtifact::compile(&plan).unwrap();
        let &(site, _) = jit
            .descriptor()
            .lets()
            .iter()
            .find(|(_, op)| *op == NativeScalarOp::F64Rescale)
            .unwrap();
        let call = |bits, n, d| {
            [
                fp(bits),
                NativeScalarValue::U64(n),
                NativeScalarValue::U64(d),
            ]
        };
        for sign in [0, 1 << 63] {
            for (bits, n, d, want) in [
                (0, 3, 2, 0),
                (1, 1, 2, 0),
                (3, 1, 2, 2),
                (0x0010000000000000, 1, 2, 0x0008000000000000),
                (0x000fffffffffffff, 2, 1, 0x001ffffffffffffe),
                (1.3f64.to_bits(), 381, 1250, 0x3fd95bff04577d96),
                (3f64.to_bits(), 381, 1250, 0x3fed42c3c9eecbfb),
                (0x7f847ae147ae147a, 100, 1, 0x7fefffffffffffff),
                (0x7fefffffffffffff, u64::MAX, u64::MAX, 0x7fefffffffffffff),
                (1f64.to_bits(), 1, u64::MAX, 0x3bf0000000000000),
                (1f64.to_bits(), u64::MAX, 1, 0x43f0000000000000),
            ] {
                let args = call(bits | sign, n, d);
                let expected = reference(&graph, &args).unwrap();
                assert_eq!(expected.last(), Some(&fp(want | sign)));
                assert_eq!(evaluate(&jit, &args), expected, "{args:?}");
            }
        }
        for args in [
            call(0x7f847ae147ae147b, 100, 1),
            call(0xffefffffffffffff, 2, 1),
            call(1, 0, 1),
            call(1, 1, 0),
        ] {
            let mut out = vec![fp(17); jit.descriptor().outputs().len()];
            let before = out.clone();
            assert!(reference(&graph, &args).is_err());
            assert!(
                matches!(jit.evaluate_into(&args,&mut out,NativeExecutionLimits::default(),None),
                 Err(NativeExecutionError::Arithmetic {node}) if node == site)
            );
            assert_eq!(out, before);
        }
    }
}

#[test]
fn dense_f64_arithmetic_and_platform_sqrt_match_resident_bits() {
    for operator in ["+", "-", "*", "/"] {
        let (artifacts, result) = source_artifacts(&format!("left<f64> {operator} right<f64>\n"));
        for artifact in artifacts {
            let plan =
                lower_pure_native_artifact(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let jit = JitArtifact::compile(&plan).unwrap();
            for &(label, left, right) in cases::PAIRS {
                let arguments = inputs(&artifact, &[("left", fp(left)), ("right", fp(right))]);
                let (a, b) = (f64::from_bits(left), f64::from_bits(right));
                let expected = match operator {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" => a / b,
                    _ => unreachable!("{label}"),
                };
                checked_result(&artifact, &jit, &arguments, result, expected);
            }
        }
    }
    for (source, negate) in [
        ("-left<f64>\n", true),
        ("+> math\nmath/sqrt(left<f64>)\n", false),
    ] {
        let (artifacts, result) = source_artifacts(source);
        for artifact in artifacts {
            let plan =
                lower_pure_native_artifact(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let jit = JitArtifact::compile(&plan).unwrap();
            for &bits in cases::UNARY_BITS {
                let arguments = inputs(&artifact, &[("left", fp(bits))]);
                let x = f64::from_bits(bits);
                let expected = if negate { -x } else { x.sqrt() };
                checked_result(&artifact, &jit, &arguments, result, expected);
            }
        }
    }
}

#[test]
fn f64_comparisons_reject_nonfinite_inputs_and_use_numeric_signed_zero() {
    for operator in ["==", "!=", "<", "<=", ">", ">="] {
        let (artifacts, result) = source_artifacts(&format!("left<f64> {operator} right<f64>\n"));
        for artifact in artifacts {
            let plan =
                lower_pure_native_artifact(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let jit = JitArtifact::compile(&plan).unwrap();
            for &(label, left, right) in cases::PAIRS {
                let arguments = inputs(&artifact, &[("left", fp(left)), ("right", fp(right))]);
                if rejects_nonfinite_input(&artifact, &jit, &arguments) {
                    continue;
                }
                let expected = reference(&artifact, &arguments).unwrap();
                let (left, right) = (f64::from_bits(left), f64::from_bits(right));
                let boolean = match operator {
                    "==" => left == right,
                    "!=" => left != right,
                    "<" => left < right,
                    "<=" => left <= right,
                    ">" => left > right,
                    _ => left >= right,
                };
                assert_eq!(expected[result], NativeScalarValue::Bool(boolean));
                assert_eq!(evaluate(&jit, &arguments), expected, "{operator}/{label}");
            }
        }
    }
}

#[test]
fn f64_ordered_nodes_are_not_fused_reassociated_or_dropped() {
    for (source, left, right, adjust, expected_bits) in [
        (
            "product := left<f64> * right<f64>\nproduct + adjust<f64>\n",
            0x3ff0000002000000,
            0x3feffffffc000000,
            (-1.0f64).to_bits(),
            0u64,
        ),
        (
            "sum := left<f64> + right<f64>\nsum + adjust<f64>\n",
            (1e16f64).to_bits(),
            (-1e16f64).to_bits(),
            1.0f64.to_bits(),
            1.0f64.to_bits(),
        ),
    ] {
        let (artifacts, result) = source_artifacts(source);
        for artifact in artifacts {
            let plan =
                lower_pure_native_artifact(&artifact, &mech_stdlib::source_catalog()).unwrap();
            assert_eq!(plan.lets().len(), 4);
            let jit = JitArtifact::compile(&plan).unwrap();
            let arguments = inputs(
                &artifact,
                &[
                    ("left", fp(left)),
                    ("right", fp(right)),
                    ("adjust", fp(adjust)),
                ],
            );
            let expected = reference(&artifact, &arguments).unwrap();
            assert_eq!(expected[result], fp(expected_bits));
            assert_eq!(evaluate(&jit, &arguments), expected);
        }
    }
    let (artifacts, _) = source_artifacts("unused := value<f64> / divisor<f64>\n-value<f64>\n");
    for artifact in artifacts {
        let plan = lower_pure_native_artifact(&artifact, &mech_stdlib::source_catalog()).unwrap();
        assert_eq!(plan.lets().len(), 4);
        let jit = JitArtifact::compile(&plan).unwrap();
        let arguments = inputs(
            &artifact,
            &[
                ("value", fp(1.0f64.to_bits())),
                ("divisor", fp(1.0f64.to_bits())),
            ],
        );
        assert_eq!(
            evaluate(&jit, &arguments),
            reference(&artifact, &arguments).unwrap()
        );
        let mut output = vec![fp(0x8000000000000000); plan.outputs().len()];
        let before = output.clone();
        assert!(
            matches!(jit.evaluate_into(&arguments, &mut output, NativeExecutionLimits { max_work: 400, ..NativeExecutionLimits::default() }, None), Err(NativeExecutionError::WorkLimit { phase: NativeExecutionPhase::Node(node), .. }) if node == plan.lets()[1].node())
        );
        assert_eq!(output, before);
    }
    let (artifacts, _) =
        source_artifacts("+> math\nunused := integer<u64> / divisor<u64>\nmath/sqrt(value<f64>)\n");
    for artifact in artifacts {
        let plan = lower_pure_native_artifact(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let jit = JitArtifact::compile(&plan).unwrap();
        let arguments = inputs(
            &artifact,
            &[
                ("integer", NativeScalarValue::U64(1)),
                ("divisor", NativeScalarValue::U64(0)),
                ("value", fp(0x7ff0000000000042)),
            ],
        );
        assert!(rejects_nonfinite_input(&artifact, &jit, &arguments));

        // With valid inputs, division by zero still precedes sqrt(-1).
        let arguments = inputs(
            &artifact,
            &[
                ("integer", NativeScalarValue::U64(1)),
                ("divisor", NativeScalarValue::U64(0)),
                ("value", fp((-1.0f64).to_bits())),
            ],
        );
        assert!(
            reference(&artifact, &arguments)
                .unwrap_err()
                .contains("Arithmetic")
        );
        let mut output = vec![fp(17); plan.outputs().len()];
        let before = output.clone();
        assert!(
            matches!(jit.evaluate_into(&arguments, &mut output, NativeExecutionLimits { max_work: 400, ..NativeExecutionLimits::default() }, None), Err(NativeExecutionError::Arithmetic { node }) if node == plan.lets()[0].node())
        );
        assert_eq!(output, before);
    }
}

#[test]
fn f64_setup_completion_memory_and_type_denials_are_atomic_and_recover() {
    let (artifacts, _) = source_artifacts("+> math\nmath/sqrt(value<f64>)\n");
    for artifact in artifacts {
        let plan = lower_pure_native_artifact(&artifact, &mech_stdlib::source_catalog()).unwrap();
        assert_eq!(plan.inputs().len(), 1);
        assert_eq!(plan.lets().len(), 2);
        let jit = JitArtifact::compile(&plan).unwrap();
        let arguments = inputs(&artifact, &[("value", fp(4.0_f64.to_bits()))]);
        let mut output = vec![fp(0x8000000000000000); plan.outputs().len()];
        let before = output.clone();
        let words = (plan.inputs().len() + plan.lets().len() + plan.outputs().len()) as u64;
        let setup = words * 2 + plan.inputs().len() as u64 * 8 + 64;
        let completion_limit = setup + plan.lets().len() as u64 * 256;
        assert!(matches!(
            jit.evaluate_into(
                &arguments,
                &mut output,
                NativeExecutionLimits {
                    max_work: completion_limit,
                    ..NativeExecutionLimits::default()
                },
                None
            ),
            Err(NativeExecutionError::WorkLimit {
                phase: NativeExecutionPhase::Completion,
                ..
            })
        ));
        assert_eq!(output, before);
        for limits in [
            NativeExecutionLimits {
                max_work: 0,
                ..NativeExecutionLimits::default()
            },
            NativeExecutionLimits {
                max_transport_bytes: 0,
                ..NativeExecutionLimits::default()
            },
        ] {
            assert!(
                jit.evaluate_into(&arguments, &mut output, limits, None)
                    .is_err()
            );
            assert_eq!(output, before);
        }
        let budget = mech_core::ManagedMemoryBudget::new(1);
        assert!(
            jit.evaluate_into(
                &arguments,
                &mut output,
                NativeExecutionLimits::default(),
                Some(&budget)
            )
            .is_err()
        );
        assert_eq!(budget.used_bytes(), 0);
        assert_eq!(output, before);
        let wrong = vec![NativeScalarValue::U64(0)];
        assert!(matches!(
            jit.evaluate_into(&wrong, &mut output, NativeExecutionLimits::default(), None),
            Err(NativeExecutionError::InputType {
                expected: NativeScalarKind::F64,
                ..
            })
        ));
        assert_eq!(output, before);
        assert!(matches!(
            jit.evaluate_into(
                &wrong,
                &mut output,
                NativeExecutionLimits {
                    max_work: 0,
                    ..NativeExecutionLimits::default()
                },
                None
            ),
            Err(NativeExecutionError::WorkLimit {
                phase: NativeExecutionPhase::Setup,
                ..
            })
        ));
        assert_eq!(output, before);
        jit.evaluate_into(
            &arguments,
            &mut output,
            NativeExecutionLimits::default(),
            None,
        )
        .unwrap();
        assert_eq!(output, reference(&artifact, &arguments).unwrap());
    }
}

#[test]
fn f64_object_identity_is_typed_emission_without_execution() {
    let (artifact, _) = compile("left<f64> + right<f64>\n");
    let plan = lower_pure_native_artifact(&artifact, &mech_stdlib::source_catalog()).unwrap();
    let object = emit_object(&plan).unwrap();
    assert!(
        object
            .descriptor()
            .inputs()
            .iter()
            .all(|ty| ty.kind() == NativeScalarKind::F64)
    );
    assert_eq!(object.metadata()["linked"], false);
    assert_eq!(object.metadata()["executed"], false);
    assert_eq!(object.metadata()["timing_samples"], 0);
}
