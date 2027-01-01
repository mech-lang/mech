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
        .replace("Q<[f64]:3,6>, n<u64>)", "Q<[f64]:3,6>, n<u64>, fault<u64>)");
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
            (
                "A",
                matrix(&[
                    1., 0., 2., 3., 4., 5., 0., 1., 3., 4., 5., 6., 0., 0., 1., 2., 3., 4.,
                ]),
                &[3, 6],
            ),
            ("R", matrix(&[0.; 36]), &[6, 6]),
            ("Q", matrix(&[0.; 18]), &[3, 6]),
            ("n", Data::U64(n), &[]),
            ("fault", Data::U64(fault), &[]),
        ],
    );
    if alias_roots {
        let at = |name| {
            artifact
                .inputs()
                .iter()
                .position(|input| {
                    mech_engine::decode_source_input_name(&input.name).as_deref() == Some(name)
                })
                .unwrap()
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
        )
        .unwrap(),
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
    let prior = outputs.to_vec();
    let prior_old = old.to_vec();
    let retained = output(outputs);
    let retained_old = output(old);
    let run = if restored {
        observe::run_restored
    } else {
        observe::run
    };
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
        super::read_packs::unchanged_publication(outputs, &prior);
        super::read_packs::unchanged_publication(old, &prior_old);
        assert_eq!(
            output(outputs),
            retained,
            "failed call replaced an old output"
        );
        assert_eq!(output(old), retained_old);
    }
    assert_eq!(
        contents(args),
        before,
        "entry owners or retained aliases changed"
    );
    a.is_ok()
}

fn check_arithmetic(
    jit: &JitProgramArtifact,
    args: &[Value],
    memory: &ManagedMemoryBudget,
    restored: bool,
    outputs: &mut [Option<Value>],
) {
    let prior = outputs.to_vec();
    let held = (memory.used_bytes(), memory.retained_nodes());
    let run = if restored { observe::run_restored } else { observe::run };
    let error = run(jit, args, outputs, finite_limits(), memory).0.unwrap_err();
    assert!(matches!(error,
        NativeProgramExecutionError::Control(NativeIterationExecutionError::Arithmetic { .. })
        | NativeProgramExecutionError::Base(NativeExecutionError::Arithmetic { .. })
    ), "{error:?}");
    super::read_packs::unchanged_publication(outputs, &prior);
    assert_eq!(held, (memory.used_bytes(), memory.retained_nodes()));
}

fn assert_admitted_root(jit: &JitProgramArtifact) {
    let metadata = jit.descriptor().metadata();
    assert!(
        metadata.closed_tails.regions.iter().any(|region| {
            let Some(proof) = region.numeric.as_ref() else {
                return false;
            };
            proof.phase.is_some()
                && proof.map_banks.len() == 5
                && derive_root(
                    &metadata.plan.facts(),
                    &metadata.numeric_maps,
                    &metadata.buffer_frames,
                    &metadata.scalar_aggregates,
                    &region.tail,
                )
                .is_ok_and(|root| matches!(root.limit, RootLimit::Capture(_)))
        }),
        "source-general captured root and five private banks must be admitted"
    );
}

