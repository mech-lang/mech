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

#[cfg(feature = "cranelift_build")]
#[test]
fn compact_numeric_host_validates_each_floating_input_before_calling_the_entry() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("boundary.mec");
    let packet = root.path().join("packet.txt");
    std::fs::write(&source, "a := x<f64>\nb := m<[f64]:1,2>\n(a, b)\n").unwrap();
    let app = root
        .path()
        .join(format!("boundary{}", std::env::consts::EXE_SUFFIX));
    assert_success(
        Command::new(env!("CARGO_BIN_EXE_mech"))
            .current_dir(root.path())
            .args(["--no-config", "build"])
            .arg(&source)
            .args(["--backend", "compact", "--out"])
            .arg(&app)
            .output()
            .unwrap(),
        "compact numeric host",
    );
    let run = |value: &str| {
        std::fs::write(&packet, value).unwrap();
        Command::new(&app).arg(&packet).output().unwrap()
    };
    for bad in ["NaN", "inf", "-inf", "1e400"] {
        for (name, input) in [
            ("x", format!("x {bad}\nm 1 2 1 2")),
            ("m", format!("x 1\nm 1 2 1 {bad}")),
        ] {
            let result = run(&input);
            assert!(
                !result.status.success() && result.stdout.is_empty(),
                "{input}"
            );
            let reason = String::from_utf8_lossy(&result.stderr);
            assert!(
                reason.contains(&format!("invalid shape, value or length for {name}")),
                "{reason}"
            );
        }
    }
    let valid = run("x -0.0\nm 1 2 1 5e-324");
    assert!(valid.status.success(), "{valid:?}");
    let bits: Vec<_> = std::str::from_utf8(&valid.stdout)
        .unwrap()
        .split_whitespace()
        .map(|s| s.parse::<f64>().unwrap().to_bits())
        .collect();
    assert_eq!(
        bits,
        [
            (-0.0f64).to_bits(),
            1f64.to_bits(),
            2f64.to_bits(),
            1f64.to_bits(),
            1
        ]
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

#[cfg(all(
    feature = "cranelift_build",
    feature = "standard_source",
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
#[test]
#[ignore = "explicit public CLI thin build and standalone execution"]
fn public_thin_host_composes_indexed_counts_with_general_table_sort() {
    use std::collections::BTreeMap;
    use std::fs;

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let config = root.join("run.mcfg");
    fs::write(
        &config,
        r#"config := {run: {grants: [
  {target: "cli/stdin" operations: ["read"] paths: ["text"]}
  {target: "cli/stdout" operations: ["write"] paths: ["line"]}
]}}"#,
    )
    .unwrap();
    let program = r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout

