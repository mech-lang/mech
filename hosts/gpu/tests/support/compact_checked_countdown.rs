//! Checked Tail witnesses from ordinary source and decoded bytecode.
use super::{
    compact_checked_collections::{emit, limits, names, prepared},
    compact_linked_host::{Host, check_retained, digest},
};
use mech_engine::{
    ProgramArtifact, encode_program_artifact_bytecode_v1,
    native_artifact::{
        NativeIterationAction as Action, NativeMatchAction as Scalar, NativeScalarOp,
        lower_native_program_artifact_with_definition_table_limit,
    },
};
use mech_gpu::native_artifact::{
    NativeCompilationReport, NativeCompileError, NativeCompilerConfiguration,
    emit_checked_compact_library_object,
};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

const DIRECT: &str = r#"+> sequence
walk(data<[u64]>, remaining<u64>, total<u64>) => (out<u64>) :=
  row := [x | x <- data, x >= remaining]
  n := sequence/length(row)
  first := ((n == 0u64)? | true => 0u64 | false => row[1u64])
  next := total + n + first
  out := ((remaining == 0u64)? | true => next | false => walk(data, remaining - 1u64, next)).
walk(input<[u64]>, remaining<u64>, 0u64)
"#;

const CONDITIONAL: &str = r#"+> sequence
walk(data<[u64]>, remaining<u64>, total<u64>, improve<bool>) => (out<u64>) :=
  row := [x | x <- data, x != 0u64]
  n := sequence/length(row)
  delta := ((n == 0u64)? | true => 0u64 | false => row[1u64])
  sum := total + delta
  improving := improve && (remaining != 0u64)
  passes := (improving? | true => remaining - 1u64 | false => remaining)
  out := ((improving && (passes != 0u64))?
    | true => walk(data, passes, sum, improve)
    | false => sum).
walk(input<[u64]>, remaining<u64>, 0u64, improve<bool>)
"#;

const CONTINUING: &str = r#"+> sequence
add-rows(data<[u32]>, total<u64>) => (out<u64>) :=
  row := [sequence/length([y | y <- data, y != 0u32]) | x <- data, x != 0u32]
  n := sequence/length(row)
  first := ((n == 0u64)? | true => 0u64 | false => row[1u64])
  out := total + n + first.
walk(data<[u32]>, remaining<u64>, total<u64>) => (out<u64>) :=
  out := ((remaining == 0u64)?
    | true => total
    | false => walk(data, remaining - 1u64, add-rows(data, total))).
data := input<[u32]>
walk(data, sequence/length(data), 0u64)
"#;

const LITERAL: &str = r#"+> sequence
walk(data<[u16]>, remaining<u64>, stop<bool>) => (out<u64>) :=
  row := [x | x <- data]
  n := sequence/length(row)
  next := remaining - 1u64
  out := (stop? | true => n | false => walk(data, next, stop)).
walk(input<[u16]>, 1u64, stop<bool>)
"#;

const DATA_CONTROLLED: &str = r#"+> sequence
walk(xs<[u16]>, remaining<u64>, total<u64>) => (out<u64>) :=
  row := [x | x <- xs, x != 0u16]
  n := sequence/length(row)
  sum := total + n
  nonempty := n != 0u64
  next := (nonempty? | true => remaining - 1u64 | false => remaining)
  out := ((nonempty && (next != 0u64))? | true => walk(xs, next, sum) | false => sum).
walk(input<[u16]>, 2u64, 0u64)
"#;
const DATA_LENGTH: &str = r#"+> sequence
walk(xs<[u16]>, remaining<u64>, total<u64>) => (out<u64>) :=
  row := [x | x <- xs, x != 0u16]
  n := sequence/length(row)
  sum := total + n
  nonempty := n != 0u64
  next := (nonempty? | true => remaining - 1u64 | false => remaining)
  out := ((nonempty && (next != 0u64))? | true => walk(xs, next, sum) | false => sum).
