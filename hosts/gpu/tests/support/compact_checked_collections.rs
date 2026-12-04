//! Linked qualification of ordinary checked byte comprehensions.
use super::{
    artifacts,
    compact_checked_iteration::config,
    compact_linked_host::{Host, digest},
};
use mech_engine::{
    ProducerReference, ProgramArtifact, ProgramArtifactDraft,
    native_artifact::{
        NativeIterationAction as Action, NativeMatchAction as Scalar, NativeScalarOp,
        lower_native_program_artifact_with_definition_table_limit,
    },
};
use mech_gpu::native_artifact::{
    CheckedCompactObject, NativeCompilationReport, NativeCompileError, NativeCompileLimits,
    emit_checked_compact_object,
};
use std::{collections::BTreeMap, fs, path::PathBuf};

const MAP: &str = "[value + 1u8 | value <- input<[u8]>]\n";
const LENGTH_RANGE: &str = r#"+> sequence
data := input<[u8]>
n := sequence/length(data)
[data[i + 1u64] | i <- 0u64..=n, i < n]
"#;
const LITERAL_RANGE: &str = r#"enabled := marker<bool>
[(enabled? | true => 7u8 | false => 9u8) | i <- 3u64..=5u64]
"#;
const MULTI: &str = r#"+> sequence
extra := auxiliary<[u8]>
enabled := marker<bool>
data := input<[u8]>
first := ((sequence/length(extra) == 0u64)?
  | true => 0u8
  | false => extra[1u64])
[value | value <- data, (enabled? | true => value != first | false => true)]
"#;
const PROGRAMS: &[(&str, &str)] = &[
    ("map", MAP),
    ("filter", "[value | value <- input<[u8]>, value != 0u8]\n"),
    ("wildcard", "[7u8 | * <- input<[u8]>]\n"),
    ("counted", "[7u8 | i <- 0u64..=count<u64>, i < count]\n"),
    ("exclusive", "[7u8 | i <- start<u64>..end<u64>]\n"),
    ("inclusive", "[7u8 | i <- start<u64>..=end<u64>]\n"),
    ("length_range", LENGTH_RANGE),
    ("literal_range", LITERAL_RANGE),
    ("multi", MULTI),
    ("permuted", MULTI),
    ("renamed", "[item + 2u8 | item <- incoming<[u8]>]\n"),
];
const SIZES: [usize; 8] = [0, 1, 4, 5, 64, 65, 257, 4097];

pub(super) fn limits(artifact: &ProgramArtifact) -> NativeCompileLimits {
    NativeCompileLimits {
        max_nodes: 131_072,
        max_inputs: artifact.inputs().len() as u64,
        max_outputs: 1,
        max_definition_table_bytes: 256 * 1024 * 1024,
        ..Default::default()
    }
}

pub(super) fn emit(
    artifact: &ProgramArtifact,
    name: &str,
    report: Option<&mut NativeCompilationReport>,
) -> Result<CheckedCompactObject, NativeCompileError> {
    emit_checked_compact_object(
        artifact,
        &mech_stdlib::source_catalog(),
        &config(),
        limits(artifact),
        name,
        report,
    )
}

pub(super) fn names(a: &ProgramArtifact) -> Vec<String> {
    a.inputs()
        .iter()
        .map(|p| mech_engine::decode_source_input_name(&p.name).unwrap_or_else(|| p.name.clone()))
        .collect()
}

