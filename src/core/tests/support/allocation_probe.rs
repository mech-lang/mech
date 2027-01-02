use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    // Signed because a window can release memory retained by a prior window.
    static LIVE: Cell<Option<(i128,i128)>> = const { Cell::new(None) };
    static COUNT: Cell<Option<usize>> = const { Cell::new(None) };
    static BYTES: Cell<Option<usize>> = const { Cell::new(None) };
    static SIZE_COUNT: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
}

pub struct ProbeAllocator;

fn count(bytes: usize) {
    let _ = SIZE_COUNT.try_with(|count| {
        if let Some((size, current)) = count.get()
            && size == bytes
        {
            count.set(Some((size, current + 1)));
        }
    });
    let _ = COUNT.try_with(|count| {
        if let Some(current) = count.get() {
            count.set(Some(current + 1));
        }
    });
    let _ = BYTES.try_with(|total| {
        if let Some(current) = total.get() {
            total.set(Some(current.saturating_add(bytes)));
        }
    });
}

fn change(delta: i128) {
    let _ = LIVE.try_with(|live| {
        if let Some((net, peak)) = live.get() {
            let now = net + delta;
            live.set(Some((now, peak.max(now))));
        }
    });
}

// SAFETY: every request is forwarded unchanged to System. Thread-local
// counters observe allocation calls and never access the allocation's bytes.
unsafe impl GlobalAlloc for ProbeAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            change(layout.size() as i128);
        }
        ptr
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(layout.size());
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            change(layout.size() as i128);
        }
        ptr
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count(size);
        let ptr = unsafe { System.realloc(pointer, layout, size) };
        if !ptr.is_null() {
            change(size as i128 - layout.size() as i128);
        }
        ptr
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        change(-(layout.size() as i128));
        unsafe { System.dealloc(pointer, layout) }
    }
}

/// Snapshot the current thread's running totals inside measured_with_bytes.
#[allow(
    dead_code,
    reason = "shared probes select count-only or intermediate measurements independently"
)]
pub fn current_counts() -> (usize, usize) {
    (COUNT.get().unwrap(), BYTES.get().unwrap())
}

#[allow(
    dead_code,
    reason = "shared probes select count-only or intermediate measurements independently"
)]
pub fn measured<T>(run: impl FnOnce() -> T) -> (T, usize) {
    let (result, count, _) = measured_with_bytes(run);
    (result, count)
}

pub fn measured_with_bytes<T>(run: impl FnOnce() -> T) -> (T, usize, usize) {
    let (result, requests, bytes, _) = measured_with_allocation_size(usize::MAX, run);
    (result, requests, bytes)
}

pub fn measured_with_allocation_size<T>(
    size: usize,
    run: impl FnOnce() -> T,
) -> (T, usize, usize, usize) {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            COUNT.with(|count| count.set(None));
            BYTES.with(|bytes| bytes.set(None));
            SIZE_COUNT.with(|count| count.set(None));
        }
    }
    COUNT.with(|count| assert!(count.replace(Some(0)).is_none()));
    BYTES.with(|bytes| assert!(bytes.replace(Some(0)).is_none()));
    SIZE_COUNT.with(|count| assert!(count.replace(Some((size, 0))).is_none()));
    let reset = Reset;
    let result = run();
    let count = COUNT.with(|count| count.get().unwrap());
    let bytes = BYTES.with(|bytes| bytes.get().unwrap());
    let matching = SIZE_COUNT.with(|count| count.get().unwrap().1);
    drop(reset);
    (result, count, bytes, matching)
}

/// Peak and retained bytes relative to entry on this thread. Window
/// diagnostics and the caller's formatting stay outside the probe.
#[allow(
    dead_code,
    reason = "only isolated cost tests need lifetime measurements"
)]
pub fn window<T>(label: &str, run: impl FnOnce() -> T) -> T {
    struct End;
    impl Drop for End {
        fn drop(&mut self) {
            LIVE.set(None);
        }
    }
    let start = std::time::Instant::now();
    assert!(LIVE.replace(Some((0, 0))).is_none());
    let reset = End;
    let (value, requests, bytes) = measured_with_bytes(run);
    let (net, peak) = LIVE.get().unwrap();
    drop(reset);
    eprintln!(
        "heap {label} requests={requests} bytes={bytes} peak_delta={peak} retained_delta={net} ns={}",
        start.elapsed().as_nanos()
    );
    value
}