walk(input<[u16]>, sequence/length(seed<[u16]>), 0u64)
"#;
const ADDITION: &str = r#"+> sequence
walk(xs<[u64]>, remaining<u64>, total<u64>) => (out<u64>) :=
  row := [x + remaining | x <- xs]
  n := sequence/length(row)
  first := ((n == 0u64)? | true => 0u64 | false => row[1u64])
  sum := total + first
  out := ((remaining == 0u64)? | true => sum | false => walk(xs, remaining - 1u64, sum)).
walk(input<[u64]>, remaining<u64>, 0u64)
"#;

const PROGRAMS: [(&str, &str); 7] = [
    ("countdown_direct", DIRECT),
    ("countdown_conditional", CONDITIONAL),
    ("countdown_continuing", CONTINUING),
    ("countdown_literal", LITERAL),
    ("countdown_data", DATA_CONTROLLED),
    ("countdown_data_length", DATA_LENGTH),
    ("countdown_addition", ADDITION),
];
const MAP: &str = "[value + 1u64 | value <- input<[u64]>]\n";

fn checked(
    name: &str,
    artifact: &ProgramArtifact,
    report: Option<&mut NativeCompilationReport>,
) -> mech_gpu::native_artifact::CheckedCompactObject {
    emit(artifact, name, report).unwrap_or_else(|err| panic!("{name}: {err}"))
}

#[test]
fn emits_checked_countdown_composition_from_source_and_bytecode() {
    for (name, source) in PROGRAMS {
        let [source, decoded] = prepared(name, source);
        let source = checked(name, &source, None);
        let decoded = checked(name, &decoded, None);
        assert_eq!(source.object_bytes(), decoded.object_bytes(), "{name}");
        for object in [&source, &decoded] {
            assert_eq!(object.contract().format_version(), 7);
            assert_eq!(object.contract().work_policy_version(), 7);
        }
    }
}

#[test]
fn refuses_uncertified_countdown_and_changing_loans() {
    let unchanged = CONDITIONAL.replace("improving && (passes != 0u64)", "passes != 0u64");
    let wrapping = DIRECT
        .replace("+> sequence", "+> sequence\n+> bits")
        .replace("remaining - 1u64", "bits/wrapping-sub(remaining, 1u64)");
    let changed_loan = DIRECT
        .replace(
            "remaining<u64>, total<u64>",
            "backup<[u64]>, remaining<u64>, total<u64>",
        )
        .replace("walk(data, remaining", "walk(backup, data, remaining")
        .replace(
            "walk(input<[u64]>, remaining",
            "walk(input<[u64]>, backup<[u64]>, remaining",
        );
    let private_alias = DIRECT
        .replace(
            "remaining<u64>, total<u64>",
            "saved<[u64]>, remaining<u64>, total<u64>",
        )
        .replace("true => next", "true => next + sequence/length(saved)")
        .replace("walk(data, remaining", "walk(data, row, remaining")
        .replace(
            "walk(input<[u64]>, remaining",
            "walk(input<[u64]>, sequence/with-capacity(0u64, 0u64), remaining",
        );
    // Opening a row at the recursive argument pack must retain the
    // source owner, including through an intermediate binding.
    let copied_alias = private_alias
        .replace("  n := sequence/length(row)", "  held := row\n  n := sequence/length(held)")
        .replace("walk(data, row, remaining", "walk(data, held, remaining");
    for (case, source, refusal) in [
        ("unchanged", unchanged, "decrements exactly once"),
        ("wrapping", wrapping, "decrements exactly once"),
        ("changed-loan", changed_loan, "changes across the latch"),
        (
            "private-alias",
            private_alias,
            "private child descriptor crosses the Tail boundary",
        ),
        (
            "copied-private-alias",
            copied_alias,
            "private child descriptor crosses the Tail boundary",
        ),
    ] {
        for artifact in prepared("refused_countdown", &source) {
            let result = emit(&artifact, "refused_countdown", None);
            assert!(
                matches!(&result, Err(NativeCompileError::InvalidPlan { reason, .. }) if reason.contains(refusal)),
                "{case} expected {refusal:?}, got {:?}",
                result.err()
            );
        }
    }
}

