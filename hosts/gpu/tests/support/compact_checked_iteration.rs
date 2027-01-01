//! Checked bounded iteration, with linked witnesses on supported object hosts.
use super::artifacts;
use mech_engine::ProgramArtifact;
use mech_gpu::native_artifact::{
    CheckedCompactObject, NativeCompilationReport, NativeCompileError, NativeCompileLimits,
    NativeCompilerConfiguration, emit_checked_compact_object,
};

pub(super) const FRAME: &str = r#"+> sequence
frame-chunks-at(bytes<[u8]>, input<[u8]>, at<u64>, end<u64>) => (out<[u8]>) :=
  remaining := end - at
  length := ((remaining < 7u64)? | true => remaining | false => 7u64)
  header := sequence/append-le-bytes(bytes, length, 2u8)
  payload := sequence/append-sublist(header, input, at, length)
  next := at + length
  out := ((next == end)? | true => payload | false => frame-chunks-at(payload, input, next, end)).
empty := sequence/with-capacity(0u8, 0u64)
frame-chunks-at(empty, input<[u8]>, 0u64, sequence/length(input))
"#;
pub(super) fn config() -> NativeCompilerConfiguration {
    NativeCompilerConfiguration::capture([
        ("MECH_COMPACT_BRANCH_ON_ZERO".into(), "".into()),
        ("MECH_TERMINAL_BYTE_APPENDS".into(), "".into()),
    ])
}
fn limits() -> NativeCompileLimits {
    NativeCompileLimits {
        max_nodes: 131_072,
        max_inputs: 1,
        max_outputs: 1,
        ..Default::default()
    }
}
fn compile(
    a: &ProgramArtifact,
    name: &str,
    report: Option<&mut NativeCompilationReport>,
) -> Result<CheckedCompactObject, NativeCompileError> {
    emit_checked_compact_object(
        a,
        &mech_stdlib::source_catalog(),
        &config(),
        limits(),
        name,
        report,
    )
}