keys<[u64?]> := text/lines(@input/text)
ids := [id | id<u64> <- keys]
distinct<{u64}> := ids
bins<[u64]> := distinct
counts := [sequence/length([id | id <- ids, id == bin]) | bin <- bins]
inventory := | count<u64> id<u64> | counts bins |
order := inventory_sort-indices([(.count, :desc), (.id, :asc)])
ranked := bins[order]
head := ranked[1..=3]
tail := ranked[-1..=-3]
first := head[1]
second := head[2]
third := head[3]
last := tail[1]
penultimate := tail[2]
antepenultimate := tail[3]
@output/line <- first<string>
@output/line <- second<string>
@output/line <- third<string>
@output/line <- last<string>
@output/line <- penultimate<string>
@output/line <- antepenultimate<string>
"#;

    let prefix = program.split_once("ranked := bins[order]").unwrap().0;
    let selected_index_program = format!(
        "{prefix}{}",
        r#"head := bins[order[1..=3]]
first := head[1]
second := head[2]
third := head[3]
@output/line <- first<string>
@output/line <- second<string>
@output/line <- third<string>
"#
    );

    let dense = "003\n003\n010\n905\n905\n902\n902\n033\n901\n904\n999\n904";
    let batch = format!("{dense}\n{dense}\n{dense}\n");
    let inline_capacity = "001\n002\n003\n004\n".repeat(1024);
    // Cross the dense rank threshold with repeated low counts, including
    // ties at both ends of the ordering.
    let small_frequencies: String = (840..1000)
        .flat_map(|id| std::iter::repeat_n(format!("{id:03}\n"), id % 7 + 1))
        .collect();
    let payloads = [
        small_frequencies,
        inline_capacity[..inline_capacity.len() - 1].to_owned(),
        inline_capacity.clone(),
        format!("{inline_capacity}0"),
        dense.to_string(),
        batch.clone(),
        batch.replace("905\n", "90:\n"),
        batch.trim_end().to_owned(),
        dense.replace('\n', "\r\n") + "\r\n",
        dense.replace("\n901\n", "\n0:1\n"),
        dense.to_owned() + "\r\n18446744073709551615\n18446744073709551616\n é\n",
        format!("{dense}\n{}905\n", "007\n".repeat(80)),
        "000\r\n999\r\n000\r\n001\r\n000".to_string(),
        "003\n009\n004".to_string(),
        "003\n009".to_string(),
    ];

    for (name, extra, max_stack_bytes) in [
        ("private", "", None),
        ("selected-index", "", None),
        ("small-stack", "", Some(1024)),
        ("counter-sized-stack", "", Some(4096)),
        (
            "shared-head",
            "head-count := head_length\n@output/line <- head-count<string>\n",
            None,
        ),
        (
            "shared-counts",
            "bin-count := counts_length\n@output/line <- bin-count<string>\n",
            None,
        ),
        (
            "observed",
            "id-count := ids_length\nrank-count := ranked_length\n\
             @output/line <- id-count<string>\n@output/line <- rank-count<string>\n",
            None,
        ),
    ] {
        let source = root.join(format!("{name}.mec"));
        let selected_index = name == "selected-index";
        let source_code = if selected_index {
            selected_index_program.as_str()
        } else {
            program
        };
        fs::write(&source, source_code.to_owned() + extra).unwrap();
        let executable = root.join(name);
        let mut command = Command::new(env!("CARGO_BIN_EXE_mech"));
        command
            .current_dir(root)
            .args(["build", "--backend", "cranelift", "--host", "thin"])
            .args([
                "--profile",
                "release",
                "--keep-project",
                "--offline",
                "--workspace-root",
            ])
            .arg(env!("CARGO_MANIFEST_DIR"))
            .arg("--config")
            .arg(&config)
            .arg("--out")
            .arg(&executable);
        if let Some(max_stack_bytes) = max_stack_bytes {
            let limits = root.join(format!("{name}.json"));
            fs::write(
                &limits,
                serde_json::json!({
                    "max_definition_table_bytes": 67_108_864,
                    "max_nodes": 4096,
                    "max_inputs": 4096,
                    "max_outputs": 4096,
                    "max_code_bytes": 16_777_216,
                    "max_stack_bytes": max_stack_bytes,
                })
                .to_string(),
            )
            .unwrap();
            command.arg("--native-compile-limits").arg(limits);
        }
        let build = command.arg(&source).output().unwrap();
        assert!(
            build.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&build.stderr)
        );
        let object = fs::read(executable.with_extension("project").join("program.o")).unwrap();
        let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
        // Observing more of the result must not select a different algorithm.
        assert!(imports(b"mech_thin_sort_indices"));
        assert!(imports(b"mech_thin_gather"));
        assert!(!imports(b"mech_thin_ranked_histogram"));
        assert!(!imports(b"mech_thin_decimal_histogram"));
        assert!(!imports(b"mech_thin_sort_ends"));

        // Malformed UTF-8 must fail before publishing any results.
        let mut invalid = batch.as_bytes().to_vec();
        invalid[5] = 0xff;
        let bad_input = root.join("invalid-stdin");
        fs::write(&bad_input, invalid).unwrap();
        let rejected = Command::new(&executable)
            .env_clear()
            .current_dir(root)
            .stdin(fs::File::open(&bad_input).unwrap())
            .output()
            .unwrap();
        assert!(!rejected.status.success());
        assert!(rejected.stdout.is_empty());
        assert!(String::from_utf8_lossy(&rejected.stderr).contains("UTF-8"));

        for (index, payload) in payloads.iter().enumerate() {
            let mut histogram = BTreeMap::new();
            for id in payload.lines().filter_map(|line| line.parse::<u64>().ok()) {
                *histogram.entry(id).or_insert(0u64) += 1;
            }
            let total = histogram.values().sum::<u64>();
            let mut ranking: Vec<_> = histogram.into_iter().collect();
            ranking.sort_unstable_by_key(|&(id, count)| (std::cmp::Reverse(count), id));
            let input = root.join("stdin");
            fs::write(&input, payload).unwrap();
            let run = Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap())
                .output()
                .unwrap();
            if ranking.len() < 3 {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
                continue;
            }
            assert!(
                run.status.success(),
                "{name} input {index}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            let mut expected = String::new();
            let trailing = if selected_index { 0 } else { 3 };
            for (id, _) in ranking
                .iter()
                .take(3)
                .chain(ranking.iter().rev().take(trailing))
            {
                expected.push_str(&format!("{id}\n"));
            }
            if name == "observed" {
                expected.push_str(&format!("{total}\n{}\n", ranking.len()));
            } else if name == "shared-counts" {
                expected.push_str(&format!("{}\n", ranking.len()));
            } else if name == "shared-head" {
                expected.push_str("3\n");
            }
            assert_eq!(run.stdout, expected.as_bytes(), "{name} input {index}");
        }
    }
}

