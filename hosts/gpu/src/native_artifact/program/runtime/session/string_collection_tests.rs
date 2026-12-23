use super::call_cache_tests::artifacts;
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use crate::native_artifact::{JitProgramArtifact, NativeProgramLimitMode};
use mech_core::snapshot::SequenceView;

#[test]
fn fused_counts_preserve_probe_order_empty_inputs_and_restored_images() {
    check_counts(
        "string",
        &["", "a", "a", "é", "e\u{301}"],
        &[
            &["", "a", "a", "missing", "é"],
            &["é", "a", "", "a", "missing"],
            &[],
        ],
        |value| ValueDataDraft::String(value.into()),
    );
    check_counts(
        "u64",
        &[0, 7, 7, 8, u64::MAX, u64::MAX - 1],
        &[
            &[7, 8, 9],
            &[0, 7, 7, 10, u64::MAX],
            &[u64::MAX, 7, 0, 7, 10],
            &[u64::MAX - 1, u64::MAX],
            &[],
        ],
        ValueDataDraft::U64,
    );
}

fn check_counts<T: Copy + Eq>(
    kind: &str,
    keys: &[T],
    probe_sets: &[&[T]],
    draft: impl Fn(T) -> ValueDataDraft,
) {
    let source = format!(
        "+> sequence\nkeys := source<[{kind}]>\nprobes := bins<[{kind}]>\n[sequence/length([k | k <- keys, b == k]) | b <- probes]\n"
    );
    for artifact in artifacts(&source) {
        let mode = NativeProgramLimitMode::NoLimits;
        let catalog = mech_stdlib::source_catalog();
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let plain = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::ScalarLoops,
        )
        .unwrap();
        let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
        assert_eq!(jit.descriptor().metadata().collection_reductions.len(), 1);
        assert_eq!(restored.metadata().collection_reductions.len(), 1);
        for keys in [keys, &[]] {
            for &probes in probe_sets {
                let memory = mode.memory_budget();
                let inputs: Vec<_> = artifact
                    .inputs()
                    .iter()
                    .map(|port| {
                        let items =
                            match mech_engine::decode_source_input_name(&port.name).as_deref() {
                                Some("source") => keys,
                                Some("bins") => probes,
                                other => panic!("unexpected input {other:?}"),
                            };
                        let raw = ValueDraft {
                            schema: port.schema,
                            shape_values: mech_core::shape_for_resolved_extents(
                                artifact.schemas().get(port.schema).unwrap(),
                                &[1, items.len() as u64],
                            )
                            .unwrap()
                            .parameter_values()
                            .into(),
                            data: ValueDataDraft::Matrix(
                                items.iter().copied().map(&draft).collect(),
                            ),
                        }
                        .finalize(&SnapshotValidationContext::new(artifact.schemas()))
                        .unwrap();
                        let mut owner = memory
                            .reserve_capacity(raw.memory_budget_admission_bytes(&memory).unwrap())
                            .unwrap();
                        raw.into_memory_budget(&mut owner).unwrap()
                    })
                    .collect();
                let expected: Vec<_> = probes
                    .iter()
                    .map(|probe| keys.iter().filter(|key| *key == probe).count() as u64)
                    .collect();
                for (code, descriptor) in [
                    (&jit, jit.descriptor()),
                    (&jit, &restored),
                    (&plain, plain.descriptor()),
                ] {
                    let mut outputs = vec![None; artifact.outputs().len()];
                    crate::native_artifact::program::runtime::execute(
                        descriptor,
                        code.test_generated_entry(),
                        &inputs,
                        &mut outputs,
                        mode.execution(),
                        &memory,
                    )
                    .unwrap();
                    let ValueData::Matrix(matrix) = outputs[0].as_ref().unwrap().data() else {
                        panic!("expected count row");
                    };
                    let SequenceView::U64(values) = matrix.elements() else {
                        panic!("expected U64 counts");
                    };
                    assert_eq!(values, expected);
                }
            }
        }
    }
}
