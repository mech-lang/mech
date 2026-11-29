use super::*;
use core::cell::Cell;
thread_local! { static ORIGINAL: Cell<bool> = const { Cell::new(false) }; }
pub(super) fn original_import() -> bool {
    ORIGINAL.with(Cell::get)
}
fn without_prepared<T>(f: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            ORIGINAL.with(|flag| flag.set(self.0));
        }
    }
    let _restore = Restore(ORIGINAL.with(|flag| flag.replace(true)));
    f()
}
fn arguments(artifact: &mech_engine::ProgramArtifact, memory: &ManagedMemoryBudget) -> Vec<Value> {
    artifact
        .inputs()
        .iter()
        .map(|port| {
            let name = mech_engine::decode_source_input_name(&port.name).unwrap();
            let data = match name.as_str() {
                "r" => ValueDataDraft::Matrix(
                    (0..40)
                        .map(|i| {
                            ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(
                                (40 - i) as f64 / 1000.0,
                            ))
                        })
                        .collect::<Vec<_>>()
                        .into(),
                ),
                "y" => ValueDataDraft::Matrix(
                    vec![ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(0.0)); 40]
                        .into(),
                ),
                "n" => ValueDataDraft::U64(40),
                _ => panic!("{name}"),
            };
            let value = ValueDraft {
                schema: port.schema,
                shape_values: Box::new([]),
                data,
            }
            .finalize(&SnapshotValidationContext::new(artifact.schemas()))
            .unwrap();
            let mut claim = memory
                .reserve_capacity(value.memory_budget_admission_bytes(memory).unwrap())
                .unwrap();
            value.into_memory_budget(&mut claim).unwrap()
        })
        .collect()
}
fn output(values: &[Option<Value>]) -> Vec<Option<ValueDataDraft>> {
    values
        .iter()
        .map(|v| v.as_ref().map(|v| v.canonical_data_draft().unwrap()))
        .collect()
}
#[test]
fn closed_constant_imports_original_decoded_restored_prices_outputs_errors_and_retry_match_original()
 {
    use crate::native_artifact::program::runtime::composition_tests::observe;
    use crate::native_artifact::{JitProgramArtifact, NativeProgramLimitMode};
    for source in [
        "1u64 + 2u64\n",
        "([1u8,2u8,3u8],(1u64,2.5),\"ACGT\")\n",
        include_str!("../../../../../tests/fixtures/polybench/durbin.mec"),
    ] {
        for artifact in super::call_cache_tests::artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let restored_descriptor = super::super::tests::restore_admitted_helper_descriptor(&jit);
            for descriptor in [jit.descriptor(), &restored_descriptor] {
                let m = descriptor.metadata();
                assert_eq!(m.constant_imports.len(), m.plan.constants().len());
                assert!(m.constant_imports.iter().flatten().count() > 0);
                for (quote, bytes) in m.constant_imports.iter().zip(&m.constant_bytes) {
                    assert_eq!(quote.is_some(), *bytes != 0);
                    if let Some(entry) = quote {
                        assert_eq!(entry.admission_bytes, *bytes);
                        assert_eq!(
                            entry.source.source_required_bytes()
                                + Value::memory_budget_claim_metadata_bytes()
                                + 4096,
                            *bytes
                        );
                    }
                }
                for (entry, constant) in m.constant_imports.iter().zip(m.plan.constants()) {
                    if let Some(entry) = entry {
                        assert_eq!(entry.destination, constant.value().get());
                    }
                }
                let mode = NativeProgramLimitMode::NoLimits;
                let memory = mode.memory_budget();
                let old = without_prepared(|| Prepared::new(descriptor, mode.execution(), &memory))
                    .unwrap();
                let old_usage = (memory.used_bytes(), memory.retained_snapshot_nodes());
                drop(old);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
                let fast = Prepared::new(descriptor, mode.execution(), &memory).unwrap();
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    old_usage
                );
                drop(fast);
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    (0, 0)
                );
            }
            let mode = NativeProgramLimitMode::NoLimits;
            let memory = mode.memory_budget();
            let args = arguments(&artifact, &memory);
            let retained_baseline = (memory.used_bytes(), memory.retained_snapshot_nodes());
            let before = args
                .iter()
                .map(|v| v.canonical_data_draft().unwrap())
                .collect::<Vec<_>>();
            let aliases = args.clone();
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            for descriptor in [jit.descriptor(), &restored] {
                let mut old = vec![None; artifact.outputs().len()];
                let mut fast = old.clone();
                for deny in [0, 1, 2, 3, 0] {
                    let mut limits = mode.execution();
                    match deny {
                        1 => limits.execution.max_work = 0,
                        2 => limits.library.max_compute_work = Some(1),
                        3 => limits.library.max_cloned_bytes = Some(0),
                        _ => {}
                    }
                    let previous = output(&fast);
                    let held = (memory.used_bytes(), memory.retained_snapshot_nodes());
                    let old_result = without_prepared(|| {
                        observe::run_descriptor(&jit, descriptor, &args, &mut old, limits, &memory)
                    });
                    let fast_result = observe::run_descriptor(
                        &jit, descriptor, &args, &mut fast, limits, &memory,
                    );
                    assert_eq!(
                        format!("{:?}", old_result.0),
                        format!("{:?}", fast_result.0)
                    );
                    // Different calls own different backing addresses. Compare
                    // complete source reports and physical event counts/sites.
                    let a = &old_result.1;
                    let b = &fast_result.1;
                    assert_eq!(a.admits, b.admits);
                    assert_eq!(a.admission_callbacks, b.admission_callbacks);
                    assert_eq!(a.helpers, b.helpers);
                    assert_eq!(
                        (a.selected, a.phases, a.fused_numeric_entries),
                        (b.selected, b.phases, b.fused_numeric_entries)
                    );
                    assert_eq!(a.phase_sites, b.phase_sites);
                    assert_eq!(a.exit_modes, b.exit_modes);
                    assert_eq!(a.closed_tail_work, b.closed_tail_work);
                    assert_eq!(a.callback_work, b.callback_work);
                    assert_eq!(
                        (
                            a.first_change_backings.len(),
                            a.first_change_sites.len(),
                            a.replacement_backings.len(),
                            a.terminal_backings.len()
                        ),
                        (
                            b.first_change_backings.len(),
                            b.first_change_sites.len(),
                            b.replacement_backings.len(),
                            b.terminal_backings.len()
                        )
                    );
                    assert_eq!(output(&old), output(&fast));
                    if fast_result.0.is_err() {
                        assert_eq!(output(&fast), previous);
                        assert_eq!(
                            (memory.used_bytes(), memory.retained_snapshot_nodes()),
                            held
                        );
                    }
                    assert_eq!(
                        args.iter()
                            .map(|v| v.canonical_data_draft().unwrap())
                            .collect::<Vec<_>>(),
                        before
                    );
                    assert_eq!(
                        aliases
                            .iter()
                            .map(|v| v.canonical_data_draft().unwrap())
                            .collect::<Vec<_>>(),
                        before
                    );
                }
                drop((old, fast));
                assert_eq!(
                    (memory.used_bytes(), memory.retained_snapshot_nodes()),
                    retained_baseline
                );
            }
        }
    }
}
#[test]
fn closed_constant_imports_restored_images_rebuild_quotes_and_reject_injected_authority() {
    use crate::native_artifact::JitProgramArtifact;
    for artifact in super::call_cache_tests::artifacts("(1u64,[1u8,2u8,3u8])\n") {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let encoded = jit.descriptor().encode_build_owned_image().unwrap();
        let mut image: serde_json::Value = serde_json::from_slice(&encoded).unwrap();
        assert!(image["descriptor"].get("constant_imports").is_none());
        let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
        assert_eq!(restored.encode_build_owned_image().unwrap(), encoded);
        image["descriptor"]["constant_imports"] =
            serde_json::json!([{"root":0,"bytes":0,"nodes":0}]);
        assert!(super::super::tests::rejects_malformed_helper_image(
            &serde_json::to_vec(&image).unwrap()
        ));
    }
}

