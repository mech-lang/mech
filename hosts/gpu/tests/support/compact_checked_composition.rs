//! Source and decoded witnesses for ordinary composition on the checked path.
use super::compact_checked_collections::{emit, prepared};

const PROGRAMS: &[(&str, &str)] = &[
    (
        "flat2",
        "[x | x <- input<[u8]>, y <- auxiliary<[u16]>, y != 0u16]\n",
    ),
    (
        "flat3",
        "[x + y + z | x <- first<[u32]>, y <- second<[u32]>, z <- third<[u32]>]\n",
    ),
    (
        "sequential3",
        r#"+> sequence
data := input<[u16]>
first := [x + 1u16 | x <- data]
second := [x + 2u16 | x <- data, sequence/length(first) > 0u64]
[x + first[1u64] + second[1u64] | x <- data]
"#,
    ),
    (
        "nested2",
        r#"+> sequence
child-size(values<[u16]>) => (out<u64>) :=
  n := sequence/length(values)
  out := ((n == 0u64)? | true => 0u64
    | false => ((values[1u64] == 0u16)? | true => 0u64 | false => n)).
[child-size([x + y | y <- auxiliary<[u16]>]) | x <- input<[u16]>]
"#,
    ),
    (
        "nested3",
        r#"+> sequence
a := first<[u64]>
b := second<[u64]>
c := third<[u64]>
[sequence/length([sequence/length([x + y + z | z <- c]) | y <- b]) | x <- a]
"#,
    ),
    (
        "filtered_children",
        r#"+> sequence
rows := input<[u64]>
columns := auxiliary<[u64]>
[sequence/length([x + y | y <- columns, y < x]) | x <- rows, x != 0u64]
"#,
    ),
    (
        "sibling_children",
        r#"+> sequence
a := input<[u64]>
b := auxiliary<[u64]>
[sequence/length([x + y | y <- b]) + sequence/length([x + z | z <- 0u64..=count<u64>, z < count]) | x <- a]
"#,
    ),
    (
        "mixed_ranges",
        "[7u16 | i <- start<u64>..end<u64>, j <- 0u64..=count<u64>, * <- input<[u8]>, i != j]\n",
    ),
];

const FORMER_REFUSALS: &[(&str, &str)] = &[
    (
        "byte_two",
        "[x | x <- input<[u8]>, y <- other<[u8]>, x != y]\n",
    ),
    (
        "byte_nested",
        "+> sequence\ndata := input<[u8]>\n[x | x <- data, sequence/length([y | y <- data, x != y]) > 0u64]\n",
    ),
    (
        "typed_additional",
        "data := input<[u16]>\ninitial := [v + 1u16 | v <- data]\nfirst := initial[1u64]\n[v | v <- data, v != first]\n",
    ),
];

#[test]
fn collection_compositions_emit_identically_from_source_and_bytecode() {
    for &(name, source) in PROGRAMS.iter().chain(FORMER_REFUSALS) {
        let [source, bytecode] = prepared(name, source);
        let emit =
            |artifact| emit(artifact, name, None).unwrap_or_else(|err| panic!("{name}: {err}"));
        let source = emit(&source);
        let bytecode = emit(&bytecode);
        assert_eq!(source.contract().format_version(), 6);
        assert_eq!(source.object_bytes(), bytecode.object_bytes(), "{name}");
    }
}

use super::{
    compact_checked_collections::names,
    compact_linked_host::{Host, digest},
};
use mech_engine::encode_program_artifact_bytecode_v1;
use mech_gpu::native_artifact::NativeCompilationReport;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::PathBuf};

fn ascending(n: u64) -> Vec<u64> {
    (1..=n).collect()
}

fn rows(a: Vec<u64>, b: Vec<u64>, c: Vec<u64>) -> BTreeMap<&'static str, Vec<u64>> {
    BTreeMap::from([("first", a), ("second", b), ("third", c)])
}

