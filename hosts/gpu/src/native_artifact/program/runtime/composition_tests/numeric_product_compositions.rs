//! Source-closed two-product regions, actual private banks and exact replay.
use super::numeric_product_epilogues::{bits_matrix, output_data};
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
fn numeric_product_compositions_source_graphs_and_escaping_or_intervening_declines() {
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
                .filter(|r| r.composition().is_some())
                .collect::<Vec<_>>();
            assert_eq!(chains.len(), 1, "{source}");
            let recipe = chains[0];
            assert_eq!(recipe.nodes.len(), 3);
            assert_eq!(recipe.composition().unwrap().stages[0].product, 1);
            assert_eq!(recipe.composition().unwrap().stages[1].product, 2);
            assert!(recipe.transposed_left());
            assert!(recipe.scalars.is_empty());
            assert_eq!(recipe.input_validation,
                crate::native_artifact::program::prepare::numeric_product_epilogues::InputValidation::Consumed);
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
    // An escaping transpose remains materialized, while the two inner products
    // can still form a composition over that materialized immutable input.
    for artifact in artifacts("v := x<[f64]>'\nt := y<[f64]> ** z<[f64]>\n(v, v ** t)\n") {
        let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let m = jit.descriptor().metadata();
        let chains = (0..m.plan.blocks().len())
            .filter_map(|s| m.numeric_binary.epilogue(s))
            .filter(|r| r.composition().is_some())
            .collect::<Vec<_>>();
        assert_eq!(chains.len(), 1);
        assert!(!chains[0].transposed_left());
    }
    for source in [
        "v := x<[f64]>'\nt := y<[f64]> ** z<[f64]>\n(t, v ** t)\n",
        "x<[f64]>' ** y<[f64]>\n",
    ] {
        for artifact in artifacts(source) {
            let jit = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let m = jit.descriptor().metadata();
            assert!(
                !(0..m.plan.blocks().len())
                    .filter_map(|s| m.numeric_binary.epilogue(s))
                    .any(|r| r.composition().is_some()),
                "{source}"
            );
        }
    }
}
#[test]
fn numeric_product_compositions_ordered_banks_fees_empty_axes_aliases_and_restored_helpers() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(CHAIN) {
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
            .filter(|r| r.composition().is_some())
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
                    assert!(counts.product_cancellations.is_empty());
                    assert_eq!(counts.product_input_validation.len(), 3);
                    assert!(counts.product_input_validation.iter().all(|row| {
                        row.2
                            == [rows, columns, inner, outputs]
                                .iter()
                                .all(|&axis| axis != 0)
                    }));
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
fn numeric_product_compositions_nan_payloads_nonfinite_cancellation_and_shape_error_order() {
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
                        assert_eq!(
                            format!("{:?}", actual.unwrap_err()),
                            format!("{:?}", reference.as_ref().unwrap_err())
                        );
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
            assert!(counts.product_cancellations.is_empty());
            drop((output, expected, args));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
        // A finite producer can overflow to infinity, then 0 * infinity
        // produces NaN in the consumer. Replay must preserve the exact result
        // or first source error, and discard the partially written bank.
        let words = [
            &[0.0f64.to_bits()][..],
            &[f64::MAX.to_bits()][..],
            &[2.0f64.to_bits()][..],
        ];
        let args = arguments(&artifact, &memory, [[3, 2], [3, 4], [4, 5]], words);
        let mut expected = vec![None; artifact.outputs().len()];
        let reference = ordinary.evaluate_into(&args, &mut expected, mode.execution(), &memory);
        let mut output = vec![None; artifact.outputs().len()];
        let (actual, counts) =
            observe::run_restored(&native, &args, &mut output, mode.execution(), &memory);
        assert!(!counts.product_cancellations.is_empty());
        match (actual, reference) {
            (Ok(_), Ok(_)) => assert_eq!(output_data(&output), output_data(&expected)),
            (Err(a), Err(b)) => {
                assert_eq!(format!("{a:?}"), format!("{b:?}"));
                assert!(output.iter().all(Option::is_none));
            }
            (a, b) => panic!("NaN replay mismatch: {a:?}/{b:?}"),
        }
        drop((output, expected, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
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
fn numeric_product_compositions_finite_caps_physical_denials_atomic_outputs_and_retry() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(CHAIN) {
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
fn numeric_product_compositions_rederive_genuine_images_and_reject_added_authority() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(CHAIN) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let m = native.descriptor().metadata();
        let expected = (0..m.plan.blocks().len())
            .filter_map(|s| m.numeric_binary.epilogue(s).cloned())
            .collect::<Vec<_>>();
        assert_eq!(expected.len(), 1);
        assert!(expected[0].composition().is_some());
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
        image["descriptor"]["numeric_product_compositions"] =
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
            let first = unsafe { &mut *(frame.product.left_mode as *mut NumericProductFrame) };
            assert_ne!(first.product.output, first.product.left);
            assert_ne!(first.product.output, first.product.right);
            assert_ne!(first.product.output, frame.product.output);
            assert_eq!(first.product.output, frame.product.right);
            let invocation = unsafe { &mut *context.cast::<Invocation<'_, '_, '_>>() };
            let descriptor = invocation.descriptor;
            let recipe = descriptor
                .metadata()
                .numeric_binary
                .epilogue(site as usize)
                .unwrap();
            assert!(recipe.composition().is_some());
            // No intermediate canonical result was created even after both
            // kernels completed. There was no helper between the stages.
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
                13 => first.product.count ^= 1,
                14 => first.leaves[0].pointer ^= 1,
                15 => first.product.output ^= 1,
                16 => frame.product.left_mode ^= 1,
                _ => unreachable!(),
            }
        }
        unsafe { ORIGINAL.with(Cell::get).unwrap()(context, site, op, a, b, c, out) }
    }
    #[test]
    fn numeric_product_compositions_sealed_stages_have_no_intermediate_values_reject_tampering_and_retry()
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
            for case in 0..=16 {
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

#[test]
fn numeric_product_compositions_second_shape_has_two_epilogues_and_one_publication() {
    let catalog = mech_stdlib::source_catalog();
    let source = "p := alpha<f64> * (a<[f64]> ** b<[f64]>)\np ** c<[f64]> + beta<f64> * d<[f64]>\n";
    for artifact in artifacts(source) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let m = native.descriptor().metadata();
        let recipe = (0..m.plan.blocks().len())
            .filter_map(|site| m.numeric_binary.epilogue(site))
            .find(|r| r.composition().is_some())
            .expect("two epilogue stages share a contract");
        let stages = recipe.composition().unwrap().stages;
        assert_eq!(stages[0].product, 0);
        assert_eq!(stages[0].end, 2);
        assert_eq!(stages[1].product, 2);
        assert_eq!(stages[1].end, 5);
        assert_eq!(recipe.external.len(), 6);
        assert!(stages.iter().all(|s| !s.transposed_left));
        let words = [
            1.25f64.to_bits(),
            (-0.0f64).to_bits(),
            1,
            (-0.5f64).to_bits(),
        ];
        for [rows, inner, middle, columns] in [
            [5, 3, 7, 3],
            [2, 4, 3, 5],
            [1, 1, 1, 1],
            [0, 3, 4, 5],
            [3, 0, 4, 5],
            [3, 5, 0, 7],
            [3, 5, 4, 0],
        ] {
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let shapes = [
                [rows, inner],
                [inner, middle],
                [middle, columns],
                [rows, columns],
            ];
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("a", bits_matrix(&words, shapes[0]), &shapes[0]),
                    ("b", bits_matrix(&words, shapes[1]), &shapes[1]),
                    ("c", bits_matrix(&words, shapes[2]), &shapes[2]),
                    ("d", bits_matrix(&words, shapes[3]), &shapes[3]),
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
            let before = contents(&args);
            let baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let mut expected = vec![None; artifact.outputs().len()];
            ordinary
                .evaluate_into(&args, &mut expected, mode.execution(), &memory)
                .unwrap();
            let data = output_data(&expected);
            drop(expected);
            for restored in [false, true] {
                let mut output = vec![None; artifact.outputs().len()];
                let (result, counts) = if restored {
                    observe::run_restored(&native, &args, &mut output, mode.execution(), &memory)
                } else {
                    observe::run(&native, &args, &mut output, mode.execution(), &memory)
                };
                result.unwrap();
                assert_eq!(output_data(&output), data, "{shapes:?}");
                assert_eq!(
                    counts.product_epilogues,
                    vec![(recipe.entry as usize, 5, (rows * columns) as usize, false)]
                );
                assert!(counts.product_cancellations.is_empty());
                assert_eq!(counts.product_input_validation.len(), 4);
                assert!(counts.product_input_validation.iter().all(
                    |row| row.2 == [rows, inner, middle, columns].iter().all(|&axis| axis != 0)
                ));
                assert_eq!(contents(&args), before);
                drop(output);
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

#[test]
fn numeric_product_compositions_stage_local_unary_domains_and_pass_ownership() {
    let catalog = mech_stdlib::source_catalog();
    let source = "+> math\np := math/sqrt(y<[f64]> ** z<[f64]>)\nx<[f64]> ** p\n";
    for artifact in artifacts(source) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let ordinary = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::NumericMatrixArithmetic,
        )
        .unwrap();
        let no_product = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::ProductEpilogues,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        // Producer 5x7 and consumer 2x7: unary domain must be 5x7.
        let shapes = [[2, 5], [5, 3], [3, 7]];
        let words = [1.0f64.to_bits(), 4.0f64.to_bits()];
        let args = arguments(&artifact, &memory, shapes, [&words; 3]);
        let mut expected = vec![None; artifact.outputs().len()];
        ordinary
            .evaluate_into(&args, &mut expected, mode.execution(), &memory)
            .unwrap();
        let mut actual = vec![None; artifact.outputs().len()];
        let (result, counts) =
            observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory);
        result.unwrap();
        assert_eq!(output_data(&actual), output_data(&expected));
        assert_eq!(counts.product_epilogues.len(), 1);
        assert_eq!(counts.product_epilogues[0].1, 3);
        let mut fallback = vec![None; artifact.outputs().len()];
        let (result, counts) =
            observe::run_restored(&no_product, &args, &mut fallback, mode.execution(), &memory);
        result.unwrap();
        assert_eq!(output_data(&fallback), output_data(&expected));
        assert!(counts.product_epilogues.is_empty());
        drop((actual, expected, fallback, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
    // The same 1x3 input is broadcast in the 2x3 producer and exact in
    // the 1x3 consumer; the two frame mode tables must remain independent.
    let source = "+> math\np := math/sqrt((y<[f64]> ** z<[f64]>) + q<[f64]>)\nx<[f64]> ** p + q\n";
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
        let words = [1.0f64.to_bits(), 4.0f64.to_bits(), 9.0f64.to_bits()];
        let [x, y, z, q] = [[1, 2], [2, 4], [4, 3], [1, 3]];
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("x", bits_matrix(&words, x), &x),
                ("y", bits_matrix(&words, y), &y),
                ("z", bits_matrix(&words, z), &z),
                ("q", bits_matrix(&words, q), &q),
            ],
        );
        let mut expected = vec![None; artifact.outputs().len()];
        ordinary
            .evaluate_into(&args, &mut expected, mode.execution(), &memory)
            .unwrap();
        let mut actual = vec![None; artifact.outputs().len()];
        let (result, counts) =
            observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory);
        result.unwrap();
        assert_eq!(output_data(&actual), output_data(&expected));
        assert_eq!(counts.product_epilogues.len(), 1);
        assert_eq!(counts.product_epilogues[0].1, 5);
        drop((actual, expected, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
    // The composition pass owns a view included in a two-product region.
    for artifact in artifacts(CHAIN) {
        let native = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::TransposeProductEpilogues,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let words = [1.0f64.to_bits(), 2.0f64.to_bits()];
        let args = arguments(&artifact, &memory, [[3, 2], [3, 4], [4, 5]], [&words; 3]);
        let mut output = vec![None; artifact.outputs().len()];
        let (result, counts) =
            observe::run_restored(&native, &args, &mut output, mode.execution(), &memory);
        result.unwrap();
        assert_eq!(counts.product_epilogues.len(), 1);
        assert_eq!(counts.product_epilogues[0].1, 3);
        drop((output, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}

#[test]
fn numeric_product_compositions_two_epilogues_nan_replays_exactly() {
    let catalog = mech_stdlib::source_catalog();
    let source = "p := alpha<f64> * (a<[f64]> ** b<[f64]>)\np ** c<[f64]> + beta<f64> * d<[f64]>\n";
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
        let dims = [1, 1];
        let good = [1.0f64.to_bits()];
        let bad = [0x7ff800000000cafe];
        let args = numeric_maps::typed_arguments(
            &artifact,
            &memory,
            &[
                ("a", bits_matrix(&good, dims), &dims),
                ("b", bits_matrix(&good, dims), &dims),
                ("c", bits_matrix(&good, dims), &dims),
                ("d", bits_matrix(&bad, dims), &dims),
                (
                    "alpha",
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(1.0)),
                    &[],
                ),
                (
                    "beta",
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(1.0)),
                    &[],
                ),
            ],
        );
        let mut expected = vec![None; artifact.outputs().len()];
        let reference = ordinary.evaluate_into(&args, &mut expected, mode.execution(), &memory);
        let mut actual = vec![None; artifact.outputs().len()];
        let (result, counts) =
            observe::run_restored(&native, &args, &mut actual, mode.execution(), &memory);
        assert!(!counts.product_cancellations.is_empty());
        match (result, reference) {
            (Ok(_), Ok(_)) => assert_eq!(output_data(&actual), output_data(&expected)),
            (Err(a), Err(b)) => {
                assert_eq!(format!("{a:?}"), format!("{b:?}"));
                assert!(actual.iter().all(Option::is_none));
            }
            (a, b) => panic!("2mm NaN replay mismatch: {a:?}/{b:?}"),
        }
        drop((actual, expected, args));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
