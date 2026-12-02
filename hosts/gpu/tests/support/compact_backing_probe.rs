//! Thread-local physical allocation observations for the bounded runtime witnesses.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};
#[derive(Clone, Copy, Default, Debug)]
pub struct Backing {
    pub attempts: usize,
    pub allocated: usize,
    pub freed: usize,
}
thread_local! { static BACKING: Cell<Option<Backing>> = const { Cell::new(None) }; }
struct ObservedAllocator;

#[global_allocator]
static ALLOCATOR: ObservedAllocator = ObservedAllocator;

fn observe(allocated: usize, freed: usize, attempts: usize) {
    let _ = BACKING.try_with(|current| {
        if let Some(mut backing) = current.get() {
            backing.attempts += attempts;
            backing.allocated = backing.allocated.saturating_add(allocated);
            backing.freed = backing.freed.saturating_add(freed);
            current.set(Some(backing));
        }
    });
}

// SAFETY: all requests and deallocations retain their original pointer and
// layout. Thread-local counters observe sizes without inspecting allocations.
unsafe impl GlobalAlloc for ObservedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let data = unsafe { System.alloc(layout) };
        observe(if data.is_null() { 0 } else { layout.size() }, 0, 1);
        data
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let data = unsafe { System.alloc_zeroed(layout) };
        observe(if data.is_null() { 0 } else { layout.size() }, 0, 1);
        data
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let data = unsafe { System.realloc(pointer, layout, size) };
        if data.is_null() {
            observe(0, 0, 1);
        } else {
            observe(size, layout.size(), 1);
        }
        data
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
        observe(0, layout.size(), 0);
    }
}

pub fn measured<T>(run: impl FnOnce() -> T) -> (T, Backing) {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            BACKING.with(|state| state.set(None));
        }
    }
    BACKING.with(|state| assert!(state.replace(Some(Backing::default())).is_none()));
    let _reset = Reset;
    let result = run();
    let backing = BACKING.with(|state| state.get().unwrap());
    (result, backing)
}

/// Measure the empty bounded heap in a standalone linked host.
#[cfg(not(test))]
pub fn infrastructure(account: &mech_core::ManagedMemoryBudget) -> u64 {
    use mech_gpu::native_artifact::compact_runtime::{Heap, OwnerStorage};
    let before = account.used_bytes();
    let mut storage = OwnerStorage::default();
    let heap = Heap::try_with_owner_storage_and_budget(&mut storage, account).unwrap();
    let bytes = account.used_bytes() - before;
    drop(heap);
    assert_eq!(account.used_bytes(), before);
    bytes
}
