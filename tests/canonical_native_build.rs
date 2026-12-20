//! Explicit public-command qualification; no direct generator substitute or timing.
#![cfg(all(
    feature = "cranelift_build",
    any(feature = "full_source", feature = "full_compiler"),
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64"),
))]
#[path = "support/canonical_native_build.rs"]
mod support;
use serde_json::{Value, json};
use std::fs;
use support::{
    bounded, case_directory, cli, complete, hash, invoke, launch, project, success, validate_report,
};

#[test]
#[ignore = "explicit serial public CLI builds and real secured executions; no timings"]
fn public_source_and_bytecode_builds_run_unchanged_knucleotide_without_fallback() {
    let temporary = case_directory("source-bytecode-");
    let root = temporary.path();
    let source = root.join("knucleotide.mec");
    fs::write(
        &source,
        include_str!("../hosts/gpu/tests/fixtures/native/knucleotide-idiomatic.mec"),
    )
    .unwrap();
    let bytecode = root.join("knucleotide.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "bytecode",
            120,
        ),
        "bytecode",
    );
    let input = root.join("input.fasta");
    fs::write(&input, b">ONE\nAAAA\n>THREE\nGGTA\n>FOUR\nTTTT\n").unwrap();
    let expected: &[u8] = b"G 50.000\nA 25.000\nT 25.000\n\nGG 33.333\nGT 33.333\nTA 33.333\n\n1\tGGT\n1\tGGTA\n0\tGGTATT\n0\tGGTATTTTAATT\n0\tGGTATTTTAATTTATAGT\n";
    let mut identities = Vec::new();
    for (variant, input_program) in [&source, &bytecode].into_iter().enumerate() {
        let output = root.join(format!("native-{variant}"));
        success(
            &bounded(
                &mut cli(root, input_program, &output, true),
                root,
                &format!("build-{variant}"),
                1800,
            ),
            "canonical native build",
        );
        let project = project(&output);
        let manifest: Value =
            serde_json::from_slice(&fs::read(project.join("linked-manifest.json")).unwrap())
                .unwrap();
        for (relative, pin) in manifest["pins"].as_object().unwrap() {
            assert_eq!(
                hash(&fs::read(project.join(relative)).unwrap()),
                pin.as_str().unwrap()
            );
        }
        let provenance: Value =
            serde_json::from_slice(&fs::read(project.join("application.mec")).unwrap()).unwrap();
        assert_eq!(provenance["provenance_only"], true);
        assert_eq!(
            provenance["source_pairing"],
            if variant == 0 {
                "retained-canonical-compilation"
            } else {
                "source-unpaired-bytecode"
            }
        );
        if variant == 1 {
            assert_eq!(provenance["roots"], json!([]));
            assert_eq!(provenance["dependencies"], json!([]));
        }
        identities.push(fs::read(project.join("object-identity.bin")).unwrap());
        let launch_bytes = serde_json::to_vec(&launch()).unwrap();
        let policy = root.join(format!("launch-{variant}.json"));
        fs::write(&policy, &launch_bytes).unwrap();
        let report = root.join(format!("report-{variant}.json"));
        let run = bounded(
            &mut invoke(&output, &policy, &report, &input),
            root,
            &format!("run-{variant}"),
            120,
        );
        success(&run, "secured native execution");
        assert_eq!(run.stdout, expected);
        assert!(run.stderr.is_empty());
        let report: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
        validate_report(&report, &manifest, &launch_bytes);
        let mut denied = launch();
        denied["grants"] = json!([{"target":"cli/stdout","operations":["write"],"paths":["text"]}]);
        let denied_path = root.join(format!("denied-{variant}.json"));
        fs::write(&denied_path, serde_json::to_vec(&denied).unwrap()).unwrap();
        let report = root.join(format!("denied-report-{variant}.json"));
        let mut command = invoke(&output, &denied_path, &report, &input);
        // A legacy environment variable is not authority in this secured shell.
        command.env("MECH_NATIVE_SECURITY", "trusted");
        let run = bounded(&mut command, root, &format!("denied-{variant}"), 120);
        assert!(!run.status.success());
        assert!(run.stdout.is_empty());
        assert!(!run.stderr.is_empty());
        assert!(!report.exists());
    }
    assert_eq!(identities[0], identities[1]);
    complete(root);
}

#[test]
#[ignore = "explicit public CLI build and unused-requirement authority check; no timings"]
fn public_native_build_retains_unused_observations_without_printing_root_values() {
    let temporary = case_directory("unused-observation-");
    let root = temporary.path();
    let source = root.join("unused.mec");
    fs::write(
        &source,
        "+> @unused := cli/stdin\nignored := @unused/text\n1u64\n",
    )
    .unwrap();
    let output = root.join("unused");
    success(
        &bounded(
            &mut cli(root, &source, &output, true),
            root,
            "unused-build",
            1800,
        ),
        "unused build",
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(project(&output).join("linked-manifest.json")).unwrap())
            .unwrap();
    let input = root.join("empty");
    fs::write(&input, b"").unwrap();
    let policy = root.join("denied-launch.json");
    let mut launch = launch();
    launch["grants"] = json!([]);
    fs::write(&policy, serde_json::to_vec(&launch).unwrap()).unwrap();
    let report = root.join("denied.json");
    let denied = bounded(
        &mut invoke(&output, &policy, &report, &input),
        root,
        "unused-denied",
        120,
    );
    assert!(!denied.status.success());
    assert!(denied.stdout.is_empty());
    assert!(!report.exists());
    launch["grants"] = json!([{"target":"cli/stdin","operations":["read"],"paths":["text"]}]);
    let launch_bytes = serde_json::to_vec(&launch).unwrap();
    let policy = root.join("accepted-launch.json");
    fs::write(&policy, &launch_bytes).unwrap();
    let report = root.join("accepted.json");
    let accepted = bounded(
        &mut invoke(&output, &policy, &report, &input),
        root,
        "unused-accepted",
        120,
    );
    success(&accepted, "unused authority");
    assert!(accepted.stdout.is_empty() && accepted.stderr.is_empty());
    let report: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    validate_report(&report, &manifest, &launch_bytes);
    assert_eq!(report["requirements"], 1);
    assert_eq!(report["observations"], 1);
    assert_eq!(report["effects"], 0);
    complete(root);
}

#[test]
#[ignore = "explicit public CLI build of a zero-resource hosted program; no timings"]
fn public_closed_native_program_uses_same_shell_with_zero_grants_and_zero_ports() {
    let temporary = case_directory("zero-resources-");
    let root = temporary.path();
    let source = root.join("closed.mec");
    fs::write(&source, "answer := 7u64\nanswer + 5u64\n").unwrap();
    let output = root.join("closed");
    success(
        &bounded(
            &mut cli(root, &source, &output, true),
            root,
            "closed-build",
            1800,
        ),
        "closed build",
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(project(&output).join("linked-manifest.json")).unwrap())
            .unwrap();
    let input = root.join("empty");
    fs::write(&input, b"").unwrap();
    let mut launch = launch();
    launch["grants"] = json!([]);
    launch["max_ports"] = json!(0);
    launch["input_text_bytes"] = json!(0);
    launch["output_text_bytes"] = json!(0);
    let launch_bytes = serde_json::to_vec(&launch).unwrap();
    let policy = root.join("launch.json");
    fs::write(&policy, &launch_bytes).unwrap();
    let report = root.join("closed-report.json");
    let accepted = bounded(
        &mut invoke(&output, &policy, &report, &input),
        root,
        "closed-run",
        120,
    );
    success(&accepted, "closed native execution");
    assert!(accepted.stdout.is_empty() && accepted.stderr.is_empty());
    let report: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    validate_report(&report, &manifest, &launch_bytes);
    assert_eq!(report["requirements"], 0);
    assert_eq!(report["observations"], 0);
    assert_eq!(report["effects"], 0);
    assert!(report["native_work"].as_u64().unwrap() > 0);
    complete(root);
}

#[test]
#[ignore = "explicit serial public CLI thin builds, relink, and execution"]
fn public_thin_host_binds_grants_and_reads_runtime_input() {
    use std::{
        path::Path,
        process::{Command, Stdio},
    };
    let directory = case_directory("thin-stdio-");
    let root = directory.path();
    let source = root.join("product.mec");
    fs::write(
        &source,
        "\
+> text
+> @input := cli/stdin
+> @output := cli/stdout
keys<[u64?]> := text/lines(@input/text)
ids := [id | id<u64> <- keys]
product := ids[1] * ids[2]
tail := ids[-1..=-2]
last := tail[1]
@output/line <- product<string>
@output/line <- last<string>
",
    )
    .unwrap();
    let config = root.join("run.mcfg");
    let policy = "config := {run: {grants: [
        {target: \"cli/stdin\" operations: [\"read\"] paths: [\"text\"]}
        {target: \"cli/stdout\" operations: [\"write\"] paths: [\"line\"]}
    ]}}\n";
    fs::write(&config, policy).unwrap();
    let thin_build = |input: &Path, out: &Path| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mech"));
        command
            .current_dir(root)
            .arg("--config")
            .arg(&config)
            .args([
                "build",
                "--backend",
                "cranelift",
                "--host",
                "thin",
                "--name",
                "product",
                "--profile",
                "debug",
                "--keep-project",
                "--offline",
                "--workspace-root",
            ])
            .arg(env!("CARGO_MANIFEST_DIR"))
            .arg("--out")
            .arg(out)
            .arg(input)
            .stdin(Stdio::null());
        command
    };

    let bytecode = root.join("product.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "bytecode",
            180,
        ),
        "emit bytecode",
    );
    let binary = root.join("source-binary");
    let decoded = root.join("bytecode-binary");
    for (input, out, label) in [
        (&source, &binary, "build-source"),
        (&bytecode, &decoded, "build-bytecode"),
    ] {
        success(
            &bounded(&mut thin_build(input, out), root, label, 300),
            label,
        );
    }
    assert_eq!(
        fs::read(project(&binary).join("program.o")).unwrap(),
        fs::read(project(&decoded).join("program.o")).unwrap()
    );
    fs::write(&config, policy.replace("cli/stdout", "cli/stdin")).unwrap();
    let denied = root.join("denied-binary");
    let result = bounded(&mut thin_build(&bytecode, &denied), root, "denied", 120);
    assert!(!result.status.success());
    assert!(!denied.exists() && !project(&denied).exists());

    fs::remove_file(&config).unwrap();
    fs::remove_file(&source).unwrap();
    fs::remove_file(&bytecode).unwrap();
    let project_root = project(&binary);
    let rebuilt = mech_build::build_linked_native_host(
        &mech_build::CargoProjectPaths::new(&project_root),
        "product",
        None,
        &root.join("relink-target"),
        false,
        true,
    )
    .unwrap();
    for (index, exe) in [&binary, &decoded, &rebuilt.executable]
        .into_iter()
        .enumerate()
    {
        for (i, (input, expected)) in [
            ("2\n3\n", Some("6\n3\n")),
            ("invalid\r\n7\r\n11", Some("77\n11\n")),
            ("2\n3\n5\n7\n", Some("6\n7\n")),
            ("2\n", None),
            ("18446744073709551615\n2\n", None),
        ]
        .into_iter()
        .enumerate()
        {
            let stdin = root.join("stdin");
            fs::write(&stdin, input).unwrap();
            let mut command = Command::new(exe);
            command
                .current_dir(root)
                .stdin(fs::File::open(stdin).unwrap());
            let run = bounded(&mut command, root, &format!("run-{index}-{i}"), 30);
            if let Some(output) = expected {
                success(&run, "run standalone product");
                assert_eq!(run.stdout, output.as_bytes());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
            }
        }
    }
    complete(root);
}

fn thin_text_config(root: &std::path::Path) -> std::path::PathBuf {
    let config = root.join("run.mcfg");
    fs::write(
        &config,
        r#"config := {run: {grants: [
    {target: "cli/stdin" operations: ["read"] paths: ["text"]}
    {target: "cli/stdout" operations: ["write"] paths: ["line"]}
]}}"#,
    )
    .unwrap();
    config
}

// Graph searches can exceed the default resident work budget. Use the same
// explicit allowance and stream grants for both backends.
fn graph_search_config(root: &std::path::Path) -> std::path::PathBuf {
    let config = root.join("run.mcfg");
    fs::write(
        &config,
        r#"config := {
  runtime: {limits: {
    max-compute-work: "unlimited"
    max-comparison-work: "unlimited"
  }}
  run: {grants: [
    {target: "cli/stdin" operations: ["read"] paths: ["text"]}
    {target: "cli/stdout" operations: ["write"] paths: ["line"]}
  ]}
}"#,
    )
    .unwrap();
    config
}

fn thin_text_build(
    root: &std::path::Path,
    config: &std::path::Path,
    input: &std::path::Path,
    out: &std::path::Path,
) -> std::process::Command {
    use std::process::{Command, Stdio};
    let mut command = Command::new(env!("CARGO_BIN_EXE_mech"));
    command
        .current_dir(root)
        .args([
            "build",
            "--backend",
            "cranelift",
            "--host",
            "thin",
            "--name",
            "transitions",
        ])
        .args([
            "--profile",
            "release",
            "--keep-project",
            "--offline",
            "--workspace-root",
        ])
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg("--config")
        .arg(config)
        .arg("--out")
        .arg(out)
        .arg(input)
        .stdin(Stdio::null());
    command
}

#[cfg(mech_prebuilt_thin)]
#[test]
#[ignore = "explicit public release builds with the packaged host objects"]
fn public_thin_host_selects_word_storage_by_demand() {
    let directory = case_directory("word-storage-");
    let root = directory.path();
    let config = thin_text_config(root);
    let stdin = root.join("input");
    fs::write(&stdin, b"73\n97\n").unwrap();
    for (name, source, expected) in [
        (
            "stream",
            "text := @input/text\nn := text_length\n@output/line <- n<string>\n@output/line <- text",
            "6\n73\n97\n\n",
        ),
        (
            "small",
            "keys<[u64?]> := text/lines(@input/text)\nvalues := [k | k<u64> <- keys]\n\
             n := values_length\nx := values[1]\n@output/line <- n<string>\n@output/line <- x<string>",
            "2\n73\n",
        ),
    ] {
        let program = root.join(format!("{name}.mec"));
        let out = root.join(name);
        fs::write(
            &program,
            format!("+> text\n+> @input := cli/stdin\n+> @output := cli/stdout\n{source}\n"),
        )
        .unwrap();
        let mut build = thin_text_build(root, &config, &program, &out);
        success(&bounded(&mut build, root, name, 120), name);
        let bindings: Value =
            serde_json::from_slice(&fs::read(project(&out).join("thin-bindings.json")).unwrap())
                .unwrap();
        let host = std::path::Path::new(env!("OUT_DIR")).join(format!("thin-{name}.o"));
        assert_eq!(
            bindings["codegen"]["prebuilt_host_sha256"],
            hash(&fs::read(host).unwrap())
        );
        let mut run = std::process::Command::new(out);
        run.stdin(fs::File::open(&stdin).unwrap());
        let result = bounded(&mut run, root, &format!("run-{name}"), 10);
        success(&result, name);
        assert_eq!(result.stdout, expected.as_bytes());
    }
    complete(root);
}

#[cfg(mech_prebuilt_thin)]
#[test]
#[ignore = "explicit public release build with only the system linker available"]
fn public_thin_host_links_without_a_rust_toolchain() {
    use std::process::{Command, Stdio};
    let directory = case_directory("prebuilt-thin-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("repeat.mec");
    // More output lines than the inline queue can hold.
    fs::write(
        &source,
        format!(
            "+> @input := cli/stdin\n+> @output := cli/stdout\nvalue := @input/text\n{}",
            "@output/line <- value\n".repeat(5)
        ),
    )
    .unwrap();
    let input = root.join("stdin");
    for keep in [false, true] {
        let tag = if keep { "kept" } else { "plain" };
        let executable = root.join(tag);
        let mut build = Command::new(env!("CARGO_BIN_EXE_mech"));
        build
            .current_dir(root)
            .env("PATH", "/usr/bin:/bin")
            .env("CARGO_HOME", root.join("no-cargo"))
            .env("RUSTUP_HOME", root.join("no-rust"))
            .args([
                "build",
                "--offline",
                "--backend",
                "cranelift",
                "--host",
                "thin",
                "--profile",
                "release",
            ])
            .arg("--config")
            .arg(&config)
            .arg("--out")
            .arg(&executable)
            .stdin(Stdio::null());
        if keep {
            build.arg("--keep-project");
        }
        success(&bounded(build.arg(&source), root, tag, 60), tag);
        let retained = project(&executable);
        assert_eq!(retained.exists(), keep);
        if keep {
            assert!(retained.join("Cargo.lock").is_file());
            assert!(retained.join("program.o").is_file());
            assert!(!retained.join("host.o").exists());
        }
        for value in ["one", "two"] {
            fs::write(&input, value).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .current_dir(root)
                    .env_clear()
                    .stdin(fs::File::open(&input).unwrap()),
                root,
                &format!("{tag}-{value}"),
                10,
            );
            success(&run, tag);
            assert_eq!(run.stdout, format!("{value}\n").repeat(5).as_bytes());
            assert!(run.stderr.is_empty());
        }
    }
}

#[cfg(mech_prebuilt_thin)]
#[test]
#[ignore = "explicit public release build with a rejected retained project"]
fn public_thin_host_does_not_publish_a_linked_program_after_export_failure() {
    let directory = case_directory("prebuilt-thin-export-error-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("echo.mec");
    fs::write(
        &source,
        "+> @input := cli/stdin\n+> @output := cli/stdout\n@output/line <- @input/text\n",
    )
    .unwrap();
    // The program links independently of Cargo. A seed with no admitted
    // registry packages must still prevent publication of either output.
    fs::write(root.join("Cargo.lock"), "version = 4\n").unwrap();
    let executable = root.join("echo");
    let mut build = std::process::Command::new(env!("CARGO_BIN_EXE_mech"));
    build
        .current_dir(root)
        .args([
            "build", "--backend", "cranelift", "--host", "thin", "--profile", "release",
            "--offline", "--keep-project", "--workspace-root",
        ])
        .arg(root)
        .arg("--config")
        .arg(config)
        .arg("--out")
        .arg(&executable)
        .arg(&source);
    let failed = bounded(&mut build, root, "failed-export", 60);
    assert!(!failed.status.success());
    let stderr = String::from_utf8_lossy(&failed.stderr);
    assert!(stderr.contains("unfrozen registry package"), "{stderr}");
    assert!(!executable.exists());
    assert!(!project(&executable).exists());
}

#[test]
#[ignore = "explicit public CLI thin build with runtime tuple collection checks"]
fn public_thin_host_lowers_fixed_tuple_collections() {
    use std::process::Command;
    let directory = case_directory("thin-tuple-collection-");
    let root = directory.path();
    let source = root.join("tuples.mec");
    fs::write(
        &source,
        r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout
rows := text/lines(@input/text)
pairs := [(line, line_length) | line <- rows]
sizes := [pair.2 | pair <- pairs]
first := pairs[1]
last := pairs[-1]
message := last?
  | ("oct", 3u64) => "yes " + last.1
  | ("é", 1u64) => "composed " + last.1
  | * => "no " + last.1.
size := sizes[-1]
count := pairs_length
@output/line <- first.1
@output/line <- message
@output/line <- size<string>
@output/line <- count<string>
"#,
    )
    .unwrap();
    let config = thin_text_config(root);
    let executable = root.join("tuples");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin tuple collection",
    );
    for (case, payload, expected) in [
        ("mixed", "first\r\nsecond\né🧑‍🚀\n", "first\nno é🧑‍🚀\n2\n3\n"),
        ("literal", "start\noct", "start\nyes oct\n3\n2\n"),
        ("composed", "é", "é\ncomposed é\n1\n1\n"),
        ("decomposed", "é", "é\nno é\n1\n1\n"),
    ] {
        let input = root.join("stdin");
        fs::write(&input, payload).unwrap();
        let mut command = Command::new(&executable);
        command
            .env_clear()
            .current_dir(root)
            .stdin(fs::File::open(input).unwrap());
        let run = bounded(&mut command, root, case, 30);
        success(&run, "run thin tuple collection");
        assert_eq!(run.stdout, expected.as_bytes(), "{case}");
        assert!(run.stderr.is_empty(), "{case}");
    }
    complete(root);
}

fn check_search_backends(
    root: &std::path::Path,
    source: &std::path::Path,
    config: &std::path::Path,
    program: &std::path::Path,
    case: &str,
    expected: Option<&str>,
    thin_error: &str,
) {
    use std::process::Command;
    let mut resident = Command::new(env!("CARGO_BIN_EXE_mech"));
    resident
        .args(["run", "--quiet", "--config"])
        .arg(config)
        .args(["--deny-default-capabilities", "--no-default-capabilities", "--allow-read"])
        .arg(source)
        .arg(source);
    let mut thin = Command::new(program);
    thin.env_clear();
    for (backend, mut command) in [("thin", thin), ("resident", resident)] {
        let name = format!("{case}-{backend}");
        let result = bounded(
            command.current_dir(root).stdin(fs::File::open(root.join("stdin")).unwrap()),
            root,
            &name,
            30,
        );
        if let Some(expected) = expected {
            success(&result, &name);
            assert_eq!(result.stdout, expected.as_bytes(), "{name}");
            assert!(result.stderr.is_empty(), "{name}");
        } else {
            assert!(!result.status.success(), "{name}");
            assert!(result.stdout.is_empty(), "{name}");
            if backend == "thin" {
                assert!(String::from_utf8_lossy(&result.stderr).contains(thin_error), "{name}");
            }
        }
    }
}

#[test]
#[ignore = "public CLI equivalence for synchronous products and variable-width state rows"]
fn public_thin_host_searches_reversible_products() {
    let directory = case_directory("thin-product-search-");
    let root = directory.path();
    let config = graph_search_config(root);
    let source = root.join("product.mec");
    fs::write(
        &source,
        r#"+> graph/search/product/*
+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
numbers(text<string>) => <[u64]:1,_> := [v | v<u64> <- split(text)].
shape := numbers(rows[1])
goals := numbers(rows[2])
starts := numbers(rows[3])
targets := numbers(rows[4])
arc(p<u64>, d<u64>) => <u64> := targets[shape[2] * (p - 1) + d].
paths := reversible(shape[1], goals, shape[2], arc)
(found, cost) := a-star(paths, starts)
@output/line <- (found? | true => cost<string> | * => "none")
"#,
    )
    .unwrap();
    let program = root.join("product");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &program), root, "build", 300),
        "build product graph search",
    );
    // The interpreter builds hundreds of pair tables for the two radix
    // boundary cases. Keep its output budget and the harness timeout.
    let settings = fs::read_to_string(&config).unwrap();
    let stress = root.join("stress.mcfg");
    let limits = settings.replace("limits: {", "limits: {\n    max-turn-duration-ms: 20000");
    fs::write(&stress, limits).unwrap();
    // The two factors below head in opposite directions. A factor that
    // starts at its goal still has to move when the other one advances.
    let opposite = "2 1 1 1 2 2 1 2 3 3 4 3 3 4 4 4";
    let line = (1_u64..=34)
        .map(|p| format!("{} {p} {} {p}", (p + 1).min(34), (p - 1).max(1)))
        .collect::<Vec<_>>()
        .join(" ");
    // A 3-vertex track, a 5-vertex star, a singleton and a 4-vertex track.
    // The two tracks have equal mean root distance, despite different sizes.
    let tracks = "2 1 1 1 3 2 1 2 3 3 2 3";
    let star = "5 6 7 8 5 5 4 5 6 6 6 4 4 7 7 7 8 4 8 8";
    let offset = "11 10 10 10 12 11 10 11 13 12 11 12 13 13 12 13";
    let tied = |order: &str| format!("13 4\n1 4 9 11\n{order}\n{tracks} {star} 9 9 9 9 {offset}\n");
    for (name, input, expected) in [
        ("singletons", "1 4\n1\n1 1 1\n1 1 1 1\n".into(), "0\n"),
        ("track-first", tied("2 5 9"), "1\n"),
        ("star-first", tied("5 9 2"), "1\n"),
        ("equal-means", tied("2 5 9 12"), "1\n"),
        ("equal-means-reversed", tied("12 9 5 2"), "1\n"),
        ("solved", format!("4 4\n1 3\n1 3\n{opposite}\n"), "0\n"),
        ("unreachable", format!("4 4\n1 3\n2 3\n{opposite}\n"), "none\n"),
        // A padded ternary digit takes two bits. At 32 factors the
        // unpadded ternary product still fits in a word.
        ("padded", format!("3 4\n1\n{}\n{tracks}\n", "3 ".repeat(31)), "2\n"),
        ("radix", format!("3 4\n1\n{}\n{tracks}\n", "3 ".repeat(32)), "2\n"),
        ("two-labels", "3 2\n1\n3 2\n2 1 3 1 3 2\n".into(), "2\n"),
        ("wide", format!("2 4\n1\n{}\n2 1 1 1 2 2 1 2\n", "2 ".repeat(65)), "1\n"),
        ("empty-route", format!("35 4\n1 35\n34 35\n{line} 35 35 35 35\n"), "33\n"),
        ("two-trees", format!("34 4\n1\n34 6\n{line}\n"), "33\n"),
    ] {
        fs::write(root.join("stdin"), input).unwrap();
        let cfg = if matches!(name, "padded" | "radix") { &stress } else { &config };
        check_search_backends(root, &source, cfg, &program, name, Some(expected), "");
    }
    complete(root);
}

#[test]
#[ignore = "public CLI bit-count reduction and near miss with a different final shift"]
fn public_thin_host_recognizes_word_population_counts() {
    let directory = case_directory("thin-population-count-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("counts.mec");
    fs::write(
        &source,
        r#"+> bits
+> stats/sum
+> text/split
+> @input := cli/stdin
+> @output := cli/stdout

count(v<u64>, shift<u64>) => n<u64> :=
  pairs := v - bits/and(bits/shift-right-wrap(v,1u64),6148914691236517205u64)
  quads := bits/and(pairs,3689348814741910323u64) + bits/and(bits/shift-right-wrap(pairs,2u64),3689348814741910323u64)
  octets := bits/and(quads + bits/shift-right-wrap(quads,4u64),1085102592571150095u64)
  n := bits/shift-right-wrap(bits/wrapping-mul(octets,72340172838076673u64),shift).
values := [x | x<u64> <- split(@input/text)]
@output/line <- (sum([count(v,56) | v <- values]))<string>
@output/line <- (sum([count(v,57) | v <- values]))<string>
"#,
    )
    .unwrap();
    let program = root.join("counts");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &program), root, "build", 300),
        "build population count",
    );
    fs::write(root.join("stdin"), "0 1 7 9223372036854775808 18446744073709551615").unwrap();
    check_search_backends(root, &source, &config, &program, "count", Some("69\n33\n"), "");
    complete(root);
}

