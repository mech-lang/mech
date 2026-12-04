#![allow(dead_code)]
#[path = "/Users/cim310/.codex/worktrees/polybench-pr1000/mech/hosts/gpu/src/native_artifact/compact_runtime/mod.rs"]
mod compact_runtime;

use compact_runtime::{
    ALLOCATION, Heap, Owner, OwnerStorage, mech_compact_allocate,
    mech_compact_allocate_owned_f64_result, mech_compact_release_owner,
};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, Ordering};

static DENY: AtomicBool = AtomicBool::new(false);
struct Probe;
unsafe impl GlobalAlloc for Probe {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if DENY.swap(false, Ordering::Relaxed) {
            std::ptr::null_mut()
        } else {
            unsafe { System.alloc(layout) }
        }
    }
    unsafe fn dealloc(&self, allocation: *mut u8, layout: Layout) {
        unsafe { System.dealloc(allocation, layout) };
    }
}
#[global_allocator]
static PROBE: Probe = Probe;

fn reserve(heap: &mut Heap<'_>, cells: u64) -> [u64; 2] {
    // The native ABI returns its public two-word C aggregate.
    let result = unsafe { mech_compact_allocate_owned_f64_result(heap, cells) };
    unsafe { std::mem::transmute(result) }
}

fn main() {
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    assert_eq!(reserve(&mut heap, 0), [8, 0]);
    assert_eq!(heap.counters.payload_requests, 0);
    DENY.store(true, Ordering::Relaxed);
    assert_eq!(reserve(&mut heap, 384), [0, ALLOCATION]);
    assert!(!DENY.load(Ordering::Relaxed));
    assert_eq!(heap.counters.live_payload_bytes, 0);
    assert_eq!(heap.counters.payload_requests, 0);

    let [address, owner] = reserve(&mut heap, 384);
    assert_ne!(address, 0);
    let result = owner as *mut Owner;
    assert_eq!(unsafe { (*result).references }, 1);
    unsafe { (address as *mut f64).write(1.25) };
    let mut moved = heap;
    assert_eq!(unsafe { (address as *mut f64).read() }, 1.25);
    let mut second = [0; 6];
    assert_eq!(unsafe { mech_compact_allocate(&mut moved, 7, 8, 8, 0, second.as_mut_ptr()) }, 0);
    let [other, other_owner] = reserve(&mut moved, 16);
    assert_ne!(other, address);
    assert_ne!(other_owner, owner);
    assert_eq!(unsafe { (*(other_owner as *mut Owner)).references }, 1);
    assert_eq!(moved.counters.payload_requests, 3);
    assert_eq!(moved.counters.peak_payload_bytes, 8 * (384 + 7 + 16));
    assert_eq!(unsafe { mech_compact_release_owner(&mut moved, result) }, 0);
    assert_eq!(unsafe { mech_compact_release_owner(&mut moved, other_owner as *mut Owner) }, 0);
    moved.discard_private();
    assert_eq!(moved.counters.live_payload_bytes, 0);
    println!("Checked empty, refused, retry, heap move, live secondary owners and complete reclamation.");
}
