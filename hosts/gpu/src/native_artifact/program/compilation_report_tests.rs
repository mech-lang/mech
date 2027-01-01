use super::{Measurements, NativeCompilationReport, NativeCompilerConfiguration};
#[test]
fn route_work_collection_requires_a_host_report() {
    assert!(Measurements(None).route_collector().is_none());
    let mut report = NativeCompilationReport::default();
    assert!(Measurements(Some(&mut report)).route_collector().is_some());
}

use crate::native_artifact::{
    CleanupVerification, CompactCompilationPolicy, CompileWorkers, FinalCleanupSchedule,
    FunctionAlignment, PhaseBodySharing,
    emit_compact_closed_object_with_configuration_for_diagnostic as compile,
};
use mech_core::FunctionCatalog;
use mech_engine::{CanonicalSourceFrontend, ProgramArtifact};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

fn input() -> (ProgramArtifact, std::sync::Arc<FunctionCatalog>) {
    let source = "value := word<u64>\nincrement := delta<u64>\nsum := value + increment\nsum\n";
    compile_source(source, DocumentId(173))
}

fn compile_source(
    source: &str,
    document: DocumentId,
) -> (ProgramArtifact, std::sync::Arc<FunctionCatalog>) {
    let parsed = parse_canonical_document(
        TextSnapshot::new(document, Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
    let catalog = mech_stdlib::source_catalog();
    let artifact = CanonicalSourceFrontend
        .compile_document_with_catalog(
            &DocumentSyntax::cast(parsed.syntax()).unwrap(),
            catalog.clone(),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    (artifact, catalog)
}

fn original_and_decoded(original: ProgramArtifact) -> [ProgramArtifact; 2] {
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    [original, decoded]
}

fn check_policy_equivalent(
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    legacy: &[(&str, &str)],
    request: CompactCompilationPolicy,
) -> serde_json::Value {
    let raw = NativeCompilerConfiguration::capture(
        legacy
            .iter()
            .map(|&(key, value)| (key.into(), value.into())),
    );
    let typed = NativeCompilerConfiguration::capture([]).with_compact_policy(request);
    let expected = compile(artifact, catalog, &raw, false, None).unwrap();
    let emitted = compile(artifact, catalog, &typed, false, None).unwrap();
    assert_eq!(emitted, expected, "{request:?}");
    emitted.1
}

#[test]
fn scalar_final_schedules_match_legacy_on_original_and_decoded() {
    use FinalCleanupSchedule::*;
    let (original, catalog) = input();
    for artifact in original_and_decoded(original) {
        check_policy_equivalent(
            &artifact,
            &catalog,
            &[],
            CompactCompilationPolicy::default(),
        );
        for (schedule, legacy) in [
            (Disabled, None),
            (Ordered, Some("ordered")),
            (Routes, Some("routes")),
            (BatchedRoutes, Some("batched-routes")),
            (LeanRoutes, Some("lean-routes")),
            (Full, Some("")),
        ] {
            let settings = legacy.map(|value| ("MECH_COMPACT_FINISH_CFG_CLEANUP", value));
            check_policy_equivalent(
                &artifact,
                &catalog,
                settings.as_slice(),
                CompactCompilationPolicy {
                    final_cleanup: Some(schedule),
                    ..CompactCompilationPolicy::default()
                },
            );
        }
    }
}

#[test]
fn numeric_phase_policies_match_legacy_on_original_and_decoded() {
    // The nullary fixture's read-only checked child returns a scalar. Compact
    // phase helpers require an array or result frame, and the private nested
    // path requires writes. Keep the fixture's root emission check.
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/native/numeric-nullary-phases.mec"
    ));
    let (original, catalog) = compile_source(source, DocumentId(174));
    for artifact in original_and_decoded(original) {
        check_policy_equivalent(
            &artifact,
            &catalog,
            &[],
            CompactCompilationPolicy::default(),
        );
    }

    // Use the existing read-only numeric result pattern for the phase matrix.
    // Returning the view and sum admits the frame. The final append selects
    // the existing concrete buffer storage for the phase call.
    let source = "+> sequence
fold(values<[u64]>, at<u64>, total<u64>) => <([u64],u64)>
  | (values, at, total) => ((at < 3u64)? | true => fold(values, at + 1u64, total + values[at + 1u64]) | false => (values, total)).
(view, sum) := fold(values<[u64]>, 0u64, 0u64)
sequence/append(view, sum)
";
    let (original, catalog) = compile_source(source, DocumentId(175));
    for artifact in original_and_decoded(original) {
        let check = |legacy: &[(&str, &str)], request| {
            let metadata = check_policy_equivalent(&artifact, &catalog, legacy, request);
            assert!(
                metadata["numeric_phases"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|phase| {
                        phase["symbol"]
                            .as_str()
                            .is_some_and(|symbol| symbol.starts_with("mech_compact_numeric_"))
                            && phase["code_bytes"].as_u64().is_some_and(|bytes| bytes > 0)
                    }),
                "the fold must emit a compact numeric phase for {request:?}",
            );
        };
        check(&[], CompactCompilationPolicy::default());
        for (workers, raw) in [
            (CompileWorkers::Serial, "0"),
            (CompileWorkers::One, "1"),
            (CompileWorkers::Two, "2"),
            (CompileWorkers::Three, "3"),
            (CompileWorkers::Four, "4"),
        ] {
            check(
                &[("MECH_COMPACT_COMPILE_THREADS", raw)],
                CompactCompilationPolicy {
                    workers: Some(workers),
                    ..CompactCompilationPolicy::default()
                },
            );
        }
        for verification in [CleanupVerification::Separate, CleanupVerification::Combined] {
            let both = [
                ("MECH_COMPACT_FINISH_CFG_CLEANUP", "batched-routes"),
                ("MECH_COMPACT_VERIFY_CLEANUP_ONCE", ""),
            ];
            let legacy = if verification == CleanupVerification::Separate {
                &both[..1]
            } else {
                &both[..]
            };
            check(
                legacy,
                CompactCompilationPolicy {
                    final_cleanup: Some(FinalCleanupSchedule::BatchedRoutes),
                    cleanup_verification: Some(verification),
                    ..CompactCompilationPolicy::default()
                },
            );
        }
        let both = [
            ("MECH_COMPACT_SHARE_PHASE_BODIES", ""),
            ("MECH_COMPACT_SHARE_PHASE_RELOCATIONS", ""),
        ];
        for (sharing, settings) in [
            (PhaseBodySharing::Disabled, &both[1..]),
            (PhaseBodySharing::IdenticalBodies, &both[..1]),
            (PhaseBodySharing::IdenticalBodiesWithRelocations, &both[..]),
        ] {
            check(
                settings,
                CompactCompilationPolicy {
                    phase_body_sharing: Some(sharing),
                    ..CompactCompilationPolicy::default()
                },
            );
        }
        for enabled in [false, true] {
            let vector = enabled.then_some(("MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR", ""));
            check(
                vector.as_slice(),
                CompactCompilationPolicy {
                    reuse_equivalent_vector_ir: Some(enabled),
                    ..CompactCompilationPolicy::default()
                },
            );
            let literals = enabled.then_some(("MECH_COMPACT_DIRECT_ENTRY_LITERALS", ""));
            check(
                literals.as_slice(),
                CompactCompilationPolicy {
                    direct_entry_literals: Some(enabled),
                    ..CompactCompilationPolicy::default()
                },
            );
        }
    }
}

#[test]
fn thin_lowering_retains_the_definition_table_stage_and_byte_limit() {
    use crate::native_artifact::{
        NativeCompileError, NativeCompileLimits, NativeProgramLimitMode, JitProgramArtifact,
        program::thin::emit_thin_program_object_with_limits,
    };
    let (artifact, catalog) = input();
    let limits = NativeCompileLimits {
        max_definition_table_bytes: 0,
        ..NativeProgramLimitMode::NoLimits.compilation()
    };
    for artifact in original_and_decoded(artifact) {
        let expected = JitProgramArtifact::compile_with_limits(&artifact, &catalog, limits)
            .err().expect("ordinary definition table must hit its byte limit");
        assert!(matches!(expected, NativeCompileError::DefinitionTableLimit {
            stage, required, limit: 0,
        } if !stage.is_empty() && required > 0));
        let error = emit_thin_program_object_with_limits(&artifact, &catalog, limits)
            .err().expect("thin lowering must apply the same byte limit");
        assert_eq!(error, expected);
    }
}

#[test]
fn ordinary_compilers_agree_on_preparation_and_the_first_denied_limit() {
    use crate::native_artifact::{
        JitProgramArtifact, NativeCompileError, NativeCompileLimits, NativeJitStrategy,
        NativeProgramLimitMode, emit_program_object_with_limits,
    };
    let (artifact, catalog) = input();
    let full = NativeProgramLimitMode::NoLimits.compilation();
    for artifact in original_and_decoded(artifact) {
        let emit = |limits| emit_program_object_with_limits(&artifact, &catalog, limits);
        let object = emit(full).unwrap();
        assert!(object.descriptor().code_bytes() > 0);
        for strategy in [NativeJitStrategy::Throughput, NativeJitStrategy::LowLatency] {
            let compile = |limits| JitProgramArtifact::compile_with_strategy(
                &artifact, &catalog, limits, strategy,
            );
            for limits in [
                NativeCompileLimits { max_nodes: 0, max_inputs: 0, max_definition_table_bytes: 0, ..full },
                NativeCompileLimits { max_inputs: 0, max_definition_table_bytes: 0, ..full },
                NativeCompileLimits { max_code_bytes: 0, max_definition_table_bytes: 0, ..full },
            ] {
                let error = compile(limits).err().unwrap();
                assert_eq!(Some(error.clone()), emit(limits).err());
                if limits.max_nodes == 0 {
                    assert!(matches!(error, NativeCompileError::Limit { dimension: "nodes", .. }));
                } else if limits.max_inputs == 0 {
                    assert!(matches!(error, NativeCompileError::Limit { dimension: "inputs", .. }));
                } else {
                    assert!(matches!(error, NativeCompileError::DefinitionTableLimit { .. }));
                }
            }
            let jit = compile(full).unwrap();
            assert!(jit.descriptor().code_bytes() > 0);
            assert_eq!(jit.descriptor().typed_ir_sha256(), object.descriptor().typed_ir_sha256());
            assert_eq!(jit.descriptor().metadata().visits, object.descriptor().metadata().visits);
        }
    }
}

#[test]
fn compact_preparation_honors_the_definition_table_budget() {
    use crate::native_artifact::program::compiler::emit_compact_numeric_object_with_limits;
    use crate::native_artifact::{NativeCompileLimits, NativeProgramLimitMode};

    let (artifact, catalog) = input();
    let limits = NativeProgramLimitMode::NoLimits.compilation();
    let emit = |limits| {
        emit_compact_numeric_object_with_limits(&artifact, &catalog, [], limits)
    };
    let error = emit(NativeCompileLimits {
        max_definition_table_bytes: 0,
        ..limits
    })
    .expect_err("a nonempty plan needs definition storage")
    .to_string();
    assert!(
        error.contains("DefinitionTableLimit") && error.contains("limit: 0"),
        "{error}"
    );
    emit(limits).unwrap();
}

#[test]
fn compact_reporting_and_disabled_feedback_cannot_move_a_physical_limit() {
    use crate::native_artifact::{
        NativeCompileError, NativeCompileLimits,
        program::{
            compact::profile_inputs::SelectedProfiles, compiler::emit_compact_with_selected_profiles,
        },
    };
    let (artifact, catalog) = compile_source("A<[f64]> ** B<[f64]>\n", DocumentId(178));
    let configurations = [
        NativeCompilerConfiguration::capture([]),
        NativeCompilerConfiguration::capture([("MECH_COMPACT_HISTORY_FEEDBACK".into(), "0".into())]),
    ];
    for artifact in original_and_decoded(artifact) {
        let run = |config: &NativeCompilerConfiguration,
                   report: Option<&mut NativeCompilationReport>,
                   limits: NativeCompileLimits| {
            emit_compact_with_selected_profiles(
                &artifact,
                &catalog,
                false,
                &config.0,
                &SelectedProfiles::new(),
                report,
                limits,
            )
        };
        let limits = NativeCompileLimits::default();
        let expected = run(&configurations[0], None, limits).unwrap();
        let stack = expected.1["stack_bytes"].as_u64().unwrap();
        let code = expected.1["code_bytes"].as_u64().unwrap();
        for (raw, config) in configurations.iter().enumerate() {
            for observed in [false, true] {
                for cap in [stack, stack - 1] {
                    let mut report = NativeCompilationReport::default();
                    let result = run(
                        config,
                        observed.then_some(&mut report),
                        NativeCompileLimits {
                            max_stack_bytes: cap,
                            max_code_bytes: code,
                            ..limits
                        },
                    );
                    if cap == stack {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert!(matches!(
                            result,
                            Err(NativeCompileError::Limit {
                                dimension: "stack_bytes",
                                required,
                                limit,
                            }) if required == stack && limit == cap
                        ));
                    }
                    if observed {
                        let json = report.json(&expected.1);
                        assert_eq!(json["configuration"]["raw_setting_count"], raw);
                        assert_eq!(json["object_sizes"]["text_bytes"], code);
                    }
                }
            }
        }
    }
}

#[test]
fn report_and_compile_workers_preserve_object_and_descriptor() {
    let (artifact, catalog) = input();
    for observe in [false, true] {
        let base = NativeCompilerConfiguration::capture([]);
        let expected = compile(&artifact, &catalog, &base, observe, None).unwrap();
        for workers in ["0", "1", "2", "3", "4"] {
            let config = NativeCompilerConfiguration::capture([(
                "MECH_COMPACT_COMPILE_THREADS".into(),
                workers.into(),
            )]);
            let mut report = NativeCompilationReport::default();
            let actual = compile(&artifact, &catalog, &config, observe, Some(&mut report)).unwrap();
            assert_eq!(actual, expected);
            let json = report.json(&actual.1);
            assert_eq!(json["schema"], "mech.native-compilation-report.v3");
            assert_eq!(json["configuration"]["raw_setting_count"], 1);
            assert_eq!(
                json["configuration"]["resolved_profiles"],
                serde_json::json!([])
            );
            let policy = json["configuration"]["typed_policy"].as_object().unwrap();
            assert_eq!(policy.len(), 7);
            assert!(policy.values().all(serde_json::Value::is_null));
            for field in [
                "raw_settings_sha256",
                "typed_policy_sha256",
                "resolved_profiles_sha256",
                "sha256",
            ] {
                assert_eq!(json["configuration"][field].as_str().unwrap().len(), 64);
            }
            assert_eq!(json["phase_observer"], observe);
            assert_eq!(json["compile_workers"], workers.parse::<usize>().unwrap());
            assert_eq!(json["object_sizes"]["object_file_bytes"], actual.0.len());
            assert!(
                json["object_sizes"]["function_body_bytes"]
                    .as_u64()
                    .unwrap()
                    > 0
            );
            assert_eq!(json["object_attempts"][0]["status"], "emitted");
            assert!(json["object_attempts"][0]["route_sequence_work"]["units"].is_array());
            assert!(json["stages"].as_array().unwrap().len() >= 6);
        }
    }
}

#[test]
fn explicit_defaults_override_raw_values_and_replacement_restores_inheritance() {
    let (artifact, catalog) = input();
    let raw = NativeCompilerConfiguration::capture(
        [
            ("MECH_COMPACT_COMPILE_THREADS", "4"),
            ("MECH_COMPACT_DIRECT_ENTRY_LITERALS", "0"),
            ("MECH_COMPACT_FINISH_CFG_CLEANUP", "routes"),
            ("MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR", "1"),
            ("MECH_COMPACT_SHARE_PHASE_BODIES", ""),
        ]
        .map(|(key, value)| (key.into(), value.into())),
    );
    let explicit = raw.clone().with_compact_policy(CompactCompilationPolicy {
        workers: Some(CompileWorkers::Serial),
        final_cleanup: Some(FinalCleanupSchedule::Disabled),
        cleanup_verification: Some(CleanupVerification::Separate),
        function_alignment: Some(FunctionAlignment::BackendDefault),
        phase_body_sharing: Some(PhaseBodySharing::Disabled),
        reuse_equivalent_vector_ir: Some(false),
        direct_entry_literals: Some(false),
    });
    let run = |configuration| {
        let mut report = NativeCompilationReport::default();
        let emitted =
            compile(&artifact, &catalog, configuration, false, Some(&mut report)).unwrap();
        let json = report.json(&emitted.1);
        (emitted, json)
    };
    let (legacy, inherited) = run(&raw);
    let (overridden, typed) = run(&explicit);
    let reset = explicit
        .clone()
        .with_compact_policy(CompactCompilationPolicy::default());
    let empty = NativeCompilerConfiguration::capture([]);
    assert_eq!(
        overridden,
        compile(&artifact, &catalog, &empty, false, None).unwrap()
    );
    assert_eq!(
        overridden,
        compile(&artifact, &catalog, &explicit, false, None).unwrap()
    );
    assert_eq!(
        legacy,
        compile(&artifact, &catalog, &reset, false, None).unwrap()
    );
    assert_eq!(run(&reset).1["configuration"], inherited["configuration"]);

    assert_eq!(inherited["compile_workers"], 4);
    assert_eq!(
        inherited["object_attempts"][0]["direct_entry_literals"],
        true
    );
    assert_eq!(typed["compile_workers"], 0);
    assert_eq!(typed["object_attempts"][0]["direct_entry_literals"], false);
    let inherited = &inherited["configuration"];
    let typed = &typed["configuration"];
    assert_eq!(
        typed["typed_policy"]["function_alignment"],
        "backend_default"
    );
    assert_eq!(typed["typed_policy"]["phase_body_sharing"], "disabled");
    assert_eq!(typed["typed_policy"]["reuse_equivalent_vector_ir"], false);
    assert_eq!(
        inherited["typed_policy"]["reuse_equivalent_vector_ir"],
        serde_json::Value::Null
    );
    assert_eq!(
        inherited["raw_settings_sha256"],
        typed["raw_settings_sha256"]
    );
    assert_eq!(
        inherited["resolved_profiles_sha256"],
        typed["resolved_profiles_sha256"]
    );
    assert_ne!(
        inherited["typed_policy_sha256"],
        typed["typed_policy_sha256"]
    );
    // The fixed raw map and empty selected-profile transcript are the same for both requests.
    assert_eq!(
        inherited["sha256"],
        "9815f0e898204c0cdf65858a70b82f25a61cc457eedcc02da562c4f54f981ebc"
    );
    assert_eq!(
        typed["sha256"],
        "f1f1829310400d1f0fdbadc1ee8431e4508b596a3ae0ea622a44f68012ef1720"
    );
}

#[cfg(target_arch = "aarch64")]
#[test]
fn distinct_alignments_are_isolated_in_alternating_and_concurrent_compiles() {
    let (artifact, catalog) = input();
    let configuration = |alignment: &str| {
        NativeCompilerConfiguration::capture([
            (
                "MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2".into(),
                alignment.into(),
            ),
            ("MECH_COMPACT_COMPILE_THREADS".into(), "2".into()),
        ])
    };
    let reference_a = compile(&artifact, &catalog, &configuration("4"), false, None).unwrap();
    let reference_b = compile(&artifact, &catalog, &configuration("7"), false, None).unwrap();
    assert_ne!(reference_a.0, reference_b.0);
    let request = |function_alignment| CompactCompilationPolicy {
        function_alignment: Some(function_alignment),
        ..CompactCompilationPolicy::default()
    };
    let same_raw = configuration("5");
    let a = same_raw
        .clone()
        .with_compact_policy(request(FunctionAlignment::Bytes16));
    let b = same_raw
        .clone()
        .with_compact_policy(request(FunctionAlignment::Bytes128));
    let report = |configuration, reference: &(Vec<u8>, serde_json::Value)| {
        let mut report = NativeCompilationReport::default();
        let actual = compile(&artifact, &catalog, configuration, false, Some(&mut report)).unwrap();
        assert_eq!(&actual, reference);
        report.json(&actual.1)
    };
    let report_a = report(&a, &reference_a);
    let report_b = report(&b, &reference_b);
    assert_eq!(
        report(&a, &reference_a)["configuration"],
        report_a["configuration"]
    );
    assert_eq!(
        report_a["configuration"]["raw_settings_sha256"],
        report_b["configuration"]["raw_settings_sha256"],
    );
    assert_ne!(
        report_a["configuration"]["sha256"],
        report_b["configuration"]["sha256"]
    );
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let run = |config: &NativeCompilerConfiguration| {
            let (artifact, catalog) = input();
            barrier.wait();
            compile(&artifact, &catalog, config, false, None).unwrap()
        };
        let first = scope.spawn(move || run(&a));
        let second = scope.spawn(move || run(&b));
        assert_eq!(first.join().unwrap(), reference_a);
        assert_eq!(second.join().unwrap(), reference_b);
    });
    let malformed = configuration("invalid");
    assert!(
        compile(&artifact, &catalog, &malformed, false, None)
            .unwrap_err()
            .to_string()
            .contains("function alignment")
    );
    let observed = compile(&artifact, &catalog, &malformed, true, None).unwrap();
    let valid_override = malformed
        .clone()
        .with_compact_policy(request(FunctionAlignment::Bytes16));
    assert_eq!(
        compile(&artifact, &catalog, &valid_override, true, None).unwrap(),
        observed
    );
    assert_eq!(
        compile(&artifact, &catalog, &valid_override, false, None).unwrap(),
        reference_a
    );
    let default =
        NativeCompilerConfiguration::capture([("MECH_COMPACT_COMPILE_THREADS".into(), "2".into())]);
    let expected_default = compile(&artifact, &catalog, &default, false, None).unwrap();
    let explicit_default =
        malformed.with_compact_policy(request(FunctionAlignment::BackendDefault));
    assert_eq!(
        compile(&artifact, &catalog, &explicit_default, false, None).unwrap(),
        expected_default
    );
    #[cfg(unix)]
    {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};
        let non_unicode = NativeCompilerConfiguration::capture([
            ("MECH_COMPACT_COMPILE_THREADS".into(), "2".into()),
            (
                "MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2".into(),
                OsString::from_vec(vec![0xff]),
            ),
        ]);
        assert_eq!(
            compile(&artifact, &catalog, &non_unicode, false, None).unwrap(),
            expected_default
        );
    }
}