#[cfg(all(
    feature = "cranelift_build",
    feature = "standard_source",
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
fn signed_thin_runner(source_text: &str) -> impl Fn(&str) -> Output {
    use std::fs;
    use std::process::Stdio;

    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let config = root.join("run.mcfg");
    fs::write(
        &config,
        r#"config := {run: {grants: [
  {target: "cli/stdin" operations: ["read"] paths: ["text"]}
  {target: "cli/stdout" operations: ["write"] paths: ["line"]}
]}}"#,
    )
    .unwrap();
    let source = root.join("signed.mec");
    fs::write(&source, source_text).unwrap();
    let executable = root.join("signed");
    let build = Command::new(env!("CARGO_BIN_EXE_mech"))
        .current_dir(root)
        .args(["build", "--backend", "cranelift", "--host", "thin"])
        .args(["--offline", "--workspace-root", env!("CARGO_MANIFEST_DIR")])
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&executable)
        .arg(&source)
        .output()
        .unwrap();
    assert_success(build, "build signed thin program");

    let stdin = root.join("stdin");
    move |input: &str| {
        fs::write(&stdin, input).unwrap();
        Command::new(&executable)
            .current_dir(directory.path())
            .env_clear()
            .stdin(Stdio::from(fs::File::open(&stdin).unwrap()))
            .output()
            .unwrap()
    }
}

#[cfg(all(
    feature = "cranelift_build",
    feature = "standard_source",
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
#[test]
#[ignore = "explicit public CLI thin build and standalone execution"]
fn public_thin_host_selects_scalar_sorted_positions() {
    let run = signed_thin_runner(
        r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout

samples<[u64?]> := text/lines(@input/text)
readings := [n | n<u64> <- samples]
records := | reading<u64> | readings |
permutation := records_sort-indices([(.reading, :asc)])
second := readings[permutation[2]]
largest := readings[permutation[-1]]
@output/line <- second<string>
@output/line <- largest<string>
"#,
    );
    for (input, expected) in [
        ("45\n3\n12\n8\n", "8\n45\n"),
        ("9\n9\n4\n", "9\n9\n"),
        ("18446744073709551615\n0\n7", "7\n18446744073709551615\n"),
    ] {
        let output = run(input);
        assert!(output.status.success() && output.stderr.is_empty());
        assert_eq!(output.stdout, expected.as_bytes());
    }
    // Exercise an incomplete final stripe, both ends of u64, and a
    // wider span requiring the general sort. Check CRLF and no final LF.
    for (base, span) in [(0u64, 32), (u64::MAX - 31, 32), (63, 67)] {
        for n in [127, 128, 129, 130, 131, 1003] {
            let mut values: Vec<u64> = (0..n).map(|i| base + (i * 13) % span).collect();
            let input = values.iter().map(u64::to_string).collect::<Vec<_>>().join("\r\n");
            let output = run(&input);
            values.sort();
            let expected = format!("{}\n{}\n", values[1], values.last().unwrap());
            assert!(output.status.success() && output.stderr.is_empty());
            assert_eq!(output.stdout, expected.as_bytes());
        }
    }
    for short in ["", "5\n"] {
        let output = run(short);
        assert!(!output.status.success() && output.stdout.is_empty());
    }
}

