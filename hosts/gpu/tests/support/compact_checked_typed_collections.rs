//! Linked typed collections through the runtime-only checked interface.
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
    CompactPortKind as Port, NativeCompilationReport, NativeCompileError,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::PathBuf};

const LENGTH_INDEX: &str = r#"+> sequence
data := input<[u32]>
n := sequence/length(data)
[data[i + 1u64] | i <- 0u64..=n, i < n]
"#;
const MULTI: &str = r#"+> sequence
extra := auxiliary<[u16]>
enabled := marker<bool>
data := input<[u32]>
allowed := ((sequence/length(extra) == 0u64)?
  | true => false
  | false => extra[1u64] != 0u16)
[value | value <- data, (enabled? | true => allowed | false => true)]
"#;
const ROWS: [(&str, &str, u64); 3] = [
    ("map16", "filter16", 16),
    ("map32", "filter32", 32),
    ("map64", "filter64", 64),
];

struct Example {
    name: &'static str,
    source: String,
    source_width: u64,
    result_width: u64,
}

impl Example {
    fn new(
        name: &'static str,
        source: impl Into<String>,
        source_width: u64,
        result_width: u64,
    ) -> Self {
        Self {
            name,
            source: source.into(),
            source_width,
            result_width,
        }
    }

    fn source_port(&self, role: &str) -> Port {
        match role {
            "marker" => Port::Bool,
            "count" => Port::U64,
            "auxiliary" => Port::U16Row,
            "input" if self.name == "length_index32" => Port::U32Row,
            "input" | "incoming" => row_kind(self.source_width),
            _ => unreachable!("unexpected port {role}"),
        }
    }

    fn extent(&self, ports: &[String], maximum: u64) -> [u64; 6] {
        let port = |name| ports.iter().position(|p| p == name).unwrap() as u64;
        match self.name {
            "counted16" | "counted32" | "range64" => [3, 0, 0, 1, port("count"), maximum],
            "length_index32" => [3, 0, 0, 2, port("input"), maximum],
            "renamed16" => [1, 2, port("incoming"), 0, 0, 0],
            _ => [1, 2, port("input"), 0, 0, 0],
        }
    }
}

fn row_kind(bytes: u64) -> Port {
    match bytes {
        1 => Port::U8,
        2 => Port::U16Row,
        4 => Port::U32Row,
        8 => Port::U64Row,
        _ => unreachable!("unexpected row width {bytes}"),
    }
}
fn result_kind(bytes: u64) -> &'static str {
    match bytes {
        1 => "U8",
        2 => "U16",
        4 => "U32",
        8 => "U64",
        _ => unreachable!("unexpected row width {bytes}"),
    }
}

fn programs() -> Vec<Example> {
    let mut examples = Vec::new();
    for (map, filter, bits) in ROWS {
        let bytes = bits / 8;
        examples.extend([
            Example::new(
                map,
                format!("[value + 1u{bits} | value <- input<[u{bits}]>]\n"),
                bytes,
                bytes,
            ),
            Example::new(
                filter,
                format!("[value | value <- input<[u{bits}]>, value != 0u{bits}]\n"),
                bytes,
                bytes,
            ),
        ]);
    }
    examples.extend([
        Example::new(
            "counted16",
            "[7u16 | i <- 0u64..=count<u64>, i < count]\n",
            8,
            2,
        ),
        Example::new(
            "counted32",
            "[7u32 | i <- 0u64..=count<u64>, i < count]\n",
            8,
            4,
        ),
        Example::new("range64", "[i | i <- 0u64..=count<u64>]\n", 8, 8),
        Example::new("length_index32", LENGTH_INDEX, 8, 4),
        Example::new("narrow_wildcard", "[7u8 | * <- input<[u16]>]\n", 2, 1),
        Example::new("wide_wildcard", "[7u32 | * <- input<[u8]>]\n", 1, 4),
        Example::new("multi", MULTI, 4, 4),
        Example::new("permuted", MULTI, 4, 4),
        Example::new(
            "renamed16",
            "[item + 2u16 | item <- incoming<[u16]>]\n",
            2,
            2,
        ),
    ]);
    examples
}

