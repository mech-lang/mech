//! Link the actual configured compact objects to their runtime-only host.
use super::artifacts;
use mech_build::{
    CargoInvocation, GeneratedDependency, NativeProjectManifest, parse_cargo_build_messages,
    render_native_project_manifest,
};
use mech_gpu::native_artifact::{
    NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
};
use sha2::{Digest, Sha256};
use std::{fs, io::Cursor, path::Path, process::Command};

const SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/compiler/compact-profile-package/checked-append.mec"
));

#[test]
fn linked_append_denies_and_recovers_with_retained_output() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let temporary = tempfile::tempdir().unwrap();
    let project = temporary.path();
    let binary = "compact-memory-witness";
    let manifest = NativeProjectManifest::new(
        binary,
        binary,
        vec![
            GeneratedDependency::workspace("mech-core", "mech_core", "src/core", [] as [&str; 0])
                .unwrap(),
            GeneratedDependency::workspace(
                "mech-gpu",
                "mech_gpu",
                "hosts/gpu",
                ["canonical-native-program-runtime"],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    let manifest_path = project.join("Cargo.toml");
    fs::write(
        &manifest_path,
        render_native_project_manifest(&manifest, project, Some(workspace)).unwrap(),
    )
    .unwrap();
    fs::copy(workspace.join("Cargo.lock"), project.join("Cargo.lock")).unwrap();
    fs::create_dir(project.join("src")).unwrap();
    fs::write(project.join("src/main.rs"), DRIVER).unwrap();
    fs::write(project.join("build.rs"), LINK).unwrap();
    fs::write(project.join("program.o"), []).unwrap();

    let mut resolve = CargoInvocation::resolve_lockfile(&manifest_path, true)
        .with_current_dir(project)
        .command();
    capture(&mut resolve);
    let mut build = CargoInvocation::build(
        &manifest_path,
        binary,
        None,
        project.join("target"),
        true,
        true,
    )
    .unwrap()
    .with_current_dir(project)
    .command();
    build
        .env("CARGO_BUILD_JOBS", "1")
        .env("RUSTFLAGS", "-D warnings")
        .env_remove("MECH_INLINE_OWNER_RECORDS");

    let config = NativeCompilerConfiguration::capture([
        ("MECH_COMPACT_BRANCH_ON_ZERO".into(), "".into()),
        ("MECH_TERMINAL_BYTE_APPENDS".into(), "".into()),
    ]);
    let catalog = mech_stdlib::source_catalog();
    for (input, artifact) in ["source", "bytecode"].into_iter().zip(artifacts(SOURCE).0) {
        let (object, metadata) = emit_compact_closed_object_with_configuration_for_diagnostic(
            &artifact, &catalog, &config, false, None,
        )
        .unwrap();
        assert_eq!(metadata["symbol"], "mech_compact_closed_v2");
        assert_eq!(metadata["concrete_heap_context"], true);
        assert_eq!(metadata["input_words"], 6);
        assert_eq!(metadata["output_words"], 6);
        assert_eq!(
            metadata["terminal_byte_appends"]["routes"][0]["allocation_site"],
            8
        );
        fs::write(project.join("program.o"), &object).unwrap();
        let messages = capture(&mut build);
        let linked = parse_cargo_build_messages(Cursor::new(messages))
            .unwrap()
            .select_binary(binary)
            .unwrap()
            .executable;
        println!(
            "input={input} object_sha256={} runtime_host_sha256={}",
            digest(&object),
            digest(&fs::read(&linked).unwrap()),
        );
        let output = capture(&mut Command::new(linked));
        print!("{}", String::from_utf8(output).unwrap());
    }
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn capture(command: &mut Command) -> Vec<u8> {
    println!("{command:?}");
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{command:?} exited {}\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    println!("exit=0");
    output.stdout
}

const LINK: &str = r#"
fn main() {
    assert_eq!(std::env::var_os("HOST"), std::env::var_os("TARGET"));
    let object = std::path::Path::new("program.o").canonicalize().unwrap();
    println!("cargo:rerun-if-changed=program.o");
    println!("cargo:rustc-link-arg={}", object.display());
}
"#;

const DRIVER: &str = r#"
use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::compact_runtime::{
    ALLOCATION, Counters, Heap, NativeStatus, Owner, OwnerStorage, View,
};
use std::{ffi::c_void, mem::{align_of, offset_of, size_of}};

unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64)
        -> NativeStatus;
}

fn call(heap: &mut Heap<'_>, input: &View, output: &mut View) -> NativeStatus {
    // SAFETY: Rust owns the live heap, the exact linked U8 entry, and both
    // disjoint six-word packets for the entire synchronous call.
    unsafe { mech_compact_closed_v2((heap as *mut Heap).cast(), input.as_ptr(), output.as_mut_ptr()) }
}

fn main() {
    println!("layout Heap={}/{} Counters={}/{} Owner={}/{} OwnerStorage={}/{} View={}/{} counters={} payload_requests={} owner_references={}",
        size_of::<Heap<'static>>(), align_of::<Heap<'static>>(),
        size_of::<Counters>(), align_of::<Counters>(),
        size_of::<Owner>(), align_of::<Owner>(),
        size_of::<OwnerStorage>(), align_of::<OwnerStorage>(),
        size_of::<View>(), align_of::<View>(),
        offset_of!(Heap<'static>, counters), offset_of!(Counters, payload_requests),
        offset_of!(Owner, references));

    let budget = ManagedMemoryBudget::new(64 * 1024);
    let bytes = [11u8, 22, 33, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let input = [bytes.as_ptr() as u64, 3, bytes.len() as u64, 1, 3, 0];
    let sentinel = [0xcafe; 6];
    let (first, last) = {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
        let baseline = budget.used_bytes();
        let mut output = sentinel;
        let status = call(&mut heap, &input, &mut output);
        assert_eq!((status.status, status.origin), (0, 0));
        let first = unsafe { heap.take_u8_owned(output).unwrap() };
        assert_eq!(first.as_slice(), [11, 22, 33, 1]);
        assert_eq!(first.capacity(), 16);
        heap.discard_private();
        assert_eq!(budget.used_bytes(), baseline + 16);

        let pressure = budget.reserve_capacity(budget.limit_bytes() - budget.used_bytes()).unwrap();
        output = sentinel;
        let denied = call(&mut heap, &input, &mut output);
        assert_eq!((denied.status, denied.origin), (ALLOCATION, 8));
        assert_eq!(output, sentinel);
        assert_eq!(first.as_slice(), [11, 22, 33, 1]);
        assert_eq!(bytes, [11, 22, 33, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        heap.discard_private();
        assert_eq!(budget.used_bytes(), budget.limit_bytes());
        drop(pressure);
        assert_eq!(budget.used_bytes(), baseline + 16);

        let retry = call(&mut heap, &input, &mut output);
        assert_eq!((retry.status, retry.origin), (0, 0));
        let last = unsafe { heap.take_u8_owned(output).unwrap() };
        assert_eq!(last.as_slice(), [11, 22, 33, 1]);
        assert_eq!(last.capacity(), 16);
        assert_eq!(first.as_slice(), last.as_slice());
        assert_eq!(bytes, [11, 22, 33, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        assert_eq!(budget.used_bytes(), baseline + 32);
        println!("statuses=0/{},0x{:x}/{},0/{} infrastructure_bytes={} retained_after_cleanup={}",
            status.origin, denied.status, denied.origin, retry.origin, baseline, budget.used_bytes());
        (first, last)
    };
    assert_eq!(first.as_slice(), [11, 22, 33, 1]);
    assert_eq!(last.as_slice(), first.as_slice());
    assert_eq!(budget.used_bytes(), 32);
    drop(first);
    assert_eq!(budget.used_bytes(), 16);
    drop(last);
    assert_eq!(budget.used_bytes(), 0);
    println!("retained_after_heap_bytes=32 after_first_release=16 after_final_release=0");
}
"#;