const MULTIPLE_TAILS: &str = r#"+> sequence
scan(xs<[u8]>, remaining<u64>, total<u64>) => (out<u64>) :=
  row := [x | x <- xs, x != 0u8]
  n := total + sequence/length(row)
  out := ((remaining == 0u64)? | true => n | false => scan(xs, remaining - 1u64, n)).
a := scan(input<[u8]>, 2u64, 0u64)
b := scan(output<[u8]>, 1u64, 0u64)
[7u8 | x <- 0u64..(a + b)]
"#;

#[test]
fn linked_library_composes_multiple_checked_tails() {
    assert_eq!(MULTIPLE_TAILS.len(), 325);
    assert_eq!(
        digest(MULTIPLE_TAILS.as_bytes()),
        "d6e8ee6f88c7af2b5c0fba62d4a0e6c1f10ff5aed2ffee1e7e896b811313575b"
    );
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    let driver = include_str!("compact_checked_tail_scans_driver.rs");
    let mut host = Host::new(
        "checked-tail-scans",
        driver,
        r#"fn main() {
        println!("cargo:rerun-if-changed=program.o");
        println!("cargo:rustc-link-arg={}", std::fs::canonicalize("program.o").unwrap().display());
    }"#,
    );
    host.library_transport();
    fs::write(
        host.project().join("src/compact_backing_probe.rs"),
        include_str!("compact_backing_probe.rs"),
    )
    .unwrap();
    let variant = MULTIPLE_TAILS
        .replace("2u64", "1u64")
        .replace("[7u8", "[9u8")
        .replace("scan(", "tally(")
        .replace("remaining", "pending")
        .replace("total", "count");
    for (source, general) in [(MULTIPLE_TAILS, false), (variant.as_str(), true)] {
        let mut original = None;
        for (form, artifact) in ["source", "bytecode"]
            .into_iter()
            .zip(prepared("multiple_tails", source))
        {
            let mut report = NativeCompilationReport::default();
            let object = emit_checked_compact_library_object(
                &artifact,
                &catalog,
                &config,
                limits(&artifact),
                "multiple_tails",
                Some(&mut report),
            )
            .unwrap();
            let raw = object.object_bytes();
            assert_eq!(object.contract().format_version(), 8);
            assert_eq!(object.contract().work_policy_version(), 8);
            if let Some(previous) = &original {
                assert_eq!(raw, previous);
            } else {
                original = Some(raw.to_vec());
            }
            let plan = lower_native_program_artifact_with_definition_table_limit(
                &artifact,
                &catalog,
                limits(&artifact).max_definition_table_bytes,
            )
            .unwrap();
            let (range, block) = plan
                .blocks()
                .iter()
                .enumerate()
                .find(|(_, b)| matches!(b.action(), Action::PrepareU64Range { .. }))
                .unwrap();
            let Action::PrepareU64Range { iteration } = block.action() else {
                unreachable!()
            };
            let mech_engine::native_artifact::NativeControlLoop::Collection(cursor) =
                &plan.iterations()[*iteration as usize]
            else {
                unreachable!()
            };
            let push = plan.collections()[cursor.collection() as usize].push();
            println!(
                "scan-object form={form} general={general} sha256={} range={range} origin={:?}",
                digest(raw),
                block.origin()
            );
            let details = report.json(&Value::Null);
            let selected = &details["object_attempts"]
                .as_array()
                .unwrap()
                .last()
                .unwrap()["checked_resources"];
            println!("scan-proof {selected}");
            let (contract, words) = contract_words(raw, artifact.inputs().len(), b"MCCTRT08");
            let first_port = names(&artifact)
                .iter()
                .position(|name| name == "input")
                .unwrap();
            println!("scan-contract form={form} sha256={}", digest(contract));
            fs::write(host.project().join("program.o"), raw).unwrap();
            if let Some(destination) = std::env::var_os("MECH_TEST_COMPACT_SCAN_EXPORT") {
                let destination = PathBuf::from(destination)
                    .join(if general { "generality" } else { "pinned" })
                    .join(form);
                fs::create_dir_all(&destination).unwrap();
                fs::write(destination.join("program.o"), raw).unwrap();
                fs::write(
                    destination.join("program.mbc"),
                    encode_program_artifact_bytecode_v1(&artifact).unwrap(),
                )
                .unwrap();
                fs::write(
                    destination.join("report.json"),
                    serde_json::to_vec_pretty(selected).unwrap(),
                )
                .unwrap();
            }
            host.write_driver_with_constants(driver, &format!(
                "const CONTRACT: &[u64] = &{words:?}; const FIRST: usize = {first_port}; const RANGE: u64 = {range}; const PUSH: u64 = {push}; const GENERAL: bool = {general};"
            ));
            host.run(form);
        }
    }
}