fn pair(a: Vec<u64>, b: Vec<u64>) -> BTreeMap<&'static str, Vec<u64>> {
    BTreeMap::from([("input", a), ("auxiliary", b)])
}

struct Case {
    inputs: BTreeMap<&'static str, Vec<u64>>,
    expected: Vec<u64>,
    visits: u64,
}

fn cases(name: &str) -> Vec<Case> {
    match name {
        "flat2" | "nested2" | "filtered_children" => {
            let pairs = match name {
                "flat2" => [
                    (vec![], vec![1, 2]),
                    (vec![1, 2], vec![]),
                    (vec![1, 2], vec![3, 4]),
                    ((0..5).collect(), vec![0, 1]),
                ],
                "nested2" => [
                    (vec![], vec![1]),
                    (vec![1], vec![]),
                    (vec![0, 1], vec![0, 1]),
                    (ascending(5), ascending(5)),
                ],
                _ => [
                    (vec![], vec![u64::MAX]),
                    (vec![0], vec![u64::MAX]),
                    (vec![1, 0, 2], vec![0, 1]),
                    (ascending(5), (0..5).collect()),
                ],
            };
            pairs
                .into_iter()
                .map(|(a, b)| {
                    let visits = a.len() as u64 * (1 + b.len() as u64);
                    let mut expected = Vec::new();
                    for &x in &a {
                        match name {
                            "flat2" => expected.extend(b.iter().filter(|&&y| y != 0).map(|_| x)),
                            "nested2" => expected.push(if b.first().is_some_and(|&y| x + y != 0) {
                                b.len() as u64
                            } else {
                                0
                            }),
                            _ if x != 0 => {
                                expected.push(b.iter().filter(|&&y| y < x).count() as u64)
                            }
                            _ => {}
                        }
                    }
                    Case {
                        inputs: pair(a, b),
                        expected,
                        visits,
                    }
                })
                .collect()
        }
        "flat3" | "nested3" => {
            let lengths = if name == "flat3" {
                [(0, 2, 2), (2, 0, 2), (2, 2, 0), (2, 3, 2)]
            } else {
                [(0, 2, 2), (2, 0, 2), (2, 2, 0), (2, 2, 5)]
            };
            lengths
                .into_iter()
                .map(|(a, b, c)| {
                    let mut expected = Vec::new();
                    for x in 1..=a {
                        if name == "nested3" {
                            expected.push(b);
                        } else {
                            for y in 1..=b {
                                for z in 1..=c {
                                    expected.push(x + y + z);
                                }
                            }
                        }
                    }
                    Case {
                        inputs: rows(ascending(a), ascending(b), ascending(c)),
                        expected,
                        visits: a + a * b + a * b * c,
                    }
                })
                .collect()
        }
        "sequential3" => [0, 1, 4, 5]
            .into_iter()
            .map(|n| Case {
                inputs: BTreeMap::from([("input", ascending(n))]),
                expected: (1..=n).map(|x| x + 5).collect(),
                visits: 3 * n,
            })
            .collect(),
        "sibling_children" => [(0, 2, 3), (1, 0, 3), (1, 2, 0), (5, 2, 3)]
            .into_iter()
            .map(|(a, b, count)| {
                let mut inputs = pair(ascending(a), ascending(b));
                inputs.insert("count", vec![count]);
                Case {
                    inputs,
                    expected: vec![b + count; a as usize],
                    visits: a + a * b + a * (count + 1),
                }
            })
            .collect(),
        "mixed_ranges" => [(0, 1, 0, 0), (0, 1, 0, 1), (1, 3, 1, 2), (2, 7, 2, 3)]
            .into_iter()
            .map(|(start, end, count, n)| {
                let mut expected = Vec::new();
                for i in start..end {
                    for j in 0..=count {
                        if i != j {
                            expected.extend((0..n).map(|_| 7));
                        }
                    }
                }
                Case {
                    inputs: BTreeMap::from([
                        ("start", vec![start]),
                        ("end", vec![end]),
                        ("count", vec![count]),
                        ("input", ascending(n)),
                    ]),
                    expected,
                    visits: (end - start) * (1 + (count + 1) * (1 + n)),
                }
            })
            .collect(),
        _ => unreachable!(),
    }
}