struct Case {
    name: &'static str,
    input: Vec<u64>,
    count: u64,
    marker: bool,
    auxiliary: usize,
    visits: u64,
    expected: Vec<u64>,
}

impl Case {
    fn row(name: &'static str, input: Vec<u64>, expected: Vec<u64>) -> Self {
        Self {
            name,
            visits: input.len() as u64,
            input,
            count: 0,
            marker: false,
            auxiliary: 0,
            expected,
        }
    }
    fn counted(name: &'static str, count: u64, expected: Vec<u64>) -> Self {
        Self {
            name,
            visits: count + 1,
            count,
            ..Self::row(name, Vec::new(), expected)
        }
    }
    fn multi(name: &'static str, n: usize, marker: bool, auxiliary: usize) -> Self {
        let input = pattern(n);
        let expected = if marker && auxiliary == 0 {
            Vec::new()
        } else {
            input.clone()
        };
        Self {
            marker,
            auxiliary,
            ..Self::row(name, input, expected)
        }
    }
}

fn numbers(n: usize) -> Vec<u64> {
    (0..n as u64).map(|i| i % 251).collect()
}
fn pattern(n: usize) -> Vec<u64> {
    [0u64, 1, 0, 2, 3].into_iter().cycle().take(n).collect()
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (map, filter, bits) in ROWS {
        for n in [0, 1, 4, 5, 64, 65, 257, 4097] {
            let input = numbers(n);
            let expected = input
                .iter()
                .map(|&v| match bits {
                    16 => u64::from(u16::try_from(v).unwrap().checked_add(1).unwrap()),
                    32 => u64::from(u32::try_from(v).unwrap().checked_add(1).unwrap()),
                    64 => v.checked_add(1).unwrap(),
                    _ => unreachable!(),
                })
                .collect();
            cases.push(Case::row(map, input, expected));
        }
        for input in [pattern(0), pattern(5), pattern(65), vec![0; 65]] {
            let expected = input.iter().copied().filter(|&v| v != 0).collect();
            cases.push(Case::row(filter, input, expected));
        }
    }
    for n in [0, 5, 65] {
        cases.extend([
            Case::counted("counted16", n, vec![7; n as usize]),
            Case::counted("counted32", n, vec![7; n as usize]),
            Case::counted("range64", n, (0..=n).collect()),
            Case {
                visits: n + 1,
                ..Case::row("length_index32", numbers(n as usize), numbers(n as usize))
            },
        ]);
    }
    cases.extend([
        Case::row("narrow_wildcard", numbers(65), vec![7; 65]),
        Case::row("wide_wildcard", numbers(65), vec![7; 65]),
        Case::row("renamed16", vec![1, 2, 3], vec![3, 4, 5]),
    ]);
    for name in ["multi", "permuted"] {
        for n in [5, 65] {
            for marker in [false, true] {
                for auxiliary in [1, 4096] {
                    cases.push(Case::multi(name, n, marker, auxiliary));
                }
            }
        }
        cases.push(Case::multi(name, 5, true, 0));
    }
    cases
}

fn origins(name: &str, artifact: &ProgramArtifact, constants: &mut String) -> Value {
    let add = match name {
        "map16" => Some(NativeScalarOp::U16Add),
        "map32" => Some(NativeScalarOp::U32Add),
        "map64" => Some(NativeScalarOp::U64Add),
        "range64" => None,
        _ => return Value::Null,
    };
    let plan = lower_native_program_artifact_with_definition_table_limit(
        artifact,
        &mech_stdlib::source_catalog(),
        limits(artifact).max_definition_table_bytes,
    )
    .unwrap();
    let mut sites: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for (site, block) in plan.blocks().iter().enumerate() {
        let operation = match block.action() {
            Action::CollectionPush { .. } if add.is_some() => "PUSH",
            Action::Scalar(Scalar::Primitive { op, .. }) if Some(*op) == add => "ADD",
            Action::PrepareU64Range { .. } if add.is_none() => "RANGE",
            _ => continue,
        };
        sites
            .entry(operation)
            .or_default()
            .push((site, block.origin()));
    }
    assert_eq!(sites.len(), if add.is_some() { 2 } else { 1 });
    let id = name.to_ascii_uppercase();
    let report: BTreeMap<_, _> = sites
        .iter()
        .map(|(operation, sites)| {
            let [(site, source)] = sites.as_slice() else {
                panic!("expected unique origin for {name}/{operation}");
            };
            constants.push_str(&format!("const {id}_{operation}: u64 = {site};\n"));
            (*operation, json!({"site":site,"source":source}))
        })
        .collect();
    json!(report)
}