#[test]
fn transactional_numeric_phases_entry_funding_requires_the_exact_paid_root_and_both_reserves() {
    use crate::native_artifact::program::prepare::numeric_phase::Bound;
    for artifact in artifacts(&source()) {
        let (jit, _) = pair(&artifact);
        let m = jit.descriptor().metadata();
        let (region, root, phase) = m
            .closed_tails
            .regions
            .iter()
            .find_map(|region| {
                let phase = region.numeric.as_ref()?.phase.as_ref()?;
                let root = derive_root(
                    &m.plan.facts(),
                    &m.numeric_maps,
                    &m.buffer_frames,
                    &m.scalar_aggregates,
                    &region.tail,
                )
                .ok()?;
                Some((region, root, phase))
            })
            .unwrap();
        let covers =
            |schedule: &crate::native_artifact::program::prepare::numeric_phase::Schedule| {
                schedule.transaction_covers_debits(
                    &root,
                    region.tail.header() as usize,
                    region.compute,
                    region.comparison,
                )
            };
        assert!(covers(phase));
        let mut wrong = phase.clone();
        wrong.loops[0].compute += 1;
        assert!(!covers(&wrong));
        let mut wrong = phase.clone();
        wrong.comparison_bound = Bound::Root(0);
        assert!(!covers(&wrong));
        let mut wrong = phase.clone();
        wrong.replay_credit = u64::MAX;
        assert!(!covers(&wrong));
        let mut wrong = phase.clone();
        wrong.loops.push(wrong.loops[0].clone());
        assert!(!covers(&wrong));
        let mut wrong_root = root.clone();
        wrong_root.padding = 0;
        assert!(!phase.transaction_covers_debits(
            &wrong_root,
            region.tail.header() as usize,
            region.compute,
            region.comparison
        ));
        let mut wrong = phase.clone();
        wrong.checked_children = true;
        assert!(!covers(&wrong));
    }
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
                    let success = compare(
                        &fast,
                        &baseline,
                        &args,
                        &memory,
                        finite_limits(),
                        restored,
                        &mut outputs,
                        &mut old,
                    );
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
                            compare(
                                &fast,
                                &baseline,
                                &args,
                                &memory,
                                limits,
                                restored,
                                &mut outputs,
                                &mut old,
                            );
                        }
                    }
                    compare(
                        &fast,
                        &baseline,
                        &args,
                        &memory,
                        finite_limits(),
                        restored,
                        &mut outputs,
                        &mut old,
                    );
                    assert_eq!(contents(&aliases), before);
                    outputs.fill(None);
                    old.fill(None);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        retained
                    );
                }
            }
        }
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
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
                assert!(compare(
                    &fast,
                    &baseline,
                    &args,
                    &memory,
                    finite_limits(),
                    restored,
                    &mut outputs,
                    &mut old
                ));
                assert_eq!(
                    output(&outputs).iter().map(nonfinite_count).sum::<usize>(),
                    0
                );
                let args = arguments(&artifact, &memory, 2, 2, false);
                let success = compare(
                    &fast,
                    &baseline,
                    &args,
                    &memory,
                    finite_limits(),
                    restored,
                    &mut outputs,
                    &mut old,
                );
                // A zero divisor in the checked projection and the integer
                // indexing fault both abort at the original arithmetic site.
                assert!(!success);
                assert_eq!(output(&outputs).iter().map(nonfinite_count).sum::<usize>(), 0);
                check_arithmetic(&fast, &args, &memory, restored, &mut outputs);
                // This establishes source-prefix and retry parity. Actual
                // speculative rollback selection additionally requires the
                // compiler certificate and fixed physical execution witness.
                let retry = arguments(&artifact, &memory, 2, u64::MAX, false);
                assert!(compare(
                    &fast,
                    &baseline,
                    &retry,
                    &memory,
                    finite_limits(),
                    restored,
                    &mut outputs,
                    &mut old
                ));
                outputs.fill(None);
                old.fill(None);
            }
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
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
        (
            plain.replace("k <= columns", "k <= (columns - k)"),
            true,
            false,
            false,
        ),
        (cross_cell, false, true, false),
        (conflicting, false, false, true),
    ] {
        for artifact in artifacts(&source) {
            let (fast, baseline) = pair(&artifact);
            let metadata = fast.descriptor().metadata();
            if reject_root {
                assert!(metadata.closed_tails.regions.iter().all(|region| {
                    region.numeric.is_none()
                        || derive_root(
                            &metadata.plan.facts(),
                            &metadata.numeric_maps,
                            &metadata.buffer_frames,
                            &metadata.scalar_aggregates,
                            &region.tail,
                        )
                        .is_err()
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
                let (frames, _) = metadata
                    .buffer_frames
                    .numeric_prefix_projection(&metadata.plan, tail.carrier())
                    .unwrap();
                let maps = matrix_maps::from_layout(&metadata.plan, &metadata.numeric_maps);
                assert!(
                    matrix_maps::destinations(
                        &metadata.plan.facts(),
                        tail,
                        &frames,
                        &metadata.calls,
                        &maps,
                    )
                    .is_err(),
                    "one map result cannot grant independent mutable banks to aliased carrier fields"
                );
            }
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            for restored in [false, true] {
                let args = arguments(&artifact, &memory, 2, u64::MAX, true);
                let mut outputs = vec![None; artifact.outputs().len()];
                let mut old = outputs.clone();
                assert!(compare(
                    &fast,
                    &baseline,
                    &args,
                    &memory,
                    finite_limits(),
                    restored,
                    &mut outputs,
                    &mut old
                ));
            }
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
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
                    if compare(
                        &fast,
                        &baseline,
                        &args,
                        &bounded,
                        finite_limits(),
                        restored,
                        &mut outputs,
                        &mut old,
                    ) {
                        succeeded += 1;
                    } else {
                        denied += 1;
                    }
                    outputs.fill(None);
                    old.fill(None);
                    assert_eq!(
                        (memory.used_bytes(), memory.retained_snapshot_nodes()),
                        retained
                    );
                }
            }
            assert!(
                denied > 0 && succeeded > 0,
                "must exercise both admission refusal and success"
            );
            let mut outputs = vec![None; artifact.outputs().len()];
            let mut old = outputs.clone();
            assert!(compare(
                &fast,
                &baseline,
                &args,
                &memory,
                finite_limits(),
                restored,
                &mut outputs,
                &mut old
            ));
            outputs.fill(None);
            old.fill(None);
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                retained
            );
        }
        drop(args);
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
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
        assert!(
            rows.iter()
                .any(|row| row["transactional_phase_certified"] == true
                    && row["transaction_entry_funded_sites"]
                        .as_array()
                        .is_some_and(|sites| sites.len() == 7 && sites[0] == row["header"])),
            "the full-shape witness must exercise a certified transaction: {rows:?}"
        );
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
                    &artifact,
                    &memory,
                    &[
                        ("A", matrix(&a), &[20, 30]),
                        ("R", matrix(&[0.0; 30 * 30]), &[30, 30]),
                        ("Q", matrix(&[0.0; 20 * 30]), &[20, 30]),
                        ("n", Data::U64(2), &[]),
                    ],
                );
                let committed = compare(
                    &fast, &baseline, &args, &memory, finite_limits(), restored, &mut outputs, &mut old,
                );
                assert_eq!(committed, !rank_deficient);
                if rank_deficient {
                    check_arithmetic(&fast, &args, &memory, restored, &mut outputs);
                }
                assert_eq!(output(&outputs).iter().map(nonfinite_count).sum::<usize>(), 0);
                // Data equality above includes every F64Bits payload. The fixed
                // machine-code witness separately establishes entry and rollback.
            }
            outputs.fill(None);
            old.fill(None);
        }
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}