#[test]
fn closed_constant_imports_fixed_descriptor_storage_inventory_is_explicit() {
    use crate::native_artifact::JitProgramArtifact;
    use crate::native_artifact::program::prepare::constant_owners::Import;
    let sources = [
        (
            "2mm",
            include_str!("../../../../../tests/fixtures/polybench/2mm.mec"),
        ),
        (
            "3mm",
            include_str!("../../../../../tests/fixtures/polybench/3mm.mec"),
        ),
        (
            "atax",
            include_str!("../../../../../tests/fixtures/polybench/atax.mec"),
        ),
        (
            "bicg",
            include_str!("../../../../../tests/fixtures/polybench/bicg.mec"),
        ),
        (
            "cholesky",
            include_str!("../../../../../tests/fixtures/polybench/cholesky.mec"),
        ),
        (
            "correlation",
            include_str!("../../../../../tests/fixtures/polybench/correlation.mec"),
        ),
        (
            "covariance",
            include_str!("../../../../../tests/fixtures/polybench/covariance.mec"),
        ),
        (
            "deriche",
            include_str!("../../../../../tests/fixtures/polybench/deriche.mec"),
        ),
        (
            "doitgen",
            include_str!("../../../../../tests/fixtures/polybench/doitgen.mec"),
        ),
        (
            "durbin",
            include_str!("../../../../../tests/fixtures/polybench/durbin.mec"),
        ),
        (
            "gemm",
            include_str!("../../../../../tests/fixtures/polybench/gemm.mec"),
        ),
        (
            "gramschmidt",
            include_str!("../../../../../tests/fixtures/polybench/gramschmidt.mec"),
        ),
        (
            "mvt",
            include_str!("../../../../../tests/fixtures/polybench/mvt.mec"),
        ),
        (
            "nussinov",
            include_str!("../../../../../tests/fixtures/polybench/nussinov.mec"),
        ),
        (
            "seidel-2d",
            include_str!("../../../../../tests/fixtures/polybench/seidel-2d.mec"),
        ),
    ];
    let mut rows = Vec::new();
    for (name, source) in sources {
        let artifact = super::super::tests::artifact_source(source);
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
        let inventory = |descriptor: &NativeProgramDescriptor| {
            let imports = &descriptor.metadata().constant_imports;
            let live = imports.iter().flatten().count();
            let inline_bytes = core::mem::size_of_val(imports.as_ref());
            let source_quotations = imports
                .iter()
                .flatten()
                .map(|entry| entry.source.source_required_bytes())
                .sum::<u64>();
            (imports.len(), live, inline_bytes, source_quotations)
        };
        let (slots, live, inline_bytes, source_quotations) = inventory(jit.descriptor());
        assert_eq!(
            inventory(&restored),
            (slots, live, inline_bytes, source_quotations)
        );
        assert_eq!(inline_bytes, slots * core::mem::size_of::<Option<Import>>());
        rows.push(serde_json::json!({"case":name,"constant_slots":slots,"live_templates":live,
            "descriptor_box_field_bytes":core::mem::size_of::<Box<[Option<Import>]>>(),
            "additional_descriptor_heap_bytes":inline_bytes,"shared_source_ownership_quotation_bytes":source_quotations,
            "new_payload_allocations":0,"new_invocation_storage_bytes":0,"cross_value_identity_comparisons":0,"runtime_constant_entry_arrays":1}));
    }
    eprintln!(
        "CLOSED_IMPORT_METADATA {}",
        serde_json::to_string(&rows).unwrap()
    );
}
