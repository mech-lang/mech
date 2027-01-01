//! Linked compact Object for a masked map that returns both the new and old matrix.
include!("compact_runtime_import.rs");
#[cfg(source_work)]
#[path = "../../src/native_artifact/compact_runtime/work_diagnostic.rs"]
mod work_diagnostic;
use compact_runtime::{Heap, NativeStatus, OwnerStorage, View};
use std::ffi::c_void;

unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, inputs: *const u64, output: *mut u64) -> NativeStatus;
}

fn main() {
    let offsets: Vec<usize> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let [matrix, selection, passes, fail_at] = offsets[..] else { panic!("input offsets") };
    let values = [-0.0, 1.0, -2.0, 10.0, 3.0, -4.0, 2.5, -20.0, -5.5, 6.0, 8.0, 9.0];
    let original = values.map(f64::to_bits);
    let cells = original;
    let mut inputs = [0; 9];
    inputs[matrix..matrix + 6].copy_from_slice(&[cells.as_ptr() as u64, 12, 12, 3, 4, 0]);
    inputs[passes] = 3;
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    // On the final pass, the invalid read follows successful staging of column one.
    // Retry on the same heap after cleaning up the failed invocation.
    #[cfg(source_work)]
    let mut map_site = None;
    for (failure, selected) in [(true, 3), (false, 3), (false, 1), (false, 0), (false, 4)] {
        inputs[selection] = selected;
        inputs[fail_at] = if failure { 2 } else { 0 };
        let before = heap.counters.payload_requests;
        let mut output = [0xfeed_beef; 12];
        // SAFETY: the linked entry takes this heap and these complete word packets.
        // The input payload, heap and owner storage outlive every result inspection.
        let invoke = |heap: &mut Heap<'_>| unsafe {
            mech_compact_closed_v2((heap as *mut Heap).cast(), inputs.as_ptr(), output.as_mut_ptr())
        };
        #[cfg(source_work)]
        let (status, rows) = work_diagnostic::collect(&mut heap, invoke);
        #[cfg(not(source_work))]
        let status = { let mut invoke = invoke; invoke(&mut heap) };
        #[cfg(source_work)]
        {
            assert_eq!(rows.values().map(|r| r.payload_requests).sum::<u64>(), heap.counters.payload_requests - before);
            // The bounds miss is inside staging, before the selection
            // observer. The first two passes have already published.
            let completed = if failure {
                inputs[fail_at]
            } else {
                inputs[passes]
            };
            let updates = 3 * selected * completed;
            let copied = 96 + 8 * updates;
            let matching = rows
                .iter()
                .filter_map(|(site, r)| {
                    (r.materialized_cells == updates && r.emitted_copy_bytes == copied)
                        .then_some(*site)
                        .flatten()
                })
                .collect::<Vec<_>>();
            let [site] = matching.as_slice() else {
                panic!("mask {selected}: {rows:?}")
            };
            assert_eq!(*map_site.get_or_insert(*site), *site);
            assert!(rows.iter().any(|(site,r)| site.is_some() && r.peak_while_active >= 192));
        }
        if failure {
            assert_eq!(status.status, 0x19401); // compact bounds error
            assert_eq!(output, [0xfeed_beef; 12]);
            println!("{}", status.origin);
        } else {
            assert_eq!(status.status, 0);
            let mut expected = values;
            for _ in 0..inputs[passes] {
                let old = expected;
                for (i, word) in expected.iter_mut().enumerate() {
                    if i % 4 < selected as usize {
                        *word = old[i] + old[i / 4 * 4];
                    }
                }
            }
            for (view, expected) in output.chunks_exact(6).zip([expected.map(f64::to_bits), original]) {
                let [data, length, capacity, rows, columns, _] = View::try_from(view).unwrap();
                assert_eq!((length, rows, columns), (12, 3, 4));
                assert!(capacity >= length && data != 0 && data % 8 == 0);
                // SAFETY: successful linked publication produced a live F64 view
                // with twelve initialized cells. Its backing is still held here.
                assert_eq!(unsafe { std::slice::from_raw_parts(data as *const u64, 12) }, expected);
            }
            // One owned seed and one private result suffice for all three passes.
            assert!(heap.counters.payload_requests - before <= 2);
        }
        assert_eq!(cells, original);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}
