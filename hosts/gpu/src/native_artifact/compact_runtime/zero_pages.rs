use std::{alloc::Layout, ptr::NonNull};

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::{ffi::c_void, sync::OnceLock};

    const MINIMUM_MAPPING_PAGES: usize = 64;

    unsafe extern "C" {
        fn getpagesize() -> i32;
        fn mmap(
            address: *mut c_void,
            bytes: usize,
            protection: i32,
            flags: i32,
            descriptor: i32,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(address: *mut c_void, bytes: usize) -> i32;
    }

    #[cfg(test)]
    thread_local! {
        pub(crate) static DENY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    pub fn reserve(layout: Layout) -> Result<Option<NonNull<u8>>, u64> {
        static PAGE_BYTES: OnceLock<usize> = OnceLock::new();
        let page_bytes = *PAGE_BYTES.get_or_init(|| {
            // SAFETY: the system query has no pointer arguments.
            usize::try_from(unsafe { getpagesize() }).unwrap()
        });
        // A fresh mapping satisfies any alignment up to the page size.
        // Apply the same size threshold to all eligible allocations.
        if layout.size() < page_bytes * MINIMUM_MAPPING_PAGES || layout.align() > page_bytes {
            return Ok(None);
        }
        #[cfg(test)]
        if DENY.with(|deny| deny.get()) {
            return Err(super::super::ALLOCATION);
        }
        // The Darwin SDK defines PROT_READ=1, PROT_WRITE=2, MAP_PRIVATE=2,
        // MAP_ANON=0x1000. A fresh anonymous private mapping starts zero-filled.
        let pointer = unsafe { mmap(std::ptr::null_mut(), layout.size(), 3, 0x1002, -1, 0) };
        if pointer == usize::MAX as *mut c_void {
            return Err(super::super::ALLOCATION);
        }
        if let Some(pointer) = NonNull::new(pointer.cast()) {
            Ok(Some(pointer))
        } else {
            // A zero address cannot be represented as a Rust allocation.
            // Release that mapping before reporting allocation refusal.
            unsafe { munmap(pointer, layout.size()) };
            Err(super::super::ALLOCATION)
        }
    }

    #[cfg(test)]
    pub fn minimum_mapping_bytes() -> usize {
        usize::try_from(unsafe { getpagesize() }).unwrap() * MINIMUM_MAPPING_PAGES
    }

    #[test]
    fn mapping_threshold_depends_on_bytes_for_every_supported_alignment() {
        let minimum = minimum_mapping_bytes();
        let page = minimum / MINIMUM_MAPPING_PAGES;
        // Force the mapping path to fail so the test can distinguish an
        // eligible request from one left to the ordinary allocator.
        for shift in 0..=page.trailing_zeros() + 1 {
            let align = 1usize << shift;
            for bytes in [minimum / 2, minimum - 1, minimum, minimum + 1] {
                let layout = Layout::from_size_align(bytes, align).unwrap();
                let previous = DENY.replace(true);
                let actual = reserve(layout);
                DENY.set(previous);
                if align <= page && bytes >= minimum {
                    assert_eq!(actual, Err(super::super::ALLOCATION), "{layout:?}");
                } else {
                    assert_eq!(actual, Ok(None), "{layout:?}");
                }
            }
        }
    }

    pub unsafe fn release(pointer: *mut u8, bytes: usize) -> Result<(), u64> {
        // SAFETY: the caller owns this exact live mmap result and its byte size.
        if unsafe { munmap(pointer.cast(), bytes) } == 0 {
            Ok(())
        } else {
            Err(super::super::INVALID)
        }
    }
}

#[cfg(target_os = "macos")]
pub(super) use platform::{release, reserve};

#[cfg(all(test, target_os = "macos"))]
pub(super) use platform::DENY;

#[cfg(all(test, target_os = "macos"))]
pub(super) use platform::minimum_mapping_bytes;

#[cfg(not(target_os = "macos"))]
pub fn reserve(_: Layout) -> Result<Option<NonNull<u8>>, u64> {
    Ok(None)
}

#[cfg(not(target_os = "macos"))]
pub unsafe fn release(_: *mut u8, _: usize) -> Result<(), u64> {
    Err(super::INVALID)
}

// On macOS the allocator can retain several generations of large temporary
// arrays. Keep a bounded set of mappings under the invocation's control.
// Active spans are sorted disjoint ranges of whole words. A smaller result
// can reuse part of an idle mapping without retaining another full array.
#[cfg(target_os = "macos")]
pub(super) const LARGE_BYTES: usize = 16 * 1024 * 1024;

#[cfg(target_os = "macos")]
#[derive(Default)]
pub(super) struct LargeScratch(Vec<Mapping>, Option<SharedPages>);

#[cfg(target_os = "macos")]
#[derive(Clone, Copy)]
pub(super) struct SharedPages {
    pub allocate: unsafe extern "C" fn(usize) -> *mut u8,
    pub release: unsafe extern "C" fn(*mut u8),
}

#[cfg(target_os = "macos")]
impl super::Heap<'_> {
    /// Use device-visible, host-writable backing for retained scratch.
    ///
    /// # Safety
    /// Allocation must return null or a fresh disjoint, word-aligned span
    /// valid for CPU writes and reads until release. The callbacks must
    /// stay live until this heap has discarded all private allocations.
    pub unsafe fn share_grid_pages(
        &mut self,
        allocate: unsafe extern "C" fn(usize) -> *mut u8,
        release: unsafe extern "C" fn(*mut u8),
    ) {
        self.registry().large_scratch.1 = Some(SharedPages { allocate, release });
    }
}

