//! Whole-program paired map admission, ablation, ownership and replay.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use crate::native_artifact::program::prepare::{
    numeric_phase::paired_maps::Recipe, readonly_numeric::Operation,
};
use mech_core::snapshot::F64Bits;

const SOURCE: &str = include_str!("../../../../../tests/fixtures/polybench/durbin.mec");
fn data(words: &[u64]) -> Data {
    Data::Matrix(
        words
            .iter()
            .map(|&v| Data::F64(F64Bits::from_f64(f64::from_bits(v))))
            .collect(),
    )
}
fn derived(jit: &JitProgramArtifact) -> usize {
    let descriptor = jit.descriptor();
    let plan = descriptor.plan();
    descriptor
        .metadata()
        .closed_tails
        .regions
        .iter()
        .filter_map(|r| r.numeric.as_ref())
        .flat_map(|p| {
            p.actions.iter().filter_map(move |(_, a)| match a {
                Operation::Map { replacement } => Recipe::derive(plan, p, replacement),
                _ => None,
            })
        })
        .count()
}
#[test]
fn paired_maps_source_admission_ablation_original_decoded_restored_aliases_and_errors() {
    for artifact in artifacts(SOURCE) {
        let catalog = mech_stdlib::source_catalog();
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let old = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::PairedInvolutionMaps,
        )
        .unwrap();
        assert!(
            derived(&native) > 0,
            "the source map must prove an involution"
        );
        let mode = NativeProgramLimitMode::NoLimits;
        for size in [0u64, 1, 2, 3, 4, 7, 39, 40, 41, u64::MAX] {
            for variant in 0..3 {
                let memory = mode.memory_budget();
                let mut r = (0..40)
                    .map(|i| ((i as f64 + 1.0) / 80.0).to_bits())
                    .collect::<Vec<_>>();
                let mut y = (0..40)
                    .map(|i| ((i as f64 - 9.0) / 7.0).to_bits())
                    .collect::<Vec<_>>();
                if variant == 1 {
                    r[0] = 0x7ff8_0000_0000_0789;
                    r[1] = 0x7ff8_0000_0000_0123;
                    y[0] = 0x7ff0_0000_0000_0001;
                    y[1] = 0x7ff8_0000_0000_0456;
                }
                if variant == 2 {
                    r.fill(0);
                    y.fill(0);
                }
                let args = numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("r", data(&r), &[40, 1]),
                        ("y", data(&y), &[40, 1]),
                        ("n", Data::U64(size), &[]),
                    ],
                );
                let alias = args.clone();
                let before = contents(&args);
                for restored in [false, true] {
                    let mut a = vec![None; artifact.outputs().len()];
                    let mut b = a.clone();
                    let (ra, _) = if restored {
                        observe::run_restored(&native, &args, &mut a, mode.execution(), &memory)
                    } else {
                        observe::run(&native, &args, &mut a, mode.execution(), &memory)
                    };
                    let (rb, _) = if restored {
                        observe::run_restored(&old, &args, &mut b, mode.execution(), &memory)
                    } else {
                        observe::run(&old, &args, &mut b, mode.execution(), &memory)
                    };
                    assert_eq!(
                        ra.as_ref().map_err(|e| format!("{e:?}")),
                        rb.as_ref().map_err(|e| format!("{e:?}")),
                        "size {size}"
                    );
                    let snapshots = |v: &[Option<Value>]| {
                        v.iter()
                            .map(|x| x.as_ref().map(|x| x.canonical_data_draft().unwrap()))
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(
                        snapshots(&a),
                        snapshots(&b),
                        "size {size} variant {variant}"
                    );
                    assert_eq!(contents(&args), before);
                    assert_eq!(contents(&alias), before);
                }
                drop((args, alias));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
        }
    }
    // A same-width integer cell schema cannot acquire an F64 recipe.
    let integer = SOURCE
        .replace("f64", "u64")
        .replace("0.0", "0u64")
        .replace("1.0", "1u64");
    for artifact in artifacts(&integer) {
        let native =
            JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        assert_eq!(derived(&native), 0);
    }
    let other_size = SOURCE
        .replace("40,1", "11,1")
        .replace("..=40u64", "..=11u64");
    for artifact in artifacts(&other_size) {
        let native =
            JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        assert!(
            derived(&native) > 0,
            "generic geometry must admit the same source rule"
        );
    }
    // Reject changed predicate, different endpoint, suffix update, foreign
    // read, and a checked selector that is not the proved involution.
    for (from, to) in [
        ("i < k", "i <= k"),
        ("i == k", "i == 1u64"),
        ("false => y[i]))", "false => y[1u64]))"),
        ("next-alpha * y[k - i]", "next-alpha * r[k - i]"),
        ("next-alpha * y[k - i]", "next-alpha * y[k + i]"),
        ("next-alpha * y[k - i]", "next-alpha * y[i]"),
    ] {
        let altered = SOURCE.replace(from, to);
        assert_ne!(altered, SOURCE, "missing mutation {from}");
        for artifact in artifacts(&altered) {
            let native =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            assert_eq!(derived(&native), 0, "unexpected proof for {from} -> {to}");
        }
    }
}

