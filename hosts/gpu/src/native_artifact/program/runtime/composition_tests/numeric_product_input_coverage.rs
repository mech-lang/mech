//! Ordinary products consume every input only for positive M,N,K.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use mech_core::snapshot::F64Bits;
fn data(values: &[f64]) -> Data {
    Data::Matrix(
        values
            .iter()
            .map(|v| Data::F64(F64Bits::from_bits(v.to_bits())))
            .collect(),
    )
}
fn outputs(values: &[Option<Value>]) -> Vec<Data> {
    values
        .iter()
        .map(|v| v.as_ref().unwrap().canonical_data_draft().unwrap())
        .collect()
}
fn finish(counts: &observe::Counts) -> u64 {
    counts
        .helpers
        .iter()
        .filter(|((_, tag), _)| *tag == GlobalHelper::NumericBinaryFinish.raw())
        .map(|(_, n)| n)
        .sum()
}
fn run(
    jit: &JitProgramArtifact,
    args: &[Value],
    output: &mut [Option<Value>],
    policy: NativeProgramExecutionLimits,
    memory: &ManagedMemoryBudget,
    restored: bool,
) -> (
    Result<NativeProgramExecutionReport, NativeProgramExecutionError>,
    observe::Counts,
) {
    if restored {
        observe::run_restored(jit, args, output, policy, memory)
    } else {
        observe::run(jit, args, output, policy, memory)
    }
}
#[test]
fn numeric_product_input_coverage_positive_rectangles_empty_shapes_aliases_and_restored_helpers() {
    let catalog = mech_stdlib::source_catalog();
    for (m, k, n) in [
        (0, 0, 0),
        (0, 3, 5),
        (5, 0, 3),
        (5, 3, 0),
        (1, 1, 1),
        (1, 5, 3),
        (7, 3, 1),
        (2, 3, 2),
        (3, 5, 7),
        (5, 7, 3),
        (8, 3, 4),
        (9, 7, 5),
        (0, u32::MAX as u64, 0),
        (u32::MAX as u64, 0, 0),
    ] {
        for fixed in [false, true] {
            let axes = |r, c| {
                if fixed {
                    format!(":{r},{c}")
                } else {
                    String::new()
                }
            };
            let source = format!(
                "a := left<[f64]{}>\nb := right<[f64]{}>\n(a ** b,a,b)\n",
                axes(m, k),
                axes(k, n)
            );
            for artifact in artifacts(&source) {
                let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
                let ordinary = JitProgramArtifact::compile_for_test(
                    &artifact,
                    &catalog,
                    OptimizationPass::NumericMatrixArithmetic,
                )
                .unwrap();
                crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let left = (0..m * k)
                    .map(|i| if i % 2 == 0 { -0.0 } else { 1.25 })
                    .collect::<Vec<_>>();
                let right = (0..k * n)
                    .map(|i| if i % 3 == 0 { -2.0 } else { 0.5 })
                    .collect::<Vec<_>>();
                let args = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("left", data(&left), &[m, k]),
                        ("right", data(&right), &[k, n]),
                    ],
                );
                let aliases = args.clone();
                let before = contents(&args);
                let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let mut reference = vec![None; artifact.outputs().len()];
                ordinary
                    .evaluate_into(&args, &mut reference, mode.execution(), &memory)
                    .unwrap();
                let expected = outputs(&reference);
                drop(reference);
                for restored in [false, true] {
                    let mut output = vec![None; artifact.outputs().len()];
                    let (report, counts) = run(
                        &native,
                        &args,
                        &mut output,
                        mode.execution(),
                        &memory,
                        restored,
                    );
                    report.unwrap();
                    assert_eq!(outputs(&output), expected, "{m}/{k}/{n},fixed{fixed}");
                    assert_eq!(
                        counts.binary_input_validation.len(),
                        1,
                        "{:?}",
                        counts.helpers
                    );
                    assert_eq!(counts.binary_input_validation[0].1, m * k + k * n);
                    assert_eq!(counts.binary_input_validation[0].2, m > 0 && k > 0 && n > 0);
                    assert_eq!(finish(&counts), 1);
                    assert!(counts.binary_product_cancellations.is_empty());
                    assert_eq!(contents(&args), before);
                    assert_eq!(contents(&aliases), before);
                    drop(output);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                }
                drop((args, aliases));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
}
#[test]
fn numeric_product_input_coverage_nan_payloads_cancel_infinity_completes_and_retry_is_atomic() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts("left<[f64]> ** right<[f64]>\n") {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        for bad in [
            0x7ff8_0000_0000_cafe,
            0xfff0_0000_0000_0001,
            f64::INFINITY.to_bits(),
            f64::NEG_INFINITY.to_bits(),
            f64::MAX.to_bits(),
        ] {
            for which in 0..2 {
                for at in [0, 4, 8] {
                    let mut left = vec![1.0; 9];
                    let mut right = vec![1.0; 9];
                    if which == 0 {
                        left[at] = f64::from_bits(bad);
                    } else {
                        right[at] = f64::from_bits(bad);
                    }
                    let args = numeric_maps::typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            ("left", data(&left), &[3, 3]),
                            ("right", data(&right), &[3, 3]),
                        ],
                    );
                    if !f64::from_bits(bad).is_finite() {
                        let good = numeric_maps::typed_arguments(
                            &artifact,
                            &memory,
                            &[
                                ("left", data(&[1.0; 9]), &[3, 3]),
                                ("right", data(&[1.0; 9]), &[3, 3]),
                            ],
                        );
                        for jit in [&native, &ordinary] {
                            super::checked_inputs::reject_and_retry(
                                &artifact, jit, &good, &args, &memory,
                            );
                        }
                        drop((args, good));
                        assert_eq!(
                            (memory.used_bytes(), memory.retained_snapshot_nodes()),
                            (0, 0)
                        );
                        continue;
                    }
                    let before = contents(&args);
                    let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                    let mut reference = vec![None; artifact.outputs().len()];
                    let expected =
                        ordinary.evaluate_into(&args, &mut reference, mode.execution(), &memory);
                    for restored in [false, true] {
                        let mut output = vec![None; artifact.outputs().len()];
                        let (actual, counts) = run(
                            &native,
                            &args,
                            &mut output,
                            mode.execution(),
                            &memory,
                            restored,
                        );
                        assert_eq!(
                            actual.is_ok(),
                            expected.is_ok(),
                            "{which}/{at}/{bad:x}: {actual:?}/{expected:?}"
                        );
                        actual.unwrap();
                        assert_eq!(outputs(&output), outputs(&reference));
                        assert_eq!(counts.binary_input_validation.len(), 1);
                        assert!(counts.binary_input_validation[0].2);
                        assert_eq!(finish(&counts), 1);
                        assert!(counts.binary_product_cancellations.is_empty());
                        assert_eq!(contents(&args), before);
                        drop(output);
                    }
                    drop(reference);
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
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("left", data(&[f64::MAX, -f64::MAX, 0.0].repeat(3)), &[3, 3]),
                ("right", data(&[2.0; 9]), &[3, 3]),
            ],
        );
        let good = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("left", data(&[2.0; 9]), &[3, 3]),
                ("right", data(&[3.0; 9]), &[3, 3]),
            ],
        );
        super::checked_inputs::arithmetic_and_retry(
            &artifact,
            &ordinary,
            &native,
            &good,
            &args,
            &memory,
            |counts| {
                assert_eq!(finish(counts), 1);
                assert_eq!(counts.binary_product_cancellations.len(), 1);
            },
        );
        drop(args);
        let mut output = vec![None; artifact.outputs().len()];
        let (result, counts) = run(&native, &good, &mut output, mode.execution(), &memory, true);
        result.unwrap();
        assert!(counts.binary_product_cancellations.is_empty());
        drop((output, good));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
