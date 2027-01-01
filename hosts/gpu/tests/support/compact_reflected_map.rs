//! Link against an observed compact Object and compare actual stores to the simultaneous source map.
include!("compact_runtime_import.rs");
#[path = "../../src/native_artifact/compact_runtime/work_diagnostic.rs"]
mod work_diagnostic;
use compact_runtime::{Heap, NativeStatus, Owner, OwnerStorage, mech_compact_release_owner};

unsafe extern "C" {
    fn mech_compact_closed_v2(
        heap: *mut std::ffi::c_void,
        inputs: *const u64,
        output: *mut u64,
    ) -> NativeStatus;
}

fn source(r: &[f64; 40], mut y: [f64; 40], count: usize) -> [u64; 40] {
    let mut alpha = 0.0 - r[0];
    let mut beta = 1.0;
    y[0] = alpha;
    for k in 1..count {
        beta = (1.0 - alpha * alpha) * beta;
        let mut sum = 0.0;
        for i in 0..k {
            sum += r[k - 1 - i] * y[i];
        }
        alpha = (0.0 - (r[k] + sum)) / beta;
        let old = y;
        for i in 0..k {
            y[i] = old[i] + alpha * old[k - 1 - i];
        }
        y[k] = alpha;
    }
    y.map(f64::to_bits)
}

fn main() {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .map(|n| n.parse().unwrap())
        .collect();
    let [header, map, r_at, y_at, n_at] = args[..] else {
        panic!("metadata bindings")
    };
    let r: [f64; 40] = std::array::from_fn(|i| (((i * 7) % 19) as f64 - 8.0) / 128.0);
    let y: [f64; 40] = std::array::from_fn(|i| 8.0 + i as f64);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    for (count, shared, overflow) in (0..=41).map(|n| (n, false, false)).chain([
        (3, true, false),
        (2, false, true),
        (2, false, false),
        (40, false, false),
    ]) {
        // A finite next coefficient overflows only in the reflected product.
        // This must not write either the first cell or the endpoint.
        let mut r = r;
        if overflow {
            r[0] = 1.5;
            r[1] = f64::MAX;
        }
        let mut input = [0; 13];
        let r_bits = r.map(f64::to_bits);
        let y_bits = y.map(f64::to_bits);
        let current_y = if shared { &r_bits } else { &y_bits };
        for (at, values) in [(r_at, &r_bits), (y_at, current_y)] {
            input[at..at + 6].copy_from_slice(&[values.as_ptr() as u64, 40, 40, 40, 1, 0]);
        }
        input[n_at] = count as u64;
        let mut output = [u64::MAX; 6];
        let (status, rows) = work_diagnostic::collect(&mut heap, |h| {
            // SAFETY: the current descriptors reference live, aligned 40-cell arrays, and output has six disjoint words.
            unsafe {
                mech_compact_closed_v2(
                    (h as *mut Heap<'_>).cast(),
                    input.as_ptr(),
                    output.as_mut_ptr(),
                )
            }
        });
        let visits = rows
            .get(&Some(map as u32))
            .map_or(0, |row| row.materialized_cells);
        let expected = if overflow {
            0
        } else {
            (2..=count.min(40)).sum::<usize>() as u64
        };
        assert_eq!(visits, expected, "selected cells at cutoff {count}");
        // The last, out-of-range pivot leaves the bounded prefix before
        // the dot. Ordinary replay builds its row and one-cell sum before
        // r[k] fails. Neither allocation belongs to the reflected writer.
        let replay = if count == 41 { 2 } else { 0 };
        if !overflow {
            assert_eq!(
                rows.values().map(|r| r.payload_requests).sum::<u64>(),
                1 + replay
            );
        }
        if let Some(writer) = rows.get(&Some(map as u32)) {
            assert_eq!(writer.payload_requests, 0);
            assert_eq!(writer.emitted_copy_bytes, 0);
        }
        if count >= 2 {
            assert_eq!(rows[&Some(header as u32)].phase_calls, 1);
        }
        if overflow {
            assert_ne!(status.status, 0);
            assert_eq!(output, [u64::MAX; 6]);
        } else if count == 41 {
            assert_eq!(status.status, 0x19401);
            assert_eq!(output, [u64::MAX; 6]);
        } else {
            assert_eq!(status.status, 0);
            let [ptr, len, capacity, rows, cols, owner] = output;
            assert!(ptr != 0 && ptr % 8 == 0 && capacity >= 40 && owner != 0);
            assert_eq!([len, rows, cols], [40, 40, 1]);
            // SAFETY: the successful typed result has 40 initialized F64 cells and its retained owner is still live.
            let actual = unsafe { std::slice::from_raw_parts(ptr as *const u64, 40) };
            assert_eq!(actual, source(&r, if shared { r } else { y }, count));
            // SAFETY: this is exactly the single ownership reference published by the successful call.
            assert_eq!(
                unsafe { mech_compact_release_owner(&mut heap, owner as *mut Owner) },
                0
            );
        }
        assert_eq!(r_bits, r.map(f64::to_bits));
        assert_eq!(y_bits, y.map(f64::to_bits));
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}
