//! Whole-phase lifetime checks,independent of publication instruction choices.
use super::numeric_masked_maps::{check_success, output_data};
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use crate::native_artifact::program::codegen::numeric_map_frontiers::Recipe;

fn records(value: &serde_json::Value, key: &str) -> Vec<serde_json::Value> {
    match value {
        serde_json::Value::Object(fields) => fields
            .iter()
            .flat_map(|(name, value)| {
                if name == key {
                    value.as_array().unwrap().clone()
                } else {
                    records(value, key)
                }
            })
            .collect(),
        serde_json::Value::Array(values) => values
            .iter()
            .flat_map(|value| records(value, key))
            .collect(),
        _ => Vec::new(),
    }
}
const SOURCE: &str = r#"#Forward(initial<[u64]:7,1>, bound<u64>, rounds<u64>, fail<u64>) => <[u64]:7,1>
  | :Start(data<[u64]:7,1>)
  | :Step(data<[u64]:7,1>,pass<u64>)
  | :Done(data<[u64]:7,1>).
#Forward(initial,bound,rounds,fail) -> :Start(initial)
  :Start(data) -> $SEED
  :Step(data,pass)
    | pass < rounds -> {
        next := [((i <= bound)? | true => data[i] + data[$INDEX] | false => data[i]) | i <- 1u64..=7u64]'
        probe := next[$PROBE]
        nextpass := pass + 1u64 + (probe - probe)
      } -> :Step(next,nextpass)
    | * -> :Done(data)
  :Done(data) => data.