// The on-disk oracle uses fixed-width words. The linked host supplies real typed
// slices and reads the surviving concrete, typed result before encoding it here.
fn words(values: &[u64]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

#[test]
fn linked_unsigned_rows_from_source_and_decoded_bytecode() {
    let programs = programs();
    let cases = cases();
    assert_eq!((programs.len(), cases.len()), (15, 69));
    let names_list: Vec<_> = programs.iter().map(|p| p.name).collect();
    let driver = include_str!("compact_checked_typed_collections_driver.rs");
    let build = format!(
        r#"fn main() {{
            for name in {names_list:?} {{
                let file = std::path::PathBuf::from(format!("{{name}}.o"));
                println!("cargo:rerun-if-changed={{}}", file.display());
                println!("cargo:rustc-link-arg={{}}", file.canonicalize().unwrap().display());
            }}
        }}"#
    );
    let mut host = Host::new("checked-typed-collection-witness", driver, &build);
    fs::write(
        host.project().join("src/compact_backing_probe.rs"),
        include_str!("compact_backing_probe.rs"),
    )
    .unwrap();
    let schedule: Vec<_> = cases
        .iter()
        .map(|c| (c.name, c.count, c.marker, c.auxiliary, c.visits))
        .collect();
    for (index, c) in cases.iter().enumerate() {
        fs::write(
            host.project().join(format!("case-{index}.input")),
            words(&c.input),
        )
        .unwrap();
    }
    let parent =
        std::env::var_os("MECH_TEST_COMPACT_PARENT_TYPED_COLLECTION_OBJECTS").map(PathBuf::from);
    if let Some(parent) = &parent {
        for form in ["source", "bytecode"] {
            let dir = parent.join(form);
            check_retained(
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
                fs::copy(dir.join(&filename), host.project().join(filename)).unwrap();
            }
            let label = format!("parent-{form}");
            host.run(&label);
            check_outputs(&host, &label, &programs, &cases);
        }
        if std::env::var_os("MECH_TEST_COMPACT_RETAINED_ONLY").is_some() {
            return;
        }
    }
    let prepared: Vec<_> = programs
        .iter()
        .map(|p| prepared(p.name, &p.source))
        .collect();
    let mut original = BTreeMap::new();
    for (i, form) in ["source", "bytecode"].into_iter().enumerate() {
        let mut constants = format!("const CASES: &[Case] = &{schedule:?};\n");
        let export = std::env::var_os("MECH_TEST_COMPACT_TYPED_COLLECTIONS_EXPORT")
            .map(|dir| PathBuf::from(dir).join(form));
        if let Some(dir) = &export {
            fs::create_dir_all(dir).unwrap();
        }
        for (example, pair) in programs.iter().zip(&prepared) {
            let (name, a) = (example.name, &pair[i]);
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
                (5, 5, 1)
            );
            assert!(c.uses_heap());
            assert_eq!(c.output().kind, row_kind(example.result_width));
            let names = names(a);
            assert_eq!(names.len(), c.input_count());
            let ports: Vec<_> = names
                .iter()
                .zip(c.inputs())
                .map(|(role, port)| {
                    assert_eq!(port.kind, example.source_port(role), "{name}/{form}/{role}");
                    (role.as_str(), port.kind as u64)
                })
                .collect();
            let start = raw.windows(8).position(|v| v == b"MCCTRT05").unwrap();
            let record = &raw[start..start + 200 + 56 * (ports.len() + 1)];
            let words: Vec<_> = record[136..200]
                .chunks_exact(8)
                .map(|w| u64::from_le_bytes(w.try_into().unwrap()))
                .collect();
            assert_eq!(words[..6], example.extent(&names, words[5]));
            assert_eq!(words[5] > 0, words[0] != 1);
            if name == "multi" {
                assert_eq!(names, ["auxiliary", "marker", "input"]);
                assert!(words[2] >= 2);
            } else if name == "permuted" {
                assert_eq!(names, ["input", "marker", "auxiliary"]);
            }
            let report = report.json(&Value::Null);
            let selected = &report["object_attempts"]
                .as_array()
                .unwrap()
                .last()
                .unwrap()["checked_resources"];
            let proof = &selected["collection_progress"];
            assert_eq!(proof["extent"], json!(words[..6]));
            assert_eq!(
                (
                    proof["F"].as_u64(),
                    proof["Cp"].as_u64(),
                    proof["Cs"].as_u64()
                ),
                (Some(words[6]), Some(words[7]), Some(0))
            );
            assert!(words[6] > 0 && words[7] > 0);
            assert_eq!(selected["retained_loop"]["iteration"], proof["iteration"]);
            assert_eq!(proof["source_element_bytes"], example.source_width);
            assert_eq!(proof["result_element_bytes"], example.result_width);
            assert_eq!(
                proof["result_element_kind"],
                format!("{:?}", row_kind(example.result_width))
            );
            let source = if words[0] == 1 {
                format!("{:?}", row_kind(example.source_width))
            } else {
                "U64 range".to_owned()
            };
            assert_eq!(proof["source_element_kind"], source);
            let id = name.to_ascii_uppercase();
            constants.push_str(&format!(
                "const {id}_PORTS: &[(&str,u64)] = &{ports:?};\nconst {id}_WORDS: [u64;8] = {words:?};\nconst {id}_WIDTH:u64 = {};\n",
                example.result_width
            ));
            let origins = origins(name, a, &mut constants);
            let bytecode = encode_program_artifact_bytecode_v1(a).unwrap();
            let facts = json!({
                "program":name,"source":digest(example.source.as_bytes()),"bytecode":digest(&bytecode),
                "object":digest(raw),"contract":digest(record),"ports":ports,"words":words,
                "source_width":example.source_width,"result_width":example.result_width,
                "result_kind":result_kind(example.result_width),"selected":selected,"error_origins":origins,
                "fixed":c.fixed_work(),"stack":c.native_stack_bytes(),"code":c.generated_code_bytes(),
                "normal_cases":cases.iter().filter(|case| case.name==name).count(),
            });
            if i == 0 {
                original.insert(name, (raw.to_vec(), bytecode.clone(), facts.clone()));
            } else {
                assert_eq!(
                    original[name],
                    (raw.to_vec(), bytecode.clone(), facts.clone()),
                    "{name}"
                );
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
            }
            println!("typed-object form={form} {facts}");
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
        check_outputs(&host, form, &programs, &cases);
    }
}