#[test]
fn numeric_product_input_coverage_empty_results_still_validate_nonempty_nan_inputs() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts("left<[f64]> ** right<[f64]>\n") {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        for (m, k, n) in [(0, 3, 2), (2, 3, 0)] {
            let mut left = vec![1.0; (m * k) as usize];
            let mut right = vec![1.0; (k * n) as usize];
            if m == 0 {
                right[1] = f64::from_bits(0x7ff8_0000_0000_cafe);
            } else {
                left[1] = f64::from_bits(0xfff0_0000_0000_0001);
            }
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("left", data(&left), &[m, k]),
                    ("right", data(&right), &[k, n]),
                ],
            );
            let good = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("left", data(&vec![1.0; left.len()]), &[m, k]),
                    ("right", data(&vec![1.0; right.len()]), &[k, n]),
                ],
            );
            for jit in [&native, &ordinary] {
                super::checked_inputs::reject_and_retry(&artifact, jit, &good, &args, &memory);
            }
            drop(args);
            let args = good;
            let mut reference = vec![None; artifact.outputs().len()];
            let expected = ordinary.evaluate_into(&args, &mut reference, mode.execution(), &memory);
            for restored in [false, true] {
                let mut output = vec![None; artifact.outputs().len()];
                let (actual, counts) = run(
                    &native,
                    &args,
                    &mut output,
                    mode.execution(),
                    &memory,
                    restored,
                );
                assert_eq!(actual.is_ok(), expected.is_ok());
                actual.unwrap();
                assert_eq!(outputs(&output), outputs(&reference));
                assert_eq!(counts.binary_input_validation.len(), 1);
                assert!(!counts.binary_input_validation[0].2);
                // A finite empty result still completes, with no covered dot.
                assert_eq!(counts.binary_input_validation[0].1, m * k + k * n);
                assert_eq!(finish(&counts), 1);
                assert!(counts.binary_product_cancellations.is_empty());
                drop(output);
            }
            drop((reference, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_product_input_coverage_nan_replay_caps_prior_output_cleanup_and_retry() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts("left<[f64]> ** right<[f64]>\n") {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let good = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("left", data(&[2.0; 9]), &[3, 3]),
                ("right", data(&[3.0; 9]), &[3, 3]),
            ],
        );
        let mut prior = vec![None; artifact.outputs().len()];
        native
            .evaluate_into(&good, &mut prior, mode.execution(), &memory)
            .unwrap();
        let mut bad = vec![1.0; 9];
        bad[8] = f64::from_bits(0xfff0_0000_0000_1234);
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("left", data(&bad), &[3, 3]),
                ("right", data(&[1.0; 9]), &[3, 3]),
            ],
        );
        for jit in [&native, &ordinary] {
            super::checked_inputs::reject_and_retry(&artifact, jit, &good, &args, &memory);
        }
        drop(args);
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("left", data(&[1.0; 9]), &[3, 3]),
                ("right", data(&[1.0; 9]), &[3, 3]),
            ],
        );
        let before = contents(&args);
        let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
        for field in 0..12 {
            for missing in [false, true] {
                let mut policy = mode.execution();
                let value = if missing { None } else { Some(0) };
                match field {
                    0 => policy.library.max_output_elements = value,
                    1 => policy.library.max_output_bytes = value,
                    2 => policy.library.max_temporary_bytes = value,
                    3 => policy.library.max_cloned_bytes = value,
                    4 => policy.library.max_retained_nodes = value,
                    5 => policy.library.max_comparison_work = value,
                    6 => policy.library.max_compute_work = value,
                    7 => policy.library.max_scalar_instructions = value,
                    8 => policy.library.max_transfer_bytes = value,
                    9 => policy.library.max_storage_buffer_bytes = value,
                    10 => {
                        policy.library.max_storage_bindings = if missing { None } else { Some(0) }
                    }
                    11 => policy.execution.max_work = 0,
                    _ => unreachable!(),
                }
                let mut reference = prior.clone();
                let expected = ordinary.evaluate_into(&args, &mut reference, policy, &memory);
                let mut output = prior.clone();
                let (actual, _) = run(&native, &args, &mut output, policy, &memory, true);
                assert_eq!(
                    actual.is_ok(),
                    expected.is_ok(),
                    "field{field}/missing{missing}: {actual:?}/{expected:?}"
                );
                if actual.is_ok() {
                    assert_eq!(outputs(&output), outputs(&reference));
                } else {
                    assert!(output.iter().zip(&prior).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                }
                assert_eq!(contents(&args), before);
                drop((output, reference));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
        }
        let mut reference = vec![None; artifact.outputs().len()];
        ordinary
            .evaluate_into(&good, &mut reference, mode.execution(), &memory)
            .unwrap();
        let mut output = prior.clone();
        let (result, counts) = run(&native, &good, &mut output, mode.execution(), &memory, true);
        result.unwrap();
        assert_eq!(finish(&counts), 1);
        assert!(counts.binary_product_cancellations.is_empty());
        assert_eq!(outputs(&output), outputs(&reference));
        assert_eq!(contents(&args), before);
        drop((output, reference, prior, args, good));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}

#[test]
fn numeric_binary_result_shapes_follow_validated_operand_extents_and_keep_fresh_payloads() {
    let catalog = mech_stdlib::source_catalog();
    let mode = NativeProgramLimitMode::NoLimits;
    let memory = mode.memory_budget();
    for (m, k, n, shared_operand) in [
        (2, 3, 3, Some("left")),
        (3, 3, 2, Some("right")),
        (2, 2, 2, Some("left")),
        (2, 3, 4, None),
        (0, 3, 0, None),
        (0, 3, 3, Some("left")),
    ] {
        for artifact in artifacts("left<[f64]> ** right<[f64]>\n") {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("left", data(&vec![2.0; (m * k) as usize]), &[m, k]),
                    ("right", data(&vec![-3.0; (k * n) as usize]), &[k, n]),
                ],
            );
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for restored in [false, true] {
                let mut out = vec![None; artifact.outputs().len()];
                let (result, counts) =
                    run(&jit, &args, &mut out, mode.execution(), &memory, restored);
                result.unwrap();
                assert_eq!(finish(&counts), 1);
                let value = out[0].as_ref().unwrap();
                assert_eq!(value.shape().parameter_values(), &[m, n]);
                assert_eq!(
                    value.canonical_data_draft().unwrap(),
                    data(&vec![-6.0 * k as f64; (m * n) as usize])
                );
                for (input, operand) in artifact.inputs().iter().zip(&args) {
                    let name = mech_engine::decode_source_input_name(&input.name).unwrap();
                    assert_eq!(
                        std::ptr::eq(operand.shape(), value.shape()),
                        Some(name.as_ref()) == shared_operand,
                        "{m}x{k} by {k}x{n}, {name}, restored={restored}"
                    );
                    assert!(!value.shares_frozen_storage(operand));
                }
                drop(out);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
            drop(args);
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