pub(super) fn prepared(name: &str, source: &str) -> [ProgramArtifact; 2] {
    let pair = artifacts(source).0;
    if name != "permuted" {
        return pair;
    }
    let a = &pair[0];
    let mut draft = ProgramArtifactDraft {
        schemas: a.schemas().clone(),
        constants: a.constants().clone(),
        contracts: a.contracts().clone(),
        requirements: a.requirements().clone(),
        inputs: a.inputs().into(),
        slots: a.slots().into(),
        nodes: a.nodes().into(),
        bindings: a.bindings().into(),
        outputs: a.outputs().into(),
        constraints: a.constraints().into(),
        compute_regions: a.compute_regions().into(),
    };
    let ports = names(a);
    assert_eq!(ports, ["auxiliary", "marker", "input"]);
    for (index, name) in ["input", "marker", "auxiliary"].into_iter().enumerate() {
        let old = ports.iter().position(|p| p == name).unwrap();
        let mut input = a.inputs()[old].clone();
        input.input = mech_core::InputId(index as u32);
        draft.slots[input.slot.get() as usize].producer = ProducerReference::Input(input.input);
        draft.inputs[index] = input;
    }
    let permuted = draft.finalize().unwrap();
    assert_ne!(permuted.revision(), a.revision());
    let encoded = mech_engine::encode_program_artifact_bytecode_v1(&permuted).unwrap();
    [
        permuted,
        mech_engine::decode_program_artifact_bytecode_v1(&encoded).unwrap(),
    ]
}

struct Case {
    name: &'static str,
    input: Vec<u8>,
    bounds: (u64, u64),
    marker: bool,
    auxiliary: usize,
    visits: u64,
    expected: Vec<u8>,
}
impl Case {
    fn bytes(name: &'static str, input: Vec<u8>, expected: Vec<u8>) -> Self {
        let visits = input.len() as u64;
        Self {
            name,
            input,
            bounds: (0, 0),
            marker: false,
            auxiliary: 0,
            visits,
            expected,
        }
    }

    fn range(name: &'static str, start: u64, end: u64, visits: u64, expected: Vec<u8>) -> Self {
        Self {
            name,
            input: Vec::new(),
            bounds: (start, end),
            marker: false,
            auxiliary: 0,
            visits,
            expected,
        }
    }
}

fn pattern(n: usize) -> Vec<u8> {
    [0, 1, 0, 2, 3].into_iter().cycle().take(n).collect()
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for n in SIZES {
        let input: Vec<_> = (0..n).map(|i| (i % 255) as u8).collect();
        let map = input
            .iter()
            .map(|&value| value.checked_add(1).unwrap())
            .collect();
        cases.push(Case::bytes("map", input, map));
        let input = pattern(n);
        let filter = input.iter().copied().filter(|&value| value != 0).collect();
        cases.push(Case::bytes("filter", input.clone(), filter));
        cases.push(Case::bytes("wildcard", input, vec![7; n]));
        cases.push(Case::range(
            "counted",
            0,
            n as u64,
            n as u64 + 1,
            vec![7; n],
        ));
        let input: Vec<_> = (0..n).map(|i| (i % 251) as u8).collect();
        let mut range = Case::bytes("length_range", input.clone(), input);
        range.visits += 1;
        cases.push(range);
    }
    cases.push(Case::bytes("filter", vec![0; 65], vec![]));
    for (start, end) in [(0, 1), (3, 8), (17, 82)] {
        cases.push(Case::range(
            "exclusive",
            start,
            end,
            end - start,
            vec![7; (end - start) as usize],
        ));
    }
    for (start, end) in [(0, 0), (3, 7), (17, 81)] {
        cases.push(Case::range(
            "inclusive",
            start,
            end,
            end - start + 1,
            vec![7; (end - start + 1) as usize],
        ));
    }
    for marker in [false, true] {
        let mut case = Case::range(
            "literal_range",
            3,
            5,
            3,
            vec![if marker { 7 } else { 9 }; 3],
        );
        case.marker = marker;
        cases.push(case);
    }
    for name in ["multi", "permuted"] {
        for (n, marker, auxiliary) in [0, 5, 65]
            .into_iter()
            .flat_map(|n| {
                [false, true]
                    .into_iter()
                    .flat_map(move |m| [1, 4096].map(|a| (n, m, a)))
            })
            .chain([(5, true, 0)])
        {
            let input = pattern(n);
            let first = u8::from(auxiliary != 0);
            let expected = input
                .iter()
                .copied()
                .filter(|&v| !marker || v != first)
                .collect();
            let mut case = Case::bytes(name, input, expected);
            case.marker = marker;
            case.auxiliary = auxiliary;
            cases.push(case);
        }
    }
    cases.push(Case::bytes("renamed", vec![1, 2, 3], vec![3, 4, 5]));
    cases
}

