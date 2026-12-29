
#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{Heap, mech_compact_allocate};
use std::{ffi::c_void, sync::atomic::{AtomicUsize, Ordering::SeqCst}};
static ALLOCATION: AtomicUsize = AtomicUsize::new(0);
static DENY_AT: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct Status { status: u64, origin: u64 }
unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64) -> Status;
}

fn borrowed(data: &[u64], len: u64) -> [u64; 6] {
    [data.as_ptr() as u64, len, data.len() as u64, 1, len, 0]
}

fn owned(heap: &mut Heap, data: &[u64], len: u64) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(heap, data.len() as u64, 8, 8, 0, view.as_mut_ptr()) }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut u64, data.len()) };
    [view[0], len, data.len() as u64, 1, len, view[5]]
}

fn check([cursor, lo, hi, first, groups, in_len, out_len, input]: [u64; 8], ownership: u64, mode: u64, deny: usize) {
    let mut items = [0i64, -17, 7, i64::MIN, 1, 1, 5, i64::MAX, 7, 7, -2, 0].map(|x| x as u64);
    match input {
        1 => items.fill(3),
        2 => items.reverse(),
        3 => items.fill(u64::MAX),
        _ => (),
    }
    let seed = [41; 12];
    let mut heap = Heap::new();
    let (source, dest, initial) = match ownership {
        0 => (borrowed(&items, in_len), borrowed(&seed, out_len), seed),
        1 => (borrowed(&items, in_len), owned(&mut heap, &seed, out_len), seed),
        2 => (borrowed(&items, in_len), borrowed(&items, out_len), items),
        3 | 4 => {
            let dest = owned(&mut heap, &items, out_len);
            let source = [dest[0], in_len, 12, 1, in_len, if ownership == 3 { dest[5] } else { 0 }];
            (source, dest, items)
        }
        _ => unreachable!(),
    };
    let mut packet = [0; 18];
    packet[0..0 + 6].copy_from_slice(&source);
    packet[6..6 + 6].copy_from_slice(&dest);
    packet[14] = cursor;
    packet[15] = lo;
    packet[16] = hi;
    packet[12] = first;
    packet[13] = groups;
    packet[17] = mode;
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let mut output = [u64::MAX; 9];
    let status = unsafe { mech_compact_closed_v2((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let attempts = ALLOCATION.load(SeqCst);

    let expected = (|| {
        if mode == 0 && out_len != 12 { return None; }
        let mut dest = initial;
        let (mut at, mut lo, mut hi) = (cursor, lo, hi);
        loop {
            let end = if false { hi } else { first.checked_add(groups.checked_mul(3)?)? };
            if at >= end { break; }
            if lo == 0 || hi == 0 || lo > in_len || hi > in_len || at == 0 || at > out_len {
                return None;
            }
            let left = items[(lo - 1) as usize];
            let right = items[(hi - 1) as usize];
            let take_high = if false { left <= right } else { (right as i64) < (left as i64) };
            let value = if take_high { right } else { left };
            if take_high { hi -= 1; } else { lo += 1; }
            dest[(at - 1) as usize] = value;
            at += 1;
        }
        Some((dest, [at, lo, hi]))
    })();
    let values = if status.status == 0 {
        assert_eq!(output[1], out_len);
        assert!(output[2] >= output[1] && output[3] * output[4] == output[1]);
        let data = unsafe { std::slice::from_raw_parts(output[0] as *const u64, out_len as usize) };
        if ownership != 4 || mode == 0 {
            let (wanted, indices) = expected.expect("oracle succeeded");
            assert_eq!(data, &wanted[..out_len as usize]);
            assert_eq!(&output[6..], &indices);
        }
        [data, &output[6..]].concat()
    } else {
        if ownership != 4 || mode == 0 {
            assert!(expected.is_none() || (deny != 0 && attempts >= deny));
        }
        assert_eq!(output, [u64::MAX; 9]);
        Vec::new()
    };
    println!("{cursor} {lo} {hi} {first} {groups} {in_len} {out_len} {input} {ownership} {mode} {deny} {} {} {attempts} {} {} {} {} {values:?}",
        status.status, status.origin, heap.counters.payload_requests, heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

fn main() {
    for case in [
        [1,1,12,1,4,12,12,0], [1,1,12,1,4,12,12,1], [1,1,12,1,4,12,12,2],
        [1,1,12,1,4,12,12,3], [3,2,8,2,2,12,12,0], [3,3,6,1,2,12,12,1],
        [5,6,4,1,2,12,12,0], [4,6,6,2,1,12,12,0], [4,1,1,2,1,12,12,0],
        [0,1,12,1,2,12,12,0], [1,0,12,1,2,12,12,0], [1,1,0,1,2,12,12,0],
        [5,3,6,1,1,12,12,0], [2,2,8,u64::MAX,1,12,12,0],
        [2,2,8,1,u64::MAX,12,12,0], [1,1,12,1,2,9,12,0], [1,1,12,1,2,12,4,0],
        [6,2,13,1,2,12,12,0], [1,5,5,1,2,12,12,1], [12,1,12,1,4,12,12,2],
    ] {
        for ownership in 0..=4 {
            for mode in 0..=1 {
                for deny in [0, 1, 2] { check(case, ownership, mode, deny); }
            }
        }
    }
}
