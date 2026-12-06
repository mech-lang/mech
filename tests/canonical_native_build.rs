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
pairs := [(a, b) | (left, right) <- rows, a := parse-u64(left), token <- split(replace(right, ";", " ")), b := parse-u64(token)]

neighbors(key<u64>) => found<{u64}> :=
  found := {b | (a, b) <- pairs, a == key} ∪ {a | (a, b) <- pairs, b == key}.

labels := {parse-u64(left) | (left, right) <- rows} ∪ {b | (a, b) <- pairs}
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
        if case == "invalid-utf8" {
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
#[ignore = "explicit public CLI build and managed packed grid qualification; no timings"]
fn public_managed_host_packs_axis_aligned_grids_with_unlimited_work() {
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
    for (label, grid, answer, word_tests) in [
        ("square", "xx\nxx", "1\n", 1),
        ("rotated-only", ".x\nx.x\n.x", "0\n", 3),
        ("unicode", "éxx\r\n👩‍🚀xx", "1\n", 1),
        ("carry", wide.as_str(), "1\n", 1),
    ] {
        fs::write(&input, grid).unwrap();
        let report = root.join(format!("packed-{label}.json"));
        let run = bounded(
            &mut invoke(&executable, &unlimited_path, &report, &input),
            root,
            label,
            30,
        );
        success(&run, "run managed packed grid");
        assert_eq!(run.stdout, answer.as_bytes());
        assert!(run.stderr.is_empty());
        let receipt: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
        assert_eq!(receipt["native_packed_grid_word_tests"], word_tests);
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
    assert!(receipt["native_packed_grid_word_tests"].is_null());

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
