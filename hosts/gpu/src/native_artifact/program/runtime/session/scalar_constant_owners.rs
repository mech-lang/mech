//! All-path source proof and exact complete-call scalar ownership obligations.
use super::call_cache_tests::artifacts;
use super::*;
use crate::native_artifact::{JitProgramArtifact, NativeProgramLimitMode};
const DURBIN: &str = include_str!("../../../../../tests/fixtures/polybench/durbin.mec");

#[test]
fn scalar_constant_owners_prove_words_and_additional_fixed_index_owners() {
    for artifact in artifacts(DURBIN) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
        for descriptor in [jit.descriptor(), &restored] {
            let metadata = descriptor.metadata();
            let constants = metadata.plan.constants();
            assert!(
                metadata
                    .constant_scalar_runs
                    .iter()
                    .any(|run| run.end - run.start >= 2),
                "the descriptor must prove a consecutive scalar run",
            );
            assert_eq!(constants.len(), 10);
            assert_eq!(
                metadata
                    .constant_scalar_claims
                    .iter()
                    .filter(|claim| claim.is_some())
                    .count(),
                7
            );
            let mode = NativeProgramLimitMode::NoLimits;
            let a = mode.memory_budget();
            let b = mode.memory_budget();
            let mut canonical = Prepared::new(descriptor, mode.execution(), &a).unwrap();
            let mut native = Prepared::new_complete(descriptor, mode.execution(), &b).unwrap();
            let indices = metadata
                .constant_index_claims
                .iter()
                .filter(|claim| claim.is_some())
                .count();
            assert!(
                indices > 0,
                "the new candidate must remove additional Index owners"
            );
            assert_eq!(
                native
                    .state
                    .as_ref()
                    .unwrap()
                    .constant_claims
                    .as_ref()
                    .unwrap()
                    .index_len(),
                indices
            );
            assert_eq!(
                native
                    .state
                    .as_ref()
                    .unwrap()
                    .constant_claims
                    .as_ref()
                    .unwrap()
                    .len(),
                7 + indices
            );
            assert!(canonical.state.as_ref().unwrap().constant_claims.is_none());
            let old = canonical.state.as_mut().unwrap();
            let new = native.state.as_mut().unwrap();
            assert_eq!(old.control.work.used(), new.control.work.used());
            assert_eq!(
                (
                    a.used_bytes(),
                    a.retained_nodes(),
                    a.retained_snapshot_nodes()
                ),
                (
                    b.used_bytes(),
                    b.retained_nodes(),
                    b.retained_snapshot_nodes()
                )
            );
            for (index, constant) in constants.iter().enumerate() {
                let word = metadata.plan.values()[constant.value().get() as usize]
                    .scalar_kind()
                    .is_some();
                assert_eq!(metadata.constant_scalar_claims[index].is_some(), word);
                let claimed = word || metadata.constant_index_claims[index].is_some();
                assert!(
                    old.arena
                        .native_entry_preview(constant.value().get(), &old.control.work)
                        .unwrap()
                        .is_some()
                );
                assert_eq!(
                    new.arena
                        .native_entry_preview(constant.value().get(), &new.control.work)
                        .unwrap()
                        .is_none(),
                    claimed
                );
                let canonical_bytes = old
                    .arena
                    .current_retained_bytes(constant.value().get(), &mut old.control.work)
                    .unwrap();
                let scoped_bytes = new
                    .arena
                    .current_retained_bytes(constant.value().get(), &mut new.control.work)
                    .unwrap();
                assert!(canonical_bytes.is_some());
                if claimed {
                    assert!(scoped_bytes.is_none());
                } else {
                    assert_eq!(canonical_bytes, scoped_bytes);
                }
            }
            assert_eq!(old.control.work.used(), new.control.work.used());
            drop((canonical, native));
            for budget in [a, b] {
                assert_eq!(
                    (
                        budget.used_bytes(),
                        budget.retained_nodes(),
                        budget.retained_snapshot_nodes()
                    ),
                    (0, 0, 0)
                );
            }
        }
    }
}

#[test]
fn scalar_constant_owners_preserve_complete_setup_denial_cleanup_and_retry() {
    let artifact = artifacts(DURBIN).into_iter().next().unwrap();
    let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
    let descriptor = jit.descriptor();
    let mode = NativeProgramLimitMode::NoLimits;
    let memory = mode.memory_budget();
    let canonical = Prepared::new(descriptor, mode.execution(), &memory).unwrap();
    let setup_work = canonical.state.as_ref().unwrap().control.work.used();
    drop(canonical);
    for cap in [0, 1, 1000, setup_work - 1, setup_work] {
        let mut limits = mode.execution();
        limits.execution.max_work = cap;
        let a = mode.memory_budget();
        let b = mode.memory_budget();
        let old = Prepared::new(descriptor, limits, &a);
        let new = Prepared::new_complete(descriptor, limits, &b);
        assert_eq!(old.is_ok(), new.is_ok());
        if let (Err(old), Err(new)) = (&old, &new) {
            assert_eq!(format!("{old:?}"), format!("{new:?}"));
        }
        drop((old, new));
        assert_eq!(
            (
                a.used_bytes(),
                a.retained_nodes(),
                b.used_bytes(),
                b.retained_nodes()
            ),
            (0, 0, 0, 0)
        );
    }
    for failure in [0, 1, 2, 3, 12, 13, 18, 19] {
        let a = mode.memory_budget();
        let b = mode.memory_budget();
        a.inject_snapshot_import_failure_after(failure);
        b.inject_snapshot_import_failure_after(failure);
        let old = Prepared::new(descriptor, mode.execution(), &a);
        let new = Prepared::new_complete(descriptor, mode.execution(), &b);
        assert_eq!(old.is_ok(), new.is_ok());
        if let (Err(old), Err(new)) = (&old, &new) {
            assert_eq!(format!("{old:?}"), format!("{new:?}"));
        }
        drop((old, new));
        assert_eq!(
            (
                a.used_bytes(),
                a.retained_nodes(),
                b.used_bytes(),
                b.retained_nodes()
            ),
            (0, 0, 0, 0)
        );
        b.inject_snapshot_import_failure_after(u32::MAX);
        drop(Prepared::new_complete(descriptor, mode.execution(), &b).unwrap());
        assert_eq!(b.used_bytes(), 0);
    }
}