fn check_outputs(host: &Host, form: &str, programs: &[Example], cases: &[Case]) {
    for (index, case) in cases.iter().enumerate() {
        let actual = fs::read(host.project().join(format!("case-{index}.out"))).unwrap();
        assert_eq!(
            actual,
            words(&case.expected),
            "{form}/{}/{index}",
            case.name
        );
        let example = programs.iter().find(|p| p.name == case.name).unwrap();
        println!(
            "typed-output form={form} case={index} program={} elements={} width={} input_sha256={} output_sha256={}",
            case.name,
            case.expected.len(),
            example.result_width,
            digest(&words(&case.input)),
            digest(&actual)
        );
    }
}

#[test]
fn refuses_shape_preserving_wider_collections() {
    let refused = [(
        "shape-preserving builder",
        "step(value<u16>) => <u16> := value + 1u16.\nstep(input<[u16]>)\n",
        "checked collection requires a materialized Matrix comprehension",
    )];
    for (obligation, source, reason) in refused {
        for (form, a) in ["source", "bytecode"]
            .into_iter()
            .zip(prepared("refused", source))
        {
            let err = emit(&a, "refused", None)
                .err()
                .unwrap_or_else(|| panic!("admitted {obligation}/{form}"));
            assert!(
                matches!(&err,NativeCompileError::InvalidPlan { reason: r,.. } if *r==reason),
                "{obligation}/{form}: {err}"
            );
            println!("typed-refusal obligation={obligation:?} form={form} error={err}");
        }
    }
}
