//! Actual unary/fused loans versus original calls, original/decoded/restored.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use mech_core::snapshot::F64Bits;

fn matrix(words: &[u64], shape: [u64; 2]) -> Data {
    Data::Matrix(
        (0..shape[0] * shape[1])
            .map(|i| Data::F64(F64Bits::from_bits(words[i as usize % words.len()])))
            .collect(),
    )
}
fn output_data(output: &[Option<Value>]) -> Vec<Data> {
    output
        .iter()
        .map(|v| v.as_ref().unwrap().canonical_data_draft().unwrap())
        .collect()
}
fn unary_sources() -> [&'static str; 3] {
    [
        "+> math\nmath/sqrt(a<[f64]>)\n",
        "+> math\nmath/sqrt(a<[f64]> / scale<f64>)\n",
        "+> math\nmath/sqrt((a<[f64]> * scale<f64>) + peer<[f64]>)\n",
    ]
}
fn arguments(
    artifact: &ProgramArtifact,
    memory: &mech_core::ManagedMemoryBudget,
    words: &[u64],
    shape: [u64; 2],
    scale: f64,
) -> Vec<Value> {
    numeric_maps::typed_arguments(
        artifact,
        memory,
        &[
            ("a", matrix(words, shape), &shape),
            ("peer", matrix(&[0.5f64.to_bits()], shape), &shape),
            ("scale", Data::F64(F64Bits::from_f64(scale)), &[]),
        ],
    )
}
fn finished(counts: &observe::Counts, helper: GlobalHelper) -> u64 {
    counts
        .helpers
        .iter()
        .filter(|((_, op), _)| *op == helper.raw())
        .map(|(_, n)| n)
        .sum()
}

