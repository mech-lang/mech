//! Compare complete workspace and captured-session setup on the same admitted
//! source plans. Finite failures must preserve exact first errors and cleanup.
use super::*;
use crate::native_artifact::JitProgramArtifact;

fn limits() -> NativeProgramExecutionLimits {
    NativeProgramExecutionLimits {
        execution: NativeExecutionLimits {
            max_work: 1_000_000_000,
            ..Default::default()
        },
        library: call_cache_tests::policy(),
    }
}
fn sources() -> [&'static str; 2] {
    [
        "seed<u64> + 1u64\n",
        include_str!("../../../../../tests/fixtures/polybench/durbin.mec"),
    ]
}
fn observe_setup(
    descriptor: &NativeProgramDescriptor,
    limits: NativeProgramExecutionLimits,
    bytes: u64,
    nodes: u64,
    complete: bool,
) -> Result<(u64, u64, u64, u64, usize, usize), String> {
    let memory = ManagedMemoryBudget::new(bytes).with_limits(bytes, nodes);
    let result = if complete {
        Prepared::new_complete(descriptor, limits, &memory)
    } else {
        Prepared::new(descriptor, limits, &memory)
    };
    let observed = result
        .map(|prepared| {
            let state = prepared.state.as_ref().unwrap();
            (
                memory.used_bytes(),
                memory.retained_nodes(),
                state.control.work.used(),
                prepared.bytes,
                prepared.storage.values().len(),
                state.call_inputs.physical_len(),
            )
        })
        .map_err(|error| format!("{error:?}"));
    assert_eq!(
        (
            memory.used_bytes(),
            memory.retained_nodes(),
            memory.retained_snapshot_nodes()
        ),
        (0, 0, 0)
    );
    observed
}

#[test]
fn fixed_workspace_complete_and_capture_keep_exact_setup_claims_work_and_layouts() {
    for (source, expected_shared) in sources().into_iter().zip([false, true]) {
        for artifact in call_cache_tests::artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            for restored in [false, true] {
                let restored =
                    restored.then(|| super::super::tests::restore_admitted_helper_descriptor(&jit));
                let descriptor = restored.as_ref().unwrap_or(jit.descriptor());
                assert_eq!(fixed_workspace::eligible(descriptor), expected_shared);
                let original = observe_setup(descriptor, limits(), 256 << 20, u64::MAX, false);
                assert!(original.is_ok());
                assert_eq!(
                    observe_setup(descriptor, limits(), 256 << 20, u64::MAX, true),
                    original
                );
                assert_eq!(
                    core::mem::size_of::<super::super::buffer_frames::BufferFrames>(),
                    core::mem::size_of::<usize>()
                );
                assert_eq!(
                    super::super::buffer_frames::BufferFrames::metadata_bytes(
                        &descriptor.metadata().buffer_frames
                    ),
                    if descriptor.metadata().buffer_frames.elements() == 0 {
                        0
                    } else {
                        312
                    }
                );
            }
        }
    }
}