#[test]
fn paired_maps_caps_failure_order_cleanup_and_retry_match_ablation() {
    for artifact in artifacts(SOURCE) {
        let catalog = mech_stdlib::source_catalog();
        let native = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
        let old = JitProgramArtifact::compile_for_test(
            &artifact,
            &catalog,
            OptimizationPass::PairedInvolutionMaps,
        )
        .unwrap();
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let r = (0..40)
            .map(|i| ((i as f64 + 1.0) / 80.0).to_bits())
            .collect::<Vec<_>>();
        let y = (0..40)
            .map(|i| ((i as f64 - 9.0) / 7.0).to_bits())
            .collect::<Vec<_>>();
        for size in [1u64, 7, 41] {
            let args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("r", data(&r), &[40, 1]),
                    ("y", data(&y), &[40, 1]),
                    ("n", Data::U64(size), &[]),
                ],
            );
            let before = contents(&args);
            let mut prior = vec![None; artifact.outputs().len()];
            let prior_args = numeric_maps::typed_arguments(
                &artifact,
                &memory,
                &[
                    ("r", data(&r), &[40, 1]),
                    ("y", data(&y), &[40, 1]),
                    ("n", Data::U64(1), &[]),
                ],
            );
            observe::run(&old, &prior_args, &mut prior, mode.execution(), &memory)
                .0
                .unwrap();
            drop(prior_args);
            let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
            for restored in [false, true] {
                for dimension in 0..9 {
                    for cap in [0u64, 1, 255, 4095, 65535, u64::MAX] {
                        let mut policy = mode.execution();
                        match dimension {
                            0 => policy.library.max_output_elements = Some(cap),
                            1 => policy.library.max_output_bytes = Some(cap),
                            2 => policy.library.max_temporary_bytes = Some(cap),
                            3 => policy.library.max_cloned_bytes = Some(cap),
                            4 => policy.library.max_retained_nodes = Some(cap),
                            5 => policy.library.max_compute_work = Some(cap),
                            6 => policy.library.max_comparison_work = Some(cap),
                            7 => policy.library.max_scalar_instructions = Some(cap),
                            _ => policy.execution.max_work = cap,
                        }
                        let mut a = prior.clone();
                        let mut b = prior.clone();
                        let (ra, _) = if restored {
                            observe::run_restored(&native, &args, &mut a, policy, &memory)
                        } else {
                            observe::run(&native, &args, &mut a, policy, &memory)
                        };
                        let (rb, _) = if restored {
                            observe::run_restored(&old, &args, &mut b, policy, &memory)
                        } else {
                            observe::run(&old, &args, &mut b, policy, &memory)
                        };
                        assert_eq!(
                            ra.as_ref().map_err(|e| format!("{e:?}")),
                            rb.as_ref().map_err(|e| format!("{e:?}")),
                            "size={size} dim={dimension} cap={cap}"
                        );
                        for ((a, b), prior) in a.iter().zip(&b).zip(&prior) {
                            assert_eq!(
                                a.as_ref().unwrap().canonical_data_draft().unwrap(),
                                b.as_ref().unwrap().canonical_data_draft().unwrap()
                            );
                            if ra.is_err() {
                                assert!(
                                    a.as_ref()
                                        .unwrap()
                                        .shares_frozen_storage(prior.as_ref().unwrap())
                                );
                            }
                        }
                        drop((a, b));
                        assert_eq!(contents(&args), before);
                        assert_eq!(
                            (memory.used_bytes(), memory.retained_snapshot_nodes()),
                            retained
                        );
                    }
                }
                let mut retry = prior.clone();
                let (result, _) = if restored {
                    observe::run_restored(&native, &args, &mut retry, mode.execution(), &memory)
                } else {
                    observe::run(&native, &args, &mut retry, mode.execution(), &memory)
                };
                assert_eq!(result.is_err(), size == 41);
                drop(retry);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    retained
                );
            }
            drop((args, prior));
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}
