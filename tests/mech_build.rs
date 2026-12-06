#![cfg(feature = "build")]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use mech_core::{ParsedProgram, ResolvedOperationContract};
use mech_engine::decode_program_artifact_sections;

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "mech-build-cli-{label}-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn run_build(root: &Path, input: &Path, emit: &str, output: &Path, keep: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mech"));
    command
        .current_dir(root)
        .arg("--no-config")
        .arg("build")
        .arg(input)
        .arg("--emit")
        .arg(emit)
        .arg("--name")
        .arg("demo")
        .arg("--out")
        .arg(output)
        .arg("--workspace-root")
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg("--offline");
    if keep {
        command.arg("--keep-project");
    }
    command.output().unwrap()
}

fn run_configured_build(root: &Path, input: &Path, config: &Path, output: &Path) -> Output {
    run_configured_emit(
        root,
        input,
        config,
        "cargo-project",
        output,
        "configured-host-free",
    )
}

fn run_configured_emit(
    root: &Path,
    input: &Path,
    config: &Path,
    emit: &str,
    output: &Path,
    name: &str,
) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mech"))
        .current_dir(root)
        .arg("--config")
        .arg(config)
        .arg("build")
        .arg(input)
        .arg("--emit")
        .arg(emit)
        .arg("--name")
        .arg(name)
        .arg("--out")
        .arg(output)
        .arg("--workspace-root")
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg("--offline")
        .output()
        .unwrap()
}

