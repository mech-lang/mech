use super::{
    artifacts,
    compact_linked_host::{Host, digest},
};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Op, NativeIterationAction as Action, NativeMatchAction as Scalar,
    NativeScalarOp, lower_native_program_artifact,
};
use mech_gpu::native_artifact::{
    NativeCompilationReport, NativeCompileLimits, NativeCompilerConfiguration,
    emit_checked_compact_object,
};
use std::{fs, process::Command};

const APPEND: &str =
    include_str!("../../../../tests/fixtures/compiler/compact-profile-package/checked-append.mec");
const WITNESSES: &[(&str, &str)] = &[
    ("uint", "(left<u64> + right<u64>) / divisor<u64>\n"),
    (
        "signed",
        "(enabled<bool>? | true => left<i64> / divisor<i64> | false => left<i64>)\n",
    ),
    ("sum", "left<f64> + right<f64>\n"),
    ("less", "left<f64> < right<f64>\n"),
    ("append", APPEND),
    (
        "serial",
        "+> sequence\nsequence/append(sequence/append(input<[u8]>, 1u8), 2u8)\n",
    ),
    (
        "lengths",
        "+> sequence\nsequence/length(left<[u8]>) + sequence/length(right<[u8]>)\n",
    ),
    (
        "read",
        "xs := input<[u8]>\nvalue<u64> := xs[position<u64>]\nvalue\n",
    ),
];
fn configuration() -> NativeCompilerConfiguration {
    NativeCompilerConfiguration::capture([
        ("MECH_COMPACT_BRANCH_ON_ZERO".into(), "".into()),
        ("MECH_TERMINAL_BYTE_APPENDS".into(), "".into()),
    ])
}
#[test]
fn linked_source_and_decoded_checked_calls() {
    let driver = include_str!("compact_checked_driver.rs");
    let mut host = Host::new("compact-invocation-witness", driver, LINK);
    fs::write(
        host.project().join("src/compact_backing_probe.rs"),
        include_str!("compact_backing_probe.rs"),
    )
    .unwrap();
    let parent = std::env::var_os("MECH_TEST_COMPACT_PARENT_OBJECTS").map(std::path::PathBuf::from);
    if let Some(parent) = &parent {
        for form in ["source", "bytecode"] {
            let dir = parent.join(form);
            super::compact_linked_host::check_retained(
                &dir,
                WITNESSES
                    .iter()
                    .map(|(name, _)| format!("{name}.o"))
                    .chain(["origins.rs".to_owned()]),
            );
            let origins = fs::read_to_string(dir.join("origins.rs")).unwrap();
            host.write_driver_with_constants(driver, &origins);
            for (name, _) in WITNESSES {
                let file = format!("{name}.o");
                fs::copy(dir.join(&file), host.project().join(file)).unwrap();
            }
            host.run(&format!("parent-{form}"));
        }
        if std::env::var_os("MECH_TEST_COMPACT_RETAINED_ONLY").is_some() {
            return;
        }
    }
    let config = configuration();
    let catalog = mech_stdlib::source_catalog();
    let mut sources = Vec::new();
    for &(name, source) in WITNESSES {
        sources.push((name, source, artifacts(source).0));
    }
    for (form, which) in ["source", "bytecode"].into_iter().zip(0..) {
        let mut origins = String::new();
        for (name, source, pair) in &sources {
            let artifact = &pair[which];
            let plan = lower_native_program_artifact(artifact, &catalog).unwrap();
            let object = emit_checked_compact_object(
                artifact,
                &catalog,
                &config,
                NativeCompileLimits::default(),
                name,
                None,
            )
            .unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(object.module_symbol(), format!("mech_compact_{name}_v1"));
            let contract = object.contract();
            let values: Vec<_> = plan.inputs().iter().map(|p| p.name()).collect();
            println!(
                "form={form} name={name} inputs={values:?} output={:?} heap={} stack={} fixed_work={} append_sites={} code={} object_sha256={} bytecode_sha256={} source_sha256={}",
                contract.output().kind,
                contract.uses_heap(),
                contract.native_stack_bytes(),
                contract.fixed_work(),
                contract.append_site_count(),
                contract.generated_code_bytes(),
                digest(object.object_bytes()),
                digest(&mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap()),
                digest(source.as_bytes())
            );
            for (site, block) in plan.blocks().iter().enumerate() {
                let label = match block.action() {
                    Action::Scalar(Scalar::Primitive {
                        op: NativeScalarOp::U64Add,
                        ..
                    }) if *name == "uint" => Some("ADD"),
                    Action::Scalar(Scalar::Primitive {
                        op: NativeScalarOp::U64Div,
                        ..
                    }) => Some("DIV"),
                    Action::Scalar(Scalar::Primitive {
                        op: NativeScalarOp::I64Div,
                        ..
                    }) => Some("SIGNED_DIV"),
                    Action::LibraryCall { template, .. }
                        if *name == "read" && template.primitive() == Op::MatrixScalarAccess =>
                    {
                        Some("READ")
                    }
                    Action::LibraryCall {
                        template, operands, ..
                    } if *name == "append"
                        && template.primitive() == Op::SequenceAppend
                        && plan.constants().iter().any(|c| {
                            c.value() == operands[1]
                                && matches!(c.constant().data(), mech_core::ValueData::U8(1))
                        }) =>
                    {
                        Some("APPEND_SHORT")
                    }
                    _ => None,
                };
                if let Some(label) = label {
                    origins.push_str(&format!("const {label}:u64={site};\n"));
                }
            }
            if *name == "append" {
                assert_eq!(contract.append_site_count(), 2);
                let mut report = NativeCompilationReport::default();
                let again = emit_checked_compact_object(
                    artifact,
                    &catalog,
                    &config,
                    NativeCompileLimits::default(),
                    name,
                    Some(&mut report),
                )
                .unwrap();
                assert_eq!(again.object_bytes(), object.object_bytes());
                let observation = &report.json(&serde_json::Value::Null)["object_attempts"][0]["checked_resources"];
                println!("form={form} terminal_resource_facts={observation}");
                let bodies = observation["functions"].as_array().unwrap();
                let named = |name: &str| bodies.iter().find(|b| b["name"] == name).unwrap();
                let adapter = named("argument adapter");
                let wrapper = named("mech_compact_closed_v2");
                let fallback = named("mech_compact_closed_checked");
                assert!(
                    adapter["calls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|c| c == &wrapper["name"])
                );
                assert!(
                    wrapper["calls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|c| c == &fallback["name"])
                );
                assert_eq!(
                    contract.native_stack_bytes(),
                    [adapter, wrapper, fallback]
                        .iter()
                        .map(|f| f["frame"].as_u64().unwrap())
                        .sum::<u64>()
                );
                assert!(
                    observation["maximum_copies"].as_u64().unwrap() <= contract.append_site_count()
                );
                let stack = contract.native_stack_bytes();
                for (limit, ok) in [(stack, true), (stack - 1, false)] {
                    let result = emit_checked_compact_object(
                        artifact,
                        &catalog,
                        &config,
                        NativeCompileLimits {
                            max_stack_bytes: limit,
                            ..Default::default()
                        },
                        name,
                        None,
                    );
                    assert_eq!(result.is_ok(), ok);
                }
            }
            let path = host.project().join(format!("{name}.o"));
            fs::write(&path, object.object_bytes()).unwrap();
            if let Some(dir) = std::env::var_os("MECH_TEST_COMPACT_EXPORT") {
                let dir = std::path::PathBuf::from(dir).join(form);
                fs::create_dir_all(&dir).unwrap();
                fs::copy(&path, dir.join(format!("{name}.o"))).unwrap();
                fs::write(
                    dir.join(format!("{name}.mbc")),
                    mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap(),
                )
                .unwrap();
            }
            if let Some(parent) = &parent {
                let dir = parent.join(form);
                let raw = object.object_bytes();
                assert_eq!(
                    fs::read(dir.join(format!("{name}.o"))).unwrap(),
                    raw,
                    "{form} {name} object changed"
                );
                assert_eq!(
                    fs::read(dir.join(format!("{name}.mbc"))).unwrap(),
                    mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap(),
                    "{form} {name} bytecode changed"
                );
                let offset = raw
                    .windows(8)
                    .position(|magic| magic == b"MCCTRT01")
                    .unwrap();
                let length = 136 + 56 * (1 + contract.input_count());
                let contract_hash = digest(&raw[offset..offset + length]);
                println!(
                    "v1-compatible form={form} witness={name} object={} contract={contract_hash}",
                    digest(raw)
                );
            }
            if cfg!(target_os = "macos") {
                let output = Command::new("nm")
                    .args(["-gUj"])
                    .arg(&path)
                    .output()
                    .unwrap();
                assert!(output.status.success());
                assert_eq!(
                    String::from_utf8(output.stdout).unwrap().trim(),
                    format!("_{}", object.module_symbol())
                );
            }
        }
        if let Some(dir) = std::env::var_os("MECH_TEST_COMPACT_EXPORT") {
            fs::write(
                std::path::PathBuf::from(dir).join(form).join("origins.rs"),
                &origins,
            )
            .unwrap();
        }
        if let Some(parent) = &parent {
            assert_eq!(
                fs::read_to_string(parent.join(form).join("origins.rs")).unwrap(),
                origins
            );
        }
        host.write_driver_with_constants(driver, &origins);
        host.run(form);
    }
}
const LINK: &str = r#"
fn main(){
    assert_eq!(std::env::var_os("HOST"),std::env::var_os("TARGET"));
    for name in ["uint","signed","sum","less","append","serial","lengths","read"]{
        let path=std::path::PathBuf::from(format!("{name}.o"));
        println!("cargo:rerun-if-changed={}",path.display());
        println!("cargo:rustc-link-arg={}",path.canonicalize().unwrap().display());
    }
}
"#;
