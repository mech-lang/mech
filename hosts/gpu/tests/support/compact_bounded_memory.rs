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

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
const WEIGHTED_SOURCE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/compiler/compact-profile-package/weighted.mec"
));

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[test]
fn widening_requires_invariant_views_and_the_exact_returned_accumulator() {
    let config = NativeCompilerConfiguration::capture([
        ("MECH_WIDENING_REDUCTION".into(), "1".into()),
    ]);
    let catalog = mech_stdlib::source_catalog();
    for (before, after) in [
        ("weighted-sum(cal, weights, coeff, index +", "weighted-sum(coeff, weights, cal, index +"),
        ("| false => total).", "| false => total + 1u64)."),
    ] {
        assert_eq!(WEIGHTED_SOURCE.matches(before).count(), 1);
        let changed = WEIGHTED_SOURCE.replace(before, after);
        for artifact in artifacts(&changed).0 {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            assert!(meta.get("widening_reductions").is_none(), "{after}");
        }
    }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[test]
fn linked_shifted_weights_check_all_three_views_and_the_accumulator() {
    let config = NativeCompilerConfiguration::capture([
        ("MECH_WIDENING_REDUCTION".into(), "1".into()),
    ]);
    let catalog = mech_stdlib::source_catalog();
    let mut host = Host::new("compact-weighted-sum", WEIGHTED_DRIVER, LINK);
    // A one-bit shift fits each scalar product but allows the full sum
    // to overflow. The general checked loop must remain in that case.
    for (shift, selected) in [(13, true), (9, true), (1, false)] {
        let program = WEIGHTED_SOURCE.replace("13u64", &format!("{shift}u64"));
        host.write_driver_with_constants(WEIGHTED_DRIVER, &format!("const SHIFT: u32 = {shift};"));
        for (kind, artifact) in ["source", "bytecode"].into_iter().zip(artifacts(&program).0) {
            let (object, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            ).unwrap();
            assert_eq!(meta["symbol"], "mech_compact_closed_v2");
            assert_eq!(meta["concrete_heap_context"], true);
            assert_eq!(meta["input_words"], 12);
            assert_eq!(meta["output_words"], 6);
            for (i, name) in ["input", "output"].into_iter().enumerate() {
                let port = &meta["inputs"][i];
                assert_eq!(port["input_offset"], 6 * i);
                let decoded = mech_engine::decode_source_input_name(port["name"].as_str().unwrap());
                assert_eq!(decoded.as_deref(), Some(name));
            }
            if selected {
                assert_eq!(meta["widening_reductions"].as_array().unwrap().len(), 2);
            } else {
                assert!(meta.get("widening_reductions").is_none());
            }
            fs::write(host.project().join("program.o"), object).unwrap();
            host.run(kind);
        }
    }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
const WEIGHTED_DRIVER: &str = r#"
use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::compact_runtime::{Heap, NativeStatus, OwnerStorage};
use std::ffi::c_void;
unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64)
        -> NativeStatus;
}
fn main() {
    let a: [u32; 19] = [17,3,u32::MAX,8,500,0,901,45,1,11,23,70003,98,61,3,20,81,1,9];
    let b: [u32; 19] = [60000,8191,u32::MAX,99999,7,0,10,65671,1234567,123,32,47000,7,31,127,1025,8192,80,30000];
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let prefix = [23u8, 41, 77];
    for len in 0..=36 {
        let input: Vec<u8> = (0..len).map(|i| (i * 71 + len + 3) as u8).collect();
        let mut records = OwnerStorage::default();
        let mut heap = Heap::try_with_owner_storage_and_budget(&mut records, &budget).unwrap();
        let n = input.len() as u64;
        let packet = [
            input.as_ptr() as u64, n, n, 1, n, 0,
            prefix.as_ptr() as u64, 3, 3, 1, 3, 0,
        ];
        let mut out = [0; 6];
        // SAFETY: the two validated input rows remain live and disjoint
        // from the exclusive heap and result words during this call.
        let status = unsafe {
            mech_compact_closed_v2((&mut heap as *mut Heap).cast(), packet.as_ptr(), out.as_mut_ptr())
        };
        if n == 33 {
            assert_ne!(status.status, 0, "overflow in the original checked recurrence");
        } else {
            assert_eq!((status.status, status.origin), (0, 0));
            // SAFETY: the successful entry returns exactly one owned byte row.
            let row = unsafe { heap.take_u8_owned(out).unwrap() };
            let mut expected = prefix.to_vec();
            for (factors, cal, from, seed) in [(&a, &b, 0, n), (&b, &a, 3, 0)] {
                let mut total = seed;
                for i in from..factors.len() {
                    let byte = input.get(i).copied().unwrap_or(0);
                    let weight = u64::from(byte) + u64::from(cal[i] >> SHIFT);
                    total += u64::from(factors[i]) * weight;
                }
                expected.extend_from_slice(&total.to_le_bytes());
            }
            assert_eq!(row.as_slice(), expected, "input length {n}");
        }
        heap.discard_private();
        drop(heap);
        assert_eq!(budget.used_bytes(), 0);
    }
    println!("37 input lengths including short rows, vector tails and checked overflow passed");
}
"#;

