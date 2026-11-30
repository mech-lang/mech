//! Source-order private phases versus an independent transaction-pass ablation.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use crate::native_artifact::program::prepare::{
    numeric_plan::Operation,
    numeric_transaction::{RootLimit, derive_root},
};
use mech_core::snapshot::F64Bits;

// Keep the phase fixture that already qualified for the ordered-dot tests.
// Different fixed geometry exercises the same source-derived compiler rule.
fn source() -> String {
    include_str!("../../../../../tests/fixtures/polybench/gramschmidt.mec")
        .replace("20,30", "3,6")
        .replace("30,30", "6,6")
        .replace("20u64", "3u64")
        .replace("30u64", "6u64")
}

fn late_failure_source(arithmetic: bool) -> String {
    let source = source()
        .replace("columns<u64>) =>", "columns<u64>, fault<u64>) =>")
        .replace(
            "#Orthogonalize(initial, upper, orthogonal, columns) ->",
            "#Orthogonalize(initial, upper, orthogonal, columns, fault) ->",
        )
        .replace(
            "Q<[f64]:3,6>, n<u64>)",
            "Q<[f64]:3,6>, n<u64>, fault<u64>)",
        );
    let norm = "norm := math/sqrt(stats/sum/column([a[i,k] * a[i,k] | i <- 1u64..=3u64])[1u64])";
    assert_eq!(source.matches(norm).count(), 1);
    if arithmetic {
        source.replace(
            norm,
            "norm := math/sqrt(stats/sum/column([a[i,k + 1u64 / ((k == fault)? | true => 0u64 | false => 1u64) - 1u64] * a[i,k] | i <- 1u64..=3u64])[1u64])",
        )
    } else {
        source.replace(
            norm,
            "norm := ((k == fault)? | true => 0.0 | false => math/sqrt(stats/sum/column([a[i,k] * a[i,k] | i <- 1u64..=3u64])[1u64]))",
        )
    }
}

fn matrix(values: &[f64]) -> Data {
    Data::Matrix(
        values
            .iter()
            .map(|&value| Data::F64(F64Bits::from_f64(value)))
            .collect(),
    )
}

fn arguments(
    artifact: &ProgramArtifact,
    memory: &ManagedMemoryBudget,
    n: u64,
    fault: u64,
    alias_roots: bool,
) -> Vec<Value> {
    // Columns one and two are independent unit vectors. Every operation in
    // the first traversal is finite; a fault at k=2 is strictly later.
    let mut args = super::numeric_maps::typed_arguments(
        artifact,
        memory,
        &[
            ("A", matrix(&[1., 0., 2., 3., 4., 5., 0., 1., 3., 4., 5., 6., 0., 0., 1., 2., 3., 4.]), &[3, 6]),
            ("R", matrix(&[0.; 36]), &[6, 6]),
            ("Q", matrix(&[0.; 18]), &[3, 6]),
            ("n", Data::U64(n), &[]),
            ("fault", Data::U64(fault), &[]),
        ],
    );
    if alias_roots {
        let at = |name| {
            artifact.inputs().iter().position(|input| {
                mech_engine::decode_source_input_name(&input.name).as_deref() == Some(name)
            }).unwrap()
        };
        let a = at("A");
        let q = at("Q");
        args[q] = args[a].clone();
    }
    args
}

fn finite_limits() -> NativeProgramExecutionLimits {
    let mut limits = NativeProgramLimitMode::NoLimits.execution();
    limits.execution.max_work = 1_000_000_000_000_000;
    limits.execution.max_transport_bytes = 1 << 31;
    limits.execution.max_native_stack_bytes = 1 << 26;
    limits.library.max_compute_work = Some(1_000_000_000_000_000);
    limits.library.max_comparison_work = Some(1_000_000_000_000_000);
    limits
}

fn output(values: &[Option<Value>]) -> Vec<Data> {
    contents(&values.iter().flatten().cloned().collect::<Vec<_>>())
}

fn nonfinite_count(data: &Data) -> usize {
    match data {
        Data::F64(bits) => usize::from(!f64::from_bits(bits.bits()).is_finite()),
        Data::Matrix(values) | Data::Tuple(values) => values.iter().map(nonfinite_count).sum(),
        _ => panic!("unexpected phase result: {data:?}"),
    }
}

