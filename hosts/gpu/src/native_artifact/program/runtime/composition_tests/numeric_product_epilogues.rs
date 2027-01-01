//! Source proofs and actual fused product publication, original/decoded/restored.
use super::*;
#[test]
fn product_checks_keep_their_producer_and_distinct_result() {
    use crate::native_artifact::program::prepare::numeric_product_epilogues::{derive, Step};
    for (source, size) in [
        ("(a<[f64]> ** b<[f64]>) * scale<f64>\n", 2),
        ("(a<[f64]> ** b<[f64]>) ** (c<[f64]> ** d<[f64]>)\n", 3),
    ] {
        for artifact in artifacts(source) {
            let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let m = jit.descriptor().metadata();
            let facts = m.plan.facts();
            let selected = derive(&facts, &m.numeric_binary, true);
            let [recipe] = selected.as_slice() else { panic!("{selected:?}") };
            assert_eq!(recipe.nodes.len(), size);
            let mut checked = Vec::new();
            for step in &recipe.steps {
                if let Step::Finite { site, input, output, producer } = *step {
                    assert_eq!(recipe.nodes[producer].output, input);
                    assert_ne!(input, output);
                    assert_eq!(facts.definition_sites(output.get()).unwrap()[0].site(), Some(site));
                    checked.push((producer, output));
                }
            }
            assert_eq!(checked.len(), size);
            assert_eq!(checked.last(), Some(&(size - 1, recipe.output)));
            // A lowering with no cancellation/replay capability must leave
            // each check and its original input in the ordinary graph.
            assert!(derive(&facts, &m.numeric_binary, false).is_empty());
        }
    }
}

#[test]
fn checked_product_intermediates_replay_before_scale_and_retain_the_previous_owner() {
    use crate::native_artifact::codegen::options::OptimizationPass;
    use mech_core::snapshot::F64Bits;
    for source in [
        "(a<[f64]> ** b<[f64]>) * scale<f64>\n",
        "(a<[f64]>' ** b<[f64]>) * scale<f64>\n",
    ] {
        for artifact in artifacts(source) {
            let catalog = mech_stdlib::source_catalog();
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact, &catalog, OptimizationPass::NumericMatrixArithmetic,
            ).unwrap();
            let m = native.descriptor().metadata();
            let recipe = (0..m.plan.blocks().len()).find_map(|s| m.numeric_binary.epilogue(s)).unwrap();
            let index = recipe.product_index().unwrap();
            let product = recipe.finite(index).unwrap().0;
            let scale = recipe.finite(index + 1).unwrap().0;
            assert!(product < scale);
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            let args = |a: f64, b: f64, scale: f64| {
                inputs(&artifact, &[
                    ("a", bits_matrix(&[a.to_bits()], [1, 1])),
                    ("b", bits_matrix(&[b.to_bits()], [1, 1])),
                    ("scale", Data::F64(F64Bits::from_f64(scale))),
                ], &memory)
            };
            let good = args(2.0, 3.0, 0.5);
            for (bad, expected) in [
                (args(f64::MAX, 2.0, 0.5), product),
                (args(f64::MAX, 1.0, 2.0), scale),
            ] {
                checked_inputs::arithmetic_and_retry(
                    &artifact, &ordinary, &native, &good, &bad, &memory, |counts| {
                        // A virtual view replays the original transpose first.
                        // The independently proved suffix then cancels as well.
                        let mut attempts = vec![recipe.entry as usize];
                        if recipe.transposed_left() {
                            attempts.push(recipe.nodes[index].site as usize);
                        }
                        assert_eq!(counts.product_cancellations, attempts);
                        assert!(counts.helpers.keys().any(|&(site, _)| site == u64::from(expected)));
                        if expected == product {
                            assert!(!counts.helpers.keys().any(|&(site, _)| site == u64::from(scale)));
                        }
                    },
                );
            }
            for word in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let invalid = args(word, 2.0, 0.5);
                checked_inputs::reject_and_retry(&artifact, &native, &good, &invalid, &memory);
            }
            drop(good);
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
        }
    }
}