#[cfg(target_os = "macos")]
struct Mapping {
    base: NonNull<u8>,
    shared: Option<SharedPages>,
    bytes: usize,
    live: Vec<std::ops::Range<usize>>,
}

#[cfg(target_os = "macos")]
impl Mapping {
    fn acquire(&mut self, bytes: usize) -> Option<NonNull<u8>> {
        let mut start = 0;
        let mut index = 0;
        for span in &self.live {
            if span.start - start >= bytes {
                break;
            }
            start = span.end;
            index += 1;
        }
        if self.bytes - start < bytes {
            return None;
        }
        self.live.insert(index, start..start + bytes);
        // SAFETY: first fit reserved a disjoint in-bounds span. The
        // original mapping and each preceding extent are word-aligned.
        Some(unsafe { self.base.add(start) })
    }
}

#[cfg(target_os = "macos")]
impl Drop for Mapping {
    fn drop(&mut self) {
        debug_assert!(self.live.is_empty());
        if let Some(shared) = self.shared {
            // SAFETY: this exact allocation was made by the paired callback.
            unsafe { (shared.release)(self.base.as_ptr()) };
            return;
        }
        // SAFETY: only this owner releases the original complete mapping.
        unsafe { release(self.base.as_ptr(), self.bytes) }.expect("live scratch mapping");
    }
}

#[cfg(target_os = "macos")]
impl LargeScratch {
    pub(super) fn acquire(&mut self, layout: Layout) -> Result<Option<NonNull<u8>>, u64> {
        // Device-backed scratch needs room for several scales at once.
        // Keep the original host-only bound and standalone fallback.
        let limit = if self.1.is_some() { 8 } else { 4 };
        let bytes = layout.size();
        debug_assert!(layout.align() == 8 && bytes >= LARGE_BYTES && bytes % 8 == 0);
        // Prefer a whole matching mapping before splitting any extent.
        if let Some(mapping) = self
            .0
            .iter_mut()
            .find(|m| m.bytes == bytes && m.live.is_empty())
        {
            return Ok(mapping.acquire(bytes));
        }
        // Two mappings of the largest size suggest concurrent demand.
        // Try smaller mappings first so alternating producers and consumers
        // can recover both whole buffers. Otherwise pack
        // the largest mapping first to preserve other exact sizes.
        let paired = matches!(self.0.as_slice(), [a, b, ..] if a.bytes == b.bytes);
        // A small live subrange can force the next large producer to
        // allocate a second full device buffer. Keep such buffers intact
        // for reuse while still allowing similarly sized spans to pack.
        let protect = |m: &Mapping| m.shared.is_some() && bytes <= m.bytes / 4;
        let mut mappings = self.0.iter_mut().filter(|m| !protect(m));
        let available = if paired {
            mappings.rev().find_map(|m| m.acquire(bytes))
        } else {
            mappings.find_map(|m| m.acquire(bytes))
        };
        if let Some(data) = available {
            return Ok(Some(data));
        }
        // Drop other idle mappings before growing the working set. Additional
        // live arrays beyond this bound get standalone mappings.
        self.0.retain(|m| !m.live.is_empty() || protect(m));
        // Only retained mappings have a descriptor to carry the release
        // function. Standalone spans must keep their ordinary backing.
        let loan = self.1.filter(|_| self.0.len() < limit).and_then(|pages| {
            // SAFETY: the caller installed these paired callbacks for the heap.
            NonNull::new(unsafe { (pages.allocate)(bytes) }).map(|p| (p, pages))
        });
        let (base, shared) = if let Some((p, pages)) = loan {
            (p, Some(pages))
        } else if let Some(p) = reserve(layout)? {
            (p, None)
        } else {
            return Ok(None);
        };
        if self.0.len() < limit {
            self.0.push(Mapping {
                base,
                shared,
                bytes,
                live: std::iter::once(0..bytes).collect(),
            });
            self.0.sort_unstable_by_key(|m| std::cmp::Reverse(m.bytes));
        }
        Ok(Some(base))
    }