fn pair(artifact: &ProgramArtifact) -> (JitProgramArtifact, JitProgramArtifact) {
    let catalog = mech_stdlib::source_catalog();
    (
        JitProgramArtifact::compile(artifact, &catalog).unwrap(),
        JitProgramArtifact::compile_for_test(
            artifact,
            &catalog,
            OptimizationPass::TransactionalNumericPhases,
        ).unwrap(),
    )
}

fn compare(
    fast: &JitProgramArtifact,
    baseline: &JitProgramArtifact,
    args: &[Value],
    memory: &ManagedMemoryBudget,
    limits: NativeProgramExecutionLimits,
    restored: bool,
    outputs: &mut [Option<Value>],
    old: &mut [Option<Value>],
) -> bool {
    let before = contents(args);
    let retained = output(outputs);
    let retained_old = output(old);
    let run = if restored { observe::run_restored } else { observe::run };
    let (a, _) = run(fast, args, outputs, limits, memory);
    let (b, _) = run(baseline, args, old, limits, memory);
    // Includes all report fields on success and exact original error/origin on
    // failure; do not silently compare only the output numerical payload.
    assert_eq!(
        a.as_ref().map_err(|error| format!("{error:?}")),
        b.as_ref().map_err(|error| format!("{error:?}")),
        "same source debit, visits, remaining route and first error",
    );
    assert_eq!(output(outputs), output(old), "exact IEEE words");
    if a.is_err() {
        assert_eq!(output(outputs), retained, "failed call replaced an old output");
        assert_eq!(output(old), retained_old);
    }
    assert_eq!(contents(args), before, "entry owners or retained aliases changed");
    a.is_ok()
}

fn assert_admitted_root(jit: &JitProgramArtifact) {
    let metadata = jit.descriptor().metadata();
    assert!(metadata.closed_tails.regions.iter().any(|region| {
        let Some(proof) = region.numeric.as_ref() else { return false };
        proof.phase.is_some()
            && proof.map_banks.len() == 5
            && derive_root(
                &metadata.plan.facts(),
                &metadata.buffer_frames,
                &metadata.scalar_aggregates,
                &region.tail,
            ).is_ok_and(|root| matches!(root.limit, RootLimit::Capture(_)))
    }), "source-general captured root and five private banks must be admitted");
}

#[test]
fn transactional_numeric_phases_original_decoded_restored_reports_finite_caps_and_aliases() {
    for artifact in artifacts(&source()) {
        let (fast, baseline) = pair(&artifact);
        assert_admitted_root(&fast);
        let memory = NativeProgramLimitMode::NoLimits.memory_budget();
        for restored in [false, true] {
            for alias_roots in [false, true] {
                for n in [0, 1, 2, u64::MAX] {
                    let args = arguments(&artifact, &memory, n, u64::MAX, alias_roots);
                    let aliases = args.clone();
                    let before = contents(&aliases);
                    let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
                    let mut outputs = vec![None; artifact.outputs().len()];
                    let mut old = outputs.clone();
                    let success = compare(&fast, &baseline, &args, &memory, finite_limits(), restored, &mut outputs, &mut old);
                    assert_eq!(success, n != u64::MAX);
                    for dimension in 0..7 {
                        for cap in [0, 1, 65536, 1 << 36] {
                            let mut limits = finite_limits();
                            match dimension {
                                0 => limits.execution.max_work = cap,
                                1 => limits.library.max_compute_work = Some(cap),
                                2 => limits.library.max_comparison_work = Some(cap),
                                3 => limits.library.max_output_elements = Some(cap),
                                4 => limits.library.max_output_bytes = Some(cap),
                                5 => limits.library.max_temporary_bytes = Some(cap),
                                _ => limits.library.max_cloned_bytes = Some(cap),
                            }
                            compare(&fast, &baseline, &args, &memory, limits, restored, &mut outputs, &mut old);
                        }
                    }
                    compare(&fast, &baseline, &args, &memory, finite_limits(), restored, &mut outputs, &mut old);
                    assert_eq!(contents(&aliases), before);
                    outputs.fill(None);
                    old.fill(None);
                    assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), retained);
                }
            }
        }
        assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), (0, 0));
    }
}