fn expected_extent(name: &str, ports: &[String], maximum: u64) -> [u64; 6] {
    let port = |name| ports.iter().position(|p| p == name).unwrap() as u64;
    match name {
        "map" | "filter" | "wildcard" | "multi" | "permuted" => [1, 2, port("input"), 0, 0, 0],
        "renamed" => [1, 2, port("incoming"), 0, 0, 0],
        "counted" => [3, 0, 0, 1, port("count"), maximum],
        "exclusive" | "inclusive" => [
            if name == "exclusive" { 2 } else { 3 },
            1,
            port("start"),
            1,
            port("end"),
            maximum,
        ],
        "length_range" => [3, 0, 0, 2, port("input"), maximum],
        "literal_range" => [3, 0, 3, 0, 5, maximum],
        _ => unreachable!(),
    }
}

fn origins(name: &str, a: &ProgramArtifact, constants: &mut String) -> serde_json::Value {
    let catalog = mech_stdlib::source_catalog();
    let plan = lower_native_program_artifact_with_definition_table_limit(
        a,
        &catalog,
        limits(a).max_definition_table_bytes,
    )
    .unwrap();
    let operations: &[(&str, fn(&Action) -> bool)] = match name {
        "map" => &[
            ("PUSH", |a| matches!(a, Action::CollectionPush { .. })),
            ("ADD", |a| {
                matches!(
                    a,
                    Action::Scalar(Scalar::Primitive {
                        op: NativeScalarOp::U8Add,
                        ..
                    })
                )
            }),
        ],
        "inclusive" | "exclusive" => &[("RANGE", |a| matches!(a, Action::PrepareU64Range { .. }))],
        _ => unreachable!(),
    };
    let mut report = BTreeMap::new();
    for (operation, is_match) in operations {
        let matches: Vec<_> = plan
            .blocks()
            .iter()
            .enumerate()
            .filter(|(_, b)| is_match(b.action()))
            .collect();
        let [(site, block)] = matches.as_slice() else {
            panic!("expected a unique origin for {name}/{operation}");
        };
        let key = name.to_ascii_uppercase();
        constants.push_str(&format!("const {key}_{operation}: u64 = {site};\n"));
        report.insert(
            *operation,
            serde_json::json!({"site":site,"source":block.origin()}),
        );
    }
    serde_json::json!(report)
}

fn check_outputs(host: &Host, form: &str, cases: &[Case]) {
    for (i, case) in cases.iter().enumerate() {
        let bytes = fs::read(host.project().join(format!("case-{i}.out"))).unwrap();
        assert_eq!(bytes, case.expected, "{}/{i}", case.name);
        println!(
            "collection-output form={form} case={i} program={} bytes={} input_sha256={} output_sha256={}",
            case.name,
            bytes.len(),
            digest(&case.input),
            digest(&bytes)
        );
    }
}