#[test]
#[ignore = "public CLI comparison of resident and thin weighted graph search and scalar map keys"]
fn public_thin_host_imports_graph_search_kinds_and_reductions() {
    let directory = case_directory("thin-graph-search-");
    let root = directory.path();
    let config = graph_search_config(root);
    let source = root.join("search.mec");
    fs::write(
        &source,
        r#"+> graph
+> reduce/*
+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

keys := [x | x<u64> <- split(@input/text)]
order<{u64:u64}> := {key:i | (i,key) <- enumerate(keys)}
rank(p<u64>) => <u64> := (p ∈ order)? | true => order{p} | * => 0u64.
ranks := rank([0u64 1u64 2u64 18_446_744_073_709_551_615u64])
routes := [(1u64,2u64,12u64) (1u64,3u64,2u64) (3u64,2u64,3u64) (2u64,4u64,5u64)]
key(n<u64>) => <graph/search/node> := [keys_length n].
neighbors(p<graph/search/node>) => <graph/search/edges> := {(w,key(b)) | (a,b,w) <- routes, a == p[2]}.
zero(p<graph/search/node>) => <u64> := 0u64.
estimate(p<graph/search/node>) => <u64> := (p[2] == 4)? | true => 0u64 | * => 2u64.
(a,x) := graph/search/a-star(key(1),key(4),neighbors,estimate)
(b,y) := graph/search/a-star(key(1),key(4),neighbors,zero)
(c,z) := graph/search/a-star(key(4),key(1),neighbors,zero)
(d,w) := graph/search/a-star(key(1),key(1),neighbors,zero)
correct! := a ∧ b ∧ ¬c ∧ d ∧ x == y ∧ z == 0 ∧ w == 0
@output/line <- x<string>
@output/line <- (maximum(ranks))<string>
@output/line <- (product(ranks))<string>
@output/line <- (minimum(ranks))<string>
"#,
    )
    .unwrap();
    let program = root.join("search");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin graph search",
    );
    for (name, input, expected) in [
        ("empty", "", Some("10\n0\n0\n0\n")),
        ("dense", "2 1 0", Some("10\n3\n0\n0\n")),
        ("hole", "2 0", Some("10\n2\n0\n0\n")),
        ("sparse", "18446744073709551615 2 0 1", Some("10\n4\n24\n1\n")),
        ("duplicate", "1 1", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        check_search_backends(root, &source, &config, &program, name, expected, "duplicate");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI build and Boolean text conversion"]
fn public_thin_host_formats_boolean_text() {
    let directory = case_directory("thin-boolean-text-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("boolean.mec");
    fs::write(&source, r#"+> @input := cli/stdin
+> @output := cli/stdout
flag := (@input/text)_length == 1
@output/line <- flag<string>
@output/line <- ("value=" + (¬flag)<string>)
"#).unwrap();
    let program = root.join("boolean");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &program), root, "build", 300),
        "build Boolean conversion",
    );
    for (name, input, answer) in [
        ("yes", "x", "true\nvalue=false\n"),
        ("no", "xy", "false\nvalue=true\n"),
    ] {
        fs::write(root.join("stdin"), input).unwrap();
        check_search_backends(root, &source, &config, &program, name, Some(answer), "");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI build and pair set conversion"]
fn public_thin_host_converts_pair_rows_without_reordering_the_source() {
    let directory = case_directory("thin-pair-conversion-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("pairs.mec");
    fs::write(&source, r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout
pairs := [(a,b) | row <- lines(@input/text), w := row_split, a<u64> <- [w[1]], b<u64> <- [w[2]]]
unique<{(u64,u64)}> := pairs
count := unique_size
@output/line <- count<string>
reverse := [a | (a,b) <- pairs, (b,a) ∈ unique]
hits := reverse_length
first := (hits > 0)? | true => reverse[1] | * => 0u64.
@output/line <- hits<string>
@output/line <- first<string>
"#).unwrap();
    let program = root.join("pairs");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &program), root, "build", 300),
        "build pair conversion",
    );
    for (name, input, answer) in [
        ("empty", "", "0\n0\n0\n"),
        ("repeated", "2 1\n1 2\n4 1\n1 2\n", "3\n3\n2\n"),
        ("wide", "18446744073709551615 0\n0 0\n", "2\n1\n0\n"),
    ] {
        fs::write(root.join("stdin"), input).unwrap();
        check_search_backends(root, &source, &config, &program, name, Some(answer), "");
    }
    complete(root);
}

#[test]
#[ignore = "public CLI comparison of resident and thin runtime-width row keys"]
fn public_thin_host_owns_runtime_sized_row_set_keys() {
    let directory = case_directory("thin-row-keys-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("row-keys.mec");
    fs::write(
        &source,
        r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

<row> := <[u64]:1,_>
<rows> := <{row}>
<priorities> := <{(u64,row)}>
width := (@input/text)_length
key(n<u64>) => result<row> := result := [n | i <- 0u64..=width, i != 0].
gather(seen<rows>, n<u64>) => total<u64> :=
  next := seen ∪ {key(n)}
  total := (n == 1)? | true => next_size | * => gather(next,n - 1).
empty<rows> := {}
left<rows> := {key(n) | n <- [9u64 1u64 9u64]}
three<row> := [3u64 | i <- 0u64..=width, i != 0 ∨ width == 2]
right<rows> := {key(1),three}
joined := left ∪ right
shared := left ∩ right
difference := left ∖ right
tagged<priorities> := {(n,key(n)) | n <- 1..=3u64} ∪ {(9u64,key(9)),(1u64,key(1))}
fixed<priorities> := {(1u64,[width width])}
fixed-present! := (1u64,[width width]) ∈ fixed
extra := joined ∖ shared
valid! := extra ⊆ joined ∧ key(1) ∈ shared ∧ key(9) ∈ joined ∧ key(1) ∉ difference ∧ left ⊆ joined
@output/line <- (joined_size)<string>
@output/line <- (sum([sum(k) | k <- difference]))<string>
@output/line <- (sum([pair.1 + sum(pair.2) | pair <- tagged]))<string>
@output/line <- (gather(empty,3))<string>
"#,
    )
    .unwrap();
    let program = root.join("row-keys");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin row sets",
    );

    // Width zero still has one distinct row. With two input characters
    // the right set deliberately mixes widths and must fail before output.
    for (name, input, expected) in [
        ("empty-rows", "", Some("1\n0\n15\n1\n")),
        ("one-column", "a", Some("3\n9\n30\n3\n")),
        ("many-columns", "abc", Some("3\n27\n60\n3\n")),
        ("ragged", "ab", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        check_search_backends(root, &source, &config, &program, name, expected, "same row length");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with recursive tuple set checks"]
fn public_thin_host_preserves_recursive_tuple_sets() {
    use std::process::Command;

    let directory = case_directory("thin-tuple-sets-");
    let root = directory.path();
    let source = root.join("sets.mec");
    fs::write(
        &source,
        r#"+> @input := cli/stdin
+> @output := cli/stdout
<pairs-kind> := <{(u64,u64)}>
collect(i<u64>, n<u64>, prior<pairs-kind>) => result<pairs-kind> :=
  next := {p | p <- prior ∪ {(i, n)}}
  result := (i == n)? | true => next | false => collect(i + 1, n, next).
parsed<u64?> := @input/text
n := parsed? | value<u64> => value | * => 0u64.
empty<pairs-kind> := {p | p <- {(0u64,0u64)}, false}
forward := (n > 0)? | true => collect(1, n, empty) | * => empty.
pairs := {p | p <- forward ∖ {(0u64, n)}}
ids := {i | (i, j) <- pairs}
limits := {1u64, n}
overlap := ids ∩ limits
subset := (overlap ⊆ ids)? | true => 1u64 | false => 0u64.
count := [i | i <- ids]_length
boundary := [i | i <- overlap]
first := boundary[1]
last := boundary[-1]
@output/line <- subset<string>
@output/line <- count<string> + "," + first<string> + "," + last<string>
"#,
    )
    .unwrap();
    let config = thin_text_config(root);
    let executable = root.join("sets");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin recursive tuple sets",
    );

    for (case, input, expected) in [
        ("two", "2", "1\n2,1,2\n"),
        ("four", "4", "1\n4,1,4\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        success(&run, "run thin recursive tuple sets");
        assert_eq!(run.stdout, expected.as_bytes(), "{case}");
        assert!(run.stderr.is_empty(), "{case}");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with runtime optional scalar parsing checks"]
fn public_thin_host_parses_optional_u64_scalars() {
    use std::process::Command;
    let directory = case_directory("thin-optional-u64-");
    let root = directory.path();
    let source = root.join("scalar.mec");
    fs::write(
        &source,
        r#"+> @input := cli/stdin
+> @output := cli/stdout
number<u64?> := @input/text
line := number? | n<u64> => n<string> | _ => "absent".
@output/line <- line
"#,
    )
    .unwrap();
    let config = thin_text_config(root);
    let executable = root.join("scalar");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin optional U64 conversion",
    );
    for (case, payload, expected) in [
        ("zero", "0", "0\n"),
        ("leading-zero", "0042", "42\n"),
        ("maximum", "18446744073709551615", "18446744073709551615\n"),
        ("overflow", "18446744073709551616", "absent\n"),
        ("empty", "", "absent\n"),
        ("newline", "7\n", "absent\n"),
        ("sign", "+7", "absent\n"),
        ("unicode", "７", "absent\n"),
    ] {
        let input = root.join("stdin");
        fs::write(&input, payload).unwrap();
        let mut command = Command::new(&executable);
        command.env_clear().current_dir(root).stdin(fs::File::open(input).unwrap());
        let run = bounded(&mut command, root, case, 30);
        success(&run, "run thin optional U64 conversion");
        assert_eq!(run.stdout, expected.as_bytes(), "{case}");
        assert!(run.stderr.is_empty(), "{case}");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build and indexed pair text fallback checks"]
fn public_thin_host_indexes_delimited_pairs() {
    use std::process::Command;

    let directory = case_directory("thin-indexed-pairs-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("pairs.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/parse-u64
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

rows := [pair | line <- lines(@input/text), pair<(string,string)> <- [split-once(line, "=")]]
pairs := [(a, b) | (left, right) <- rows, a<u64> <- [parse-u64(left)], token <- split(replace(right, ";", " ")), b<u64> <- [parse-u64(token)]]

neighbors(key<u64>) => found<{u64}> :=
  found := {b | (a, b) <- pairs, a == key} ∪ {a | (a, b) <- pairs, b == key}.

starts := [n | (left, right) <- rows, n<u64> <- [parse-u64(left)]]
valid-starts! := starts_length == rows_length
labels := {n | n <- starts} ∪ {b | (a, b) <- pairs}
leaves := {key | key <- labels, adjacent := neighbors(key), adjacent_size < 2}
answer := sum(leaves<[u64]>)
@output/line <- answer<string>
"#,
    ).unwrap();
    let executable = root.join("pairs");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin indexed pairs",
    );

    let input = root.join("stdin");
    for (case, manual, expected) in [
        ("compact", "1=2;2\n2=3\n3=3\n4=\n", Some("5\n")),
        ("wide", "18446744073709551000=5\r\n5=6\r\n6=5\r\n", Some("18446744073709551006\n")),
        ("high-degree", "10000000000000000000=1;2;3;4;5\n", Some("15\n")),
        ("whitespace", "1=2; \u{2003} 3\r\nmissing delimiter\n", Some("5\n")),
        ("max", "18446744073709551615=\n", Some("18446744073709551615\n")),
        ("overflow", "18446744073709551616=\n", None),
    ] {
        fs::write(&input, manual).unwrap();
        let mut command = Command::new(&executable);
        command.env_clear().current_dir(root).stdin(fs::File::open(&input).unwrap());
        let run = bounded(&mut command, root, case, 30);
        if let Some(expected) = expected {
            success(&run, case);
            assert_eq!(run.stdout, expected.as_bytes(), "{case}");
            assert!(run.stderr.is_empty(), "{case}");
        } else {
            assert!(!run.status.success(), "{case}");
            assert!(run.stdout.is_empty(), "{case}");
        }
    }
    for size in [16_383, 16_384, 16_385] {
        let suffix = "\n1=2\n";
        let manual = "x".repeat(size - suffix.len()) + suffix;
        fs::write(&input, manual).unwrap();
        let mut command = Command::new(&executable);
        command.env_clear().current_dir(root).stdin(fs::File::open(&input).unwrap());
        let run = bounded(&mut command, root, &format!("input-{size}"), 30);
        success(&run, "read through EOF");
        assert_eq!(run.stdout, b"3\n");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with ordered pair projections"]
fn public_thin_host_preserves_pair_projection_order() {
    use std::process::Command;

    let directory = case_directory("thin-ordered-pairs-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("pairs.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

rows := [pair | line <- lines(@input/text), pair<(string,string)> <- [split-once(line, "=")]]
pairs := [(a, b) | (left, right) <- rows, a<u64> <- [parse-u64(left)], token <- split(replace(right, ";", " ")), b<u64> <- [parse-u64(token)]]

neighbors(key<u64>) => found<{u64}> :=
  found := {b | (a, b) <- pairs, a == key} ∪ {a | (a, b) <- pairs, b == key}.

labels := {n | (left, right) <- rows, n<u64> <- [parse-u64(left)]} ∪ {b | (a, b) <- pairs}
reviewed := {id | id <- labels, adjacent := neighbors(id), adjacent_size < 16}
total := [id | id <- reviewed]_length
selected := neighbors(9)
ordered := [id | id <- selected]
first := ordered[1]
last := ordered[-1]
first-over-one := [id | id <- selected, id > 1]
next := first-over-one[1]
@output/line <- total<string>
@output/line <- first<string> + "," + next<string> + "," + last<string>
"#,
    )
    .unwrap();
    let executable = root.join("pairs");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin ordered pairs",
    );

    for (case, manual, expected) in [
        ("dense", "9=4;2;2\n1=9\n9=2\n", "4\n1,2,4\n"),
        ("sparse", "9=18446744073709551615;2\r\n1=9\n9=1\n", "4\n1,2,18446744073709551615\n"),
        ("high-degree", "9=8;7;6;2;1\n8=9\n", "6\n1,2,8\n"),
        ("whitespace", "9=4; \u{2003} 2\n1=9", "4\n1,2,4\n"),
    ] {
        let input = root.join("stdin");
        fs::write(&input, manual).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            case,
            30,
        );
        success(&run, "run thin ordered pairs");
        assert_eq!(run.stdout, expected.as_bytes(), "{case}");
        assert!(run.stderr.is_empty(), "{case}");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with indexed frontier lifetime checks"]
fn public_thin_host_preserves_indexed_frontier_order_and_snapshots() {
    use std::process::Command;

    let directory = case_directory("thin-indexed-frontier-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("frontier.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

rows := [row | line <- lines(@input/text), row<(string,string)> <- [split-once(line, "=")]]
edges := [(a, b) | (left, right) <- rows, a<u64> <- [parse-u64(left)], token <- split(replace(right, ";", " ")), b<u64> <- [parse-u64(token)]]

neighbors(key<u64>) => adjacent<{u64}> :=
  adjacent := {b | (a, b) <- edges, a == key} ∪ {a | (a, b) <- edges, b == key}.

extremes(next<{u64}>, previous<{u64}>) => answer<(u64,u64,u64)> :=
  current<[u64]> := next
  earlier<[u64]> := previous
  answer := (current[1], current[-1], earlier[-1]).

walk(i<u64>, frontier<{u64}>, visited<{u64}>, previous<{u64}>) => answer<(u64,u64,u64)> :=
  adjacent := {other | key <- frontier, near := neighbors(key), other <- near}
  next := adjacent ∖ visited
  seen := visited ∪ next
  answer := (i == 4)?
    | true => extremes(next, previous)
    | false => walk(i + 1, next, seen, frontier).

labels := {n | (left, right) <- rows, n<u64> <- [parse-u64(left)]} ∪ {b | (a, b) <- edges}
count := [id | id <- labels]_length
seed := {0u64}
(first, last, prior) := walk(1, seed, seed, seed)
@output/line <- first<string> + "," + last<string> + "," + prior<string>
@output/line <- count<string>
"#,
    )
    .unwrap();
    let executable = root.join("frontier");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin indexed frontier",
    );

    let dense = "0=64;2;70;70;0\n64=12;129\n2=65;140\n70=5;65\n5=145\n129=141\n140=4\n4=211\n141=154\n145=153\n";
    let sparse = "0=18446744073709551615;2;70;70;0\n18446744073709551615=12;9223372036854775811\n2=65;18446744073709551000\n70=5;65\n5=18446744073709551614\n9223372036854775811=141\n18446744073709551000=4\n4=18446744073709551613\n141=154\n18446744073709551614=153\n";
    let mut wide = dense.to_owned();
    for key in 512..4130 {
        wide.push_str(&format!("{key}={}\n", key + 1));
    }
    for (case, input, expected) in [
        ("dense", dense, "153,211,140\n15\n"),
        ("sparse", sparse, "153,18446744073709551613,18446744073709551000\n15\n"),
        ("wide", wide.as_str(), "153,211,140\n3634\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let output = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        success(&output, "run thin indexed frontier");
        assert_eq!(output.stdout, expected.as_bytes(), "{case}");
        assert!(output.stderr.is_empty(), "{case}");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with indexed layer searches"]
fn public_thin_host_preserves_indexed_layer_searches() {
    use std::process::Command;

    let directory = case_directory("thin-layer-search-");
    let root = directory.path();
    let config = thin_text_config(root);
    let program = r#"+> text/*
+> number/parse-u64
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

rows := [row | line <- lines(@input/text), row<(string,string)> <- [split-once(line, "=")]]
edges := [(a, b) | (left, right) <- rows, a<u64> <- [parse-u64(left)], token <- split(replace(right, ";", " ")), b<u64> <- [parse-u64(token)]]
labels := {n | (left, right) <- rows, n<u64> <- [parse-u64(left)]} ∪ {b | (a, b) <- edges}

neighbors(key<u64>) => adjacent<{u64}> :=
  adjacent := {b | (a, b) <- edges, a == key} ∪ {a | (a, b) <- edges, b == key}.

<depths> := <{(u64,u64)}>
distance-levels(depth<u64>, frontier<{u64}>, seen<{u64}>, pending<{u64}>, prior<depths>) => result<depths> :=
  found := frontier ∩ pending
  measured := {entry | entry <- prior ∪ {(key, depth) | key <- found}}
  remaining := pending ∖ found
  adjacent := {other | key <- frontier, near := neighbors(key), other <- near}
  next := adjacent ∖ seen
  visited := seen ∪ next
  empty<{u64}> := {}
  result := ((next ⊆ empty) ∨ (remaining ⊆ empty))?
    | true => measured
    | false => distance-levels(depth + 1, next, visited, remaining, measured).

distances(origin<u64>, targets<{u64}>) => result<depths> :=
  empty<depths> := {}
  result := distance-levels(0, {origin}, {origin}, targets, empty).

last-layer(frontier<{u64}>, seen<{u64}>) => total<u64> :=
  adjacent := {other | key <- frontier, near := neighbors(key), other <- near}
  next := adjacent ∖ seen
  visited := seen ∪ next
  empty<{u64}> := {}
  total := (next ⊆ empty)?
    | true => sum(frontier<[u64]>)
    | false => last-layer(next, visited).

probes := distances(9, labels)
ordered := [pair | pair <- probes]
count := ordered_length
total := sum([depth | (key, depth) <- probes])
first := ordered[1]
last := ordered[-1]
first-key := first.1
first-depth := first.2
last-key := last.1
last-depth := last.2
@output/line <- count<string> + "," + total<string>
@output/line <- first-key<string> + "," + first-depth<string>
@output/line <- last-key<string> + "," + last-depth<string>

initial := {9u64}
empty<{u64}> := {}
last-sum := last-layer(initial, initial)
with-visited := last-layer(initial, {2u64, 9u64})
empty-sum := last-layer(empty, empty)
target-distances := distances(9, {7u64})
target := [d | (key, d) <- target-distances]
single := target[1]
rim := {light | light <- labels, adjacent := neighbors(light), adjacent_size < 4}
low-rim := {light | light <- rim, light < 99}
terminal := last-layer(low-rim, low-rim)
@output/line <- last-sum<string> + "," + with-visited<string> + "," + empty-sum<string>
@output/line <- single<string>
@output/line <- terminal<string>
"#;
    let dense = "9=4;2;2\n1=9\n2=7\n4=8\n7=6\n8=6\n15=16\n99=\n";
    let sparse = "9=18446744073709551615;2;2\n1=9\n2=7\n18446744073709551615=8\n7=6\n8=6\n15=16\n99=\n";
    let rectangle = "0=1;4\n1=2;5\n2=3;6\n3=7\n4=5;8\n5=6;9\n6=7;10\n7=11\n8=9\n9=10\n10=11\n";
    let missing_edge = "0=1;4\n1=2;5\n2=3;6\n3=7\n4=5;8\n5=9\n6=7;10\n7=11\n8=9\n9=10\n10=11\n";
    for (name, step, cases) in [
        ("unit-step", 1, [
            ("dense", dense, "7,10\n1,1\n9,0\n6,7,0\n2\n68\n"),
            ("sparse", sparse, "7,10\n1,1\n18446744073709551615,1\n6,7,0\n2\n18446744073709551615\n"),
            ("rectangle", rectangle, "12,24\n0,3\n11,2\n3,3,0\n3\n11\n"),
            ("missing-edge", missing_edge, "12,24\n0,3\n11,2\n3,3,0\n3\n66\n"),
        ]),
        ("double-step", 2, [
            ("dense", dense, "7,20\n1,2\n9,0\n6,7,0\n4\n68\n"),
            ("sparse", sparse, "7,20\n1,2\n18446744073709551615,2\n6,7,0\n4\n18446744073709551615\n"),
            ("rectangle", rectangle, "12,48\n0,6\n11,4\n3,3,0\n6\n11\n"),
            ("missing-edge", missing_edge, "12,48\n0,6\n11,4\n3,3,0\n6\n66\n"),
        ]),
    ] {
        let source = root.join(format!("{name}.mec"));
        fs::write(&source, program.replace("depth + 1", &format!("depth + {step}"))).unwrap();
        let executable = root.join(name);
        success(
            &bounded(&mut thin_text_build(root, &config, &source, &executable), root, name, 300),
            "build thin indexed layer searches",
        );
        let object = fs::read(project(&executable).join("program.o")).unwrap();
        let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
        assert!(imports(b"mech_thin_flow_parse_packed_pairs"), "{name}");
        assert!(imports(b"mech_thin_flow_last_layer_sum"), "{name}");
        assert_eq!(imports(b"mech_thin_flow_probe_distances"), step == 1, "{name}");

        for (case, input, expected) in cases {
            let stdin = root.join("stdin");
            fs::write(&stdin, input).unwrap();
            let output = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("{name}-{case}"),
                30,
            );
            success(&output, "run thin indexed layer searches");
            assert_eq!(output.stdout, expected.as_bytes(), "{name} {case}");
            assert!(output.stderr.is_empty(), "{name} {case}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public thin builds for standard graph operations"]
fn public_thin_host_lowers_standard_graph_operations() {
    use std::{fmt::Write, process::Command};

    let directory = case_directory("thin-standard-graph-");
    let root = directory.path();
    let config = thin_text_config(root);
    let program = r#"+> graph
+> text/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

rows := [pair | line <- lines(@input/text), pair<(string,string)> <- [split-once(line, "-")]]
edges := [(a,b) | (left, tail) <- rows, a<u64> <- [left], word <- split(replace(tail, ",", " ")), b<u64> <- [word]]
wiring := graph/edge-index/undirected(edges)
counts := wiring_degrees
seed := {id | (id, degree) <- counts, degree < 4}
outer<[u64]> := wiring_farthest(seed)
probes := {id | (id, degree) <- counts} ∪ {0u64, 700u64}
layers := wiring_distances(0, probes)
other := graph/edge-index/distances(wiring, 700, probes)
vertices := counts_length
degree-total := sum([degree | (id, degree) <- counts])
farthest-count := outer_length
farthest-total := sum([id % 97 | id <- outer])
first-total := sum([n | (id, n) <- layers])
first-count := [1 | (id, n) <- layers]_length
second-total := sum([n | (id, n) <- other])
second-count := [1 | (id, n) <- other]_length
@output/line <- vertices<string>
@output/line <- degree-total<string>
@output/line <- farthest-count<string>
@output/line <- farthest-total<string>
@output/line <- first-total<string>
@output/line <- first-count<string>
@output/line <- second-total<string>
@output/line <- second-count<string>
"#;
    // Both the final one-based vertex slot and its finite depth plus one
    // exceed 16 bits. A path also forces the rectangle proof to fall back.
    let last = u64::from(u16::MAX) + 1;
    let mut wide_path = String::new();
    for label in 0..last {
        writeln!(wide_path, "{label}-{}", label + 1).unwrap();
    }
    writeln!(wide_path, "{last}-{0},{0}", last - 1).unwrap();
    let vertices = last + 1;
    let arcs = last * 2;
    let residue_sum = (0..=last).map(|label| label % 97).sum::<u64>();
    let first_depths = last * vertices / 2;
    let other_depths = (0..=last).map(|label| label.abs_diff(700)).sum::<u64>();
    let wide_answers = format!(
        "{vertices}\n{arcs}\n{vertices}\n{residue_sum}\n{first_depths}\n{vertices}\n{other_depths}\n{vertices}\n"
    );
    let wide_arcs = format!("{arcs}\n");
    let graphs = [
        ("grid", "0-1,3\n1-2,4\n2-5\n3-4,6\n4-5,7\n5-8\n6-7\n7-8\n", "9\n24\n1\n4\n18\n9\n0\n1\n", "24\n"),
        ("compact-crlf", "0000-0001,0002\r\n0001-0003\r\n0002-0003\r\n0003-", "4\n8\n4\n6\n4\n4\n0\n1\n", "8\n"),
        ("spaced-decimal", "0- 1,  2 \r\n1-3\r\n2-3\r\n3-\r\n", "4\n8\n4\n6\n4\n4\n0\n1\n", "8\n"),
        ("filtered-decimal", "bad-12\r\n0- 1,  bad, 18446744073709551616, 2 \r\n1-3\r\n2-3, 3.0\r\n3-\r\n", "4\n8\n4\n6\n4\n4\n0\n1\n", "8\n"),
        ("rectangular-component", "0-1,3\n1-2,4\n2-5\n3-4,6\n4-5,7\n5-8\n6-7\n7-8\n700-701\n", "11\n26\n1\n4\n18\n9\n1\n2\n", "26\n"),
        ("missing-edge", "0-1,3\n1-2,4\n2-5\n3-4,6\n4-5\n5-8\n6-7\n7-8\n", "9\n22\n9\n36\n18\n9\n0\n1\n", "22\n"),
        ("sparse", "0-1,1,0\r\n1-0,18446744073709551615\r\n18446744073709551615-2\r\n700-701\r\n1234567-\r\n", "6\n9\n6\n106\n6\n4\n1\n2\n", "9\n"),
        ("high-degree", "0-1,2,3,4,5\n", "6\n10\n1\n0\n5\n6\n0\n1\n", "10\n"),
        ("empty", "0-\n700-\n", "0\n0\n0\n0\n0\n1\n0\n1\n", "0\n"),
        ("wide-path", wide_path.as_str(), wide_answers.as_str(), wide_arcs.as_str()),
    ];
    // An explicit read of the compressed rows requires their canonical values.
    for (name, extra) in [
        ("packed-graph", ""),
        ("shared-graph", "(labels, starts, targets) := wiring\nwire-count := targets_length\n@output/line <- wire-count<string>\n"),
    ] {
        let source = root.join(format!("{name}.mec"));
        fs::write(&source, format!("{program}{extra}")).unwrap();
        let output = root.join(name);
        success(
            &bounded(&mut thin_text_build(root, &config, &source, &output), root, name, 300),
            "build standard graph operations",
        );
        let object = fs::read(project(&output).join("program.o")).unwrap();
        let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
        assert!(imports(b"mech_thin_flow_resize_words"), "{name}");
        assert!(imports(b"mech_thin_flow_deduplicate_pairs"), "{name}");
        assert_eq!(imports(b"mech_thin_flow_parse_flat_pairs"), extra.is_empty(), "{name}");
        assert_eq!(imports(b"mech_thin_flow_span_data"), extra.is_empty(), "{name}");
        for symbol in [
            &b"mech_thin_flow_symmetric_csr"[..],
            b"mech_thin_flow_csr_degrees",
            b"mech_thin_flow_csr_distances",
            b"mech_thin_flow_csr_farthest",
            b"mech_thin_flow_parse_csr",
        ] {
            assert!(!imports(symbol), "{name}: {}", String::from_utf8_lossy(symbol));
        }

        for (case, input, answers, wires) in graphs {
            let stdin = root.join("stdin");
            fs::write(&stdin, input).unwrap();
            let actual = bounded(
                Command::new(&output)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("{name}-{case}"),
                30,
            );
            success(&actual, "run standard graph operations");
            let expected = if extra.is_empty() { answers.to_owned() } else { format!("{answers}{wires}") };
            assert_eq!(actual.stdout, expected.as_bytes(), "{name} {case}");
            assert!(actual.stderr.is_empty(), "{name} {case}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with tagged canonical pair sets"]
fn public_thin_host_merges_tagged_pair_sets_in_canonical_order() {
    use std::process::Command;

    let directory = case_directory("thin-tagged-pairs-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("tagged.mec");
    fs::write(
        &source,
        r#"+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

summary(values<{(u64,u64)}>) => text<string> :=
  ordered := [pair | pair <- values]
  count := ordered_length
  third := ordered[3]
  last := ordered[-1]
  middle-key := third.1
  last-value := last.2
  text := count<string> + "," + middle-key<string> + "," + last-value<string>.

parsed := parse-u64(@input/text)
tag := parsed? | value<u64> => value | * => 0u64.
keys := {key | key <- [1u64 3u64 4u64], key <= tag}
prior := {(1u64, 1u64), (1u64, 4u64), (4u64, 0u64)}
by-key := {entry | entry <- prior ∪ {(key, tag) | key <- keys}}
by-tag := {entry | entry <- {(tag, key) | key <- keys} ∪ prior}
@output/line <- summary(by-key)
@output/line <- summary(by-tag)
"#,
    )
    .unwrap();
    let executable = root.join("tagged");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin tagged pair sets",
    );

    for (case, input, expected) in [
        ("empty", "0", "3,4,0\n3,4,0\n"),
        ("duplicate", "1", "3,4,0\n3,4,0\n"),
        ("mixed", "4", "5,3,4\n6,4,4\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let output = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        success(&output, "run thin tagged pair sets");
        assert_eq!(output.stdout, expected.as_bytes(), "{case}");
        assert!(output.stderr.is_empty(), "{case}");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with checked first-element projections"]
fn public_thin_host_evaluates_all_items_of_first_element_projection() {
    use std::process::Command;

    let directory = case_directory("thin-first-element-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("first.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

values := [n | n<u64> <- lines(@input/text)]
choices := [20u64 / n | n <- values, n < 10]
first := choices[1]
cloned := [6u64 | i <- 1..=values_length]
second := cloned[1]
@output/line <- first<string> + "," + second<string>
"#,
    )
    .unwrap();
    let executable = root.join("first");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin first element",
    );

    for (case, payload, expected) in [
        ("ordered", "4\n2\n", Some("5,6\n")),
        ("filtered", "12\n5\n2", Some("4,6\n")),
        ("empty", "10\n30", None),
        ("late-division-by-zero", "4\n0\n", None),
    ] {
        let input = root.join("stdin");
        fs::write(&input, payload).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            case,
            30,
        );
        if let Some(expected) = expected {
            success(&run, "run thin first element");
            assert_eq!(run.stdout, expected.as_bytes(), "{case}");
            assert!(run.stderr.is_empty(), "{case}");
        } else {
            assert!(!run.status.success(), "{case}");
            assert!(run.stdout.is_empty(), "{case}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin builds with text and wide numeric boundary checks"]
fn public_thin_host_lowers_slices_fsm_payloads_and_wide_sums() {
    use std::process::Command;
    let directory = case_directory("thin-fsm-slice-wide-");
    let root = directory.path();
    let config = thin_text_config(root);
    let fixtures: &[(&str, &str, &[(&str, Option<&str>)])] = &[
        (
            "concat-in-loop",
            r#"+> @input := cli/stdin
+> @output := cli/stdout
+> stats/sum
input := @input/text
sizes := [pair_length | character <- input, pair := character + "x"]
answer := sum(sizes)
@output/line <- answer<string>
"#,
            &[
                ("abcdefghijklmnopqrstuvwxyzabcdefghijklmn", Some("80\n")),
                ("é👩‍🔬\r\n", Some("6\n")),
                ("", Some("0\n")),
            ],
        ),
        (
            "string-slices",
            r#"+> @input := cli/stdin
+> @output := cli/stdout
text := @input/text
count := text_length
first := text[1]
middle := text[2..=(count - 1)]
last := text[-1]
fixed := text[1..=2]
@output/line <- first
@output/line <- middle
@output/line <- last
@output/line <- fixed
"#,
            &[
                ("ABCDE", Some("A\nBCD\nE\nAB\n")),
                ("Aé👩‍🔬Z", Some("A\né👩‍🔬\nZ\nAé\n")),
                ("a\r\nbc", Some("a\n\r\nb\nc\na\r\n\n")),
                ("A", None),
                ("", None),
            ],
        ),
        (
            "runtime-word-vectors",
            r#"+> @input := cli/stdin
+> @output := cli/stdout
peel(values<[u64]>, rounds<u64>) => out<u64> :=
  end := values_length
  out := (rounds == 0)? | true => values[1] | * => peel(values[2..=end], rounds - 1).

n := (@input/text)_length
left := [i | i <- 1..=n]
right := [10 + i | i <- 1..=n, i % 2 == 0]
row := [left right]
column := [left'; right']
count := row_length
answer := peel(row, count - 1)
@output/line <- count<string>
@output/line <- answer<string>
@output/line <- (column[-1])<string>
"#,
            &[
                ("a", Some("1\n1\n1\n")),
                ("abcd", Some("6\n14\n14\n")),
                ("abcdefg", Some("10\n16\n16\n")),
            ],
        ),
        (
            "coordinate-set-snapshots",
            r#"+> @input := cli/stdin
+> @output := cli/stdout

  n := (@input/text)_length
  nodes := [i | i <- 1..=n]
  graph := {(x, 1u64): {(i, i + 10) | i <- nodes, i < x} | j <- nodes, x := n + 1 - j}
  first := [q | q <- graph{(1u64, 1u64)}]_length
  row := [q | q <- graph{(n, 1u64)}]
  answer<u64> := row?
    | [] => 0
    | [neighbor] => neighbor.2
    | [(a,b), (c,d)] => a + b + c + d
    | * => row_length.
  @output/line <- first<string>
  @output/line <- answer<string>
"#,
            &[
                ("a", Some("0\n0\n")),
                ("ab", Some("0\n11\n")),
                ("abc", Some("0\n26\n")),
                ("abcde", Some("0\n4\n")),
            ],
        ),
        (
            "duplicate-coordinate-key",
            r#"+> @input := cli/stdin
+> @output := cli/stdout

  n := (@input/text)_length
  nodes := [i | i <- 1..=(n + 1), i <= n]
  graph := {(1u64, 1u64): {j | j <- nodes, j < i} | i <- nodes}
  set := graph{(1u64, 1u64)}
  count := [i | i <- set]_length
  @output/line <- count<string>
"#,
            &[
                ("a", Some("0\n")),
                ("ab", None),
            ],
        ),
        (
            "implicit-array-pattern-guard",
            r#"+> @input := cli/stdin
+> @output := cli/stdout

  n := (@input/text)_length
  row := [n]
  result<u64> := row? | [neighbor] => neighbor | * => 0.
  @output/line <- result<string>
"#,
            &[("abc", Some("3\n")), ("é", Some("1\n"))],
        ),
        (
            "fixed-fsm",
            r#"+> @input := cli/stdin
+> @output := cli/stdout
#Counter(seed<u64>) => <u64>
  | :Start(value<u64>)
  | :Done(value<u64>, text<string>).
#Counter(seed) -> :Start(7u64)
  :Start(value) -> :Done(seed + value, "ready")
  :Done(value, text) => value.
input := @input/text
answer := #Counter(input_length)
@output/line <- answer<string>
"#,
            &[("A", Some("8\n")), ("ABCDE", Some("12\n"))],
        ),
        (
            "wide-sum",
            r#"+> @input := cli/stdin
+> @output := cli/stdout
+> stats/sum
maximum := 18446744073709551615u64
values := [maximum | character <- @input/text]
wide<[u128]> := values
answer := sum(wide)
@output/line <- answer<string>
"#,
            &[
                ("AB", Some("36893488147419103230\n")),
                ("é👩‍🔬Z", Some("55340232221128654845\n")),
                ("", Some("0\n")),
            ],
        ),
        (
            "wide-overflow",
            r#"+> @input := cli/stdin
+> @output := cli/stdout
+> stats/sum
maximum := 340282366920938463463374607431768211455u128
values := [maximum | character <- @input/text]
copied := [value | value <- values]
answer := sum(copied)
@output/line <- answer<string>
"#,
            &[
                ("A", Some("340282366920938463463374607431768211455\n")),
                ("AB", None),
            ],
        ),
    ];
    for &(name, body, cases) in fixtures {
        let source = root.join(format!("{name}.mec"));
        fs::write(&source, body).unwrap();
        let executable = root.join(name);
        success(
            &bounded(
                &mut thin_text_build(root, &config, &source, &executable),
                root,
                &format!("{name}-build"),
                300,
            ),
            name,
        );
        let input = root.join("stdin");
        for (case, &(payload, expected)) in cases.iter().enumerate() {
            fs::write(&input, payload).unwrap();
            let mut command = Command::new(&executable);
            command
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap());
            let run = bounded(&mut command, root, &format!("{name}-{case}"), 30);
            if let Some(expected) = expected {
                success(&run, name);
                assert_eq!(run.stdout, expected.as_bytes(), "{name} case {case}");
                assert!(run.stderr.is_empty(), "{name} case {case}");
            } else {
                assert!(!run.status.success(), "{name} case {case}");
                assert!(run.stdout.is_empty(), "{name} case {case}");
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin source and bytecode builds with standalone execution"]
fn public_thin_host_lowers_text_maps_and_sequence_length() {
    use std::process::Command;
    let directory = case_directory("thin-map-length-");
    let root = directory.path();
    let source = root.join("transitions.mec");
    fs::write(
        &source,
        r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout
entries := {"é": 5u64, "é": 18446744073709551615u64, "🧑‍🚀": 3u64, "/": 2u64, "*": 7u64}
lines := text/lines(@input/text)
input-count := lines_length
text := text/join(lines, "/") + "*"
words := [entries{grapheme} | grapheme <- text]
n := words_length
changes := [i | i <- 1u64..=n, i > 1u64, words[i] <= words[i - 1u64]]_length
last := words[-1]
letters := text_length
fixed := [1u64 2u64 3u64]_length
@output/line <- changes<string>
@output/line <- last<string>
@output/line <- input-count<string>
@output/line <- letters<string>
@output/line <- fixed<string>
"#,
    )
    .unwrap();
    let config = thin_text_config(root);
    let bytecode = root.join("transitions.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "emit bytecode",
    );
    let mut objects = Vec::new();
    for (index, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("transitions-{index}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{index}"),
                300,
            ),
            "build thin text projection",
        );
        objects.push(fs::read(project(&executable).join("program.o")).unwrap());
        let standalone = root.join(format!("standalone-{index}"));
        fs::create_dir(&standalone).unwrap();
        let local = standalone.join("solve");
        fs::copy(&executable, &local).unwrap();
        for (case, (payload, expected)) in [
            ("", Some("0\n7\n0\n1\n3\n")),
            ("é\r\n🧑‍🚀é\r\n", Some("2\n7\n2\n5\n3\n")),
            ("éééé\n", Some("3\n7\n1\n5\n3\n")),
            ("missing", None),
        ]
        .into_iter()
        .enumerate()
        {
            let input = root.join("stdin");
            fs::write(&input, payload).unwrap();
            let mut command = Command::new(&local);
            command
                .env_clear()
                .current_dir(&standalone)
                .stdin(fs::File::open(input).unwrap());
            let run = bounded(&mut command, root, &format!("run-{index}-{case}"), 30);
            if let Some(expected) = expected {
                success(&run, "run thin text projection");
                assert_eq!(run.stdout, expected.as_bytes());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
            }
        }
    }
    assert_eq!(objects[0], objects[1]);
    complete(root);
}

#[test]
#[ignore = "explicit public thin build with dynamic string maps and tuple payloads"]
fn public_thin_host_retains_string_keyed_maps_across_tail_calls() {
    use std::process::Command;

    let directory = case_directory("thin-dynamic-string-map-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("maps.mec");
    fs::write(
        &source,
        r#"+> map/*
+> text
+> @input := cli/stdin
+> @output := cli/stdout

<text-map> := <{string:string}>
<point-map> := <{string:(f64,f64)}>
keys := text/lines(@input/text)

build-maps(i<u64>, texts<text-map>, points<point-map>) => result<(text-map,point-map)> :=
  n := i<f64>
  result := (i <= keys_length)?
    | false => (texts, points)
    | true => build-maps(i + 1, insert(texts, keys[i], i<string>), insert(points, keys[i], (n / 2, 0.0 - n))).

empty-texts<text-map> := new()
empty-points<point-map> := new()
(texts, points) := build-maps(1, empty-texts, empty-points)
updated := insert(texts, "é", "changed")
(x, y) := points{"é"}
presence := contains-key(points, "é")? | true => "present" | false => "missing".
@output/line <- updated{"é"}
@output/line <- texts{"é"}
@output/line <- texts{"é"}
@output/line <- x<string> + "," + y<string>
@output/line <- presence
"#,
    )
    .unwrap();
    let output = root.join("maps");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build thin string maps",
    );
    for (name, input, expected) in [
        ("replacement", "é\r\né\r\né", Some("changed\n3\n2\n1.5,-3\npresent\n")),
        ("missing", "A\n", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let actual = bounded(
            Command::new(&output)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&actual, "run thin string maps");
            assert_eq!(actual.stdout, expected.as_bytes());
            assert!(actual.stderr.is_empty());
        } else {
            assert!(!actual.status.success());
            assert!(actual.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for direct coordinate map replacement"]
fn public_thin_host_replaces_coordinate_map_sets() {
    use std::process::Command;

    let directory = case_directory("thin-coordinate-map-replace-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("replace.mec");
    fs::write(
        &source,
        r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

<point> := <(u64,u64)>
<wiring> := <{point:{point}}>
<words> := <{point:{u64}}>
n := (@input/text)_length
nodes := [i | i <- 1..=(n + 1), i <= n]

put(g<wiring>, p<point>, members<{point}>) => next<wiring> :=
  ~next := g
  next{p} = members.
put-sized(g<wiring>, p<point>, members<{point}:N>) => next<wiring> :=
  ~next := g
  next{p} = members.
put-words(g<words>, p<point>, members<{u64}>) => next<words> :=
  ~next := g
  next{p} = members.
put-word-vector(g<words>, p<point>, values<[u64]>) => next<words> :=
  ~next := g
  next{p} = values<{u64}>.
sum-y(g<wiring>, p<point>) => total<u64> := total := sum([y | (x, y) <- g{p}]).
observe(g<wiring>, p<point>, count<u64>) => total<u64> :=
  total := (count == 0)? | true => sum-y(g, p) | * => observe(g, p, count - 1).
shrink-all(g<wiring>, i<u64>) => fixed<wiring> :=
  first-value := observe(g, (1u64, 1u64), 2)
  fixed := ((i > n) ∨ (first-value == 0))?
    | true => g
    | * => shrink-all(put(g, (i, 1u64), {(i, 100 + i) | j <- nodes, j == 1}), i + 1).

retain(current<wiring>, saved<wiring>, i<u64>) => total<u64> :=
  p<point> := (1, 1)
  total := (i < n)?
    | true => retain(put(current, p, {(1u64, 100 + i) | j <- nodes, j == 1}), current, i + 1)
    | * => sum-y(current, p) + sum-y(saved, p).

first<point> := (1, 1)
middle<point> := (2, 1)
last<point> := (3, 1)
g<wiring> := {(x, 1u64): {(i, 10 + i) | i <- nodes, i <= x} | j <- nodes, x := n + 1 - j}
shrunk := put(g, last, {(91u64, 99u64) | i <- nodes, i == 1})
grown := put-sized(shrunk, first, {(90 + i, 100 + i) | i <- nodes})
cleared := put(grown, last, {(i, i) | i <- nodes, false})
swept := shrink-all(g, 1)
retained := retain(g, g, 1)
word-map<words> := {(x, 1u64): {i | i <- nodes, i <= x} | x <- nodes}
word-later := put-words(word-map, last, {91 + i | i <- nodes, i == 1})
word-grown := put-word-vector(word-map, first, nodes)
@output/line <- (sum-y(g, last))<string>
@output/line <- (sum-y(shrunk, last))<string>
@output/line <- (sum-y(grown, first))<string>
@output/line <- (sum-y(cleared, last))<string>
@output/line <- (sum-y(cleared, middle))<string>
@output/line <- (sum-y(swept, last))<string>
@output/line <- retained<string>
@output/line <- (sum([i | i <- word-map{last}]))<string>
@output/line <- (sum([i | i <- word-later{last}]))<string>
@output/line <- (sum([i | i <- word-grown{first}]))<string>
"#,
    )
    .unwrap();
    let output = root.join("replace");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &output),
            root,
            "build",
            300,
        ),
        "build thin coordinate map replacement",
    );

    for (name, input, expected) in [
        ("retain-versions", "abc", Some("36\n99\n306\n0\n23\n103\n203\n6\n92\n6\n")),
        ("absent-key", "a", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let result = bounded(
            Command::new(&output)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&result, "run thin coordinate map replacement");
            assert_eq!(result.stdout, expected.as_bytes(), "{name}");
            assert!(result.stderr.is_empty(), "{name}");
        } else {
            assert!(!result.status.success(), "{name}");
            assert!(result.stdout.is_empty(), "{name}");
            assert!(String::from_utf8_lossy(&result.stderr).contains("coordinate map key is absent"));
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for nested private row replacement"]
fn public_thin_host_reuses_fresh_rows_in_nested_tail_loops() {
    use std::process::Command;

    let directory = case_directory("thin-tail-private-row-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("row.mec");
    fs::write(
        &source,
        r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

<words> := <[u64]:1,_>
n := (@input/text)_length + 1

walk(row<words>, i<u64>, limit<u64>) => out<u64> :=
  value := row[i] + i
  ~next := row
  next[i] = value
  out := (i == row_length)? | true => next[limit] | * => walk(next, i + 1, limit).

fresh(seed<u64>, limit<u64>) => result<u64> :=
  ~row := [0u64 | k <- 1..=limit]
  row[1] = seed + 10
  row[limit] = seed
  result := walk(row, 1, limit).

@output/line <- (sum([fresh(i,n) | i <- 1u64..=3u64]))<string>
"#,
    )
    .unwrap();
    let program = root.join("row");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin nested private row update",
    );
    let object = fs::read(project(&program).join("program.o")).unwrap();
    let row_copy = b"mech_thin_flow_copy_words";
    assert!(!object.windows(row_copy.len()).any(|bytes| bytes == row_copy));

    for (name, input, expected) in [
        ("single-element", "", "9\n"),
        ("reentered-child", "abc", "18\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let actual = bounded(
            Command::new(&program)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        success(&actual, "run thin nested private row update");
        assert_eq!(actual.stdout, expected.as_bytes());
        assert!(actual.stderr.is_empty());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for indexed word folds"]
fn public_thin_host_reuses_word_fold_rows_and_preserves_old_cells() {
    use std::process::Command;

    let directory = case_directory("thin-private-fold-row-");
    let root = directory.path();
    let config = thin_text_config(root);
    let prelude = r#"+> @input := cli/stdin
+> @output := cli/stdout

<words> := <[u64]:1,_>
n := (@input/text)_length + 2
edit(row<words>, pair<(u64,u64)>) => next<words> :=
  (a,b) := pair
  ~next := row
  next[a] = row[a] + row[b]
  next[b] = row[a] * 2 + row[b].

"#;
    for (label, body, populated, empty) in [
        (
            "fresh",
            r#"first := (n == 3)? | true => n + 1 | * => 1u64.
moves := [(first, 2u64) (1u64, 1u64) (2u64, 1u64)]
steps := [(a, b) | (a, b) <- moves, n > 2]

seed := [i | i <- 1..=n]
result := steps_fold(seed, edit)
@output/line <- (result[1])<string>
@output/line <- (result[2])<string>
"#,
            "17\n13\n",
            "1\n2\n",
        ),
        (
            "shared",
            r#"moves := [(1u64, 2u64) (1u64, 1u64) (2u64, 1u64)]
steps := [(a, b) | (a, b) <- moves, n > 2]

preserve(row<words>, pair<(u64,u64)>) => next<words> :=
  (a,b) := pair
  bonus := (a == b)? | true => row[a] | * => 0u64.
  ~next := row
  next[a] = 50u64
  next[b] = row[a] + 1 + bonus.

repeat(row<words>, turns<u64>) => versions<(words,words)> :=
  next := steps_fold(row, edit)
  versions := (turns == 1)? | true => (row,next) | * => repeat(next, turns - 1).

seed := [i | i <- 1..=n]
(left,right) := repeat(seed, 2)
retained := steps_fold(seed, preserve)
@output/line <- (seed[1])<string>
@output/line <- (left[1])<string>
@output/line <- (left[2])<string>
@output/line <- (right[1])<string>
@output/line <- (right[2])<string>
@output/line <- (retained[1])<string>
@output/line <- (retained[2])<string>
"#,
            "1\n17\n13\n184\n137\n3\n50\n",
            "1\n1\n2\n1\n2\n1\n2\n",
        ),
    ] {
        let source = root.join(format!("{label}.mec"));
        fs::write(&source, format!("{prelude}{body}")).unwrap();
        let bytecode = source.with_extension("mecb");
        success(
            &bounded(
                &mut cli(root, &source, &bytecode, false),
                root,
                &format!("encode-{label}"),
                120,
            ),
            "encode the indexed fold",
        );
        for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
            let executable = root.join(format!("{label}-{variant}"));
            success(
                &bounded(
                    &mut thin_text_build(root, &config, input, &executable),
                    root,
                    &format!("build-{label}-{variant}"),
                    300,
                ),
                "build the indexed fold",
            );
            if label == "fresh" {
                let object = fs::read(project(&executable).join("program.o")).unwrap();
                let copy = b"mech_thin_flow_copy_words";
                assert!(!object.windows(copy.len()).any(|bytes| bytes == copy));
            }

            for (case, payload, expected) in [
                ("moves", "abc", Some(populated)),
                ("empty", "", Some(empty)),
                ("checked-index", "a", (label == "shared").then_some(populated)),
            ] {
                let stdin = root.join("stdin");
                fs::write(&stdin, payload).unwrap();
                let run = bounded(
                    Command::new(&executable)
                        .env_clear()
                        .current_dir(root)
                        .stdin(fs::File::open(&stdin).unwrap()),
                    root,
                    &format!("run-{label}-{variant}-{case}"),
                    30,
                );
                if let Some(expected) = expected {
                    success(&run, "run the indexed fold");
                    assert_eq!(run.stdout, expected.as_bytes(), "{label}-{case}");
                    assert!(run.stderr.is_empty());
                } else {
                    assert!(!run.status.success());
                    assert!(run.stdout.is_empty());
                }
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI build and resident run for collection-local indexed updates"]
fn public_collection_calls_own_their_indexed_updates() {
    use std::process::Command;

    let directory = case_directory("collection-indexed-update-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("collection.mec");
    fs::write(
        &source,
        r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

<words> := <[u64]:1,_>
n := (@input/text)_length + 1
seed := [i | i <- 1..=n]

write-slot(row<words>, p<u64>, v<u64>) => out<words> :=
  ~out := row
  out[p] = v.

fill(row<words>, i<u64>) => result<u64> :=
  ~next := row
  next[i] = 0u64
  result := (i == row_length)? | true => sum(next) | * => fill(next, i + 1).

shared(limit<u64>) => total<u64> :=
  ~row := [1u64 | k <- 1..=limit]
  row[1] = 10u64
  row[limit] = 20u64
  val := fill(row, 1)
  total := val + sum(row).

totals := [sum(write-slot(seed, i, 10 * i)) | i <- 1..=n]
@output/line <- (sum(totals))<string>
@output/line <- (sum(seed))<string>
@output/line <- (sum([shared(i) | i <- 1..=n]))<string>
"#,
    )
    .unwrap();
    let program = root.join("collection");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin collection-local indexed update",
    );
    for (name, input, expected) in [
        ("single-element", "", "10\n1\n20\n"),
        ("four-elements", "abc", "130\n10\n113\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let mut resident = Command::new(env!("CARGO_BIN_EXE_mech"));
        resident
            .args(["run", "--quiet", "--config"])
            .arg(&config)
            .args(["--deny-default-capabilities", "--no-default-capabilities", "--allow-read"])
            .arg(&source)
            .arg(&source);
        for (backend, mut command) in [("thin", Command::new(&program)), ("resident", resident)] {
            let actual = bounded(
                command.current_dir(root).stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("{name}-{backend}"),
                30,
            );
            success(&actual, "run collection-local indexed update");
            assert_eq!(actual.stdout, expected.as_bytes(), "{name}-{backend}");
            assert!(actual.stderr.is_empty(), "{name}-{backend}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for unchanged rows in mixed tail carriers"]
fn public_thin_host_borrows_unchanged_nested_word_fields() {
    use std::process::Command;

    let directory = case_directory("thin-invariant-word-view-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("rows.mec");
    fs::write(
        &source,
        r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

<words> := <[u64]:1,_>
<settings> := <(words,u64)>
n := (@input/text)_length + 1

sample(config<settings>, i<u64>, left<u64>, acc<u64>) => result<u64> :=
  (values, scale) := config
  value := values[i] * scale + values_length
  result := (left == 1)? | true => acc + value | * => sample(config,i,left - 1,acc + value).

scan(config<settings>, i<u64>, acc<u64>) => result<u64> :=
  values := config.1
  next := acc + sample(config,i,2,0)
  result := (i == values_length)? | true => next | * => scan(config,i + 1,next).

build-row(offset<u64>) => value<u64> :=
  row := [i + offset | i <- 1..=(n + offset)]
  value := scan((row,offset),1,0).

@output/line <- (sum([build-row(i) | i <- 1u64..=2u64]))<string>
"#,
    )
    .unwrap();
    let program = root.join("rows");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin invariant row views",
    );
    for (name, input, expected) in [
        ("two-extents", "", "84\n"),
        ("different-extents", "abc", "294\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let actual = bounded(
            Command::new(&program)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        success(&actual, "run thin invariant row views");
        assert_eq!(actual.stdout, expected.as_bytes());
        assert!(actual.stderr.is_empty());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with escaping word-buffer tuple fields"]
fn public_thin_host_returns_a_word_row_in_a_nested_tail_tuple() {
    use std::process::Command;

    let directory = case_directory("thin-tail-return-tuple-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("return.mec");
    fs::write(
        &source,
        r#"+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

<words> := <[u64]:1,_>
n := (@input/text)_length + 1
original := [i | i <- 1..=n]

change(row<words>, i<u64>) => result<(u64,words,u64)> :=
  next-value := row[i] + i
  ~next := row
  next[i] = next-value
  result := (i == n)? | true => (i,next,next-value) | * => change(next,i + 1).

repeat(current<words>, previous<words>, rounds<u64>) => total<u64> :=
  (count, updated, last) := change(current,1)
  total := (rounds == n)?
    | true => 100 * sum(updated) + sum(previous) + 10 * count + last
    | * => repeat(updated,current,rounds + 1).

@output/line <- (repeat(original,original,1))<string>
"#,
    )
    .unwrap();
    let program = root.join("return");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin tuple return",
    );
    for (name, input, expected) in [
        ("single-element", "", "213\n"),
        ("reentered-child", "abc", "5090\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let actual = bounded(
            Command::new(&program)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        success(&actual, "run thin tuple return");
        assert_eq!(actual.stdout, expected.as_bytes());
        assert!(actual.stderr.is_empty());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for scalar coordinate maps"]
fn public_thin_host_indexes_and_replaces_scalar_coordinate_maps() {
    use std::process::Command;

    let directory = case_directory("thin-coordinate-word-map-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("coordinates.mec");
    fs::write(
        &source,
        r#"+> @input := cli/stdin
+> @output := cli/stdout

<point> := <(u64,u64)>
<map> := <{point:u64}>
n := (@input/text)_length
data := [i | i <- 1..=n]
grid<map> := {(i,j): 10 * i + j | j <- data, i <- data, (i != 2) ∨ (j != 2)}
full<map> := {(i,j): 10 * i + j | i <- data, j <- data}
sparse<map> := {(i, 1000000000 * i): 9007199254740992 + i | i <- data}

peek(g<map>, p<point>, i<u64>) => value<u64> :=
  value := (i == 0)? | true => g{p} | * => peek(g,p,i - 1).
rewrite(g<map>, i<u64>) => changed<map> :=
  row := (i <= n)? | true => i | * => 1.
  p<point> := (row,1)
  v := peek(g,p,2)
  changed := (i > n)? | true => g | * => rewrite(g_replace(p,v + 100),i + 1).

first<point> := (1,1)
retained := grid{first}
rewritten := rewrite(grid,1)
full-rewritten := rewrite(full,1)
missing<point> := (2,2)
exists := (missing ∈ rewritten)? | true => 1u64 | * => 0u64.
last<point> := (n,n)
far<point> := (n,1000000000 * n)
@output/line <- (full-rewritten{first})<string>
@output/line <- (full{missing})<string>
@output/line <- (rewritten{first} + retained)<string>
@output/line <- (grid{first})<string>
@output/line <- exists<string>
@output/line <- (sparse{far})<string>
@output/line <- (rewritten{last})<string>
"#,
    )
    .unwrap();
    let program = root.join("coordinates");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin scalar coordinate map",
    );
    for (name, input, expected) in [
        ("all-layouts", "abc", Some("111\n22\n122\n11\n0\n9007199254740995\n33\n")),
        ("missing-key", "ab", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let result = bounded(
            Command::new(&program)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&result, "run thin scalar coordinate map");
            assert_eq!(result.stdout, expected.as_bytes());
            assert!(result.stderr.is_empty());
        } else {
            assert!(!result.status.success());
            assert!(result.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build and native execution"]
fn public_thin_host_checks_coordinate_bitmap_boundaries() {
    use std::process::Command;

    let directory = case_directory("thin-checks-coordinate-bitmap-boundaries-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("test.mec");
    fs::write(
        &source,
        r#"+> @input := cli/stdin
+> @output := cli/stdout

<point> := <(u64,u64)>
<map> := <{point:u64}>
n := (@input/text)_length
g<map> := {(n * 3 - 3 * i,7): i | i <- 1..=n}
first<point> := (0,7)
last<point> := (n * 3 - 3,7)
gap<point> := (n * 3 - 4,7)
changed := g_replace(first,0)
@output/line <- (changed{first})<string>
@output/line <- (g{first})<string>
@output/line <- (changed{last})<string>
@output/line <- (gap ∈ changed)<string>
"#,
    )
    .unwrap();
    let program = root.join("test");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin program",
    );
    let stdin = root.join("stdin");
    // Every third row is present. Exercise bit boundaries, empty
    // positions and both sides of the old direct/triples crossover.
    for n in [2, 21, 22, 23, 42, 43, 44, 300] {
        let input = "x".repeat(n);
        fs::write(&stdin, input).unwrap();
        let result = bounded(
            Command::new(&program)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            &format!("run-{n}"),
            30,
        );
        success(&result, "run thin program");
        assert!(result.stderr.is_empty());
        assert_eq!(result.stdout, format!("0\n{n}\n1\nfalse\n").as_bytes());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build and native execution"]
fn public_thin_host_ranks_partial_word_maps() {
    use std::process::Command;

    let directory = case_directory("thin-word-rank-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("offsets.mec");
    fs::write(
        &source,
        r#"+> @input := cli/stdin
+> @output := cli/stdout

n := (@input/text)_length
last := 18446744073709551615u64
keys := [last - i * n | i <- 0u64..=4u64]
m<{u64:u64}> := {key:key | key <- keys}
first := last - 4u64 * n
near := last - 3u64 * n
hole := last - 1u64
@output/line <- (m{near})<string>
@output/line <- (m{first})<string>
@output/line <- (m{last})<string>
@output/line <- (hole ∈ m)<string>
"#,
    )
    .unwrap();
    let program = root.join("offsets");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build packed scalar map",
    );
    // n=0 duplicates the key. With five distinct keys, a span of
    // 320 bits fits in five blocks. A sixth block costs more than triples.
    for n in [0usize, 1, 2, 15, 16, 21, 31, 32, 63, 64, 65, 79, 80, 4096] {
        let stdin = root.join("stdin");
        fs::write(&stdin, "x".repeat(n)).unwrap();
        let output = bounded(
            Command::new(&program)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(stdin).unwrap()),
            root,
            &format!("run-{n}"),
            30,
        );
        if n == 0 {
            assert!(!output.status.success());
            assert!(output.stdout.is_empty());
        } else {
            success(&output, "look up packed and sparse keys");
            let last = u64::MAX;
            let first = last - 4 * n as u64;
            let near = last - 3 * n as u64;
            let expected = format!("{near}\n{first}\n{last}\n{}\n", n == 1);
            assert_eq!(output.stdout, expected.as_bytes());
            assert!(output.stderr.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with inline input and direct output"]
fn public_thin_host_spills_direct_lines_without_global_storage() {
    use std::process::Command;

    let directory = case_directory("thin-direct-line-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("test.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
@output/line <- rows[1] + "!"
"#,
    )
    .unwrap();
    let program = root.join("test");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build direct line",
    );
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        // A line transform needs no mutable segment for allocation state.
        // The system linker still owns the read-only __DATA_CONST bindings.
        let dump = Command::new("/usr/bin/otool")
            .arg("-l")
            .arg(&program)
            .output()
            .unwrap();
        success(&dump, "inspect direct line");
        let load = String::from_utf8(dump.stdout).unwrap();
        assert!(load.lines().any(|l| l.trim() == "segname __TEXT"));
        assert!(!load.lines().any(|l| l.trim() == "segname __DATA"));
    }
    let input = root.join("stdin");
    // The captured input has n + 9 bytes. Appending "!" to the first
    // line brings the cursor to 2*n + 10. Cover room for the newline,
    // an exact fit without it, a spilled result, and a grown input.
    for n in [1, 254, 255, 256, 8_186, 8_187, 8_188, 16_383, 16_384, 65_537] {
        let text = "x".repeat(n);
        fs::write(&input, format!("{text}\nignored\n")).unwrap();
        let run = bounded(
            Command::new(&program)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            &format!("run-{n}"),
            30,
        );
        success(&run, "publish direct line");
        assert_eq!(run.stdout, format!("{text}!\n").as_bytes());
        assert!(run.stderr.is_empty());
    }
    // Invalid data after the spill still prevents publication.
    let mut invalid = vec![b'x'; 65_537];
    invalid.extend_from_slice(b"\n\xff");
    fs::write(&input, invalid).unwrap();
    let bad = bounded(
        Command::new(&program)
            .env_clear()
            .current_dir(root)
            .stdin(fs::File::open(&input).unwrap()),
        root,
        "invalid",
        30,
    );
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.is_empty() && !bad.stderr.is_empty());
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build and native execution"]
fn public_thin_host_retains_concatenation_spans_across_buffer_limits() {
    use std::process::Command;

    let directory = case_directory("thin-retains-concatenation-spans-across-buffer-limits-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("test.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

a := lines(@input/text)[1]
b := a + "é" + a
c := b + "☀" + a
@output/line <- c + b
"#,
    )
    .unwrap();
    let program = root.join("test");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build thin program",
    );
    let stdin = root.join("stdin");
    // Keep the first row and all outputs constant. Vary only the bytes
    // available after EOF, including exact fits and a spill during reuse.
    let a = "δ🧑‍🚀";
    let b = format!("{a}é{a}");
    let c = format!("{b}☀{a}");
    let answer = format!("{c}{b}");
    let size = 16 * 1024;
    let exact = size - b.len() - c.len() - answer.len();
    for n in [exact - 1, exact, exact + 1, size - b.len(), size - 1, size, size + 1] {
        let input = format!("{a}\n{}", "x".repeat(n - a.len() - 1));
        fs::write(&stdin, input).unwrap();
        let result = bounded(
            Command::new(&program)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            &format!("run-{n}"),
            30,
        );
        success(&result, "run thin program");
        assert!(result.stderr.is_empty());
        assert_eq!(result.stdout, format!("{answer}\n").as_bytes());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public thin build with retained map versions and borrowed word projections"]
fn public_thin_host_preserves_old_maps_and_projects_words() {
    use std::process::Command;

    let directory = case_directory("thin-map-snapshots-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("snapshots.mec");
    fs::write(
        &source,
        r#"+> map/*
+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

<points> := <{string:(u64,u64)}>
rows := lines(@input/text)
n := rows_length

grow(i<u64>, current<points>, saved<points>, total<u64>) => value<u64> :=
  changed := insert(current, "key", (i, i))
  (before, unused) := current{"key"}
  (older, rest) := saved{"key"}
  value := (i < n)?
    | true => grow(i + 1, changed, current, total + before)
    | false => total + before + older.

empty<points> := new()
seed := insert(empty, "key", (0u64, 0u64))
result := grow(1, seed, seed, 0)
words := split(replace(@input/text, ",", " "))
@output/line <- result<string>
@output/line <- words[1]
@output/line <- words[3]
@output/line <- words[2]
"#,
    )
    .unwrap();
    let output = root.join("snapshots");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build thin map snapshots and projected words",
    );
    for (name, input, expected) in [
        ("old-versions", "Ā,é\u{000b}Z\nsecond\nthird\n", Some("4\nĀ\nZ\né\n")),
        ("missing-word", "one", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let actual = bounded(
            Command::new(&output)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&actual, "run thin map snapshots and projected words");
            assert_eq!(actual.stdout, expected.as_bytes());
            assert!(actual.stderr.is_empty());
        } else {
            assert!(!actual.status.success());
            assert!(actual.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "public CLI thin build with a shared join and a checked projection"]
fn public_thin_host_reuses_checked_joined_text() {
    use std::process::Command;

    let directory = case_directory("thin-shared-join-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("joined.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout
joined := join(lines(@input/text), "")
map := {"a": 0, "b": 1, "c": 2}
prefixed := "a" + joined
words := [map{letter} | letter <- prefixed]
n := words_length
count := [i | i <- 1..=n, i > 1, words[i] <= words[i - 1]]_length
result := 3 * count + words[-1]
@output/line <- result<string>
letters<{string}> := [letter | letter <- joined]
order := "cba"
k := order_length
positions := [i | i <- 1..=k, (i == k) ∨ (order[i] ∈ letters)]
first := positions[1]
size := joined_length
@output/line <- first<string>
@output/line <- size<string>
"#,
    )
    .unwrap();
    let executable = root.join("joined");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build shared join",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    let imports = |name: &[u8]| object.windows(name.len()).any(|bytes| bytes == name);
    assert!(imports(b"mech_thin_joined_byte_bits"));
    assert!(!imports(b"mech_thin_join_text"));
    assert!(!imports(b"mech_thin_concat_text"));
    assert!(!imports(b"mech_thin_joined_text_len"));

    let stdin = root.join("stdin");
    for (i, (bytes, expected)) in [
        (b"".as_slice(), Some("0\n3\n0\n")),
        (b"\r\n\n", Some("0\n3\n0\n")),
        (b"b\r\n\nab", Some("4\n2\n3\n")),
        (b"cab\n", Some("4\n1\n3\n")),
        (b"accc\r\n", Some("11\n1\n4\n")),
        (b"a\rb", None),
        (b"bcx", None),
        ("b\n\u{301}".as_bytes(), None),
        (b"b\xff", None),
    ].into_iter().enumerate() {
        fs::write(&stdin, bytes).unwrap();
        let output = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            &format!("run-{i}"),
            30,
        );
        if let Some(expected) = expected {
            success(&output, "run shared join");
            assert_eq!(output.stdout, expected.as_bytes());
        } else {
            assert!(!output.status.success());
            assert!(output.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build and native execution"]
fn public_thin_host_projects_ascii_byte_rows() {
    use std::process::Command;

    let directory = case_directory("thin-ascii-bytes-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("alphabet.mec");
    fs::write(
        &source,
        r#"+> @input := cli/stdin
+> @output := cli/stdout

lookup := {"a": 65, "B": 255, "0": 0, "\r\n": 44, "\r": 13, "\n": 10}
codes := [lookup{ch} | ch <- @input/text + "0"]

n := codes_length
total(i<u64>, sum<u64>) => value<u64> :=
  next := sum + codes[i]
  value := (i == n)? | true => next | * => total(i + 1, next).

@output/line <- (total(1, 0))<string>
"#,
    )
    .unwrap();
    let program = root.join("alphabet");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &program),
            root,
            "build",
            300,
        ),
        "build ASCII byte projection",
    );
    let object = fs::read(project(&program).join("program.o")).unwrap();
    let symbol = b"mech_thin_flow_map_ascii_bytes";
    assert!(object.windows(symbol.len()).any(|s| s == symbol));

    // Include both halves of the ASCII table, zero, a literal 255, lone
    // CR/LF, a split CRLF, the final short vector and unsuccessful reads.
    for n in [0, 14, 15, 16, 126, 127, 128, 143, 144, 4095] {
        for (label, suffix, extra) in [
            ("full", "0aa0", Some(130)),
            ("escape", "B0a", Some(320)),
            ("joined", "\r\n0\r0\n", Some(67)),
            ("missing", "x", None),
            ("nonascii", "é", None),
        ] {
            let path = root.join("input");
            fs::write(&path, "a".repeat(n) + suffix).unwrap();
            let result = bounded(
                Command::new(&program)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(path).unwrap()),
                root,
                &format!("run-{n}-{label}"),
                30,
            );
            if let Some(extra) = extra {
                success(&result, "project ASCII bytes");
                assert_eq!(result.stdout, format!("{}\n", 65 * n + extra).as_bytes());
                assert!(result.stderr.is_empty());
            } else {
                assert!(!result.status.success());
                assert!(result.stdout.is_empty());
            }
        }
    }
}

#[test]
#[ignore = "explicit public CLI thin builds with joined ASCII maps and checked stdin"]
fn public_thin_host_fuses_private_joined_ascii_text() {
    use std::process::Command;

    let directory = case_directory("thin-ascii-join-");
    let root = directory.path();
    let config = thin_text_config(root);
    let cases = [
        (
            "prefix",
            r#""a" + text/join(text/lines(@input/text), "")"#,
            "",
            b"2\n3\n4\n".as_slice(),
        ),
        (
            "suffix",
            r#"text/join(text/lines(@input/text), "") + "a""#,
            "",
            b"3\n2\n4\n".as_slice(),
        ),
        (
            "no-affix",
            r#"text/join(text/lines(@input/text), "")"#,
            "",
            b"3\n3\n3\n".as_slice(),
        ),
        (
            "shared",
            r#""a" + text/join(text/lines(@input/text), "")"#,
            "@output/line <- joined",
            b"2\n3\n4\nabab\n".as_slice(),
        ),
    ];
    for (name, expression, extra, expected) in cases {
        let source = root.join(format!("{name}.mec"));
        fs::write(
            &source,
            format!(
                r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout
map := {{"a": 2u64, "b": 3u64}}
joined := {expression}
words := [map{{key}} | key <- joined]
first := words[1]
last := words[-1]
count := words_length
@output/line <- first<string>
@output/line <- last<string>
@output/line <- count<string>
{extra}
"#
            ),
        )
        .unwrap();
        let executable = root.join(name);
        success(
            &bounded(
                &mut thin_text_build(root, &config, &source, &executable),
                root,
                &format!("build-{name}"),
                300,
            ),
            "build thin ASCII projection",
        );
        let object = fs::read(project(&executable).join("program.o")).unwrap();
        let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
        assert_eq!(imports(b"mech_thin_map_ascii_lines"), name != "shared");
        assert_eq!(imports(b"mech_thin_join_text"), name == "shared");

        for (case, payload) in [
            ("valid", b"b\r\n\nab".as_slice()),
            ("bare-cr", b"b\rab".as_slice()),
            ("non-ascii", "ba\u{301}b".as_bytes()),
            ("missing", b"bz".as_slice()),
        ] {
            let path = root.join("stdin");
            fs::write(&path, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(path).unwrap()),
                root,
                &format!("run-{name}-{case}"),
                30,
            );
            if case == "valid" {
                success(&run, "run thin ASCII projection");
                assert_eq!(run.stdout, expected);
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with standalone execution"]
fn public_thin_host_filters_ranges_by_u64_set_membership() {
    use std::process::Command;

    let directory = case_directory("thin-set-membership-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("set-filter.mec");
    fs::write(
        &source,
        r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout
options<[u64?]> := text/lines(@input/text)
words := [word | word<u64> <- options]
keys<{u64}> := words
limit := "abc"_length
members := [word | word <- 0..=limit, word ∈ keys]_length
absent := [word | word <- 0..=limit, word ∉ keys]_length
high := [word | word <- 0..=limit, 18446744073709551615u64 ∈ keys]_length
@output/line <- members<string>
@output/line <- absent<string>
@output/line <- high<string>
"#,
    )
    .unwrap();
    let executable = root.join("set-filter");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin set membership filters",
    );
    for (case, input, expected) in [
        ("empty", "", "0\n4\n0\n"),
        ("small", "3\n0\n0\n63\n2\n", "3\n1\n0\n"),
        ("wide", "18446744073709551615\n2\n0\n64\n", "2\n2\n4\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        success(&run, "run thin set membership filters");
        assert_eq!(run.stdout, expected.as_bytes());
        assert!(run.stderr.is_empty());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin source and bytecode builds with standalone execution"]
fn public_thin_host_checks_indexed_grapheme_membership() {
    use std::process::Command;

    let directory = case_directory("thin-grapheme-membership-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("grapheme-filter.mec");
    fs::write(
        &source,
        r#"+> @input := cli/stdin
+> @output := cli/stdout
program := @input/text
used<{string}> := [part | part <- program]
probes := "AéAé👩‍🚀\r\n."
count := probes_length
present := [i | i <- 1..=count, probes[i] ∈ used]_length
absent := [i | i <- 1..=count, probes[i] ∉ used]_length
matches := [i | i <- 1..=count, (i == count) ∨ (probes[i] ∈ used)]
first := matches[1]
ascii := "abc."
ascii-count := ascii_length
n := program_length
ascii-matches := [i | i <- 1..=ascii-count, ascii[i] ∈ used]_length
@output/line <- present<string>
@output/line <- absent<string>
@output/line <- first<string>
@output/line <- ascii-matches<string>
@output/line <- n<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("grapheme-filter.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "encode thin grapheme filter",
    );
    let mut objects = Vec::new();
    for (variant, file) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("grapheme-filter-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, file, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build thin grapheme membership filter",
        );
        objects.push(fs::read(project(&executable).join("program.o")).unwrap());
        for (case, input, expected) in [
            ("empty", "", "0\n7\n7\n0\n0\n"),
            ("ascii", "Ab\n", "2\n5\n1\n1\n3\n"),
            ("decomposed", "é👩‍🚀\r\n", "3\n4\n4\n0\n3\n"),
            ("composed", "é\r\n", "2\n5\n2\n0\n2\n"),
            ("lone-cr", "\r", "0\n7\n7\n0\n1\n"),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, input).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            success(&run, "run indexed grapheme membership filter");
            assert_eq!(run.stdout, expected.as_bytes());
            assert!(run.stderr.is_empty());
        }
    }
    assert_eq!(objects[0], objects[1]);
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with joined ASCII and Unicode graphemes"]
fn public_thin_host_uses_joined_views_for_membership_and_length() {
    use std::process::Command;

    let directory = case_directory("thin-joined-membership-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("joined.mec");
    fs::write(
        &source,
        r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout
program := text/join(text/lines(@input/text), "")
used<{string}> := [color | color <- program]
ascii := "\na."
ascii-length := ascii_length
ordinals := [i | i <- 1..=ascii-length, (i == ascii-length) ∨ (ascii[i] ∈ used)]
unicode := "é.é"
unicode-length := unicode_length
matches := [i | i <- 1..=unicode-length, unicode[i] ∈ used]_length
first := ordinals[1]
size := program_length
@output/line <- first<string>
@output/line <- matches<string>
@output/line <- size<string>
"#,
    )
    .unwrap();
    let executable = root.join("joined-views");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin joined views",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
    assert!(imports(b"mech_thin_joined_grapheme_membership"));
    assert!(imports(b"mech_thin_joined_text_len"));
    assert!(!imports(b"mech_thin_join_text"));
    assert!(imports(b"mech_thin_stdout_word"));
    for (case, input, expected) in [
        ("empty", "", "3\n0\n0\n"),
        ("ascii", "a\r\nb\r\n", "2\n0\n2\n"),
        ("unicode", "e\r\n\u{301}\n", "3\n1\n1\n"),
        ("lone-cr", "\r", "3\n0\n1\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        success(&run, "run thin joined views");
        assert_eq!(run.stdout, expected.as_bytes());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with adjacent ASCII comparisons"]
fn public_thin_host_validates_mapped_adjacent_bytes() {
    use std::process::Command;

    let directory = case_directory("thin-mapped-adjacent-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("adjacent.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

offsets := {"b": 0, "g": 1, "r": 2, "y": 3, "~": 4}
route := "b" + join(lines(@input/text), "")
waypoints := [offsets{color} | color <- route]
n := waypoints_length
crossings := [i | i <- 1..=n, i > 1, waypoints[i] <= waypoints[i - 1]]_length
distance := 5 * crossings + waypoints[-1]
@output/line <- distance<string>
"#,
    )
    .unwrap();

    let executable = root.join("mapped-adjacent");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin mapped adjacent reduction",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
    assert!(imports(b"mech_standalone_byte_entry"));
    assert!(imports(b"mech_standalone_byte_retry"));
    assert!(!imports(b"mech_thin_stdin_bytes"));
    assert!(!imports(b"mech_standalone_entry"));
    assert!(!imports(b"mech_thin_map_ascii_lines"));

    let color = b"bgry~";
    let stdin = root.join("stdin");
    for length in [
        0, 7, 8, 9, 10, 14, 15, 16, 17, 63, 64, 65, 2045, 2046, 2047, 3967, 3968, 3969, 4032, 4097,
    ] {
        let input: Vec<_> = color.iter().copied().cycle().take(length).collect();
        let mut previous = 0;
        let mut wraps = 0;
        for byte in &input {
            let next = color.iter().position(|key| key == byte).unwrap();
            wraps += usize::from(next <= previous);
            previous = next;
        }
        fs::write(&stdin, [&input[..], b"\r\n"].concat()).unwrap();
        let result = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            &format!("length-{length}"),
            30,
        );
        success(&result, "run thin mapped adjacent reduction");
        assert_eq!(result.stdout, format!("{}\n", 5 * wraps + previous).as_bytes());
    }

    for (name, payload, expected) in [
        ("interior-lines", b"bg\r\nr\ny~".to_vec(), Some("9\n")),
        ("empty-lines", b"\n\r\n\n".to_vec(), Some("0\n")),
        ("across-lines", b"bg\r\n\ng\n".to_vec(), Some("11\n")),
        ("lone-cr", b"bg\r".to_vec(), None),
        ("inner-cr", b"b\rgr\n".to_vec(), None),
        ("valid-utf8-missing-key", "bgé".as_bytes().to_vec(), None),
        ("missing-key-before-invalid-utf8", b"ba\r\n\xff".to_vec(), None),
        ("short-hole", b"babbbbbbbb".to_vec(), None),
        ("short-invalid-utf8", b"bbgbbgrb\xffbr".to_vec(), None),
        ("hole", vec![b'b'; 65].into_iter().chain([b'a']).collect(), None),
        ("outside", vec![b'b'; 65].into_iter().chain([b'A']).collect(), None),
        ("invalid-utf8", vec![b'b'; 65].into_iter().chain([0xff]).collect(), None),
    ] {
        fs::write(&stdin, payload).unwrap();
        let result = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(want) = expected {
            success(&result, "run thin joined adjacent reduction");
            assert_eq!(result.stdout, want.as_bytes());
        } else {
            assert!(!result.status.success());
            assert!(result.stdout.is_empty());
            let message = String::from_utf8_lossy(&result.stderr);
            let expected = if name.ends_with("invalid-utf8") {
                "UTF-8"
            } else {
                "key"
            };
            assert!(message.contains(expected));
        }
    }
    complete(root);
}

#[test]
#[ignore = "public CLI with checked words in and after a filtered range"]
fn public_thin_host_respects_linear_word_bounds() {
    use std::process::Command;
    let directory = case_directory("thin-range-bounds-");
    let root = directory.path();
    let config = thin_text_config(root);
    let shared = r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

levels := {"X": 4, "Y": 7, "Z": 1}
signal := "X" + join(lines(@input/text), "")
samples := [levels{k} | k <- signal]
n := samples_length
rises := [i | i <- 1..=n, i > 1, samples[i] > samples[i - 1]]_length
last := samples[-1]
"#;
    for (name, predicate, result, expected) in [
        (
            "safe",
            "3u64 * i + 11 > rises * 9 + last",
            "matches_length",
            "4\n1\n",
        ),
        ("empty", "i > n", "matches[1]", "thin native entry failed\n"),
        (
            "late",
            "i * 18446744073709551615u64 > rises",
            "matches[1]",
            "arithmetic overflow\n",
        ),
        (
            "underflow",
            "i > rises",
            "2u64 - matches[1]",
            "arithmetic overflow\n",
        ),
    ] {
        let source = root.join(format!("{name}.mec"));
        let text = format!(
            "{shared}matches := [i | i <- 1..=n, {predicate}]\nvalue := {result}\n\
             @output/line <- value<string>\n@output/line <- last<string>\n"
        );
        fs::write(&source, text).unwrap();
        let output = root.join(name);
        success(
            &bounded(
                &mut thin_text_build(root, &config, &source, &output),
                root,
                name,
                300,
            ),
            "build checked ranges",
        );
        let stdin = root.join("stdin");
        fs::write(&stdin, b"XYXYZ\n").unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(stdin).unwrap()),
            root,
            &format!("run-{name}"),
            30,
        );
        if name == "safe" {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
            assert!(run.stderr.is_empty());
        } else {
            assert_eq!(run.status.code(), Some(1));
            assert!(run.stdout.is_empty());
            assert_eq!(run.stderr, expected.as_bytes());
        }
    }
    complete(root);
}

#[test]
#[ignore = "multiple outputs from checked reductions over mapped lines"]
fn public_thin_host_streams_joined_adjacent_results() {
    use std::process::Command;

    let directory = case_directory("thin-joined-comparisons-");
    let root = directory.path();
    let config = thin_text_config(root);
    for (name, levels) in [("window", [4u8, 7, 1]), ("wide", [235u8, 123, 255])] {
        let [x, y, z] = levels;
        let source = root.join(format!("{name}.mec"));
        fs::write(
            &source,
            format!(
                r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

levels := {{"X": {x}, "Y": {y}, "Z": {z}}}
signal := "X" + join(lines(@input/text), "")
samples := [levels{{k}} | k <- signal]
n := samples_length
rises := [i | i <- 1..=n, i > 1, samples[i] > samples[i - 1]]_length
last := samples[-1]
@output/line <- rises<string>
@output/line <- last<string>
"#
            ),
        )
        .unwrap();
        let output = root.join(name);
        success(
            &bounded(&mut thin_text_build(root, &config, &source, &output), root, name, 300),
            "build joined comparisons",
        );
        let object = fs::read(project(&output).join("program.o")).unwrap();
        let imports = |s: &[u8]| object.windows(s.len()).any(|w| w == s);
        assert!(imports(b"mech_thin_missing_map_key"));
        assert!(!imports(b"mech_thin_map_ascii_lines"));
        for (case, input, error) in [
            ("empty", b"\r\n\n".to_vec(), None),
            ("interior", b"X\r\n\nY\nZY\nX".to_vec(), None),
            ("large", b"ZY\r\nX\n".repeat(4097), None),
            ("carriage", b"X\nY\r".to_vec(), Some("key")),
            ("unknown", "Y\n猫".as_bytes().to_vec(), Some("key")),
            ("bad-encoding", b"?\nZ\xff".to_vec(), Some("UTF-8")),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, &input).unwrap();
            let run = bounded(
                Command::new(&output)
                    .current_dir(root)
                    .env_clear()
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("{name}-{case}"),
                30,
            );
            if let Some(reason) = error {
                assert!(!run.status.success() && run.stdout.is_empty());
                assert!(String::from_utf8_lossy(&run.stderr).contains(reason));
            } else {
                success(&run, case);
                let mut last = x;
                let mut rises = 0;
                for key in std::str::from_utf8(&input).unwrap().lines().flat_map(str::bytes) {
                    let current = levels[usize::from(key - b'X')];
                    rises += u64::from(current > last);
                    last = current;
                }
                assert_eq!(run.stdout, format!("{rises}\n{last}\n").as_bytes());
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with packed and general joined text"]
fn public_thin_host_uses_joined_text_metrics_across_vector_boundaries() {
    use std::process::Command;

    let directory = case_directory("thin-joined-metrics-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("metrics.mec");
    fs::write(
        &source,
        r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout
order := "abx"
cycle := order_length
program := text/join(text/lines(@input/text), "")
used<{string}> := [color | color <- program]
present := [i | i <- 1..=cycle, (i == cycle) ∨ (order[i] ∈ used)]
first := present[1]
size := program_length
@output/line <- first<string>
@output/line <- size<string>
"#,
    )
    .unwrap();

    let executable = root.join("joined-metrics");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin joined text metrics",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
    assert!(imports(b"mech_thin_joined_text_metrics"));
    assert!(imports(b"mech_thin_stdin_bytes"));
    assert!(!imports(b"mech_standalone_byte_entry"));

    let cases = [7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 79, 80, 81, 127, 128, 129]
        .map(|length| (vec![b'b'; length], Some((2, length))))
        .into_iter()
        .chain([
            (format!("{}\r\n", "b".repeat(79)).into_bytes(), Some((2, 79))),
            (format!("{}\r\na", "b".repeat(63)).into_bytes(), Some((1, 64))),
            (b"bbbbbbb\ta".to_vec(), Some((1, 9))),
            (format!("{}\ra", "b".repeat(64)).into_bytes(), Some((1, 66))),
            (b"bbbbbbb\x80a".to_vec(), None),
            (
                format!("{}a\n\u{301}", "b".repeat(80)).into_bytes(),
                Some((2, 81)),
            ),
            ([vec![b'b'; 80], vec![0xff]].concat(), None),
        ]);
    let stdin = root.join("stdin");
    for (index, (input, expected)) in cases.enumerate() {
        fs::write(&stdin, input).unwrap();
        let result = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            &format!("run-{index}"),
            30,
        );
        if let Some((first, size)) = expected {
            success(&result, "run thin joined text metrics");
            assert_eq!(result.stdout, format!("{first}\n{size}\n").as_bytes());
        } else {
            assert!(!result.status.success());
            assert!(result.stdout.is_empty());
            assert!(String::from_utf8_lossy(&result.stderr).contains("UTF-8"));
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI build and execution with borrowed bytes"]
fn public_thin_host_byte_entry_returns_a_checked_word() {
    use std::process::Command;

    let directory = case_directory("thin-byte-entry-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("word.mec");
    fs::write(
        &source,
        r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout
order := "abx"
cycle := order_length
program := text/join(text/lines(@input/text), "")
used<{string}> := [color | color <- program]
present := [i | i <- 1..=cycle, (i == cycle) ∨ (order[i] ∈ used)]
first := present[1]
size := program_length
answer := 18446744073709551611u64 + size + first
@output/line <- answer<string>
"#,
    )
    .unwrap();

    let executable = root.join("word");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin borrowed byte input",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
    assert!(imports(b"mech_standalone_byte_entry"));
    #[cfg(target_arch = "aarch64")]
    assert!(imports(b"mech_thin_ranked_input_metrics"));
    #[cfg(not(target_arch = "aarch64"))]
    assert!(imports(b"mech_thin_joined_input_metrics"));
    assert!(!imports(b"mech_standalone_entry"));

    let stdin = root.join("stdin");
    for (case, bytes, answer, error) in [
        ("empty", b"".as_slice(), Some(u64::MAX - 1), ""),
        ("single-line", b"bb\n", Some(u64::MAX), ""),
        ("multiline", b"b\r\nb\n", Some(u64::MAX), ""),
        ("joined-grapheme", "a\n\u{301}".as_bytes(), Some(u64::MAX), ""),
        ("joined-flag", "🇺\r\n🇸".as_bytes(), Some(u64::MAX), ""),
        ("joined-emoji", "👩\n\u{200d}\r\n🚀".as_bytes(), Some(u64::MAX), ""),
        ("split-utf8", b"\xf0\n\x9f\x91\xa9", None, "UTF-8"),
        ("overflow", b"bbbb", None, "arithmetic overflow"),
        ("invalid-utf8", b"b\xff", None, "UTF-8"),
    ] {
        fs::write(&stdin, bytes).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        if let Some(answer) = answer {
            success(&run, "run thin borrowed byte input");
            assert_eq!(run.stdout, format!("{answer}\n").as_bytes());
        } else {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
            assert!(String::from_utf8_lossy(&run.stderr).contains(error));
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with ordered byte probes"]
fn public_thin_host_ranks_ascii_probes_and_counts_joined_lines() {
    use std::process::Command;

    let directory = case_directory("thin-ranked-byte-entry-");
    let root = directory.path();
    let config = thin_text_config(root);
    for (name, order, ranked) in [("compact", "bcdbx", true), ("wide", "!~x", false)] {
        let source = root.join(format!("{name}.mec"));
        fs::write(
            &source,
            format!(
                r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout
order := "{order}"
cycle := order_length
program := text/join(text/lines(@input/text), "")
used<{{string}}> := [color | color <- program]
present := [i | i <- 1..=cycle, (i == cycle) ∨ (order[i] ∈ used)]
first := present[1]
size := program_length
answer := 16 * size + first
@output/line <- answer<string>
"#
            ),
        )
        .unwrap();

        let exe = root.join(name);
        success(
            &bounded(
                &mut thin_text_build(root, &config, &source, &exe),
                root,
                &format!("build-{name}"),
                300,
            ),
            "build ordered byte probes",
        );
        let object = fs::read(project(&exe).join("program.o")).unwrap();
        let has_ranked = b"mech_thin_ranked_input_metrics";
        assert_eq!(
            object.windows(has_ranked.len()).any(|bytes| bytes == has_ranked),
            ranked && cfg!(target_arch = "aarch64")
        );

        let preferred = order.as_bytes()[0] as char;
        let next = order.as_bytes()[1] as char;
        let mut cases = vec![
            String::new(),
            format!("qqqqqqq{next}"),
            format!("{}{}", "q".repeat(15), preferred),
            format!("{}{}", "q".repeat(31), next),
            "q".repeat(97),
            format!("{}\t{preferred}", "q".repeat(128)),
            format!("{}\r\n{next}\r", "q".repeat(15)).repeat(10),
            format!("{}{}{}", "q".repeat(63), next, "q".repeat(81)),
            format!("{}\r\n{preferred}", "q".repeat(8191)),
        ];
        if ranked {
            for (offset, control) in [
                (1, '\t'),
                (15, '\0'),
                (16, '\t'),
                (63, '\r'),
                (255, '\n'),
                (256, '\n'),
                (511, '\t'),
                (512, '\r'),
                (767, '\n'),
                (1023, '\t'),
                (1085, '\0'),
            ] {
                let left = "q".repeat(offset - 1);
                let right = "q".repeat(1085 - offset);
                cases.push(format!("{preferred}{left}{control}{right}\r\n"));
            }
        }
        let stdin = root.join("stdin");
        for (index, input) in cases.iter().enumerate() {
            let joined: String = input.lines().collect();
            let expected = (16 * joined.len())
                + order[..order.len() - 1]
                    .bytes()
                    .position(|probe| joined.as_bytes().contains(&probe))
                    .unwrap_or(order.len() - 1)
                + 1;
            fs::write(&stdin, input.as_bytes()).unwrap();
            let run = bounded(
                Command::new(&exe)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("{name}-{index}"),
                30,
            );
            success(&run, "run ordered byte probes");
            assert_eq!(run.stdout, format!("{expected}\n").as_bytes());
        }
        if ranked {
            // An LF after a proved prefix cannot hide invalid UTF-8 deeper in
            // the same suffix.
            let mut invalid = vec![b'q'; 1086];
            invalid[0] = preferred as u8;
            invalid[513] = b'\n';
            invalid[1024] = 0xff;
            fs::write(&stdin, &invalid).unwrap();
            let run = bounded(
                Command::new(&exe)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                "ranked-invalid-utf8-after-line-feed",
                30,
            );
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
            assert!(String::from_utf8_lossy(&run.stderr).contains("UTF-8"));
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with a guarded joined period"]
fn public_thin_host_preserves_strided_period_and_nonempty_assertion() {
    use std::process::Command;

    let directory = case_directory("thin-strided-period-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("periods.mec");
    fs::write(
        &source,
        r#"+> text/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

least(words<[u64]>, span<u64>, column<u64>) => size<u64> :=
  seen := [word | i <- column..span..=words_length, word := words[i], word != 0]
  conflict := [1 | word <- seen, word != seen[1]]_length > 0
  size := (conflict, column == span)?
    | (true, *) => least(words, span + 1, 1)
    | (false, true) => span
    | (false, false) => least(words, span, column + 1).

whole(words<[u64]>) => size<u64> :=
  non-empty! := words_length > 0
  size := least(words, 1, 1).

palette := {"?": 0, "r": 1, "b": 2}
rows := lines(@input/text)
costs := [least([palette{color} | color <- row], 1, 1) | row <- rows, row_length > 0]
sum-cost := sum(costs)
packed := [palette{color} | color <- join(rows, "")]
whole-cost := whole(packed)
@output/line <- sum-cost<string>
@output/line <- whole-cost<string>
"#,
    )
    .unwrap();

    let executable = root.join("strided-period");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build strided period reduction",
    );
    let stdin = root.join("stdin");
    let packed_prefix = b"r?b\n?rr\n".repeat(12);
    let crlf_boundary = [
        b"r?b\r\n?rr\r\n".repeat(5),
        b"rrr\r\n".repeat(2),
        b"r?b\r\n".to_vec(),
        b"rbb\n".repeat(6),
        b"\n?b\r\n".to_vec(),
    ]
    .concat();
    assert_eq!(&crlf_boundary[63..65], b"\r\n");
    for (case, input, expected) in [
        ("normal", b"r?b\n?rr\n".to_vec(), Some("4\n4\n")),
        ("crlf", b"r?b\r\n\r\n?rr".to_vec(), Some("4\n4\n")),
        (
            "packed-rows-before-wide-and-crlf",
            b"rrrrrrrb\nr?b???rr\n?rr\nr?b????b?\n\r\n?bb".to_vec(),
            Some("16\n31\n"),
        ),
        (
            "packed-prefix-before-crlf-suffix",
            [packed_prefix.as_slice(), b"rrb\r\n\r\n?b"].concat(),
            Some("52\n43\n"),
        ),
        (
            "unknown-color-after-packed-rows",
            [packed_prefix.as_slice(), b"r?b\nrb??x???\n?rr\n"].concat(),
            None,
        ),
        (
            "crlf-crossing-block-with-lf-rows",
            crlf_boundary.clone(),
            Some("44\n57\n"),
        ),
        (
            "bare-cr-after-complete-crlf-rows",
            [crlf_boundary.as_slice(), b"r?b\rr\n"].concat(),
            None,
        ),
        ("wide-row", vec![b'?'; 65], Some("1\n1\n")),
        ("wide-join", vec![b'?'; 32769], Some("1\n1\n")),
        ("unknown-color", b"r\nbx\n".to_vec(), None),
        ("empty", b"\n\r\n".to_vec(), None),
    ] {
        fs::write(&stdin, input).unwrap();
        let result = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        if let Some(expected) = expected {
            success(&result, "run strided period reduction");
            assert_eq!(result.stdout, expected.as_bytes());
        } else {
            assert!(!result.status.success());
            assert!(result.stdout.is_empty());
            if case == "empty" {
                assert!(String::from_utf8_lossy(&result.stderr).contains("integrity assertion"));
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build and native descriptor checks"]
fn public_thin_host_writes_text_and_words_after_validating_all_input() {
    use std::process::Command;

    let directory = case_directory("thin-process-io-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("stdio.mec");
    fs::write(
        &source,
        r#"+> @input := cli/stdin
+> @output := cli/stdout
text := @input/text
zero := 0u64
largest := 18446744073709551615u64
@output/line <- text
@output/line <- zero<string>
@output/line <- largest<string>
"#,
    )
    .unwrap();
    let executable = root.join("stdio");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin native descriptor program",
    );

    let input = root.join("stdin");
    for (case, payload) in [
        ("empty", b"".to_vec()),
        ("ascii", b"abc\0def".to_vec()),
        ("utf8", "δ🧑‍🚀\r\n".repeat(1_200).into_bytes()),
        ("invalid-utf8", vec![b'a', 0xff]),
        ("invalid-utf8-after-growth", {
            let mut bytes = vec![b'a'; 65_536];
            bytes.push(0xff);
            bytes
        }),
    ] {
        fs::write(&input, &payload).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            case,
            30,
        );
        if case.starts_with("invalid-utf8") {
            assert_eq!(run.status.code(), Some(1));
            assert!(run.stdout.is_empty());
            assert!(
                run.stderr
                    .windows(5)
                    .any(|part| part.eq_ignore_ascii_case(b"utf-8")),
                "{}",
                String::from_utf8_lossy(&run.stderr)
            );
        } else {
            success(&run, "publish thin stdout lines");
            let mut expected = payload;
            expected.extend_from_slice(b"\n0\n18446744073709551615\n");
            assert_eq!(run.stdout, expected);
            assert!(run.stderr.is_empty());
        }
    }

    // The one-shot entry must own its diagnostic after returning an error.
    let failed = bounded(
        Command::new(&executable)
            .env_clear()
            .current_dir(root)
            .stdin(fs::File::create(&input).unwrap()),
        root,
        "write-only-stdin",
        30,
    );
    assert_eq!(failed.status.code(), Some(1));
    assert!(failed.stdout.is_empty());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("Bad file descriptor"));
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin source and bytecode builds with standalone execution"]
fn public_thin_host_counts_equal_offset_grid_corners() {
    use std::process::Command;

    let directory = case_directory("thin-grid-corners-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("grid.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout
rows := lines(@input/text)
count := [
  col
  | n := rows_length,
    limit := n + 1,
    distance <- 1..=limit,
    distance < n,
    first <- 1..=(n - distance),
    a := rows[first],
    b := rows[first + distance],
    w := a_length,
    v := b_length,
    last := w + 1,
    col <- 1..=last,
    right := col + distance,
    right <= w,
    right <= v,
    a[col] == "x",
    a[right] == "x",
    b[col] == "x",
    b[right] == "x"
]_length
height := rows_length
edges := [
  left | row <- 1..=(height + 1), row <= height,
         top := rows[row], width := top_length, left <- 1..=(width + 1), left < width,
         right <- (left + 1)..=width, down := row + (right - left), down <= height,
         bottom := rows[down], right <= bottom_length,
         top[left] == "x", top[right] == "x", bottom[left] == "x", bottom[right] == "x"
]_length
@output/line <- count<string>
@output/line <- edges<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("grid.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "encode grid corner counts",
    );
    let mut objects = Vec::new();
    let dense = |width| {
        let grid = format!("{}\n", "x".repeat(width)).repeat(width);
        let count = (1..width).map(|edge| edge * edge).sum::<usize>();
        (grid, format!("{count}\n"))
    };
    let (wide, wide_count) = dense(70);
    let (reused, reused_count) = dense(259);
    for (variant, file) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("grid-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, file, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build thin grid corner counts",
        );
        objects.push(fs::read(project(&executable).join("program.o")).unwrap());
        for (case, input, answer) in [
            ("empty", "", "0\n"),
            ("ragged", "xxx\r\nxx\r\n\r\nx", "1\n"),
            ("unicode", "éxx\n👩‍🚀xx", "1\n"),
            ("combining-marker", "x́x\nxx", "0\n"),
            ("wide", wide.as_str(), wide_count.as_str()),
            ("shift-reuse", reused.as_str(), reused_count.as_str()),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, input).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            success(&run, "run thin grid corner counts");
            assert_eq!(run.stdout, answer.repeat(2).as_bytes());
            assert!(run.stderr.is_empty());
        }
    }
    assert_eq!(objects[0], objects[1]);
    complete(root);
}

#[test]
#[ignore = "explicit public CLI build and managed grid qualification; no timings"]
fn public_managed_host_evaluates_axis_aligned_grids_with_unlimited_work() {
    let directory = case_directory("managed-aligned-grid-");
    let root = directory.path();
    let source = root.join("aligned.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout
tree-at(row<string>, x<u64>) => found<bool> :=
  found := row[x] == "x".
rows := lines(@input/text)
height := rows_length
squares := [
  x | y <- 1..=(height + 1), y <= height,
      top := rows[y], width := top_length, x <- 1..=(width + 1), x < width,
      right-x <- (x + 1)..=width, bottom-y := y + (right-x - x), bottom-y <= height,
      bottom := rows[bottom-y], right-x <= bottom_length,
      tree-at(top, x), tree-at(top, right-x), tree-at(bottom, x), tree-at(bottom, right-x)
]_length
@output/line <- squares<string>
"#,
    )
    .unwrap();
    let executable = root.join("aligned");
    success(
        &bounded(&mut cli(root, &source, &executable, true), root, "build", 1800),
        "build managed axis-aligned grid",
    );

    let mut finite = launch();
    finite["grants"][1]["paths"] = json!(["line"]);
    let mut unlimited = finite.clone();
    for key in ["memory_bytes", "work", "transport_bytes", "native_stack_bytes"] {
        unlimited[key] = json!(u64::MAX);
    }
    for value in unlimited["library"].as_object_mut().unwrap().values_mut() {
        *value = json!(u64::MAX);
    }
    let unlimited_path = root.join("unlimited.json");
    fs::write(&unlimited_path, serde_json::to_vec(&unlimited).unwrap()).unwrap();
    let input = root.join("input");
    let wide = ".".repeat(63) + "xx";
    let wide = format!("{wide}\r\n{wide}");
    for (label, grid, answer) in [
        ("square", "xx\nxx", "1\n"),
        ("rotated-only", ".x\nx.x\n.x", "0\n"),
        ("unicode", "éxx\r\n👩‍🚀xx", "1\n"),
        ("carry", wide.as_str(), "1\n"),
    ] {
        fs::write(&input, grid).unwrap();
        let report = root.join(format!("packed-{label}.json"));
        let run = bounded(
            &mut invoke(&executable, &unlimited_path, &report, &input),
            root,
            label,
            30,
        );
        success(&run, "run managed grid");
        assert_eq!(run.stdout, answer.as_bytes());
        assert!(run.stderr.is_empty());
        let receipt: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
        assert_eq!(receipt["native_aot"], true);
        assert_eq!(receipt["resident_body_evaluation"], false);
    }

    fs::write(&input, "xx\nxx").unwrap();
    let finite_path = root.join("finite.json");
    fs::write(&finite_path, serde_json::to_vec(&finite).unwrap()).unwrap();
    let report = root.join("finite-report.json");
    let run = bounded(&mut invoke(&executable, &finite_path, &report, &input), root, "finite", 30);
    success(&run, "run the finite managed program");
    assert_eq!(run.stdout, b"1\n");
    let receipt: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();

    assert_eq!(receipt["native_aot"], true);
    assert_eq!(receipt["resident_body_evaluation"], false);

    unlimited["grants"].as_array_mut().unwrap().pop().unwrap();
    let denied_path = root.join("denied.json");
    fs::write(&denied_path, serde_json::to_vec(&unlimited).unwrap()).unwrap();
    let report = root.join("denied-report.json");
    let run = bounded(&mut invoke(&executable, &denied_path, &report, &input), root, "denied", 30);
    assert!(!run.status.success());
    assert!(run.stdout.is_empty());
    assert!(!report.exists());
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin source and bytecode builds with standalone execution"]
fn public_thin_host_counts_rotated_grid_corners() {
    use std::process::Command;

    let directory = case_directory("thin-rotated-corners-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("rotated.mec");
    fs::write(
        &source,
        include_str!("../hosts/gpu/tests/fixtures/native/rotated-grid.mec"),
    )
    .unwrap();
    let bytecode = root.join("rotated.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "encode rotated grid count",
    );
    let dense = format!("{}\n", "x".repeat(67)).repeat(70);
    let dense_count = format!(
        "{}\n",
        (1..67)
            .map(|span| span * (70 - span) * (67 - span))
            .sum::<usize>()
    );
    let tall = "xxx\n".repeat(4107);
    let mut objects = Vec::new();
    for (variant, file) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("rotated-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, file, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build thin rotated grid count",
        );
        objects.push(fs::read(project(&executable).join("program.o")).unwrap());
        for (case, input, answer) in [
            ("empty", "", "0\n"),
            ("axis", "xx\r\nxx", "1\n"),
            ("rectangular-lf", "xx\nxx\nxx", "2\n"),
            ("variable-lines", "xx\r\nx\nxx", "0\n"),
            ("ragged", ".x\nx.x\n.x", "1\n"),
            ("graphemes", "éx\nx🧑‍🚀x\n.x", "1\n"),
            ("wide", dense.as_str(), dense_count.as_str()),
            ("tall", tall.as_str(), "16422\n"),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, input).unwrap();
            let output = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            success(&output, "run thin rotated grid count");
            assert_eq!(output.stdout, answer.as_bytes());
            assert!(output.stderr.is_empty());
        }
    }
    assert_eq!(objects[0], objects[1]);
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin CFG build and standalone execution"]
fn public_thin_host_lowers_nested_collections_and_tail_carriers() {
    use std::process::Command;

    let directory = case_directory("thin-control-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("thin-control.mec");
    fs::write(
        &source,
        r#"+> text/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

accumulate(words<[u64]>, i<u64>, partial<u64>, base<u64>) => total<u64> :=
  total := (i > words_length)?
    | true => partial
    | false => accumulate(words, i + 1, base * partial + words[i], base).

line-cost(row<string>, palette<{string:u64}>) => total<u64> :=
  words := [palette{color} | color <- row]
  positive := [1 | word <- words, word > 0]
  total := accumulate(words, 1, positive_length, 1).

palette<{string:u64}> := {"a": 1, "b": 2}
rows := lines(@input/text)
costs := [line-cost(row, palette) | row <- rows, row_length > 0]
first := sum(costs)
joined := join(rows, "")
words := [palette{color} | color <- joined]
order := words_sort-indices(:desc)
ranked := words[order]
second := accumulate(ranked, 1, 0, 10)
@output/line <- first<string>
@output/line <- second<string>
"#,
    )
    .unwrap();

    let executable = root.join("thin-control");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin nested control",
    );
    for (index, (payload, outcome)) in [
        ("b\r\naab\n", Some("10\n2211\n")),
        ("\n", Some("0\n0\n")),
        ("b\naé\n", None),
    ]
    .into_iter()
    .enumerate()
    {
        let input = root.join(format!("input-{index}"));
        fs::write(&input, payload).unwrap();
        let mut command = Command::new(&executable);
        command
            .env_clear()
            .current_dir(root)
            .stdin(fs::File::open(&input).unwrap());
        let run = bounded(&mut command, root, &format!("run-{index}"), 30);
        if let Some(outcome) = outcome {
            success(&run, "run thin nested control");
            assert_eq!(run.stdout, outcome.as_bytes());
        } else {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build and standalone map construction"]
fn public_thin_host_constructs_maps_from_comprehensions_and_pair_casts() {
    use std::process::Command;

    let directory = case_directory("thin-map-construction-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("map-construction.mec");
    fs::write(&source, r#"+> text/*
+> map/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
indices := 1..=(rows_length + 1)
pairs := [(rows[i], i) | i <- indices, i <= rows_length]
converted<{string:u64}> := pairs
mapping := {name: i |
  i <- indices
  i <= rows_length
  name := rows[i]
}
from-cast := contains-key(converted, "X")? | true => converted{"X"} | false => 0.
from-map := contains-key(mapping, "X")? | true => mapping{"X"} | false => 0.
@output/line <- join(keys(converted), "|")
@output/line <- join(keys(mapping), "|")
@output/line <- from-cast<string> + "," + from-map<string>
"#).unwrap();

    let executable = root.join("map-construction");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin map comprehensions and pair casts",
    );
    for (case, payload, expected) in [
        ("keys", "Z\nA\nX\né\n", Some("A|X|Z|é\nA|X|Z|é\n3,3\n")),
        ("empty", "", Some("\n\n0,0\n")),
        ("duplicate", "A\nA\n", None),
    ] {
        let input = root.join(case);
        fs::write(&input, payload).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            case,
            30,
        );
        if let Some(expected) = expected {
            success(&run, "run thin map comprehensions and pair casts");
            assert_eq!(run.stdout, expected.as_bytes());
            assert!(run.stderr.is_empty());
        } else {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with text conversions and histogram keys"]
fn public_thin_host_parses_signed_and_float_text_and_lowers_histogram_keys() {
    use std::process::Command;

    let directory = case_directory("thin-text-histogram-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("histogram.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/format
+> map/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
signed<i64?> := rows[1]
fraction<f64?> := rows[2]
signed-text := signed? | n<i64> => n<string> | _ => "missing".
fraction-text := fraction? | n<f64> => format(n, 0) | _ => "missing".
contents := [rows[i] | i <- 3..=rows_length]
counts := histogram([["seed" ""] contents])
names := keys(counts)
repeated := keys(histogram([name | name <- names, counts{name} > 1]))
last := names[-1]
count := counts{"long-string"}
@output/line <- signed-text
@output/line <- fraction-text
@output/line <- join(names, "|")
@output/line <- last
@output/line <- count<string>
@output/line <- join(repeated, "|")
"#,
    )
    .unwrap();

    let executable = root.join("histogram");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin text conversions and histogram keys",
    );
    for (case, numbers, expected) in [
        ("valid", "+9223372036854775807\n-2.5e2\n", "9223372036854775807\n-250\n"),
        ("out-of-range", "+9223372036854775808\n1e309\n", "missing\nmissing\n"),
    ] {
        let input = root.join(case);
        fs::write(&input, format!("{numbers}long-string\né\na\nlong-string\n")).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            case,
            30,
        );
        success(&run, "run thin text conversions and histogram keys");
        assert_eq!(
            run.stdout,
            format!("{expected}|a|long-string|seed|é\né\n2\nlong-string\n").as_bytes()
        );
        assert!(run.stderr.is_empty());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for matrix blocks and column lists"]
fn public_thin_host_collects_matrix_blocks_and_selects_multiple_columns() {
    use std::process::Command;

    let directory = case_directory("thin-matrix-block-columns-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("matrix-blocks.mec");
    fs::write(&source, r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

fields<[f64?]> := lines(@input/text)
numbers := [n | n<f64> <- fields]
a := [[scale | n <- numbers]' | scale <- [1.0 -2.0]] * numbers'
picked := a[:,[-1 1 -1]]
product := picked' ** picked
@output/line <- format(product[1,1], 0) + "," + format(product[1,2], 0) + "," + format(product[1,3], 0) + "," + format(product[2,2], 0)
"#).unwrap();
    let bytecode = root.join("matrix-blocks.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode matrix block and column list source",
    );

    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("matrix-blocks-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build thin matrix blocks with a relative column list",
        );
        for (case, payload, output) in [
            ("values", "1\n2\n", "20,-10,20,5\n"),
            ("single", "-3\n", "36,-18,36,9\n"),
            ("empty", "", "0,0,0,0\n"),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            success(&run, "run matrix blocks and column list");
            assert_eq!(run.stdout, output.as_bytes());
            assert!(run.stderr.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for integer matrix blocks"]
fn public_thin_host_collects_integer_matrix_blocks_with_runtime_shape() {
    use std::process::Command;

    let directory = case_directory("thin-integer-matrix-blocks-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("matrix-blocks.mec");
    fs::write(&source, r#"+> text/lines
+> @input := cli/stdin
+> @output := cli/stdout

words<{string:u64}> := {"a":9007199254740993u64, "b":17u64, "c":23u64, "d":31u64}
matrix := [[words{glyph} | glyph <- row]' | row <- lines(@input/text)]
flipped := matrix'
@output/line <- (matrix[2,1])<string> + "," + (flipped[2,1])<string>
"#).unwrap();
    let bytecode = root.join("matrix-blocks.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode integer matrix blocks",
    );
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("matrix-blocks-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build thin integer matrix blocks",
        );
        for (case, payload, expected) in [
            ("rectangle", "ab\ncd\nba\n", Some("17,23\n")),
            ("wide integers", "ba\ncd\n", Some("9007199254740993,23\n")),
            ("ragged", "ab\nc\n", None),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(expected) = expected {
                success(&run, "run thin integer matrix blocks");
                assert_eq!(run.stdout, expected.as_bytes());
                assert!(run.stderr.is_empty());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
            }
        }
    }
    complete(root);
}


#[test]
#[ignore = "explicit public CLI thin build for broadcast matrix equality"]
fn public_thin_host_broadcasts_integer_equality_and_converts_booleans() {
    use std::process::Command;

    let directory = case_directory("thin-matrix-equality-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("matrix-equality.mec");
    fs::write(&source, r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

fields<[u64?]> := lines(@input/text)
values := [value | value<u64> <- fields]
targets := [9007199254740992u64 9007199254740993u64]
unit<[f64]> := values' == targets
counts := unit' ** unit
is-pair<f64> := values_length == 2
@output/line <- format(counts[1,1], 0) + "," + format(counts[1,2], 0) + "," + format(counts[2,2], 0)
@output/line <- format(is-pair, 0)
"#).unwrap();
    let bytecode = root.join("matrix-equality.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode matrix equality source",
    );

    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("matrix-equality-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build broadcast matrix equality and conversion",
        );
        for (case, payload, output) in [
            ("neighbours", "9007199254740992\n9007199254740993\n", "1,0,1\n1\n"),
            ("duplicates", "9007199254740993\n9007199254740993\n0\n", "0,0,2\n0\n"),
            ("empty", "", "0,0,0\n0\n"),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            success(&run, "run broadcast matrix equality and conversion");
            assert_eq!(run.stdout, output.as_bytes());
            assert!(run.stderr.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for tuple-row table annotations"]
fn public_thin_host_annotates_tuple_rows_as_table_columns() {
    use std::process::Command;

    let directory = case_directory("thin-annotated-table-");
    let root = directory.path();
    let config = thin_text_config(root);
    let form = r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

rows := [(word, 2.0) | word <- lines(@input/text)]
rules<|name<string> coefficient<f64>|> := rows
@output/line <- join(rules.name', "|")
@output/line <- format(rules.coefficient · rules.coefficient, 0)
"#;
    let source = root.join("tuple-table.mec");
    fs::write(&source, form).unwrap();
    let fixed = root.join("fixed-table.mec");
    fs::write(&fixed, form.replace("coefficient<f64>|>", "coefficient<f64>|:2>")).unwrap();
    let bytecode = root.join("tuple-table.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode tuple-row table annotation",
    );

    for (variant, input) in [&source, &bytecode, &fixed].into_iter().enumerate() {
        let executable = root.join(format!("tuple-table-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build annotated tuple rows",
        );
        for (case, payload, output, rows) in [
            ("words", "north\né\n", "north|é\n8\n", 2),
            ("single", "south\n", "south\n4\n", 1),
            ("empty", "", "\n0\n", 0),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if input == &fixed && rows != 2 {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
            } else {
                success(&run, "run annotated tuple rows");
                assert_eq!(run.stdout, output.as_bytes());
                assert!(run.stderr.is_empty());
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for named mixed table columns"]
fn public_thin_host_projects_mixed_table_columns_and_checks_lengths() {
    use std::process::Command;

    let directory = case_directory("thin-table-columns-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("table-columns.mec");
    fs::write(&source, r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

names := lines(@input/text)
coefficients := [2.0 | name <- names, name != "-"]
rules := | name<string> coefficient<f64> | names coefficients |
@output/line <- join(rules.name', "|")
@output/line <- format(rules.coefficient · rules.coefficient, 0)
"#).unwrap();
    let bytecode = root.join("table-columns.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode table columns",
    );

    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("table-columns-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build named mixed table columns",
        );
        for (case, payload, output) in [
            ("words", "north\né\n", Some("north|é\n8\n")),
            ("single", "south\n", Some("south\n4\n")),
            ("empty", "", Some("\n0\n")),
            ("length-mismatch", "north\n-\n", None),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(output) = output {
                success(&run, "run named mixed table columns");
                assert_eq!(run.stdout, output.as_bytes());
                assert!(run.stderr.is_empty());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for joined string comprehensions"]
fn public_thin_host_joins_string_comprehensions() {
    use std::process::Command;

    let directory = case_directory("thin-joined-comprehension-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("joined-comprehension.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
separator := rows[1]
count := rows_length - 1
joined := join([row | offset <- 0..count, row := rows[offset + 2], row != "skip"], separator)
@output/line <- joined
"#,
    )
    .unwrap();
    let bytecode = root.join("joined-comprehension.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode joined string comprehension",
    );

    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("joined-comprehension-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build joined string comprehension",
        );
        let object = fs::read(executable.with_extension("project").join("program.o")).unwrap();
        let symbol = b"mech_thin_flow_text_join_push";
        assert!(object.windows(symbol.len()).any(|bytes| bytes == symbol));
        for (case, payload, output) in [
            ("empty-and-unicode-items", "·\n\nabc\nskip\n\né\n", "·abc··é\n"),
            ("single-item", ":\nskip\né\n", "é\n"),
            ("no-items", ":\nskip\n", "\n"),
            ("empty-separator", "\na\nb\n", "ab\n"),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            success(&run, "run joined string comprehension");
            assert_eq!(run.stdout, output.as_bytes());
            assert!(run.stderr.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for string vector slices"]
fn public_thin_host_gathers_dynamic_string_vectors() {
    use std::process::Command;

    let directory = case_directory("thin-string-slices-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("string-slices.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

fields := lines(@input/text)
picked := fields[2..=fields_length]
kept := [field | field <- fields, field != "skip"]
selected := kept[2..=kept_length]
one := join([cell | (i, cell) <- enumerate(picked), i > 0], "/")
two := join([cell | (i, cell) <- enumerate(selected), i > 0], "/")
@output/line <- one
@output/line <- two
"#,
    )
    .unwrap();
    let bytecode = root.join("string-slices.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode string vector slices",
    );

    let stdin = root.join("stdin");
    fs::write(&stdin, "skip\r\né\r\n\r\n🟢\r\n尾\r\n").unwrap();
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("string-slices-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build string vector slices",
        );
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            &format!("run-{variant}"),
            30,
        );
        success(&run, "run string vector slices");
        assert_eq!(run.stdout, "é//🟢/尾\n/🟢/尾\n".as_bytes());
        assert!(run.stderr.is_empty());
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for indexed string joins"]
fn public_thin_host_fuses_private_indexed_string_joins() {
    use std::process::Command;

    let directory = case_directory("thin-indexed-join-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("indexed-join.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

source := @input/text
rows := lines(source)
numbers := [n | n<u64> <- [parse-u64(rows[1]) parse-u64(rows[2])]]
count := numbers[1]
first := numbers[2]
joined := join([source[first + offset] | count > 0, offset <- 0..count, offset % 2 == 0], "")
@output/line <- joined
size := joined_length
@output/line <- size<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("indexed-join.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "encode indexed join",
    );

    let cases = [
        (
            "ascii",
            "5\n6\nabcdef".to_owned(),
            Some("bdf\n3\n".to_owned()),
        ),
        ("single", "1\n5\nx".to_owned(), Some("x\n1\n".to_owned())),
        ("empty", "0\n99\nabc".to_owned(), Some("\n0\n".to_owned())),
        (
            "unicode",
            "4\n5\na\u{301}👩‍🚀🇺🇸b".to_owned(),
            Some("a\u{301}🇺🇸\n2\n".to_owned()),
        ),
        (
            "growth",
            format!("32768\n9\n{}", "ab".repeat(16_384)),
            Some(format!("{}\n16384\n", "a".repeat(16_384))),
        ),
        (
            "crlf",
            "1\n6\na\r\nb".to_owned(),
            Some("\r\n\n1\n".to_owned()),
        ),
        ("out-of-range", "3\n6\nab".to_owned(), None),
        ("zero-index", "1\n0\nabc".to_owned(), None),
    ];
    for (variant, program) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("indexed-join-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, program, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build indexed join",
        );
        let object = fs::read(project(&executable).join("program.o")).unwrap();
        let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
        assert!(imports(b"mech_thin_flow_ascii_graphemes"));
        assert!(imports(b"mech_thin_flow_grow_ascii_join"));
        assert!(!imports(b"mech_thin_flow_string_slice"));
        assert!(!imports(b"mech_thin_flow_text_join_push"));
        for (case, payload, expected) in &cases {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(expected) = expected {
                success(&run, "run indexed join");
                assert_eq!(run.stdout, expected.as_bytes(), "{case}");
                assert!(run.stderr.is_empty(), "{case}");
            } else {
                assert!(!run.status.success(), "{case}");
                assert!(run.stdout.is_empty(), "{case}");
                assert!(!run.stderr.is_empty(), "{case}");
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for private reverse string appends"]
fn public_thin_host_builds_private_reversed_text_and_projects_lines() {
    use std::process::Command;

    let directory = case_directory("thin-reverse-append-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("reverse.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

grow(prefix<string>, step<i64>, limit<u64>) => result<string> :=
  result := (byte-length(prefix) >= limit)?
    | true => prefix
    | false => grow(prefix + prefix[step..-1i64..=1i64], step + 1i64, limit).

rows := lines(@input/text)
seed := rows[1]
limit-line := rows[2]
last-line := rows[3]
numbers := [n | n<u64> <- [parse-u64(limit-line_split[-1]) parse-u64(last-line_split[-1])]]
limit := numbers[1]
last := numbers[2]
prefix := grow(seed, 1i64, limit)
reversed := prefix[last<i64>..-1i64..=1i64]
tail := prefix[-1i64..-1i64..=-2i64]
bytes := byte-length(prefix)
count := rows_length
@output/line <- reversed
@output/line <- tail
@output/line <- bytes<string>
@output/line <- count<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("reverse.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "encode reverse strings",
    );

    let mut expanded = b"ab".to_vec();
    for step in 1.. {
        if expanded.len() >= 10_000 {
            break;
        }
        let addition: Vec<_> = expanded[..step].iter().rev().copied().collect();
        expanded.extend(addition);
    }
    let reversed: String = expanded[..10]
        .iter()
        .rev()
        .copied()
        .map(char::from)
        .collect();
    let tail: String = expanded
        .iter()
        .rev()
        .take(2)
        .copied()
        .map(char::from)
        .collect();
    let growth = format!("{reversed}\n{tail}\n{}\n3\n", expanded.len());
    let cases = [
        (
            "ascii",
            "ab\nMinimum 12\nLast 6\n",
            Some("aababa\nab\n12\n3\n"),
        ),
        ("growth", "ab\n10000\n10\n", Some(growth.as_str())),
        (
            "ascii-whitespace",
            "ab\r\nMinimum\x0b12\r\nLast\t6",
            Some("aababa\nab\n12\n3\n"),
        ),
        (
            "unicode-crlf",
            "a\u{301}👩‍🚀b\r\nMinimum\u{2003}17\r\nLast 3\r\n\r\n",
            Some("b👩‍🚀a\u{301}\na\u{301}b\n18\n4\n"),
        ),
        ("zero", "ab\n12\n0\n", None),
        ("missing-line", "ab\n12\n", None),
        ("missing-word", "ab\n12\n \t\n", None),
    ];
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("reverse-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build private reverse append",
        );
        let object = fs::read(project(&executable).join("program.o")).unwrap();
        let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
        assert!(imports(b"mech_thin_cache_stdin_lines"));
        assert!(!imports(b"mech_thin_flow_stdin_span"));
        assert!(!imports(b"mech_thin_flow_parse_last_decimal_word"));
        assert!(imports(b"mech_thin_flow_seed_reverse_text"));
        assert!(imports(b"mech_thin_flow_grow_reverse_text"));
        assert!(imports(b"mech_thin_flow_reverse_text"));
        assert!(!imports(b"mech_thin_flow_copy_text"));
        for (case, payload, expected) in cases {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let output = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(expected) = expected {
                success(&output, "run private reverse append");
                assert_eq!(output.stdout, expected.as_bytes(), "{case}");
                assert!(output.stderr.is_empty(), "{case}");
            } else {
                assert!(!output.status.success(), "{case}");
                assert!(output.stdout.is_empty(), "{case}");
                assert!(!output.stderr.is_empty(), "{case}");
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for checked integrity facts"]
fn public_thin_host_reuses_asserted_text_row_bounds() {
    use std::process::Command;

    let directory = case_directory("thin-asserted-row-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("asserted-row.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

reorder(input<string>) => joined<string> :=
  fields := [row | row <- lines(input), row_length > 0]
  supplied! := fields_length == 3
  joined := fields[1] + fields[-1] + fields[2].

@output/line <- reorder(@input/text)
"#,
    )
    .unwrap();
    let bytecode = root.join("asserted-row.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "encode asserted row",
    );
    let cases = [
        (
            "three-fields",
            b"one\n\ntwo\nthree\n".as_slice(),
            Some(b"onethreetwo\n".as_slice()),
        ),
        ("missing", b"one\ntwo\n".as_slice(), None),
        ("extra", b"one\ntwo\nthree\nfour\n".as_slice(), None),
    ];
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("asserted-row-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build asserted row",
        );
        let object = fs::read(project(&executable).join("program.o")).unwrap();
        let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
        assert!(imports(b"mech_thin_text_row_ends"));
        assert!(!imports(b"mech_thin_flow_line_at"));
        for (case, payload, expected) in cases {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let output = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(expected) = expected {
                success(&output, "run asserted row");
                assert_eq!(output.stdout, expected);
                assert!(output.stderr.is_empty());
            } else {
                assert_eq!(output.status.code(), Some(1));
                assert!(output.stdout.is_empty());
                assert_eq!(output.stderr, b"integrity assertion failed\n");
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for optional number parsing and typed generators"]
fn public_thin_host_filters_numeric_lines_with_a_typed_generator() {
    use std::process::Command;

    let directory = case_directory("thin-numeric-lines-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("filter.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

parsed := [x | x<u64> <- lines(@input/text)]
rendered := [x<string> | x <- parsed]
optional := parse-u64(@input/text)
fallback := optional? | _ => 0 | x => x.
@output/line <- join(rendered, ",") + "|" + fallback<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("filter.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode typed generator",
    );
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("filter-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root, &format!("build-{variant}"), 300,
            ),
            "build typed generator",
        );
        let stdin = root.join("stdin");
        for (case, raw, expected) in [
            ("scalar", "42", "42|42\n"),
            ("mixed", "7\n123.456\n8\n-1\n+1\n18446744073709551615\n18446744073709551616\n\n0\n１\n",
                "7,8,18446744073709551615,0|0\n"),
            ("invalid", "xyz\n1e2\n", "|0\n"),
            ("empty", "", "|0\n"),
        ] {
            fs::write(&stdin, raw).unwrap();
            let result = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root, &format!("run-{variant}-{case}"), 30,
            );
            success(&result, "run typed generator");
            assert_eq!(result.stdout, expected.as_bytes());
            assert!(result.stderr.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for scalar integrity proofs"]
fn public_thin_host_reuses_integrity_facts_only_on_the_checked_path() {
    use std::process::Command;

    let directory = case_directory("thin-integrity-proof-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("checked.mec");
    fs::write(
        &source,
        r#"Thin integrity facts
==========================
+> text/*
+> @input := cli/stdin
+> @output := cli/stdout
==========================

  bounded(value<u64>, extra<u64>) => result<u64> :=
    fits := (0 < value) ∧ (value < 100)
    valid! := fits
    incremented := value + 1
    quotient := 100 / value
    result := (fits ∧ (extra > 0))? | true => incremented + quotient | * => quotient.

  disjunction(value<u64>, extra<u64>) => result<u64> :=
    valid! := (value > 0) ∨ (extra > 0)
    result := 100 / value.

  checked-earlier(value<u64>) => result<u64> :=
    incremented := value + 1
    valid! := value < 100
    result := incremented.

  join-paths(value<u64>, extra<u64>) => result<u64> :=
    observed := (extra > 0)? | true => bounded(value, extra) | * => 0.
    result := observed + (value + 1).

  fields := [n | n<u64> <- lines(@input/text)]
  value := fields[1]
  extra := fields[2]
  mode := fields[3]
  answer := mode?
    | 0 => bounded(value, extra)
    | 1 => disjunction(value, extra)
    | 2 => checked-earlier(value)
    | * => join-paths(value, extra).
  @output/line <- answer<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("checked.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "encode scalar integrity checks",
    );

    let integrity = "integrity assertion failed\n";
    let arithmetic = "arithmetic overflow\n";
    let cases = [
        ("bounded", "10\n1\n0\n", 0, "21\n", ""),
        ("alternate-result", "10\n0\n0\n", 0, "10\n", ""),
        ("lower-bound", "0\n1\n0\n", 1, "", integrity),
        ("upper-bound", "100\n1\n0\n", 1, "", integrity),
        ("disjunction-false", "0\n0\n1\n", 1, "", integrity),
        ("disjunction-other-arm", "0\n1\n1\n", 1, "", arithmetic),
        ("before-check", "18446744073709551615\n0\n2\n", 1, "", arithmetic),
        ("unchecked-join", "18446744073709551615\n0\n3\n", 1, "", arithmetic),
        ("checked-join", "18446744073709551615\n1\n3\n", 1, "", integrity),
        ("valid-join", "10\n1\n3\n", 0, "32\n", ""),
    ];
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("checked-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build scalar integrity checks",
        );
        for (case, payload, status, stdout, stderr) in cases {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let output = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            assert_eq!(output.status.code(), Some(status), "{case}");
            assert_eq!(output.stdout, stdout.as_bytes(), "{case}");
            assert_eq!(output.stderr, stderr.as_bytes(), "{case}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin builds for paired cursors and source-ordered replay"]
fn public_thin_host_checks_independent_cursor_pairs() {
    use std::process::Command;

    let directory = case_directory("thin-tier-cursors-");
    let root = directory.path();
    let config = thin_text_config(root);
    for divisor in [2, 3] {
        let source = root.join(format!("tier-{divisor}.mec"));
        let text = r#"Assign labels to ranks
======================
+> text/*
+> math/sqrt
+> @input := cli/stdin
+> @output := cli/stdout
======================

  tier(pos<u64>, limit<u64>, gap<u64>) => offset<u64> :=
    distance<u64> := sqrt(pos<f64>)
    root := distance / DIVISOR
    parent := (root >= 4)? | true => root - gap | * => root + 1.
    offset := (pos <= limit)? | true => pos | * => tier(parent, limit, gap).

  rows := lines(@input/text)
  labels := rows[1]
  args := [x | x<u64> <- [rows[2] rows[3] rows[4]]]
  start := args[1]
  count := args[2]
  gap := args[3]
  result := join([labels[tier(start + i, labels_length, gap)] | i <- 0..count], "")
  @output/line <- result + "\n" + labels
"#;
        fs::write(&source, text.replace("DIVISOR", &divisor.to_string())).unwrap();
        let bytecode = source.with_extension("mecb");
        success(
            &bounded(
                &mut cli(root, &source, &bytecode, false),
                root,
                &format!("encode-{divisor}"),
                120,
            ),
            "encode tier assignment",
        );
        for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
            let name = format!("tiers-{divisor}-{variant}");
            let executable = root.join(&name);
            success(
                &bounded(
                    &mut thin_text_build(root, &config, input, &executable),
                    root,
                    &name,
                    300,
                ),
                "build tier assignment",
            );

            #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
            {
                // Check that the numerical tests actually exercise both emitters.
                let object = project(&executable).join("program.o");
                let disassembly = Command::new("/usr/bin/otool")
                    .arg("-tv")
                    .arg(object)
                    .output()
                    .unwrap();
                success(&disassembly, "disassemble tier assignment");
                let asm = String::from_utf8(disassembly.stdout).unwrap();
                assert!(asm.contains("fsqrt"));
                assert_eq!(
                    asm.lines()
                        .any(|s| s.contains("fsqrt") && s.contains(".2d")),
                    divisor == 2
                );
            }

            // Inactive subtractions wrap, but only a selected subtraction may fail.
            // In the second error case the first two groups already succeeded.
            let cases = [
                (
                    "mixed",
                    if divisor == 2 {
                        "ABCD\n62\n10\n3\n"
                    } else {
                        "ABCD\n142\n10\n3\n"
                    },
                    Some("DDAAAAAAAA\nABCD\n"),
                ),
                (
                    "unselected",
                    "ABCD\n5\n8\n6\n",
                    Some(if divisor == 2 {
                        "BBBBBBBB\nABCD\n"
                    } else {
                        "AAAABBBB\nABCD\n"
                    }),
                ),
                (
                    "tail",
                    "αβγδ\n14\n9\n3\n",
                    Some(if divisor == 2 {
                        "ββγγγγγγγ\nαβγδ\n"
                    } else {
                        "βββββββββ\nαβγδ\n"
                    }),
                ),
                (
                    "rounding",
                    "ABCD\n18446744073709551612\n4\n3\n",
                    Some(if divisor == 2 {
                        "AAAA\nABCD\n"
                    } else {
                        "BBBB\nABCD\n"
                    }),
                ),
                ("seed-overflow", "ABCD\n18446744073709551612\n5\n3\n", None),
                (
                    "selected",
                    if divisor == 2 {
                        "ABCD\n54\n12\n6\n"
                    } else {
                        "ABCD\n134\n12\n6\n"
                    },
                    None,
                ),
            ];
            for (label, payload, expected) in cases {
                let stdin = root.join("stdin");
                fs::write(&stdin, payload).unwrap();
                let output = bounded(
                    Command::new(&executable)
                        .env_clear()
                        .current_dir(root)
                        .stdin(fs::File::open(&stdin).unwrap()),
                    root,
                    &format!("{name}-{label}"),
                    10,
                );
                let (status, stdout, stderr) = match expected {
                    Some(answer) => (0, answer, ""),
                    None => (1, "", "arithmetic overflow\n"),
                };
                assert_eq!(output.status.code(), Some(status), "{name} {label}");
                assert_eq!(output.stdout, stdout.as_bytes(), "{name} {label}");
                assert_eq!(output.stderr, stderr.as_bytes(), "{name} {label}");
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for constant paths in scalar tail loops"]
fn public_thin_host_preserves_nonconstant_tail_paths_and_overflow() {
    use std::process::Command;

    let directory = case_directory("thin-tail-constants-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("checked.mec");
    fs::write(
        &source,
        r#"Thin literal arms in a tail loop
==================================
+> text/*
+> math/sqrt
+> @input := cli/stdin
+> @output := cli/stdout
==================================

  reduce(x<u64>, cut<u64>) => result<u64> :=
    delta := (x <= cut)? | true => 0 | * => x - cut.
    root<u64> := sqrt(2 * delta<f64>)
    v := delta + root
    candidate := (v < 2)? | true => v + 1 | * => v - 1.
    result := (delta == 0)? | true => x + candidate | * => reduce(x - 1, cut).

  fields := [n | n<u64> <- lines(@input/text)]
  answer := reduce(fields[1], fields[2])
  @output/line <- answer<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("checked.mecb");
    success(
        &bounded(
            &mut cli(root, &source, &bytecode, false),
            root,
            "encode",
            120,
        ),
        "encode scalar tail constants",
    );

    let cases = [
        ("literal", "2\n3\n", 0, "3\n", ""),
        ("after-latch", "16\n3\n", 0, "4\n", ""),
        ("at-zero", "5\n0\n", 0, "1\n", ""),
        ("overflow-before-test", "18446744073709551615\n0\n", 1, "", "arithmetic overflow\n"),
        ("overflow-after-test", "18446744073709551615\n18446744073709551615\n", 1, "", "arithmetic overflow\n"),
    ];
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("checked-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build scalar tail constants",
        );
        for (case, payload, status, stdout, stderr) in cases {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let output = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            assert_eq!(output.status.code(), Some(status), "{case}");
            assert_eq!(output.stdout, stdout.as_bytes(), "{case}");
            assert_eq!(output.stderr, stderr.as_bytes(), "{case}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for guarded integrity facts"]
fn public_thin_host_guards_text_row_bounds_before_publication() {
    use std::process::Command;

    let directory = case_directory("thin-guarded-row-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("guarded-row.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/parse-u64
+> @input := cli/stdin
+> @output := cli/stdout

fields := [row | row <- lines(@input/text), row_length > 0]
first := fields[1]
middle := fields[2]
last := fields[-1]
numbers := [n | n<u64> <- [parse-u64(last)]]
parsed := numbers[1]
valid! := (fields_length == 3) ∧ (parsed > 0)
@output/line <- first + middle + parsed<string>
"#,
    )
    .unwrap();
    let executable = root.join("guarded-row");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build text row with guarded extent",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    for import in [
        b"mech_thin_text_row_ends".as_slice(),
        b"mech_thin_flow_line_at".as_slice(),
    ] {
        assert!(object.windows(import.len()).any(|bytes| bytes == import));
    }

    let input = root.join("stdin");
    for (name, text, status, stdout, stderr) in [
        ("exact", "a\nb\n42\n", 0, "ab42\n", ""),
        ("missing", "a\nb\n", 1, "", "thin native entry failed\n"),
        ("extra", "a\nb\n42\n9\n", 1, "", "integrity assertion failed\n"),
        ("malformed-last", "a\nb\n42\nbad\n", 1, "", "thin native entry failed\n"),
    ] {
        fs::write(&input, text).unwrap();
        let output = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            name,
            30,
        );
        assert_eq!(output.status.code(), Some(status), "{name}");
        assert_eq!(output.stdout, stdout.as_bytes(), "{name}");
        assert_eq!(output.stderr, stderr.as_bytes(), "{name}");
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for nested text joins"]
fn public_thin_host_reuses_nested_join_buffers_after_copying() {
    use std::process::Command;

    let directory = case_directory("thin-nested-text-join-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("nested-join.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
joined := [join([other | other <- rows, other == row, row != "skip"], "+") | row <- rows]
@output/line <- join(joined, "|")
"#,
    )
    .unwrap();
    let executable = root.join("nested-join");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build nested text join",
    );
    let input = root.join("stdin");
    fs::write(&input, "a\nskip\nb\na\n".repeat(25)).unwrap();
    let joined_a = vec!["a"; 50].join("+");
    let joined_b = vec!["b"; 25].join("+");
    let expected = [joined_a.as_str(), "", joined_b.as_str(), joined_a.as_str()]
        .repeat(25)
        .join("|")
        + "\n";
    let output = bounded(
        Command::new(&executable)
            .env_clear()
            .current_dir(root)
            .stdin(fs::File::open(&input).unwrap()),
        root,
        "run",
        30,
    );
    success(&output, "run nested text join");
    assert_eq!(output.stdout, expected.as_bytes());
    assert!(output.stderr.is_empty());
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for tuple-to-matrix casts"]
fn public_thin_host_casts_swizzled_columns_to_matrices() {
    use std::process::Command;

    let directory = case_directory("thin-swizzle-cast-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("swizzle-cast.mec");
    fs::write(
        &source,
        r#"+> text/*
+> map/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

records<|x<f64> y<f64> name<string> marker<string>|> := [(2.0, 3.0, word, "fixed") | word <- lines(@input/text)]
values := (records.y,x)<[f64]>
flat := (records.y,x)<[f64]:1,_>
text-row := (records.name,marker)<[string]:1,_>
names := keys(histogram((records.name,marker)<[string]>))
sample := (flat_length > 0)? | true => format(flat[1], 0) + "," + format(values[1,2], 0) | false => "empty".
@output/line <- join(text-row, "|")
@output/line <- join(names, "|")
@output/line <- sample
@output/line <- format(flat · flat, 0)
"#,
    )
    .unwrap();
    let bytecode = root.join("swizzle-cast.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode swizzled column casts",
    );
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("swizzle-cast-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build swizzled column casts",
        );
        for (case, payload, output) in [
            ("two-rows", "north\nsouth\n", "north|south|fixed|fixed\nfixed|north|south\n3,2\n26\n"),
            ("one-row", "north\n", "north|fixed\nfixed|north\n3,2\n13\n"),
            ("empty", "", "\n\nempty\n0\n"),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            success(&run, "run swizzled column casts");
            assert_eq!(run.stdout, output.as_bytes());
            assert!(run.stderr.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for histograms of rectangular text matrices"]
fn public_thin_host_histograms_rectangular_text_matrices() {
    use std::process::Command;

    let directory = case_directory("thin-matrix-histogram-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("matrix-histogram.mec");
    fs::write(
        &source,
        r#"+> text/*
+> map/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
words<|name<string> marker<string>|> := [(word, "fixed") | word <- rows]
extra<|name<string> marker<string>|> := [(word, "spare") | word <- rows, word != "-"]
(name, marker) := words.name,marker
by-column := histogram([name marker extra.name])
by-row := histogram([name'; marker'; extra.name'])
names := keys(by-column)
column-count := (names_length > 0)? | true => by-column{"fixed"} | false => 0u64.
row-count := (names_length > 0)? | true => by-row{"fixed"} | false => 0u64.
@output/line <- join(names, "|")
@output/line <- column-count<string>
@output/line <- row-count<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("matrix-histogram.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode text matrix histogram",
    );

    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("matrix-histogram-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build text matrix histogram",
        );
        let object = fs::read(executable.with_extension("project").join("program.o")).unwrap();
        let symbol = b"mech_thin_flow_string_histogram_matrix";
        assert!(object.windows(symbol.len()).any(|bytes| bytes == symbol));
        for (case, payload, output) in [
            ("duplicates", "fixed\né\nz\n", Some("fixed|z|é\n5\n5\n")),
            ("empty", "", Some("\n0\n0\n")),
            ("mismatch", "fixed\n-\n", None),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(output) = output {
                success(&run, "run text matrix histogram");
                assert_eq!(run.stdout, output.as_bytes());
                assert!(run.stderr.is_empty());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
                assert!(String::from_utf8_lossy(&run.stderr)
                    .contains("incompatible text matrix concatenation dimensions"));
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for numeric matrix concatenation"]
fn public_thin_host_concatenates_numeric_matrices() {
    use std::process::Command;

    let directory = case_directory("thin-matrix-concatenation-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("concatenate.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

labels := lines(@input/text)
pairs<|x<f64> y<f64>|> := [(2.0, 3.0) | label <- labels]
extra<|y<f64> x<f64>|> := [(4.0, 5.0) | label <- labels, label != "-"]
stacked := [pairs.x'; pairs.y'; extra.y']
joined := [pairs.x pairs.y extra.y]
gram := stacked ** joined
@output/line <- format(gram[1,1], 0) + "," + format(gram[2,1], 0) + "," + format(gram[3,1], 0)
@output/line <- format(gram[1,2], 0) + "," + format(gram[2,2], 0) + "," + format(gram[3,2], 0)
@output/line <- format(gram[1,3], 0) + "," + format(gram[2,3], 0) + "," + format(gram[3,3], 0)
"#,
    )
    .unwrap();
    let bytecode = root.join("concatenate.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode numeric matrix concatenation",
    );

    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("concatenate-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build numeric matrix concatenation",
        );
        for (case, payload, output) in [
            ("two-columns", "north\nsouth\n", Some("8,12,16\n12,18,24\n16,24,32\n")),
            ("empty", "", Some("0,0,0\n0,0,0\n0,0,0\n")),
            ("shape-mismatch", "north\n-\n", None),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(output) = output {
                success(&run, "run numeric matrix concatenation");
                assert_eq!(run.stdout, output.as_bytes());
                assert!(run.stderr.is_empty());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
                assert!(String::from_utf8_lossy(&run.stderr)
                    .contains("incompatible matrix concatenation dimensions"));
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin builds for checked unsigned matrix arithmetic"]
fn public_thin_host_broadcasts_unsigned_matrix_arithmetic() {
    use std::process::Command;

    let directory = case_directory("thin-u64-matrix-broadcast-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("broadcast.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/limits/u64-max
+> @input := cli/stdin
+> @output := cli/stdout

row<[u64]:1,_> := [n | n<u64> <- lines(@input/text)]
products := (row + 1) * row'
values := products - 1
answer := values[1, 2]
@output/line <- answer<string>
@output/line <- u64-max<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("broadcast.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode unsigned matrix broadcasts",
    );
    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("broadcast-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build unsigned matrix broadcasts",
        );
        for (name, payload, expected) in [
            ("broadcast", "2\n4\n", Some("9\n18446744073709551615\n")),
            ("add-overflow", "18446744073709551615\n2\n", None),
            ("multiply-overflow", "4294967296\n2\n", None),
            ("subtract-underflow", "0\n2\n", None),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{name}"),
                30,
            );
            if let Some(expected) = expected {
                success(&run, "run unsigned matrix broadcasts");
                assert_eq!(run.stdout, expected.as_bytes());
                assert!(run.stderr.is_empty());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
                assert!(String::from_utf8_lossy(&run.stderr)
                    .contains("thin matrix arithmetic overflow"));
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for string matrix broadcasts"]
fn public_thin_host_broadcasts_string_equality_with_two_live_axes() {
    use std::process::Command;

    let directory = case_directory("thin-string-broadcast-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("string-broadcast.mec");
    fs::write(&source, r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

fields := lines(@input/text)
names := [name | name <- fields, name != "?"]
markers := [name | name <- fields, name == "?"]
left<[f64]> := fields' == names
right<[f64]> := names == fields'
doubled := left + right
gram := doubled' ** doubled
dense<[f64]> := fields' == markers
row-numbers := [1u64 | line <- fields]
column-numbers := [1u64 | name <- names]
numeric<[f64]> := row-numbers' == column-numbers
@output/line <- format(gram · gram, 0)
@output/line <- format(dense · dense, 0)
@output/line <- format(numeric · numeric, 0)
"#).unwrap();
    let bytecode = root.join("string-broadcast.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode string broadcasts",
    );

    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("string-broadcast-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build string broadcasts",
        );
        let object = fs::read(executable.with_extension("project").join("program.o")).unwrap();
        for symbol in [
            b"mech_thin_matrix_broadcast_indicator".as_slice(),
            b"mech_thin_matrix_equal_text".as_slice(),
        ] {
            assert!(object.windows(symbol.len()).any(|bytes| bytes == symbol));
        }
        for (case, payload, output) in [
            ("duplicate-columns", "a\nb\na\n?\n", "272\n1\n12\n"),
            // Exercise indexed equalities, including an unmatched cell.
            ("indexed", "a\nb\nc\nd\ne\nf\ng\nh\ni\nj\nk\nl\nm\nn\no\np\n?\n", "256\n1\n272\n"),
            ("unicode", "?\n?\né\né\n", "256\n4\n8\n"),
            ("empty", "", "0\n0\n0\n"),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            success(&run, "run string broadcasts");
            assert_eq!(run.stdout, output.as_bytes());
            assert!(run.stderr.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for indexed indicator matrices"]
fn public_thin_host_indexes_equality_indicator_matrices() {
    use std::process::Command;

    let directory = case_directory("thin-matrix-indicators-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("indicators.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

weight(check<bool>) => out<f64> := out := check? | true => 1 | false => 0.

keys := lines(@input/text)
records := [(item, item) | item <- keys]
marks := [[weight(row.1 == key) + weight(row.2 == key) | row <- records]' | key <- keys]
twice := marks * [2.0 | row <- records]'
rest := twice - marks
relative := rest[:,[-1 1]]
negative := marks * [(0.0 - 2.0) | row <- records]'
negative-relative := negative[:,[-1 1]]
@output/line <- format(relative · relative, 0)
@output/line <- format(negative-relative · negative-relative, 0)
"#,
    )
    .unwrap();
    let bytecode = root.join("indicators.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode indicator source",
    );
    let form = fs::read_to_string(&source).unwrap();
    let direct = root.join("direct-conversions.mec");
    fs::write(
        &direct,
        form.replace(
            "weight(row.1 == key) + weight(row.2 == key) | row <- records",
            "left + right | row <- records, left<f64> := row.1 == key, right<f64> := row.2 == key",
        ),
    )
    .unwrap();
    let mut variants = vec![source, bytecode, direct];
    for (name, arms) in [
        ("reordered", "| false => 0 | true => 1."),
        ("true-wildcard", "| true => 1 | * => 0."),
        ("false-wildcard", "| false => 0 | * => 1."),
    ] {
        let path = root.join(format!("{name}.mec"));
        fs::write(&path, form.replace("| true => 1 | false => 0.", arms)).unwrap();
        variants.push(path);
    }
    for (variant, input) in variants.iter().enumerate() {
        let executable = root.join(format!("indicators-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build indexed indicator matrices",
        );
        let object = fs::read(executable.with_extension("project").join("program.o")).unwrap();
        let symbol = b"mech_thin_matrix_indicator_join";
        assert!(object.windows(symbol.len()).any(|bytes| bytes == symbol));
        for (case, payload, output) in [
            ("duplicate", "a\nb\na\n", Some("16\n64\n")),
            ("distinct", "é\nb\n", Some("8\n32\n")),
            ("empty", "", None),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(output) = output {
                success(&run, "run indexed indicator matrices");
                assert_eq!(run.stdout, output.as_bytes());
                assert!(run.stderr.is_empty());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for fixed string rows and unsigned numeric projections"]
fn public_thin_host_filters_projected_unsigned_rows() {
    use std::process::Command;
    let directory = case_directory("thin-fixed-row-parse-");
    let root = directory.path();
    let source = root.join("fields.mec");
    let config = thin_text_config(root);
    let output = root.join("fields");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
parsed := [x | x<u64> <- [rows[1] rows[2] rows[3]]]
n := parsed_length
first := parsed[1]
second := parsed[2]
@output/line <- n<string>
@output/line <- first<string>
@output/line <- second<string>
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build fixed unsigned row",
    );
    let object = fs::read(project(&output).join("program.o")).unwrap();
    let symbol = b"mech_thin_project_unsigned_row";
    assert!(object.windows(symbol.len()).any(|bytes| bytes == symbol));
    for (name, input, expected) in [
        ("spaces", "1 2\n0\n9\n", Some("2\n0\n9\n")),
        ("overflow", "18446744073709551616\n2\n3\n", Some("2\n2\n3\n")),
        ("extra", "11\n22\n33\n", Some("3\n11\n22\n")),
        ("missing", "a\n8\nb\n", None),
        ("short", "4\n5\n", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success() && run.stdout.is_empty(), "{name}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for single-use literal separators"]
fn public_thin_host_fuses_only_private_literal_separators() {
    use std::process::Command;
    let directory = case_directory("thin-separators-");
    let root = directory.path();
    let source = root.join("concat.mec");
    let config = thin_text_config(root);
    for (name, publication, fuse) in [
        ("single", "@output/line <- a + \"✓\" + b", true),
        ("shared", "prefix := a + \"✓\"\n@output/line <- prefix + b\n@output/line <- prefix", false),
    ] {
        let output = root.join(name);
        fs::write(
            &source,
            format!(r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
a := rows[1]
b := rows[2]
{publication}
"#),
        )
        .unwrap();
        success(
            &bounded(&mut thin_text_build(root, &config, &source, &output), root, name, 300),
            "build literal separator",
        );
        let object = fs::read(project(&output).join("program.o")).unwrap();
        let symbol = b"mech_thin_flow_string_concat_separated";
        assert_eq!(object.windows(symbol.len()).any(|bytes| bytes == symbol), fuse);
        for (case, (left, right)) in [("", ""), ("A", "B"), ("東京", "大阪")].into_iter().enumerate() {
            let stdin = root.join("stdin");
            fs::write(&stdin, format!("{left}\n{right}\n")).unwrap();
            let run = bounded(
                Command::new(&output)
                    .current_dir(root)
                    .env_clear()
                    .stdin(fs::File::open(&stdin).unwrap()),
                root, &format!("{name}-{case}"), 30,
            );
            success(&run, "run literal separator");
            let mut expected = format!("{left}✓{right}\n");
            if !fuse { expected.push_str(&format!("{left}✓\n")); }
            assert_eq!(run.stdout, expected.as_bytes());
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for nonempty line suffix projections"]
fn public_thin_host_borrows_bounded_last_words() {
    use std::process::Command;
    let directory = case_directory("thin-bounded-tails-");
    let root = directory.path();
    let source = root.join("fields.mec");
    let config = thin_text_config(root);
    let output = root.join("fields");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

fields := [line_split[-1] | line <- lines(@input/text), line_length > 0]
alias := fields
first := alias[1]
n := fields_length
enough! := n >= 3
last := fields[3]
@output/line <- first + "|" + last
@output/line <- n<string>
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build borrowed last words",
    );
    let object = fs::read(project(&output).join("program.o")).unwrap();
    let imports = |symbol: &[u8]| object.windows(symbol.len()).any(|bytes| bytes == symbol);
    assert!(imports(b"mech_thin_cache_stdin_lines"));
    assert!(!imports(b"mech_thin_flow_stdin_span"));
    assert!(!imports(b"mech_thin_cache_lines"));
    assert!(!imports(b"mech_thin_text_row_new"));
    assert!(!imports(b"mech_thin_text_row_ends"));
    for (name, input, expected) in [
        ("crlf", "\r\nx a \r\nb\r\n\r\ny c\t\r\n", Some("a|c\n3\n")),
        ("unicode", "n\u{2003}雪\nz\nx é\nfour", Some("雪|é\n4\n")),
        ("too-short", "\nfoo\n\nbar", None),
        ("empty", "\n", None),
        ("empty-split", "x\n \t\ny\nz\n", None),
        ("past-limit", "x\ny\nz\n \t\n", None),
        ("past-limit-unicode", "x\ny\nz\n\u{2003}\n", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success() && run.stdout.is_empty(), "{name}");
        }
    }
    // A high bit in a vector lane, a scalar tail or the first spilled
    // byte must still trigger UTF-8 validation, even past the requested fields.
    for offset in [15, 16, 31, 32, 63, 64, 65, 16_382, 16_383, 16_384] {
        let mut invalid = b"a\nb\nc\n".to_vec();
        invalid.resize(offset, b'x');
        invalid.push(0xff);
        let stdin = root.join("stdin");
        fs::write(&stdin, &invalid).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            &format!("invalid-utf8-{offset}"),
            30,
        );
        assert!(!run.status.success() && run.stdout.is_empty(), "{offset}");
        assert!(String::from_utf8_lossy(&run.stderr).contains("UTF-8"));
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for independent index searches in ASCII joins"]
fn public_thin_host_preserves_order_in_independent_index_searches() {
    use std::process::Command;
    let directory = case_directory("thin-independent-searches-");
    let root = directory.path();
    let source = root.join("fields.mec");
    let config = thin_text_config(root);
    let output = root.join("fields");
    fs::write(
        &source,
        r#"+> text/*
+> math/sqrt
+> @input := cli/stdin
+> @output := cli/stdout

reduce(position<u64>, limit<u64>) => index<u64> :=
  next<u64> := sqrt(position<f64>)
  index := (position <= limit)? | true => position | * => reduce(next, limit).

fields := [line_split[-1] | line <- lines(@input/text), line_length > 0]
numbers := [n | n<u64> <- [fields[1] fields[2]]]
size := numbers[1]
first := numbers[2]
seed := fields[3]
password(start<u64>) => word<string> :=
  word := (size == 0)? | true => "" | * => join([seed[reduce(start + i, seed_length)] | i <- 0..size], "").
@output/line <- password(first) + "|" + password(first + 1)
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build repeated-root gather",
    );
    for (name, input, expected) in [
        ("one", "1\n2\nab", Some("b|a\n")),
        ("odd", "17\n1\nabc", Some("abcbbbbbcccccccbb|bcbbbbbcccccccbbb\n")),
        ("mixed-depth", "6\n4\nab", Some("bbbbba|bbbbaa\n")),
        ("unicode", "6\n4\nβ猫", Some("猫猫猫猫猫β|猫猫猫猫ββ\n")),
        ("overflow", "2\n18446744073709551615\nabc", None),
        ("zero", "4\n0\nabc", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success() && run.stdout.is_empty(), "{name}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for bounded evaluation of checked tail calls"]
fn public_thin_host_folds_only_terminating_index_searches() {
    use std::process::Command;
    let directory = case_directory("thin-bounded-searches-");
    let root = directory.path();
    let source = root.join("fields.mec");
    let config = thin_text_config(root);
    let output = root.join("fields");
    fs::write(
        &source,
        r#"+> text/*
+> math/sqrt
+> @input := cli/stdin
+> @output := cli/stdout

reduce(position<u64>, limit<u64>) => index<u64> :=
  delta := (limit >= position)? | true => 0 | * => position - limit.
  base<u64> := sqrt(delta<f64>)
  next := base + 1
  index := ((delta == 0) ∨ (next >= position))? | true => position | * => reduce(next, limit).

fields := [line_split[-1] | line <- lines(@input/text), line_length > 0]
numbers := [n | n<u64> <- [fields[1] fields[2]]]
size := numbers[1]
first := numbers[2]
seed := fields[3]
password(start<u64>) => word<string> :=
  word := (size == 0)? | true => "" | * => join([seed[reduce(start + i, seed_length)] | i <- 0..size], "").
@output/line <- password(first) + "|" + password(first + 1)
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build decreasing searches",
    );
    for (name, input, expected) in [
        ("width-5-1", "8\n1\nabcde", Some("abcdebbb|bcdebbbc\n")),
        ("width-3-59", "7\n59\nabc", Some("ccccccc|ccccccc\n")),
        ("width-8-252", "8\n252\nabcdefgh", Some("cccccccc|cccccccc\n")),
        ("width-5-1000", "8\n1000\nabcde", Some("bbbbbbbb|bbbbbbbb\n")),
        ("width-16-230", "8\n230\nabcdefghijklmnop", Some("oooooooo|oooooooo\n")),
        ("width-17-230", "8\n230\nabcdefghijklmnopq", Some("oooooooo|oooooooo\n")),
        ("unusable-result", "4\n2\na", None),
        ("invalid-ordinal", "4\n0\nxyz", None),
        ("addition-overflow", "5\n18446744073709551613\nabc", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success() && run.stdout.is_empty(), "{name}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for named join outputs and explicit effects"]
fn public_thin_host_tracks_published_join_values() {
    use std::process::Command;
    let directory = case_directory("thin-published-join-");
    let root = directory.path();
    let config = thin_text_config(root);
    let mut copied = Vec::new();
    for (name, publish) in [
        ("direct", "@output/line <- joined + \"|\" + text"),
        (
            "alias",
            "legend := text\n@output/line <- joined + \"|\" + legend",
        ),
        (
            "escape",
            "@output/line <- joined + \"|\" + text\n@output/line <- joined",
        ),
    ] {
        let source = root.join(format!("{name}.mec"));
        let output = root.join(name);
        fs::write(
            &source,
            format!(
                r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
text := rows[1]
joined := join([text[i] | i <- 1..=text_length, i % 2 == 1], "")
{publish}
"#
            ),
        )
        .unwrap();
        success(
            &bounded(
                &mut thin_text_build(root, &config, &source, &output),
                root,
                name,
                300,
            ),
            "build joined text",
        );
        if name != "escape" {
            copied.push(fs::read(project(&output).join("program.o")).unwrap());
        }
        for (tag, text) in [
            ("ascii", "abcde".to_owned()),
            ("long", "abc".repeat(65)),
            ("unicode", "aΣ東de".to_owned()),
        ] {
            let joined: String = text.chars().step_by(2).collect();
            let mut expected = format!("{joined}|{text}\n");
            if name == "escape" {
                expected.push_str(&format!("{joined}\n"));
            }
            let stdin = root.join("stdin");
            fs::write(&stdin, &text).unwrap();
            let run = bounded(
                Command::new(&output)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(stdin).unwrap()),
                root,
                &format!("{name}-{tag}"),
                60,
            );
            success(&run, "run joined text");
            assert_eq!(run.stdout, expected.as_bytes());
        }
    }
    assert!(
        copied[0] == copied[1],
        "an ignored name changed join storage"
    );
    complete(root);
}

#[test]
#[ignore = "public thin build for local joined text and owned fallbacks"]
fn public_thin_host_copies_short_indexed_joins_before_return() {
    use std::process::Command;
    let directory = case_directory("thin-local-joins-");
    let root = directory.path();
    let source = root.join("fields.mec");
    let config = thin_text_config(root);
    let output = root.join("fields");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

fields := [line_split[-1] | line <- lines(@input/text), line_length > 0]
numbers := [n | n<u64> <- [fields[1] fields[2]]]
size := numbers[1]
first := numbers[2]
seed := fields[3]
left := join([seed[first + i] | size > 0, i <- 0..size], "")
right := join([seed[first + j] | size > 0, j <- 0..size, j % 2 == 0], "")
@output/line <- left + "|" + right
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build temporary joins",
    );
    for (name, input, expected) in [
        ("empty", "0\n1\nx".to_owned(), Some("|\n".to_owned())),
        ("zero-index", "1\n0\nabc".to_owned(), None),
        ("too-short", "2\n1\nx".to_owned(), None),
        ("unicode", "3\n1\ntext a\u{301}猫👩‍🚀".to_owned(), Some("a\u{301}猫👩‍🚀|a\u{301}👩‍🚀\n".to_owned())),
        ("local", format!("64\n1\n{}", "xy".repeat(32)), Some(format!("{}|{}\n", "xy".repeat(32), "x".repeat(32)))),
        ("owned", format!("65\n1\n{}z", "xy".repeat(32)), Some(format!("{}z|{}z\n", "xy".repeat(32), "x".repeat(32)))),
        ("grow", format!("600\n1\n{}", "ab".repeat(300)), Some(format!("{}|{}\n", "ab".repeat(300), "a".repeat(300)))),
        ("spill-second", format!("6000\n1\n{}", "ab".repeat(3000)), Some(format!("{}|{}\n", "ab".repeat(3000), "a".repeat(3000)))),
        ("spill-first", format!("8400\n1\n{}", "ab".repeat(4200)), Some(format!("{}|{}\n", "ab".repeat(4200), "a".repeat(4200)))),
        ("spill-input", format!("17000\n1\n{}", "ab".repeat(8500)), Some(format!("{}|{}\n", "ab".repeat(8500), "a".repeat(8500)))),
        ("bad-last", format!("513\n1\n{}", "ab".repeat(256)), None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success() && run.stdout.is_empty(), "{name}");
            assert_eq!(run.stderr, b"thin text position is out of range\n", "{name}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for retained prefixes and filtered ASCII reservations"]
fn public_thin_host_keeps_join_prefixes_immutable() {
    use std::process::Command;
    let directory = case_directory("thin-join-prefixes-");
    let root = directory.path();
    let source = root.join("prefix.mec");
    let config = thin_text_config(root);
    let output = root.join("prefix");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
labels := rows[1]
counts := [n | n<u64> <- [rows[2]]]
count := counts[1]
width := labels_length
sample := join([labels[1 + (i % width)] | count > 0, i <- 0..count, i % 2 == 0], "")
pair := sample + "|" + sample
@output/line <- pair + ":" + sample
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build filtered prefix join",
    );
    for (name, labels, count) in [
        ("empty", "abc", 0usize),
        ("short", "abc", 33),
        ("filtered", "abc", 515),
        ("unicode", "αβ猫", 129),
        ("near-end", "abc", 10_913),
        ("spill-result", "abc", 10_921),
        ("spill-join", "abc", 17_001),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, format!("{labels}\n{count}\n")).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        success(&run, name);
        let selected: String = labels.chars().cycle().take(count).step_by(2).collect();
        assert_eq!(run.stdout, format!("{selected}|{selected}:{selected}\n").as_bytes(), "{name}");
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for conditional overflow in tail loops"]
fn public_thin_host_checks_only_the_selected_arithmetic_arm() {
    use std::process::Command;
    let directory = case_directory("thin-selected-arithmetic-");
    let root = directory.path();
    let source = root.join("fields.mec");
    let config = thin_text_config(root);
    let output = root.join("fields");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

step(x<u64>, up<bool>, left<u64>) => result<u64> :=
  next := up? | true => x + 1 | * => x - 1.
  result := (left == 1)? | true => next | * => step(next, up, left - 1).

fields := [n | n<u64> <- lines(@input/text)]
answer := step(fields[1], fields[2] > 0, fields[3])
@output/line <- answer<string>
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build checked arithmetic in tail loop",
    );
    for (name, input, expected) in [
        ("unselected-sub", "0\n1\n3\n", Some("3\n")),
        ("unselected-add", "18446744073709551615\n0\n3\n", Some("18446744073709551612\n")),
        ("overflow", "18446744073709551614\n1\n2\n", None),
        ("underflow", "1\n0\n2\n", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success() && run.stdout.is_empty(), "{name}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for stable ordered columns and table errors"]
fn public_thin_host_preserves_tied_rows_with_canonical_columns() {
    use std::process::Command;
    let directory = case_directory("thin-stable-order-");
    let root = directory.path();
    let source = root.join("events.mec");
    let config = thin_text_config(root);
    let output = root.join("events");
    fs::write(
        &source,
        r#"+> text
+> @input := cli/stdin
+> @output := cli/stdout

parsed<[u64?]> := text/lines(@input/text)
values := [x | x<u64> <- parsed]
groups := values[1..=4]
badges := values[5..=8]
labels<{u64}> := badges
serials<[u64]> := labels
events := | serial<u64> group<u64> badge<u64> | serials groups badges |
by-group := events_sort-indices([(.group, :desc), (.serial, :asc), (.badge, :desc)])
by-serial := events_sort-indices([(.serial, :asc), (.badge, :asc)])
back := events_sort-indices([(.serial, :desc), (.group, :asc)])
ordered := badges[by-group]
one := ordered[1]
two := ordered[2]
first := badges[by-serial[1]]
last := badges[back[1]]
@output/line <- one<string>
@output/line <- two<string>
@output/line <- first<string>
@output/line <- last<string>
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build stable table sort",
    );
    for (name, input, expected) in [
        ("ties", "2\n3\n2\n3\n8\n7\n6\n5\n", Some("7\n5\n8\n5\n")),
        ("equal", "0\n0\n0\n0\n9\n3\n7\n4\n", Some("9\n3\n9\n4\n")),
        ("unequal-columns", "2\n3\n2\n3\n8\n7\n6\n6\n", None),
        ("bad-gather", "2\n3\n2\n3\n8\n", None),
    ] {
        let stdin = root.join("input");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success() && run.stdout.is_empty(), "{name}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "public thin build for guarded word projections and optional decimal fields"]
fn public_thin_host_preserves_projected_word_bounds_and_counts() {
    use std::process::Command;
    let directory = case_directory("thin-guarded-word-fields-");
    let root = directory.path();
    let source = root.join("fields.mec");
    let config = thin_text_config(root);
    let output = root.join("fields");
    fs::write(
        &source,
        r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
tails := [line_split[-1] | line <- rows, line_length > 0]
fields<[f64?]> := tails[1]_replace(",", " ")_split
values := [n | n<f64> <- fields]
tuples := [(word, word_length) | word <- tails]
labels := [pair.1 | pair <- tuples]
sizes := [pair.2 | pair <- tuples]
label := labels[-1]
width := sizes[1]
n-fields := fields_length
n-values := values_length
@output/line <- label
@output/line <- width<string>
@output/line <- n-fields<string>
@output/line <- n-values<string>
@output/line <- format(values[1] + values[2], 2)
"#,
    )
    .unwrap();
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &output), root, "build", 300),
        "build guarded word fields",
    );
    let object = fs::read(project(&output).join("program.o")).unwrap();
    for symbol in [
        b"mech_thin_text_row_last_words".as_slice(),
        b"mech_thin_project_words".as_slice(),
        b"mech_thin_text_row_column".as_slice(),
    ] {
        assert!(object.windows(symbol.len()).any(|bytes| bytes == symbol));
    }
    for (name, input, expected) in [
        ("mixed", "\nstart +3.75,junk,-1.25,3e4\r\nend 終\n", Some("終\n20\n4\n3\n2.50\n")),
        ("spaces", "input 8,,,-2,inf\n\nZ\n", Some("Z\n10\n3\n2\n6.00\n")),
        ("missing", "input 1,nope\n", None),
        ("blank", "input 1,2\n   \n", None),
        ("empty", "", None),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&output)
                .current_dir(root)
                .env_clear()
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            name,
            30,
        );
        if let Some(expected) = expected {
            success(&run, name);
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success() && run.stdout.is_empty(), "{name}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build for shape-preserving text broadcasts"]
fn public_thin_host_broadcasts_record_parser_over_text_lines() {
    use std::process::Command;

    let directory = case_directory("thin-text-function-broadcast-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("broadcast.mec");
    fs::write(
        &source,
        r#"+> text/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

decode(row<string>) => decoded<(string,(u64,u64))> :=
  fields := row_split
  decoded := fields[2]?
    | "beta" => (fields[1], (2u64, 3u64))
    | * => (fields[1], (4u64, 5u64)).

entries := decode(lines(@input/text))
size := entries_length
total := sum([words * letters | (label, (words, letters)) <- entries])
@output/line <- size<string>
@output/line <- total<string>
"#,
    )
    .unwrap();
    let bytecode = root.join("broadcast.mecb");
    success(
        &bounded(&mut cli(root, &source, &bytecode, false), root, "encode", 120),
        "encode unary broadcast over text lines",
    );

    for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
        let executable = root.join(format!("broadcast-{variant}"));
        success(
            &bounded(
                &mut thin_text_build(root, &config, input, &executable),
                root,
                &format!("build-{variant}"),
                300,
            ),
            "build the line parser broadcast",
        );
        for (case, payload, output) in [
            ("two-lines", "al beta\nélan other\n", Some("2\n26\n")),
            ("empty", "", Some("0\n0\n")),
            ("invalid", "al beta\nélan\n", None),
        ] {
            let stdin = root.join("stdin");
            fs::write(&stdin, payload).unwrap();
            let run = bounded(
                Command::new(&executable)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&stdin).unwrap()),
                root,
                &format!("run-{variant}-{case}"),
                30,
            );
            if let Some(output) = output {
                success(&run, "run the line parser broadcast");
                assert_eq!(run.stdout, output.as_bytes());
                assert!(run.stderr.is_empty());
            } else {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build and standalone matrix execution"]
fn public_thin_host_applies_coordinate_pairs_and_solves_dense_systems() {
    use std::process::Command;

    let directory = case_directory("thin-matrix-coordinates-");
    let root = directory.path();
    let config = thin_text_config(root);
    let source = root.join("coordinates.mec");
    fs::write(
        &source,
        r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

  input := @input/text
  row := input_length
  adjust(row<u64>) => updated<[f64]> :=
    first<u64> := 1
    positions := [(first, 1) (first, 1) (row, -2) (row, 2)]
    ~a := [0.0 1.0; 0.0 0.0]
    a[positions] += [1.0 1.0 3.0 0.0]
    a[[(2, 2)]] = 3.0
    a[[(2, 2)]] -= 1.0
    updated := a.
  a := adjust(row)
  solution := a \ [7.0; 11.0]
  picked := a[[(2, 1) (-1, -1)]]
  publish! := row != 1
  x := solution[1]
  y := solution[2]
  first := picked[1]
  second := picked[2]
  @output/line <- format(x, 0) + "," + format(y, 0)
  @output/line <- first<string> + "," + second<string>
"#,
    )
    .unwrap();

    let executable = root.join("coordinates");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build thin coordinate updates and linear solve",
    );
    for (case, payload, expected) in [
        ("valid", "xx", Some("3,1\n3,2\n")),
        ("integrity", "x", None),
        ("out-of-bounds-row", "xxx", None),
    ] {
        let input = root.join(case);
        fs::write(&input, payload).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            case,
            30,
        );
        if let Some(expected) = expected {
            success(&run, "run thin coordinate updates and linear solve");
            assert_eq!(run.stdout, expected.as_bytes());
        } else {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin builds for private sparse products"]
fn public_thin_host_keeps_private_matrix_products_sparse_for_solves() {
    use std::process::Command;

    let directory = case_directory("thin-private-sparse-product-");
    let root = directory.path();
    let config = thin_text_config(root);
    let program = r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

rows := [pair | line <- lines(@input/text), pair<(string,string)> <- [split-once(line, ",")]]
labels := [label | (label, target) <- rows]
targets := [target | (label, target) <- rows]
same<[f64]> := labels' == labels
cycle<[f64]> := targets' == labels
rhs := [ordinal<f64> | ordinal <- 1..=labels_length]'
gram := same ** cycle
answer := gram \ rhs
@output/line <- format(answer[1], 0) + "," + format(answer[-1], 0)
"#;
    let labels: String = (0..64)
        .map(|i| format!("label-{i},label-{}\n", (i+1)%64))
        .collect();
    let repeated = labels.replace("label-63,label-0\n", "label-0,label-0\n");
    let helper = b"mech_thin_matrix_multiply_for_solve";
    for (variant, extra) in [
        ("private", ""),
        ("observed", "@output/line <- format(gram · gram, 0)\n"),
    ] {
        let source = root.join(format!("{variant}.mec"));
        fs::write(&source, format!("{program}{extra}")).unwrap();
        let output = root.join(variant);
        success(
            &bounded(&mut thin_text_build(root, &config, &source, &output), root, variant, 300),
            "build product and solve",
        );
        let object = fs::read(project(&output).join("program.o")).unwrap();
        assert_eq!(object.windows(helper.len()).any(|word| word == helper), extra.is_empty());

        for (case, payload, singular) in [
            ("distinct", &labels, false),
            ("singular", &repeated, true),
        ] {
            let input = root.join("stdin");
            fs::write(&input, payload).unwrap();
            let run = bounded(
                Command::new(&output)
                    .env_clear()
                    .current_dir(root)
                    .stdin(fs::File::open(&input).unwrap()),
                root,
                &format!("{variant}-{case}"),
                30,
            );
            if singular {
                assert!(!run.status.success());
                assert!(run.stdout.is_empty());
                assert!(String::from_utf8_lossy(&run.stderr).contains("no finite unique solution"));
            } else {
                success(&run, "solve product");
                let expected = if extra.is_empty() { "64,63\n" } else { "64,63\n64\n" };
                assert_eq!(run.stdout, expected.as_bytes());
                assert!(run.stderr.is_empty());
            }
        }
    }
    complete(root);
}


#[test]
#[ignore = "explicit public CLI thin build with private products on both sides of a solve"]
fn public_thin_host_checks_sparse_normal_equations_and_fallback() {
    use std::process::Command;
    let directory = case_directory("thin-normal-equations-");
    let root = directory.path();
    let source = root.join("weights.mec");
    let config = thin_text_config(root);
    let output = root.join("weights");
    // A path admits a sequence of single-unknown pivots. Closing it into
    // an odd cycle needs ordinary elimination. An even cycle is singular.
    fs::write(
        &source,
        r#"+> text/*
+> number/format
+> @input := cli/stdin
+> @output := cli/stdout

rows := [pair | line <- lines(@input/text), pair<(string,string)> <- [split-once(line, ",")]]
labels := [label | (label, target) <- rows]
targets := [target | (label, target) <- rows]
same<[f64]> := labels' == labels
links<[f64]> := targets' == labels
a := same + links
unit<[f64]> := labels' == ["L0" "L1"]
t := a'
answer := (a ** t) \ (a ** unit)
error := t ** answer - unit
valid! := error · error < 0.000000001
@output/line <- format(2 * answer[1,1], 0) + "," + format(2 * answer[labels_length,1], 0)
@output/line <- format(2 * answer[1,2], 0) + "," + format(2 * answer[labels_length,2], 0)
"#,
    )
    .unwrap();
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &output),
            root,
            "build",
            300,
        ),
        "compile sparse normal equations",
    );
    for (case, n, cycle, expected) in [
        ("path", 40, false, Some("2,-2\n0,2\n")),
        ("odd", 41, true, Some("1,1\n1,-1\n")),
        ("even", 40, true, None),
    ] {
        let payload: String = (0..n)
            .map(|i| {
                let next = if cycle { (i + 1) % n } else { i + 1 };
                format!("L{i},L{next}\n")
            })
            .collect();
        let input = root.join("stdin");
        fs::write(&input, payload).unwrap();
        let run = bounded(
            Command::new(&output)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&input).unwrap()),
            root,
            case,
            30,
        );
        if let Some(expected) = expected {
            success(&run, case);
            assert_eq!(run.stdout, expected.as_bytes());
            assert!(run.stderr.is_empty());
        } else {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit public CLI thin build with runtime fold inputs"]
fn public_thin_host_runs_ordered_fold_and_returns_empty_seed() {
    use std::process::Command;

    let directory = case_directory("thin-sequence-fold-");
    let root = directory.path();
    let source = root.join("fold.mec");
    fs::write(
        &source,
        r#"+> text/lines
+> @input := cli/stdin
+> @output := cli/stdout
append-digit(n<u64>, digit<u64>) => <u64> := 10 * n + digit.
fold-digits(items<[u64]>, step<(u64, u64) => u64>) => <u64> := items_fold(9, step).
digits := [digit | digit<u64> <- lines(@input/text)]
answer := fold-digits(digits, append-digit)
@output/line <- answer<string>
"#,
    )
    .unwrap();
    let config = thin_text_config(root);
    let executable = root.join("fold");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin ordered fold",
    );
    for (case, input, expected) in [
        ("forward", "2\n3\n4\n", "9234\n"),
        ("reverse", "4\n3\n2\n", "9432\n"),
        ("empty", "", "9\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        success(&run, "run thin ordered fold");
        assert_eq!(run.stdout, expected.as_bytes(), "{case}");
        assert!(run.stderr.is_empty(), "{case}");
    }
    complete(root);
}


#[test]
#[ignore = "explicit public CLI thin build with enumeration, set matching and map replacement"]
fn public_thin_host_runs_ordered_enumeration_and_set_updates() {
    use std::process::Command;

    let directory = case_directory("thin-enumerate-set-update-");
    let root = directory.path();
    let source = root.join("collections.mec");
    fs::write(
        &source,
        r#"+> text/lines
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

<point> := <(u64,u64)>
<links> := <{point:{point}}>
ids := [id | id<u64> <- lines(@input/text)]
g<links> := {p: {q | q <- {(1u64,2u64)}, id > 0} | id <- ids, p := (id, id)}
key := (1u64,1u64)
prior := g{key}
new := g_replace(key, {(6u64,7u64), (8u64,9u64)})
after := new{key}
choose(values<{point}>, b<bool>) => out<{point}> :=
  out := b? | true => {(10u64,20u64)} | * => values.
selected<{point}> := (ids_length == 1)? | true => {(0u64,0u64)} | * => after.
first := (ids_length == 1, choose(prior, false))? | (true, {xy}) => xy.2 | * => 0u64.
second := ((6u64,7u64) ∈ after)? | true => 30u64 | * => 0u64.
@output/line <- first<string>
@output/line <- second<string>
third := ((6u64,7u64) ∈ selected)? | true => 30u64 | * => 0u64.
@output/line <- third<string>

graphemes := enumerate("é👩‍🚀é")
@output/line <- (sum([i | (i, glyph) <- graphemes, glyph == "é"]))<string>
positions := [10 * y + x | (y, row) <- enumerate(lines(@input/text)), (x, glyph) <- enumerate(row)]
@output/line <- (sum(positions))<string>
"#,
    )
    .unwrap();
    let config = thin_text_config(root);
    let executable = root.join("collections");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build thin enumeration and set updates",
    );
    for (case, input, expected) in [
        ("singleton", "1\n", "2\n30\n0\n4\n11\n"),
        ("multiple", "1\n2\n", "0\n30\n30\n4\n32\n"),
    ] {
        let stdin = root.join("stdin");
        fs::write(&stdin, input).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&stdin).unwrap()),
            root,
            case,
            30,
        );
        success(&run, "run thin enumeration and set updates");
        assert_eq!(run.stdout, expected.as_bytes(), "{case}");
        assert!(run.stderr.is_empty(), "{case}");
    }
    complete(root);
}


#[test]
#[ignore = "explicit thin CLI build for checked reads of a borrowed row"]
fn public_thin_host_keeps_bounds_checks_for_borrowed_rows() {
    use std::process::Command;

    let directory = case_directory("thin-borrowed-row-scan-");
    let root = directory.path();
    let source = root.join("scan.mec");
    fs::write(&source, r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

<words> := <[u64]:1,_>
compare-twice(pass<u64>, left<words>, right<words>, total<u64>) => count<u64> :=
  hits := [1 | (i,n) <- enumerate(right), left[i] > n]_length
  count := (pass == 0)?
    | true => total + hits
    | * => compare-twice(pass - 1, [n - 1 | n <- left], right, total + hits).

values := [n | n<u64> <- lines(@input/text)]
left := [n | n <- values, n >= 10]
right := [n | n <- values, n < 10]
count := compare-twice(1,left,right,0)
@output/line <- count<string>
"#).unwrap();
    let config = thin_text_config(root);
    let executable = root.join("scan");
    success(
        &bounded(&mut thin_text_build(root, &config, &source, &executable), root, "build", 300),
        "build a checked borrowed-row scan",
    );
    for (case, input, expected) in [
        ("empty", "", Some("0\n")),
        ("new-backing-row", "10\n9\n20\n5\n", Some("3\n")),
        ("missing-last-cell", "10\n3\n5\n", None),
    ] {
        let path = root.join("stdin");
        fs::write(&path, input).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&path).unwrap()),
            root,
            case,
            30,
        );
        if let Some(expected) = expected {
            success(&run, "run the borrowed-row scan");
            assert_eq!(run.stdout, expected.as_bytes(), "{case}");
            assert!(run.stderr.is_empty(), "{case}");
        } else {
            assert!(!run.status.success(), "{case}");
            assert!(run.stdout.is_empty(), "{case}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for a broadcast over runtime records"]
fn public_thin_host_partitions_pure_record_broadcasts() {
    let directory = case_directory("thin-record-broadcast-");
    let root = directory.path();
    let source = root.join("series.mec");
    let executable = root.join("series");
    fs::write(&source, r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout
  ns := [x | x<u64> <- split(@input/text)]
  <words> := <[u64]:1,_>
  pairs := [(v, i) | (i, v) <- enumerate(ns), i > 0]
  series(row<words>, x<u64>, n<u64>) => result<u64> :=
    ~next := row
    next[1] = row[1] + x
    result := (n == 0)? | true => next[1] | * => series(next, x, n - 1).
  calc(p<(u64,u64)>) => value<(u64,u64)> :=
    (v, i) := p
    valid! := v < 20
    blank := [n | n <- ns, n <= 10]
    r := series(blank, i, v)
    value := (i, r).
  results := calc(pairs)
  @output/line <- join([n<string> | (n,t) <- results], ",")
  @output/line <- join([n<string> | (t,n) <- results], ",")
"#).unwrap();
    let config = graph_search_config(root);
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build a broadcast with a private accumulator and a captured row",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    let symbol = b"mech_thin_flow_distribute";
    assert!(object.windows(symbol.len()).any(|window| window == symbol));
    let run = |input: &str, label: &str| {
        fs::write(root.join("stdin"), input).unwrap();
        bounded(
            std::process::Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(root.join("stdin")).unwrap()),
            root,
            label,
            30,
        )
    };
    // Each record supplies the step count and its absolute index. Every
    // private accumulator must start at the same captured first element.
    // Cover every remainder at full worker width, including equal stripes.
    for n in (1usize..=17).chain([257]) {
        let row: Vec<_> = (0..n).map(|i| (7 + 5 * i) % 11).collect();
        let input = row.iter().map(usize::to_string).collect::<Vec<_>>().join(" ");
        let first = (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
        let second = row.iter().enumerate()
            .map(|(i, v)| (row[0] + (i + 1) * (v + 1)).to_string())
            .collect::<Vec<_>>().join(",");
        let label = format!("records-{n}");
        let output = run(&input, &label);
        success(&output, &label);
        assert!(output.stderr.is_empty());
        assert_eq!(output.stdout, format!("{first}\n{second}\n").as_bytes());
    }
    // A failure in a late worker cannot publish a prefix of either line.
    let failure = run("1 8 3 0 2 1 2 20 5", "invalid");
    assert!(!failure.status.success());
    assert!(failure.stdout.is_empty());
    assert!(String::from_utf8_lossy(&failure.stderr).contains("integrity assertion failed"));
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for ordered tuple batches"]
fn public_thin_host_flushes_each_private_batch_of_records() {
    let directory = case_directory("thin-weighted-batches-");
    let root = directory.path();
    let source = root.join("links.mec");
    fs::write(&source, r#"+> text/*
+> graph/search/undirected-distances/*
+> stats/sum
+> @input := cli/stdin
+> @output := cli/stdout

values := [n | n<u64> <- lines(@input/text)]
<arcs> := <[(u64,u64,u64)]:1,_>
reweight(k<u64>, previous<arcs>) => result<arcs> :=
  nodes := values[1]
  edges<weighted-edges> := [(i, i + 1, k) | i <- 1..=nodes, i < nodes]
  charge := k == 2
  current<arcs> := [(a,b,w) | i <- 1..=nodes,
    selected := {a | (a,b,w) <- edges, a % 3 == i % 3} ∪ {b | (a,b,w) <- edges, b == i},
    d := distances(edges, nodes, i), segments := [(i,j,d[j] + sum([m | m <- 1..=j, charge, m % 2 == 1])) | j <- selected, j >= i], (a,b,w) <- segments]
  result := (k == 1)? | true => [previous current] | * => reweight(k - 1,current).
empty<arcs> := [(i,i,i) | i <- values, false]
rows := reweight(2,empty)
@output/line <- join([a<string> + "-" + b<string> + "=" + d<string> | (a,b,d) <- rows], ",")
"#).unwrap();
    let config = graph_search_config(root);
    let executable = root.join("links");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build batched distances on a chain",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    let symbol = b"mech_thin_flow_distribute";
    assert!(object.windows(symbol.len()).any(|window| window == symbol));

    // Empty output, serial fallback, one range per worker, uneven ranges,
    // and more records than fit in one worker's local staging buffer.
    for n in [1usize, 2, 7, 8, 9, 19, 56] {
        let mut expected = Vec::new();
        for weight in [2, 1] {
            for i in 1..=n {
                for j in (i..=n).step_by(3) {
                    if n > 1 && (j < n || j == i) {
                        let extra = if weight == 2 { j.div_ceil(2).pow(2) } else { 0 };
                        expected.push(format!("{i}-{j}={}", (j - i) * weight + extra));
                    }
                }
            }
        }
        fs::write(root.join("stdin"), format!("{n}\n")).unwrap();
        let label = format!("chain-{n}");
        let result = bounded(
            std::process::Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(root.join("stdin")).unwrap()),
            root,
            &label,
            30,
        );
        success(&result, &label);
        assert!(result.stderr.is_empty(), "{label}");
        assert_eq!(result.stdout, format!("{}\n", expected.join(",")).as_bytes(), "{label}");
    }
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for repeated weighted fixed points"]
fn public_thin_host_rechecks_relaxations_after_weight_and_topology_changes() {
    use std::process::Command;
    let directory = case_directory("thin-changing-edges-");
    let root = directory.path();
    let source = root.join("paths.mec");
    fs::write(&source, r#"+> text/*
+> graph/search/undirected-distances/*
+> @input := cli/stdin
+> @output := cli/stdout

values := [n | n<u64> <- lines(@input/text)]
batch(round<u64>, prior<[u64]:1,_>) => result<[u64]:1,_> :=
  g<weighted-edges> := [(values[i + 1],values[i + 2],values[i + 3]) | i <- 1..=values_length, i % 4 == 0, values[i] == round]
  paths := pair-distances(g,values[2],[1u64 2u64 3u64])
  single := distances(g,values[2],values[3])
  all := [prior paths single]
  result := (round == 1)? | true => all | * => batch(round - 1,all).

initial<[u64]:1,_> := [v | v <- values, v < 0]
out := batch(values[1],initial)
@output/line <- join([n<string> | n <- out],",")
"#).unwrap();
    let config = graph_search_config(root);
    let executable = root.join("paths");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build repeated pair and single-source distances",
    );
    // Input starts with round count, vertex count and source, followed by
    // (decreasing round, from, to, weight) records. Every round prints
    // pair distances in selection order and then the full distance row.
    let inf = u64::MAX / 2;
    let cases: &[(&str, &[u64], &[u64])] = &[
        // The first two edges reach 3 cheaply on pass one. The last
        // edge replaces that path on pass two, and must also lower 2.
        (
            "new-shortcut",
            &[
                2, 3, 1, 2, 1, 2, 1, 2, 2, 3, 1, 2, 1, 3, 7, 1, 1, 2, 9, 1, 2, 3, 4, 1, 1, 3, 2,
            ],
            &[1, 2, 1, 0, 1, 2, 6, 2, 4, 0, 6, 2],
        ),
        (
            "changed-order-empty-and-zero",
            &[3, 3, 3, 3, 2, 3, 2, 3, 1, 2, 1, 1, 3, 1, 0],
            &[
                1, 3, 2, 3, 2, 0, inf, inf, inf, inf, inf, 0, inf, 0, inf, 0, inf, 0,
            ],
        ),
        (
            "capped",
            &[1, 3, 2, 1, 1, 2, u64::MAX, 1, 2, 3, 1],
            &[inf, inf, 1, inf, 0, 1],
        ),
        (
            "invalid-later-endpoint",
            &[2, 3, 1, 2, 1, 2, 1, 1, 4, 2, 1],
            &[],
        ),
        ("invalid-source", &[1, 3, 0, 1, 1, 2, 1], &[]),
    ];
    for &(case, input, expected) in cases {
        let path = root.join("stdin");
        fs::write(
            &path,
            input.iter().map(|x| format!("{x}\n")).collect::<String>(),
        )
        .unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&path).unwrap()),
            root,
            case,
            30,
        );
        if expected.is_empty() {
            assert!(!run.status.success(), "{case}");
            assert!(run.stdout.is_empty(), "{case}");
        } else {
            success(&run, "run repeated distances");
            let row = expected
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",");
            assert_eq!(run.stdout, format!("{row}\n").as_bytes(), "{case}");
            assert!(run.stderr.is_empty(), "{case}");
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for fixed nested enumeration and checked squares"]
fn public_thin_host_preserves_indexed_tuple_products_and_checked_squares() {
    use std::process::Command;
    let directory = case_directory("thin-nested-pairs-");
    let root = directory.path();
    let source = root.join("pairs.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

values := [v | v<u64> <- lines(@input/text)]
side := values[1]
area := side ^ 2
pairs<[(u64,u64)]:1,_> := [(4,2) (9,5) (1,7)]
products := [(i,a,b) | i <- 1u64..=area, (k,(a,b)) <- enumerate(pairs), k != 2]
@output/line <- join([n<string> | (i,a,b) <- products, n := 100 * i + 10 * a + b],",")
"#,
    )
    .unwrap();
    let config = thin_text_config(root);
    let executable = root.join("pairs");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build filtered tuple products",
    );
    for side in [1u64, 7, 12, 1 << 32] {
        let path = root.join("stdin");
        fs::write(&path, format!("{side}\n")).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(&path).unwrap()),
            root,
            &format!("square-{side}"),
            30,
        );
        if let Some(square) = side.checked_pow(2) {
            success(&run, "run tuple products");
            let row = (1..=square)
                .flat_map(|i| [100 * i + 42, 100 * i + 17])
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",");
            assert_eq!(run.stdout, format!("{row}\n").as_bytes());
            assert!(run.stderr.is_empty());
        } else {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&run.stderr)
                    .to_lowercase()
                    .contains("arithmetic")
            );
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for ordered range work across repeated graph queries"]
fn public_thin_host_joins_independent_queries_in_source_order() {
    use std::process::Command;
    let directory = case_directory("thin-grouped-graphs-");
    let root = directory.path();
    let source = root.join("range.mec");
    fs::write(
        &source,
        r#"+> text/*
+> graph/search/undirected-distances/*
+> @input := cli/stdin
+> @output := cli/stdout

args := [n | n<u64> <- lines(@input/text)]
solve(pass<u64>, prior<[u64]:1,_>) => result<[u64]:1,_> :=
  paths := [d | j <- 1u64..=args[1],
    g<weighted-edges> := [(1u64,2u64,j) (2u64,args[2],pass) (1u64,3u64,pass + 2)],
    d <- pair-distances(g,args[3],[1u64 2u64 3u64])]
  combined := [prior paths]
  result := (pass == 1)? | true => combined | * => solve(pass - 1,combined).

initial := [v | v <- args, v < 0]
distances-out := solve(3,initial)
@output/line <- join([x<string> | x <- distances-out],",")
"#,
    )
    .unwrap();
    let config = graph_search_config(root);
    let executable = root.join("range");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build ordered graph batches",
    );
    for (count, endpoint) in [(1, 3), (7, 3), (8, 3), (11, 3), (36, 3), (36, 4)] {
        let path = root.join("stdin");
        fs::write(&path, format!("{count}\n{endpoint}\n3\n")).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(path).unwrap()),
            root,
            &format!("batch-{count}-{endpoint}"),
            30,
        );
        if endpoint == 4 {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
            continue;
        }
        success(&run, "run ordered graph batches");
        let expected = (1..=3)
            .rev()
            .flat_map(|pass| {
                (1..=count).flat_map(move |j| [j.min(2 * pass + 2), (j + pass).min(pass + 2), pass])
            })
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(run.stdout, format!("{expected}\n").as_bytes());
        assert!(run.stderr.is_empty());
    }
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for repeated selected distances with changing costs"]
fn public_thin_host_certifies_selected_paths_on_each_visit() {
    use std::process::Command;
    let directory = case_directory("thin-path-projection-");
    let root = directory.path();
    let source = root.join("paths.mec");
    fs::write(
        &source,
        r#"+> text/*
+> graph/search/undirected-distances/*
+> @input := cli/stdin
+> @output := cli/stdout

fields := [n | n<u64> <- lines(@input/text)]
width := fields[1]
nodes := fields[2]
terminals := [fields[3] fields[4] fields[5]]
fixed<weighted-edges> := [(fields[6],fields[7],fields[8]) | j <- 1u64..=1]
indices := [i | i <- 10u64..=fields_length, (i - 10) % 3 == 0, i <= fields[9] * 3 + 9]
initial := [fields[i] | i <- 10u64..=fields_length, i > fields[9] * 3 + 9]
reduce(depth<u64>, weights<[u64]:1,_>) => output<[u64]:1,_> :=
  output := (depth == 0)?
    | true => weights
    | * => reduce(depth - 1,[d | j <- 1u64..=width,
      variable<weighted-edges> := [(fields[i],fields[i + 1],w) | i <- indices, w := weights[fields[i + 2]], w < infinity],
      net<weighted-edges> := [variable fixed],
      d <- pair-distances(net,nodes,terminals)]).

answer := reduce(4,initial)
@output/line <- join([v<string> | v <- answer],",")
"#,
    )
    .unwrap();
    let executable = root.join("paths");
    let config = graph_search_config(root);
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build projected paths",
    );
    let cap = u64::MAX / 2;
    for (i, (terminal, link, key, seed, expected)) in [
        (4, 1, 2, [7, 6, 5], Some([7, 10, 9])),
        // The initial triangle is tight. On the second visit its direct
        // edge becomes more expensive than going through the first node.
        (4, 1, 1, [1, 2, 2], Some([1, 2, 3])),
        (4, 1, 2, [3, 2, cap], Some([3, 6, 9])),
        (
            4,
            1,
            2,
            [cap - 4, cap - 3, cap - 2],
            Some([cap - 4, cap, cap]),
        ),
        (4, u64::MAX, 2, [7, 6, 5], Some([7, cap, cap])),
        (4, 0, 2, [0, 0, 0], Some([0, 0, 0])),
        (5, 1, 2, [1, 2, 3], None),
        (4, 1, 100, [1, 2, 3], None),
    ]
    .into_iter()
    .enumerate()
    {
        let [a, b, c] = seed;
        let path = root.join("stdin");
        // Input describes the selected vertices, a fixed edge, three
        // weighted links and one row of starting costs per independent job.
        let header = format!("8\n4\n1\n2\n{terminal}\n3\n4\n{link}\n3\n");
        let edges = format!("1\n2\n1\n1\n3\n{key}\n2\n3\n3\n");
        let costs = format!("{a}\n{b}\n{c}\n").repeat(8);
        fs::write(&path, header + &edges + &costs).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(path).unwrap()),
            root,
            &format!("visit-{i}"),
            30,
        );
        if let Some(row) = expected {
            success(&run, "project selected paths");
            let text = row
                .repeat(8)
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",");
            assert_eq!(run.stdout, format!("{text}\n").as_bytes(), "{i}");
        } else {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for grapheme filtering and nested string map reads"]
fn public_thin_host_maps_and_indexes_graphemes_across_bitset_boundary() {
    use std::process::Command;
    let directory = case_directory("thin-grapheme-index-");
    let root = directory.path();
    let source = root.join("positions.mec");
    fs::write(
        &source,
        r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout
rows := lines(@input/text)
letters := [v | v <- rows[1]]
ids<{string:u64}> := {letter: i | (i,letter) <- enumerate(letters)}
flat<[u64]:1,_> := [ids{c} | j <- 2u64..=rows_length, c <- rows[j]]
seen := {j | (j,c) <- enumerate(rows[2]), c == "."}
hits := [i | i <- 1u64..=rows[2]_length, i ∈ seen]
@output/line <- join([i<string> | i <- flat],",") + "|" + join([i<string> | i <- hits],",")
"#,
    )
    .unwrap();
    let executable = root.join("positions");
    let config = thin_text_config(root);
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build indexed graphemes",
    );
    for (i, (alphabet, row, last)) in [
        ("a.", format!("{}.a..", "a".repeat(510)), ".a."),
        ("a.🍒", ".🍒.a".to_owned(), "🍒."),
        ("a.", "a.".to_owned(), "..x"),
    ]
    .into_iter()
    .enumerate()
    {
        let path = root.join("stdin");
        fs::write(&path, format!("{alphabet}\r\n{row}\r\n{last}\r\n")).unwrap();
        let run = bounded(
            Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(path).unwrap()),
            root,
            &format!("indexed-{i}"),
            30,
        );
        if last.contains('x') {
            assert!(!run.status.success());
            assert!(run.stdout.is_empty());
            continue;
        }
        success(&run, "map and filter graphemes");
        let values = row
            .chars()
            .chain(last.chars())
            .map(|c| (alphabet.chars().position(|key| key == c).unwrap() + 1).to_string())
            .collect::<Vec<_>>()
            .join(",");
        let positions = row
            .chars()
            .enumerate()
            .filter(|(_, c)| *c == '.')
            .map(|(i, _)| (i + 1).to_string())
            .collect::<Vec<_>>()
            .join(",");
        assert_eq!(run.stdout, format!("{values}|{positions}\n").as_bytes());
    }
    complete(root);
}

#[test]
#[ignore = "public thin AOT builds from source and serialized programs"]
fn public_thin_host_preserves_filtered_rows_across_control_flow() {
    use std::process::Command;

    let directory = case_directory("thin-filtered-rows-");
    let root = directory.path();
    let config = thin_text_config(root);
    let text = r#"+> text/*
+> map/*
+> @input := cli/stdin
+> @output := cli/stdout

rows := lines(@input/text)
fields<[f64?]> := rows[1]_replace(",", " ")_split
parsed := [x | x<f64> <- fields]
words<|name<string> marker<string>|> := [(word, "fixed") | word <- rows]
labels := [s | s <- keys(histogram((words.name,marker)<[string]>)), s != ""]
@output/line <- join(labels, "|")
field-count := fields_length
@output/line <- field-count<string>
parsed-count := parsed_length
@output/line <- parsed-count<string>
label-count := labels_length
@output/line <- label-count<string>
"#;
    let indices = r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

sum-items(items<[u64]>, i<u64>, total<u64>) => value<u64> :=
  next := total + items[i]
  value := (i == items_length)? | true => next | * => sum-items(items, i + 1, next).

rows := lines(@input/text)
numbers := [n | n<u64> <- rows]
positions := [i | (i, n) <- enumerate(numbers), n == 7]
elements := (positions_length == 0)? | true => numbers | * => positions.
answer := (elements_length == 0)? | true => 0u64 | * => sum-items(elements, 1, 0).
@output/line <- answer<string>
"#;
    let text_cases = [
        ("-1,+2\n\n-1,+2\né\n", "-1,+2|fixed|é\n2\n2\n3\n"),
        ("1,?,2.5e2\r\nlong-string\r\n", "1,?,2.5e2|fixed|long-string\n3\n2\n3\n"),
        ("\n\n", "fixed\n0\n0\n1\n"),
    ];
    // Cross several flush boundaries and exercise both arms of the
    // branch producing the row that is read by the final tail loop.
    let alternating = "7\n9\n".repeat(127);
    let positions = [
        ("", "0\n"),
        ("3\n4\n", "7\n"),
        ("7\n7\n8\n7\n7\n\n7\n", "18\n"),
        (alternating.as_str(), "16129\n"),
    ];
    // A second predicate prevents the presence-only projection. Both
    // lowerings must count malformed fields and work from bytecode too.
    let guarded = text.replace("x<f64> <- fields]", "x<f64> <- fields, x != 0]");
    let guarded_cases = [("0,-2,?,3\n", "0,-2,?,3|fixed\n4\n2\n2\n")];
    for (name, program, cases) in [
        ("fields", text, text_cases.as_slice()),
        ("guarded", guarded.as_str(), guarded_cases.as_slice()),
        ("indices", indices, positions.as_slice()),
    ] {
        let source = root.join(format!("{name}.mec"));
        let bytecode = root.join(format!("{name}.mecb"));
        fs::write(&source, program).unwrap();
        success(
            &bounded(&mut cli(root, &source, &bytecode, false), root, &format!("encode-{name}"), 120),
            "encode filtered rows",
        );
        for (variant, input) in [&source, &bytecode].into_iter().enumerate() {
            let executable = root.join(format!("{name}-{variant}"));
            success(
                &bounded(
                    &mut thin_text_build(root, &config, input, &executable),
                    root,
                    &format!("build-{name}-{variant}"),
                    300,
                ),
                "build filtered rows",
            );
            if name == "fields" || name == "guarded" {
                let object = fs::read(executable.with_extension("project").join("program.o")).unwrap();
                let projection = b"mech_thin_project_words".as_slice();
                let has_projection = object.windows(projection.len()).any(|s| s == projection);
                assert_eq!(has_projection, name == "fields");
                for symbol in [
                    b"mech_thin_flow_string_distinct_matrix".as_slice(),
                    b"mech_thin_text_row_nonempty".as_slice(),
                    if name == "fields" { projection } else { b"mech_thin_text_row_f64".as_slice() },
                ] {
                    assert!(
                        object.windows(symbol.len()).any(|bytes| bytes == symbol),
                        "missing {}", String::from_utf8_lossy(symbol)
                    );
                }
                let replace = b"mech_thin_flow_replace";
                assert!(!object.windows(replace.len()).any(|bytes| bytes == replace));
            }
            for (i, &(payload, expected)) in cases.iter().enumerate() {
                let stdin = root.join("stdin");
                fs::write(&stdin, payload).unwrap();
                let run = bounded(
                    Command::new(&executable)
                        .env_clear()
                        .current_dir(root)
                        .stdin(fs::File::open(&stdin).unwrap()),
                    root,
                    &format!("run-{name}-{variant}-{i}"),
                    30,
                );
                success(&run, "run filtered rows");
                assert_eq!(run.stdout, expected.as_bytes());
                assert!(run.stderr.is_empty());
            }
        }
    }
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for dynamic products"]
fn public_thin_host_batches_dependent_filtered_ranges() {
    let directory = case_directory("thin-nested-ranges-");
    let root = directory.path();
    let source = root.join("pairs.mec");
    fs::write(&source, r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

n := (@input/text)_length
pairs := [(i, j, i * j) | i <- 1..=n, j <- 1..=i, j % 3 != 1]
@output/line <- join([a<string> + "-" + b<string> + "=" + c<string> | (a,b,c) <- pairs], ",")
"#).unwrap();
    let config = graph_search_config(root);
    let executable = root.join("pairs");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build filtered products of ranges",
    );
    // Changing inner bounds and filters must preserve source order. A
    // three-word record does not divide the staging allocation evenly.
    for n in [1usize, 2, 4, 6, 7, 8, 9, 15, 23, 46] {
        let expected: Vec<_> = (1..=n)
            .flat_map(|i| (1..=i).filter(|j| j % 3 != 1).map(move |j| format!("{i}-{j}={}", i*j)))
            .collect();
        fs::write(root.join("stdin"), "a".repeat(n)).unwrap();
        let label = format!("ranges-{n}");
        let result = bounded(
            std::process::Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(root.join("stdin")).unwrap()),
            root,
            &label,
            30,
        );
        success(&result, &label);
        assert!(result.stderr.is_empty(), "{label}");
        assert_eq!(result.stdout, format!("{}\n", expected.join(",")).as_bytes(), "{label}");
    }
    complete(root);
}

#[test]
#[ignore = "explicit thin CLI build for bulk and filtered row appends"]
fn public_thin_host_appends_only_unmodified_inner_rows() {
    let directory = case_directory("thin-flat-map-");
    let root = directory.path();
    let source = root.join("flatten.mec");
    fs::write(&source, r#"+> text/*
+> @input := cli/stdin
+> @output := cli/stdout

inputs := [n | n<u64> <- lines(@input/text)]
flat := [v | n <- inputs, row := [i | i <- 1..=n, i < n], v <- row]
odd := [v | n <- inputs, row := [i | i <- 1..=n, i < n], v <- row, v % 2 == 1]
@output/line <- join([x<string> | x <- flat], ",")
@output/line <- join([x<string> | x <- odd], ",")
"#).unwrap();
    let config = graph_search_config(root);
    let executable = root.join("flatten");
    success(
        &bounded(
            &mut thin_text_build(root, &config, &source, &executable),
            root,
            "build",
            300,
        ),
        "build flat map and filtered flat map",
    );
    let object = fs::read(project(&executable).join("program.o")).unwrap();
    let symbol = b"mech_thin_flow_push_lanes";
    assert!(object.windows(symbol.len()).any(|window| window == symbol));

    // Repeated rows, empty inner rows and filtered elements must keep
    // their original positions. A long final row forces the output to grow.
    for (case, sizes) in [vec![], vec![1], vec![2], vec![10, 1, 3, 1, 2], vec![23, 500, 2, 1024]]
        .into_iter().enumerate()
    {
        let values: Vec<usize> = sizes.iter().flat_map(|&n| 1..n).collect();
        let flat = values.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
        let odd = values.iter().filter(|&&v| v % 2 == 1).map(usize::to_string).collect::<Vec<_>>().join(",");
        let stdin = sizes.iter().map(|n| format!("{n}\n")).collect::<String>();
        fs::write(root.join("stdin"), stdin).unwrap();
        let label = format!("flat-{case}");
        let result = bounded(
            std::process::Command::new(&executable)
                .env_clear()
                .current_dir(root)
                .stdin(fs::File::open(root.join("stdin")).unwrap()),
            root,
            &label,
            30,
        );
        success(&result, &label);
        assert!(result.stderr.is_empty(), "{label}");
        assert_eq!(result.stdout, format!("{flat}\n{odd}\n").as_bytes(), "{label}");
    }
    complete(root);
}