#[test]
fn scalar_constant_owners_rebuild_private_proofs_and_preserve_scalar_outputs() {
    for source in ["1u64\n", "true\n", "1.0\n", "-7i64\n"] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            let original = &jit.descriptor().metadata().constant_scalar_claims;
            let decoded = &restored.metadata().constant_scalar_claims;
            assert_eq!(
                original.iter().map(Option::is_some).collect::<Vec<_>>(),
                decoded.iter().map(Option::is_some).collect::<Vec<_>>()
            );
            assert!(original.iter().any(Option::is_some));
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let mut outputs = vec![None; artifact.outputs().len()];
            jit.evaluate_into(&[], &mut outputs, mode.execution(), &memory)
                .unwrap();
            assert!(outputs.iter().all(Option::is_some));
            drop(outputs);
            assert_eq!(memory.used_bytes(), 0);
        }
    }
}

#[test]
fn scalar_constant_owners_decline_unproved_library_routes_without_hiding_other_words() {
    use crate::native_artifact::program::prepare::{
        call_routes::LibraryCallRoute, constant_owners,
    };
    let artifact = artifacts(DURBIN).into_iter().next().unwrap();
    let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
    let metadata = jit.descriptor().metadata();
    let mut routes = metadata.call_routes.to_vec();
    let ordinary =
        constant_owners::scalar_claims(&metadata.plan.facts(), &metadata.call_routes).unwrap();
    let source_words = metadata
        .plan
        .constants()
        .iter()
        .zip(&ordinary)
        .filter_map(|(constant, witness)| witness.is_some().then_some(constant.value()))
        .collect::<Vec<_>>();
    let site = metadata
        .plan
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let mech_engine::native_artifact::NativeIterationAction::LibraryCall {
                operands, ..
            } = block.action()
            else {
                return None;
            };
            (routes[site] != LibraryCallRoute::Canonical
                && operands.iter().any(|value| source_words.contains(value)))
            .then_some(site)
        })
        .unwrap();
    routes[site] = LibraryCallRoute::Canonical;
    let conservative = constant_owners::scalar_claims(&metadata.plan.facts(), &routes).unwrap();
    let original = ordinary.iter().filter(|v| v.is_some()).count();
    let remaining = conservative.iter().filter(|v| v.is_some()).count();
    assert!(remaining < original && remaining > 0);
}

#[test]
fn scalar_constant_owners_zero_constant_matrix_keeps_the_ordinary_canonical_bank() {
    let source = include_str!("../../../../../tests/fixtures/polybench/doitgen.mec");
    for artifact in artifacts(source) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        assert!(jit.descriptor().plan().constants().is_empty());
        let mode = NativeProgramLimitMode::NoLimits;
        let memory = mode.memory_budget();
        let prepared = Prepared::new_complete(jit.descriptor(), mode.execution(), &memory).unwrap();
        assert!(prepared.state.as_ref().unwrap().constant_claims.is_none());
        drop(prepared);
        assert_eq!(
            (
                memory.used_bytes(),
                memory.retained_nodes(),
                memory.retained_snapshot_nodes()
            ),
            (0, 0, 0)
        );
    }
}

#[test]
fn scalar_constant_owners_many_live_literals_keep_exact_setup_bills_in_fixed_word_storage() {
    for count in [1, 4, 5, 8, 9, 17, 33] {
        let source = (1..=count)
            .map(|n| format!("{n}u64"))
            .collect::<Vec<_>>()
            .join(" + ")
            + "\n";
        for artifact in artifacts(&source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let mode = NativeProgramLimitMode::NoLimits;
            let a = mode.memory_budget();
            let b = mode.memory_budget();
            let canonical = Prepared::new(jit.descriptor(), mode.execution(), &a).unwrap();
            let native = Prepared::new_complete(jit.descriptor(), mode.execution(), &b).unwrap();
            let bank = native
                .state
                .as_ref()
                .unwrap()
                .constant_claims
                .as_ref()
                .unwrap();
            assert_eq!(bank.len(), count);
            assert_eq!(
                bank.physical_bytes(),
                core::mem::size_of::<constant_claims::ConstantClaims>()
            );
            assert!(
                bank.physical_bytes() as u64
                    <= count as u64 * Value::memory_budget_claim_metadata_bytes()
            );
            assert_eq!(
                canonical.state.as_ref().unwrap().control.work.used(),
                native.state.as_ref().unwrap().control.work.used()
            );
            assert_eq!(
                (
                    a.used_bytes(),
                    a.retained_nodes(),
                    a.retained_snapshot_nodes()
                ),
                (
                    b.used_bytes(),
                    b.retained_nodes(),
                    b.retained_snapshot_nodes()
                )
            );
            drop((canonical, native));
            for budget in [a, b] {
                assert_eq!(
                    (
                        budget.used_bytes(),
                        budget.retained_nodes(),
                        budget.retained_snapshot_nodes()
                    ),
                    (0, 0, 0)
                );
            }
        }
    }
}