#[test]
fn linked_byte_maps_filters_and_ranges() {
    let cases = cases();
    let names_list: Vec<_> = PROGRAMS.iter().map(|p| p.0).collect();
    let driver = include_str!("compact_checked_collections_driver.rs");
    let build = format!(
        r#"fn main() {{
            for name in {names_list:?} {{
                let file = std::path::PathBuf::from(format!("{{name}}.o"));
                println!("cargo:rerun-if-changed={{}}", file.display());
                println!("cargo:rustc-link-arg={{}}", file.canonicalize().unwrap().display());
            }}
        }}"#
    );
    let mut host = Host::new("checked-collection-witness", driver, &build);
    fs::write(
        host.project().join("src/compact_backing_probe.rs"),
        include_str!("compact_backing_probe.rs"),
    )
    .unwrap();
    let schedule: Vec<_> = cases
        .iter()
        .map(|c| {
            (
                c.name,
                c.bounds.0,
                c.bounds.1,
                c.marker,
                c.auxiliary,
                c.visits,
            )
        })
        .collect();
    for (i, case) in cases.iter().enumerate() {
        fs::write(host.project().join(format!("case-{i}.input")), &case.input).unwrap();
    }
    let parent = std::env::var_os("MECH_TEST_COMPACT_PARENT_COLLECTION_OBJECTS").map(PathBuf::from);
    if let Some(parent) = &parent {
        for form in ["source", "bytecode"] {
            let dir = parent.join(form);
            super::compact_linked_host::check_retained(
                &dir,
                names_list
                    .iter()
                    .flat_map(|name| ["o", "mbc", "json"].map(|ext| format!("{name}.{ext}")))
                    .chain(["origins-and-roles.rs".to_owned()]),
            );
            let constants = fs::read_to_string(dir.join("origins-and-roles.rs")).unwrap();
            host.write_driver_with_constants(driver, &constants);
            for name in &names_list {
                let filename = format!("{name}.o");
                fs::copy(dir.join(&filename), host.project().join(&filename)).unwrap();
            }
            let label = format!("parent-{form}");
            host.run(&label);
            check_outputs(&host, &label, &cases);
        }
    }
    let mut original = BTreeMap::new();
    let prepared: Vec<_> = PROGRAMS
        .iter()
        .map(|&(name, source)| (name, source, prepared(name, source)))
        .collect();
    for (i, form) in ["source", "bytecode"].into_iter().enumerate() {
        let mut constants = format!("const CASES: &[Case] = &{schedule:?};\n");
        let export = std::env::var_os("MECH_TEST_COMPACT_COLLECTIONS_EXPORT")
            .map(|dir| PathBuf::from(dir).join(form));
        if let Some(dir) = &export {
            fs::create_dir_all(dir).unwrap();
        }
        for (name, source, pair) in &prepared {
            let a = &pair[i];
            let mut report = NativeCompilationReport::default();
            let obj = emit(a, name, Some(&mut report))
                .unwrap_or_else(|err| panic!("{name}/{form}: {err}"));
            let raw = obj.object_bytes();
            let c = obj.contract();
            assert_eq!(
                (
                    c.format_version(),
                    c.work_policy_version(),
                    c.append_site_count()
                ),
                (4, 4, 1)
            );
            let start = raw.windows(8).position(|v| v == b"MCCTRT04").unwrap();
            let record = &raw[start..start + 200 + 56 * (c.input_count() + 1)];
            let words: Vec<_> = record[136..200]
                .chunks_exact(8)
                .map(|w| u64::from_le_bytes(w.try_into().unwrap()))
                .collect();
            let ports = names(a);
            assert_eq!(words[..6], expected_extent(name, &ports, words[5]));
            assert_eq!(words[5] > 0, words[0] != 1);
            if *name == "multi" {
                assert!(words[2] >= 2);
            }
            let json = report.json(&serde_json::Value::Null);
            let selected =
                &json["object_attempts"].as_array().unwrap().last().unwrap()["checked_resources"];
            let proof = &selected["collection_progress"];
            assert_eq!(proof["extent"], serde_json::json!(words[..6]));
            assert_eq!(
                (
                    proof["F"].as_u64(),
                    proof["Cp"].as_u64(),
                    proof["Cs"].as_u64()
                ),
                (Some(words[6]), Some(words[7]), Some(0))
            );
            assert_eq!(selected["retained_loop"]["iteration"], proof["iteration"]);
            let id = name.to_ascii_uppercase();
            constants.push_str(&format!(
                "const {id}_PORTS:&[&str]=&{ports:?};\nconst {id}_WORDS:[u64;8]={words:?};\n"
            ));
            let origins = matches!(*name, "map" | "exclusive" | "inclusive")
                .then(|| origins(name, a, &mut constants));
            let bytecode = mech_engine::encode_program_artifact_bytecode_v1(a).unwrap();
            let facts = serde_json::json!({
                "program":name,"source":digest(source.as_bytes()),"bytecode":digest(&bytecode),
                "object":digest(raw),"contract":digest(record),"ports":ports,"words":words,"selected":selected,
                "error_origins":origins,"fixed":c.fixed_work(),"stack":c.native_stack_bytes(),"code":c.generated_code_bytes(),
                "normal_cases":cases.iter().filter(|c| c.name==*name).count(),
            });
            if i == 0 {
                original.insert(*name, (raw.to_vec(), facts.clone()));
            } else {
                assert_eq!(original[name], (raw.to_vec(), facts.clone()));
            }
            let metadata = serde_json::to_vec_pretty(&facts).unwrap();
            if let Some(parent) = &parent {
                let dir = parent.join(form);
                assert_eq!(raw, fs::read(dir.join(format!("{name}.o"))).unwrap());
                assert_eq!(bytecode, fs::read(dir.join(format!("{name}.mbc"))).unwrap());
                assert_eq!(
                    metadata,
                    fs::read(dir.join(format!("{name}.json"))).unwrap()
                );
                println!(
                    "v4-compatible form={form} witness={name} object={}",
                    digest(raw)
                );
            }
            println!("collection-object form={form} {facts}");
            fs::write(host.project().join(format!("{name}.o")), raw).unwrap();
            if let Some(dir) = &export {
                fs::write(dir.join(format!("{name}.o")), raw).unwrap();
                fs::write(dir.join(format!("{name}.mbc")), bytecode).unwrap();
                fs::write(dir.join(format!("{name}.json")), metadata).unwrap();
            }
        }
        if let Some(parent) = &parent {
            assert_eq!(
                constants,
                fs::read_to_string(parent.join(form).join("origins-and-roles.rs")).unwrap()
            );
        }
        host.write_driver_with_constants(driver, &constants);
        if let Some(dir) = &export {
            fs::write(dir.join("origins-and-roles.rs"), constants).unwrap();
        }
        host.run(form);
        check_outputs(&host, form, &cases);
    }
}

