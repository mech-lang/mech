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
input_count := lines_length
text := text/join(lines, "/") + "*"
words := [entries{grapheme} | grapheme <- text]
n := words_length
changes := [i | i <- 1u64..=n, i > 1u64, words[i] <= words[i - 1u64]]_length
last := words[-1]
letters := text_length
fixed := [1u64 2u64 3u64]_length
@output/line <- changes<string>
@output/line <- last<string>
@output/line <- input_count<string>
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