#[test]
fn transactional_numeric_phases_late_nonfinite_and_arithmetic_failure_keep_prefix_and_retry() {
    for arithmetic in [false, true] {
        for artifact in artifacts(&late_failure_source(arithmetic)) {
            let (fast, baseline) = pair(&artifact);
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            for restored in [false, true] {
                let args = arguments(&artifact, &memory, 1, 2, false);
                let mut outputs = vec![None; artifact.outputs().len()];
                let mut old = outputs.clone();
                assert!(compare(&fast, &baseline, &args, &memory, finite_limits(), restored, &mut outputs, &mut old));
                assert_eq!(output(&outputs).iter().map(nonfinite_count).sum::<usize>(), 0);
                let args = arguments(&artifact, &memory, 2, 2, false);
                let success = compare(&fast, &baseline, &args, &memory, finite_limits(), restored, &mut outputs, &mut old);
                assert_eq!(success, !arithmetic);
                if !arithmetic {
                    assert!(output(&outputs).iter().map(nonfinite_count).sum::<usize>() > 0);
                }
                // This establishes source-prefix and retry parity. Actual
                // speculative rollback selection additionally requires the
                // compiler certificate and fixed physical execution witness.
                let retry = arguments(&artifact, &memory, 2, u64::MAX, false);
                assert!(compare(&fast, &baseline, &retry, &memory, finite_limits(), restored, &mut outputs, &mut old));
                outputs.fill(None);
                old.fill(None);
            }
            assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), (0, 0));
        }
    }
}

#[test]
fn transactional_numeric_phases_reject_nonunit_mutable_limit_and_cross_cell_proofs() {
    let plain = source();
    let cross_cell = plain
        .replace("false => q[i,j]", "false => q[4u64 - i,j]")
        .replace("false => r[i,j]", "false => r[7u64 - i,j]")
        .replace("false => a[i,j]", "false => a[4u64 - i,j]");
    let conflicting = plain.replace(
        ":Pivot(next-a, next-r, next-q, k + 1u64)",
        ":Pivot(next-a, next-r, next-a, k + 1u64)",
    );
    for (source, reject_root, cross_cell, conflicting) in [
        (plain.replace("k + 1u64", "k + 2u64"), true, false, false),
        (plain.replace("k <= columns", "k <= (columns - k)"), true, false, false),
        (cross_cell, false, true, false),
        (conflicting, false, false, true),
    ] {
        for artifact in artifacts(&source) {
            let (fast, baseline) = pair(&artifact);
            let metadata = fast.descriptor().metadata();
            if reject_root {
                assert!(metadata.closed_tails.regions.iter().all(|region| {
                    region.numeric.is_none() || derive_root(
                        &metadata.plan.facts(), &metadata.buffer_frames,
                        &metadata.scalar_aggregates, &region.tail,
                    ).is_err()
                }));
            }
            if cross_cell {
                assert!(metadata.closed_tails.regions.iter().all(|region| {
                    region.numeric.as_ref().is_none_or(|proof| proof.actions.iter().all(|(_, action)| {
                        let Operation::Map { replacement } = action else { return true };
                        crate::native_artifact::program::prepare::numeric_phase::masks::Mask::derive(
                            &metadata.plan, proof, replacement,
                        ).is_none()
                    }))
                }), "cross-cell alternatives cannot establish same-cell identity permission");
            }
            if conflicting {
                use crate::native_artifact::program::prepare::numeric_phase::matrix_maps;
                let mech_engine::native_artifact::NativeControlLoop::Tail(tail) =
                    &metadata.plan.iterations()[0]
                else {
                    panic!("framed source root");
                };
                let (frames, _) = metadata.buffer_frames
                    .numeric_prefix_projection(&metadata.plan, tail.carrier()).unwrap();
                let maps = matrix_maps::inventory(&metadata.plan).unwrap();
                assert!(matrix_maps::destinations(
                    &metadata.plan.facts(), tail, &frames, &metadata.calls, &maps,
                ).is_err(), "one map result cannot grant independent mutable banks to aliased carrier fields");
            }
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            for restored in [false, true] {
                let args = arguments(&artifact, &memory, 2, u64::MAX, true);
                let mut outputs = vec![None; artifact.outputs().len()];
                let mut old = outputs.clone();
                assert!(compare(&fast, &baseline, &args, &memory, finite_limits(), restored, &mut outputs, &mut old));
            }
            assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), (0, 0));
        }
    }
}

