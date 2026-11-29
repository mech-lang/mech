//! Same-source symmetry proofs and actual current loans, never pointer-derived authority.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use mech_core::snapshot::F64Bits;
const BASIC: &str = "a := input<[f64]>\na' ** a\n";
const EPILOGUE: &str = "a := input<[f64]>\ns := scale<f64>\nb := peer<[f64]>\ns * (a' ** a) - b\n";
fn matrix(words: &[u64], shape: [u64; 2]) -> Data {
    Data::Matrix(
        (0..shape[0] * shape[1])
            .map(|i| Data::F64(F64Bits::from_bits(words[i as usize % words.len()])))
            .collect(),
    )
}
fn outputs(values: &[Option<Value>]) -> Vec<Data> {
    values
        .iter()
        .map(|v| v.as_ref().unwrap().canonical_data_draft().unwrap())
        .collect()
}
fn arguments(
    artifact: &ProgramArtifact,
    memory: &mech_core::ManagedMemoryBudget,
    words: &[u64],
    shape: [u64; 2],
    peer: [u64; 2],
) -> Vec<Value> {
    let data = (0..peer[0] * peer[1])
        .map(|i| Data::F64(F64Bits::from_f64(i as f64 * 0.125 - 2.0)))
        .collect();
    numeric_maps::typed_arguments(
        artifact,
        memory,
        &[
            ("input", matrix(words, shape), &shape),
            ("peer", Data::Matrix(data), &peer),
            ("scale", Data::F64(F64Bits::from_f64(-0.75)), &[]),
        ],
    )
}
#[test]
fn numeric_gram_source_proof_binds_same_root_aliases_and_rejects_distinct_or_escaping_views() {
    for (source, expected) in [
        (BASIC, true),
        (EPILOGUE, true),
        ("a := input<[f64]>\nb := a\na' ** b\n", true),
        ("a<[f64]>' ** b<[f64]>\n", false),
        ("a := input<[f64]>\na ** a'\n", false),
        ("a := input<[f64]>\nt := a'\n(t, t ** a)\n", false),
    ] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let m = jit.descriptor().metadata();
            assert_eq!(
                (0..m.plan.blocks().len())
                    .filter_map(|s| m.numeric_binary.transpose_epilogue(s))
                    .any(|r| r.symmetric_product()),
                expected,
                "{source}"
            );
        }
    }
}
#[test]
fn numeric_gram_actual_ordered_bits_asymmetric_epilogues_odd_empty_original_decoded_restored() {
    let catalog = mech_stdlib::source_catalog();
    let words = [
        0.0f64.to_bits(),
        (-0.0f64).to_bits(),
        1,
        0x0010000000000000,
        1.25f64.to_bits(),
        (-0.5f64).to_bits(),
        1e100f64.to_bits(),
    ];
    for source in [BASIC, EPILOGUE] {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let old = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::SymmetricGramProducts,
            )
            .unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            for shape in [
                [3, 1],
                [5, 2],
                [7, 3],
                [3, 4],
                [6, 5],
                [0, 5],
                [5, 0],
                [0, 0],
            ] {
                let n = shape[1];
                for peer in [[n, n], [1, n], [n, 1], [1, 1]] {
                    // An empty n-by-n output cannot be expanded by an epilogue.
                    if source == EPILOGUE && n == 0 && peer == [1, 1] {
                        continue;
                    }
                    let mode = NativeProgramLimitMode::NoLimits;
                    let memory = mode.memory_budget();
                    let args = arguments(&artifact, &memory, &words, shape, peer);
                    let before = contents(&args);
                    let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                    let mut actual = vec![None; artifact.outputs().len()];
                    let mut reference = actual.clone();
                    let mut expected = actual.clone();
                    let a = observe::run(&native, &args, &mut actual, mode.execution(), &memory)
                        .0
                        .unwrap();
                    let b = observe::run(&old, &args, &mut reference, mode.execution(), &memory)
                        .0
                        .unwrap();
                    observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory)
                        .0
                        .unwrap();
                    assert_eq!(a, b, "full source obligations {source} {shape:?}/{peer:?}");
                    assert_eq!(
                        outputs(&actual),
                        outputs(&reference),
                        "{source} {shape:?}/{peer:?}"
                    );
                    assert_eq!(outputs(&actual), outputs(&expected));
                    let aliases = actual.clone();
                    observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory)
                        .0
                        .unwrap();
                    assert_eq!(outputs(&actual), outputs(&aliases));
                    assert_eq!(contents(&args), before);
                    drop((actual, reference, expected, aliases));
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                    drop(args);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        (0, 0)
                    );
                }
            }
        }
    }
}
#[test]
fn numeric_gram_nonfinite_payloads_and_late_overflow_discard_then_replay_original() {
    let catalog = mech_stdlib::source_catalog();
    for source in [
        BASIC,
        EPILOGUE,
        "+> math\na := input<[f64]>\nmath/sqrt(a' ** a)\n",
    ] {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            for words in [
                vec![
                    1.0f64.to_bits(),
                    2.0f64.to_bits(),
                    3.0f64.to_bits(),
                    4.0f64.to_bits(),
                    f64::MAX.to_bits(),
                ],
                vec![1.0f64.to_bits(), 0x7ff8_1234_5678_9abc],
                vec![1.0f64.to_bits(), 0x7ff0_1234_5678_9abc],
                vec![f64::INFINITY.to_bits(), (-0.0f64).to_bits()],
                vec![1.0f64.to_bits(), (-2.0f64).to_bits()],
            ] {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = arguments(&artifact, &memory, &words, [1, 5], [5, 5]);
                let before = contents(&args);
                let mut actual = vec![None; artifact.outputs().len()];
                let mut expected = actual.clone();
                let (a, _) =
                    observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory);
                let (b, _) =
                    observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory);
                assert_eq!(a.is_ok(), b.is_ok(), "{source} {words:?}: {a:?}/{b:?}");
                if a.is_ok() {
                    assert_eq!(outputs(&actual), outputs(&expected));
                } else {
                    assert_eq!(
                        format!("{:?}", a.unwrap_err()),
                        format!("{:?}", b.unwrap_err())
                    );
                }
                assert_eq!(contents(&args), before);
                drop((actual, expected, args));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
}
#[test]
fn numeric_gram_full_source_caps_aliases_failures_cleanup_and_retry() {
    for artifact in artifacts(EPILOGUE) {
        let catalog = mech_stdlib::source_catalog();
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let old = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::SymmetricGramProducts,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let args = arguments(
            &artifact,
            &memory,
            &[1.25f64.to_bits(), (-2.0f64).to_bits()],
            [3, 5],
            [5, 5],
        );
        let before = contents(&args);
        let mut prior = vec![None; artifact.outputs().len()];
        observe::run(&native, &args, &mut prior, mode.execution(), &memory)
            .0
            .unwrap();
        let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
        for field in 0..12 {
            let mut limits = mode.execution();
            match field {
                0 => limits.library.max_output_elements = Some(0),
                1 => limits.library.max_output_bytes = Some(0),
                2 => limits.library.max_temporary_bytes = Some(0),
                3 => limits.library.max_cloned_bytes = Some(0),
                4 => limits.library.max_retained_nodes = Some(0),
                5 => limits.library.max_compute_work = Some(0),
                6 => limits.library.max_comparison_work = Some(0),
                7 => limits.library.max_scalar_instructions = None,
                8 => limits.library.max_transfer_bytes = None,
                9 => limits.library.max_storage_buffer_bytes = None,
                10 => limits.library.max_storage_bindings = None,
                11 => limits.execution.max_work = 1,
                _ => unreachable!(),
            }
            let mut actual = prior.clone();
            let mut expected = prior.clone();
            let a = observe::run(&native, &args, &mut actual, limits, &memory).0;
            let b = observe::run(&old, &args, &mut expected, limits, &memory).0;
            assert_eq!(format!("{a:?}"), format!("{b:?}"));
            assert_eq!(outputs(&actual), outputs(&expected));
            if a.is_err() {
                assert!(actual.iter().zip(&prior).all(|(a, p)| {
                    a.as_ref()
                        .unwrap()
                        .shares_frozen_storage(p.as_ref().unwrap())
                }));
            }
            drop((actual, expected));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                baseline
            );
        }
        let mut output = prior.clone();
        observe::run_restored(&native, &args, &mut output, mode.execution(), &memory)
            .0
            .unwrap();
        assert_eq!(outputs(&output), outputs(&prior));
        assert_eq!(contents(&args), before);
        drop((output, prior, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
