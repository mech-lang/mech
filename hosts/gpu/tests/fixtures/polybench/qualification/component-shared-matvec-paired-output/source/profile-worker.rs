#![allow(dead_code)]
use std::{
    alloc::{GlobalAlloc, Layout, System},
    ffi::c_void,
    hint::black_box,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, Owner, OwnerStorage, mech_compact_release_owner};

enum Output { Matrix(usize, usize, usize), F64(usize), I64(usize), U64(usize) }
include!("packets.rs");

unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, out: *mut u64) -> NativeStatus;
    fn profile_start(start: *const c_void, len: usize, period: u32);
    fn profile_stage(stage: i32);
    fn profile_end();
}

struct CountAllocator;
static STAGE: AtomicUsize = AtomicUsize::new(0);
static ALLOC: [AtomicUsize; 32] = [const { AtomicUsize::new(0) }; 32];
static FREE: [AtomicUsize; 32] = [const { AtomicUsize::new(0) }; 32];
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static FREES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for CountAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let result = unsafe { System.alloc(layout) };
        if !result.is_null() && STAGE.load(Relaxed) == 1 {
            ALLOC[ALLOCS.fetch_add(1, Relaxed)].store(layout.size(), Relaxed);
        }
        result
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let result = unsafe { System.alloc_zeroed(layout) };
        if !result.is_null() && STAGE.load(Relaxed) == 1 {
            ALLOC[ALLOCS.fetch_add(1, Relaxed)].store(layout.size(), Relaxed);
        }
        result
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        if STAGE.load(Relaxed) == 2 {
            FREE[FREES.fetch_add(1, Relaxed)].store(layout.size(), Relaxed);
        }
        unsafe { System.dealloc(pointer, layout) };
    }
}

#[cfg(allocation_census)]
#[global_allocator]
static ALLOCATOR: CountAllocator = CountAllocator;

fn main() {
    let args = std::env::args().skip(1).map(|v| v.parse::<usize>().unwrap()).collect::<Vec<_>>();
    let [calls, code_size, period] = *args.as_slice() else { panic!() };
    let mut input = [0; INPUT_WORDS];
    let banks: Vec<Vec<u64>> = MATRICES.iter().map(|entry| entry.3.to_vec()).collect();
    for ((at, rows, cols, _), values) in MATRICES.iter().zip(&banks) {
        let length = values.len() as u64;
        input[*at..*at + 6].copy_from_slice(&[values.as_ptr() as u64, length, length, *rows, *cols, 0]);
    }
    for &(at, value) in SCALARS { input[at] = value; }
    let one = |verify: bool| {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let mut output = [u64::MAX; OUTPUT_WORDS];
        unsafe { profile_stage(1) };
        #[cfg(allocation_census)]
        STAGE.store(1, Relaxed);
        // The bound input buffers and output packet stay live through inspection.
        let status = unsafe {
            mech_compact_closed_v2((&mut heap as *mut Heap).cast(), black_box(input.as_ptr()), output.as_mut_ptr())
        };
        unsafe { profile_stage(2) };
        #[cfg(allocation_census)]
        STAGE.store(2, Relaxed);
        assert_eq!(status.status, 0);
        let mut consumed = 0;
        for leaf in OUTPUTS {
            let Output::Matrix(at, rows, cols) = *leaf else { panic!() };
            let length = rows * cols;
            if verify {
                assert_eq!([output[at+1],output[at+3],output[at+4]], [length as u64,rows as u64,cols as u64]);
                let cells = unsafe { std::slice::from_raw_parts(output[at] as *const u64, length) };
                for (&actual, &expected) in cells.iter().zip(&EXPECTED[consumed..consumed+length]) {
                    let (actual, expected) = (f64::from_bits(actual), f64::from_bits(expected));
                    assert!(actual.is_finite() && (actual - expected).abs() <= 1e-9 + 1e-10 * expected.abs());
                }
            }
            consumed += length;
            let handle = output[at + 5] as *mut Owner;
            assert_eq!(unsafe { mech_compact_release_owner(&mut heap, handle) }, 0);
        }
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        let result = (heap.counters.payload_requests, heap.counters.requested_payload_bytes, heap.counters.peak_payload_bytes);
        drop(heap);
        unsafe { profile_stage(0) };
        #[cfg(allocation_census)]
        STAGE.store(0, Relaxed);
        if verify {
            assert_eq!(consumed, EXPECTED.len());
            println!("logical {} {} {}", result.0, result.1, result.2);
        }
    };
    one(true);
    #[cfg(allocation_census)]
    for (label, count, sizes) in [("allocation", &ALLOCS, &ALLOC), ("release", &FREES, &FREE)] {
        for index in 0..count.load(Relaxed) {
            println!("{label} {}", sizes[index].load(Relaxed));
        }
    }
    if calls != 0 {
        unsafe { profile_start(mech_compact_closed_v2 as *const c_void, code_size, period as u32) };
        for _ in 0..calls { one(false); }
        unsafe { profile_end() };
    }
}
