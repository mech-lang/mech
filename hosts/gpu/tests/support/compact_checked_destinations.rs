//! Borrowed-prefix byte construction through the ordinary checked entry.
use super::compact_linked_host::Host;
use super::{
    artifacts,
    compact_checked_iteration::{FRAME, config},
    compact_linked_host::digest,
};
use mech_engine::ProgramArtifact;
use mech_gpu::native_artifact::{
    CheckedCompactObject, NativeCompilationReport, NativeCompileError, NativeCompileLimits,
    emit_checked_compact_object,
};
use std::{collections::BTreeMap, fs, path::PathBuf};

use super::compress_qualification::assembly;
#[path = "compact_checked_destinations_inventory.rs"]
mod inventory;

const BYPASS: &str = r#"data := input<[u8]>
n := sequence/length(data)
ready := sequence/reserve(prefix<[u8]>, 0u64)
((n == 0u64)?
  | true => sequence/append-le-bytes(ready, 0u64, 2u8)
  | false => frame-chunks-at(ready, data, 0u64, n))
"#;
const MULTI: &str = r#"extra := auxiliary<[u8]>
enabled := marker<bool>
base := prefix<[u8]>
data := input<[u8]>
n := sequence/length(data)
ready := sequence/reserve(base, 0u64)
first := ((sequence/length(extra) == 0u64)? | true => 0u8 | false => extra[1u64])
tag := (enabled? | true => first | false => 0u8)
tagged := sequence/append(ready, tag)
((n == 0u64)?
  | true => sequence/append-le-bytes(tagged, 0u64, 2u8)
  | false => frame-chunks-at(tagged, data, 0u64, n))
"#;
fn framing(entry: &str) -> String {
    let (function, _) = FRAME.split_once("\nempty :=").unwrap();
    format!("{function}\n{entry}")
}
fn limits(ports: usize) -> NativeCompileLimits {
    NativeCompileLimits {
        max_nodes: 131_072,
        max_inputs: ports as u64,
        max_outputs: 1,
        max_definition_table_bytes: 256 * 1024 * 1024,
        ..Default::default()
    }
}
fn emit(
    a: &ProgramArtifact,
    name: &str,
    report: Option<&mut NativeCompilationReport>,
) -> Result<CheckedCompactObject, NativeCompileError> {
    emit_checked_compact_object(
        a,
        &mech_stdlib::source_catalog(),
        &config(),
        limits(a.inputs().len()),
        name,
        report,
    )
}
fn stored() -> String {
    let src = format!(
        "{}deflate-store-uncompressed(input<[u8]>, output<[u8]>)\n",
        assembly::COMPONENTS
    );
    assert_eq!(src.len(), 164248);
    assert_eq!(
        digest(src.as_bytes()),
        "d365946e2a355d09b3f1903ee09b4ce855a4cd82eea0be48f917637fd34a5bef"
    );
    src
}
fn plain_frame(ordinary: &str) -> String {
    ordinary.replace("2u8)", "0u8)").replace(
        "  header := sequence/append-le-bytes(bytes,",
        "  room := sequence/reserve(bytes, 0u64)\n  header := sequence/append-le-bytes(room,",
    )
}
fn programs() -> Vec<(&'static str, String)> {
    let ordinary = framing(BYPASS);
    let plain = plain_frame(&ordinary);
    let epilogue = BYPASS.replace("((n == 0u64)?", "framed := ((n == 0u64)?");
    let reordered = BYPASS
        .replace(
            "data := input<[u8]>",
            "base := prefix<[u8]>\ndata := input<[u8]>",
        )
        .replace("reserve(prefix<[u8]>,", "reserve(base,");
    let division = BYPASS
        .replace(
            "ready := sequence/reserve(prefix<[u8]>, 0u64)",
            r#"ready := sequence/reserve(prefix<[u8]>, n + 2u64 * (n / 7u64 + 1u64))
divisor<u64> := ready[1u64]
stamp := 1u64 / divisor
tagged := sequence/append-le-bytes(ready, stamp, 1u8)"#,
        )
        .replace("bytes(ready, 0u64", "bytes(tagged, 0u64")
        .replace("chunks-at(ready, data", "chunks-at(tagged, data");
    vec![
        ("frame", ordinary),
        ("plain", plain),
        (
            "epilogue",
            framing(&format!("{epilogue}sequence/append(framed, 254u8)\n")),
        ),
        ("multi", framing(MULTI)),
        ("permuted", framing(MULTI)),
        ("reordered", framing(&reordered)),
        ("division", framing(&division)),
        ("stored", stored()),
    ]
}