fn assert_success(output: Output, label: &str) {
    assert!(
        output.status.success(),
        "{label} failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
}

fn assert_bytecode_artifact_is_fully_declared(bytecode: &Path) {
    let bytes = std::fs::read(bytecode).unwrap();
    let parsed = ParsedProgram::from_bytes(&bytes).unwrap();
    let artifact = decode_program_artifact_sections(&parsed.artifact).unwrap();
    assert!(!artifact.nodes().is_empty());
    for node in artifact.nodes() {
        let node = node
            .as_operation()
            .expect("build witness emits ordinary operations");
        assert!(matches!(
            artifact.contracts().get(node.contract),
            Some(ResolvedOperationContract::Declared(_))
        ));
    }
}

fn plan_digest(path: &Path) -> String {
    let plan: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    plan.get("plan_sha256")
        .and_then(serde_json::Value::as_str)
        .unwrap()
        .to_owned()
}

fn assert_workspace_project(project: &Path, cargo_target: &Path) {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = std::fs::read_to_string(project.join("Cargo.toml")).unwrap();

    let mut resolved = Vec::new();
    for suffix in manifest.split("path = \"").skip(1) {
        let path = suffix.split('"').next().unwrap();
        assert!(
            !Path::new(path).is_absolute(),
            "{} contains absolute Cargo path {path}",
            project.display()
        );
        if !path.starts_with("..") {
            continue;
        }
        let candidate = project.join(path);
        let resolved_path = candidate.canonicalize().unwrap_or_else(|error| {
            panic!(
                "failed to resolve Cargo path {} from {}: {error}",
                candidate.display(),
                project.display()
            )
        });
        assert!(resolved_path.starts_with(workspace));
        resolved.push(resolved_path);
    }
    resolved.sort();
    resolved.dedup();
    assert_eq!(
        resolved,
        [
            workspace.join("src/core").canonicalize().unwrap(),
            workspace.join("src/engine").canonicalize().unwrap(),
            workspace.join("src/runtime").canonicalize().unwrap(),
            workspace.join("src/syntax").canonicalize().unwrap(),
        ]
    );

    assert_eq!(
        std::fs::read_to_string(project.join("rust-toolchain.toml")).unwrap(),
        concat!(
            "[toolchain]\n",
            "channel = \"nightly-2026-03-03\"\n",
            "profile = \"minimal\"\n",
        ),
    );
    let output = Command::new("cargo")
        .current_dir(project)
        .arg("build")
        .arg("--manifest-path")
        .arg(project.join("Cargo.toml"))
        .arg("--locked")
        .arg("--offline")
        .env_remove("RUSTC_BOOTSTRAP")
        .env_remove("RUSTUP_TOOLCHAIN")
        .env("CARGO_TARGET_DIR", cargo_target)
        .output()
        .unwrap();
    assert_success(
        output,
        &format!("building exported project {}", project.display()),
    );
}

#[test]
fn bytecode_only_build_accepts_a_non_cargo_input_stem() {
    let root = temp_root("bytecode-non-cargo-stem");
    let source = root.join("2026-demo.mec");
    let bytecode = root.join("out.mecb");
    std::fs::write(&source, "answer := 42\nanswer\n").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_mech"))
        .current_dir(&root)
        .arg("--no-config")
        .arg("build")
        .arg(&source)
        .arg("--emit")
        .arg("bytecode")
        .arg("--out")
        .arg(&bytecode)
        .arg("--offline")
        .output()
        .unwrap();
    assert_success(output, "bytecode-only build with a non-Cargo input stem");
    assert!(bytecode.is_file());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn compute_metadata_round_trips_but_native_package_products_fail_before_writing() {
    let root = temp_root("compute-product-admission");
    let source = root.join("mixed.mec");
    let bytecode = root.join("mixed.mecb");
    std::fs::write(root.join("dep.mec"), "value := 1f32\n<+ value\n").unwrap();
    for (heading, placement) in [
        ("kernel @compute", mech_core::ComputePlacement::Compute),
        ("A1. kernel @cpu", mech_core::ComputePlacement::Cpu),
        ("É2. kernel @gpu", mech_core::ComputePlacement::Gpu),
    ] {
        std::fs::write(
            &source,
            format!(
                "+> math\n+> ./dep.mec\n\ncoordinator := 0f32\n\n{heading}\n\
                 -------------------------------------------------------------------------------\n\n\
                 seed := dep/value\nanswer := seed + 1f32\nanswer\n"
            ),
        )
        .unwrap();
        assert_success(
            run_build(&root, &source, "bytecode", &bytecode, false),
            "compute source to metadata bytecode",
        );
        let bytes = std::fs::read(&bytecode).unwrap();
        let parsed = ParsedProgram::from_bytes(&bytes).unwrap();
        assert!(!parsed.artifact.compute_regions.is_empty());
        let artifact = decode_program_artifact_sections(&parsed.artifact).unwrap();
        assert_eq!(artifact.compute_regions().len(), 1);
        let region = &artifact.compute_regions()[0];
        assert_eq!(region.name.as_ref(), "kernel");
        assert_eq!(region.placement, placement);
        assert!(!region.nodes.is_empty());
        assert!(
            artifact.inputs().is_empty(),
            "imported values must be bound"
        );
        assert_eq!(
            region.nodes.as_ref(),
            artifact
                .nodes()
                .iter()
                .map(|node| node.node)
                .collect::<Vec<_>>()
        );
        let copy = root.join("copied.mecb");
        assert_success(
            run_build(&root, &bytecode, "bytecode", &copy, false),
            "metadata bytecode copy",
        );
        assert_eq!(std::fs::read(copy).unwrap(), bytes);

        for (emit, keep, output) in [
            ("native", false, root.join("mixed-native")),
            ("cargo-project", false, root.join("mixed.cargo")),
            ("plan", false, root.join("mixed.build-plan.json")),
            ("bytecode", true, root.join("mixed-copy.mecb")),
        ] {
            for input in [&source, &bytecode] {
                let result = run_build(&root, input, emit, &output, keep);
                let stderr = String::from_utf8_lossy(&result.stderr);
                assert!(!result.status.success(), "{emit} unexpectedly succeeded");
                assert!(
                    stderr.contains("cannot package named compute regions"),
                    "{stderr}"
                );
                assert!(!output.exists(), "{emit} wrote {}", output.display());
                assert!(!PathBuf::from(format!("{}.project", output.display())).exists());
            }
        }
    }

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn distribution_source_bytecode_native_canary() {
    let root = temp_root("distribution-canary");
    let source = root.join("canary.mec");
    let bytecode = root.join("canary.mecb");
    let native = root.join(if cfg!(windows) {
        "canary-native.exe"
    } else {
        "canary-native"
    });
    std::fs::write(&source, "answer := 20.0 + 22.0\nanswer\n").unwrap();

    assert_success(
        run_build(&root, &source, "bytecode", &bytecode, false),
        "distribution canary source to bytecode",
    );
    assert_bytecode_artifact_is_fully_declared(&bytecode);
    assert_success(
        run_build(&root, &bytecode, "native", &native, false),
        "distribution canary bytecode to native",
    );

    let output = Command::new(&native).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert_success(output, "distribution canary native execution");
    assert_eq!(stdout.trim(), "42");

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn source_and_bytecode_cover_every_authoritative_build_emit() {
    let root = temp_root("all-emits");
    let workspace_export_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/mech/relocation-tests")
        .join(root.file_name().unwrap());
    let cargo_target = root.join("exported-cargo-target");
    let source = root.join("demo.mec");
    std::fs::write(&source, "answer := 42\nanswer\n").unwrap();

    let bytecode = root.join("exact-output.mecb");
    assert_success(
        run_build(&root, &source, "bytecode", &bytecode, false),
        "source to bytecode",
    );
    assert!(bytecode.is_file());

    let source_plan = root.join("source.build-plan.json");
    assert_success(
        run_build(&root, &source, "plan", &source_plan, true),
        "source to plan",
    );
    assert!(source_plan.is_file());
    assert!(
        root.join("source.build-plan.json.project/Cargo.lock")
            .is_file()
    );

    let source_project = workspace_export_root.join("source.cargo");
    assert_success(
        run_build(&root, &source, "cargo-project", &source_project, false),
        "source to Cargo project",
    );
    assert!(source_project.join("Cargo.toml").is_file());
    assert!(source_project.join("Cargo.lock").is_file());

    let external_project = root.join("external.cargo");
    assert_success(
        run_build(&root, &source, "cargo-project", &external_project, false),
        "source to external Cargo project",
    );
    assert!(external_project.join("Cargo.lock").is_file());

    let source_native = root.join("source-native-exact");
    assert_success(
        run_build(&root, &source, "native", &source_native, true),
        "source to native",
    );
    assert!(source_native.is_file());
    assert!(
        root.join("source-native-exact.project/Cargo.lock")
            .is_file()
    );
    let cached_manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/mech-native/projects")
        .join(plan_digest(&source_plan))
        .join("Cargo.toml");
    let cached_manifest_before_exports = std::fs::read(&cached_manifest).unwrap();

    let copied_bytecode = root.join("copied-exact.mecb");
    assert_success(
        run_build(&root, &bytecode, "bytecode", &copied_bytecode, true),
        "bytecode validation and copy",
    );
    assert_eq!(
        std::fs::read(&bytecode).unwrap(),
        std::fs::read(&copied_bytecode).unwrap()
    );
    assert!(root.join("copied-exact.mecb.project/Cargo.lock").is_file());

    let bytecode_plan = root.join("bytecode.build-plan.json");
    assert_success(
        run_build(&root, &bytecode, "plan", &bytecode_plan, false),
        "bytecode to plan",
    );
    assert_eq!(plan_digest(&source_plan), plan_digest(&bytecode_plan));

    let bytecode_project = workspace_export_root.join("deeply/nested/bytecode.cargo");
    assert_success(
        run_build(&root, &bytecode, "cargo-project", &bytecode_project, false),
        "bytecode to Cargo project",
    );
    assert!(bytecode_project.join("Cargo.lock").is_file());

    let bytecode_native = root.join("bytecode-native-exact");
    assert_success(
        run_build(&root, &bytecode, "native", &bytecode_native, false),
        "bytecode to native",
    );
    assert!(bytecode_native.is_file());

    for emit in ["bytecode", "plan", "native"] {
        let protected_output = root.join(format!("protected-{emit}"));
        let protected_bytes = format!("preserve-{emit}").into_bytes();
        std::fs::write(&protected_output, &protected_bytes).unwrap();
        std::fs::create_dir(project_output_path_for_test(&protected_output)).unwrap();

        let output = run_build(&root, &bytecode, emit, &protected_output, true);
        assert!(
            !output.status.success(),
            "{emit} unexpectedly overwrote an output with an occupied project sidecar",
        );
        assert!(
            String::from_utf8_lossy(&output.stderr)
                .contains("refusing to overwrite existing Cargo project output"),
        );
        assert_eq!(std::fs::read(&protected_output).unwrap(), protected_bytes);
    }

    for project in [
        &source_project,
        &external_project,
        &bytecode_project,
        &root.join("source.build-plan.json.project"),
        &root.join("source-native-exact.project"),
        &root.join("copied-exact.mecb.project"),
    ] {
        assert_workspace_project(project, &cargo_target);
    }
    assert_eq!(
        std::fs::read(&cached_manifest).unwrap(),
        cached_manifest_before_exports
    );

    std::fs::remove_dir_all(workspace_export_root).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

fn project_output_path_for_test(output: &Path) -> PathBuf {
    PathBuf::from(format!("{}.project", output.display()))
}

#[test]
fn host_free_build_preserves_configured_runtime_settings() {
    let root = temp_root("host-free-runtime-config");
    let source = root.join("calculation.mec");
    std::fs::write(&source, "answer := 42\nanswer\n").unwrap();
    let config = root.join("application.mcfg");
    std::fs::write(
        &config,
        r#"config := {runtime: {name: "configured-runtime", limits: {max-steps-per-turn: 47}, diagnostics: {trace-enabled: true, log-level: "debug"}}}"#,
    )
    .unwrap();
    let project = root.join("configured.cargo");

    assert_success(
        run_configured_build(&root, &source, &config, &project),
        "host-free configured Cargo project",
    );

    let plan: serde_json::Value =
        serde_json::from_slice(&std::fs::read(project.join("build-plan.json")).unwrap()).unwrap();
    assert_eq!(plan["application_kind"], "hosted");
    assert_eq!(plan["runtime_config"]["name"], "configured-runtime");
    assert_eq!(plan["runtime_config"]["limits"]["max_steps_per_turn"], 47);
    assert_eq!(plan["runtime_config"]["diagnostics"]["trace_enabled"], true);
    assert_eq!(plan["runtime_config"]["diagnostics"]["log_level"], "Debug");
    assert_eq!(plan["hosts"], serde_json::json!([]));
    assert_eq!(plan["run_grants"], serde_json::json!([]));

    let runtime = std::fs::read_to_string(project.join("src/runtime.rs")).unwrap();
    assert!(runtime.contains("\"configured-runtime\".to_string()"));
    assert!(runtime.contains("max_steps_per_turn: Some(47u64)"));
    assert!(runtime.contains("trace_enabled: true"));
    assert!(runtime.contains("log_level: LogLevel::Debug"));

    std::fs::remove_dir_all(root).unwrap();
}

fn compact_command(cwd: &Path, input: &Path, config: &Path, output: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mech"));
    command
        .current_dir(cwd)
        .args(["--no-config", "build"])
        .arg(input)
        .args([
            "--backend",
            "cranelift",
            "--emit",
            "compact-artifact",
            "--compiler-config",
        ])
        .arg(config)
        .arg("--out")
        .arg(output);
    command
}

fn compact_error(output: Output, expected: &str) {
    assert!(!output.status.success());
    let message = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(message.contains(expected), "{message}");
}

#[cfg(not(feature = "cranelift_build"))]
#[test]
fn compact_artifact_requires_enabled_cranelift() {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("out");
    let output = compact_command(
        root.path(),
        Path::new("missing.mec"),
        Path::new("missing.mcfg"),
        &dest,
    )
    .output()
    .unwrap();
    compact_error(output, "--features cranelift_build");
    assert!(!dest.exists());
}

#[test]
fn compact_artifact_rejects_incompatible_cli_arguments_before_input_access() {
    let root = tempfile::tempdir().unwrap();
    let dest = root.path().join("out");
    for (extra, expected) in [
        (&["--target", "host"][..], "--target"),
        (&["--name", "application"][..], "--name"),
        (&["--workspace-root", "."][..], "--workspace-root"),
        (&["--keep-project"][..], "--keep-project"),
        (&["--offline"][..], "--offline"),
        (
            &["--native-compile-limits", "missing.json"][..],
            "--native-compile-limits",
        ),
        (&["--scalar"][..], "--scalar"),
        (&["--fp-contract-loop"][..], "--fp-contract-loop"),
        (&["--profile", "debug"][..], "--profile debug"),
        (&["--debug"][..], "--debug"),
        (&["--trace"][..], "--trace"),
        (&["second.mec"][..], "one .mec or .mecb file"),
    ] {
        compact_error(
            compact_command(
                root.path(),
                Path::new("missing.mec"),
                Path::new("missing.mcfg"),
                &dest,
            )
            .args(extra)
            .output()
            .unwrap(),
            expected,
        );
        assert!(!dest.exists());
    }
    for (args, expected) in [
        (
            &[
                "--no-config",
                "build",
                "missing.mec",
                "--emit",
                "bytecode",
                "--compiler-config",
                "missing.mcfg",
            ][..],
            "requires `--emit compact-artifact`",
        ),
        (
            &[
                "build",
                "missing.mec",
                "--emit",
                "compact-artifact",
                "--backend",
                "cranelift",
            ][..],
            "--no-config",
        ),
        (
            &[
                "--no-config",
                "build",
                "missing.mec",
                "--emit",
                "compact-artifact",
            ][..],
            "--backend cranelift",
        ),
        (
            &[
                "--no-config",
                "build",
                "missing.mec",
                "--emit",
                "compact-artifact",
                "--backend",
                "cranelift",
            ][..],
            "--compiler-config",
        ),
        (
            &[
                "--no-config",
                "build",
                "missing.mec",
                "--emit",
                "compact-artifact",
                "--backend",
                "cranelift",
                "--compiler-config",
                "missing.mcfg",
            ][..],
            "--out",
        ),
        (
            &[
                "--config",
                "missing-runtime.mcfg",
                "build",
                "missing.mec",
                "--emit",
                "compact-artifact",
                "--backend",
                "cranelift",
            ][..],
            "does not accept `--config`",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_mech"))
            .current_dir(root.path())
            .args(args)
            .output()
            .unwrap();
        compact_error(output, expected);
        assert!(!dest.exists());
    }
}

#[cfg(feature = "cranelift_build")]
fn compact_json(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

#[cfg(feature = "cranelift_build")]
fn same_compact_products(before: &Path, after: &Path) {
    for product in [
        "program.o",
        "metadata.json",
        "program.mecb",
        "compiler.mcfg",
    ] {
        assert_eq!(
            std::fs::read(before.join(product)).unwrap(),
            std::fs::read(after.join(product)).unwrap(),
            "{product}"
        );
    }
}

#[cfg(feature = "cranelift_build")]
#[test]
fn compact_artifact_cli_ignores_process_settings_and_replays_after_relocation() {
    use sha2::{Digest, Sha256};
    use std::fs;

    let root = tempfile::tempdir().unwrap();
    let cwd = root.path().join("different-working-directory");
    let config_dir = root.path().join("settings");
    fs::create_dir(&cwd).unwrap();
    fs::create_dir(&config_dir).unwrap();
    let config = config_dir.join("compiler.mcfg");
    let input = root.path().join("main.mec");
    let source = include_str!("fixtures/compiler/compact-profile-package/checked-append.mec");
    fs::write(&input, source).unwrap();
    let unused = "0".repeat(64);
    let text = |root_tail: &str| {
        format!(
            r#"config := {{
        schema: "mech.compact-compiler-config.v1"
        policy: {{workers: 0 final_cleanup: :disabled direct_entry_literals: false}}
        legacy: [
            {{name: "MECH_COMPACT_BRANCH_ON_ZERO" value: ""}}
            {{name: "MECH_TERMINAL_BYTE_APPENDS" value: ""}}
        ]
        profiles: {{
            phase_block_layout: [{{symbol: :unmatched path: "profiles/missing.json" sha256: "{unused}"}}]
            {root_tail}
        }}
    }}"#
        )
    };
    fs::write(&config, text("")).unwrap();
    let mut profile = None;
    if cfg!(target_arch = "aarch64") {
        let sizing = root.path().join("sizing");
        assert_success(
            compact_command(&cwd, &input, &config, &sizing)
                .output()
                .unwrap(),
            "compact sizing witness",
        );
        let descriptor = compact_json(&sizing.join("metadata.json"));
        assert!(descriptor["terminal_byte_appends"].is_object());
        let code_bytes = descriptor["code_bytes"].as_u64().unwrap();
        let bytes = serde_json::to_vec(&serde_json::json!({
            "code_bytes": code_bytes,
            "reference_code_bytes": code_bytes,
            "alignment": 128,
            "exact_root_extent": true,
        }))
        .unwrap();
        let pin = format!("{:x}", Sha256::digest(&bytes));
        fs::create_dir(config_dir.join("profiles")).unwrap();
        fs::write(config_dir.join("profiles/tail.json"), &bytes).unwrap();
        fs::write(
            &config,
            text(&format!(
                r#"root_tail: {{path: "profiles/tail.json" sha256: "{pin}"}}"#
            )),
        )
        .unwrap();
        profile = Some((bytes, pin));
    }
    let reference = root.path().join("reference");
    let mut clean = compact_command(&cwd, &input, &config, &reference);
    for (key, _) in std::env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"MECH_") {
            clean.env_remove(key);
        }
    }
    assert_success(clean.output().unwrap(), "explicit compact compiler profile");
    let moved = root.path().join("moved");
    let package = root.path().join("before-relocation");
    assert_success(
        compact_command(&cwd, &input, &config, &package)
            .envs([
                ("MECH_COMPACT_COMPILE_THREADS", "four"),
                ("MECH_COMPACT_FUNCTION_ALIGNMENT_LOG2", "not an alignment"),
                ("MECH_COMPACT_ROOT_TAIL_PROFILE", "nonexistent.json"),
                ("MECH_PACKAGE_TEST_SENTINEL", "must not be captured"),
            ])
            .output()
            .unwrap(),
        "conflicting process settings",
    );
    same_compact_products(&reference, &package);
    let report = compact_json(&package.join("host-report.json"));
    let clean_report = compact_json(&reference.join("host-report.json"));
    assert_eq!(
        report["configuration"]["raw_settings_sha256"],
        clean_report["configuration"]["raw_settings_sha256"]
    );
    assert_eq!(
        report["configuration"]["raw_setting_count"],
        3 + profile.is_some() as u64
    );
    assert_eq!(report["configuration"]["typed_policy"]["workers"], "serial");
    let manifest = compact_json(&package.join("manifest.json"));
    assert_eq!(manifest["schema"], "mech.compact-artifact-package.v1");
    assert_eq!(manifest["kind"], "experimental_compact_object");
    assert_eq!(manifest["target_triple"], report["target_triple"]);
    for row in manifest["files"].as_array().unwrap() {
        let name = row["path"].as_str().unwrap();
        assert_ne!(name, "manifest.json");
        let bytes = fs::read(package.join(name)).unwrap();
        assert_eq!(row["bytes"].as_u64().unwrap(), bytes.len() as u64);
        assert_eq!(row["sha256"], format!("{:x}", Sha256::digest(bytes)));
    }
    assert_eq!(manifest["profiles"][0]["status"], "not_selected");
    assert!(!package.join("profiles/missing.json").exists());
    assert_eq!(
        fs::read(package.join("compiler.mcfg")).unwrap(),
        fs::read(&config).unwrap()
    );
    assert_eq!(
        manifest["input"]["source_pairing"],
        "retained-canonical-compilation"
    );
    fs::rename(&package, &moved).unwrap();
    fs::remove_dir_all(config_dir).unwrap();
    let replay = root.path().join("replay");
    assert_success(
        compact_command(
            &cwd,
            &moved.join("program.mecb"),
            &moved.join("compiler.mcfg"),
            &replay,
        )
        .output()
        .unwrap(),
        "replay relocated compact package",
    );
    same_compact_products(&moved, &replay);
    let provenance = compact_json(&replay.join("source-provenance.json"));
    assert_eq!(provenance["source_pairing"], "source-unpaired-bytecode");
    assert_eq!(provenance["roots"], serde_json::json!([]));
    if let Some((bytes, pin)) = profile {
        for location in [&moved, &replay] {
            assert_eq!(
                fs::read(location.join("profiles/tail.json")).unwrap(),
                bytes
            );
            let manifest = compact_json(&location.join("manifest.json"));
            assert_eq!(manifest["profiles"][1]["status"], "selected");
            assert_eq!(manifest["profiles"][1]["compiler_sha256"], pin);
            assert_eq!(manifest["profiles"][1]["packaged_sha256"], pin);
        }
    }
}

#[cfg(feature = "cranelift_build")]
#[test]
fn compact_artifact_numeric_cli_accepts_source_and_canonical_bytecode() {
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("numeric.mec");
    std::fs::write(
        &input,
        include_bytes!("../hosts/gpu/tests/fixtures/native/numeric-nullary-phases.mec"),
    )
    .unwrap();
    let config = root.path().join("compiler.mcfg");
    std::fs::write(
        &config,
        r#"config := {schema: "mech.compact-compiler-config.v1" policy: {workers: 2}}"#,
    )
    .unwrap();
    let source = root.path().join("source");
    let bytecode = root.path().join("bytecode");
    assert_success(
        compact_command(root.path(), &input, &config, &source)
            .output()
            .unwrap(),
        "numeric source",
    );
    assert_success(
        compact_command(
            root.path(),
            &source.join("program.mecb"),
            &config,
            &bytecode,
        )
        .output()
        .unwrap(),
        "numeric bytecode",
    );
    same_compact_products(&source, &bytecode);
    assert_eq!(
        compact_json(&bytecode.join("manifest.json"))["input"]["source_pairing"],
        "source-unpaired-bytecode"
    );
}