data := input<[u64]:7,1>
answer := #Forward(data,bound<u64>,rounds<u64>,fail<u64>)
(answer,data)
"#;
fn source(seed: bool, inside: bool) -> String {
    SOURCE.replace("$SEED",if seed{"{\n    ~first := data\n    first[1u64] = data[1u64] + 1u64\n  } -> :Step(first,0u64)"}else{":Step(data,0u64)"})
        .replace("$INDEX",if inside{"((pass == fail)? | true => 0u64 | false => 8u64 - i)"}else{"8u64 - i"})
        .replace("$PROBE",if inside{"1u64"}else{"((pass == fail)? | true => 0u64 | false => 1u64)"})
}
fn arguments(
    artifact: &ProgramArtifact,
    memory: &mech_core::ManagedMemoryBudget,
    bound: u64,
    rounds: u64,
    fail: u64,
) -> Vec<Value> {
    super::numeric_maps::typed_arguments(
        artifact,
        memory,
        &[
            (
                "input",
                Data::Matrix((1u64..=7).map(Data::U64).collect()),
                &[7, 1],
            ),
            ("bound", Data::U64(bound), &[]),
            ("rounds", Data::U64(rounds), &[]),
            ("fail", Data::U64(fail), &[]),
        ],
    )
}
#[test]
fn map_frontiers_source_proofs_bind_interval_maps_and_both_owner_factories() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(&source(false, false)) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let metadata = native.descriptor().metadata();
        assert!(
            metadata
                .closed_tails
                .regions
                .iter()
                .any(|r| Recipe::derive(r, &metadata.plan).is_some())
        );
        let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
        assert!(!records(&object.metadata(), "frontier_map_results").is_empty());
        let old = crate::native_artifact::program::compiler::emit_program_object_for_test(
            &artifact,
            &catalog,
            OptimizationPass::IdentityFrontierBanks,
        )
        .unwrap();
        assert!(records(&old.metadata(), "frontier_map_results").is_empty());
    }
    for text in [
        include_str!("../../../../../tests/fixtures/polybench/durbin.mec"),
        include_str!("../../../../../tests/fixtures/polybench/gramschmidt.mec"),
    ] {
        for artifact in artifacts(text) {
            let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            if records(&object.metadata(), "frontier_map_results").is_empty() {
                let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
                let metadata = native.descriptor().metadata();
                for region in &metadata.closed_tails.regions {
                    if let Some(proof) = &region.numeric {
                        eprintln!(
                            "frontier applicability: header={} recipes={:?} arrays={:?} actions={:?}",
                            region.tail.header(),
                            Recipe::derive(region, &metadata.plan),
                            proof.arrays,
                            proof.actions
                        );
                    }
                }
                panic!("expected source interval: {text}");
            }
        }
    }
    for op in ["==", "!="] {
        let text =
            super::numeric_masked_maps::MATRIX_SOURCE.replace("$SELECT", &format!("j {op} bound"));
        for artifact in artifacts(&text) {
            let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            assert!(records(&object.metadata(), "frontier_map_results").is_empty());
        }
    }
    for artifact in artifacts(&source(true, false)) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let metadata = native.descriptor().metadata();
        assert!(
            metadata
                .closed_tails
                .regions
                .iter()
                .any(|r| Recipe::derive(r, &metadata.plan).is_some())
        );
    }
}
#[test]
fn map_frontiers_recur_with_simultaneous_old_reads_empty_full_bounds_and_input_aliases() {
    let catalog = mech_stdlib::source_catalog();
    for seed in [false, true] {
        for artifact in artifacts(&source(seed, false)) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let control = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::IdentityFrontierBanks,
            )
            .unwrap();
            for bound in [0, 1, 3, 7, 8, u64::MAX] {
                for rounds in [0, 1, 2, 5] {
                    let memory = NativeProgramLimitMode::NoLimits.memory_budget();
                    let args = arguments(&artifact, &memory, bound, rounds, u64::MAX);
                    check_success(
                        &artifact,
                        &native,
                        &control,
                        &args,
                        &memory,
                        "frontier recurrence and frozen input",
                    );
                    let mut outputs = vec![None; artifact.outputs().len()];
                    observe::run(
                        &native,
                        &args,
                        &mut outputs,
                        NativeProgramLimitMode::NoLimits.execution(),
                        &memory,
                    )
                    .0
                    .unwrap();
                    let actual = output_data(&outputs);
                    let Data::Tuple(fields) = &actual[0] else {
                        panic!("tuple")
                    };
                    let Data::Matrix(cells) = &fields[0] else {
                        panic!("matrix")
                    };
                    let mut expected = [1u64, 2, 3, 4, 5, 6, 7];
                    if seed {
                        expected[0] += 1;
                    }
                    for _ in 0..rounds {
                        let old = expected;
                        for i in 0..7 {
                            if i as u64 + 1 <= bound {
                                expected[i] = old[i] + old[6 - i];
                            }
                        }
                    }
                    assert_eq!(cells.as_ref(), expected.map(Data::U64).as_slice());
                    assert_eq!(fields[1], Data::Matrix((1u64..=7).map(Data::U64).collect()));
                    drop((outputs, args));
                    assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
                }
            }
        }
    }
}
#[test]
fn map_frontiers_restore_last_complete_owner_before_failed_map_or_later_read_then_retry() {
    let catalog = mech_stdlib::source_catalog();
    for seed in [false, true] {
        for inside in [false, true] {
            for artifact in artifacts(&source(seed, inside)) {
                let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
                let control = JitProgramArtifact::compile_for_test(
                    &artifact,
                    &catalog,
                    OptimizationPass::IdentityFrontierBanks,
                )
                .unwrap();
                for fail in [0, 1, 2] {
                    let memory = NativeProgramLimitMode::NoLimits.memory_budget();
                    let args = arguments(&artifact, &memory, 7, 3, fail);
                    let mut first = vec![None; artifact.outputs().len()];
                    let mut second = vec![None; artifact.outputs().len()];
                    let a = observe::run(
                        &native,
                        &args,
                        &mut first,
                        NativeProgramLimitMode::NoLimits.execution(),
                        &memory,
                    )
                    .0
                    .unwrap_err();
                    let b = observe::run(
                        &control,
                        &args,
                        &mut second,
                        NativeProgramLimitMode::NoLimits.execution(),
                        &memory,
                    )
                    .0
                    .unwrap_err();
                    assert_eq!(format!("{a:?}"), format!("{b:?}"));
                    assert!(first.iter().all(Option::is_none));
                    assert!(second.iter().all(Option::is_none));
                    drop((first, second, args));
                    assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
                    let args = arguments(&artifact, &memory, 7, 3, u64::MAX);
                    check_success(
                        &artifact,
                        &native,
                        &control,
                        &args,
                        &memory,
                        "frontier late failure clean retry",
                    );
                    drop(args);
                    assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
                }
            }
        }
    }
}

const BITS: &str = r#"#Bits(initial<[f64]:7,1>, bound<u64>, rounds<u64>) => <[f64]:7,1>
  | :Step(data<[f64]:7,1>,pass<u64>)
  | :Done(data<[f64]:7,1>).
#Bits(initial,bound,rounds) -> :Step(initial,0u64)
  :Step(data,pass)
    | pass < rounds -> {
        next := [((i <= bound)? | true => data[8u64 - i] | false => data[i]) | i <- 1u64..=7u64]'
      } -> :Step(next,pass + 1u64)
    | * -> :Done(data)
  :Done(data) => data.