    pub(super) fn retire(&mut self, data: *mut u8, bytes: usize) -> Result<bool, u64> {
        for mapping in &mut self.0 {
            let start = data.addr().wrapping_sub(mapping.base.addr().get());
            if start < mapping.bytes {
                // Never pass an interior pointer to munmap, even if the
                // descriptor is inconsistent with its reservation.
                let i = mapping
                    .live
                    .iter()
                    .position(|r| r.start == start && r.len() == bytes)
                    .ok_or(super::INVALID)?;
                mapping.live.remove(i);
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(all(test, target_os = "macos"))]
mod scratch_tests {
    use super::super::{Heap, OwnerStorage, View};
    use super::*;

    fn retire(heap: &mut Heap<'_>, view: View) {
        // SAFETY: each view is an unpublished owner from this heap.
        unsafe { heap.release(view[5] as *mut _) }.unwrap();
    }

    #[test]
    fn compact_large_scratch_splits_and_rejoins_only_retired_extents() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let n = LARGE_BYTES / 8;
        let whole = heap.allocate(2 * n, 8, 8, false).unwrap();
        retire(&mut heap, whole);
        let first = heap.allocate(n, 8, 8, false).unwrap();
        let second = heap.allocate(n, 8, 8, false).unwrap();
        assert_eq!(first[0], whole[0]);
        assert_eq!(second[0] - first[0], LARGE_BYTES as u64);
        // SAFETY: second is live, aligned and holds at least one word.
        unsafe { (second[0] as *mut u64).write(37) };
        retire(&mut heap, first);
        let again = heap.allocate(n, 8, 8, false).unwrap();
        assert_eq!(again[0], first[0]);
        // SAFETY: the initialized second span is still live.
        assert_eq!(unsafe { (second[0] as *const u64).read() }, 37);
        retire(&mut heap, second);
        retire(&mut heap, again);
        let combined = heap.allocate(2 * n, 8, 8, false).unwrap();
        assert_eq!(combined[0], whole[0]);
        retire(&mut heap, combined);
        let clean = heap.allocate(2 * n, 8, 8, true).unwrap();
        // SAFETY: all words were initialized by the zeroed allocation.
        assert_eq!(unsafe { (clean[0] as *const u64).add(n).read() }, 0);
        heap.discard_private();
        assert!(heap.registry.as_ref().unwrap().large_scratch.0.is_empty());
        assert_eq!(heap.counters.live_mapped_payload_bytes, 0);
    }

    #[test]
    fn compact_large_scratch_preserves_exact_sizes_across_mixed_requests() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let n = LARGE_BYTES / 8;
        let medium = heap.allocate(2 * n, 8, 8, false).unwrap();
        let large = heap.allocate(4 * n, 8, 8, false).unwrap();
        retire(&mut heap, medium);
        retire(&mut heap, large);
        let small = heap.allocate(n, 8, 8, false).unwrap();
        let again = heap.allocate(2 * n, 8, 8, false).unwrap();
        assert_eq!(small[0], large[0]);
        assert_eq!(again[0], medium[0]);
        retire(&mut heap, small);
        let full = heap.allocate(4 * n, 8, 8, false).unwrap();
        assert_eq!(full[0], large[0]);
        retire(&mut heap, again);
        retire(&mut heap, full);
        heap.discard_private();
        assert_eq!(heap.counters.live_mapped_payload_bytes, 0);
    }

    #[test]
    fn compact_large_scratch_keeps_a_pair_of_large_mappings_available() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let n = LARGE_BYTES / 8;
        let first = heap.allocate(4 * n, 8, 8, false).unwrap();
        let second = heap.allocate(4 * n, 8, 8, false).unwrap();
        let medium = heap.allocate(2 * n, 8, 8, false).unwrap();
        retire(&mut heap, first);
        retire(&mut heap, medium);
        let small = heap.allocate(n, 8, 8, false).unwrap();
        assert_eq!(small[0], medium[0]);
        let full = heap.allocate(4 * n, 8, 8, false).unwrap();
        assert_eq!(full[0], first[0]);
        retire(&mut heap, second);
        retire(&mut heap, full);
        retire(&mut heap, small);
        heap.discard_private();
        assert_eq!(heap.counters.live_mapped_payload_bytes, 0);
    }

