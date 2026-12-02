//! Source-closed streamed products, input-backed leaves, ordered cells and exact replay.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
const CHAIN: &str = "x<[f64]>' ** (y<[f64]> ** z<[f64]>)\n";
fn arguments(
    artifact: &ProgramArtifact,
    memory: &ManagedMemoryBudget,
    shapes: [[u64; 2]; 3],
    words: [&[u64]; 3],
) -> Vec<Value> {
    numeric_maps::typed_arguments(
        artifact,
        memory,
        &[
            ("x", bits_matrix(words[0], shapes[0]), &shapes[0]),
            ("y", bits_matrix(words[1], shapes[1]), &shapes[1]),
            ("z", bits_matrix(words[2], shapes[2]), &shapes[2]),
        ],
    )
}
fn scalar_oracle(shapes: [[u64; 2]; 3], words: &[u64]) -> Data {
    let [[rows, columns], [_, inner], [_, outputs]] = shapes;
    let mut first = vec![0.0f64; (rows * outputs) as usize];
    for row in 0..rows {
        for column in 0..outputs {
            let mut sum = 0.0f64;
            for k in 0..inner {
                let a = f64::from_bits(words[((row * inner + k) as usize) % words.len()]);
                let z = f64::from_bits(words[((k * outputs + column) as usize) % words.len()]);
                let term = std::hint::black_box(a * z);
                sum = std::hint::black_box(sum + term);
            }
            first[(row * outputs + column) as usize] = sum;
        }
    }
    let mut output =
        vec![Data::F64(mech_core::snapshot::F64Bits::from_bits(0)); (columns * outputs) as usize];
    if outputs != 0 {
        for row in 0..columns {
            for column in 0..outputs {
                let mut sum = 0.0f64;
                for k in 0..rows {
                    let x = f64::from_bits(words[((k * columns + row) as usize) % words.len()]);
                    let term = std::hint::black_box(x * first[(k * outputs + column) as usize]);
                    sum = std::hint::black_box(sum + term);
                }
                output[(row * outputs + column) as usize] =
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(sum));
            }
        }
    }
    Data::Matrix(output.into_boxed_slice())
}
#[test]
fn numeric_product_chains_source_graphs_and_escaping_or_intervening_declines() {
    let catalog = mech_stdlib::source_catalog();
    for source in [
        CHAIN,
        "v := x<[f64]>'\nt := y<[f64]> ** z<[f64]>\nv ** t\n",
        "a := x<[f64]>\na' ** (a ** z<[f64]>)\n",
        "x<[f64]:3,2>' ** (y<[f64]:3,4> ** z<[f64]:4,5>)\n",
    ] {
        for artifact in artifacts(source) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let m = jit.descriptor().metadata();
            let chains = (0..m.plan.blocks().len())
                .filter_map(|s| m.numeric_binary.epilogue(s))
                .filter(|r| r.chain_roots().is_some())
                .collect::<Vec<_>>();
            assert_eq!(chains.len(), 1, "{source}");
            let recipe = chains[0];
            assert_eq!(recipe.nodes.len(), 3);
            assert_eq!(recipe.product_index(), Some(2));
            assert!(recipe.transposed_left());
            assert!(recipe.scalars.is_empty());
            assert_eq!(recipe.input_validation,
                crate::native_artifact::program::prepare::numeric_product_epilogues::InputValidation::Consumed);
            let mut altered = recipe.clone();
            altered.nodes[2].inputs.swap(0, 1);
            assert!(altered.chain_roots().is_none());
            let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            assert_eq!(
                object.metadata()["compiled_product_epilogues"]
                    .as_array()
                    .unwrap()
                    .len(),
                1
            );
        }
    }
    for source in [
        "v := x<[f64]>'\nt := y<[f64]> ** z<[f64]>\n(v, v ** t)\n",
        "v := x<[f64]>'\nt := y<[f64]> ** z<[f64]>\n(t, v ** t)\n",
        "x<[f64]>' ** ((y<[f64]> ** z<[f64]>) * scale<f64>)\n",
        "x<[f64]>' ** ((y<[f64]> ** z<[f64]>) ** w<[f64]>)\n",
        "(x<[f64]> ** y<[f64]>) ** z<[f64]>\n",
        "x<[f64]>' ** y<[f64]>\n",
    ] {
        for artifact in artifacts(source) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let m = jit.descriptor().metadata();
            assert!(
                !(0..m.plan.blocks().len())
                    .filter_map(|s| m.numeric_binary.epilogue(s))
                    .any(|r| r.chain_roots().is_some()),
                "{source}"
            );
        }
    }
}
#[test]
fn numeric_product_chains_shared_input_coverage() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/polybench");
    let suite: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("cases.json")).unwrap()).unwrap();
    let case = suite["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "atax")
        .unwrap();
    let source = std::fs::read_to_string(root.join("atax.mec")).unwrap();
    let input = |name: &str| {
        let value = &case["inputs"][name];
        let cells = value["values"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v.as_f64().unwrap())))
            .collect();
        let shape: Vec<u64> = value["shape"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap())
            .collect();
        (Data::Matrix(cells), shape)
    };
    let (a, a_shape) = input("A");
    let (x, x_shape) = input("x");
    for artifact in artifacts(&source) {
        let native =
            JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[("A", a.clone(), &a_shape), ("x", x.clone(), &x_shape)],
        );
        for restored in [false, true] {
            let mut out = vec![None; artifact.outputs().len()];
            let (result, counts) = if restored {
                observe::run_restored(&native, &args, &mut out, mode.execution(), &memory)
            } else {
                observe::run(&native, &args, &mut out, mode.execution(), &memory)
            };
            result.unwrap();
            let mut covered = counts
                .product_input_validation
                .iter()
                .map(|&(_, cells, guarded)| {
                    assert!(guarded);
                    cells
                })
                .collect::<Vec<_>>();
            covered.sort_unstable();
            assert_eq!(covered, [42, 1596]);
            assert!(counts.product_cancellations.is_empty());
            let Data::Matrix(cells) = output_data(&out).pop().unwrap() else {
                panic!("expected a matrix")
            };
            let expected = case["expected"].as_array().unwrap();
            assert_eq!(cells.len(), expected.len());
            for (value, reference) in cells.iter().zip(expected) {
                let Data::F64(bits) = value else {
                    panic!("expected F64")
                };
                let reference = reference.as_f64().unwrap();
                assert!((bits.to_f64() - reference).abs() <= 1e-9 + 1e-10 * reference.abs());
            }
        }
    }
}
#[test]
fn numeric_product_chains_unread_nan_and_checked_tail_replay() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(CHAIN) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let m = native.descriptor().metadata();
        let entry = (0..m.plan.blocks().len())
            .find(|&s| {
                m.numeric_binary
                    .epilogue(s)
                    .is_some_and(|c| c.chain_roots().is_some())
            })
            .unwrap();
        for (rows, cols, inner, outputs) in [
            (3, 5, 4, 3),
            (3, 5, 4, 1),
            (3, 0, 4, 3),
            (3, 5, 4, 0),
            (0, 5, 4, 3),
            (3, 5, 0, 3),
        ] {
            let shapes = [[rows, cols], [rows, inner], [inner, outputs]];
            let positive = [rows, cols, inner, outputs].into_iter().all(|n| n > 0);
            for bank in 0..3 {
                let mut data = shapes.map(|[r, c]| vec![1.0f64.to_bits(); (r * c) as usize]);
                let Some(last) = data[bank].last_mut() else {
                    continue;
                };
                *last = 0x7ff8_0000_0000_3701 + bank as u64;
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = arguments(
                    &artifact,
                    &memory,
                    shapes,
                    data.each_ref().map(|v| v.as_slice()),
                );
                let mut reference = vec![None; artifact.outputs().len()];
                let expected =
                    ordinary.evaluate_into(&args, &mut reference, mode.execution(), &memory);
                for restored in [false, true] {
                    let mut output = vec![None; artifact.outputs().len()];
                    let (actual, counts) = if restored {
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
                    assert_eq!(
                        actual.as_ref().err().map(|e| format!("{e:?}")),
                        expected.as_ref().err().map(|e| format!("{e:?}"))
                    );
                    if actual.is_ok() {
                        assert_eq!(output_data(&output), output_data(&reference));
                    } else {
                        assert!(output.iter().all(Option::is_none));
                    }
                    let mut observed = counts
                        .product_input_validation
                        .iter()
                        .filter(|&&(site, _, _)| site == entry)
                        .peekable();
                    assert!(observed.peek().is_some());
                    assert!(observed.all(|&(_, _, guarded)| guarded == positive));
                    assert_eq!(counts.product_cancellations.contains(&entry), positive);
                }
            }
        }
    }
}
#[test]
fn numeric_product_chains_ordered_banks_fees_empty_axes_aliases_and_restored_helpers() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(CHAIN) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let materialized = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::TransposeProductEpilogues,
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
            .filter(|r| r.chain_roots().is_some())
            .unwrap();
        let words = [
            1.0f64.to_bits(),
            (-0.0f64).to_bits(),
            1,
            1e16f64.to_bits(),
            (-1e16f64).to_bits(),
            2.5f64.to_bits(),
            (-0.5f64).to_bits(),
        ];
        for (rows, columns, inner, outputs) in [
            (3, 5, 4, 3),
            (5, 3, 7, 1),
            (5, 8, 7, 1),
            (5, 9, 7, 1),
            (5, 15, 7, 1),
            (5, 16, 7, 1),
            (1, 1, 1, 1),
            (2, 4, 3, 6),
            (0, 3, 4, 5),
            (3, 0, 4, 5),
            (3, 5, 0, 7),
            (3, 5, 4, 0),
            (0, u64::MAX, 0, 0),
        ] {
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let shapes = [[rows, columns], [rows, inner], [inner, outputs]];
            let args = arguments(&artifact, &memory, shapes, [&words; 3]);
            let aliases = args.clone();
            let before = contents(&args);
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut oracle = vec![None; artifact.outputs().len()];
            let ordinary_result =
                ordinary.evaluate_into(&args, &mut oracle, mode.execution(), &memory);
            let expected = if let Err(error) = ordinary_result {
                // The ordinary resident layout has u32 axes. A legal empty
                // u64 shape can exceed that backend's representable domain.
                // Keep this case: require the preexisting materialized native
                // path AND the independent ordered oracle to agree with the
                // new region. No source shape/error assertion is skipped.
                assert_eq!(shapes, [[0, u64::MAX], [0, 0], [0, 0]]);
                assert!(
                    format!("{error:?}").contains("UnsupportedLayout"),
                    "{error:?}"
                );
                assert!(oracle.iter().all(Option::is_none));
                let mut materialized_oracle = vec![None; artifact.outputs().len()];
                materialized
                    .evaluate_into(&args, &mut materialized_oracle, mode.execution(), &memory)
                    .unwrap_or_else(|error| {
                        panic!("materialized native oracle {shapes:?}: {error:?}")
                    });
                let expected = output_data(&materialized_oracle);
                drop(materialized_oracle);
                expected
            } else {
                output_data(&oracle)
            };
            drop(oracle);
            assert_eq!(expected.last().unwrap(), &scalar_oracle(shapes, &words));
            for restored in [false, true] {
                let mut reference = vec![None; artifact.outputs().len()];
                let (old, _) = observe::run(
                    &materialized,
                    &args,
                    &mut reference,
                    mode.execution(),
                    &memory,
                );
                let old = old.unwrap();
                let mut output = vec![None; artifact.outputs().len()];
                let (result, counts) = if restored {
                    observe::run_restored(&native, &args, &mut output, mode.execution(), &memory)
                } else {
                    observe::run(&native, &args, &mut output, mode.execution(), &memory)
                };
                let report = result.unwrap();
                assert_eq!(output_data(&output), expected, "{shapes:?}");
                assert_eq!(output_data(&reference), expected);
                {
                    assert_eq!(
                        counts.product_epilogues,
                        vec![(
                            recipe.entry as usize,
                            3,
                            (columns * outputs) as usize,
                            false
                        )],
                        "{shapes:?}: {:?}",
                        counts.helpers
                    );
                    let covered = [rows, columns, inner, outputs].into_iter().all(|n| n > 0);
                    let validation = &counts.product_input_validation;
                    assert_eq!(validation.len(), 3);
                    assert!(validation.iter().all(|&(site, _, guarded)| {
                        site == recipe.entry as usize && guarded == covered
                    }));
                    assert_eq!(
                        validation.iter().map(|&(_, cells, _)| cells).sum::<usize>(),
                        (rows * columns + rows * inner + inner * outputs) as usize
                    );
                    assert!(counts.product_cancellations.is_empty());
                    for step in recipe.steps.iter().skip(1) {
                        assert_eq!(
                            counts
                                .admission_callbacks
                                .get(&u64::from(step.site()))
                                .copied()
                                .unwrap_or(0),
                            0
                        );
                    }
                    assert_eq!(report.visits + recipe.steps.len() as u64 - 1, old.visits);
                    assert!(report.work >= old.work);
                    assert!(report.comparison_work >= old.comparison_work);
                    let mut comparable = old;
                    comparable.work = report.work;
                    comparable.comparison_work = report.comparison_work;
                    comparable.visits = report.visits;
                    assert_eq!(report, comparable);
                }
                assert_eq!(contents(&args), before);
                assert_eq!(contents(&aliases), before);
                drop((output, reference));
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
#[test]
fn numeric_product_chains_nan_payloads_nonfinite_cancellation_and_shape_error_order() {
    let catalog = mech_stdlib::source_catalog();
    let normal = [1.0f64.to_bits(), (-0.0f64).to_bits(), 1];
    for artifact in artifacts(CHAIN) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        for bad in [
            0x7ff800000000cafe,
            0xfff0000000000001,
            f64::INFINITY.to_bits(),
            f64::NEG_INFINITY.to_bits(),
            f64::MAX.to_bits(),
        ] {
            for which in 0..3 {
                let bad_words = [bad, 2.0f64.to_bits()];
                let mut words = [&normal[..]; 3];
                words[which] = &bad_words;
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let args = arguments(&artifact, &memory, [[3, 2], [3, 4], [4, 5]], words);
                let before = contents(&args);
                let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
                let mut expected = vec![None; artifact.outputs().len()];
                let reference =
                    ordinary.evaluate_into(&args, &mut expected, mode.execution(), &memory);
                for restored in [false, true] {
                    let mut output = vec![None; artifact.outputs().len()];
                    let (actual, _) = if restored {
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
                    assert_eq!(
                        actual.is_ok(),
                        reference.is_ok(),
                        "{which}/{bad:x}: {actual:?}/{reference:?}"
                    );
                    if actual.is_ok() {
                        assert_eq!(output_data(&output), output_data(&expected));
                    } else {
                        assert!(output.iter().all(Option::is_none));
                    }
                    drop(output);
                }
                drop(expected);
                assert_eq!(contents(&args), before);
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
        // A valid private producer with finite roots can itself overflow.
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        for words in [
            [
                &[1.0f64.to_bits()][..],
                &[f64::MAX.to_bits()][..],
                &[2.0f64.to_bits()][..],
            ],
            [
                &[f64::MAX.to_bits()][..],
                &[2.0f64.to_bits()][..],
                &[1.0f64.to_bits()][..],
            ],
        ] {
            let args = arguments(&artifact, &memory, [[3, 2], [3, 4], [4, 5]], words);
            let mut expected = vec![None; artifact.outputs().len()];
            ordinary
                .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                .unwrap();
            let mut output = vec![None; artifact.outputs().len()];
            let (result, counts) =
                observe::run_restored(&native, &args, &mut output, mode.execution(), &memory);
            result.unwrap();
            assert_eq!(output_data(&output), output_data(&expected));
            assert!(!counts.product_cancellations.is_empty());
            drop((output, expected, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
        for shapes in [[[3, 2], [4, 4], [4, 5]], [[3, 2], [3, 4], [5, 5]]] {
            let args = arguments(&artifact, &memory, shapes, [&normal; 3]);
            let mut expected = vec![None; artifact.outputs().len()];
            let reference = ordinary.evaluate_into(&args, &mut expected, mode.execution(), &memory);
            let mut actual = vec![None; artifact.outputs().len()];
            let (result, counts) =
                observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory);
            assert!(result.is_err() && reference.is_err());
            assert_eq!(
                format!("{:?}", result.unwrap_err()),
                format!("{:?}", reference.unwrap_err())
            );
            assert!(counts.product_epilogues.is_empty());
            assert!(actual.iter().all(Option::is_none));
            drop((actual, expected, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
#[test]
fn numeric_product_chains_finite_caps_physical_denials_atomic_outputs_and_retry() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(CHAIN) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let materialized = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::TransposeProductEpilogues,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let words = [1.25f64.to_bits(), (-2.0f64).to_bits()];
        let args = arguments(&artifact, &memory, [[3, 2], [3, 4], [4, 5]], [&words; 3]);
        let before = contents(&args);
        let mut prior = vec![None; artifact.outputs().len()];
        native
            .evaluate_into(&args, &mut prior, mode.execution(), &memory)
            .unwrap();
        let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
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
                let (actual, _) = if restored {
                    observe::run_restored(&native, &args, &mut output, policy, &memory)
                } else {
                    observe::run(&native, &args, &mut output, policy, &memory)
                };
                let old = materialized.evaluate_into(&args, &mut reference, policy, &memory);
                assert_eq!(actual.is_ok(), old.is_ok(), "cap{case}: {actual:?}/{old:?}");
                if actual.is_err() {
                    assert!(output.iter().zip(&prior).all(|(a, b)| {
                        a.as_ref()
                            .unwrap()
                            .shares_frozen_storage(b.as_ref().unwrap())
                    }));
                } else {
                    assert_eq!(output_data(&output), output_data(&prior));
                }
                drop((output, reference));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
        }
        for dimension in ["bytes", "nodes"] {
            let allowances: &[u64] = if dimension == "bytes" {
                &[0, 4096, 65536, 1_048_576, 64_000_000]
            } else {
                &[0, 16, 256, 4096, 65536]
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
                let (r, _) =
                    observe::run_restored(&native, &args, &mut output, mode.execution(), &bounded);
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
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
            assert!(
                denied > 0 && succeeded > 0,
                "{dimension}: {denied}/{succeeded}"
            );
        }
        let mut retry = prior.clone();
        let (result, counts) =
            observe::run_restored(&native, &args, &mut retry, mode.execution(), &memory);
        result.unwrap();
        assert_eq!(counts.product_epilogues.len(), 1);
        assert_eq!(contents(&args), before);
        drop((retry, prior, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
#[test]
fn numeric_product_chains_rederive_genuine_images_and_reject_added_authority() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(CHAIN) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let m = native.descriptor().metadata();
        let expected = (0..m.plan.blocks().len())
            .filter_map(|s| m.numeric_binary.epilogue(s).cloned())
            .collect::<Vec<_>>();
        assert_eq!(expected.len(), 1);
        assert!(expected[0].chain_roots().is_some());
        let encoded = native.descriptor().encode_build_owned_image().unwrap();
        for wire in [
            encoded.clone(),
            crate::native_artifact::program::image::packing::pack(&encoded).unwrap(),
        ] {
            // SAFETY: metadata from the actual checked artifact. No invented entry is bound.
            let decoded =
                unsafe { NativeProgramDescriptor::decode_build_owned_image(&wire, &catalog) }
                    .unwrap();
            let d = decoded.metadata();
            assert_eq!(
                (0..d.plan.blocks().len())
                    .filter_map(|s| d.numeric_binary.epilogue(s).cloned())
                    .collect::<Vec<_>>(),
                expected
            );
        }
        let mut image: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        image["descriptor"]["numeric_product_chains"] =
            serde_json::json!({"approved":true,"first_pointer":4096});
        // SAFETY: negative metadata-only decode; never executed or bound.
        assert!(
            unsafe {
                NativeProgramDescriptor::decode_build_owned_image(
                    &serde_json::to_vec(&image).unwrap(),
                    &catalog,
                )
            }
            .is_err()
        );
    }
}
mod sealed_stages {
    use super::*;
    use crate::native_artifact::program::protocol::abi::{Frame, Helper, NumericProductFrame};
    use std::{cell::Cell, ffi::c_void};
    thread_local! {
        static ORIGINAL: Cell<Option<Helper>> = const {Cell::new(None)};
        static CASE: Cell<u8> = const {Cell::new(0)};
        static FINISHED: Cell<u64> = const {Cell::new(0)};
    }
    unsafe extern "C" fn helper(
        context: *mut c_void,
        site: u64,
        op: u64,
        a: u64,
        mut b: u64,
        c: u64,
        out: *mut u64,
    ) -> u64 {
        if op == GlobalHelper::NumericProductFinish.raw() {
            FINISHED.with(|v| v.set(v.get() + 1));
            // SAFETY: exact runtime-owned frame issued to this checked entry.
            // Mutations occur after arithmetic, never before a generated load.
            let frame = unsafe { &mut *(a as *mut NumericProductFrame) };
            let invocation = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
            let descriptor = invocation.descriptor;
            let recipe = descriptor
                .metadata()
                .numeric_binary
                .epilogue(site as usize)
                .unwrap();
            let [view, lhs, rhs] = recipe.chain_roots().unwrap();
            assert_eq!(frame.product.left, frame.leaves[view].pointer);
            assert_eq!(frame.product.right, frame.leaves[rhs].pointer);
            assert_eq!([view, lhs, rhs].map(|i| frame.leaves[i].mode), [2, 4, 5]);
            for index in [view, lhs, rhs] {
                let input = invocation
                    .state
                    .arena
                    .native_entry_preview(
                        recipe.external[index].get(),
                        &invocation.state.control.work,
                    )
                    .unwrap()
                    .unwrap();
                let mech_core::ValueData::Matrix(matrix) = input.data() else {
                    panic!("expected matrix input")
                };
                let mech_core::snapshot::SequenceView::F64(bank) = matrix.elements() else {
                    panic!("expected packed F64 input")
                };
                assert_eq!(frame.leaves[index].pointer, bank.as_ptr() as u64);
                assert_ne!(frame.product.output, frame.leaves[index].pointer);
            }
            // Each issued leaf still points into the original immutable input.
            // Only the final output bank is private.
            for &value in &recipe.elided_values {
                assert!(
                    invocation
                        .state
                        .arena
                        .native_entry_preview(value, &invocation.state.control.work)
                        .unwrap()
                        .is_none()
                );
            }
            match CASE.with(Cell::get) {
                0 => {}
                1 => frame.leaves[0].pointer ^= 1,
                2 => frame.leaves[0].scalar ^= 1,
                3 => frame.leaves[0].mode ^= 1,
                4 => frame.leaves[1].pointer += 1,
                5 => frame.leaves[1].scalar += 1,
                6 => frame.leaves[1].mode += 1,
                7 => frame.leaves[2].pointer ^= 1,
                8 => frame.leaves[2].scalar ^= 1,
                9 => frame.leaves[2].mode ^= 1,
                10 => frame.leaves[3].pointer ^= 1,
                11 => frame.product.right ^= 1,
                12 => b += 1,
                _ => unreachable!(),
            }
        }
        unsafe { ORIGINAL.with(Cell::get).unwrap()(context, site, op, a, b, c, out) }
    }
    #[test]
    fn numeric_product_chains_sealed_stages_have_no_intermediate_values_reject_tampering_and_retry()
    {
        let catalog = mech_stdlib::source_catalog();
        for artifact in artifacts(CHAIN) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let words = [1.25f64.to_bits(), (-2.0f64).to_bits()];
            let args = arguments(&artifact, &memory, [[3, 2], [3, 4], [4, 5]], [&words; 3]);
            let before = contents(&args);
            let mut prior = vec![None; artifact.outputs().len()];
            jit.evaluate_into(&args, &mut prior, mode.execution(), &memory)
                .unwrap();
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for case in 0..=12 {
                CASE.with(|v| v.set(case));
                FINISHED.with(|v| v.set(0));
                let mut output = prior.clone();
                let entry = jit.test_checked_entry();
                let result = execute(
                    jit.descriptor(),
                    |raw: *mut Frame| unsafe {
                        let old = (*raw).helper;
                        ORIGINAL.with(|v| v.set(Some(old)));
                        (*raw).helper = helper;
                        let result = entry(raw);
                        (*raw).helper = old;
                        ORIGINAL.with(|v| v.set(None));
                        result
                    },
                    &args,
                    &mut output,
                    mode.execution(),
                    &memory,
                );
                assert_eq!(result.is_ok(), case == 0, "{case}: {result:?}");
                assert_eq!(FINISHED.with(Cell::get), 1);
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
                assert_eq!(contents(&args), before);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    baseline
                );
            }
            drop((prior, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
