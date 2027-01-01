use super::*;
use mech_engine::{CanonicalSourceFrontend, ProgramArtifact};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

fn artifacts(source: &str) -> [ProgramArtifact; 2] {
    // The compressor includes long literal tables. Keep the production
    // limits unchanged and give this fixture a bounded test budget.
    let mut config = ParseConfig::default();
    config.limits.fuel *= 2;
    config.limits.max_events *= 2;
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(256), Revision(1), source).unwrap(),
        config,
    );
    assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
    let original = CanonicalSourceFrontend
        .compile_document_with_catalog(
            &DocumentSyntax::cast(parsed.syntax()).unwrap(),
            mech_stdlib::source_catalog(),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    [original, decoded]
}
fn prepared(artifact: &ProgramArtifact) -> PreparedNativeProgram {
    let catalog = mech_stdlib::source_catalog();
    let plan =
        mech_engine::native_artifact::lower_native_program_artifact_with_definition_table_limit(
            artifact,
            &catalog,
            u64::MAX,
        )
        .unwrap();
    PreparedNativeProgram::prepare(artifact, &catalog, plan).unwrap()
}

#[test]
fn private_fixed_nested_contract_leaves_ordinary_funding_refusal_intact() {
    let source = include_str!("../../../../tests/fixtures/native/numeric-private-fixed-nested.mec");
    for artifact in artifacts(source) {
        let prepared = prepared(&artifact);
        let metadata = prepared.metadata();
        let layout = Layout::derive(prepared.plan()).unwrap();
        let region = metadata
            .closed_tails
            .regions
            .iter()
            .find(|r| {
                r.numeric.as_ref().is_some_and(|p| {
                    p.phase
                        .as_ref()
                        .is_some_and(|s| s.checked_children && s.loops.len() == 2)
                })
            })
            .unwrap();
        let proof = region.numeric.as_ref().unwrap();
        let refusal = crate::native_artifact::program::prepare::readonly_numeric::derive_complete_for_diagnostic(
            &metadata.plan, &metadata.numeric_maps, &region.tail, &metadata.buffer_frames,
            &metadata.scalar_aggregates, &metadata.calls, &metadata.visits,
        ).unwrap_err();
        assert_eq!(
            refusal,
            "mutable children require current-account visit funding"
        );
        assert!(proof.phase.as_ref().unwrap().checked_children);
        assert_eq!(proof.exits.len(), 2);
        assert!(proof.exits.iter().all(|e| e.kind != ExitKind::Unsupported));
        let contract = PrivatePhase::derive(&prepared, region, &layout, false)
            .unwrap()
            .unwrap();
        assert!(contract.permits(proof));
        assert!(
            !contract.permits(&proof.clone()),
            "a copied proof has no authority at this boundary"
        );
        assert!(contract.handoffs.is_empty());
        assert_eq!(contract.packet_words(), 0);
    }
}

#[test]
fn private_fixed_nested_handoffs_are_exact_current_scalar_and_alias_exports() {
    let source = include_str!("../../../../tests/fixtures/native/numeric-nested-rebase.mec");
    for artifact in artifacts(source) {
        let prepared = prepared(&artifact);
        let layout = Layout::derive(prepared.plan()).unwrap();
        let mut handoffs = 0;
        for region in &prepared.metadata().closed_tails.regions {
            if let Some(contract) = PrivatePhase::derive(&prepared, region, &layout, false).unwrap()
            {
                let proof = region.numeric.as_ref().unwrap();
                let shadow = region.shadow.unwrap();
                let exports = contract.exports(shadow);
                for exit in &contract.handoffs {
                    handoffs += 1;
                    assert_eq!(proof.action(exit.site), Some(&Operation::Fallback));
                    assert!(
                        proof
                            .exits
                            .iter()
                            .any(|e| e.to == exit.site && e.kind == ExitKind::Unsupported)
                    );
                    assert_eq!(exports[&exit.site].len(), exit.exports.len());
                    for &(at, _) in &exports[&exit.site] {
                        assert!(at > 0 && at < contract.packet_words());
                    }
                    for &owner in &exit.owners {
                        assert!(
                            exit.outputs
                                .iter()
                                .any(|&(to, ref from)| to == owner
                                    && matches!(from, Output::Word(_)))
                        );
                    }
                }
            }
        }
        assert!(
            handoffs >= 2,
            "outer and nested collection boundaries must both export current state"
        );
    }
}

