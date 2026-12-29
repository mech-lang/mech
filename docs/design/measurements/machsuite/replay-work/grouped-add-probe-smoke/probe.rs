
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);
static DENY_AT: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn borrowed(data: &[u64], initialized: u64) -> [u64; 6] {
    [data.as_ptr() as u64, initialized, data.len() as u64, 1, initialized, 0]
}

fn owned(heap: &mut Heap, data: &[u64], len: u64) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(heap, data.len() as u64, 8, 8, 0, view.as_mut_ptr()) }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut u64, data.len()) };
    [view[0], len, data.len() as u64, 1, len, view[5]]
}

fn check(start: u64, bad: usize, length: u64, groups: u64, owner: u64, mode: u64, deny: usize) {
    let mut data = [19, 22, 13, 15, 61, 19, 70, 58, 42, 74, 15, 78];
    if bad != 0 { data[bad - 1] = u64::MAX; }
    let bias = [5, 0, 17, 31];
    let carried = [1, 2, 3, 3, 2, 1, 5, 6, 8, 8, 6, 5];
    let spare = [67, 97, 985];
    let mut heap = Heap::new();
    let input = if owner == 0 { borrowed(&data, length) } else { owned(&mut heap, &data, length) };
    let offsets = if owner == 3 {
        [input[0], groups, 12, 1, groups, input[5]]
    } else {
        borrowed(&bias, groups)
    };
    let unchanged = if owner == 2 { input } else { borrowed(&carried, 12) };
    let mut packet = [0; 26];
    packet[0..0+6].copy_from_slice(&input);
    packet[6..6+6].copy_from_slice(&offsets);
    packet[12..12+6].copy_from_slice(&unchanged);
    packet[18..18+6].copy_from_slice(&borrowed(&spare, 3));
    packet[24] = start;
    packet[25] = mode;
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let mut output = [u64::MAX; 18];
    let status = unsafe { mech_compact_closed_v2((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let attempts = ALLOCATION.load(SeqCst);
    let mut expected = data;
    let valid = (|| {
        if mode == 0 && length != 12 { return None; }
        for i in start..=11 {
            if i == 0 || i > length { return None; }
            let group = (if false { i } else { i - 1 }) / 3;
            if group >= groups { return None; }
            let offset = if owner == 3 { data[group as usize] } else { bias[group as usize] };
            expected[i as usize - 1] = expected[i as usize - 1].checked_add(offset)?;
        }
        Some(())
    })().is_some();
    let visible = if status.status == 0 {
        assert!(valid, "{start} {bad} {length} {groups} {owner} {mode} {deny}");
        let mut values = Vec::new();
        let output_length = if mode == 0 { 12 } else { length as usize };
        let carried = if owner == 2 { &data[..length as usize] } else { &carried };
        for (view, wanted) in output.chunks_exact(6).zip([&expected[..output_length], carried, &spare]) {
            assert_eq!(view[1], wanted.len() as u64);
            assert!(view[2] >= view[1] && view[3] * view[4] == view[1]);
            let actual = unsafe { std::slice::from_raw_parts(view[0] as *const u64, wanted.len()) };
            assert_eq!(actual, wanted, "{start} {bad} {length} {groups} {owner} {mode} {deny}");
            values.extend_from_slice(actual);
        }
        values
    } else {
        assert!(!valid || (deny > 0 && attempts >= deny), "{start} {bad} {length} {groups} {owner} {mode} {deny} {} {}", status.status, status.origin);
        assert_eq!(output, [u64::MAX; 18]);
        Vec::new()
    };
    println!("{start} {bad} {length} {groups} {owner} {mode} {deny} {} {} {attempts} {} {} {} {} {visible:?}",
        status.status, status.origin, heap.counters.payload_requests, heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

fn main() {
    for (start, bad, length, groups) in [
        (1, 0, 12, 4), (2, 0, 12, 4), (3, 0, 12, 4), (11, 0, 12, 4),
        (12, 0, 12, 4), (0, 0, 12, 4), (u64::MAX, 0, 12, 4),
        (1, 1, 12, 4), (1, 2, 12, 4), (1, 3, 12, 4),
        (1, 6, 12, 4), (2, 7, 12, 4), (2, 8, 12, 4),
        (1, 0, 12, 2), (1, 0, 7, 4), (5, 0, 12, 0),
    ] {
        for (owner, mode) in [(0, 0), (0, 1), (1, 1), (2, 0), (2, 1), (3, 0), (3, 1)] {
            for deny in [0, 1, 2] { check(start, bad, length, groups, owner, mode, deny); }
        }
    }
}
