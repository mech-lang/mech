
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

const LAST_COLUMN: usize = 17;
const STRIDE: usize = LAST_COLUMN + 1;
const CELLS: usize = 5 * STRIDE;
const COLUMN_INPUTS: usize = LAST_COLUMN - 1;
const MATCH_GAIN: i64 = 4;
const LEFT_STEP: i64 = -3;

fn index(r: usize, c: usize) -> usize {
    (r-1)*STRIDE + c-1
}

fn check(start_row: u64, start_column: u64, scenario: usize, owner: usize, mode: u64, deny: usize) {
    let mut seq_a = std::array::from_fn::<u8, COLUMN_INPUTS, _>(|i| [23, 255, 3, 8, 183][i % 5]);
    let mut seq_b = [23u8, 183, 3, 255];
    let mut seed = std::array::from_fn::<i64, CELLS, _>(|i| (i as i64 % 14) - 7);
    let mut directions = [99u8; CELLS];
    let (mut al, mut bl, mut sl, mut dl) = (COLUMN_INPUTS, 4, CELLS, CELLS);
    match scenario {
        1 => seed[0] = i64::MAX,
        2 => { seed[0] = i64::MIN; seq_b[0] ^= 1; }
        3 => seed[4] = i64::MIN,
        4 => seed[8] = i64::MIN,
        5 => seed[12] = i64::MIN,
        6 => seed[COLUMN_INPUTS] = i64::MIN,
        7 => al = 2,
        8 => bl = 2,
        9 => sl = 4 * STRIDE + 3,
        10 => dl = 4 * STRIDE + 4,
        11 => { seq_b[0] ^= 1; seed.fill(3); }
        12 => seed.fill(0),
        13..=44 => {
            let pos = [0, 1, 4, 5, 8, 12, STRIDE, STRIDE + 1][(scenario - 13) / 4];
            let cut = 1i64 << 30;
            seed[pos] = [-cut - 1, -cut, cut - 1, cut][(scenario - 13) % 4];
        }
        45..=60 => {
            let pos = [1, 4, 5, 8][(scenario - 45) / 4];
            let cut = 1i64 << 31;
            seed[pos] = [-cut - 1, -cut, cut - 1, cut][(scenario - 45) % 4];
        }
        61..=87 => {
            let n = (scenario - 61) as i64;
            seed[0] = n / 9 - 1 - MATCH_GAIN;
            seed[1] = n / 3 % 3 - 1 + 5;
            seed[STRIDE] = n % 3 - 1 - LEFT_STEP;
        }
        _ => (),
    }
    if owner == 2 || owner == 3 { directions[..COLUMN_INPUTS].copy_from_slice(&seq_a); }
    if owner == 4 { seq_b.copy_from_slice(&seq_a[..4]); }
    let original_seed = seed;
    let original_directions = directions;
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
    let mut seed = original_seed;
    let mut directions = original_directions;
    let valid = (|| {
        if (mode <= 1 && sl != CELLS) || ((mode == 0 || mode == 2) && dl != CELLS) {
            return None;
        }
        let mut row = start_row as usize;
        let mut column = start_column as usize;
        while row <= 5 {
            if column > LAST_COLUMN { row += 1; column = 2; continue; }
            if row < 2 || column < 2 || row-1 > bl || column-1 > al { return None; }
            let eq = seq_a[column-2] == seq_b[row-2];
            let target = index(row, column);
            if target >= sl || target >= dl { return None; }
            let diag = seed[index(row-1, column-1)].checked_add(if eq { MATCH_GAIN } else { -3 })?;
            let up = seed[index(row-1, column)].checked_sub(5)?;
            let left = seed[index(row, column-1)].checked_add(LEFT_STEP)?;
            let score = diag.max(up.max(left));
            seed[target] = score;
            directions[target] = if score == up { 182 } else if score == diag { 225 } else { 255 };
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
        String::from("reference matched")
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
    for scenario in 0..=87 {
        for (owner, mode, deny) in [(0, 0, 0), (0, 0, 1), (0, 0, 2), (1, 3, 0), (0, 3, 1)] {
            check(2, 2, scenario, owner, mode, deny);
        }
    }
    for (row, column) in [
        (2, 0), (1, 2), (6, 2), (2, 3), (2, 5), (3, 8), (4, 2),
        (5, (LAST_COLUMN - 3) as u64), (5, (LAST_COLUMN - 2) as u64),
        (5, (LAST_COLUMN - 1) as u64), (5, LAST_COLUMN as u64),
        (3, (LAST_COLUMN + 1) as u64),
    ] {
        for owner in 0..=4 {
            for mode in 0..=3 {
                for deny in [0, 1, 2] { check(row, column, 0, owner, mode, deny); }
            }
        }
    }
}
