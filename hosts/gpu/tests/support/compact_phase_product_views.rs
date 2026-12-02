#![allow(dead_code, unused_imports)]
#[path = "../../src/native_artifact/compact_runtime/mod.rs"]
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, OwnerStorage, View};
use std::{
    ffi::c_void,
    slice,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

static ENTERED: AtomicUsize = AtomicUsize::new(0);
static RETURNED: AtomicUsize = AtomicUsize::new(0);
#[unsafe(no_mangle)]
pub extern "C" fn mech_compact_profile_phase_call(_header: u64, returned: u64) {
    if returned == 0 {
        ENTERED.fetch_add(1, Relaxed);
    } else {
        RETURNED.fetch_add(1, Relaxed);
    }
}

unsafe extern "C" {
    fn mech_compact_closed_v2(
        heap: *mut c_void,
        inputs: *const u64,
        output: *mut u64,
    ) -> NativeStatus;
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap();
    let number = |s: String| s.parse::<usize>().unwrap();
    let mut input = vec![0; number(args.next().unwrap())];
    let output_words = number(args.next().unwrap());
    let matrices: [[f64; 4]; 4] = [
        [1.0, 7.0, -3.0, 2.0],
        [2.0, -4.0, 3.0, 5.0],
        [1.0, 3.0, 2.0, 4.0],
        [8.0, 9.0, 10.0, 11.0],
    ];
    let original = matrices;
    for values in &matrices {
        let pos = number(args.next().unwrap());
        if pos != usize::MAX {
            input[pos..pos + 6].copy_from_slice(&[values.as_ptr() as u64, 4, 4, 2, 2, 0]);
        }
    }
    let gain = number(args.next().unwrap());
    let count = number(args.next().unwrap());
    input[gain] = 0.5f64.to_bits();
    input[count] = 1;
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    let mut output = vec![u64::MAX; output_words];
    let status = unsafe {
        mech_compact_closed_v2(
            (&mut heap as *mut Heap<'_>).cast(),
            input.as_ptr(),
            output.as_mut_ptr(),
        )
    };
    assert_eq!(status.status, 0, "{mode}, origin {}", status.origin);
    let mut expected = vec![[-7.0_f64, -19.0, 20.0, -18.0]];
    expected.push(match mode.as_str() {
        "shared" => [0.5, 7.0, -3.0, 2.0],
        "phase-consumes-alias" => [0.5, -3.0, 7.0, 2.0],
        _ => [0.5, 9.0, 10.0, 11.0],
    });
    if mode == "escaping" {
        expected.push([1.0, -3.0, 7.0, 2.0]);
    }
    assert_eq!(output.len(), 6 * expected.len());
    for (packet, values) in output.chunks_exact(6).zip(expected) {
        let [data, n, capacity, rows, cols, _owner]: View = packet.try_into().unwrap();
        assert_eq!((n, rows, cols), (4, 2, 2));
        assert!(n <= capacity && data != 0 && data % 8 == 0);
        // All inputs and the invocation heap still own the successful result backing.
        let actual = unsafe { slice::from_raw_parts(data as *const u64, n as usize) };
        assert_eq!(actual, values.map(f64::to_bits), "{mode}");
    }
    assert_eq!(matrices, original);
    assert_eq!(ENTERED.load(Relaxed), 1, "{mode}");
    assert_eq!(RETURNED.load(Relaxed), 1, "{mode}");
    println!("requests {}", heap.counters.payload_requests);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}