#[test]
fn refusals_preserve_the_specific_missing_obligation() {
    let negative = [
        (
            "two generators",
            "checked byte collection requires one generator",
            "[x | x <- input<[u8]>, y <- other<[u8]>, x != y]\n",
        ),
        (
            "nested collection",
            "checked byte collection excludes additional or nested loops",
            "+> sequence\ndata := input<[u8]>\n[x | x <- data, sequence/length([y | y <- data, x != y]) > 0u64]\n",
        ),
        (
            "internally mutated source",
            "checked collection source must trace to one public U8 row",
            "+> sequence\ndata := sequence/append(input<[u8]>, 1u8)\n[value | value <- data]\n",
        ),
        (
            "signed row input",
            "unsupported checked compact public port type",
            "[7u8 | * <- input<[i64]>]\n",
        ),
        (
            "F64 row result",
            "unsupported checked compact public port type",
            "[7.0 | i <- 0u64..=count<u64>]\n",
        ),
        (
            "stepped range",
            "checked collection requires a public U8 row or a selected unstepped U64 range",
            "[7u8 | * <- 0u64..2u64..count<u64>]\n",
        ),
        (
            "arithmetic endpoint",
            "checked range endpoint must trace to a U64 literal, public U64, or public U8 length",
            "stop := end<u64> + 1u64\n[7u8 | * <- 0u64..=stop]\n",
        ),
        (
            "ambiguous endpoint",
            "checked collection extent has different reaching origins",
            "end := (marker<bool>? | true => left<u64> | false => right<u64>)\n[7u8 | * <- 0u64..=end]\n",
        ),
        (
            "borrowed publication",
            "checked collection must publish its own finished byte row",
            "+> sequence\ndata := input<[u8]>\nbuilt := [x + 1u8 | x <- data]\n((sequence/length(built) == 0u64)? | true => data | false => data)\n",
        ),
        (
            "second mutable destination",
            "checked byte collection excludes additional buffer mutation",
            "+> sequence\nother := sequence/append(auxiliary<[u8]>, 1u8)\nused := sequence/length(other)\n[x | x <- input<[u8]>, used > 0u64]\n",
        ),
    ];
    for (name, reason, source) in negative {
        println!("checking collection refusal {name}");
        for (form, a) in ["source", "bytecode"].into_iter().zip(&artifacts(source).0) {
            let err = emit(a, "refused", None)
                .err()
                .unwrap_or_else(|| panic!("admitted {name}/{form}"));
            assert!(
                matches!(&err, NativeCompileError::InvalidPlan { reason: r, .. } if *r == reason),
                "{name}/{form}: {err}"
            );
            println!("collection-refusal obligation={name:?} form={form} error={err}");
        }
    }
}