#[test]
fn transactional_map_first_use_facts_source_proof_requires_zero_entry_unique_writer_and_fixed_bank()
{
    use crate::native_artifact::program::prepare::{
        numeric_transaction::derive_map_first_use, readonly_numeric::ArrayStorage,
    };
    use std::collections::BTreeSet;
    for artifact in artifacts(&source()) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let metadata = jit.descriptor().metadata();
        let proof = metadata
            .closed_tails
            .regions
            .iter()
            .filter_map(|r| r.numeric.as_ref())
            .find(|p| p.phase.is_some() && p.map_banks.len() == 5)
            .unwrap();
        let zeroes = proof
            .map_banks
            .iter()
            .map(|bank| proof.private_flag(bank.array))
            .collect::<BTreeSet<_>>();
        let selected = proof
            .actions
            .iter()
            .filter_map(|(site, operation)| {
                let Operation::Map { replacement } = operation else {
                    return None;
                };
                derive_map_first_use(&metadata.plan.facts(), proof, *site, replacement, &zeroes)
                    .map(|fact| (*site, replacement.clone(), fact))
            })
            .collect::<Vec<_>>();
        assert_eq!(
            selected.len(),
            3,
            "only the carried roots, not the two local producers"
        );
        for (site, replacement, fact) in selected {
            assert!(matches!(
                proof.arrays[fact.target].storage,
                ArrayStorage::Carrier { .. } | ArrayStorage::TaggedCarrier { .. }
            ));
            assert_eq!(fact.first, 1);
            assert_eq!(fact.count, 6);
            assert_eq!(u64::from(fact.bytes), fact.elements * u64::from(fact.width));
            let derive = |p: &crate::native_artifact::program::prepare::readonly_numeric::Proof,
                          zeros: &BTreeSet<usize>| {
                derive_map_first_use(&metadata.plan.facts(), p, site, &replacement, zeros)
            };
            assert!(
                derive(proof, &BTreeSet::new()).is_none(),
                "no assumed incoming private state"
            );
            let mut duplicate = proof.clone();
            duplicate.actions.push((
                site,
                Operation::Map {
                    replacement: replacement.clone(),
                },
            ));
            assert!(
                derive(&duplicate, &zeroes).is_none(),
                "another writer invalidates reuse"
            );
            let mut other_width = proof.clone();
            other_width.arrays[fact.target].width = 4;
            assert!(derive(&other_width, &zeroes).is_none());
            let mut local = proof.clone();
            local.arrays[fact.target].storage = ArrayStorage::PhaseLocal {
                value: replacement.source.output,
                extents: replacement.source.extents,
            };
            assert!(derive(&local, &zeroes).is_none());
            let mut changed_bank = proof.clone();
            changed_bank
                .map_banks
                .iter_mut()
                .find(|bank| bank.array == fact.target)
                .unwrap()
                .elements = 0;
            assert!(derive(&changed_bank, &zeroes).is_none());
            let mut duplicate_bank = proof.clone();
            duplicate_bank.map_banks.push(
                proof
                    .map_banks
                    .iter()
                    .find(|bank| bank.array == fact.target)
                    .unwrap()
                    .clone(),
            );
            assert!(derive(&duplicate_bank, &zeroes).is_none());
            // A changed metadata endpoint cannot manufacture a literal proof
            // for a different source range/capture.
            let mut changed = replacement.clone();
            changed.source.last = changed.source.first;
            let mut changed_proof = proof.clone();
            *changed_proof
                .actions
                .iter_mut()
                .find(|(at, _)| *at == site)
                .unwrap() = (
                site,
                Operation::Map {
                    replacement: changed.clone(),
                },
            );
            assert!(
                derive_map_first_use(
                    &metadata.plan.facts(),
                    &changed_proof,
                    site,
                    &changed,
                    &zeroes
                )
                .is_none()
            );
        }
    }
}