#[test]
fn numeric_product_epilogues_source_graphs() {
    for source in [
        "(a<[f64]> ** b<[f64]>) * scale<f64>\n",
        "alpha<f64> * (a<[f64]> ** b<[f64]>) + beta<f64> * c<[f64]>\n",
    ] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let m = jit.descriptor().metadata();
            let candidates = (0..m.plan.blocks().len())
                .filter_map(|site| m.numeric_binary.epilogue(site))
                .collect::<Vec<_>>();
            eprintln!("SOURCE {source} RECIPES {candidates:?}");
            if candidates.is_empty() {
                for (site, block) in m.plan.blocks().iter().enumerate() {
                    eprintln!("{site}: {block:?}");
                }
            }
            assert_eq!(candidates.len(), 1);
            assert_eq!(
                m.numeric_binary.epilogue_arguments(),
                candidates[0].scalars.len()
            );
            let object = crate::native_artifact::emit_program_object(
                &artifact,
                &mech_stdlib::source_catalog(),
            )
            .unwrap();
            assert_eq!(
                object.metadata()["compiled_product_epilogues"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
        }
    }
}
#[test]
fn numeric_product_epilogues_optimization_source_graphs() {
    for name in ["gemm", "2mm", "mvt"] {
        let source = std::fs::read_to_string(format!(
            "{}/tests/fixtures/polybench/{name}.mec",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        for artifact in artifacts(&source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let m = jit.descriptor().metadata();
            let candidates = (0..m.plan.blocks().len())
                .filter_map(|site| m.numeric_binary.epilogue(site))
                .collect::<Vec<_>>();
            eprintln!("OPTIMIZATION {name} RECIPES {candidates:?}");
            assert!(!candidates.is_empty(), "{name}");
        }
    }
}
fn bits_matrix(words: &[u64], shape: [u64; 2]) -> Data {
    Data::Matrix(
        (0..shape[0] * shape[1])
            .map(|at| {
                Data::F64(mech_core::snapshot::F64Bits::from_bits(
                    words[at as usize % words.len()],
                ))
            })
            .collect(),
    )
}
fn output_data(values: &[Option<Value>]) -> Vec<Data> {
    values
        .iter()
        .map(|v| v.as_ref().unwrap().canonical_data_draft().unwrap())
        .collect()
}
const EXPRESSION: &str = "alpha<f64> * (a<[f64]> ** b<[f64]>) + beta<f64> * c<[f64]>\n";
#[test]
fn numeric_product_epilogues_decline_escaping_products_extra_products_and_unavailable_sources() {
    for (source, has_broadcast) in [
        ("p := a<[f64]> ** b<[f64]>\n(p, p * scale<f64>)\n", false),
        ("p := a<[f64]> ** b<[f64]>\n(p * scale<f64>, p * other<f64>)\n", false),
        ("(a<[f64]> ** b<[f64]>) ** c<[f64]>\n", false),
        ("+> stats\np := a<[f64]> ** b<[f64]>\np + stats/sum/row(c<[f64]>)\n", true),
    ] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let m = jit.descriptor().metadata();
            let regions: Vec<_> = (0..m.plan.blocks().len())
                .filter_map(|site| m.numeric_binary.epilogue(site))
                .collect();
            assert_eq!(regions.len(), usize::from(has_broadcast), "{source}");
            for region in regions {
                // The product is an already-published matrix operand of a
                // later broadcast. Its producer stays outside that region.
                assert!(region.product_index().is_none());
                assert!(region.reduction_broadcast().is_some());
            }
        }
    }
}
#[test]
fn numeric_product_epilogues_ordered_bits_broadcasts_empty_axes_actual_banks_fees_and_restored_loans()
 {
    use crate::native_artifact::codegen::options::OptimizationPass;
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(EXPRESSION) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let materialized = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::ProductEpilogues,
        )
        .unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let m = native.descriptor().metadata();
        let recipe = (0..m.plan.blocks().len())
            .find_map(|s| m.numeric_binary.epilogue(s))
            .unwrap();
        assert_eq!(recipe.nodes.len(), 4);
        let words = [
            0.0f64.to_bits(),
            (-0.0f64).to_bits(),
            1.25f64.to_bits(),
            (-0.5f64).to_bits(),
            1,
            0x0010000000000000,
        ];
        for (left, right, extra) in [
            ([2, 3], [3, 5], [2, 5]),
            ([2, 3], [3, 5], [1, 5]),
            ([2, 3], [3, 5], [2, 1]),
            ([2, 3], [3, 5], [1, 1]),
            ([4, 3], [3, 8], [4, 8]),
            ([5, 7], [7, 9], [1, 9]),
            ([6, 2], [2, 16], [6, 1]),
            ([7, 1], [1, 17], [1, 1]),
            ([3, 0], [0, 9], [3, 9]),
            ([0, 3], [3, 9], [0, 9]),
            ([1, 3], [3, 1], [1, 1]),
            ([3, 0], [0, 5], [3, 5]),
            ([0, 3], [3, 5], [0, 5]),
            ([0, 3], [3, 5], [1, 5]),
            ([0, 3], [3, 5], [1, 1]),
            ([2, 3], [3, 0], [2, 1]),
            ([2, 3], [3, 0], [2, 0]),
        ] {
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("a", bits_matrix(&words, left), &left),
                    ("b", bits_matrix(&words, right), &right),
                    ("c", bits_matrix(&words, extra), &extra),
                    (
                        "alpha",
                        Data::F64(mech_core::snapshot::F64Bits::from_f64(-0.75)),
                        &[],
                    ),
                    (
                        "beta",
                        Data::F64(mech_core::snapshot::F64Bits::from_f64(1.25)),
                        &[],
                    ),
                ],
            );
            let aliases = args.clone();
            let before = contents(&args);
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut expected = vec![None; artifact.outputs().len()];
            ordinary
                .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                .unwrap();
            let expected_data = output_data(&expected);
            drop(expected);
            for restored in [false, true] {
                for _ in 0..3 {
                    let mut reference = vec![None; artifact.outputs().len()];
                    let (reference_report, reference_counts) = observe::run(
                        &materialized,
                        &args,
                        &mut reference,
                        mode.execution(),
                        &memory,
                    );
                    let reference_report = reference_report.unwrap();
                    let mut output = vec![None; artifact.outputs().len()];
                    let (report, counts) = if restored {
                        observe::run_restored(
                            &native,
                            &args,
                            &mut output,
                            mode.execution(),
                            &memory,
                        )
                    } else {
                        observe::run(&native, &args, &mut output, mode.execution(), &memory)
                    };
                    let report = report.unwrap();
                    assert_eq!(
                        output_data(&output),
                        expected_data,
                        "{left:?}/{right:?}/{extra:?}"
                    );
                    assert_eq!(output_data(&reference), expected_data);
                    assert_eq!(
                        counts.product_epilogues,
                        vec![(
                            recipe.entry as usize,
                            4,
                            (left[0] * right[1]) as usize,
                            false
                        )],
                        "helpers {:?}",
                        counts.helpers
                    );
                    for step in recipe.steps.iter().skip(1) {
                        assert!(
                            reference_counts
                                .admission_callbacks
                                .get(&u64::from(step.site()))
                                .copied()
                                .unwrap_or(0)
                                > 0
                        );
                        assert_eq!(
                            counts
                                .admission_callbacks
                                .get(&u64::from(step.site()))
                                .copied()
                                .unwrap_or(0),
                            0
                        );
                    }
                    assert_eq!(
                        report.visits + recipe.steps.len() as u64 - 1,
                        reference_report.visits
                    );
                    assert!(
                        report.work >= reference_report.work,
                        "source work decreased"
                    );
                    assert!(report.comparison_work >= reference_report.comparison_work);
                    let mut comparable = reference_report;
                    comparable.work = report.work;
                    comparable.comparison_work = report.comparison_work;
                    comparable.visits = report.visits;
                    assert_eq!(report, comparable);
                    assert_eq!(contents(&args), before);
                    assert_eq!(contents(&aliases), before);
                    drop((output, reference));
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                }
            }
            drop((args, aliases));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