data := input<[f64]:7,1>
answer := #Bits(data,bound<u64>,rounds<u64>)
(answer,data)
"#;
#[test]
fn map_frontiers_preserve_all_f64_words_and_ordinary_replay_after_completed_results() {
    let catalog = mech_stdlib::source_catalog();
    let patterns = [
        0u64,
        0x8000_0000_0000_0000,
        1,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff0_0000_0000_0042,
        0x7ff8_1234_5678_9abc,
    ];
    for artifact in artifacts(BITS) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let control = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::IdentityFrontierBanks,
        )
        .unwrap();
        for bound in [0, 1, 3, 7, u64::MAX] {
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            let args = super::numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    (
                        "input",
                        Data::Matrix(
                            patterns
                                .map(|bits| {
                                    Data::F64(mech_core::snapshot::F64Bits::from_bits(bits))
                                })
                                .into(),
                        ),
                        &[7, 1],
                    ),
                    ("bound", Data::U64(bound), &[]),
                    ("rounds", Data::U64(3), &[]),
                ],
            );
            check_success(
                &artifact,
                &native,
                &control,
                &args,
                &memory,
                "frontier IEEE words/ordinary replay",
            );
            drop(args);
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
        }
    }
}
#[test]
fn map_frontiers_finite_caps_truthful_native_stack_denial_cleanup_and_retry() {
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(&source(true, false)) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let control = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::IdentityFrontierBanks,
        )
        .unwrap();
        let memory = NativeProgramLimitMode::NoLimits.memory_budget();
        let args = arguments(&artifact, &memory, 7, 3, u64::MAX);
        let baseline = (memory.used_bytes(), memory.retained_nodes());
        for denied in 0..9 {
            let mut limits = NativeProgramLimitMode::NoLimits.execution();
            match denied {
                0 => limits.library.max_output_elements = Some(0),
                1 => limits.library.max_output_bytes = Some(0),
                2 => limits.library.max_temporary_bytes = Some(0),
                3 => limits.library.max_cloned_bytes = Some(0),
                4 => limits.library.max_retained_nodes = Some(0),
                5 => limits.library.max_compute_work = Some(0),
                6 => limits.library.max_comparison_work = Some(0),
                7 => limits.library.max_scalar_instructions = None,
                _ => limits.execution.max_work = 1,
            }
            let mut a = vec![None; artifact.outputs().len()];
            let mut b = a.clone();
            let left = observe::run(&native, &args, &mut a, limits, &memory).0;
            let right = observe::run(&control, &args, &mut b, limits, &memory).0;
            if denied == 7 {
                // This selected operation permits an unset optional scalar
                // instruction limit. Preserve its successful ordinary contract.
                assert!(
                    left.is_ok() && right.is_ok(),
                    "optional cap: {left:?}/{right:?}"
                );
                assert_eq!(left.unwrap(), right.unwrap());
                assert_eq!(output_data(&a), output_data(&b));
            } else {
                assert!(
                    left.is_err() && right.is_err(),
                    "cap{denied}: {left:?}/{right:?}"
                );
                assert!(a.iter().all(Option::is_none) && b.iter().all(Option::is_none));
            }
            drop((a, b));
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), baseline);
        }
        let stack = native.descriptor().stack_bytes();
        assert!(stack > 0);
        let mut limits = NativeProgramLimitMode::NoLimits.execution();
        limits.execution.max_native_stack_bytes = stack - 1;
        let mut outputs = vec![None; artifact.outputs().len()];
        assert!(
            observe::run(&native, &args, &mut outputs, limits, &memory)
                .0
                .is_err()
        );
        assert!(outputs.iter().all(Option::is_none));
        limits.execution.max_native_stack_bytes = stack;
        observe::run(&native, &args, &mut outputs, limits, &memory)
            .0
            .unwrap();
        drop(outputs);
        check_success(
            &artifact,
            &native,
            &control,
            &args,
            &memory,
            "frontier cap denial clean retry",
        );
        drop(args);
        assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
    }
}

