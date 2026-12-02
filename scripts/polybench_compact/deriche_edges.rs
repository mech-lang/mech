//! Untimed fixed-shape error/retry and retained-result alias witnesses.
use super::*;

include!("deriche_feedback.rs");

fn invoke(heap: &mut Heap<'_>, inputs: &[u64; INPUT_WORDS], result: &mut [u64; OUTPUT_WORDS]) -> NativeStatus {
    // SAFETY: packet and result are distinct, with the Object's exact sizes. All supplied views
    // have valid backing and valid descriptors, including the deliberately empty logical images.
    unsafe { mech_compact_closed_v2((heap as *mut Heap<'_>).cast(), inputs.as_ptr(), result.as_mut_ptr()) }
}

fn release(heap: &mut Heap<'_>, owner: u64) {
    assert_ne!(owner, 0);
    // SAFETY: each successful kept result is live, owned by this heap and released exactly once.
    assert_eq!(unsafe { mech_compact_release_owner(heap, owner as *mut Owner) }, 0);
}

fn assert_values(view: &[u64; OUTPUT_WORDS], expected: &[u64]) {
    let [data, n, capacity, rows, cols, owner] = *view;
    assert!(data != 0 && data % 8 == 0 && n == 4096 && capacity >= n && owner != 0);
    assert_eq!((rows, cols), (64, 64));
    // SAFETY: a successful owned return published at least n initialized words, retained by the caller.
    let words = unsafe { slice::from_raw_parts(data as *const u64, n as usize) };
    assert_eq!(words, expected, "Retained image differs from the strict C result");
}

pub(super) fn run() {
    let bindings = Bindings::new();
    let [(at, _, _, original)] = MATRICES else { unreachable!() };
    let input = current_packet(&bindings);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);

    for (rows, cols) in [(0, 64), (64, 0)] {
        let mut packet = input;
        // Physically retain the complete valid backing while declaring an empty logical shape.
        packet[at + 1] = 0;
        packet[at + 3] = rows;
        packet[at + 4] = cols;
        let mut untouched = [u64::MAX; OUTPUT_WORDS];
        let status = invoke(&mut heap, &packet, &mut untouched);
        assert_ne!(status.status, 0);
        assert_eq!(untouched, [u64::MAX; OUTPUT_WORDS]);
        assert_eq!(bindings.arrays[0], *original);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);

        let mut retry = [u64::MAX; OUTPUT_WORDS];
        assert_eq!(invoke(&mut heap, &input, &mut retry).status, 0);
        assert_values(&retry, EXPECTED);
        release(&mut heap, retry[5]);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        println!("empty {rows} {cols} {} {} retry 4096", status.status, status.origin);
    }

    let mut first = [u64::MAX; OUTPUT_WORDS];
    assert_eq!(invoke(&mut heap, &input, &mut first).status, 0);
    assert_values(&first, EXPECTED);
    let mut second_storage = OwnerStorage::default();
    let mut second_heap = Heap::with_owner_storage(&mut second_storage);
    let mut borrowed = input;
    borrowed[*at..*at+6].copy_from_slice(&first);
    // The caller owns the first result. Its second, read-only alias is a borrowed input to
    // a separate invocation and heap, so no allocation from the first heap can be consumed.
    borrowed[at + 5] = 0;
    let mut second = [u64::MAX; OUTPUT_WORDS];
    assert_eq!(invoke(&mut second_heap, &borrowed, &mut second).status, 0);
    assert_ne!(first[0], second[0]);
    assert_values(&first, EXPECTED);
    assert_values(&second, FILTERED_TWICE);
    release(&mut heap, first[5]);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    assert_values(&second, FILTERED_TWICE);
    release(&mut second_heap, second[5]);
    second_heap.discard_private();
    assert_eq!(second_heap.counters.live_payload_bytes, 0);
    assert_eq!(bindings.arrays[0], *original);
    println!("aliased_retained_input 4096 second_output_survived 4096");
}