#[test]
fn rejects_uncertified_scan_rank_and_accumulator() {
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    let first = MULTIPLE_TAILS.find("a :=").unwrap();
    let second = MULTIPLE_TAILS.find("b :=").unwrap();
    let definition = &MULTIPLE_TAILS[..first];
    let alternate = |from: &str, to: &str| {
        format!(
            "{}{}{}{}",
            definition,
            definition
                .replace("scan(", "again(")
                .replace(from, to)
                .trim_start_matches("+> sequence\n"),
            &MULTIPLE_TAILS[first..second],
            MULTIPLE_TAILS[second..].replace("scan(", "again(")
        )
    };
    let tuple_result = alternate("out<u64>", "out<(u64,u64)>")
        .replace(
            "| true => n | false => again",
            "| true => (n, 100u64) | false => again",
        )
        .replace("b := again", "(discarded, b) := again");
    for (source, reason) in [
        (
            alternate("remaining - 1u64", "remaining"),
            "decrements exactly once",
        ),
        (
            alternate(
                "total + sequence/length(row)",
                "total + total + sequence/length(row)",
            ),
            "accumulator must add",
        ),
        (tuple_result, "must return a scalar U64 total"),
    ] {
        for artifact in prepared("invalid_scans", &source) {
            let result = emit_checked_compact_library_object(
                &artifact,
                &catalog,
                &config,
                limits(&artifact),
                "invalid_scans",
                None,
            );
            assert!(
                matches!(&result, Err(NativeCompileError::InvalidPlan { reason: actual,.. }) if actual.contains(reason)),
                "{:?}",
                result.err()
            );
        }
    }
}