#[test]
fn map_frontiers_late_overflow_replays_latest_complete_values_after_partial_stores() {
    let catalog = mech_stdlib::source_catalog();
    for seed in [false, true] {
        for artifact in artifacts(&source(seed, false)) {
            let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let control = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::IdentityFrontierBanks,
            )
            .unwrap();
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            let q = u64::MAX / 3;
            let cells = [1, q, q, q, q, q, 1];
            let args = super::numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("input", Data::Matrix(cells.map(Data::U64).into()), &[7, 1]),
                    ("bound", Data::U64(7), &[]),
                    ("rounds", Data::U64(3), &[]),
                    ("fail", Data::U64(u64::MAX), &[]),
                ],
            );
            let mut a = vec![None; artifact.outputs().len()];
            let mut b = a.clone();
            // The first map succeeds. On the second map the low first cell
            // is stored privately before a high cell overflows. Replaying
            // against the initial/stale home would incorrectly avoid overflow.
            let left = observe::run(
                &native,
                &args,
                &mut a,
                NativeProgramLimitMode::NoLimits.execution(),
                &memory,
            )
            .0
            .unwrap_err();
            let right = observe::run(
                &control,
                &args,
                &mut b,
                NativeProgramLimitMode::NoLimits.execution(),
                &memory,
            )
            .0
            .unwrap_err();
            assert_eq!(format!("{left:?}"), format!("{right:?}"));
            assert!(a.iter().all(Option::is_none) && b.iter().all(Option::is_none));
            let restored = observe::run_restored(
                &native,
                &args,
                &mut a,
                NativeProgramLimitMode::NoLimits.execution(),
                &memory,
            )
            .0
            .unwrap_err();
            assert_eq!(format!("{left:?}"), format!("{restored:?}"));
            drop((a, b, args));
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
            let args = arguments(&artifact, &memory, 7, 3, u64::MAX);
            check_success(
                &artifact,
                &native,
                &control,
                &args,
                &memory,
                "late-overflow restored owner clean retry",
            );
            drop(args);
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
        }
    }
}

#[test]
fn map_frontiers_moving_rectangle_bounds_preserve_old_values_on_both_axes() {
    let catalog = mech_stdlib::source_catalog();
    for axis in ["i", "j"] {
        for comparison in ["<", "<=", ">", ">="] {
            let text=super::numeric_masked_maps::MATRIX_SOURCE
            .replace("bound<u64>, rounds<u64>","bound<u64>, alternate<u64>, rounds<u64>")
            .replace("initial,bound,rounds","initial,bound,alternate,rounds")
            .replace("data,bound<u64>,rounds<u64>","data,bound<u64>,alternate<u64>,rounds<u64>")
            .replace("        next :=","        chosen := ((pass == 1u64)? | true => alternate | false => bound)\n        next :=")
            .replace("$SELECT",&format!("{axis} {comparison} chosen"))
            .replace("data[i,j] + 1u64","data[4u64 - i,5u64 - j] + 1u64");
            for artifact in artifacts(&text) {
                let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
                let object =
                    crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
                assert!(
                    !records(&object.metadata(), "frontier_map_results").is_empty(),
                    "{axis}{comparison}"
                );
                let control = JitProgramArtifact::compile_for_test(
                    &artifact,
                    &catalog,
                    OptimizationPass::IdentityFrontierBanks,
                )
                .unwrap();
                for (bound, alternate) in [(0, u64::MAX), (u64::MAX, 0), (1, 3), (4, 2), (2, 4)] {
                    let memory = NativeProgramLimitMode::NoLimits.memory_budget();
                    let args = super::numeric_maps::typed_arguments(
                        &artifact,
                        &memory,
                        &[
                            (
                                "input",
                                Data::Matrix((1..=12).map(Data::U64).collect()),
                                &[3, 4],
                            ),
                            ("bound", Data::U64(bound), &[]),
                            ("alternate", Data::U64(alternate), &[]),
                            ("rounds", Data::U64(5), &[]),
                        ],
                    );
                    check_success(
                        &artifact,
                        &native,
                        &control,
                        &args,
                        &memory,
                        "moving identity rectangles and old cross-cell reads",
                    );
                    drop(args);
                    assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
                }
            }
        }
    }
}
#[test]
fn map_frontiers_arithmetic_nonfinite_replay_preserves_bits_after_bank_changes() {
    let text = BITS.replace("data[8u64 - i] | false", "data[8u64 - i] + data[i] | false");
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(&text) {
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let control = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::IdentityFrontierBanks,
        )
        .unwrap();
        for cells in [
            vec![1e308, 1., 2., 3., 4., 5., 1e308],
            vec![
                -0.,
                0.,
                f64::from_bits(0x7ff8_1234_5678_9abc),
                1.,
                2.,
                3.,
                f64::INFINITY,
            ],
        ] {
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            let args = super::numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    (
                        "input",
                        Data::Matrix(
                            cells
                                .into_iter()
                                .map(|v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v)))
                                .collect(),
                        ),
                        &[7, 1],
                    ),
                    ("bound", Data::U64(7), &[]),
                    ("rounds", Data::U64(4), &[]),
                ],
            );
            check_success(
                &artifact,
                &native,
                &control,
                &args,
                &memory,
                "nonfinite arithmetic with immutable previous bank",
            );
            drop(args);
            assert_eq!((memory.used_bytes(), memory.retained_nodes()), (0, 0));
        }
    }
}