// Both the iteration and destination hosts use these framing oracles.
#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub(super) mod framing {
    use crate::{
        compact_linked_host::{Host, digest},
        stored_writer_qualification,
    };
    use std::fs;

    const ENTRY: &str = "empty := sequence/with-capacity(0u8, 0u64)\nwritten := block-write-stored(empty, 0u64, 0u64, input<[u8]>, 0u64, sequence/length(input), 1u64)\nwritten.bytes\n";
    pub(crate) const SIZES: &[usize] = &[0, 1, 65_535, 65_536, 131_071, 1_769_446];
    pub(super) fn stored() -> String {
        let text = format!("{}{ENTRY}", stored_writer_qualification::COMPONENTS);
        assert_eq!(text.len(), 28_305);
        assert_eq!(
            digest(text.as_bytes()),
            "d55da11cae3a571bab74ffe80e54acae5d76f732f318a67cba177ce77532763f"
        );
        text
    }
    pub(crate) fn data(n: usize) -> Vec<u8> {
        (0..n).map(|i| ((i + 3) & 255) as u8).collect()
    }
    pub(crate) fn reference(input: &[u8], chunk: usize, header: usize, stored: bool) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut at = 0;
        loop {
            let end = input.len().min(at + chunk);
            let length = (end - at) as u16;
            if stored {
                bytes.push(u8::from(end == input.len()));
                bytes.extend(length.to_le_bytes());
                bytes.extend((!length).to_le_bytes());
            } else if header > 0 {
                bytes.extend(length.to_le_bytes());
            }
            bytes.extend(&input[at..end]);
            if end == input.len() {
                return bytes;
            }
            at = end;
        }
    }
    pub(super) fn check_iteration_outputs(host: &Host, form: &str) {
        let fixture = stored_writer_qualification::fixture();
        for (name, chunk, header, sizes) in [
            ("stored", 65_535, 5, SIZES),
            ("frame", 7, 2, &[0, 1, 7, 8, 15][..]),
            ("plain", 7, 0, &[0, 8][..]),
            ("retry", 65_535, 5, &[65_536][..]),
        ] {
            for &n in sizes {
                let input = data(n);
                let bytes = fs::read(host.project().join(format!("{name}-{n}.out"))).unwrap();
                let writer = chunk == 65_535;
                assert_eq!(
                    bytes,
                    reference(&input, chunk, header, writer),
                    "{name} {n}"
                );
                if writer {
                    assert_eq!(
                        miniz_oxide::inflate::decompress_to_vec(&bytes).unwrap(),
                        input
                    );
                    if matches!(n, 0 | 1 | 65_535 | 65_536) {
                        let case = fixture["cases"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .find(|v| v["name"] == format!("final-{n}"))
                            .expect("maintained golden case");
                        assert_eq!(bytes, stored_writer_qualification::golden(case));
                    }
                }
                println!(
                    "iteration-output form={form} program={name} n={n} bytes={} input_sha256={} output_sha256={} inflated={writer}",
                    bytes.len(),
                    digest(&input),
                    digest(&bytes)
                );
            }
        }
    }
    pub(super) const LINK: &str = r#"
fn main(){
    for name in ["stored","frame","plain"]{
        let object=std::path::PathBuf::from(format!("{name}.o"));
        println!("cargo:rerun-if-changed={}",object.display());
        println!("cargo:rustc-link-arg={}",object.canonicalize().unwrap().display());
    }
}"#;
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
#[test]
fn linked_stored_and_framing_programs() {
    use super::compact_linked_host::{Host, digest};
    use framing::{LINK, check_iteration_outputs, stored};
    use mech_engine::native_artifact::{
        NativeCollectionPrimitive as Op, NativeIterationAction as Action,
        lower_native_program_artifact,
    };
    use std::{fs, path::PathBuf};

    let driver = include_str!("compact_checked_iteration_driver.rs");
    let mut host = Host::new("bounded-iteration-witness", driver, LINK);
    fs::write(
        host.project().join("src/compact_backing_probe.rs"),
        include_str!("compact_backing_probe.rs"),
    )
    .unwrap();
    let parent = std::env::var_os("MECH_TEST_COMPACT_PARENT_ITERATION_OBJECTS").map(PathBuf::from);
    if let Some(parent) = &parent {
        for form in ["source", "bytecode"] {
            let dir = parent.join(form);
            super::compact_linked_host::check_retained(
                &dir,
                ["stored.o", "frame.o", "plain.o", "header.rs"].map(str::to_owned),
            );
            host.write_driver_with_constants(
                driver,
                &fs::read_to_string(dir.join("header.rs")).unwrap(),
            );
            for name in ["stored", "frame", "plain"] {
                let file = format!("{name}.o");
                fs::copy(dir.join(&file), host.project().join(file)).unwrap();
            }
            let label = format!("parent-{form}");
            host.run(&label);
            check_iteration_outputs(&host, &label);
        }
        if std::env::var_os("MECH_TEST_COMPACT_RETAINED_ONLY").is_some() {
            return;
        }
    }
    let sources = [
        ("stored", stored()),
        ("frame", FRAME.into()),
        ("plain", FRAME.replace("length, 2u8", "length, 0u8")),
    ];
    let prepared: Vec<_> = sources
        .iter()
        .map(|(name, src)| (*name, artifacts(src).0))
        .collect();
    let mut originals = std::collections::BTreeMap::new();
    for (idx, form) in ["source", "bytecode"].into_iter().enumerate() {
        let export = std::env::var_os("MECH_TEST_COMPACT_ITERATION_EXPORT")
            .map(|dir| PathBuf::from(dir).join(form));
        if let Some(dest) = &export {
            fs::create_dir_all(dest).unwrap();
        }
        for (name, pair) in &prepared {
            let a = &pair[idx];
            let mut report = NativeCompilationReport::default();
            let compact =
                compile(a, name, Some(&mut report)).unwrap_or_else(|e| panic!("{name}: {e}"));
            let plain = compile(a, name, None).unwrap();
            assert_eq!(compact.object_bytes(), plain.object_bytes());
            let c = compact.contract();
            assert_eq!(
                (c.format_version(), c.work_policy_version(), c.input_count()),
                (2, 2, 1)
            );
            let json = report.json(&serde_json::Value::Null);
            let facts =
                &json["object_attempts"].as_array().unwrap().last().unwrap()["checked_resources"];
            assert!(facts.is_object());
            let mbc = mech_engine::encode_program_artifact_bytecode_v1(a).unwrap();
            let obj = digest(compact.object_bytes());
            if idx == 0 {
                originals.insert(*name, (obj.clone(), facts.clone()));
            } else {
                assert_eq!(originals[name], (obj.clone(), facts.clone()));
            }
            println!(
                "iteration-object form={form} program={name} source={} bytecode={} object={obj} stack={} code={} fixed={} mutations={} facts={facts}",
                digest(
                    sources
                        .iter()
                        .find(|(n, _)| n == name)
                        .unwrap()
                        .1
                        .as_bytes()
                ),
                digest(&mbc),
                c.native_stack_bytes(),
                c.generated_code_bytes(),
                c.fixed_work(),
                c.append_site_count()
            );
            fs::write(
                host.project().join(format!("{name}.o")),
                compact.object_bytes(),
            )
            .unwrap();
            if let Some(parent) = &parent {
                let dir = parent.join(form);
                assert_eq!(
                    compact.object_bytes(),
                    fs::read(dir.join(format!("{name}.o"))).unwrap()
                );
                assert_eq!(
                    mbc.as_slice(),
                    fs::read(dir.join(format!("{name}.mbc"))).unwrap()
                );
                println!(
                    "v2-compatible form={form} witness={name} object={}",
                    digest(compact.object_bytes())
                );
            }
            if let Some(dest) = &export {
                fs::write(dest.join(format!("{name}.o")), compact.object_bytes()).unwrap();
                fs::write(dest.join(format!("{name}.mbc")), mbc).unwrap();
            }
            if *name == "stored" {
                let plan =
                    lower_native_program_artifact(a, &mech_stdlib::source_catalog()).unwrap();
                let origins: Vec<_> = plan
                    .blocks()
                    .iter()
                    .enumerate()
                    .filter_map(|(site, b)| match b.action() {
                        Action::LibraryCall {
                            template, operands, ..
                        } if template.primitive() == Op::SequenceAppend
                            && !plan.constants().iter().any(|c| c.value() == operands[1]) =>
                        {
                            Some(site)
                        }
                        _ => None,
                    })
                    .collect();
                let [origin] = origins.as_slice() else {
                    panic!("header-append sites {origins:?}")
                };
                let header = format!("const HEADER_ORIGIN: u64 = {origin};\n");
                host.write_driver_with_constants(driver, &header);
                if let Some(dest) = &export {
                    fs::write(dest.join("header.rs"), header).unwrap();
                }
            }
        }
        host.run(form);
        check_iteration_outputs(&host, form);
    }
}

#[test]
fn rejected_two_loan_loop_reports_reachable_plan_families() {
    use mech_engine::native_artifact::lower_native_program_artifact;

    // A distinct borrowed prefix is legal. Break only the progress proof,
    // keeping the two input roles and the very same loop body.
    let valid = FRAME.replace(
        "sequence/with-capacity(0u8, 0u64)",
        "sequence/reserve(prefix<[u8]>, 0u64)",
    );
    let invalid = valid.replace("next := at + length", "next := at + 1u64");
    let catalog = mech_stdlib::source_catalog();
    let config = config();
    let limits = NativeCompileLimits {
        max_inputs: 2,
        ..limits()
    };
    let mut previous = None;
    let mut report = NativeCompilationReport::default();
    for (control, artifact) in artifacts(&valid).0.iter().zip(artifacts(&invalid).0) {
        emit_checked_compact_object(
            control,
            &catalog,
            &config,
            limits,
            "two_loans",
            Some(&mut report),
        )
        .expect("a borrowed prefix can seed a bounded traversal");
        assert!(
            report
                .json(&serde_json::Value::Null)
                .get("checked_admission_inventory")
                .is_none()
        );
        let error = emit_checked_compact_object(
            &artifact,
            &catalog,
            &config,
            limits,
            "two_loans",
            Some(&mut report),
        )
        .err()
        .expect("the cursor must advance by the certified chunk");
        assert!(
            matches!(&error, NativeCompileError::InvalidPlan { reason, .. }
                if reason.contains("bounded latch must carry cursor plus certified chunk")),
            "{error}"
        );

        let unobserved =
            emit_checked_compact_object(&artifact, &catalog, &config, limits, "two_loans", None)
                .err()
                .expect("diagnostics must not affect admission");
        assert_eq!(error.to_string(), unobserved.to_string());

        let report = report.json(&serde_json::Value::Null);
        let plans = &report["checked_admission_inventory"];
        let plan = lower_native_program_artifact(&artifact, &catalog).unwrap();
        let facts = plan.facts();
        let reachable = (0..plan.blocks().len())
            .filter(|&site| facts.is_reachable(site as u32).unwrap())
            .count();
        assert_eq!(plans["reachable_blocks"], reachable);
        let operations = plans["reachable_operations"].as_object().unwrap();
        assert_eq!(
            operations
                .values()
                .map(|v| v.as_u64().unwrap())
                .sum::<u64>(),
            reachable as u64
        );
        let layouts = plans["reachable_value_layouts"].as_object().unwrap();
        assert_eq!(
            layouts
                .values()
                .map(|v| v[0].as_u64().unwrap())
                .sum::<u64>(),
            plans["reachable_values"]
        );
        let mut producers = 0;
        for entry in layouts.values() {
            let example = &entry[1];
            let value = u32::try_from(example["value"].as_u64().unwrap()).unwrap();
            for site in example["producer_sites"].as_array().unwrap() {
                let site = u32::try_from(site.as_u64().unwrap()).unwrap();
                assert!(facts.is_reachable(site).unwrap());
                assert!(
                    facts
                        .definition_sites(value)
                        .unwrap()
                        .iter()
                        .any(|d| d.site() == Some(site))
                );
                producers += 1;
            }
        }
        assert!(producers > 0);
        assert_eq!(plans["loops"].as_array().unwrap().len(), 1);
        assert_eq!(
            plans["ownership"]["public_inputs"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(plans["generated_helpers"]["status"], "not assessed");
        if let Some(prior) = previous.replace(plans.clone()) {
            assert_eq!(prior, *plans);
        }
    }
}

#[test]
fn unsupported_recurrences_and_accumulator_paths_are_refused() {
    let duplicate = "  twice := sequence/append-sublist(payload, input, at, length)\n";
    let failure = "  failure := 1u64 / (end - end)\n  final := sequence/append-le-bytes(twice, failure, 1u8)\n";
    let with_second_span = |suffix: &str, value: &str| {
        FRAME
            .replace("  next :=", &format!("{duplicate}{suffix}  next :="))
            .replace(
                "true => payload | false => frame-chunks-at(payload",
                &format!("true => {value} | false => frame-chunks-at({value}"),
            )
    };
    let nested = FRAME.replace(
        "frame-chunks-at(bytes",
        "count-at(i<u64>) => (result<u64>) :=\n  result := ((i == 0u64)? | true => 0u64 | false => count-at(i - 1u64)).\nframe-chunks-at(bytes"
    ).replace("header := sequence/append-le-bytes(bytes, length,",
              "header := sequence/append-le-bytes(bytes, count-at(length),");
    let cases = [
        (FRAME.replace("7u64", "0u64"), "positive", true),
        (
            FRAME.replace("input, next, end)", "input, at, end)"),
            "cursor",
            true,
        ),
        (
            FRAME.replace("input, next, end)", "input, next, end - 1u64)"),
            "invariant public end",
            true,
        ),
        (
            FRAME.replace(
                "true => remaining | false => 7u64",
                "true => 7u64 | false => remaining",
            ),
            "clipped minimum",
            false,
        ),
        (FRAME.replace("next == end", "at == end"), "equality", false),
        (
            with_second_span("", "twice"),
            "multiple payload spans",
            false,
        ),
        (
            with_second_span(failure, "final"),
            "multiple payload spans",
            false,
        ),
        (
            FRAME.replace(
                "frame-chunks-at(empty, input<[u8]>",
                "frame-chunks-at(input<[u8]>, input",
            ),
            "seed",
            false,
        ),
        (
            FRAME.replace(
                "frame-chunks-at(empty, input<[u8]>, 0u64, sequence/length(input))",
                "data := input<[u8]>\n((sequence/length(data) == 0u64)? | true => empty | false => frame-chunks-at(empty, data, 0u64, sequence/length(data)))",
            ),
            "certified traversal finish",
            true,
        ),
        (nested, "additional or nested", false),
    ];
    for (text, reason, both) in cases {
        for a in artifacts(&text).0.iter().take(if both { 2 } else { 1 }) {
            let err = compile(a, "refused", None)
                .err()
                .expect("unchecked shape admitted");
            assert!(
                matches!(&err,NativeCompileError::InvalidPlan{node:Some(_),reason:r} if r.contains(reason)),
                "expected {reason}: {err}"
            );
            println!("bounded-refusal {err}");
        }
    }
}

#[test]
fn equivalent_unsigned_minimum_and_zero_identities_share_the_certificate() {
    for comparison in ["remaining <= 7u64", "7u64 >= remaining"] {
        let source = FRAME.replace("remaining < 7u64", comparison).replace(
            "next := at + length",
            "next := (at + 0u64) + (length - 0u64)",
        );
        let pair = artifacts(&source).0;
        let mut report = NativeCompilationReport::default();
        let result = compile(&pair[0], "equivalent", Some(&mut report)).unwrap();
        assert_eq!(result.contract().format_version(), 2);
        let facts = &report.json(&serde_json::Value::Null)["object_attempts"][0]["checked_resources"]
            ["clipped_progress"];
        assert_eq!(facts["K"], 7);
    }
}