#[test]
fn private_fixed_nested_contract_declines_growing_storage() {
    let source = include_str!("../../../../tests/fixtures/native/numeric-nested-phase-growing.mec");
    for artifact in artifacts(source) {
        let prepared = prepared(&artifact);
        let layout = Layout::derive(prepared.plan()).unwrap();
        assert!(
            prepared
                .metadata()
                .closed_tails
                .regions
                .iter()
                .all(|region| {
                    PrivatePhase::derive(&prepared, region, &layout, false)
                        .unwrap()
                        .is_none()
                })
        );
    }
}

#[test]
fn private_immutable_default_views_require_the_exact_fixed_source_loan() {
    let source = include_str!("../../../../../../libraries/mechdeflate/mechdeflate.mec");
    for artifact in artifacts(source) {
        let prepared = prepared(&artifact);
        let layout = Layout::derive(prepared.plan()).unwrap();
        let mut immutable = 0;
        let mut mutable = 0;
        for region in &prepared.metadata().closed_tails.regions {
            let Some(contract) = PrivatePhase::derive(&prepared, region, &layout, false).unwrap()
            else {
                continue;
            };
            let proof = region.numeric.as_ref().unwrap();
            let arrays = contract.immutable_fixed_arrays(proof);
            for (array, view) in proof.arrays.iter().enumerate() {
                if view.writable || view.appends {
                    mutable += 1;
                    assert!(!arrays.contains(&array));
                }
            }
            immutable += arrays.len();
            assert!(contract.immutable_fixed_arrays(&proof.clone()).is_empty());
        }
        assert!(immutable > 0, "the input has a retained immutable lane");
        assert!(
            mutable > 0,
            "the updated data requires the unique-owner gate"
        );
    }
}

#[test]
fn complete_writer_must_contain_every_update_of_the_resumable_parent() {
    let outer = [1, 2, 3, 4, 5, 6, 7];
    let inner = [3, 4, 5, 6];
    let write = Operation::Write {
        array: 0,
        index: 1,
        incoming: 2,
    };
    let mut actions = vec![
        (1, Operation::Fallback),
        (4, write.clone()),
        (6, write.clone()),
    ];
    assert!(owns_updates(&outer, &actions, &inner));
    assert!(!owns_updates(&outer, &actions, &[3, 4, 5, 6, 8]));
    assert!(!owns_updates(&outer, &actions, &outer));
    assert!(!owns_updates(&outer, &actions, &[3, 4, 5]));
    assert!(!owns_updates(&outer, &actions[..1], &inner));
    actions.push((7, write));
    assert!(!owns_updates(&outer, &actions, &inner));
    actions.pop();
    actions.push((
        5,
        Operation::Append {
            array: 0,
            incoming: 2,
        },
    ));
    assert!(!owns_updates(&outer, &actions, &inner));
}

#[test]
fn full_writer_is_available_after_a_partial_parent_hands_off() {
    let example = include_str!("../../../../tests/fixtures/native/numeric-nested-rebase.mec");
    let (child, _) = example.split_once("\nwalk(").unwrap();
    let source = format!(
        "{child}\nanswer := child(nodes<[u16]>, 0u64, steps<u64>, checkpoint<u64>, reject<u64>)\nanswer"
    );
    for artifact in artifacts(&source) {
        let prepared = prepared(&artifact);
        let regions = &prepared.metadata().closed_tails.regions;
        let layout = Layout::derive(prepared.plan()).unwrap();
        let candidates = || {
            regions
                .iter()
                .enumerate()
                .filter_map(|(id, region)| {
                    let proof = region.numeric.as_ref()?;
                    let contract = PrivatePhase::derive(&prepared, region, &layout, false).unwrap();
                    (proof.writes() && (contract.is_some() || proof.exits.is_empty()))
                        .then_some((id, contract, None))
                })
                .collect::<Vec<_>>()
        };
        let mut selected = candidates();
        let parent = selected
            .iter()
            .find(|(_, p, _)| p.as_ref().is_some_and(|p| !p.handoffs.is_empty()))
            .expect("the remap returns control to the caller")
            .0;
        let child = selected
            .iter()
            .find(|(i, _, _)| regions[*i].tail.parent() == Some(regions[parent].iteration))
            .expect("the child has its own complete proof")
            .0;
        prefer_complete_writers(regions, &mut selected, &BTreeSet::new());
        assert!(selected.iter().all(|(id, _, _)| *id != parent));
        assert!(selected.iter().any(|(id, _, _)| *id == child));
        let required = BTreeSet::from([regions[parent].tail.header() as usize]);
        let mut pinned = candidates();
        prefer_complete_writers(regions, &mut pinned, &required);
        assert!(pinned.iter().any(|(id, _, _)| *id == parent));
    }
}
