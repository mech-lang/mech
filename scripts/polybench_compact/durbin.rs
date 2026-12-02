//! The Durbin prepared lane calls the same entire owned-result entry as the whole lane.
use super::*;

#[cfg(durbin_controls)]
include!("durbin_oracle.rs");

pub(super) fn prepared(label: &str, inputs: &Bindings, expected: &[u64], timed: bool) {
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    let mut output = [u64::MAX; OUTPUT_WORDS];
    let raw = black_box(inputs.input.as_ptr());
    let result = black_box(output.as_mut_ptr());
    let context = (&mut heap as *mut Heap<'_>).cast();
    let mut allocations = AllocationCount::default();
    if timed {
        flush_cache();
    }
    let start = timed.then(Instant::now);
    // SAFETY: the caller retains every initialized input and gives this complete
    // Object an exclusive heap and a distinct result descriptor until return.
    let status = allocations.track(|| unsafe { mech_compact_closed_v2(context, raw, result) });
    let elapsed = seconds(start);
    inspect_status(label, status);
    inspect(&output, expected);
    #[cfg(all(automatic_storage, allocation_probe))]
    {
        println!(
            "logical {} {} {} {} {}",
            heap.counters.payload_requests,
            heap.counters.requested_payload_bytes,
            heap.counters.initialized_bytes_copied,
            heap.counters.zeroed_bytes,
            heap.counters.peak_payload_bytes
        );
        println!("allocator {} {}", allocations.calls, allocations.bytes);
    }
    let [Output::Matrix(offset, _, _)] = OUTPUTS else {
        unreachable!()
    };
    let owner = output[offset + 5] as *mut Owner;
    if !owner.is_null() {
        // SAFETY: this successful heap-issued output owns one caller reference.
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owner) }, 0);
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    if timed {
        println!("sample {:.17e}", elapsed.as_secs_f64());
    }
}

#[cfg(durbin_controls)]
pub(crate) fn run() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [role, rest @ ..] = args.as_slice() else {
        panic!("missing role")
    };
    assert!(matches!(role.as_str(), "whole" | "prepared"));
    let mode = rest.first().map(String::as_str).unwrap_or("sample");
    assert!(matches!(mode, "check" | "changed" | "sample"));
    #[cfg(all(automatic_storage, allocation_probe))]
    assert_ne!(mode, "sample");
    let mut bindings = Bindings::new();
    let labels: &[&str] = if mode == "changed" {
        &["warm", "changed", "retry"]
    } else {
        &["warm", "actual"]
    };
    for &label in labels {
        bindings.restore();
        let changed = label == "changed";
        if changed {
            bindings.arrays[R_INDEX].reverse();
        }
        let expected = if changed { CHANGED } else { EXPECTED };
        let timed = label == "actual" && mode == "sample";
        if role == "whole" {
            if timed {
                flush_cache();
            }
            whole(label, &bindings, expected, timed);
        } else {
            prepared(label, &bindings, expected, timed);
        }
        for (i, (cells, &(_, _, _, old))) in bindings.arrays.iter().zip(MATRICES).enumerate() {
            if changed && i == R_INDEX {
                assert!(cells.iter().rev().eq(old));
            } else {
                assert_eq!(cells, old);
            }
        }
    }
}
