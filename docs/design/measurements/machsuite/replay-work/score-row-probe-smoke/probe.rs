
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

fn borrowed(data: u64, length: usize, capacity: usize) -> [u64; 6] {
    [data, length as u64, capacity as u64, 1, length as u64, 0]
}

fn owned<T: Copy>(heap: &mut Heap, data: &[T], len: usize) -> [u64; 6] {
    let mut view = [0; 6];
    assert_eq!(unsafe {
        mech_compact_allocate(heap, data.len() as u64, std::mem::size_of::<T>() as u64,
            std::mem::align_of::<T>() as u64, 0, view.as_mut_ptr())
    }, 0);
    unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), view[0] as *mut T, data.len()) };
    [view[0], len as u64, data.len() as u64, 1, len as u64, view[5]]
}

fn index(r: usize, c: usize) -> usize {
    (r-1)*6 + c-1
}

fn check(start_row: u64, start_column: u64, scenario: usize, owner: usize, mode: u64, deny: usize) {
    let mut seq_a = [23u8, 2, 3, 8];
    let mut seq_b = [23u8, 7, 3, 2];
    let mut seed = [0i64; 30];
    for i in 0..30 { seed[i] = (i as i64 % 14) - 7; }
    let mut directions = [99u8;30];
    let (mut al, mut bl, mut sl, mut dl) = (4usize, 4usize, 30usize, 30usize);
    match scenario {
        1 => seed[0] = i64::MAX,
        2 => { seed[0] = i64::MIN; seq_b[0] = 10; }
        3 => seed[1] = i64::MIN,
        4 => seed[6] = i64::MAX,
        5 => seed[3] = i64::MIN,
        6 => seed[19] = i64::MIN,
        7 => al = 2,
        8 => bl = 2,
        9 => sl = 21,
        10 => dl = 23,
        11 => { seq_b[0] = 1; seed = [3;30]; }
        12 => { seq_a = [1;4]; seq_b = [1;4]; seed = [0;30]; }
        _ => (),
    }
    if owner == 2 || owner == 3 { directions[..4].copy_from_slice(&seq_a); }
    if owner == 4 { seq_b = seq_a; }
    let mut heap = Heap::new();
    let mut a = borrowed(seq_a.as_ptr() as u64, al, seq_a.len());
    let mut b = borrowed(seq_b.as_ptr() as u64, bl, seq_b.len());
    let mut s = borrowed(seed.as_ptr() as u64, sl, seed.len());
    let mut d = borrowed(directions.as_ptr() as u64, dl, directions.len());
    if owner == 1 || owner == 2 {
        s = owned(&mut heap, &seed, sl);
        d = owned(&mut heap, &directions, dl);
    }
    if owner == 2 || owner == 3 {
        a = [d[0], al as u64, d[2], al as u64, 1, d[5]];
    }
    if owner == 4 {
        b = [a[0], bl as u64, a[2], bl as u64, 1, a[5]];
    }
    let mut packet = [0u64; 27];
    packet[0..0+6].copy_from_slice(&a);
    packet[6..6+6].copy_from_slice(&b);
    packet[12..12+6].copy_from_slice(&s);
    packet[18..18+6].copy_from_slice(&d);
    packet[24] = start_row;
    packet[25] = start_column;
    packet[26] = mode;
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let mut out = [u64::MAX; 12];
    let status = unsafe { mech_compact_closed_v2((&mut heap as *mut Heap).cast(), packet.as_ptr(), out.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let attempts = ALLOCATION.load(SeqCst);
    let valid = (|| {
        if (mode <= 1 && sl != 30) || ((mode == 0 || mode == 2) && dl != 30) {
            return None;
        }
        let mut row = start_row as usize;
        let mut column = start_column as usize;
        while row <= 5 {
            if column > 5 { row += 1; column = 2; continue; }
            if row < 2 || column < 2 || row-1 > bl || column-1 > al { return None; }
            let eq = seq_a[column-2] == seq_b[row-2];
            let target = index(row, column);
            if target >= sl || target >= dl { return None; }
            let diag = seed[index(row-1, column-1)].checked_add(if eq { 4 } else { -3 })?;
            let up = seed[index(row-1, column)].checked_sub(5)?;
            let left = seed[index(row, column-1)].checked_add(2)?;
            let score = diag.max(up.max(left));
            seed[target] = score;
            directions[target] = if score == up { if false && !eq { 9 } else { 7 } }
                else if score == diag { 11 } else { 5 };
            column += 1;
        }
        Some(())
    })().is_some();
    let visible = if status.status == 0 {
        assert!(valid, "{start_row} {start_column} {scenario} {owner} {mode} {deny}");
        assert_eq!(out[1], sl as u64);
        assert_eq!(out[7], dl as u64);
        let scores = unsafe { std::slice::from_raw_parts(out[0] as *const i64, sl) };
        let trace = unsafe { std::slice::from_raw_parts(out[6] as *const u8, dl) };
        assert_eq!(scores, &seed[..sl], "{start_row} {start_column} {scenario} {owner} {mode} {deny}");
        assert_eq!(trace, &directions[..dl], "{start_row} {start_column} {scenario} {owner} {mode} {deny}");
        format!("{scores:?} {trace:?}")
    } else {
        assert!(!valid || (deny > 0 && attempts >= deny),
            "{start_row} {start_column} {scenario} {owner} {mode} {deny} {} {}", status.status, status.origin);
        assert_eq!(out, [u64::MAX; 12]);
        String::new()
    };
    println!("{start_row} {start_column} {scenario} {owner} {mode} {deny} {} {} {attempts} {} {} {} {} {visible}",
        status.status, status.origin, heap.counters.payload_requests, heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

fn main() {
    for (row, column, scenario) in [
        (2,2,0), (2,3,0), (3,2,0), (4,4,0), (5,5,0), (3,6,0), (6,1,0), (2,0,0), (1,2,0),
        (2,2,1), (2,2,2), (2,2,3), (2,2,4), (2,2,5), (2,2,6),
        (2,2,7), (2,2,8), (2,2,9), (2,2,10), (2,2,11), (2,2,12),
    ] {
        for owner in 0..=4 {
            for mode in 0..=3 {
                for deny in [0, 1, 2] { check(row, column, scenario, owner, mode, deny); }
            }
        }
    }
}