#[test]
fn numeric_unary_source_selected_objects_close_only_non_escaping_cells() {
    let catalog = mech_stdlib::source_catalog();
    for (index, source) in unary_sources().into_iter().enumerate() {
        for artifact in artifacts(source) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let m = jit.descriptor().metadata();
            assert_eq!(
                (0..m.plan.blocks().len())
                    .filter(|&s| m.numeric_binary.at(s).is_some_and(|o| matches!(
                        o.kind,
                        crate::native_artifact::program::prepare::numeric_binary::Kind::Unary(_)
                    )))
                    .count(),
                1
            );
            let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            assert_eq!(
                object.metadata()["compiled_pointwise_expressions"]
                    .as_array()
                    .unwrap()
                    .len(),
                usize::from(index > 0)
            );
        }
    }
    for artifact in artifacts("+> math\np := a<[f64]> / scale<f64>\n(p, math/sqrt(p))\n") {
        let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
        assert_eq!(
            object.metadata()["compiled_pointwise_expressions"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }
}

#[test]
fn numeric_unary_exact_positive_bits_odd_empty_shapes_owners_and_restored_loans() {
    let catalog = mech_stdlib::source_catalog();
    let words = [
        0,
        (-0.0f64).to_bits(),
        1,
        0x000fffffffffffff,
        0x0010000000000000,
        0.25f64.to_bits(),
        2.0f64.to_bits(),
        9.0f64.to_bits(),
        f64::MAX.to_bits(),
    ];
    for (index, source) in unary_sources().into_iter().enumerate() {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            for shape in [[1, 1], [1, 9], [2, 3], [3, 4], [4, 1], [0, 3], [3, 0]] {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = arguments(&artifact, &memory, &words, shape, 1.0);
                let before = contents(&args);
                let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let mut actual = vec![None; artifact.outputs().len()];
                let mut expected = actual.clone();
                let (a, counts) =
                    observe::run(&native, &args, &mut actual, mode.execution(), &memory);
                let (b, _) =
                    observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory);
                let a = a.unwrap();
                let b = b.unwrap();
                assert_eq!(
                    output_data(&actual),
                    output_data(&expected),
                    "{source} {shape:?}"
                );
                // A single square root leaves its finite check in the graph.
                assert_eq!(finished(&counts, GlobalHelper::Library), u64::from(index == 0));
                if index == 0 {
                    let m = native.descriptor().metadata();
                    let guards = m.calls.iter().enumerate().filter_map(|(site, call)| {
                        (call.as_ref()?.template().primitive()
                            == mech_engine::native_artifact::NativeCollectionPrimitive::MatrixRequireFinite)
                            .then_some(site as u64)
                    }).collect::<Vec<_>>();
                    assert_eq!(guards.len(), 1);
                    assert_eq!(counts.helpers.get(&(guards[0], GlobalHelper::Library.raw())), Some(&1));
                }
                assert_eq!(
                    finished(
                        &counts,
                        if index == 0 {
                            GlobalHelper::NumericBinaryFinish
                        } else {
                            GlobalHelper::NumericProductFinish
                        }
                    ),
                    1
                );
                assert!(
                    a.work >= b.work && a.comparison_work >= b.comparison_work,
                    "full original source obligations"
                );
                let aliases = actual.clone();
                let (retry, recounts) =
                    observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory);
                retry.unwrap();
                assert_eq!(output_data(&actual), output_data(&aliases));
                // A single square root leaves its finite check in the graph.
                assert_eq!(finished(&recounts, GlobalHelper::Library), u64::from(index == 0));
                if index == 0 {
                    let m = native.descriptor().metadata();
                    let guards = m.calls.iter().enumerate().filter_map(|(site, call)| {
                        (call.as_ref()?.template().primitive()
                            == mech_engine::native_artifact::NativeCollectionPrimitive::MatrixRequireFinite)
                            .then_some(site as u64)
                    }).collect::<Vec<_>>();
                    assert_eq!(guards.len(), 1);
                    assert_eq!(recounts.helpers.get(&(guards[0], GlobalHelper::Library.raw())), Some(&1));
                }
                assert_eq!(contents(&args), before);
                drop((actual, expected, aliases));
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

#[test]
fn numeric_unary_random_finite_positive_exponents_match_original_rounding() {
    let mut words = Vec::new();
    let mut state = 0x1234_5678_9abc_def0u64;
    for exponent in 0..2047u64 {
        for mantissa in [0, 1, 0x5555555555555, 0xfffffffffffff] {
            words.push((exponent << 52) | mantissa);
        }
    }
    for _ in 0..8192 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let bits = state & 0x7fff_ffff_ffff_ffff;
        if f64::from_bits(bits).is_finite() {
            words.push(bits);
        }
    }
    let source = unary_sources()[0];
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(source) {
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let args = arguments(&artifact, &memory, &words, [1, words.len() as u64], 1.0);
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let mut actual = vec![None; artifact.outputs().len()];
        let mut expected = actual.clone();
        observe::run(&native, &args, &mut actual, mode.execution(), &memory)
            .0
            .unwrap();
        observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory)
            .0
            .unwrap();
        assert_eq!(output_data(&actual), output_data(&expected));
        drop((actual, expected, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}

#[test]
fn numeric_unary_exceptional_domain_payloads_and_fused_nonfinite_replay() {
    let catalog = mech_stdlib::source_catalog();
    let words = [
        0xfff0_0000_0000_0000,
        0x7ff0_0000_0000_0000,
        0x7ff0_0000_0000_0042,
        0xfff8_7654_3210_1234,
        (-1.0f64).to_bits(),
        (-0.0f64).to_bits(),
        0,
        4.0f64.to_bits(),
    ];
    for source in unary_sources() {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            for scale in [1.0, 0.0, -1.0, f64::INFINITY] {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = arguments(&artifact, &memory, &words, [2, 4], scale);
                let before = contents(&args);
                let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let mut actual = vec![None; artifact.outputs().len()];
                let mut expected = actual.clone();
                let (a, _) =
                    observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory);
                let (b, _) = observe::run_restored(
                    &ordinary,
                    &args,
                    &mut expected,
                    mode.execution(),
                    &memory,
                );
                assert_eq!(a.is_ok(), b.is_ok(), "{source} {scale}: {a:?}/{b:?}");
                if a.is_ok() {
                    assert_eq!(
                        output_data(&actual),
                        output_data(&expected),
                        "{source} {scale}"
                    );
                } else {
                    assert!(actual.iter().all(Option::is_none));
                }
                assert_eq!(contents(&args), before);
                drop((actual, expected));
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

#[test]
fn numeric_unary_declines_broadcast_expansion_without_repeating_producer() {
    let source = "+> math\nmath/sqrt((a<[f64]> / scale<f64>) + peer<[f64]>)\n";
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(source) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("a", matrix(&[4.0f64.to_bits()], [1, 3]), &[1, 3]),
                ("peer", matrix(&[5.0f64.to_bits()], [2, 3]), &[2, 3]),
                ("scale", Data::F64(F64Bits::from_f64(1.0)), &[]),
            ],
        );
        let mut actual = vec![None; artifact.outputs().len()];
        let mut expected = actual.clone();
        let (a, counts) = observe::run(&native, &args, &mut actual, mode.execution(), &memory);
        a.unwrap();
        observe::run(&ordinary, &args, &mut expected, mode.execution(), &memory)
            .0
            .unwrap();
        assert_eq!(finished(&counts, GlobalHelper::NumericProductFinish), 0);
        assert_eq!(output_data(&actual), output_data(&expected));
        drop((actual, expected, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}

#[test]
fn numeric_unary_finite_caps_preserve_atomic_aliases_cleanup_and_retry() {
    let catalog = mech_stdlib::source_catalog();
    for source in [unary_sources()[0], unary_sources()[1]] {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let args = arguments(&artifact, &memory, &[4.0f64.to_bits()], [2, 3], 1.0);
            let mut prior = vec![None; artifact.outputs().len()];
            observe::run(&ordinary, &args, &mut prior, mode.execution(), &memory)
                .0
                .unwrap();
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for at in 0..8 {
                let mut policy = mode.execution();
                match at {
                    0 => policy.execution.max_work = 1,
                    1 => policy.library.max_output_elements = Some(1),
                    2 => policy.library.max_temporary_bytes = Some(1),
                    3 => policy.library.max_retained_nodes = Some(1),
                    4 => policy.library.max_compute_work = Some(1),
                    5 => policy.library.max_comparison_work = Some(1),
                    6 => policy.library.max_output_bytes = Some(1),
                    _ => policy.library.max_cloned_bytes = Some(0),
                }
                let mut actual = prior.clone();
                let mut expected = prior.clone();
                let a = observe::run_restored(&native, &args, &mut actual, policy, &memory).0;
                let b = observe::run_restored(&ordinary, &args, &mut expected, policy, &memory).0;
                assert_eq!(a.is_ok(), b.is_ok(), "{source} cap{at}: {a:?}/{b:?}");
                assert_eq!(output_data(&actual), output_data(&expected));
                if a.is_err() {
                    assert_eq!(output_data(&actual), output_data(&prior));
                }
                drop((actual, expected));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
            let mut retry = prior.clone();
            observe::run_restored(&native, &args, &mut retry, mode.execution(), &memory)
                .0
                .unwrap();
            assert_eq!(output_data(&retry), output_data(&prior));
            drop((retry, prior, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn numeric_unary_product_epilogues_and_both_ordered_reduction_axes() {
    let catalog = mech_stdlib::source_catalog();
    for (source, product) in [
        ("+> math\nmath/sqrt(a<[f64]> ** peer<[f64]>)\n", true),
        (
            "+> math\n+> stats\nstats/sum/row(math/sqrt(a<[f64]>))\n",
            false,
        ),
        (
            "+> math\n+> stats\nstats/sum/column(math/sqrt(a<[f64]>))\n",
            false,
        ),
    ] {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            for (left, right) in [([2, 3], [3, 5]), ([3, 0], [0, 5]), ([0, 3], [3, 5])] {
                for words in [
                    vec![1.0f64.to_bits(), 2.25f64.to_bits(), 4.0f64.to_bits()],
                    vec![(-1.0f64).to_bits(), (-0.0f64).to_bits(), 4.0f64.to_bits()],
                    vec![(-2.0f64).to_bits()],
                ] {
                    let mode = NativeProgramLimitMode::NoLimits;
                    let memory = mode.memory_budget();
                    let args = numeric_maps::typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            ("a", matrix(&words, left), &left),
                            ("peer", matrix(&[1.0f64.to_bits()], right), &right),
                        ],
                    );
                    // The mixed row has a negative cell but a positive
                    // dot with ones. Only the standalone sqrt sees that cell.
                    if !left.contains(&0)
                        && (words[0] == (-2.0f64).to_bits()
                            || (!product && words[0] == (-1.0f64).to_bits()))
                    {
                        let good = checked_inputs::finite_control(&artifact, &args, &memory);
                        checked_inputs::arithmetic_and_retry(
                            &artifact, &ordinary, &native, &good, &args, &memory, |counts| {
                                assert!(!counts.product_cancellations.is_empty());
                            },
                        );
                        continue;
                    }
                    let before = contents(&args);
                    let mut actual = vec![None; artifact.outputs().len()];
                    let mut expected = actual.clone();
                    let (a, counts) = observe::run_restored(
                        &native,
                        &args,
                        &mut actual,
                        mode.execution(),
                        &memory,
                    );
                    let (b, _) = observe::run_restored(
                        &ordinary,
                        &args,
                        &mut expected,
                        mode.execution(),
                        &memory,
                    );
                    a.unwrap();
                    b.unwrap();
                    assert_eq!(
                        output_data(&actual),
                        output_data(&expected),
                        "{source} {left:?} {right:?}"
                    );
                    if words[0] == 1.0f64.to_bits() {
                        assert_eq!(
                            finished(&counts, GlobalHelper::NumericProductFinish),
                            1,
                            "{source}"
                        );
                        assert_eq!(finished(&counts, GlobalHelper::Library), 0);
                    }
                    let object =
                        crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
                    let key = if product {
                        "compiled_product_epilogues"
                    } else {
                        "compiled_reduction_producers"
                    };
                    assert_eq!(object.metadata()[key].as_array().unwrap().len(), 1);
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
}