#[test]
fn transactional_map_first_use_facts_emit_only_on_the_certified_direct_source_sites() {
    let source = include_str!("../../../../../tests/fixtures/polybench/gramschmidt.mec");
    for artifact in artifacts(source) {
        let catalog = mech_stdlib::source_catalog();
        let fast = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
        let baseline = crate::native_artifact::program::compiler::emit_program_object_for_test(
            &artifact,
            &catalog,
            OptimizationPass::TransactionalMapFacts,
        )
        .unwrap();
        let unscheduled = crate::native_artifact::program::compiler::emit_program_object_for_test(
            &artifact,
            &catalog,
            OptimizationPass::PhaseProjectionConsumers,
        )
        .unwrap();
        let inspect = |metadata: serde_json::Value| {
            let rows = metadata["compiled_numeric_write_loops"].as_array().unwrap();
            let row = rows
                .iter()
                .find(|row| row["transactional_phase_certified"] == true)
                .unwrap();
            let sites = row["transactional_map_first_use_facts"]
                .as_array()
                .unwrap()
                .iter()
                .map(|fact| fact[0].as_u64().unwrap())
                .collect::<Vec<_>>();
            let fused_consumers = row["fused_projection_consumers"]
                .as_array()
                .into_iter()
                .flatten()
                .skip(1)
                .map(|site| site.as_u64().unwrap())
                .collect::<Vec<_>>();
            (sites, fused_consumers)
        };
        let (unfused_sites, _) = inspect(unscheduled.metadata());
        assert_eq!(unfused_sites.len(), 3);
        let (sites, fused_consumers) = inspect(fast.metadata());
        assert_eq!(fused_consumers.len(), 2);
        let expected = unfused_sites.into_iter()
            .filter(|site| !fused_consumers.contains(site))
            .collect::<Vec<_>>();
        assert_eq!(sites, expected);
        assert!(inspect(baseline.metadata()).0.is_empty());
    }
}

