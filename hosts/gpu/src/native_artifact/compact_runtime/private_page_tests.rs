//! Bounded private scratch in a checked invocation with a byte result.
use super::*;

fn words() -> usize {
    // Include a partial page to check exact payload accounting.
    zero_pages::minimum_mapping_bytes() / size_of::<u32>() + 1
}

#[test]
fn private_pages_keep_the_claim_through_denial_cleanup_and_reuse() {
    let bytes = (words() * 4) as u64;
    let budget = ManagedMemoryBudget::new(bytes + 64 * 1024);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_private_scratch(&mut storage, &budget, true).unwrap();
    let base = budget.used_bytes();
    let held = reserve_except(&budget, bytes - 1);
    assert_eq!(heap.allocate(words(), 4, 4, true), Err(ALLOCATION));
    assert_eq!(heap.counters.mapped_payload_requests, 0);
    drop(held);

    zero_pages::DENY.with(|deny| deny.set(true));
    let denied = heap.allocate(words(), 4, 4, true);
    zero_pages::DENY.with(|deny| deny.set(false));
    assert_eq!(denied, Err(ALLOCATION));
    assert_eq!(budget.used_bytes(), base);
    assert!(heap.first_owner.is_null());

    let held = reserve_except(&budget, bytes);
    for _ in 0..2 {
        let mut view = heap.allocate(words(), 4, 4, true).unwrap();
        assert_eq!(budget.used_bytes(), budget.limit_bytes());
        assert_eq!(heap.counters.live_mapped_payload_bytes, bytes);
        let token = view[5] as *mut Owner;
        // SAFETY: this fresh private backing is exclusively owned, has the
        // requested U32 layout and was zero-initialized over the full extent.
        unsafe {
            assert!((*token).is_mapped());
            let row = std::slice::from_raw_parts_mut(view[0] as *mut u32, words());
            assert!(row.iter().all(|&word| word == 0));
            row[0] = u32::MAX;
            row[words() - 1] = 17;
            (*token).references = 1;
        }
        view[1] = words() as u64;
        view[4] = view[1];
        // SAFETY: the genuine owner is live. A mapped row must never be
        // transferred to an allocator-owned typed output.
        assert!(matches!(unsafe { heap.take_u32_owned(view) }, Err(INVALID)));
        assert_eq!(budget.used_bytes(), budget.limit_bytes());
        heap.counters = Counters::default();
        heap.discard_private();
        assert!(heap.first_owner.is_null());
        assert_eq!(budget.used_bytes(), base + held.capacity_bytes());
    }
    drop(held);
    drop(heap);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn byte_output_stays_ordinary_and_registered_after_scratch_release() {
    let budget = ManagedMemoryBudget::new(16 * 1024 * 1024);
    let bytes = words() * 4;
    let result = {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::try_with_private_scratch(&mut storage, &budget, true).unwrap();
        let scratch = heap.allocate(words(), 4, 4, true).unwrap();
        let mut result = heap.allocate(bytes, 1, 1, true).unwrap();
        initialize(&mut result, b"bytes", 1);
        // SAFETY: the scratch has no live references. The independent U8
        // result holds the only reference to its initialized backing.
        unsafe {
            heap.release(scratch[5] as *mut Owner).unwrap();
            assert_eq!(heap.counters.live_mapped_payload_bytes, 0);
            assert!(!(*(result[5] as *mut Owner)).is_mapped());
            heap.take_u8_owned(result).unwrap()
        }
    };
    assert_eq!(result.as_slice(), b"bytes");
    assert_eq!(budget.used_bytes(), bytes as u64);
    drop(result);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn general_typed_heaps_and_noninline_descriptors_keep_fallible_backing() {
    let budget = ManagedMemoryBudget::new(16 * 1024 * 1024);
    let mut storage = OwnerStorage::default();
    {
        let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
        let mut view = heap.allocate(words(), 4, 4, true).unwrap();
        assert_eq!(heap.counters.mapped_payload_requests, 0);
        // SAFETY: this fresh ordinary allocation is zero-initialized, and
        // its sole reference is transferred to the typed row.
        let row = unsafe {
            (*(view[5] as *mut Owner)).references = 1;
            view[1] = 1;
            view[4] = 1;
            heap.take_u32_owned(view).unwrap()
        };
        assert_eq!(row.as_slice(), &[0]);
    }
    assert_eq!(budget.used_bytes(), 0);
    let mut heap = Heap::try_with_private_scratch(&mut storage, &budget, true).unwrap();
    for _ in 0..owner_storage::RECORDS {
        heap.allocate(8, 1, 1, false).unwrap();
    }
    let before = budget.used_bytes();
    DENY_AFTER.set(Some(1));
    assert_eq!(heap.allocate(words(), 4, 4, true), Err(ALLOCATION));
    assert_eq!(DENY_AFTER.get(), None);
    assert_eq!(budget.used_bytes(), before);
    heap.allocate(words(), 4, 4, true).unwrap();
    assert_eq!(heap.counters.mapped_payload_requests, 0);
    assert_eq!(
        budget.used_bytes(),
        before + (words() * 4 + size_of::<Owner>()) as u64
    );
    drop(heap);
    assert_eq!(budget.used_bytes(), 0);
}
