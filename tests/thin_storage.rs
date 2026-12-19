//! Exercise both the regular heap and the inline host configuration.
#![cfg_attr(mech_thin_scoped, feature(allocator_api))]
extern crate alloc;

#[path = "../src/cli/commands/templates/thin_storage.rs.in"]
mod storage;

use storage::{Local, Words};

fn exercise(pool: Local) {
    let mut first: Words = pool.reserve(8);
    first.extend(0..8);
    let mut other = storage::allocator(&first).vector();
    other.extend(100..160);
    first.extend(8..50_000);
    assert!(first.iter().copied().eq(0..50_000));
    assert!(other.iter().copied().eq(100..160));
    assert!(first.try_reserve_exact(usize::MAX).is_err());
    let mut saved = storage::take(&mut first);
    assert!(first.is_empty());
    first.push(1);
    saved.truncate(10);
    assert_eq!(storage::release(saved), (0..10).collect::<Vec<_>>());
    assert_eq!(&*first, &[1]);
}

#[test]
fn heap_and_worker_handoff() {
    exercise(Local::default());
    let mut words = vec![100, 30, 12, 40];
    let p = words.as_ptr();
    let mut adopted = storage::adopt(words);
    assert_eq!(adopted.as_ptr(), p);
    adopted[1] = 14;
    words = storage::release(adopted);
    assert_eq!(words.as_ptr(), p);
    assert_eq!(words, [100, 14, 12, 40]);
}

#[cfg(mech_thin_scoped)]
#[test]
fn spill_keeps_both_buffers() {
    let frame = storage::Frame::new();
    // SAFETY: all buffers in exercise are dropped before return.
    exercise(unsafe { frame.allocator() });
}

#[cfg(mech_thin_scoped)]
#[test]
fn growth_alignment_and_export() {
    use std::alloc::{Allocator, Layout};
    let published = {
        let frame = storage::Frame::new();
        // SAFETY: only a released heap vector leaves this block.
        let pool = unsafe { frame.allocator() };
        let mut v: Words = pool.reserve(3);
        v.extend(1..4);
        let p = v.as_ptr();
        v.reserve_exact(61);
        assert_eq!(p, v.as_ptr());
        for align in [1, 2, 8, 16, 32, 64, 128, 4096] {
            for size in [0, 1, 17, 128, 65537] {
                let layout = Layout::from_size_align(size, align).unwrap();
                let q = pool.allocate_zeroed(layout).unwrap().cast::<u8>();
                assert_eq!(q.addr().get() % align, 0);
                // SAFETY: the allocator returned size initialized bytes for this layout.
                unsafe {
                    assert!(
                        std::slice::from_raw_parts(q.as_ptr(), size)
                            .iter()
                            .all(|&x| x == 0)
                    );
                    pool.deallocate(q, layout);
                }
            }
        }
        let result = storage::release(v);
        assert_ne!(result.as_ptr(), p);
        result
    };
    assert_eq!(published, [1, 2, 3]);
}

#[cfg(mech_thin_scoped)]
#[test]
fn exact_capacity_and_next_byte() {
    let frame = storage::Frame::new();
    // SAFETY: both vectors live entirely in this scope.
    let pool = unsafe { frame.allocator() };
    let mut bytes = pool.reserve(65536);
    let start = std::ptr::addr_of!(frame).addr();
    let extent = start..start + size_of_val(&frame);
    bytes.resize(65536, 3u8);
    assert!(extent.contains(&bytes.as_ptr().addr()));
    let mut extra = pool.vector();
    extra.push(17u8);
    assert!(!extent.contains(&extra.as_ptr().addr()));
    bytes.push(4);
    assert!(!extent.contains(&bytes.as_ptr().addr()));
    assert_eq!(bytes[65536], 4);
    assert!(bytes[..65536].iter().all(|&x| x == 3));
}