#[test]
fn transactional_map_first_use_facts_ablation_preserves_skips_aliases_caps_late_failure_and_retry()
{
    for source in [
        source(),
        late_failure_source(false),
        late_failure_source(true),
    ] {
        for artifact in artifacts(&source) {
            let catalog = mech_stdlib::source_catalog();
            let fast = JitProgramArtifact::compile(&artifact, &catalog).unwrap();
            let baseline = JitProgramArtifact::compile_for_test(
                &artifact,
                &catalog,
                OptimizationPass::TransactionalMapFacts,
            )
            .unwrap();
            let memory = NativeProgramLimitMode::NoLimits.memory_budget();
            for restored in [false, true] {
                for alias in [false, true] {
                    let mut outputs = vec![None; artifact.outputs().len()];
                    let mut old = outputs.clone();
                    for (n, fault) in [
                        (0, u64::MAX),
                        (1, u64::MAX),
                        (2, u64::MAX),
                        (2, 2),
                        (2, u64::MAX),
                    ] {
                        let args = arguments(&artifact, &memory, n, fault, alias);
                        for denial in 0..4 {
                            let mut limits = finite_limits();
                            match denial {
                                1 => limits.library.max_compute_work = Some(0),
                                2 => limits.library.max_cloned_bytes = Some(0),
                                3 => limits.library.max_output_elements = Some(1),
                                _ => {}
                            }
                            compare(
                                &fast,
                                &baseline,
                                &args,
                                &memory,
                                limits,
                                restored,
                                &mut outputs,
                                &mut old,
                            );
                        }
                    }
                    outputs.fill(None);
                    old.fill(None);
                }
            }
            assert_eq!(
                (memory.used_bytes(), memory.retained_snapshot_nodes()),
                (0, 0)
            );
        }
    }
}