#[test]
fn transactional_numeric_phases_private_owner_denials_release_and_retry() {
    for artifact in artifacts(&source()) {
        let (fast, baseline) = pair(&artifact);
        let memory = NativeProgramLimitMode::NoLimits.memory_budget();
        let args = arguments(&artifact, &memory, 2, u64::MAX, false);
        let retained = (memory.used_bytes(), memory.retained_snapshot_nodes());
        for restored in [false, true] {
            let mut denied = 0;
            let mut succeeded = 0;
            for nodes in [false, true] {
                for allowance in [0, 4096, 65536, 1 << 20, 1 << 24, 1 << 30] {
                    let bounded = if nodes {
                        memory.with_limits(memory.limit_bytes(), retained.1 + allowance)
                    } else {
                        memory.with_limits(retained.0 + allowance, memory.limit_nodes())
                    };
                    let mut outputs = vec![None; artifact.outputs().len()];
                    let mut old = outputs.clone();
                    if compare(&fast, &baseline, &args, &bounded, finite_limits(), restored, &mut outputs, &mut old) {
                        succeeded += 1;
                    } else {
                        denied += 1;
                    }
                    outputs.fill(None);
                    old.fill(None);
                    assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), retained);
                }
            }
            assert!(denied > 0 && succeeded > 0, "must exercise both admission refusal and success");
            let mut outputs = vec![None; artifact.outputs().len()];
            let mut old = outputs.clone();
            assert!(compare(&fast, &baseline, &args, &memory, finite_limits(), restored, &mut outputs, &mut old));
            outputs.fill(None);
            old.fill(None);
            assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), retained);
        }
        drop(args);
        assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), (0, 0));
    }
}


// The unmodified benchmark source keeps exactly the admitted full geometry.
// Identical unit columns force a late nonfinite result after the first complete
// pivot, without changing control flow or asking the optimizer to admit a fault.
#[test]
fn transactional_numeric_phases_full_shape_rank_deficiency_preserves_bits_and_retry() {
    let source = include_str!("../../../../../tests/fixtures/polybench/gramschmidt.mec");
    for artifact in artifacts(source) {
        let catalog = mech_stdlib::source_catalog();
        let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
        let metadata = object.metadata();
        let rows = metadata["compiled_numeric_write_loops"].as_array().unwrap();
        assert!(rows.iter().any(|row| row["transactional_phase_certified"] == true),
            "the full-shape witness must exercise a certified transaction: {rows:?}");
        let (fast, baseline) = pair(&artifact);
        let memory = NativeProgramLimitMode::NoLimits.memory_budget();
        for restored in [false, true] {
            let mut outputs = vec![None; artifact.outputs().len()];
            let mut old = outputs.clone();
            for rank_deficient in [false, true, false] {
                let mut a = vec![0.0; 20 * 30];
                a[0] = 1.0;
                if rank_deficient {
                    a[1] = 1.0;
                } else {
                    a[31] = 1.0;
                }
                let args = super::numeric_maps::typed_arguments(
                    &artifact, &memory,
                    &[
                        ("A", matrix(&a), &[20, 30]),
                        ("R", matrix(&[0.0; 30 * 30]), &[30, 30]),
                        ("Q", matrix(&[0.0; 20 * 30]), &[20, 30]),
                        ("n", Data::U64(2), &[]),
                    ],
                );
                assert!(compare(&fast, &baseline, &args, &memory, finite_limits(), restored,
                    &mut outputs, &mut old));
                assert_eq!(output(&outputs).iter().map(nonfinite_count).sum::<usize>() > 0,
                    rank_deficient);
                // Data equality above includes every F64Bits payload. The fixed
                // machine-code witness separately establishes entry and rollback.
            }
            outputs.fill(None);
            old.fill(None);
        }
        assert_eq!((memory.used_bytes(), memory.retained_snapshot_nodes()), (0, 0));
    }
}
