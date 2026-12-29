
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
static DENY_AT: AtomicUsize = AtomicUsize::new(0);
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn check(first: u64, width: u64, start: u64, mode: u64, length: u64, ownership: u64, deny: usize, negative: bool) {
    let values = [i64::MIN, 2, -3, 4, -5, 6, 7, 8, 9, 10, i64::MAX, -12].map(|v| v as u64);
    let seed = [i64::MIN, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120].map(|v| v as u64);
    let mut packet = [0u64; 16];
    let mut heap = Heap::new();
    let mut src = [values.as_ptr() as u64, length, 12, 1, length, 0];
    let mut dst = [seed.as_ptr() as u64, 12, 12, 1, 12, 0];
    if ownership != 0 {
        let mut view = [0; 6];
        assert_eq!(unsafe { mech_compact_allocate(&mut heap, 12, 8, 8, 0, view.as_mut_ptr()) }, 0);
        let stored = if ownership == 1 { &seed } else { &values };
        unsafe { std::ptr::copy_nonoverlapping(stored.as_ptr(), view[0] as *mut u64, 12) };
        dst = [view[0], 12, 12, 1, 12, view[5]];
        if ownership == 2 {
            src = dst;
            src[1] = length;
            src[4] = length;
        }
    }
    packet[0..0 + 6].copy_from_slice(&src);
    packet[6..6 + 6].copy_from_slice(&dst);
    packet[12] = first;
    packet[13] = width;
    packet[14] = start;
    packet[15] = mode;
    let mut output = [u64::MAX; 6];
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let status = unsafe { mech_compact_closed_v2((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let count = ALLOCATION.load(SeqCst);
    let mut expected = match mode {
        0 => [0; 12],
        1 if ownership != 2 => seed,
        _ => values,
    };
    let end = width.checked_mul(2).and_then(|width| first.checked_add(width));
    let valid = end.is_some_and(|end| {
        for at in start..end {
            let middle = first + width;
            let relative = if negative { first } else { middle };
            let index = if at < middle { Some(at) } else { (end - 1).checked_sub(at - relative) };
            let Some(index) = index.filter(|&index| index > 0 && index <= length) else { return false; };
            if at == 0 || at > 12 { return false; }
            expected[at as usize - 1] = values[index as usize - 1];
        }
        true
    });
    let visible = if status.status == 0 {
        assert!(valid && !(deny > 0 && count >= deny), "{first} {width} {start}");
        let [data, length, capacity, rows, columns, _] = output;
        assert_eq!([length, rows, columns], [12, 1, 12]);
        assert!(capacity >= length);
        let words = unsafe { std::slice::from_raw_parts(data as *const u64, 12) };
        assert_eq!(words, &expected, "{first} {width} {start} {mode} {ownership}");
        words.to_vec()
    } else {
        assert!(!valid || (deny > 0 && count >= deny), "{first} {width} {start}");
        assert_eq!(output, [u64::MAX; 6]);
        Vec::new()
    };
    let requests = heap.counters.payload_requests;
    let copies = heap.counters.initialized_bytes_copied;
    let filled = heap.counters.zeroed_bytes;
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    println!("{first} {width} {start} {mode} {length} {ownership} {deny} {} {} {count} {requests} {copies} {filled} {visible:?}",
             status.status, status.origin);
}

fn main() {
    for (first, width, at, length) in [
        (1, 1, 1, 12), (1, 5, 1, 12), (2, 4, 2, 12),
        (2, 4, 4, 12), (2, 4, 7, 12), (2, 4, 10, 12),
        (4, 3, 2, 12), (0, 3, 0, 12), (1, 0, 1, 12),
        (2, 4, 2, 7), (9, 4, 9, 12), (2, u64::MAX, 2, 12),
        (u64::MAX, 3, u64::MAX, 12), (u64::MAX - 6, 3, u64::MAX - 6, 12),
    ] {
        for (mode, owner) in [(0, 0), (1, 0), (1, 1), (1, 2), (2, 0), (2, 2)] {
            for deny in [0, 1, 2] {
                check(first, width, at, mode, length, owner, deny, false);
            }
        }
    }
}
