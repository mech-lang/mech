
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

fn prefix(view: [u64; 6], len: u64) -> [u64; 6] {
    [view[0], len, view[2], 1, len, view[5]]
}

fn check(start: u64, shift: u64, scenario: u64, owner: u64, mode: u64, deny: usize) {
    let mut items = [0i64, -1, 7, -4, 65, 3, -6, 123, 9].map(|x| x as u64);
    let mut seed = [51u64; 12];
    let mut bins = [0, 0, 1, 3, 0, 4, 5, 2, 1, 7, 8, 1, 0, 0];
    let mut items_len = 9;
    let mut seed_len = 12;
    let mut bins_len = 14;
    match scenario {
        1 => items[0] = (-65i64) as u64,
        2 => items[4] = i64::MIN as u64,
        3 => bins[1] = u64::MAX,
        4 => bins[10] = u64::MAX,
        5 => bins[1] = 12,
        6 => (items_len, seed_len, bins_len) = (7, 12, 14),
        7 => (items_len, seed_len, bins_len) = (9, 5, 14),
        8 => (items_len, seed_len, bins_len) = (9, 12, 10),
        9 => items[0] = (-64i64) as u64,
        _ => (),
    }
    if owner == 2 { seed[..9].copy_from_slice(&items); }
    if owner == 3 { seed.copy_from_slice(&bins[..12]); }
    if owner == 4 { bins[..9].copy_from_slice(&items); }
    let mut heap = Heap::new();
    let [item_view, output_view, count_view] = match owner {
        1 => [borrowed(&items, items_len), owned(&mut heap, &seed, seed_len), owned(&mut heap, &bins, bins_len)],
        2 => {
            let shared = owned(&mut heap, &seed, seed_len);
            [prefix(shared, items_len), shared, borrowed(&bins, bins_len)]
        },
        3 => {
            let shared = owned(&mut heap, &bins, bins_len);
            [borrowed(&items, items_len), prefix(shared, seed_len), shared]
        },
        4 => {
            let shared = owned(&mut heap, &bins, bins_len);
            [prefix(shared, items_len), borrowed(&seed, seed_len), shared]
        },
        _ => [borrowed(&items, items_len), borrowed(&seed, seed_len), borrowed(&bins, bins_len)],
    };
    let mut packet = [0; 21];
    packet[0..0+6].copy_from_slice(&item_view);
    packet[6..6+6].copy_from_slice(&output_view);
    packet[12..12+6].copy_from_slice(&count_view);
    packet[18] = shift;
    packet[19] = start;
    packet[20] = mode;

    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let mut output = [u64::MAX; 12];
    let status = unsafe { mech_compact_closed_v2((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let attempts = ALLOCATION.load(SeqCst);
    let valid = (|| {
        if (mode <= 1 && seed_len != 12) || ((mode == 0 || mode == 2) && bins_len != 14) {
            return None;
        }
        for i in start..=9 {
            if i == 0 || i > items_len { return None; }
            let value = items[i as usize - 1] as i64;
            let word = if value < 0 { value + 64 } else { value };
            let word = u64::try_from(word).ok()?;
            let slot = ((word.wrapping_shr(shift as u32) & 3) * 3 + (i - 1) / 3 + 1) as usize;
            if slot >= bins_len as usize { return None; }
            let position = bins[slot].checked_add(1)?;
            if position > seed_len { return None; }
            seed[position as usize - 1] = value as u64;
            let update = slot + usize::from(false);
            if update >= bins_len as usize { return None; }
            bins[update] = position;
        }
        Some(())
    })().is_some();
    let visible = if status.status == 0 {
        assert!(valid, "{start} {shift} {scenario} {owner} {mode} {deny}");
        let mut values = Vec::new();
        for (view, wanted) in output.chunks_exact(6).zip([&seed[..seed_len as usize], &bins[..bins_len as usize]]) {
            assert_eq!(view[1], wanted.len() as u64);
            assert!(view[2] >= view[1] && view[3] * view[4] == view[1]);
            let actual = unsafe { std::slice::from_raw_parts(view[0] as *const u64, wanted.len()) };
            assert_eq!(actual, wanted, "{start} {shift} {scenario} {owner} {mode} {deny}");
            values.extend_from_slice(actual);
        }
        values
    } else {
        assert!(!valid || (deny > 0 && attempts >= deny),
            "{start} {shift} {scenario} {owner} {mode} {deny} {} {}", status.status, status.origin);
        assert_eq!(output, [u64::MAX; 12]);
        Vec::new()
    };
    println!("{start} {shift} {scenario} {owner} {mode} {deny} {} {} {attempts} {} {} {} {} {visible:?}",
        status.status, status.origin, heap.counters.payload_requests, heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

fn main() {
    for (start, shift, scenario) in [
        (1, 0, 0), (2, 1, 0), (3, 64, 0), (1, 127, 0), (2, u64::MAX, 0),
        (9, 0, 0), (10, 0, 0), (0, 0, 0), (u64::MAX, 0, 0),
        (1, 0, 1), (1, 0, 2), (1, 0, 3), (1, 0, 4), (1, 0, 5),
        (1, 0, 6), (1, 0, 7), (1, 0, 8), (1, 0, 9),
    ] {
        for owner in 0..=4 {
            for mode in 0..=3 {
                for deny in [0, 1, 2] { check(start, shift, scenario, owner, mode, deny); }
            }
        }
    }
}