fn prepared(name: &str, source: &str) -> [ProgramArtifact; 2] {
    let pair = artifacts(source).0;
    if name != "permuted" {
        return pair;
    }
    let a = &pair[0];
    let mut draft = mech_engine::ProgramArtifactDraft {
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
    let names = port_roles(a);
    let order = if names == [3, 2, 0, 1] {
        [2, 3, 1, 0]
    } else {
        [3, 2, 0, 1]
    };
    for (i, tag) in order.into_iter().enumerate() {
        let old = names.iter().position(|&t| t == tag).unwrap();
        let mut input = a.inputs()[old].clone();
        input.input = mech_core::InputId(i as u32);
        draft.slots[input.slot.get() as usize].producer =
            mech_engine::ProducerReference::Input(input.input);
        draft.inputs[i] = input;
    }
    let source = draft.finalize().unwrap();
    assert_ne!(source.revision(), a.revision());
    let wire = mech_engine::encode_program_artifact_bytecode_v1(&source).unwrap();
    [
        source,
        mech_engine::decode_program_artifact_bytecode_v1(&wire).unwrap(),
    ]
}
fn port_roles(a: &ProgramArtifact) -> Vec<u8> {
    a.inputs()
        .iter()
        .map(|p| {
            match mech_engine::decode_source_input_name(&p.name)
                .as_deref()
                .unwrap_or(&p.name)
            {
                "input" => 0,
                "prefix" | "output" => 1,
                "auxiliary" => 2,
                "marker" => 3,
                name => panic!("unexpected witness input {name}"),
            }
        })
        .collect()
}
#[test]
fn payload_invariance_survives_reserve_but_not_a_substituted_backedge() {
    let plain = plain_frame(&framing(BYPASS));
    let swapped = plain.replace(
        "frame-chunks-at(payload, input,",
        "frame-chunks-at(payload, bytes,",
    );
    assert_ne!(swapped, plain);
    for artifact in artifacts(&plain).0 {
        emit(&artifact, "plain", None).unwrap();
    }
    for artifact in artifacts(&swapped).0 {
        let err = emit(&artifact, "substituted", None)
            .err()
            .expect("changed payload was admitted");
        assert!(
            matches!(
                err,
                NativeCompileError::InvalidPlan {
                    node: Some(_),
                    reason: "payload source must be the invariant public input",
                }
            ),
            "{err}"
        );
    }
}

#[test]
fn public_roles_and_growth_come_from_the_program() {
    let renamed = framing(BYPASS)
        .replace("frame-chunks-at", "collect-chunks")
        .replace("prefix<[u8]>", "leading<[u8]>")
        .replace("data := input<[u8]>", "data := incoming<[u8]>")
        .replace("7u64", "11u64")
        .replace("2u8)", "3u8)");
    for (form, a) in ["source", "bytecode"]
        .into_iter()
        .zip(&artifacts(&renamed).0)
    {
        let mut report = NativeCompilationReport::default();
        let object = emit(a, "renamed", Some(&mut report)).unwrap();
        assert_eq!(object.contract().format_version(), 3);
        let json = report.json(&serde_json::Value::Null);
        let proof = &json["object_attempts"].as_array().unwrap().last().unwrap()["checked_resources"]
            ["clipped_progress"];
        for (role, name) in [("length_input", "incoming"), ("prefix_input", "leading")] {
            let port = proof[role].as_u64().unwrap() as usize;
            let actual = mech_engine::decode_source_input_name(&a.inputs()[port].name).unwrap();
            assert_eq!(actual, name);
        }
        assert_eq!(
            (
                proof["K"].as_u64(),
                proof["B"].as_u64(),
                proof["G"].as_u64()
            ),
            (Some(11), Some(3), Some(3))
        );
        println!("destination-renamed form={form} proof={proof}");
    }
}

type Case = (&'static str, usize, &'static str, bool, usize);
fn cases() -> Vec<Case> {
    let mut v = Vec::new();
    for name in ["frame", "plain", "reordered"] {
        for n in [0, 1, 7, 8, 15] {
            v.push((name, n, "generic", false, 0));
        }
    }
    for n in [0, 8] {
        v.push(("epilogue", n, "generic", false, 0));
    }
    for name in ["multi", "permuted"] {
        for n in [0, 8, 15] {
            for enabled in [false, true] {
                for len in [0, 1, 4096] {
                    v.push((name, n, "generic", enabled, len));
                }
            }
        }
    }
    for &n in super::compact_checked_iteration::framing::SIZES {
        for prefix in ["empty", "external"] {
            v.push(("stored", n, prefix, false, 0));
        }
    }
    for prefix in ["external", "part", "same"] {
        v.push(("stored", 8, prefix, false, 0));
    }
    v.push(("division", 8, "one", false, 0));
    v
}
fn expected((name, n, prefix, enabled, aux): Case) -> (Vec<u8>, Vec<u8>, usize) {
    use super::compact_checked_iteration::framing::{data, reference};
    let input = data(n);
    let mut bytes = match prefix {
        "generic" => vec![9, 8],
        "one" => vec![1],
        "empty" => vec![],
        "external" => vec![17, 34, 51],
        "part" => input[..3].to_vec(),
        "same" => input.clone(),
        _ => unreachable!(),
    };
    let p = bytes.len();
    if matches!(name, "multi" | "permuted") {
        bytes.push(if enabled && aux != 0 { 42 } else { 0 });
    }
    if name == "division" {
        bytes.push(1);
    }
    let stored = name == "stored";
    bytes.extend(reference(
        &input,
        if stored { 65_535 } else { 7 },
        if name == "plain" { 0 } else { 2 },
        stored,
    ));
    if name == "epilogue" {
        bytes.push(254);
    }
    (input, bytes, p)
}
fn check_outputs(host: &Host, form: &str, schedule: &[Case]) {
    let fixture = super::stored_writer_qualification::fixture();
    for (i, &case) in schedule.iter().enumerate() {
        let (name, n, kind, enabled, aux) = case;
        let (input, want, prefix) = expected(case);
        let actual = fs::read(host.project().join(format!("case-{i}.out"))).unwrap();
        assert_eq!(actual, want, "{name}/{n}/{kind}");
        if name == "stored" {
            let suffix = &actual[prefix..];
            assert_eq!(
                miniz_oxide::inflate::decompress_to_vec(suffix).unwrap(),
                input
            );
            if matches!(n, 0 | 1 | 65_535 | 65_536) {
                let golden = fixture["cases"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|v| v["name"] == format!("final-{n}"))
                    .unwrap();
                assert_eq!(suffix, super::stored_writer_qualification::golden(golden));
            }
        }
        println!(
            "destination-output form={form} case={i} program={name} n={n} prefix={kind} enabled={enabled} auxiliary={aux} bytes={} input_sha256={} output_sha256={}",
            actual.len(),
            digest(&input),
            digest(&actual)
        );
    }
    for (name, prefix) in [("stored", "external"), ("division", "one")] {
        let (input, want, p) = expected((
            name,
            if name == "stored" { 65_536 } else { 8 },
            prefix,
            false,
            0,
        ));
        let got = fs::read(host.project().join(format!("retry-{name}.out"))).unwrap();
        assert_eq!(got, want);
        if name == "stored" {
            assert_eq!(
                miniz_oxide::inflate::decompress_to_vec(&got[p..]).unwrap(),
                input
            );
        }
    }
}
fn origin(a: &ProgramArtifact, name: &str) -> (usize, serde_json::Value) {
    use mech_engine::native_artifact::{
        NativeCollectionPrimitive as Op, NativeIterationAction as Action,
        NativeMatchAction as Scalar, NativeScalarOp,
        lower_native_program_artifact_with_definition_table_limit,
    };
    let p = lower_native_program_artifact_with_definition_table_limit(
        a,
        &mech_stdlib::source_catalog(),
        limits(a.inputs().len()).max_definition_table_bytes,
    )
    .unwrap();
    let facts = p.facts();
    let sites = p
        .blocks()
        .iter()
        .enumerate()
        .filter(|(site, _)| facts.is_reachable(*site as u32).unwrap())
        .filter_map(|(site, b)| match b.action() {
            Action::LibraryCall { template, .. }
                if name == "stored" && template.primitive() == Op::SequenceReserve =>
            {
                Some(site)
            }
            Action::Scalar(Scalar::Primitive {
                op: NativeScalarOp::U64Div,
                operands,
                ..
            }) if name == "division"
                && p.constants().iter().any(|c| {
                    c.value() == operands[0]
                        && matches!(c.constant().data(), mech_core::ValueData::U64(1))
                }) =>
            {
                Some(site)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [site] = sites.as_slice() else {
        panic!("ambiguous {name} error sites {sites:?}")
    };
    (*site, serde_json::json!(p.blocks()[*site].origin()))
}
#[test]
fn linked_generic_and_stored_destinations() {
    let schedule = cases();
    let inputs = programs()
        .into_iter()
        .map(|(n, s)| {
            let pair = prepared(n, &s);
            (n, s, pair)
        })
        .collect::<Vec<_>>();
    let names = inputs.iter().map(|p| p.0).collect::<Vec<_>>();
    let link = format!(
        r#"fn main() {{
        for name in {names:?} {{
            let file=std::path::PathBuf::from(format!("{{name}}.o"));
            println!("cargo:rerun-if-changed={{}}",file.display());
            println!("cargo:rustc-link-arg={{}}",file.canonicalize().unwrap().display());
        }}
    }}"#
    );
    let driver = include_str!("compact_checked_destinations_driver.rs");
    let mut host = Host::new("compact-borrowed-destinations", driver, &link);
    fs::write(
        host.project().join("src/compact_backing_probe.rs"),
        include_str!("compact_backing_probe.rs"),
    )
    .unwrap();
    let parent =
        std::env::var_os("MECH_TEST_COMPACT_PARENT_DESTINATION_OBJECTS").map(PathBuf::from);
    if let Some(parent) = &parent {
        for form in ["source", "bytecode"] {
            let dir = parent.join(form);
            super::compact_linked_host::check_retained(
                &dir,
                names
                    .iter()
                    .map(|name| format!("{name}.o"))
                    .chain(["origins-and-roles.rs".to_owned()]),
            );
            let constants = fs::read_to_string(dir.join("origins-and-roles.rs")).unwrap();
            host.write_driver_with_constants(driver, &constants);
            for name in &names {
                let file = format!("{name}.o");
                fs::copy(dir.join(&file), host.project().join(&file)).unwrap();
            }
            let label = format!("parent-{form}");
            host.run(&label);
            check_outputs(&host, &label, &schedule);
        }
        if std::env::var_os("MECH_TEST_COMPACT_RETAINED_ONLY").is_some() {
            return;
        }
    }
    let mut originals = BTreeMap::new();
    for (i, form) in ["source", "bytecode"].into_iter().enumerate() {
        let mut constants =
            format!("const CASES: &[(&str,usize,&str,bool,usize)]=&{schedule:?};\n");
        let dest = std::env::var_os("MECH_TEST_COMPACT_DESTINATIONS_EXPORT")
            .map(|d| PathBuf::from(d).join(form));
        if let Some(d) = &dest {
            fs::create_dir_all(d).unwrap();
        }
        for (name, src, pair) in &inputs {
            let a = &pair[i];
            let mut report = NativeCompilationReport::default();
            let obj =
                emit(a, name, Some(&mut report)).unwrap_or_else(|e| panic!("{name}/{form}: {e}"));
            let raw = obj.object_bytes();
            let contract = obj.contract();
            assert_eq!(
                (contract.format_version(), contract.work_policy_version()),
                (3, 3)
            );
            let start = raw.windows(8).position(|v| v == b"MCCTRT03").unwrap();
            let record = &raw[start..start + 200 + 56 * (contract.input_count() + 1)];
            let coeff: Vec<_> = record[136..200]
                .chunks_exact(8)
                .map(|w| u64::from_le_bytes(w.try_into().unwrap()))
                .collect();
            let expected_growth = match *name {
                "frame" | "reordered" => [7, 2, 2],
                "plain" => [7, 0, 0],
                "epilogue" | "multi" | "permuted" | "division" => [7, 3, 2],
                "stored" => [65_535, 5, 6],
                _ => unreachable!(),
            };
            assert_eq!(coeff[2..5], expected_growth, "{name} source growth");
            let ports = port_roles(a);
            assert_eq!(ports[coeff[0] as usize], 0);
            assert_eq!(ports[coeff[1] as usize], 1);
            if *name == "permuted" {
                assert!(coeff[0] >= 2 && coeff[1] >= 2);
            }
            let json = report.json(&serde_json::Value::Null);
            let selected =
                &json["object_attempts"].as_array().unwrap().last().unwrap()["checked_resources"];
            let proof = &selected["clipped_progress"];
            for (j, k) in [
                "length_input",
                "prefix_input",
                "K",
                "B",
                "G",
                "F",
                "Cp",
                "Cs",
            ]
            .iter()
            .enumerate()
            {
                assert_eq!(proof[*k].as_u64(), Some(coeff[j]), "{name} {k}");
            }
            let id = name.to_ascii_uppercase();
            constants += &format!(
                "const {id}_PORTS:&[u8]=&{ports:?};\nconst {id}_WORDS:[u64;8]={coeff:?};\n"
            );
            let error_origin = matches!(*name, "stored" | "division").then(|| {
                let (site, source) = origin(a, name);
                constants += &format!("const {id}_ORIGIN:u64={site};\n");
                serde_json::json!({"site":site, "source":source,
                    "operation":if *name == "stored" {"SequenceReserve"} else {"U64Div"}})
            });
            let mbc = mech_engine::encode_program_artifact_bytecode_v1(a).unwrap();
            let facts = serde_json::json!({"program":name,"source":digest(src.as_bytes()),"bytecode":digest(&mbc),"object":digest(raw),"contract":digest(record),"ports":ports,"coefficients":coeff,"selected":selected,"error_origin":error_origin,"fixed":contract.fixed_work(),"stack":contract.native_stack_bytes(),"code":contract.generated_code_bytes()});
            if i == 0 {
                originals.insert(*name, (raw.to_vec(), facts.clone()));
            } else {
                assert_eq!(originals[name], (raw.to_vec(), facts.clone()));
            }
            println!("destination-object form={form} {facts}");
            if let Some(parent) = &parent {
                let dir = parent.join(form);
                assert_eq!(raw, fs::read(dir.join(format!("{name}.o"))).unwrap());
                assert_eq!(mbc, fs::read(dir.join(format!("{name}.mbc"))).unwrap());
                println!(
                    "v3-compatible form={form} witness={name} object={}",
                    digest(raw)
                );
            }
            fs::write(host.project().join(format!("{name}.o")), raw).unwrap();
            if let Some(d) = &dest {
                fs::write(d.join(format!("{name}.o")), raw).unwrap();
                fs::write(d.join(format!("{name}.mbc")), mbc).unwrap();
                fs::write(
                    d.join(format!("{name}.json")),
                    serde_json::to_vec_pretty(&facts).unwrap(),
                )
                .unwrap();
            }
        }
        if let Some(parent) = &parent {
            assert_eq!(
                constants,
                fs::read_to_string(parent.join(form).join("origins-and-roles.rs")).unwrap(),
            );
        }
        host.write_driver_with_constants(driver, &constants);
        if let Some(d) = &dest {
            fs::write(d.join("origins-and-roles.rs"), &constants).unwrap();
        }
        host.run(form);
        check_outputs(&host, form, &schedule);
    }
}

#[test]
fn borrowed_destinations_refuse_unproved_paths() {
    let base = framing(BYPASS);
    let two_spans = base
        .replace(
            "  next :=",
            "  twice := sequence/append-sublist(payload, input, at, length)\n  next :=",
        )
        .replace(
            "true => payload | false => frame-chunks-at(payload",
            "true => twice | false => frame-chunks-at(twice",
        );
    let bypass = "sequence/append-le-bytes(ready, 0u64, 2u8)";
    let reserve = "ready := sequence/reserve(prefix<[u8]>, 0u64)";
    let entry = "frame-chunks-at(ready, data, 0u64, n)";
    let result = "true => payload | false => frame-chunks-at(payload";
    let stale = base
        .replace(
            "  next :=",
            "  stale := sequence/append(header, 4u8)\n  next :=",
        )
        .replace("true => payload | false =>", "true => stale | false =>");
    let failing = two_spans
        .replace(
            "  next :=",
            r#"  fail := 1u64 / (end - end)
  final := sequence/append-le-bytes(twice, fail, 1u8)
  next :="#,
        )
        .replace(
            "true => twice | false => frame-chunks-at(twice",
            "true => final | false => frame-chunks-at(final",
        );
    // Both arms have the original public schema. The condition reads the
    // constructed row so the reachable loop is part of the admission decision.
    let built = base
        .replace("data := input", "base := prefix<[u8]>\ndata := input")
        .replace("reserve(prefix<[u8]>,", "reserve(base,")
        .replace("((n == 0u64)?", "built := ((n == 0u64)?");
    let borrowed =
        format!("{built}((sequence/length(built) == 0u64)? | true => base | false => base)\n");
    let owned_result = "bounded result must publish the latest owned accumulator";
    let current = "mutation must extend the current owned accumulator";
    let invariant = "bounded chunk requires invariant public end and clipped minimum";
    let one_span = "multiple payload spans on a traversal path";
    let cases = [
        ("borrowed result", owned_result, borrowed),
        ("reserve only", owned_result, base.replace(bypass, "ready")),
        (
            "stale result",
            owned_result,
            base.replace(result, "true => header | false => frame-chunks-at(payload"),
        ),
        ("stale mutation", current, stale),
        (
            "ambiguous prefix",
            "destination requires one distinct public prefix loan",
            base.replace(
                reserve,
                r#"choice := (marker<bool>? | true => prefix<[u8]> | false => other<[u8]>)
ready := sequence/reserve(choice, 0u64)"#,
            ),
        ),
        (
            "second destination",
            current,
            base.replace(
                reserve,
                r#"other := sequence/append(auxiliary<[u8]>, 1u8)
ready := sequence/reserve(prefix<[u8]>, sequence/length(other))"#,
            ),
        ),
        (
            "unrelated span source",
            invariant,
            base.replace(entry, "frame-chunks-at(ready, auxiliary<[u8]>, 0u64, n)"),
        ),
        (
            "span outside loop",
            "uncertified payload span",
            base.replace(bypass, "sequence/append-sublist(ready, data, 0u64, n)"),
        ),
        ("duplicate span", one_span, two_spans),
        ("duplicate span on error path", one_span, failing),
        (
            "changed recurrence",
            "bounded latch must carry cursor plus certified chunk",
            base.replace("next := at + length", "next := at + 1u64"),
        ),
        (
            "changed end",
            invariant,
            base.replace(entry, "frame-chunks-at(ready, data, 0u64, n + 1u64)"),
        ),
        ("dynamic chunk", invariant, base.replace("7u64", "end")),
        (
            "second loop",
            "bounded iteration excludes additional or nested loops",
            base.replace(
                reserve,
                r#"first := frame-chunks-at(prefix<[u8]>, data, 0u64, n)
ready := sequence/reserve(first, 0u64)"#,
            ),
        ),
    ];
    for (obligation, reason, text) in cases {
        for (form, a) in ["source", "bytecode"].into_iter().zip(&artifacts(&text).0) {
            let err = emit(a, "refused", None)
                .err()
                .unwrap_or_else(|| panic!("admitted {obligation}/{form}"));
            assert!(
                matches!(&err, NativeCompileError::InvalidPlan { node: Some(_), reason: r } if *r == reason),
                "{obligation}/{form}: {err}"
            );
            println!("destination-refusal obligation={obligation:?} form={form} error={err}");
        }
    }
}