#[cfg(all(
    feature = "cranelift_build",
    feature = "standard_source",
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
#[test]
#[ignore = "explicit public CLI thin build and standalone execution"]
fn public_thin_host_folds_signed_rows_and_binds_signed_array_patterns() {
    let run = signed_thin_runner(
        r#"+> text/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

advance(total<i64>, row<string>) => result<i64> :=
  words := row_split
  values := [n | n<i64> <- words]
  result := values?
    | [x], words_length == 9 => ((words[9] == "negate")? | true => -x | * => x)
    | [x], words_length == 3 => ((words[2] == "negate")? | true => -x | * => x)
    | [x, y] => total + x - y
    | [x] => x
    | * => total.

<pairs> := <[(i64,i64)]:1,_>
extend(prior<pairs>, row<string>) => result<pairs> :=
  delta := [(n, n) | n<i64> <- row_split]
  swapped := [(y, x) | (x, y) <- delta]
  result := [prior swapped (-1i64, 1i64)].

seed<[i64]> := [-7i64 5i64]
rows := lines(@input/text)
result := rows_fold(seed[1], advance)
pairs := rows_fold([], extend)
swapped := [(w, x) | (x,w) <- pairs]
negative := sum([((w == 0i64)? | true => 0i64 | * => w) | (w,x) <- swapped, x < 0i64])
@output/line <- result<string>
@output/line <- (seed[2])<string>
@output/line <- negative<string>
"#,
    );
    for (input, expected, negative) in [
        ("", "-7", "0"),
        ("a -12 b +3\n5 1\n", "-18", "-10"),
        ("α -12 b +3\r\n\r\n5 1\n3 -4", "-11", "-12"),
        ("min -9223372036854775808\n", "-9223372036854775808", "-9223372036854775807"),
        ("max +9223372036854775807\n", "9223372036854775807", "1"),
        ("bad 9223372036854775808\n", "-7", "1"),
        ("+1234567 negate once", "-1234567", "1"),
        ("-12345678 negate once", "12345678", "-12345677"),
        ("+123456789 negate once", "-123456789", "1"),
        ("+123456789012345 negate once", "-123456789012345", "1"),
        ("-1234567890123456 negate once", "1234567890123456", "-1234567890123455"),
        ("+12345678901234567 negate once", "-12345678901234567", "1"),
        ("+12345678x9012345 negate once", "-7", "1"),
        ("-1234567α9 negate once", "-7", "1"),
        ("  +21\tnegate  once ", "-21", "1"),
        ("+21\u{2003}negate\u{000b}once", "-21", "1"),
        ("+21 negate once more", "21", "1"),
        ("+21 a b c d e f g negate", "-21", "1"),
        ("+21 a b c d e f g negate twice", "21", "1"),
        ("1 a b c d e f g negate\n-7 negate once", "7", "-5"),
        ("+21 negate 012345678901234567890123456789012345678901234567890123456789x", "-21", "1"),
        ("-1 -2 -3\n-4\n\n6 7\n", "-5", "-6"),
    ] {
        let output = run(input);
        assert_eq!(output.stdout, format!("{expected}\n5\n{negative}\n").as_bytes(), "{input}");
        assert_success(output, "run signed sequence fold");
    }
    // The two equal values cancel in advance, but their sum underflows.
    let underflow = run("-4611686018427387905 -4611686018427387905\n");
    assert!(!underflow.status.success());
    assert!(underflow.stdout.is_empty());
    assert!(String::from_utf8_lossy(&underflow.stderr).contains("overflow"));
}