    #[test]
    fn compact_large_scratch_decline_leaves_no_live_request_or_worker_loan() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let n = LARGE_BYTES / 8;
        DENY.with(|deny| deny.set(true));
        let declined = heap.allocate(n, 8, 8, false);
        DENY.with(|deny| deny.set(false));
        assert_eq!(declined, Err(super::super::ALLOCATION));
        assert_eq!(heap.counters.payload_requests, 0);
        let mut worker = Heap::new();
        let view = worker.allocate(n, 8, 8, false).unwrap();
        assert_eq!(worker.counters.mapped_payload_requests, 0);
        heap.adopt(&mut worker).expect("worker transfers its mapped payload");
        drop(worker);
        retire(&mut heap, view);
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}

#[cfg(all(test, target_os = "macos"))]
mod shared_tests {
    use super::super::{Heap, OwnerStorage};
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const SHARED_BYTES: usize = 4 * LARGE_BYTES;
    static LIVE: AtomicUsize = AtomicUsize::new(0);

    unsafe extern "C" fn allocate(bytes: usize) -> *mut u8 {
        if bytes != SHARED_BYTES {
            return std::ptr::null_mut();
        }
        let p = unsafe { std::alloc::alloc(Layout::from_size_align(bytes, 8).unwrap()) };
        if !p.is_null() {
            LIVE.fetch_add(1, Ordering::Relaxed);
        }
        p
    }

    unsafe extern "C" fn release_shared(p: *mut u8) {
        let layout = Layout::from_size_align(SHARED_BYTES, 8).unwrap();
        unsafe { std::alloc::dealloc(p, layout) };
        LIVE.fetch_sub(1, Ordering::Relaxed);
    }

    #[test]
    fn shared_backing_outlives_reused_subranges() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        // SAFETY: the callback only loans spans of SHARED_BYTES.
        unsafe { heap.share_grid_pages(allocate, release_shared) };
        let n = (SHARED_BYTES / 2) / 8;
        let whole = heap.allocate(2 * n, 8, 8, false).unwrap();
        unsafe { heap.release(whole[5] as *mut _) }.unwrap();
        let a = heap.allocate(n, 8, 8, false).unwrap();
        let b = heap.allocate(n, 8, 8, false).unwrap();
        assert_eq!(a[0], whole[0]);
        assert_eq!(b[0] - a[0], (SHARED_BYTES / 2) as u64);
        // SAFETY: these are distinct live owners of the two halves.
        unsafe {
            heap.release(a[5] as *mut _).unwrap();
            heap.release(b[5] as *mut _).unwrap();
        }
        // The callback declines quarter-size loans. A standalone temporary
        // must neither pin a subrange nor evict the idle device buffer.
        let small = heap.allocate(n / 2, 8, 8, false).unwrap();
        assert_ne!(small[0], whole[0]);
        assert_eq!(LIVE.load(Ordering::Relaxed), 1);
        let again = heap.allocate(2 * n, 8, 8, false).unwrap();
        assert_eq!(again[0], whole[0]);
        assert_eq!(LIVE.load(Ordering::Relaxed), 1);
        heap.discard_private();
        assert_eq!(LIVE.load(Ordering::Relaxed), 0);
    }
}
