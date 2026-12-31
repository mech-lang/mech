use super::*;

use mech_gpu::native_artifact::{CompactCompilationPolicy, CompileWorkers, FinalCleanupSchedule};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

use super::super::{BuildEmit, BuildProfile};

const SCALAR: &str = "value := word<u64>\ndelta := increment<u64>\nsum := value + delta\nsum\n";

fn source(root: &Path, text: &str) -> PreparedBuildInput {
    let path = root.join("main.mec");
    fs::write(&path, text).unwrap();
    let options = BuildOptions {
        paths: vec![path.to_str().unwrap().to_owned()],
        emit: BuildEmit::CompactArtifact,
        ieee_intermediates: None,
        backend: crate::cli::commands::build::BuildBackend::Cranelift,
        native_compile_limits: None,
        native_scalar: false,
        native_loop_fma: false,
        name: None,
        output_path: Some(PathBuf::from("package")),
        target: None,
        profile: BuildProfile::Release,
        config_path: None,
        compiler_config: None,
        library: Default::default(),
        no_config: true,
        workspace_root: None,
        keep_project: false,
        offline: false,
        debug: false,
        trace: false,
        rounds_per_step: 10_000,
    };
    let (prepared, config) = prepare_build_input(&options, "main", 0, true).unwrap();
    assert!(config.is_none());
    fs::remove_file(path).unwrap();
    prepared
}

fn saved(root: &Path, fields: &str) -> SavedConfig {
    let path = root.join("compiler.mcfg");
    fs::write(
        &path,
        format!("config := {{\n  schema: \"mech.compact-compiler-config.v1\"\n  {fields}\n}}\n"),
    )
    .unwrap();
    SavedConfig::load(&path).unwrap()
}

fn take_json(path: &Path) -> Json {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[test]
fn source_and_decoded_bytecode_match_the_retained_artifact_and_explicit_rust_inputs() {
    for (label, text) in [
        ("scalar", SCALAR),
        (
            "numeric",
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/hosts/gpu/tests/fixtures/native/numeric-nullary-phases.mec"
            )),
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let prepared = source(root.path(), text);
        let saved = saved(
            root.path(),
            r#"
            policy: {"workers": 2 "final_cleanup": :ordered "reuse_equivalent_vector_ir": false}
            legacy: [{name: "MECH_ARM64_INSERT_MASKED_FIELDS" value: "0"}]
        "#,
        );
        let explicit = NativeCompilerConfiguration::capture([(
            "MECH_ARM64_INSERT_MASKED_FIELDS".into(),
            "0".into(),
        )])
        .with_compact_policy(CompactCompilationPolicy {
            workers: Some(CompileWorkers::Two),
            final_cleanup: Some(FinalCleanupSchedule::Ordered),
            reuse_equivalent_vector_ir: Some(false),
            ..Default::default()
        });
        let PreparedBuildOrigin::CanonicalSource {
            _artifact: artifact,
            _sources: sources,
            ..
        } = &prepared.origin
        else {
            panic!("missing retained source owner");
        };
        let mut direct_report = NativeCompilationReport::default();
        let (object, descriptor) = emit_compact_closed_object_with_configuration_for_diagnostic(
            artifact,
            sources.function_catalog(),
            &explicit,
            false,
            Some(&mut direct_report),
        )
        .unwrap();
        let compiled = compile(&prepared, &saved.compiler).unwrap();
        assert_eq!(
            compiled.report["configuration"],
            direct_report.json(&descriptor)["configuration"],
        );
        let output = root.path().join("package");
        package::write(&output, &prepared.bytecode, &saved, &compiled).unwrap();
        let provenance = take_json(&output.join("source-provenance.json"));
        let input_utf8: Vec<u8> =
            serde_json::from_value(provenance["roots"][0]["source_utf8_bytes"].clone()).unwrap();
        assert_eq!(input_utf8, text.as_bytes(), "{label}");
        assert_eq!(provenance["source_pairing"], RETAINED_SOURCE_PAIRING);
        assert_eq!(
            fs::read(output.join("program.o")).unwrap(),
            object,
            "{label}"
        );
        assert_eq!(
            fs::read(output.join("metadata.json")).unwrap(),
            serde_json::to_vec(&descriptor).unwrap(),
            "{label}",
        );
        let bytecode = fs::read(output.join("program.mecb")).unwrap();
        assert_eq!(bytecode, prepared.bytecode, "{label}");
        let replay = PreparedBuildInput::source_unpaired_bytecode(bytecode);
        let decoded = compile(&replay, &saved.compiler).unwrap();
        assert_eq!(decoded.object, object, "{label}");
        assert_eq!(decoded.descriptor, descriptor, "{label}");
        assert_eq!(decoded.source_pairing, UNPAIRED_BYTECODE);
    }
}