#[test]
fn fixed_workspace_finite_byte_node_work_transport_denials_keep_first_error_and_retry() {
    for source in sources() {
        for artifact in call_cache_tests::artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let descriptor = jit.descriptor();
            let (bytes, nodes, work, transport, ..) =
                observe_setup(descriptor, limits(), 256 << 20, u64::MAX, false).unwrap();
            let mut byte_limits = vec![
                0,
                1,
                63,
                64,
                255,
                256,
                511,
                512,
                bytes - 1,
                bytes,
                bytes + 1,
            ];
            byte_limits.extend((0..=24).map(|i| bytes * i / 24));
            byte_limits.sort_unstable();
            byte_limits.dedup();
            for maximum in byte_limits {
                assert_eq!(
                    observe_setup(descriptor, limits(), maximum, u64::MAX, true),
                    observe_setup(descriptor, limits(), maximum, u64::MAX, false),
                    "byte cap {maximum}"
                );
            }
            for maximum in [0, 1, 2703, 2704, nodes - 1, nodes, nodes + 1] {
                assert_eq!(
                    observe_setup(descriptor, limits(), 256 << 20, maximum, true),
                    observe_setup(descriptor, limits(), 256 << 20, maximum, false),
                    "node cap {maximum}"
                );
            }
            for maximum in [0, 1, 255, 256, work - 1, work, work + 1] {
                let mut bounded = limits();
                bounded.execution.max_work = maximum;
                assert_eq!(
                    observe_setup(descriptor, bounded, 256 << 20, u64::MAX, true),
                    observe_setup(descriptor, bounded, 256 << 20, u64::MAX, false),
                    "work cap {maximum}"
                );
            }
            for maximum in [0, transport - 1, transport] {
                let mut bounded = limits();
                bounded.execution.max_transport_bytes = maximum;
                assert_eq!(
                    observe_setup(descriptor, bounded, 256 << 20, u64::MAX, true),
                    observe_setup(descriptor, bounded, 256 << 20, u64::MAX, false)
                );
            }
            assert!(observe_setup(descriptor, limits(), 256 << 20, u64::MAX, true).is_ok());
        }
    }
}

#[test]
fn fixed_workspace_complete_scalar_original_decoded_restored_preserves_aliases_and_cleanup() {
    for (source, payload, expected) in [
        (
            "seed<bool> == false\n",
            ValueDataDraft::Bool(true),
            ValueDataDraft::Bool(false),
        ),
        (
            "seed<u64> + 1u64\n",
            ValueDataDraft::U64(41),
            ValueDataDraft::U64(42),
        ),
        (
            "seed<i64> - 1i64\n",
            ValueDataDraft::I64(-41),
            ValueDataDraft::I64(-42),
        ),
        (
            "seed<f64> + 1.0\n",
            ValueDataDraft::F64(F64Bits::from_f64(41.25)),
            ValueDataDraft::F64(F64Bits::from_f64(42.25)),
        ),
    ] {
        for artifact in call_cache_tests::artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            for restored in [false, true] {
                let restored =
                    restored.then(|| super::super::tests::restore_admitted_helper_descriptor(&jit));
                let descriptor = restored.as_ref().unwrap_or(jit.descriptor());
                let memory = ManagedMemoryBudget::new(256 << 20);
                let input = ValueDraft {
                    schema: descriptor.metadata().plan.inputs()[0].ty().schema(),
                    shape_values: Box::new([]),
                    data: payload.clone(),
                }
                .finalize(&SnapshotValidationContext::with_shared_schemas(
                    &descriptor.metadata().schemas,
                ))
                .unwrap()
                .admit_into_memory_budget(&memory)
                .unwrap();
                let alias = input.clone();
                let baseline = memory.used_bytes();
                let mut reference = vec![None; descriptor.metadata().plan.transport_output_count()];
                let mut output = reference.clone();
                let mut native = jit.test_generated_entry();
                let mut captured = Prepared::new(descriptor, limits(), &memory).unwrap();
                captured.activate(&mut native).unwrap();
                let before = captured
                    .finish(&mut native, &[input.clone()], &[], &mut reference)
                    .unwrap();
                let mut complete = Prepared::new_complete(descriptor, limits(), &memory).unwrap();
                complete.activate(&mut native).unwrap();
                let after = complete
                    .finish(&mut native, &[input.clone()], &[], &mut output)
                    .unwrap();
                assert_eq!(before, after);
                assert_eq!(
                    output[0].as_ref().unwrap().canonical_data_draft().unwrap(),
                    expected
                );
                assert_eq!(alias.canonical_data_draft().unwrap(), payload);
                drop((reference, output));
                assert_eq!(memory.used_bytes(), baseline);
                drop((input, alias));
                assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
            }
        }
    }
}