#[test]
fn transactional_numeric_phases_post_write_recurrence_keeps_paid_prefix_and_aliases() {
    use crate::native_artifact::program::prepare::numeric_phase::post_write::PostWrite;
    let source = include_str!("../../../../../tests/fixtures/polybench/durbin.mec");
    let catalog = mech_stdlib::source_catalog();
    for artifact in artifacts(source) {
        let object = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
        let (fast, baseline) = pair(&artifact);
        let m = fast.descriptor().metadata();
        let mut supported = 0;
        for r in &m.closed_tails.regions {
            let Some(proof) = r.numeric.as_ref() else {
                continue;
            };
            let derive = |p| {
                PostWrite::derive(
                    &m.plan.facts(),
                    &m.numeric_maps,
                    &m.buffer_frames,
                    &m.scalar_aggregates,
                    &r.tail,
                    p,
                )
            };
            if let Some(prefix) = derive(proof) {
                supported += 1;
                assert!(prefix.write_site < prefix.first_constructor);
                assert_ne!(prefix.seed_tag, prefix.recurring_tag);
                let mut writable_capture = proof.clone();
                let other = writable_capture
                    .arrays
                    .iter_mut()
                    .find(|a| a.immutable_capture())
                    .unwrap();
                other.writable = true;
                assert!(derive(&writable_capture).is_none());
                let mut additional = proof.clone();
                additional.actions.push((
                    prefix.map_site,
                    proof.action(prefix.write_site).unwrap().clone(),
                ));
                assert!(derive(&additional).is_none());
            }
        }
        assert_eq!(supported, 1, "one source-proved paid continuation");
        let metadata = object.metadata();
        let rows = metadata["compiled_numeric_write_loops"].as_array().unwrap();
        assert!(
            rows.iter()
                .any(|r| r["transactional_phase_certified"] == true
                    && r["transaction_entry_funded_sites"]
                        .as_array()
                        .is_some_and(|sites| sites.len() == 3 && sites[0] == r["header"])
                    && r["transactional_post_write_recurrence"]
                        .as_array()
                        .is_some_and(|sites| sites.len() == 2)),
            "post-write certification: {:?}",
            rows.iter()
                .map(|r| &r["transactional_phase_decline"])
                .collect::<Vec<_>>()
        );
        let memory = NativeProgramLimitMode::NoLimits.memory_budget();
        for restored in [false, true] {
            let mut outputs = vec![None; artifact.outputs().len()];
            let mut old = outputs.clone();
            for (n, seed, alias, nan) in [
                (0, 0., false, false),
                (1, 1., false, false),
                (2, 0.25, false, false),
                (19, 0.25, false, false),
                (40, 0.25, false, false),
                (40, -0., false, false),
                (40, 0.25, true, false),
                (40, 0.25, false, true),
                (41, 0.25, false, false),
                (84, 0.25, false, false),
                (40, 0.25, false, false),
            ] {
                let mut r = (0..40).map(|i| seed / (1 + i) as f64).collect::<Vec<_>>();
                if nan {
                    r[18] = f64::from_bits(0x7ff8_0000_0000_0031);
                }
                let mut y = vec![0.5; 40];
                if seed == 0.0 {
                    y[0] = 0.0 - seed;
                }
                let mut args = super::numeric_maps::typed_arguments(
                    &artifact,
                    &memory,
                    &[
                        ("r", matrix(&r), &[40, 1]),
                        ("y", matrix(&y), &[40, 1]),
                        ("n", Data::U64(n), &[]),
                    ],
                );
                if alias {
                    let ix = |name| {
                        artifact
                            .inputs()
                            .iter()
                            .position(|a| {
                                mech_engine::decode_source_input_name(&a.name).as_deref()
                                    == Some(name)
                            })
                            .unwrap()
                    };
                    args[ix("y")] = args[ix("r")].clone();
                }
                let inputs = args.clone();
                let before = contents(&inputs);
                let success = compare(
                    &fast,
                    &baseline,
                    &args,
                    &memory,
                    finite_limits(),
                    restored,
                    &mut outputs,
                    &mut old,
                );
                if !nan && n <= 40 {
                    assert!(
                        success,
                        "finite input within the source extent must complete"
                    );
                }
                if n > 40 {
                    assert!(!success, "the original out-of-range read must fail");
                }
                if n == 19 || n == 41 {
                    for cap in [0, 1, 65536, 1 << 28] {
                        let mut limits = finite_limits();
                        limits.execution.max_work = cap;
                        let success = compare(
                            &fast,
                            &baseline,
                            &args,
                            &memory,
                            limits,
                            restored,
                            &mut outputs,
                            &mut old,
                        );
                        if cap == 0 {
                            assert!(!success, "zero work must preserve the original failure");
                        }
                    }
                    for cap in [0, 319, 320, 1 << 28] {
                        let mut limits = finite_limits();
                        limits.library.max_temporary_bytes = Some(cap);
                        compare(
                            &fast,
                            &baseline,
                            &args,
                            &memory,
                            limits,
                            restored,
                            &mut outputs,
                            &mut old,
                        );
                    }
                }
                assert_eq!(contents(&inputs), before);
            }
        }
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}

#[test]
fn transactional_bank_views_reach_complete_maps_and_post_write_reductions() {
    for (source, expected_geometry) in [
        (
            include_str!("../../../../../tests/fixtures/polybench/gramschmidt.mec"),
            [600, 20, 30],
        ),
        (
            include_str!("../../../../../tests/fixtures/polybench/durbin.mec"),
            [40, 40, 1],
        ),
    ] {
        for artifact in artifacts(source) {
            let catalog = mech_stdlib::source_catalog();
            let fast = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
            let baseline = crate::native_artifact::program::compiler::emit_program_object_for_test(
                &artifact,
                &catalog,
                OptimizationPass::TransactionalBankViews,
            )
            .unwrap();
            let geometry = |object: &serde_json::Value| {
                object["compiled_numeric_write_loops"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|row| row["transactional_phase_certified"] == true)
                    .flat_map(|row| row["transactional_bank_views"].as_array().into_iter().flatten())
                    .map(|view| view[2].clone())
                    .collect::<Vec<_>>()
            };
            assert!(geometry(&fast.metadata()).contains(&serde_json::json!(expected_geometry)));
            assert!(geometry(&baseline.metadata()).is_empty());
        }
    }
}

#[test]
fn transactional_projection_consumers_are_scheduled_together() {
    let source = include_str!("../../../../../tests/fixtures/polybench/gramschmidt.mec");
    for artifact in artifacts(source) {
        let catalog = mech_stdlib::source_catalog();
        let active = crate::native_artifact::emit_program_object(&artifact, &catalog).unwrap();
        let original = crate::native_artifact::program::compiler::emit_program_object_for_test(
            &artifact, &catalog, OptimizationPass::PhaseProjectionConsumers,
        ).unwrap();
        let present = |object: &serde_json::Value| {
            object["compiled_numeric_write_loops"].as_array().unwrap().iter()
                .any(|row| row["transactional_phase_certified"] == true
                    && row["fused_projection_consumers"].as_array().is_some_and(|s| s.len() == 3))
        };
        assert!(present(&active.metadata()));
        assert!(!present(&original.metadata()));
    }
}