#[test]
fn first_matching_selector_preserves_parse_and_missing_file_errors() {
    let root = tempfile::tempdir().unwrap();
    let prepared = source(root.path(), SCALAR);
    let plain = NativeCompilerConfiguration::capture([]);
    let baseline = compile(&prepared, &plain).unwrap();
    let symbol = baseline.descriptor["symbol"].as_str().unwrap();
    let profile = root.path().join("profiles/first.json");
    fs::create_dir(profile.parent().unwrap()).unwrap();
    fs::write(&profile, b"!").unwrap();
    let digest = digest(b"!");
    let saved = saved(
        root.path(),
        &format!(
            r#"
        profiles: {{
            "phase_register_weights": [
              {{symbol: "{symbol}" path: "profiles/first.json" sha256: "{digest}"}}
              {{symbol: "{symbol}" path: "profiles/missing.json" sha256: "{digest}"}}
            ]
        }}
    "#
        ),
    );
    let PreparedBuildOrigin::CanonicalSource {
        _artifact: artifact,
        _sources: sources,
        ..
    } = &prepared.origin
    else {
        panic!("missing retained source owner");
    };
    for missing in [false, true] {
        if missing {
            fs::remove_file(&profile).unwrap();
        }
        let mut report = NativeCompilationReport::default();
        let error = emit_compact_closed_object_with_configuration_for_diagnostic(
            artifact,
            sources.function_catalog(),
            &saved.compiler,
            false,
            Some(&mut report),
        )
        .unwrap_err();
        let report = report.json(&Json::Null);
        let rows = report["configuration"]["resolved_profiles"]
            .as_array()
            .unwrap();
        assert_eq!(rows.len(), 1, "{error}");
        assert_eq!(rows[0]["path"], profile.to_str().unwrap());
        if missing {
            assert_eq!(rows[0]["error_kind"], "NotFound");
        } else {
            assert_eq!(rows[0]["sha256"], digest);
            assert!(error.to_string().contains("expected value"), "{error}");
        }
    }
}

#[test]
fn successful_compilation_still_requires_declared_successful_profile_reads() {
    let root = tempfile::tempdir().unwrap();
    let prepared = source(root.path(), SCALAR);
    let pin = "a".repeat(64);
    let saved = saved(
        root.path(),
        &format!(
            r#"
        profiles: {{"phase_block_layout": [
            {{symbol: :unmatched path: "profiles/unused.json" sha256: "{pin}"}}
        ]}}
    "#
        ),
    );
    let mut emission = compile(&prepared, &saved.compiler).unwrap();
    let output = root.path().join("package");
    package::write(&output, &prepared.bytecode, &saved, &emission).unwrap();
    assert_eq!(
        take_json(&output.join("manifest.json"))["profiles"][0]["status"],
        "not_selected"
    );
    assert!(!output.join("profiles").exists());

    // The existing report can describe a failed read even when fallback emits.
    // Challenge publication with that state and two other invalid receipts.
    let profile = root.path().join("profiles/unused.json");
    let encoded: String = profile
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let path = profile.to_str().unwrap();
    let failure = root.path().join("failed-package");
    for (row, expected) in [
        (json!({"path": "undeclared"}), "undeclared profile"),
        (
            json!({"path": path, "path_os_bytes_hex": encoded, "error_kind": "NotFound"}),
            "could not read",
        ),
        (
            json!({"path": path, "path_os_bytes_hex": encoded, "sha256": "0".repeat(64)}),
            "does not match",
        ),
    ] {
        emission.report["configuration"]["resolved_profiles"] = json!([row]);
        let error = package::write(&failure, &prepared.bytecode, &saved, &emission).unwrap_err();
        assert!(error.display_message().contains(expected), "{error:?}");
        assert!(!failure.exists());
    }
}

#[cfg(target_arch = "aarch64")]
#[test]
fn changing_a_compiler_read_before_packaging_rejects_the_package() {
    let root = tempfile::tempdir().unwrap();
    let prepared = source(
        root.path(),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/compiler/compact-profile-package/checked-append.mec"
        )),
    );
    // Splitting on input length admits terminal appends and their checked entry.
    let branch_zero = r#"legacy: [
        {name: "MECH_COMPACT_BRANCH_ON_ZERO" value: ""}
        {name: "MECH_TERMINAL_BYTE_APPENDS" value: ""}
    ]"#;
    let baseline = compile(&prepared, &saved(root.path(), branch_zero).compiler).unwrap();
    assert!(baseline.descriptor["terminal_byte_appends"].is_object());
    let code_bytes = baseline.descriptor["code_bytes"].as_u64().unwrap();
    let bytes = serde_json::to_vec(&json!({
        "code_bytes": code_bytes,
        "reference_code_bytes": code_bytes,
        "alignment": 128,
        "exact_root_extent": true,
    }))
    .unwrap();
    let path = root.path().join("profiles/tail.json");
    fs::create_dir(path.parent().unwrap()).unwrap();
    fs::write(&path, &bytes).unwrap();
    let pin = digest(&bytes);
    let fields = format!(
        r#"
        {branch_zero}
        profiles: {{"root_tail": {{path: "profiles/tail.json" sha256: "{pin}"}}}}
    "#
    );
    let invalid = saved(root.path(), &fields.replace(&pin, &"0".repeat(64)));
    let saved = saved(root.path(), &fields);
    let compiled = compile(&prepared, &saved.compiler).unwrap();
    assert_eq!(
        compiled.report["configuration"]["resolved_profiles"][0]["sha256"],
        pin
    );
    let output = root.path().join("package");
    let error = package::write(&output, &prepared.bytecode, &invalid, &compiled).unwrap_err();
    assert!(error.display_message().contains("does not match"));
    assert!(!output.exists());
    fs::write(&path, b"changed between emission and packaging").unwrap();
    let error = package::write(&output, &prepared.bytecode, &saved, &compiled).unwrap_err();
    assert!(
        error
            .display_message()
            .contains("changed after compilation")
    );
    assert!(!output.exists());
    fs::write(&path, &bytes).unwrap();
    fs::write(root.path().join("compiler.mcfg"), b"changed after loading").unwrap();
    package::write(&output, &prepared.bytecode, &saved, &compiled).unwrap();
    assert_eq!(fs::read(output.join("profiles/tail.json")).unwrap(), bytes);
    assert_eq!(
        fs::read(output.join("compiler.mcfg")).unwrap(),
        saved.text.as_bytes()
    );
}
