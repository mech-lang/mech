//! Link the actual configured compact objects to their runtime-only host.
use super::artifacts;
use super::compact_linked_host::{Host, digest};
use mech_gpu::native_artifact::{
    NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
};
use std::fs;
const SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/compiler/compact-profile-package/checked-append.mec"
));

#[test]
fn linked_append_denies_and_recovers_with_retained_output() {
    let mut host = Host::new("compact-memory-witness", DRIVER, LINK);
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
        fs::write(host.project().join("program.o"), &object).unwrap();
        println!("input={input} object_sha256={}", digest(&object));
        host.run(input);
    }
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