#[test]
fn every_successful_range_visit_must_push_before_reserving_the_whole_row() {
    let config = NativeCompilerConfiguration::capture([("MECH_COMPACT_BRANCH_ON_ZERO".into(), "".into())]);
    let catalog = mech_stdlib::source_catalog();
    let mut host = Host::new("compact-range-capacity", RANGE_DRIVER, LINK);
    for (filter, filtered) in [("", false), (", i < 9u64", true)] {
        let program = format!(
            "[((i == 7u64)? | true => 83u8 | false => 29u8) | i <- 3u64..=end<u64>{filter}]\n"
        );
        host.write_driver_with_constants(RANGE_DRIVER, &format!("const FILTERED: bool = {filtered};"));
        for (kind, artifact) in ["source", "bytecode"].into_iter().zip(artifacts(&program).0) {
            let (object, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            ).unwrap();
            assert_eq!(meta["input_words"], 1);
            assert_eq!(meta["output_words"], 6);
            assert_eq!(meta["concrete_heap_context"], true);
            fs::write(host.project().join("program.o"), object).unwrap();
            host.run(kind);
        }
    }
}

const RANGE_DRIVER: &str = r#"
use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::compact_runtime::{ALLOCATION, Heap, NativeStatus, OwnerStorage};
use std::ffi::c_void;
unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64)
        -> NativeStatus;
}
fn main() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    for end in [3u64, 6, 7, 8, 9, 19, 43, 257] {
        let mut records = OwnerStorage::default();
        let mut heap = Heap::try_with_owner_storage_and_budget(&mut records, &budget).unwrap();
        let base = budget.used_bytes();
        let expected: Vec<u8> = (3..=end).filter(|&i| !FILTERED || i < 9)
            .map(|i| if i == 7 { 83 } else { 29 }).collect();
        let n = expected.len() as u64;
        let mut out = [0; 6];
        let run = |heap: &mut Heap<'_>, out: &mut [u64; 6]| {
            // SAFETY: the linked entry accepts the live end word and
            // publishes its owned byte row to a separate six-word slot.
            unsafe {
                mech_compact_closed_v2((heap as *mut Heap).cast(), &end, out.as_mut_ptr())
            }
        };
        if !FILTERED {
            let hold = budget.reserve_capacity(budget.limit_bytes() - base - n + 1).unwrap();
            assert_eq!(run(&mut heap, &mut out).status, ALLOCATION);
            heap.discard_private();
            assert_eq!(budget.used_bytes(), base + hold.capacity_bytes());
            drop(hold);
        }
        let available = if FILTERED { 64 } else { n };
        let hold = budget.reserve_capacity(budget.limit_bytes() - base - available).unwrap();
        let status = run(&mut heap, &mut out);
        assert_eq!((status.status, status.origin), (0, 0), "end {end}");
        // SAFETY: a successful call transfers the only live byte owner.
        let row = unsafe { heap.take_u8_owned(out).unwrap() };
        assert_eq!(row.as_slice(), expected);
        if !FILTERED {
            assert_eq!(row.capacity(), n as usize);
            assert_eq!(heap.counters.payload_requests, 1);
        } else {
            assert!(row.capacity() <= 8);
        }
        drop(row);
        drop(hold);
        assert_eq!(budget.used_bytes(), base);
    }
    assert_eq!(budget.used_bytes(), 0);
    println!("filtered={FILTERED}, eight range lengths, repeated budget checks passed");
}
"#;

#[test]
fn linked_block_return_checks_completed_width_before_publication() {
    let source = r#"columns(width<u64>) => <[f64]:2,2> :=
  [[1.0; 2.0] | j <- 1u64..=width].
columns(len<u64>)
"#;
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    let mut host = Host::new("compact-block-width", BLOCK_WIDTH_DRIVER, LINK);
    for (kind, artifact) in ["source", "bytecode"].into_iter().zip(artifacts(source).0) {
        let (object, metadata) = emit_compact_closed_object_with_configuration_for_diagnostic(
            &artifact, &catalog, &config, false, None,
        )
        .unwrap();
        assert_eq!(metadata["symbol"], "mech_compact_closed_v2");
        assert_eq!(metadata["input_words"], 1);
        assert_eq!(metadata["output_words"], 6);
        fs::write(host.project().join("program.o"), object).unwrap();
        host.run(kind);
    }
}

const BLOCK_WIDTH_DRIVER: &str = r#"
use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::compact_runtime::{Heap, INVALID, NativeStatus, OwnerStorage};
use std::ffi::c_void;
unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64)
        -> NativeStatus;
}
fn main() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut records = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut records, &budget).unwrap();
    let base = budget.used_bytes();
    for width in [2u64, 1, 3, 0, 2] {
        let mut output = [0u64; 6];
        // SAFETY: the linked entry has one U64 argument and one six-word matrix
        // result. Both packets and the exclusive heap live through the call.
        let status = unsafe {
            mech_compact_closed_v2(((&mut heap) as *mut Heap).cast(), &width, output.as_mut_ptr())
        };
        if width == 2 {
            assert_eq!(status.status, 0);
            assert_eq!([output[1], output[3], output[4]], [4, 2, 2]);
        } else {
            assert_eq!(status.status, INVALID, "width {width}");
        }
        heap.discard_private();
        assert_eq!(budget.used_bytes(), base);
    }
}
"#;