#[cfg(target_arch = "aarch64")]
#[test]
fn inactive_profiles_and_early_errors_finish_input_identity() {
    use crate::native_artifact::program::{
        compact::profile_inputs::SelectedProfiles, compiler::emit_compact_with_selected_profiles,
    };

    fn require_send_sync<T: Send + Sync>() {}
    require_send_sync::<NativeCompilerConfiguration>();
    let (artifact, catalog) = input();
    let mut report = NativeCompilationReport::default();
    let selected = SelectedProfiles::with_reader(|path| panic!("unselected path: {path:?}"));
    let make = |alignment: &str| {
        NativeCompilerConfiguration::capture([
            (
                "MECH_COMPACT_ROOT_TAIL_PROFILE".into(),
                "missing root tail".into(),
            ),
            (
                "MECH_COMPACT_PHASE_BLOCK_LAYOUT".into(),
                "unused@missing layout".into(),
            ),
            (
                "MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2".into(),
                alignment.into(),
            ),
        ])
    };
    let run = |input: NativeCompilerConfiguration, report: &mut NativeCompilationReport| {
        emit_compact_with_selected_profiles(
            &artifact,
            &catalog,
            false,
            &input.0,
            &selected,
            Some(report),
            crate::native_artifact::NativeProgramLimitMode::NoLimits.compilation(),
        )
    };
    let (_, metadata) = run(make("4").clone(), &mut report).unwrap();
    let first = report.json(&metadata);
    assert_eq!(first["configuration"]["raw_setting_count"], 3);
    assert!(
        first["configuration"]["resolved_profiles"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let malformed = make("invalid").with_compact_policy(CompactCompilationPolicy {
        cleanup_verification: Some(CleanupVerification::Combined),
        ..CompactCompilationPolicy::default()
    });
    let error = run(malformed.clone(), &mut report).unwrap_err();
    assert!(error.to_string().contains("function alignment"));
    let failed = report.json(&serde_json::Value::Null);
    assert_ne!(
        failed["configuration"]["raw_settings_sha256"],
        first["configuration"]["raw_settings_sha256"]
    );
    assert_eq!(
        failed["configuration"]["resolved_profiles_sha256"],
        first["configuration"]["resolved_profiles_sha256"]
    );
    assert_ne!(
        failed["configuration"]["sha256"],
        first["configuration"]["sha256"]
    );
    assert_eq!(
        failed["configuration"]["typed_policy"]["cleanup_verification"],
        "combined"
    );
    assert_eq!(
        failed["configuration"]["typed_policy_sha256"],
        "2c7c05e0a685c3726e2e4ba7a5334018346f2f6b49338d9e8a751a0ee5d6d2c6",
    );
    assert!(failed["object_attempts"].as_array().unwrap().is_empty());

    let missing_factory = FunctionCatalog::empty();
    let reference = compile(&artifact, &missing_factory, &make("4"), false, None).unwrap_err();
    assert_eq!(
        compile(
            &artifact,
            &missing_factory,
            &malformed,
            false,
            Some(&mut report)
        )
        .unwrap_err(),
        reference,
    );
    let earlier = report.json(&serde_json::Value::Null);
    assert_eq!(earlier["stages"][0]["stage"], "native_plan");
    assert_eq!(earlier["configuration"], failed["configuration"]);
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod qualified {
    use super::*;
    use crate::native_artifact::{
        identity::hex,
        program::{
            compact::profile_inputs::SelectedProfiles,
            compiler::emit_compact_with_selected_profiles,
        },
    };
    use serde_json::Value;
    use sha2::{Digest, Sha256};
    use std::{
        cell::RefCell,
        collections::{BTreeMap, BTreeSet},
        fs, io,
        path::{Path, PathBuf},
        rc::Rc,
    };

    const LAYOUT: &str = "MECH_COMPACT_PHASE_BLOCK_LAYOUT";
    const WEIGHTS: &str = "MECH_COMPACT_PHASE_REGISTER_WEIGHTS";
    const ROOT_TAIL: &str = "MECH_COMPACT_ROOT_TAIL_PROFILE";
    const VECTOR: &str = "mech_compact_numeric_475_vector";
    const CHECKED_ROOT: &str = "mech_compact_closed_checked";
    const MIGRATED: [&str; 8] = [
        "MECH_COMPACT_COMPILE_THREADS",
        "MECH_COMPACT_FINISH_CFG_CLEANUP",
        "MECH_COMPACT_VERIFY_CLEANUP_ONCE",
        "MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2",
        "MECH_COMPACT_SHARE_PHASE_BODIES",
        "MECH_COMPACT_SHARE_PHASE_RELOCATIONS",
        "MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR",
        "MECH_COMPACT_DIRECT_ENTRY_LITERALS",
    ];
    type Settings = BTreeMap<String, String>;

    fn digest(bytes: &[u8]) -> String {
        hex(&Sha256::digest(bytes))
    }

    fn checked(path: &Path, hash: &Value) -> Vec<u8> {
        let bytes = fs::read(path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
        assert_eq!(digest(&bytes), hash.as_str().unwrap(), "{path:?}");
        bytes
    }

    fn paths(value: &str, key: &str, mut path: impl FnMut(&str) -> String) -> String {
        if key == ROOT_TAIL {
            return path(value);
        }
        value
            .split(';')
            .map(|entry| {
                let (symbol, relative) = entry.split_once('@').unwrap();
                format!("{symbol}@{}", path(relative))
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    fn expand(
        value: &str,
        key: &str,
        root: &Path,
        hashes: &Value,
        used: &mut BTreeSet<String>,
    ) -> String {
        paths(value, key, |name| {
            let resolved = root.join(name);
            checked(&resolved, &hashes[name]);
            used.insert(name.to_owned());
            resolved.to_str().unwrap().to_owned()
        })
    }

    fn recipe() -> (
        ProgramArtifact,
        std::sync::Arc<FunctionCatalog>,
        Settings,
        Value,
    ) {
        let recipe =
            PathBuf::from(std::env::var_os("NATIVE_COMPILER_QUALIFICATION_RECIPE").unwrap());
        let bench = PathBuf::from(std::env::var_os("NATIVE_COMPILER_BENCH_ROOT").unwrap());
        assert!(recipe.is_absolute() && bench.is_absolute());
        let candidate: Value = serde_json::from_slice(&fs::read(recipe).unwrap()).unwrap();
        assert_eq!(candidate["candidate_actor"], "word-mismatch-order");
        let base_dir = bench.join("experiments/mech/mechdeflate-81-v1");
        let base: Value = serde_json::from_slice(&checked(
            &base_dir.join("recipe.json"),
            &candidate["base_recipe_sha256"],
        ))
        .unwrap();
        let mut settings: Settings = serde_json::from_value(base["flags"].clone()).unwrap();
        let mut used = BTreeSet::new();
        for key in [LAYOUT, WEIGHTS] {
            let expanded = expand(
                &settings[key],
                key,
                &base_dir,
                &base["profile_inputs_sha256"],
                &mut used,
            );
            settings.insert(key.to_owned(), expanded);
        }
        assert_eq!(
            used,
            base["profile_inputs_sha256"]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect()
        );
        let packet = bench.join("experiments/mech/mechdeflate-cranelift-v1");
        let role = &candidate["roles"][candidate["candidate_actor"].as_str().unwrap()];
        used.clear();
        for (key, value) in role["settings_delta"].as_object().unwrap() {
            if value.is_null() {
                assert!(settings.remove(key).is_some());
            } else {
                let value = value.as_str().unwrap();
                let value = if [LAYOUT, WEIGHTS, ROOT_TAIL].contains(&key.as_str()) {
                    expand(
                        value,
                        key,
                        &packet,
                        &role["profile_inputs_sha256"],
                        &mut used,
                    )
                } else {
                    value.to_owned()
                };
                settings.insert(key.clone(), value);
            }
        }
        assert_eq!(
            used,
            role["profile_inputs_sha256"]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect()
        );
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../libraries/mechdeflate/mechdeflate.mec");
        assert_eq!(
            base["codec_source"],
            "hosts/gpu/tests/fixtures/native/compact-compiler-regression.mec"
        );
        let source = String::from_utf8(checked(&source, &base["codec_source_sha256"])).unwrap();
        let (artifact, catalog) = compile_source(&source, DocumentId(0x50524f47));
        (artifact, catalog, settings, role["artifacts"].clone())
    }

    fn copy_profiles(settings: &Settings, folder: &Path) -> Settings {
        let mut inputs = settings.clone();
        let mut copies = BTreeMap::new();
        for key in [LAYOUT, WEIGHTS, ROOT_TAIL] {
            if let Some(value) = settings.get(key) {
                let expanded = paths(value, key, |original| {
                    let next = copies.len();
                    copies
                        .entry(original.to_owned())
                        .or_insert_with(|| {
                            let dest = folder.join(format!("profile-{next}.json"));
                            fs::copy(original, &dest).unwrap();
                            dest.to_str().unwrap().to_owned()
                        })
                        .clone()
                });
                inputs.insert(key.to_owned(), expanded);
            }
        }
        inputs
    }

    fn capture(settings: &Settings) -> NativeCompilerConfiguration {
        NativeCompilerConfiguration::capture(
            settings
                .iter()
                .map(|(key, value)| (key.into(), value.into())),
        )
    }

    fn typed_encoder_configuration(
        settings: &Settings,
        legacy_workers: &str,
        workers: CompileWorkers,
    ) -> NativeCompilerConfiguration {
        for (key, value) in [
            ("MECH_COMPACT_COMPILE_THREADS", legacy_workers),
            ("MECH_COMPACT_FINISH_CFG_CLEANUP", "batched-routes"),
            ("MECH_COMPACT_VERIFY_CLEANUP_ONCE", "1"),
            ("MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2", "7"),
            ("MECH_COMPACT_SHARE_PHASE_RELOCATIONS", "1"),
            ("MECH_COMPACT_DIRECT_ENTRY_LITERALS", "1"),
        ] {
            assert_eq!(settings.get(key).map(String::as_str), Some(value), "{key}");
        }
        assert!(!settings.contains_key("MECH_COMPACT_SHARE_PHASE_BODIES"));
        assert!(!settings.contains_key("MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR"));

        let mut remaining = settings.clone();
        for key in MIGRATED {
            remaining.remove(key);
        }
        assert!(MIGRATED.iter().all(|key| !remaining.contains_key(*key)));
        assert!(
            settings
                .iter()
                .filter(|(key, _)| !MIGRATED.contains(&key.as_str()))
                .eq(remaining.iter())
        );
        capture(&remaining).with_compact_policy(CompactCompilationPolicy {
            workers: Some(workers),
            final_cleanup: Some(FinalCleanupSchedule::BatchedRoutes),
            cleanup_verification: Some(CleanupVerification::Combined),
            function_alignment: Some(FunctionAlignment::Bytes128),
            phase_body_sharing: Some(PhaseBodySharing::Disabled),
            reuse_equivalent_vector_ir: Some(false),
            direct_entry_literals: Some(true),
        })
    }

    fn profile_path(settings: &Settings, key: &str, symbol: &str) -> PathBuf {
        PathBuf::from(
            settings[key]
                .split(';')
                .find_map(|entry| {
                    let (name, relative) = entry.split_once('@').unwrap();
                    (name == symbol).then_some(relative)
                })
                .unwrap(),
        )
    }

    pub(super) fn run() {
        let (artifact, catalog, settings, expected) = recipe();
        let bytecode = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        assert_eq!(digest(&bytecode), expected["program.mecb"]);
        assert_eq!(settings["MECH_COMPACT_COMPILE_THREADS"], "2");
        assert!(!settings.contains_key("MECH_COMPACT_CCMP_IMMEDIATES"));
        assert!(!settings.contains_key("MECH_COMPACT_PAIR_ADMITTED_APPEND_STORES"));
        assert!(
            settings[WEIGHTS]
                .split(';')
                .filter_map(|entry| entry.split_once('@'))
                .all(|(symbol, _)| !matches!(
                    symbol,
                    CHECKED_ROOT | "mech_compact_closed_v1" | "mech_compact_closed_v2"
                ))
        );
        let check_artifacts = |mode: &str, actual: &(Vec<u8>, Value)| {
            assert_eq!(digest(&actual.0), expected["program.o"]);
            let expected_descriptor = if mode == "0" {
                "3c88e31701d637597d456d4717b210bd9b19cc5b92b9846eb3bd5ab3414f6ea3"
            } else {
                expected["metadata.json"].as_str().unwrap()
            };
            assert_eq!(
                digest(&serde_json::to_vec(&actual.1).unwrap()),
                expected_descriptor
            );
        };
        for (threads, workers) in [
            ("0", CompileWorkers::Serial),
            ("1", CompileWorkers::One),
            ("2", CompileWorkers::Two),
            ("4", CompileWorkers::Four),
        ] {
            let mut inputs = settings.clone();
            inputs.insert("MECH_COMPACT_COMPILE_THREADS".into(), threads.into());
            let baseline = compile(&artifact, &catalog, &capture(&inputs), false, None).unwrap();
            check_artifacts(threads, &baseline);
            let typed = typed_encoder_configuration(&inputs, threads, workers);
            let actual = compile(&artifact, &catalog, &typed, false, None).unwrap();
            assert_eq!(actual, baseline, "typed encoder workers {threads}");
            check_artifacts(threads, &actual);
            for mutation in ["baseline", "replace", "delete"] {
                let folder = tempfile::tempdir().unwrap();
                let local = copy_profiles(&inputs, folder.path());
                let vector = profile_path(&local, LAYOUT, VECTOR);
                let root = PathBuf::from(&local[ROOT_TAIL]);
                let ledger = Rc::new(RefCell::new(BTreeMap::new()));
                let reads = ledger.clone();
                let selected = SelectedProfiles::with_reader(move |path| {
                    *reads.borrow_mut().entry(path.to_owned()).or_insert(0) += 1;
                    let bytes = fs::read(path)?;
                    match mutation {
                        "replace" => fs::write(path, b"replaced after selected read")?,
                        "delete" => fs::remove_file(path)?,
                        _ => (),
                    }
                    Ok(bytes)
                });
                #[cfg(feature = "construction-census")]
                let before = cranelift_codegen::construction_census::snapshot();
                let mut report = NativeCompilationReport::default();
                let output = emit_compact_with_selected_profiles(
                    &artifact,
                    &catalog,
                    false,
                    &capture(&local).0,
                    &selected,
                    Some(&mut report),
                    crate::native_artifact::NativeProgramLimitMode::NoLimits.compilation(),
                )
                .unwrap();
                assert_eq!(output, baseline, "{threads}/{mutation}");
                assert_eq!(ledger.borrow().get(&vector), Some(&1));
                assert_eq!(ledger.borrow().get(&root), Some(&1));
                assert!(ledger.borrow().values().all(|count| *count == 1));
                let json = report.json(&output.1);
                let profiles = json["configuration"]["resolved_profiles"]
                    .as_array()
                    .unwrap();
                assert_eq!(profiles.len(), ledger.borrow().len());
                assert!(profiles.iter().all(|row| row["sha256"].as_str().is_some()));
                assert_eq!(json["compile_workers"], threads.parse::<usize>().unwrap());
                if mutation == "baseline" {
                    let mut row = serde_json::json!({
                        "workers": threads, "object_sha256": digest(&output.0),
                        "descriptor_sha256": digest(&serde_json::to_vec(&output.1).unwrap()),
                        "object_sizes": json["object_sizes"],
                        "attempts": json["object_attempts"],
                    });
                    #[cfg(feature = "construction-census")]
                    {
                        let after = cranelift_codegen::construction_census::snapshot();
                        row["census"] = serde_json::json!({
                            "cfg_builds": after.cfg_builds - before.cfg_builds,
                            "dom_builds": after.dominator_builds - before.dominator_builds,
                            "full_verifications": after.full_verifications - before.full_verifications,
                        });
                    }
                    #[cfg(not(feature = "construction-census"))]
                    {
                        row["census"] = serde_json::Value::Null;
                    }
                    eprintln!("qualified-encoder-work {}", row);
                }
            }
        }

        let folder = tempfile::tempdir().unwrap();
        let stale = copy_profiles(&settings, folder.path());
        let weights = profile_path(&stale, WEIGHTS, VECTOR);
        let mut stale_profile: Value =
            serde_json::from_slice(&fs::read(&weights).unwrap()).unwrap();
        stale_profile["expected_vcode"] = "obsolete VCode".into();
        fs::write(&weights, serde_json::to_vec(&stale_profile).unwrap()).unwrap();
        let error = compile(&artifact, &catalog, &capture(&stale), false, None).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("register frequency profile does not match lowered code"),
            "{error}"
        );

        let folder = tempfile::tempdir().unwrap();
        let mut checked = copy_profiles(&settings, folder.path());
        let weights = folder.path().join("checked-root-weights.json");
        fs::write(&weights, serde_json::to_vec(&stale_profile).unwrap()).unwrap();
        checked
            .get_mut(WEIGHTS)
            .unwrap()
            .push_str(&format!(";{CHECKED_ROOT}@{}", weights.to_str().unwrap()));
        let reads = Rc::new(RefCell::new(0));
        let observed = reads.clone();
        let selected = SelectedProfiles::with_reader(move |path| {
            let bytes = fs::read(path)?;
            if path == weights {
                *observed.borrow_mut() += 1;
                fs::remove_file(path).unwrap();
            }
            Ok(bytes)
        });
        let error = emit_compact_with_selected_profiles(
            &artifact,
            &catalog,
            false,
            &capture(&checked).0,
            &selected,
            None,
            crate::native_artifact::NativeProgramLimitMode::NoLimits.compilation(),
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("register frequency profile does not match lowered code"),
            "{error}"
        );
        assert_eq!(*reads.borrow(), 1);

        let folder = tempfile::tempdir().unwrap();
        let local = copy_profiles(&settings, folder.path());
        let missing = profile_path(&local, LAYOUT, VECTOR);
        let bytes = fs::read(&missing).unwrap();
        fs::remove_file(&missing).unwrap();
        let ledger = Rc::new(RefCell::new(Vec::new()));
        let reads = ledger.clone();
        let selected_path = missing.clone();
        let selected = SelectedProfiles::with_reader(move |path| {
            reads.borrow_mut().push(path.to_owned());
            if path == selected_path {
                let error = fs::read(path).unwrap_err();
                assert_eq!(error.kind(), io::ErrorKind::NotFound);
                fs::write(path, &bytes).unwrap();
                Err(error)
            } else {
                fs::read(path)
            }
        });
        let mut report = NativeCompilationReport::default();
        let typed = typed_encoder_configuration(&local, "2", CompileWorkers::Two);
        let result = emit_compact_with_selected_profiles(
            &artifact,
            &catalog,
            false,
            &typed.0,
            &selected,
            Some(&mut report),
            crate::native_artifact::NativeProgramLimitMode::NoLimits.compilation(),
        );
        assert!(result.is_err());
        assert!(missing.is_file());
        assert_eq!(
            ledger
                .borrow()
                .iter()
                .filter(|path| **path == missing)
                .count(),
            1
        );
        let report = report.json(&Value::Null);
        assert_eq!(
            report["configuration"]["typed_policy"]["direct_entry_literals"],
            true
        );
        let attempts = report["object_attempts"].as_array().unwrap();
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0]["status"], "failed");
        for attempt in attempts {
            assert!(
                attempt["route_sequence_work"]["units"]
                    .as_array()
                    .is_some_and(|units| !units.is_empty())
            );
        }
        assert_eq!(attempts[1]["status"], "failed");
        assert_eq!(attempts[0]["error"], attempts[1]["error"]);
        assert_eq!(attempts[0]["direct_entry_literals"], true);
        assert_eq!(attempts[1]["direct_entry_literals"], false);
        let failure = report["configuration"]["resolved_profiles"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["path"] == missing.to_str().unwrap())
            .unwrap();
        assert_eq!(failure["error_kind"], "NotFound");
        assert!(failure["os_error"].as_i64().is_some());
        assert!(failure.get("sha256").is_none());
        let next = compile(&artifact, &catalog, &typed, false, None).unwrap();
        check_artifacts(&settings["MECH_COMPACT_COMPILE_THREADS"], &next);
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[test]
#[ignore = "requires the pinned benchmark checkout and Apple arm64 qualification host"]
fn qualified_encoder_profile_resolution_and_retry() {
    qualified::run();
}

#[cfg(not(feature = "construction-census"))]
#[test]
fn simultaneous_compilations_keep_route_work_with_their_attempts() {
    let plain = NativeCompilerConfiguration::capture([]);
    let identity = NativeCompilerConfiguration::capture([(
        "MECH_IDENTITY_ROUTE_FORWARDING".into(),
        "1".into(),
    )]);
    let run = |config: &NativeCompilerConfiguration| {
        let (artifact, catalog) = input();
        let mut report = NativeCompilationReport::default();
        let artifact = compile(&artifact, &catalog, config, false, Some(&mut report)).unwrap();
        let attempts = report.json(&artifact.1)["object_attempts"].clone();
        attempts[0]["route_sequence_work"].clone()
    };
    let reference_plain = run(&plain);
    let reference_identity = run(&identity);
    assert_eq!(
        reference_plain["totals"]["identity_searches"]
            .as_u64()
            .unwrap()
            + 1,
        reference_identity["totals"]["identity_searches"]
            .as_u64()
            .unwrap()
    );
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let a = scope.spawn(|| {
            barrier.wait();
            run(&plain)
        });
        let b = scope.spawn(|| {
            barrier.wait();
            run(&identity)
        });
        assert_eq!(a.join().unwrap(), reference_plain);
        assert_eq!(b.join().unwrap(), reference_identity);
    });
}