#[cfg(all(
    feature = "cranelift_build",
    feature = "standard_source",
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
#[test]
#[ignore = "explicit public CLI thin build and standalone execution"]
fn public_thin_host_preserves_aliases_and_checked_row_arithmetic() {
    let run = signed_thin_runner(
        r#"+> text/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

xs := [n | n<i64> <- lines(@input/text)]
pairs := [(x, x) | x <- xs]
moved := [((x < 0i64)? | true => (x + 1i64, w) | * => (x - 1i64, w)) | (x, w) <- pairs]
extended := [moved (0i64, 5i64)]
zeros := sum([((x == 0i64)? | true => 1i64 | * => 0i64) | (x, w) <- extended])
kept := sum([((x < zeros)? | true => 1i64 | * => 0i64) | (x, w) <- moved])
checked := sum([((x == 42i64)? | true => x + 9223372036854775807i64 | * => x) | x <- xs])
@output/line <- zeros<string>
@output/line <- kept<string>
@output/line <- checked<string>
"#,
    );
    // Reading moved after extending it must exclude the extra tuple.
    // Each extreme would overflow if both arms of its match were checked.
    for (input, expected) in [
        ("", "1\n0\n0\n"),
        ("0", "1\n1\n0\n"),
        ("1\n0\n-1\n3", "3\n4\n3\n"),
        ("-9223372036854775808\n9223372036854775807\n-1\n1\n0\n4\n-6", "3\n5\n-3\n"),
        ("1\n-1\n0\n0\n2\n6\n7\n-3\n2\n", "3\n7\n14\n"),
    ] {
        let output = run(input);
        assert_eq!(output.stdout, expected.as_bytes(), "{input}");
        assert_success(output, "map, append and read retained row");
    }
    // Check both selected element overflow and a running total that
    // overflows before a later element would bring it back into range.
    for input in ["42\n1\n2\n3", "1\n2\n3\n4\n42", "0\n9223372036854775807\n1\n-1"] {
        let output = run(input);
        assert!(!output.status.success(), "{input}");
        assert!(output.stdout.is_empty(), "{input}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("overflow"), "{input}");
    }
}

#[cfg(all(
    feature = "cranelift_build",
    feature = "standard_source",
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
#[test]
#[ignore = "explicit public CLI thin build and standalone execution"]
fn public_thin_host_projects_signed_words_and_grows_a_filtered_fold() {
    let run = signed_thin_runner(
        r#"+> text/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

<pair> := <(i64, i64)>
<row> := <[(i64, i64)]:1,_>

read(line<string>) => entry<pair> :=
  words := line_split
  values := [n | n<i64> <- words]
  valid! := values_length == 2
  sign := (words[1] == "-")? | true => -1i64 | * => 1i64.
  entry := (values[1], sign * values[2]).

advance(previous<row>, entry<pair>) => result<row> :=
  (limit, amount) := entry
  moved := [((x < limit)? | true => (x + 1i64, w) | * => (x, w)) | (x, w) <- previous]
  extra := [pair | pair <- [(limit, amount) (0i64, 0i64)], amount != 0i64]
  result := [moved extra].

entries := [read(line) | line <- lines(@input/text), line != ""]
final := entries_fold([], advance)
total := sum([((x < 0i64)? | true => -w | * => w) | (x, w) <- final])
positions := sum([((x == 0i64)? | true => 0i64 | * => x) | (x, w) <- final])
@output/line <- total<string>
@output/line <- positions<string>
"#,
    );
    for (input, expected) in [
        ("", "0\n0\n"),
        ("\n-\t2\u{2003}+6\r\n\r\n+ 5 0\n+ 0 7", "1\n4\n"),
        ("- 2 -6\n+ 5 0", "6\n4\n"),
        ("+ -1 4\n+ -1 3", "-7\n-2\n"),
        ("+ 0 -9223372036854775808", "-9223372036854775808\n0\n"),
        ("+ 0 9223372036854775807\n+ 0 -9223372036854775807", "0\n0\n"),
        ("+ a b c d e f g h i j k l m n o p q r s t 0 +1234567890123456", "1234567890123456\n0\n"),
    ] {
        let output = run(input);
        assert_eq!(output.stdout, expected.as_bytes(), "{input}");
        assert_success(output, "project words, conditionally append and sum");
    }

    // Cross both the staged input block and multiple row capacities.
    // A zero amount suppresses the suffix but must still move the prefix.
    for count in [15, 16, 17, 63, 64, 65, 193] {
        let input = "+ 0 1\n".repeat(count) + "+ 1 0\n";
        let output = run(&input);
        assert_eq!(output.stdout, format!("{count}\n{}\n", 2 * count).as_bytes());
        assert_success(output, "grow a private row and retain its logical length");
    }
    // A later cancellation cannot erase an earlier overflow. The negation
    // of MIN must fail only when the corresponding match arm is selected.
    for input in [
        "+ 0 9223372036854775807\n+ 0 1\n+ 0 -1",
        "+ -1 -9223372036854775808",
        "+ 0 1\n+ 0 2\n+ -1 -9223372036854775808",
    ] {
        let output = run(input);
        assert!(!output.status.success(), "{input}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("overflow"), "{input}");
    }
    for input in ["+ 0 x", "+ 0 9223372036854775808", "+ 1 2 a b c d e f g h i j k l m n o 3"] {
        let output = run(input);
        assert!(!output.status.success(), "{input}");
        assert!(output.stdout.is_empty());
    }
}

#[cfg(all(
    feature = "cranelift_build",
    feature = "standard_source",
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
#[test]
#[ignore = "explicit public CLI thin build and standalone execution"]
fn public_thin_host_retains_a_shared_seed_and_selects_the_correct_row() {
    let run = signed_thin_runner(
        r#"+> text/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

first(line<string>) => result<i64> :=
  words := line_split
  numbers := [n | n<i64> <- words]
  extra := [n | n<i64> <- split("42 0")]
  selected := (words[1] == "use")? | true => numbers | * => extra.
  result := selected[1].

<row> := <[(i64, i64)]:1,_>
add(previous<row>, amount<i64>) => result<row> :=
  moved := [((x < amount)? | true => (x + 1i64, w) | * => (x, w)) | (x, w) <- previous]
  extra := [p | p <- [(amount, amount) (0i64, 0i64)], amount != 0i64]
  result := [moved extra].

entries := [first(line) | line <- lines(@input/text), line != ""]
initial<row> := [(1i64, 7i64) (0i64, 2i64)]
final := entries_fold(initial, add)
total := sum([((x < 0i64)? | true => -w | * => w) | (x, w) <- final])
original := sum([((x < 0i64)? | true => -w | * => w) | (x, w) <- initial])
@output/line <- total<string>
@output/line <- original<string>
"#,
    );
    // A row selected at runtime cannot inherit the other arm's fields.
    // The borrowed seed also remains visible after any number of rotations.
    for (input, expected) in [
        ("", "9\n9\n"),
        ("use 3", "12\n9\n"),
        ("skip 3", "51\n9\n"),
        ("use 3\nskip -9\nuse 7", "61\n9\n"),
        ("skip invalid\nuse +0", "51\n9\n"),
    ] {
        let output = run(input);
        assert_eq!(output.stdout, expected.as_bytes(), "{input}");
        assert_success(output, "preserve branch selection and keep the borrowed seed");
    }
    let output = run(&"use 1\n".repeat(129));
    assert_eq!(output.stdout, b"138\n9\n");
    assert_success(output, "keep the nonempty seed through buffer growth");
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