fn gemm_args(
    artifact: &ProgramArtifact,
    memory: &ManagedMemoryBudget,
    left: [u64; 2],
    right: [u64; 2],
    extra: [u64; 2],
    words: &[u64],
    alpha: f64,
    beta: f64,
) -> Vec<Value> {
    numeric_maps::typed_arguments(
        artifact,
        memory,
        &[
            ("a", bits_matrix(words, left), &left),
            ("b", bits_matrix(words, right), &right),
            ("c", bits_matrix(words, extra), &extra),
            (
                "alpha",
                Data::F64(mech_core::snapshot::F64Bits::from_f64(alpha)),
                &[],
            ),
            (
                "beta",
                Data::F64(mech_core::snapshot::F64Bits::from_f64(beta)),
                &[],
            ),
        ],
    )
}
#[test]
fn numeric_product_epilogues_nonfinite_bits_final_division_fixed_shapes_atomic_errors_and_expansion()
 {
    use crate::native_artifact::codegen::options::OptimizationPass;
    let catalog = mech_stdlib::source_catalog();
    for (source, rows, columns) in [
        (EXPRESSION, 2, 5),
        (EXPRESSION, 5, 9),
        ("alpha<f64> * (a<[f64]:2,3> ** b<[f64]:3,5>) + beta<f64> * c<[f64]:2,5>\n", 2, 5),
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
                vec![1.0e308f64.to_bits()],
                vec![f64::INFINITY.to_bits(), 0, (-0.0f64).to_bits()],
                vec![0x7ff8000000000042, 0x7ff0000000000031, 0xfff8000000000074],
            ] {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = gemm_args(
                    &artifact, &memory, [rows, 3], [3, columns], [rows, columns], &words, 0.0, 0.0,
                );
                let aliases = args.clone();
                let before = contents(&args);
                let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let mut expected = vec![None; artifact.outputs().len()];
                ordinary
                    .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                    .unwrap();
                let expected_data = output_data(&expected);
                drop(expected);
                for restored in [false, true] {
                    let mut output = vec![None; artifact.outputs().len()];
                    let (result, counts) = if restored {
                        observe::run_restored(
                            &native,
                            &args,
                            &mut output,
                            mode.execution(),
                            &memory,
                        )
                    } else {
                        observe::run(&native, &args, &mut output, mode.execution(), &memory)
                    };
                    result.unwrap();
                    assert_eq!(output_data(&output), expected_data);
                    assert!(counts.product_epilogues.len() <= 1);
                    drop(output);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        baseline
                    );
                }
                assert_eq!(contents(&aliases), before);
                drop((aliases, args));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
    for artifact in artifacts("(a<[f64]> ** b<[f64]>) / scale<f64>\n") {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        for word in [0u64, 1.0f64.to_bits(), (-0.0f64).to_bits()] {
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("a", bits_matrix(&[word], [2, 1]), &[2, 1]),
                    ("b", bits_matrix(&[1.0f64.to_bits()], [1, 3]), &[1, 3]),
                    (
                        "scale",
                        Data::F64(mech_core::snapshot::F64Bits::from_f64(0.0)),
                        &[],
                    ),
                ],
            );
            let mut a = vec![None; artifact.outputs().len()];
            let mut b = a.clone();
            let (r, counts) =
                observe::run_restored(&native, &args, &mut a, mode.execution(), &memory);
            r.unwrap();
            ordinary
                .evaluate_into(&args, &mut b, mode.execution(), &memory)
                .unwrap();
            assert_eq!(output_data(&a), output_data(&b));
            assert_eq!(counts.product_epilogues.len(), 1);
            drop((a, b, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
    for artifact in artifacts(EXPRESSION) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let materialized = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::ProductEpilogues,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let words = [1.25f64.to_bits(), (-2.0f64).to_bits()];
        let good = gemm_args(&artifact, &memory, [2, 3], [3, 5], [2, 5], &words, 1.5, 1.2);
        let mut prior = vec![None; artifact.outputs().len()];
        native
            .evaluate_into(&good, &mut prior, mode.execution(), &memory)
            .unwrap();
        for (left, right, extra, success) in [
            ([2, 3], [4, 5], [2, 5], false),
            ([2, 3], [3, 5], [3, 5], false),
            ([1, 3], [3, 5], [2, 5], true),
        ] {
            let args = gemm_args(&artifact, &memory, left, right, extra, &words, 1.5, 1.2);
            let before = contents(&args);
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for restored in [false, true] {
                let mut output = prior.clone();
                let mut reference = prior.clone();
                let (a, counts) = if restored {
                    observe::run_restored(&native, &args, &mut output, mode.execution(), &memory)
                } else {
                    observe::run(&native, &args, &mut output, mode.execution(), &memory)
                };
                let b =
                    materialized.evaluate_into(&args, &mut reference, mode.execution(), &memory);
                assert_eq!(a.is_ok(), success);
                assert_eq!(b.is_ok(), success);
                assert!(counts.product_epilogues.is_empty());
                if success {
                    assert_eq!(output_data(&output), output_data(&reference));
                } else {
                    assert_eq!(
                        format!("{:?}", a.unwrap_err()),
                        format!("{:?}", b.unwrap_err())
                    );
                    assert!(output.iter().zip(&prior).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                }
                drop((output, reference));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
            assert_eq!(contents(&args), before);
            drop(args);
        }
        let mut retry = prior.clone();
        let (r, counts) =
            observe::run_restored(&native, &good, &mut retry, mode.execution(), &memory);
        r.unwrap();
        assert_eq!(counts.product_epilogues.len(), 1);
        drop((retry, prior, good));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
#[test]
fn numeric_product_epilogues_finite_caps_spent_comparison_physical_denials_cleanup_and_retry() {
    use crate::native_artifact::codegen::options::OptimizationPass;
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(EXPRESSION) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let materialized = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::ProductEpilogues,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let args = gemm_args(
            &artifact,
            &memory,
            [2, 3],
            [3, 5],
            [2, 5],
            &[1.25f64.to_bits(), (-2.0f64).to_bits()],
            1.5,
            1.2,
        );
        let aliases = args.clone();
        let before = contents(&args);
        let mut prior = vec![None; artifact.outputs().len()];
        let full = native
            .evaluate_into(&args, &mut prior, mode.execution(), &memory)
            .unwrap();
        let baseline = (memory.used_bytes(), memory.retained_nodes());
        for case in 0..19 {
            let mut policy = mode.execution();
            match case {
                0 => policy.library.max_output_elements = None,
                1 => policy.library.max_output_elements = Some(0),
                2 => policy.library.max_output_bytes = None,
                3 => policy.library.max_output_bytes = Some(0),
                4 => policy.library.max_temporary_bytes = None,
                5 => policy.library.max_temporary_bytes = Some(0),
                6 => policy.library.max_cloned_bytes = None,
                7 => policy.library.max_cloned_bytes = Some(0),
                8 => policy.library.max_retained_nodes = None,
                9 => policy.library.max_retained_nodes = Some(0),
                10 => policy.library.max_compute_work = None,
                11 => policy.library.max_compute_work = Some(0),
                12 => policy.library.max_comparison_work = None,
                13 => policy.library.max_comparison_work = Some(0),
                14 => policy.library.max_scalar_instructions = None,
                15 => policy.library.max_transfer_bytes = None,
                16 => policy.library.max_storage_buffer_bytes = None,
                17 => policy.library.max_storage_bindings = None,
                _ => policy.execution.max_work = 1,
            }
            for restored in [false, true] {
                let mut output = prior.clone();
                let mut reference = prior.clone();
                let (a, _) = if restored {
                    observe::run_restored(&native, &args, &mut output, policy, &memory)
                } else {
                    observe::run(&native, &args, &mut output, policy, &memory)
                };
                let b = materialized.evaluate_into(&args, &mut reference, policy, &memory);
                assert_eq!(a.is_ok(), b.is_ok(), "cap{case} {a:?}/{b:?}");
                if a.is_err() {
                    assert!(output.iter().zip(&prior).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                } else {
                    assert_eq!(output_data(&output), output_data(&prior));
                }
                drop((output, reference));
                assert_eq!((memory.used_bytes(), memory.retained_nodes()), baseline);
            }
        }
        // An empty final domain does not erase the original nonempty
        // broadcast producer's source resource demand.
        for (left, right, extra, cap) in [
            ([0, 3], [3, 5], [1, 5], 0),
            ([2, 3], [3, 0], [2, 1], 1),
            ([0, 3], [3, 5], [1, 1], 0),
        ] {
            let empty = gemm_args(
                &artifact,
                &memory,
                left,
                right,
                extra,
                &[1.25f64.to_bits()],
                1.5,
                1.2,
            );
            let mut valid = vec![None; artifact.outputs().len()];
            let (r, counts) = observe::run(&native, &empty, &mut valid, mode.execution(), &memory);
            r.unwrap();
            assert_eq!(counts.product_epilogues.len(), 1);
            let empty_baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut bounded = mode.execution();
            bounded.library.max_output_elements = Some(cap);
            for restored in [false, true] {
                let mut output = valid.clone();
                let mut reference = valid.clone();
                let (a, counts) = if restored {
                    observe::run_restored(&native, &empty, &mut output, bounded, &memory)
                } else {
                    observe::run(&native, &empty, &mut output, bounded, &memory)
                };
                let b = materialized.evaluate_into(&empty, &mut reference, bounded, &memory);
                assert!(
                    a.is_err() && b.is_err(),
                    "logical producer {extra:?}, cap{cap}: {a:?}/{b:?}"
                );
                assert!(counts.product_epilogues.is_empty());
                assert!(output.iter().zip(&valid).all(|(a, b)| {
                    a.as_ref()
                        .unwrap()
                        .shares_frozen_storage(b.as_ref().unwrap())
                }));
                drop((output, reference));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    empty_baseline
                );
            }
            drop((valid, empty));
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), baseline);
        }
        let mut spent = mode.execution();
        spent.library.max_comparison_work = Some(full.comparison_work - 1);
        let mut output = prior.clone();
        let (r, counts) = observe::run(&native, &args, &mut output, spent, &memory);
        r.unwrap();
        assert!(counts.product_epilogues.is_empty());
        assert_eq!(output_data(&output), output_data(&prior));
        drop(output);
        for restored in [false, true] {
            for dimension in ["bytes", "nodes"] {
                let allowances: &[u64] = if dimension == "bytes" {
                    &[
                        0,
                        4096,
                        65536,
                        1_048_576,
                        16_777_216,
                        64_000_000,
                        1_000_000_000_000,
                    ]
                } else {
                    &[0, 16, 256, 4096, 65536, 1_000_000_000]
                };
                let mut denied = 0;
                let mut succeeded = 0;
                for &allowance in allowances {
                    let bounded = if dimension == "bytes" {
                        memory.with_limits(baseline.0 + allowance, memory.limit_nodes())
                    } else {
                        memory.with_limits(memory.limit_bytes(), baseline.1 + allowance)
                    };
                    let mut output = prior.clone();
                    let (r, _) = if restored {
                        observe::run_restored(
                            &native,
                            &args,
                            &mut output,
                            mode.execution(),
                            &bounded,
                        )
                    } else {
                        observe::run(&native, &args, &mut output, mode.execution(), &bounded)
                    };
                    if r.is_ok() {
                        succeeded += 1;
                        assert_eq!(output_data(&output), output_data(&prior));
                    } else {
                        denied += 1;
                        assert!(output.iter().zip(&prior).all(|(a, b)| {
                            a.as_ref()
                                .unwrap()
                                .shares_frozen_storage(b.as_ref().unwrap())
                        }));
                    }
                    drop(output);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_nodes()),
                        baseline,
                        "{dimension} {allowance}"
                    );
                    assert_eq!(contents(&args), before);
                }
                assert!(
                    denied > 0 && succeeded > 0,
                    "{dimension}: denied{denied}, succeeded{succeeded}"
                );
            }
        }
        let mut output = prior.clone();
        let (r, counts) =
            observe::run_restored(&native, &args, &mut output, mode.execution(), &memory);
        r.unwrap();
        assert_eq!(counts.product_epilogues.len(), 1);
        drop(output);
        assert_eq!(contents(&aliases), before);
        drop((args, aliases, prior));
        assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
    }
}
mod loan_checks {
    use super::*;
    use crate::native_artifact::program::protocol::abi::{Frame, Helper, NumericProductFrame};
    use std::{cell::Cell, ffi::c_void};
    thread_local! {static ORIGINAL:Cell<Option<Helper>>=const{Cell::new(None)};static CASE:Cell<u8>=const{Cell::new(0)};static CHECKED:Cell<u64>=const{Cell::new(0)};}
    unsafe extern "C" fn helper(
        context: *mut c_void,
        mut site: u64,
        op: u64,
        mut a: u64,
        mut b: u64,
        mut c: u64,
        out: *mut u64,
    ) -> u64 {
        let case = CASE.with(Cell::get);
        if op == GlobalHelper::NumericProductPrepare.raw() && case == 19 {
            a ^= 1;
        }
        if op == GlobalHelper::NumericProductFinish.raw() {
            CHECKED.with(|n| n.set(n.get() + 1));
            if case == 1 {
                a = 1;
            }
            if case == 2 {
                b += 1;
            }
            if case == 16 {
                site += 1;
            }
            if case == 17 {
                c = 2;
            }
            if case == 21 {
                c = 1;
            }
            if (3..=11).contains(&case) || case == 20 {
                // Arithmetic has completed. Generated code never observes the
                // forged pointer/geometry/word; only sealed finish checks do.
                let frame = unsafe { &mut *(a as *mut NumericProductFrame) };
                match case {
                    3 => frame.product.output ^= 1,
                    4 => frame.product.left ^= 1,
                    5 => frame.product.right ^= 1,
                    6 => frame.product.count += 1,
                    7 => frame.product.columns += 1,
                    8 => frame.product.inner += 1,
                    9 => frame.leaves[2].scalar ^= 1,
                    10 => frame.leaves[4].pointer ^= 1,
                    11 => frame.leaves[4].mode = 4,
                    20 => frame.leaves[7].pointer ^= 1,
                    _ => unreachable!(),
                }
            }
            let invocation = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
            match case {
                12 => invocation.state.control.visits += 1,
                13 => invocation.state.control.current = Some(u32::MAX),
                14 => invocation.state.consumed = true,
                15 => invocation.state.control.previous = None,
                18 => {
                    let visits = invocation.state.control.visits;
                    assert!(invocation.visit(site).is_err());
                    assert!(
                        invocation
                            .helper(site, GlobalHelper::Move.raw(), [0; 3])
                            .is_err()
                    );
                    assert_eq!(invocation.state.control.visits, visits);
                }
                _ => {}
            }
        }
        unsafe { ORIGINAL.with(Cell::get).unwrap()(context, site, op, a, b, c, out) }
    }
    #[test]
    fn numeric_product_epilogues_reject_forged_loans_epochs_context_interleaving_and_retry() {
        let catalog = mech_stdlib::source_catalog();
        for artifact in artifacts(EXPRESSION) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let args = gemm_args(
                &artifact,
                &memory,
                [2, 3],
                [3, 5],
                [2, 5],
                &[1.25f64.to_bits(), (-2.0f64).to_bits()],
                1.5,
                1.2,
            );
            let aliases = args.clone();
            let before = contents(&args);
            let mut prior = vec![None; artifact.outputs().len()];
            jit.evaluate_into(&args, &mut prior, mode.execution(), &memory)
                .unwrap();
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for case in 0..=21 {
                CASE.with(|v| v.set(case));
                CHECKED.with(|v| v.set(0));
                let mut output = prior.clone();
                let entry = jit.test_checked_entry();
                let result = execute(
                    jit.descriptor(),
                    |raw: *mut Frame| unsafe {
                        let old = (*raw).helper;
                        ORIGINAL.with(|v| v.set(Some(old)));
                        (*raw).helper = helper;
                        let status = entry(raw);
                        (*raw).helper = old;
                        ORIGINAL.with(|v| v.set(None));
                        status
                    },
                    &args,
                    &mut output,
                    mode.execution(),
                    &memory,
                );
                assert_eq!(
                    result.is_ok(),
                    case == 0 || case == 18,
                    "case{case}: {result:?}"
                );
                assert_eq!(CHECKED.with(Cell::get), u64::from(case != 19));
                if result.is_err() {
                    assert!(output.iter().zip(&prior).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                } else {
                    assert_eq!(output_data(&output), output_data(&prior));
                }
                drop(output);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
                let mut retry = prior.clone();
                let (result, counts) =
                    observe::run_restored(&jit, &args, &mut retry, mode.execution(), &memory);
                result.unwrap();
                assert_eq!(counts.product_epilogues.len(), 1);
                drop(retry);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
                assert_eq!(contents(&args), before);
            }
            assert_eq!(contents(&aliases), before);
            drop((prior, args, aliases));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
fn corrupt_product_operand(value: &mut serde_json::Value) -> bool {
    match value {
        serde_json::Value::Object(fields) => {
            if let Some(operands) = fields
                .get_mut("LibraryCall")
                .and_then(|c| c.get_mut("operands"))
                .and_then(|v| v.as_array_mut())
                && operands.len() == 2
            {
                operands[0] = (u32::MAX as u64).into();
                return true;
            }
            fields.values_mut().any(corrupt_product_operand)
        }
        serde_json::Value::Array(values) => values.iter_mut().any(corrupt_product_operand),
        _ => false,
    }
}
#[test]
fn numeric_product_epilogues_rederive_private_recipes_and_scalar_capacity_from_genuine_images() {
    let catalog = mech_stdlib::source_catalog();
    let source =
        "alpha<f64> * (a<[f64]> ** b<[f64]>) + beta<f64> * c<[f64]> + gamma<f64> * d<[f64]>\n";
    for artifact in artifacts(source) {
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let m = jit.descriptor().metadata();
        let original = (0..m.plan.blocks().len())
            .filter_map(|s| m.numeric_binary.epilogue(s).cloned())
            .collect::<Vec<_>>();
        assert_eq!(original.len(), 1);
        assert_eq!(m.numeric_binary.epilogue_arguments(), 3);
        assert_eq!(m.max_library_inputs, 3);
        let encoded = jit.descriptor().encode_build_owned_image().unwrap();
        let image: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        for wire in [
            encoded.clone(),
            crate::native_artifact::program::image::packing::pack(&encoded).unwrap(),
        ] {
            // SAFETY: genuine metadata from this checked JIT, no invented entry.
            let decoded =
                unsafe { NativeProgramDescriptor::decode_build_owned_image(&wire, &catalog) }
                    .unwrap();
            assert_eq!(decoded.encode_build_owned_image().unwrap(), encoded);
            let d = decoded.metadata();
            assert_eq!(
                (0..d.plan.blocks().len())
                    .filter_map(|s| d.numeric_binary.epilogue(s).cloned())
                    .collect::<Vec<_>>(),
                original
            );
        }
        let mut identity = image.clone();
        let byte = identity["descriptor"]["identity"][0].as_u64().unwrap();
        identity["descriptor"]["identity"][0] = ((byte + 1) % 256).into();
        // SAFETY: confined metadata-only inspection. The unsafe decoder trusts
        // caller provenance; this changed descriptor is never executed/bound.
        let decoded = unsafe {
            NativeProgramDescriptor::decode_build_owned_image(
                &serde_json::to_vec(&identity).unwrap(),
                &catalog,
            )
        }
        .unwrap();
        let d = decoded.metadata();
        assert_eq!(
            (0..d.plan.blocks().len())
                .filter_map(|s| d.numeric_binary.epilogue(s).cloned())
                .collect::<Vec<_>>(),
            original
        );
        for which in 0..4 {
            let mut changed = image.clone();
            match which {
                0 => {
                    changed["descriptor"]["numeric_product_epilogues"] =
                        serde_json::json!({"owns_source":true,"fees_paid":true})
                }
                1 => {
                    assert!(corrupt_product_operand(&mut changed));
                }
                2 => changed["descriptor"]["plan"] = serde_json::Value::Null,
                _ => changed["descriptor"]["max_library_inputs"] = 2.into(),
            }
            let bytes = serde_json::to_vec(&changed).unwrap();
            for wire in [
                bytes.clone(),
                crate::native_artifact::program::image::packing::pack(&bytes).unwrap(),
            ] {
                // SAFETY: wire-only negative decode; no candidate execution.
                assert!(
                    unsafe { NativeProgramDescriptor::decode_build_owned_image(&wire, &catalog) }
                        .is_err(),
                    "forgery{which}"
                );
            }
        }
    }
}

#[test]
fn numeric_product_epilogues_consumed_inputs_keep_nan_payloads_and_empty_coverage() {
    use crate::native_artifact::codegen::options::OptimizationPass;
    use mech_core::snapshot::F64Bits;
    let catalog = mech_stdlib::source_catalog();
    for (source, transposed) in [
        ("a<[f64]> ** b<[f64]> + c<[f64]>\n", false),
        ("a<[f64]>' ** b<[f64]> + c<[f64]>\n", true),
    ] {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            for (logical_a, b, c) in [
                ([3, 2], [2, 5], [3, 5]),
                ([3, 2], [2, 5], [1, 5]),
                ([3, 2], [2, 5], [3, 1]),
                ([3, 2], [2, 5], [1, 1]),
                ([0, 2], [2, 5], [0, 5]),
                ([3, 0], [0, 5], [3, 5]),
                ([3, 2], [2, 0], [3, 0]),
            ] {
                let a = if transposed {
                    [logical_a[1], logical_a[0]]
                } else {
                    logical_a
                };
                let shapes = [a, b, c];
                let covered = logical_a[0] != 0 && logical_a[1] != 0 && b[1] != 0;
                let cells = shapes.map(|axes| (axes[0] * axes[1]) as usize);
                let mut scenarios = vec![None];
                for (input, &count) in cells.iter().enumerate() {
                    scenarios.extend((0..count).map(|at| Some((input, at))));
                }
                for bad in scenarios {
                    let mode = NativeProgramLimitMode::NoLimits;
                    let memory = mode.memory_budget();
                    let data = std::array::from_fn::<_, 3, _>(|input| {
                        Data::Matrix(
                            (0..cells[input])
                                .map(|at| {
                                    let word = if bad == Some((input, at)) {
                                        [
                                            0x7ff8_0000_0000_0042,
                                            0x7ff0_0000_0000_0031,
                                            0xfff8_0000_0000_0074,
                                        ][at % 3]
                                    } else {
                                        (1.0 + at as f64 / 16.0).to_bits()
                                    };
                                    Data::F64(F64Bits::from_bits(word))
                                })
                                .collect(),
                        )
                    });
                    let args = numeric_maps::typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            ("a", data[0].clone(), &a),
                            ("b", data[1].clone(), &b),
                            ("c", data[2].clone(), &c),
                        ],
                    );
                    let before = contents(&args);
                    let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                    let mut expected = vec![None; artifact.outputs().len()];
                    ordinary
                        .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                        .unwrap();
                    let expected_data = output_data(&expected);
                    drop(expected);
                    for restored in [false, true] {
                        let mut actual = vec![None; artifact.outputs().len()];
                        let (result, counts) = if restored {
                            observe::run_restored(
                                &native,
                                &args,
                                &mut actual,
                                mode.execution(),
                                &memory,
                            )
                        } else {
                            observe::run(&native, &args, &mut actual, mode.execution(), &memory)
                        };
                        result.unwrap();
                        assert_eq!(
                            output_data(&actual),
                            expected_data,
                            "{transposed}/{shapes:?}/{bad:?}"
                        );
                        assert!(!counts.product_input_validation.is_empty());
                        assert!(
                            counts
                                .product_input_validation
                                .iter()
                                .all(|&(_, _, guarded)| guarded == covered)
                        );
                        if covered {
                            // A cancelled virtual-transpose prefix replays the
                            // transpose, then its independently proved product
                            // suffix can also attempt and cancel. Each attempt
                            // must cover its complete admitted input banks.
                            let attempts = 1 + usize::from(transposed && bad.is_some());
                            assert_eq!(
                                counts
                                    .product_input_validation
                                    .iter()
                                    .map(|&(_, n, _)| n)
                                    .sum::<usize>(),
                                cells.iter().sum::<usize>() * attempts,
                            );
                            assert_eq!(
                                counts.product_epilogues.len(),
                                attempts,
                                "{transposed}/{shapes:?}/{bad:?}/{restored}"
                            );
                            assert_eq!(
                                counts.product_cancellations.len(),
                                usize::from(bad.is_some()) * attempts,
                            );
                        } else {
                            assert!(counts.product_cancellations.is_empty());
                        }
                        drop(actual);
                        assert_eq!(
                            (memory.used_bytes(), memory.retained_snapshot_nodes()),
                            baseline
                        );
                    }
                    assert_eq!(contents(&args), before);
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
fn numeric_product_epilogues_coverage_inventory_rejects_orphan_inputs_and_other_operations() {
    use crate::native_artifact::program::prepare::{
        numeric_binary::Kind, numeric_product_epilogues::guardable_product_inputs,
    };
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts("a<[f64]> ** b<[f64]> + c<[f64]>\n") {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let m = native.descriptor().metadata();
        let recipe = (0..m.plan.blocks().len())
            .find_map(|site| m.numeric_binary.epilogue(site))
            .unwrap();
        assert_ne!(recipe.input_validation, crate::native_artifact::program::prepare::numeric_product_epilogues::InputValidation::Scan);
        assert!(guardable_product_inputs(
            &recipe.nodes,
            recipe.external.len()
        ));
        assert!(!guardable_product_inputs(
            &recipe.nodes,
            recipe.external.len() + 1
        ));
        // Mutated descriptive metadata is never executed or used for a loan.
        let mut other = recipe.nodes.clone();
        other.last_mut().unwrap().kind = Kind::Sum {
            axis: 0,
            input: [None; 2],
        };
        assert!(!guardable_product_inputs(&other, recipe.external.len()));
    }
}

#[test]
fn numeric_product_epilogues_input_validation_classifies_guards_and_keeps_final_infinity() {
    use crate::native_artifact::{
        codegen::options::OptimizationPass,
        program::prepare::numeric_product_epilogues::InputValidation as I,
    };
    use mech_core::snapshot::F64Bits;
    let catalog = mech_stdlib::source_catalog();
    for (source, expected) in [
        (
            "a<[f64]> ** b<[f64]> + c<[f64]>\n",
            I::ConsumedWithFinalNanGuard,
        ),
        (EXPRESSION, I::Consumed),
        ("(a<[f64]> ** b<[f64]>) * scale<f64>\n", I::Consumed),
        ("a<[f64]>' ** b<[f64]>\n", I::Consumed),
        ("+> stats\nstats/sum/row(a<[f64]> * a)\n", I::Scan),
    ] {
        for artifact in artifacts(source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let m = native.descriptor().metadata();
            let recipe = (0..m.plan.blocks().len())
                .find_map(|site| m.numeric_binary.epilogue(site))
                .unwrap();
            assert_eq!(recipe.input_validation, expected, "{source}");
            if expected != I::ConsumedWithFinalNanGuard {
                continue;
            }
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            for infinity in [f64::INFINITY, f64::NEG_INFINITY] {
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("a", bits_matrix(&[1.0f64.to_bits()], [3, 2]), &[3, 2]),
                        ("b", bits_matrix(&[1.0f64.to_bits()], [2, 5]), &[2, 5]),
                        (
                            "c",
                            Data::Matrix(
                                vec![Data::F64(F64Bits::from_f64(infinity)); 15].into_boxed_slice(),
                            ),
                            &[3, 5],
                        ),
                    ],
                );
                let mut expected = vec![None; artifact.outputs().len()];
                ordinary
                    .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                    .unwrap();
                let expected_data = output_data(&expected);
                drop(expected);
                for restored in [false, true] {
                    let mut actual = vec![None; artifact.outputs().len()];
                    let (result, counts) = if restored {
                        observe::run_restored(
                            &native,
                            &args,
                            &mut actual,
                            mode.execution(),
                            &memory,
                        )
                    } else {
                        observe::run(&native, &args, &mut actual, mode.execution(), &memory)
                    };
                    result.unwrap();
                    assert_eq!(output_data(&actual), expected_data);
                    assert_eq!(counts.product_epilogues.len(), 1);
                    assert!(counts.product_cancellations.is_empty());
                    assert!(
                        counts
                            .product_input_validation
                            .iter()
                            .all(|&(_, _, covered)| covered)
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
}

#[path = "numeric_product_chains.rs"]
mod chains;

#[path = "numeric_product_tiles.rs"]
mod tiles;

#[test]
fn numeric_product_epilogues_fixed_geometry_uses_live_fees_and_rederives_on_restore() {
    use crate::native_artifact::program::prepare::numeric_product_epilogues::MAX_INPUTS;
    use mech_core::{DimensionExpr, SchemaBody};
    let catalog = mech_stdlib::source_catalog();
    let fixed = "p := a<[f64]:2,3> ** b<[f64]:3,2>\ns := c<[f64]:2,2>\np + s\n";
    let dynamic = "p := a<[f64]> ** b<[f64]>\ns := c<[f64]>\np + s\n";
    for (source, eligible) in [(fixed, true), (dynamic, false)] {
        for artifact in artifacts(source) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            for m in [jit.descriptor().metadata(), restored.metadata()] {
                let (site, recipe) = (0..m.plan.blocks().len())
                    .find_map(|s| Some((s, m.numeric_binary.epilogue(s)?)))
                    .unwrap();
                assert_eq!(m.product_geometries.contains_fixed(site, None), eligible);
                if eligible {
                    let mut axes = [[1usize; 2]; MAX_INPUTS];
                    for (at, &id) in recipe.external.iter().enumerate() {
                        let schema = m.plan.values()[id.get() as usize].definition();
                        if let SchemaBody::Matrix { dimensions, .. } = schema.body() {
                            let [DimensionExpr::Constant(r), DimensionExpr::Constant(c)] =
                                dimensions.as_ref()
                            else {
                                unreachable!()
                            };
                            axes[at] = [*r as usize, *c as usize];
                        }
                    }
                    for bytes in [[0; MAX_INPUTS], [37; MAX_INPUTS], [u64::MAX; MAX_INPUTS]] {
                        assert_eq!(
                            m.product_geometry(site, None, recipe, axes, bytes),
                            m.derive_product_geometry(recipe, axes, bytes, true)
                        );
                    }
                }
            }
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let one = [1.0f64.to_bits()];
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("a", bits_matrix(&one, [2, 3]), &[2, 3]),
                    ("b", bits_matrix(&one, [3, 2]), &[3, 2]),
                    ("c", bits_matrix(&one, [2, 2]), &[2, 2]),
                ],
            );
            let before = contents(&args);
            let mut expected_report = None;
            for decoded in [false, true] {
                let mut out = vec![None; artifact.outputs().len()];
                let (result, counts) = if decoded {
                    observe::run_restored(&jit, &args, &mut out, mode.execution(), &memory)
                } else {
                    observe::run(&jit, &args, &mut out, mode.execution(), &memory)
                };
                let report = result.unwrap();
                assert_eq!(counts.product_epilogues.len(), 1);
                assert_eq!(
                    output_data(&out),
                    vec![bits_matrix(&[4.0f64.to_bits()], [2, 2])]
                );
                if let Some(previous) = &expected_report {
                    assert_eq!(&report, previous);
                }
                expected_report = Some(report);
            }
            assert_eq!(contents(&args), before);
        }
    }
}

#[test]
fn numeric_product_epilogues_observed_geometry_uses_exact_axes_and_current_fees() {
    use crate::native_artifact::program::prepare::numeric_product_epilogues::MAX_INPUTS;
    let catalog = mech_stdlib::source_catalog();
    let source = "p := a<[f64]> ** b<[f64]>\ns := c<[f64]>\np + s\n";
    let mut first = [[1usize; 2]; MAX_INPUTS];
    first[..3].copy_from_slice(&[[2, 3], [3, 2], [2, 2]]);
    let mut other = first;
    other[..3].copy_from_slice(&[[4, 1], [1, 5], [4, 5]]);
    let mut invalid = first;
    invalid[1][0] = 4;
    for artifact in artifacts(source) {
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
        for m in [jit.descriptor().metadata(), restored.metadata()] {
            let (site, recipe) = (0..m.plan.blocks().len())
                .find_map(|s| Some((s, m.numeric_binary.epilogue(s)?)))
                .unwrap();
            assert_eq!(recipe.external.len(), 3);
            let observed = || m.product_geometries.observed_axes(site, None);
            assert_eq!(observed(), None);
            assert!(m.product_geometry(site, None, recipe, invalid, [0; MAX_INPUTS]).is_none());
            assert_eq!(observed(), None);
            for present in [first, first, other, first, invalid] {
                for bytes in [[0; MAX_INPUTS], [37; MAX_INPUTS], [u64::MAX; MAX_INPUTS]] {
                    let actual = m.product_geometry(site, None, recipe, present, bytes);
                    let expected = m.derive_product_geometry(recipe, present, bytes, true);
                    if bytes[0] == 0 && present != invalid {
                        assert!(expected.is_some());
                    }
                    assert_eq!(actual, expected);
                    assert_eq!(observed(), Some(first));
                }
            }
        }
    }
}


#[test]
fn numeric_product_epilogues_private_scalar_operand_replays_and_restores() {
    use crate::native_artifact::codegen::options::OptimizationPass;
    use crate::native_artifact::program::prepare::numeric_product_epilogues::Step;
    use mech_core::snapshot::F64Bits;
    let catalog = mech_stdlib::source_catalog();
    let mode = NativeProgramLimitMode::NoLimits;
    for expression in ["(a ** b) / (s - 1.0)", "(a' ** b) / (s - 1.0)"] {
        let source =
            format!("a := left<[f64]>\nb := right<[f64]>\ns := scale<f64>\n{expression}\n");
        for artifact in artifacts(&source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let ordinary = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::NumericMatrixArithmetic,
            )
            .unwrap();
            let metadata = native.descriptor().metadata();
            let recipe = (0..metadata.plan.blocks().len())
                .filter_map(|site| metadata.numeric_binary.epilogue(site))
                .find(|r| {
                    r.transposed_left() == expression.contains('\'')
                        && r.steps
                            .iter()
                            .any(|s| matches!(s, Step::ScalarOperand { .. }))
                })
                .unwrap();
            let memory = mode.memory_budget();
            for (rows, columns, scale, product_nan) in [
                (2, 3, 3.0f64, false),
                (0, 3, -1.0, false),
                (3, 0, -1.0, false),
                (2, 3, 1.0, false),
                (2, 3, f64::INFINITY, false),
                (2, 3, f64::from_bits(0x7ff8000000000042), false),
                (2, 3, -2.0, true),
                (2, 3, -0.0, false),
            ] {
                let left = if recipe.transposed_left() {
                    [2, rows]
                } else {
                    [rows, 2]
                };
                let right = [2, columns];
                let mut left_bits = [(-0.0f64).to_bits(), 2.25f64.to_bits(), (-3.0f64).to_bits()];
                if product_nan {
                    left_bits[1] = 0x7ff80000000000b7;
                }
                let args = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("left", bits_matrix(&left_bits, left), &left),
                        (
                            "right",
                            bits_matrix(&[0.0f64.to_bits(), 1.25f64.to_bits()], right),
                            &right,
                        ),
                        ("scale", Data::F64(F64Bits::from_f64(scale)), &[]),
                    ],
                );
                let mut expected = vec![None; artifact.outputs().len()];
                ordinary
                    .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                    .unwrap();
                for restored in [false, true] {
                    let run = if restored {
                        observe::run_restored
                    } else {
                        observe::run
                    };
                    let mut out = expected.clone();
                    let before = contents(&args);
                    let mut denied = mode.execution();
                    denied.execution.max_work = 0;
                    assert!(run(&native, &args, &mut out, denied, &memory).0.is_err());
                    assert!(out.iter().zip(&expected).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                    let (report, counts) = run(&native, &args, &mut out, mode.execution(), &memory);
                    report.unwrap();
                    assert_eq!(output_data(&out), output_data(&expected));
                    assert_eq!(contents(&args), before);
                    if !product_nan
                        && scale.is_finite()
                        && scale != 1.0
                        && rows != 0
                        && columns != 0
                    {
                        assert!(counts.product_epilogues.contains(&(
                            recipe.entry as usize,
                            recipe.nodes.len(),
                            (rows * columns) as usize,
                            false
                        )));
                        let mut capped = mode.execution();
                        capped.library.max_scalar_instructions = Some(0);
                        let (fallback, counts) = run(&native, &args, &mut out, capped, &memory);
                        fallback.unwrap();
                        assert!(
                            !counts
                                .product_epilogues
                                .iter()
                                .any(|r| r.0 == recipe.entry as usize)
                        );
                        assert_eq!(output_data(&out), output_data(&expected));
                    }
                }
                drop((expected, args));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
}

#[test]
fn numeric_product_epilogues_private_scalar_operand_requires_closed_uses() {
    use crate::native_artifact::program::prepare::numeric_product_epilogues::Step;
    let catalog = mech_stdlib::source_catalog();
    for tail in ["(p / d, d)", "(p / d, p)", "p / (d + 1.0)"] {
        let source = format!("p := a<[f64]> ** b<[f64]>\nd := scale<f64> - 1.0\n{tail}\n");
        for artifact in artifacts(&source) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let m = native.descriptor().metadata();
            assert!(
                (0..m.plan.blocks().len())
                    .filter_map(|i| m.numeric_binary.epilogue(i))
                    .all(|r| r
                        .steps
                        .iter()
                        .all(|s| !matches!(s, Step::ScalarOperand { .. }))),
                "{tail}"
            );
        }
    }
}