#[test]
fn linked_compositions_from_source_and_decoded_bytecode() {
    let names_list: Vec<_> = PROGRAMS.iter().map(|&(name, _)| name).collect();
    let link = format!(
        r#"fn main() {{
        for name in {names_list:?} {{
            let path = std::path::PathBuf::from(format!("{{name}}.o"));
            println!("cargo:rerun-if-changed={{}}",path.display());
            println!("cargo:rustc-link-arg={{}}",path.canonicalize().unwrap().display());
        }}
    }}"#
    );
    let driver = include_str!("compact_checked_composition_driver.rs");
    let mut host = Host::new("checked-composition", driver, &link);
    fs::write(
        host.project().join("src/compact_backing_probe.rs"),
        include_str!("compact_backing_probe.rs"),
    )
    .unwrap();
    if let Some(parent) = std::env::var_os("MECH_TEST_COMPACT_PARENT_COMPOSITION_OBJECTS") {
        let parent = PathBuf::from(parent);
        let corrected = std::env::var_os("MECH_TEST_COMPACT_CORRECTED_COMPOSITION_SCHEDULE")
            .map(PathBuf::from)
            .expect("corrected parent schedule");
        let corrected_hashes: BTreeMap<String, String> =
            serde_json::from_slice(&fs::read(corrected.join("schedule-sha256.json")).unwrap())
                .unwrap();
        for form in ["source", "bytecode"] {
            let retained = parent.join(form);
            super::compact_linked_host::check_retained(
                &retained,
                names_list
                    .iter()
                    .flat_map(|name| ["o", "mbc", "json"].map(|ext| format!("{name}.{ext}")))
                    .chain(["origins-and-roles.rs".to_owned()]),
            );
            let schedule = fs::read(corrected.join(form).join("origins-and-roles.rs")).unwrap();
            let hash = digest(&schedule);
            assert_eq!(hash, corrected_hashes[form]);
            println!("corrected-parent-schedule form={form} sha256={hash}");
            host.write_driver_with_constants(driver, &String::from_utf8(schedule).unwrap());
            for name in &names_list {
                let file = format!("{name}.o");
                fs::copy(retained.join(&file), host.project().join(file)).unwrap();
            }
            host.run(&format!("parent-{form}"));
        }
        if std::env::var_os("MECH_TEST_COMPACT_RETAINED_ONLY").is_some() {
            return;
        }
    }
    let prepared: Vec<_> = PROGRAMS
        .iter()
        .map(|&(name, source)| prepared(name, source))
        .collect();
    let mut originals = BTreeMap::new();
    for (form, index) in [("source", 0), ("bytecode", 1)] {
        let export = std::env::var_os("MECH_TEST_COMPACT_COMPOSITION_EXPORT")
            .map(|path| PathBuf::from(path).join(form));
        if let Some(dir) = &export {
            fs::create_dir_all(dir).unwrap();
        }
        let mut driver_cases = String::from("fn linked_cases() {\n");
        for (&(name, source), pair) in PROGRAMS.iter().zip(&prepared) {
            let artifact = &pair[index];
            let mut report = NativeCompilationReport::default();
            let object = emit(artifact, name, Some(&mut report))
                .unwrap_or_else(|err| panic!("{name}/{form}: {err}"));
            let c = object.contract();
            assert_eq!((c.format_version(), c.work_policy_version()), (6, 6));
            let raw = object.object_bytes();
            let start = raw.windows(8).position(|b| b == b"MCCTRT06").unwrap();
            let read = |offset| {
                u64::from_le_bytes(raw[start + offset..start + offset + 8].try_into().unwrap())
            };
            let k = read(136) as usize;
            let b = read(144) as usize;
            let expected_shape = match name {
                "flat2" => (2, 1),
                "flat3" | "mixed_ranges" => (3, 1),
                "nested2" => (2, 2),
                "filtered_children" => (2, 2),
                _ => (3, 3),
            };
            assert_eq!((k, b), expected_shape, "{name}");
            let (parents, expected_kinds, expected_output, exported_first) = match name {
                "flat2" => (&[0, 1][..], &[5][..], 5, Some(0)),
                "flat3" => (&[0, 1, 2][..], &[7][..], 7, Some(0)),
                "sequential3" => (&[0, 0, 0][..], &[6, 6, 6][..], 6, None),
                "nested2" => (&[0, 1][..], &[6, 8][..], 8, Some(0)),
                "nested3" => (&[0, 1, 2][..], &[8, 8, 8][..], 8, Some(0)),
                "filtered_children" => (&[0, 1][..], &[8, 8][..], 8, Some(0)),
                "sibling_children" => (&[0, 1, 1][..], &[8, 8, 8][..], 8, Some(0)),
                "mixed_ranges" => (&[0, 1, 2][..], &[6][..], 6, Some(0)),
                _ => unreachable!(),
            };
            assert_eq!(
                (0..k).map(|i| read(176 + 64 * i)).collect::<Vec<_>>(),
                parents,
                "{name}"
            );
            let builder_start = 176 + 64 * k;
            let mut kinds: Vec<_> = (0..b).map(|i| read(builder_start + 32 * i + 16)).collect();
            kinds.sort_unstable();
            assert_eq!(kinds, expected_kinds, "{name}");
            assert_eq!(c.output().kind as u64, expected_output, "{name}");
            if let Some(first) = exported_first {
                assert_eq!(
                    read(builder_start + 32 * read(152) as usize),
                    first,
                    "{name}"
                );
            }
            let end = 176 + 64 * k + 32 * b + 56 * (c.input_count() + 1);
            let bytecode = encode_program_artifact_bytecode_v1(artifact).unwrap();
            let roles = names(artifact);
            let selected = report.json(&Value::Null)["object_attempts"]
                .as_array()
                .unwrap()
                .last()
                .unwrap()["checked_resources"]
                .clone();
            let facts = json!({
                "program":name,"source":digest(source.as_bytes()),"bytecode":digest(&bytecode),
                "contract":digest(&raw[start..start+end]),"object":digest(raw),
                "ports":roles.iter().zip(c.inputs()).map(|(name,port)| (name,port.kind as u64)).collect::<Vec<_>>(),
                "code":c.generated_code_bytes(),"stack":c.native_stack_bytes(),"fixed":c.fixed_work(),
                "selected":selected,
            });
            if index == 0 {
                originals.insert(name, (raw.to_vec(), bytecode.clone(), facts.clone()));
            } else {
                assert_eq!(
                    originals[name],
                    (raw.to_vec(), bytecode.clone(), facts.clone()),
                    "{name}"
                );
            }
            fs::write(host.project().join(format!("{name}.o")), raw).unwrap();
            if let Some(dir) = &export {
                fs::write(dir.join(format!("{name}.o")), raw).unwrap();
                fs::write(dir.join(format!("{name}.mbc")), bytecode).unwrap();
                fs::write(
                    dir.join(format!("{name}.json")),
                    serde_json::to_vec_pretty(&facts).unwrap(),
                )
                .unwrap();
            }
            let render_args = |inputs: &BTreeMap<&str, Vec<u64>>| {
                roles
                    .iter()
                    .zip(c.inputs())
                    .map(|(role, port)| {
                        let values = &inputs[role.as_str()];
                        match port.kind as u64 {
                            2 => format!("Arg::Scalar({})", values[0]),
                            5 => format!("Arg::U8(vec!{values:?})"),
                            6 => format!("Arg::U16(vec!{values:?})"),
                            7 => format!("Arg::U32(vec!{values:?})"),
                            8 => format!("Arg::U64(vec!{values:?})"),
                            _ => unreachable!("unexpected witness port"),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let case_list = cases(name);
            for (case_index, case) in case_list.iter().enumerate() {
                let args = render_args(&case.inputs);
                let record: Vec<_> = (136..176 + 64 * k + 32 * b).step_by(8).map(read).collect();
                driver_cases.push_str(&format!(
                    "normal(bind!(mech_compact_{name}_v1), {name:?}, {case_index}, vec![{}], &{:?}, {}, &{record:?});\n",
                    args,case.expected,case.visits
                ));
            }
            for (label, bad, allocation_retry, native_status, minimum_payload) in
                failure_cases(name)
            {
                use mech_engine::native_artifact::{
                    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeScalarOp,
                    lower_native_program_artifact_with_definition_table_limit,
                };
                let plan = lower_native_program_artifact_with_definition_table_limit(
                    artifact,
                    &mech_stdlib::source_catalog(),
                    super::compact_checked_collections::limits(artifact).max_definition_table_bytes,
                )
                .unwrap();
                let candidates: Vec<_> = plan
                    .blocks()
                    .iter()
                    .enumerate()
                    .filter(|(_, block)| match block.action() {
                        Action::CollectionPush { collection, .. }
                            if label.ends_with("allocation") || label.ends_with("growth") =>
                        {
                            let child = plan.collections()[*collection as usize].parent().is_some();
                            child == !label.starts_with("outer")
                        }
                        Action::Scalar(Scalar::Primitive {
                            op: NativeScalarOp::U64Add,
                            ..
                        }) if label == "late-arithmetic" => true,
                        Action::PrepareU64Range { .. } if label == "invalid-child-range" => true,
                        _ => false,
                    })
                    .collect();
                let [(origin, block)] = candidates.as_slice() else {
                    panic!("expected one canonical failure origin for {name}/{label}")
                };
                println!(
                    "composition-origin form={form} program={name} case={label} site={origin} source={:?}",
                    block.origin()
                );
                let prior = &case_list[3];
                let allocation_retry = allocation_retry.map_or_else(
                    || "None".to_owned(),
                    |(headroom, expected)| format!("Some(({headroom}, &{expected:?}))"),
                );
                driver_cases.push_str(&format!(
                    "failure(bind!(mech_compact_{name}_v1), {name:?}, {label:?}, vec![{}], vec![{}], &{:?}, {allocation_retry}, {native_status}, {origin}, {minimum_payload});\n",
                    render_args(&prior.inputs),render_args(&bad),prior.expected,
                ));
            }
            if name == "mixed_ranges" {
                for data in [vec![1], vec![]] {
                    let args = BTreeMap::from([
                        ("start", vec![0]),
                        ("end", vec![1 << 32]),
                        ("count", vec![(1 << 32) - 1]),
                        ("input", data),
                    ]);
                    driver_cases.push_str(&format!(
                        "overflow(bind!(mech_compact_{name}_v1), vec![{}]);\n",
                        render_args(&args)
                    ));
                }
            }
            if name == "sibling_children" {
                let huge = BTreeMap::from([
                    ("input", vec![]),
                    ("auxiliary", vec![1]),
                    ("count", vec![u64::MAX]),
                ]);
                let record: Vec<_> = (136..176 + 64 * k + 32 * b).step_by(8).map(read).collect();
                driver_cases.push_str(&format!(
                    "normal(bind!(mech_compact_{name}_v1), {name:?}, 4, vec![{}], &[], 0, &{record:?});\n",render_args(&huge)
                ));
            }
        }
        driver_cases.push_str("}\n");
        host.write_driver_with_constants(driver, &driver_cases);
        if let Some(dir) = &export {
            fs::write(dir.join("origins-and-roles.rs"), driver_cases).unwrap();
        }
        host.run(form);
    }
}

type FailureCase = (
    &'static str,
    BTreeMap<&'static str, Vec<u64>>,
    Option<(u64, &'static [u64])>,
    u64,
    usize,
);

fn failure_cases(name: &str) -> Vec<FailureCase> {
    const ALLOCATION: u64 = 0x19402;
    const INVALID: u64 = 0x19403;
    match name {
        "nested2" => vec![
            (
                "child-allocation",
                pair(vec![1], vec![1]),
                Some((0, &[1])),
                ALLOCATION,
                0,
            ),
            (
                "outer-growth",
                pair(ascending(5), vec![]),
                Some((32, &[0, 0, 0, 0, 0])),
                ALLOCATION,
                32,
            ),
        ],
        "filtered_children" => vec![
            // The first child retires before the outer row is allocated.
            // One byte below two live four-element rows, the next child
            // cannot start. At the boundary it reaches its fifth push.
            (
                "second-child-allocation",
                pair(vec![1, 5], (0..5).collect()),
                Some((63, &[1, 5])),
                ALLOCATION,
                64,
            ),
            (
                "child-growth",
                pair(vec![1, 5], (0..5).collect()),
                Some((64, &[1, 5])),
                ALLOCATION,
                96,
            ),
            (
                "late-arithmetic",
                pair(vec![1, 2, u64::MAX], vec![0, 1]),
                None,
                1,
                128,
            ),
        ],
        "sibling_children" => vec![(
            "invalid-child-range",
            BTreeMap::from([
                ("input", vec![1]),
                ("auxiliary", vec![]),
                ("count", vec![u64::MAX]),
            ]),
            None,
            INVALID,
            0,
        )],
        _ => vec![],
    }
}

#[test]
fn rejects_dependent_sources_and_returned_child_rows() {
    for (name, source, reasons) in [
        (
            "private source",
            "first := [x + 1u16 | x <- input<[u16]>]\n[x | x <- first]\n",
            &["checked collection source must trace to one public unsigned row"][..],
        ),
        (
            "dependent endpoint",
            "[7u16 | x <- input<[u64]>, i <- 0u64..=x]\n",
            &[
                "checked range endpoint must trace to a U64 literal, public U64, or public unsigned row length",
            ][..],
        ),
        (
            "collection inside Tail",
            r#"+> sequence
walk(data<[u64]>, at<u64>) => (out<[u64]>) :=
  row := [x + at | x <- data]
  out := ((at == 0u64)? | true => row | false => walk(data, at - 1u64)).
walk(input<[u64]>, count<u64>)
"#,
            &["checked Tail composition requires a U64 result and unsigned row loans"][..],
        ),
        (
            "ambiguous finished row",
            r#"data := input<[u16]>
first := [x + 1u16 | x <- data]
second := [x + 2u16 | x <- data]
chosen := (marker<bool>? | true => first | false => second)
[x + chosen[1u64] | x <- data]
"#,
            &["checked collection extent has different reaching origins"][..],
        ),
        (
            "child row result",
            "[[x + y | y <- auxiliary<[u16]>] | x <- input<[u16]>]\n",
            &[
                "checked collection requires a materialized Matrix comprehension",
                "checked collection builder must produce an unsigned row",
                "unsupported checked compact public port type",
            ][..],
        ),
    ] {
        for artifact in prepared("refused", source) {
            let err = emit(&artifact, "refused", None)
                .err()
                .unwrap_or_else(|| panic!("{name} admitted"));
            assert!(
                matches!(&err, mech_gpu::native_artifact::NativeCompileError::InvalidPlan{reason,..}
                if reasons.contains(reason)),
                "{name}: {err}"
            );
        }
    }
}