/// The work terms are from the emitted contract, while visits and maximum
/// private payloads are calculated from each witness's independent fixture.
fn schedule(name: &str, artifact: &ProgramArtifact, words: &[u64], out: &mut String) {
    let ports = names(artifact);
    let args = |fields: &[(&str, &str)]| {
        ports
            .iter()
            .map(|role| {
                fields
                    .iter()
                    .find(|(name, _)| name == role)
                    .expect("witness port")
                    .1
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let explicit = |data, rank| [("input", data), ("remaining", rank)];
    let mut normal = |inputs: &[(&str, &str)], expected, visits, payloads: &[(u64, u64)]| {
        out.push_str(&format!(
            "normal(bind!(mech_compact_{name}_v1), {name:?}, &[{}], {expected}, {visits}, &{payloads:?}, &{words:?});\n",
            args(inputs),
        ));
    };
    match name {
        "countdown_direct" => {
            normal(
                &explicit("CompactInput::u64_row(&[7, 2])", "CompactInput::u64(2)"),
                27,
                9,
                &[(8, 16)],
            );
            normal(
                &explicit("CompactInput::u64_row(&[])", "CompactInput::u64(2)"),
                0,
                3,
                &[(8, 0)],
            );
            normal(
                &explicit("CompactInput::u64_row(&[7, 2])", "CompactInput::u64(0)"),
                9,
                3,
                &[(8, 16)],
            );
            out.push_str(&format!(
                "preflight_overflow(bind!(mech_compact_{name}_v1), &[{}]);\n",
                args(&explicit(
                    "CompactInput::u64_row(&[7, 2])",
                    "CompactInput::u64(u64::MAX)"
                )),
            ));
        }
        "countdown_conditional" => {
            for (improve, expected) in [
                ("CompactInput::bool(true)", 12),
                ("CompactInput::bool(false)", 4),
            ] {
                normal(
                    &[
                        ("input", "CompactInput::u64_row(&[0, 4, 5])"),
                        ("remaining", "CompactInput::u64(3)"),
                        ("improve", improve),
                    ],
                    expected,
                    16,
                    &[(8, 24)],
                );
            }
        }
        "countdown_continuing" => {
            normal(
                &[("input", "CompactInput::u32_row(&[1, 2])")],
                8,
                21,
                &[(4, 8), (8, 16)],
            );
            normal(
                &[("input", "CompactInput::u32_row(&[])")],
                0,
                1,
                &[(4, 0), (8, 0)],
            );
        }
        "countdown_literal" => {
            normal(
                &[
                    ("input", "CompactInput::u16_row(&[1, 2])"),
                    ("stop", "CompactInput::bool(true)"),
                ],
                2,
                6,
                &[(2, 4)],
            );
        }
        "countdown_data" => {
            normal(
                &[("input", "CompactInput::u16_row(&[1, 0])")],
                2,
                9,
                &[(2, 4)],
            );
            normal(&[("input", "CompactInput::u16_row(&[0])")], 0, 6, &[(2, 2)]);
        }
        "countdown_data_length" => {
            for (data, seed, expected, visits, payload) in [
                ("&[1, 0]", "&[8, 9]", 2, 9, 4),
                ("&[0]", "&[8, 9]", 0, 6, 2),
                ("&[0]", "&[]", 0, 2, 2),
            ] {
                let data = format!("CompactInput::u16_row({data})");
                let seed = format!("CompactInput::u16_row({seed})");
                normal(
                    &[("input", &data), ("seed", &seed)],
                    expected,
                    visits,
                    &[(2, payload)],
                );
            }
        }
        "countdown_addition" => {
            for (rank, expected, visits) in [
                ("CompactInput::u64(2)", 9, 9),
                ("CompactInput::u64(1)", 5, 6),
                ("CompactInput::u64(0)", 2, 3),
            ] {
                normal(
                    &explicit("CompactInput::u64_row(&[2, 3])", rank),
                    expected,
                    visits,
                    &[(8, 16)],
                );
            }
        }
        _ => unreachable!(),
    }
    if matches!(
        name,
        "countdown_direct" | "countdown_literal" | "countdown_data_length" | "countdown_addition"
    ) {
        let plan = lower_native_program_artifact_with_definition_table_limit(
            artifact,
            &mech_stdlib::source_catalog(),
            limits(artifact).max_definition_table_bytes,
        )
        .unwrap();
        let (site, block) = plan
            .blocks()
            .iter()
            .enumerate()
            .find(|(_, b)| match b.action() {
                Action::CollectionPush { .. } => name == "countdown_direct",
                Action::Scalar(Scalar::Primitive {
                    op: NativeScalarOp::U64Sub,
                    ..
                }) => matches!(name, "countdown_literal" | "countdown_data_length"),
                Action::Scalar(Scalar::Primitive {
                    op: NativeScalarOp::U64Add,
                    ..
                }) => {
                    name == "countdown_addition"
                        && b.iteration().is_some_and(|id| {
                            matches!(
                                plan.iterations()[id as usize],
                                mech_engine::native_artifact::NativeControlLoop::Tail(_)
                            )
                        })
                }
                _ => false,
            })
            .unwrap();
        println!(
            "countdown-origin program={name} site={site} source={:?}",
            block.origin()
        );
        if name == "countdown_direct" {
            out.push_str(&format!(
                "later_denial(bind!(mech_compact_{name}_v1), &[{}], {site}, &{words:?});\n",
                args(&explicit(
                    "CompactInput::u64_row(&[0, 1, 2, 3, 4])",
                    "CompactInput::u64(4)"
                )),
            ));
        } else if name == "countdown_addition" {
            out.push_str(&format!(
                "later_addition_overflow(bind!(mech_compact_{name}_v1), &[{}], &[{}], {site}, &{words:?});\n",
                args(&explicit("CompactInput::u64_row(&[1 << 63])", "CompactInput::u64(1)")),
                args(&explicit("CompactInput::u64_row(&[2, 3])", "CompactInput::u64(1)")),
            ));
        } else {
            let (inputs, visits, payload): (&[(&str, &str)], _, _) = if name == "countdown_literal"
            {
                (
                    &[
                        ("input", "CompactInput::u16_row(&[1, 2])"),
                        ("stop", "CompactInput::bool(false)"),
                    ],
                    6,
                    4,
                )
            } else {
                (
                    &[
                        ("input", "CompactInput::u16_row(&[1])"),
                        ("seed", "CompactInput::u16_row(&[])"),
                    ],
                    2,
                    2,
                )
            };
            out.push_str(&format!(
                "arithmetic_underflow(bind!(mech_compact_{name}_v1), &[{}], {site}, {visits}, {payload}, &{words:?});\n",
                args(inputs),
            ));
        }
    }
}

#[test]
fn linked_checked_countdown_preserves_work_and_private_ownership() {
    let retained =
        std::env::var_os("MECH_TEST_COMPACT_PARENT_COUNTDOWN_OBJECTS").map(PathBuf::from);
    let programs = if retained.is_some() {
        &PROGRAMS[..4]
    } else {
        &PROGRAMS[..]
    };
    let mut modules: Vec<_> = programs.iter().map(|&(name, _)| name).collect();
    modules.push("map64");
    let link = format!(
        r#"fn main() {{
            for name in {modules:?} {{
                let path = std::path::PathBuf::from(format!("{{name}}.o"));
                println!("cargo:rerun-if-changed={{}}",path.display());
                println!("cargo:rustc-link-arg={{}}",path.canonicalize().unwrap().display());
            }}
        }}"#
    );
    let driver = include_str!("compact_checked_countdown_driver.rs");
    let mut host = Host::new("checked-countdown", driver, &link);
    fs::write(
        host.project().join("src/compact_backing_probe.rs"),
        include_str!("compact_backing_probe.rs"),
    )
    .unwrap();

    let linked: Vec<_> = programs
        .iter()
        .map(|&(name, source)| (name, prepared(name, source)))
        .collect();
    let row = prepared("map64", MAP);
    let mut originals = std::collections::BTreeMap::new();
    for (index, form) in ["source", "bytecode"].into_iter().enumerate() {
        let destination = std::env::var_os("MECH_TEST_COMPACT_COUNTDOWN_EXPORT")
            .map(|path| PathBuf::from(path).join(form));
        if let Some(dir) = &destination {
            fs::create_dir_all(dir).unwrap();
        }
        if let Some(retained) =
            std::env::var_os("MECH_TEST_COMPACT_PARENT_TYPED_COLLECTION_OBJECTS")
        {
            let dir = PathBuf::from(retained).join(form);
            check_retained(&dir, ["map64.o".into()]);
            fs::copy(dir.join("map64.o"), host.project().join("map64.o")).unwrap();
        } else {
            let map = checked("map64", &row[index], None);
            assert_eq!(map.contract().format_version(), 5);
            fs::write(host.project().join("map64.o"), map.object_bytes()).unwrap();
        }
        let mut cases = String::from("fn linked_cases() {\n");
        for (name, pair) in &linked {
            let artifact = &pair[index];
            if let Some(root) = &retained {
                let base = root.join(form).join(name);
                let raw = fs::read(base.with_extension("o")).unwrap();
                let bytecode = fs::read(base.with_extension("mbc")).unwrap();
                let receipt: Value =
                    serde_json::from_slice(&fs::read(base.with_extension("json")).unwrap())
                        .unwrap();
                assert_eq!(receipt["object"].as_str(), Some(digest(&raw).as_str()));
                assert_eq!(
                    receipt["bytecode"].as_str(),
                    Some(digest(&bytecode).as_str())
                );
                assert_eq!(
                    bytecode,
                    encode_program_artifact_bytecode_v1(artifact).unwrap()
                );
                let (contract, words) = contract_work(&raw, artifact.inputs().len());
                assert_eq!(
                    receipt["contract"].as_str(),
                    Some(digest(contract).as_str())
                );
                println!(
                    "countdown-retained form={form} program={name} sha256={}",
                    digest(&raw)
                );
                schedule(name, artifact, &words, &mut cases);
                fs::write(host.project().join(format!("{name}.o")), raw).unwrap();
                continue;
            }
            let mut report = NativeCompilationReport::default();
            let object = checked(name, artifact, Some(&mut report));
            assert_eq!(
                (
                    object.contract().format_version(),
                    object.contract().work_policy_version()
                ),
                (7, 7)
            );
            let raw = object.object_bytes();
            let bytecode = encode_program_artifact_bytecode_v1(artifact).unwrap();
            let (contract, words) = contract_work(raw, object.contract().input_count());
            let details = report.json(&Value::Null);
            let attempt = details["object_attempts"]
                .as_array()
                .unwrap()
                .last()
                .unwrap();
            let facts = json!({
                "program":name, "object":digest(raw), "bytecode":digest(&bytecode),
                "contract":digest(contract),
                "countdown":attempt["checked_resources"]["countdown"],
                "collection_composition":attempt["checked_resources"]["collection_composition"],
                "selected":attempt["checked_resources"],
            });
            println!("countdown-emitted form={form} {facts}");
            if index == 0 {
                originals.insert(name, (raw.to_vec(), bytecode.clone(), facts.clone()));
            } else {
                assert_eq!(
                    originals[name],
                    (raw.to_vec(), bytecode.clone(), facts.clone())
                );
            }
            schedule(name, artifact, &words, &mut cases);
            fs::write(host.project().join(format!("{name}.o")), raw).unwrap();
            if let Some(dir) = &destination {
                for (ext, bytes) in [
                    ("o", raw),
                    ("mbc", bytecode.as_slice()),
                    (
                        "json",
                        serde_json::to_vec_pretty(&facts).unwrap().as_slice(),
                    ),
                ] {
                    fs::write(dir.join(format!("{name}.{ext}")), bytes).unwrap();
                }
            }
        }
        cases.push_str("}\n");
        host.write_driver_with_constants(driver, &cases);
        host.run(form);
    }
}
fn contract_work(raw: &[u8], inputs: usize) -> (&[u8], Vec<u64>) {
    let (contract, words) = contract_words(raw, inputs, b"MCCTRT07");
    let read = |i| u64::from_le_bytes(contract[i..i + 8].try_into().unwrap());
    assert_eq!(
        (read(152), read(176), read(184), read(192)),
        (u64::MAX, 0, u64::MAX, 4)
    );
    (contract, words)
}

fn contract_words<'a>(raw: &'a [u8], inputs: usize, magic: &[u8; 8]) -> (&'a [u8], Vec<u64>) {
    let start = raw.windows(8).position(|w| w == magic).unwrap();
    let read =
        |offset| u64::from_le_bytes(raw[start + offset..start + offset + 8].try_into().unwrap());
    let (k, b) = (read(136) as usize, read(144) as usize);
    let end = 176 + k * 64 + b * 32;
    let contract_end = end + (inputs + 1) * 56;
    (
        &raw[start..start + contract_end],
        (136..end).step_by(8).map(read).collect(),
    )
}
