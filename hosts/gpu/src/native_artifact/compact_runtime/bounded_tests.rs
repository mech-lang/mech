use super::*;
use mech_core::ManagedMemoryBudget;
use std::{
    cell::Cell,
    sync::atomic::{AtomicUsize, Ordering},
};

use super::backing_probe::measured;

#[cfg(target_os = "macos")]
#[path = "private_page_tests.rs"]
mod private_pages;

thread_local! {
    static DENY_AFTER: Cell<Option<usize>> = const { Cell::new(None) };
}

pub(super) fn deny_backing_allocation() -> bool {
    DENY_AFTER.with(|remaining| match remaining.get() {
        Some(0) => {
            remaining.set(None);
            true
        }
        Some(steps) => {
            remaining.set(Some(steps - 1));
            false
        }
        None => false,
    })
}

fn reserve_except(budget: &ManagedMemoryBudget, bytes: u64) -> mech_core::ManagedMemoryReservation {
    budget
        .reserve_capacity(budget.limit_bytes() - budget.used_bytes() - bytes)
        .unwrap()
}

fn allocate_bytes(heap: &mut Heap<'_>, len: u64, output: &mut View) -> u64 {
    // SAFETY: both the heap and the disjoint output lane are live.
    unsafe { mech_compact_allocate(heap, len, 1, 1, 1, output.as_mut_ptr()) }
}

fn initialize(view: &mut View, bytes: &[u8], references: u64) {
    assert!(bytes.len() as u64 <= view[2]);
    // SAFETY: the test supplies a fresh live U8 backing with sufficient
    // capacity. The owner and view stay live for all later checks.
    unsafe {
        ptr::copy_nonoverlapping(bytes.as_ptr(), view[0] as *mut u8, bytes.len());
        (*(view[5] as *mut Owner)).references = references;
    }
    view[1] = bytes.len() as u64;
    view[4] = view[1];
}

#[test]
fn bounded_cleanup_ignores_observation_resets() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let baseline = budget.used_bytes();
    let ((infrastructure, live_before_drop), backing) = measured(|| {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
        let infrastructure = budget.used_bytes();
        let mut first = [0; 6];
        let mut second = [0; 6];
        assert_eq!(allocate_bytes(&mut heap, 8, &mut first), 0);
        heap.counters = Counters::default();
        assert_eq!(allocate_bytes(&mut heap, 8, &mut second), 0);
        let live_before_drop = heap.counters.live_payload_bytes;
        drop(heap);
        (infrastructure, live_before_drop)
    });
    println!(
        "cleanup=reset-between-allocations records={} infrastructure={infrastructure} live_before_drop={live_before_drop} allocated={} freed={} account_before_heap={baseline} account_after_drop={}",
        owner_storage::RECORDS,
        backing.allocated,
        backing.freed,
        budget.used_bytes()
    );
    assert_eq!(
        backing.freed, backing.allocated,
        "every backing must be freed"
    );
    assert_eq!(budget.used_bytes(), baseline);
    assert_eq!(live_before_drop, 16);
    let descriptor = if owner_storage::RECORDS == 1 {
        size_of::<Owner>()
    } else {
        0
    };
    assert_eq!(backing.allocated, infrastructure as usize + 16 + descriptor);

    let ((after_reset, after_growth, after_reuse, after_empty), backing) = measured(|| {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
        let mut first = [0; 6];
        let mut second = [0; 6];
        assert_eq!(allocate_bytes(&mut heap, 8, &mut first), 0);
        assert_eq!(allocate_bytes(&mut heap, 8, &mut second), 0);
        heap.counters = Counters::default();
        heap.discard_private();
        let after_reset = (budget.used_bytes(), heap.counters.live_payload_bytes);

        assert_eq!(allocate_bytes(&mut heap, 8, &mut first), 0);
        heap.counters.live_payload_bytes = u64::MAX;
        assert_eq!(allocate_bytes(&mut heap, 8, &mut second), 0);
        let after_growth = (
            heap.counters.live_payload_bytes,
            heap.counters.peak_payload_bytes,
        );
        heap.discard_private();
        let after_reuse = (budget.used_bytes(), heap.counters.live_payload_bytes);

        heap.counters.live_payload_bytes = u64::MAX;
        heap.discard_private();
        let after_empty = (budget.used_bytes(), heap.counters.live_payload_bytes);
        drop(heap);
        (after_reset, after_growth, after_reuse, after_empty)
    });
    println!(
        "cleanup=discard-and-reuse records={} after_reset={after_reset:?} after_exaggerated_growth={after_growth:?} after_reuse={after_reuse:?} after_empty={after_empty:?} allocated={} freed={} account_after_drop={}",
        owner_storage::RECORDS,
        backing.allocated,
        backing.freed,
        budget.used_bytes()
    );
    let idle = (baseline + infrastructure, 0);
    assert_eq!(after_reset, idle);
    assert_eq!(after_growth, (16, 16));
    assert_eq!(after_reuse, idle);
    assert_eq!(after_empty, idle);
    assert_eq!(
        backing.allocated,
        infrastructure as usize + 2 * (16 + descriptor)
    );
    assert_eq!(backing.freed, backing.allocated);
    assert_eq!(budget.used_bytes(), baseline);
}

#[test]
fn bounded_transfer_ignores_observation_resets() {
    const CAPACITY: u64 = 13;
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let baseline = budget.used_bytes();
    for observation in [0, u64::MAX] {
        let ((infrastructure, retained), backing) = measured(|| {
            let (result, infrastructure) = {
                let mut storage = OwnerStorage::default();
                let mut heap =
                    Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
                let infrastructure = budget.used_bytes() - baseline;
                let mut scratch = [0; 6];
                let mut output = [0; 6];
                assert_eq!(allocate_bytes(&mut heap, 8, &mut scratch), 0);
                assert_eq!(allocate_bytes(&mut heap, CAPACITY, &mut output), 0);
                initialize(&mut output, &[17, 29], 1);
                let before = budget.used_bytes();
                let private_before = heap.bounded_mut().unwrap().live_payload_bytes();
                assert_eq!(private_before, 8 + CAPACITY);

                heap.counters.live_payload_bytes = observation;
                let mut bad = output;
                bad[3] = 2;
                // SAFETY: both views name the same still-live registered owner.
                // The changed row count must be refused before any transfer.
                assert!(matches!(unsafe { heap.take_u8_owned(bad) }, Err(INVALID)));
                assert_eq!(budget.used_bytes(), before);
                assert_eq!(
                    heap.bounded_mut().unwrap().live_payload_bytes(),
                    private_before
                );
                assert_eq!(heap.counters.live_payload_bytes, observation);

                let result = unsafe { heap.take_u8_owned(output) }.unwrap();
                assert_eq!(result.as_slice(), [17, 29]);
                assert_eq!(result.capacity() as u64, CAPACITY);
                assert_eq!(heap.counters.live_payload_bytes, 8);
                assert_eq!(
                    budget.used_bytes(),
                    baseline + infrastructure + 8 + CAPACITY
                );
                heap.discard_private();
                assert_eq!(heap.counters.live_payload_bytes, 0);
                assert_eq!(budget.used_bytes(), baseline + infrastructure + CAPACITY);
                (result, infrastructure)
            };
            let retained = budget.used_bytes() - baseline;
            assert_eq!(result.as_slice(), [17, 29]);
            assert_eq!(result.capacity() as u64, CAPACITY);
            drop(result);
            (infrastructure, retained)
        });
        println!(
            "transfer=secondary records={} public_before={observation} infrastructure={infrastructure} rejected_geometry=0x19403 private_after_transfer=8 retained_after_heap={retained} allocated={} freed={} account_after_release={}",
            owner_storage::RECORDS,
            backing.allocated,
            backing.freed,
            budget.used_bytes()
        );
        let descriptor = if owner_storage::RECORDS == 1 {
            size_of::<Owner>()
        } else {
            0
        };
        assert_eq!(
            backing.allocated,
            infrastructure as usize + 8 + CAPACITY as usize + descriptor
        );
        assert_eq!(backing.freed, backing.allocated);
        assert_eq!(retained, CAPACITY);
        assert_eq!(budget.used_bytes(), baseline);
    }
}

#[test]
fn exact_bookkeeping_admission_and_backing_failure_preserve_the_exclusive_storage() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let retained = budget.reserve_capacity(7).unwrap();
    let mut storage = OwnerStorage::default();
    let (heap, materialized) =
        measured(|| Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap());
    let infrastructure = budget.used_bytes() - retained.capacity_bytes();
    assert!(infrastructure > 0);
    assert_eq!(
        (materialized.allocated as u64, materialized.freed),
        (infrastructure, 0)
    );
    let (_, retired) = measured(|| drop(heap));
    assert_eq!(
        (retired.allocated, retired.freed as u64),
        (0, infrastructure)
    );
    assert_eq!(budget.used_bytes(), 7);

    let tight = budget.with_limits(7 + infrastructure - 1, 12);
    let (attempt, backing) =
        measured(|| Heap::try_with_owner_storage_and_budget(&mut storage, &tight));
    assert!(matches!(attempt, Err(ALLOCATION)));
    assert_eq!(
        (backing.allocated, backing.freed, budget.used_bytes()),
        (0, 0, 7)
    );
    drop(attempt);
    DENY_AFTER.set(Some(0));
    let (attempt, backing) =
        measured(|| Heap::try_with_owner_storage_and_budget(&mut storage, &budget));
    assert!(matches!(attempt, Err(ALLOCATION)));
    assert_eq!((backing.allocated, backing.freed), (0, 0));
    assert_eq!(budget.used_bytes(), 7);
    drop(attempt);

    DENY_AFTER.set(Some(1));
    let heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
    DENY_AFTER.set(None);
    assert_eq!(budget.used_bytes(), 7 + infrastructure);
    drop(heap);
    assert_eq!(budget.used_bytes(), 7);
    let exact = budget.with_limits(7 + infrastructure, 12);
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &exact).unwrap();
    let mut output = [71; 6];
    assert_eq!(allocate_bytes(&mut heap, 1, &mut output), ALLOCATION);
    assert_eq!(output, [71; 6]);
    assert_eq!(budget.used_bytes(), 7 + infrastructure);
    drop(heap);
    assert_eq!(budget.used_bytes(), 7);
    drop(retained);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn exact_payload_and_descriptor_admission_unwinds_a_failed_second_allocation() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
    let infrastructure = budget.used_bytes();
    for index in 0..owner_storage::RECORDS {
        let mut output = [0; 6];
        let (status, backing) = measured(|| allocate_bytes(&mut heap, 2, &mut output));
        assert_eq!(status, 0);
        assert_eq!((backing.allocated, backing.freed), (2, 0));
        assert_eq!(budget.used_bytes(), infrastructure + 2 * (index as u64 + 1));
    }
    let before = budget.used_bytes();
    let exact = 17 + size_of::<Owner>() as u64;
    let pressure = reserve_except(&budget, exact - 1);
    let mut output = [81; 6];
    let (status, backing) = measured(|| allocate_bytes(&mut heap, 17, &mut output));
    assert_eq!((status, output), (ALLOCATION, [81; 6]));
    assert_eq!((backing.allocated, backing.freed), (0, 0));
    assert_eq!(budget.used_bytes(), before + pressure.capacity_bytes());
    drop(pressure);
    for successful_steps in 0..=1 {
        DENY_AFTER.set(Some(successful_steps));
        let (status, backing) = measured(|| allocate_bytes(&mut heap, 17, &mut output));
        assert_eq!((status, output), (ALLOCATION, [81; 6]));
        assert_eq!(backing.allocated, successful_steps * 17);
        assert_eq!(backing.freed, backing.allocated);
        assert_eq!(budget.used_bytes(), before);
    }
    let pressure = reserve_except(&budget, exact);
    let (status, backing) = measured(|| allocate_bytes(&mut heap, 17, &mut output));
    assert_eq!(status, 0);
    assert_eq!((backing.allocated as u64, backing.freed), (exact, 0));
    assert_eq!(budget.used_bytes(), budget.limit_bytes());
    drop(pressure);
    initialize(&mut output, &[42], 1);
    let (result, backing) = measured(|| unsafe { heap.take_u8_owned(output).unwrap() });
    assert_eq!((backing.allocated, backing.freed), (0, size_of::<Owner>()));
    assert_eq!(result.as_slice(), [42]);
    assert_eq!(budget.used_bytes(), before + 17);
    drop(result);
    heap.discard_private();
    assert_eq!(budget.used_bytes(), infrastructure);
    drop(heap);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn bounded_allocations_keep_geometry_status_and_reuse_a_released_inline_slot() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
    let infrastructure = budget.used_bytes();
    for (capacity, stride, alignment, expected) in [
        (1, 0, 1, INVALID),
        (1, 1, 3, INVALID),
        (u64::MAX, 4, 0, INVALID),
        (u64::MAX, 4, 1, 1),
        (isize::MAX as u64, 1, 8, 1),
    ] {
        let mut output = [18; 6];
        let status = unsafe {
            mech_compact_allocate(
                &mut heap,
                capacity,
                stride,
                alignment,
                1,
                output.as_mut_ptr(),
            )
        };
        assert_eq!((status, output), (expected, [18; 6]));
        assert_eq!(budget.used_bytes(), infrastructure);
    }
    let owners = std::array::from_fn::<_, { owner_registry::BOUNDED_OWNERS }, _>(|_| {
        heap.allocate(4, 8, 8, true).unwrap()
    });
    let before = budget.used_bytes();
    let descriptors = owner_registry::BOUNDED_OWNERS - owner_storage::RECORDS;
    assert_eq!(
        before - infrastructure,
        (owners.len() * 32 + descriptors * size_of::<Owner>()) as u64
    );
    assert_eq!(heap.counters.mapped_payload_requests, 0);
    let mut output = [93; 6];
    DENY_AFTER.set(Some(0));
    assert_eq!(allocate_bytes(&mut heap, 1, &mut output), ALLOCATION);
    assert_eq!((output, budget.used_bytes()), ([93; 6], before));
    assert_eq!(
        DENY_AFTER.replace(None),
        Some(0),
        "full registry reached the backing allocator"
    );
    let released = owners[owner_storage::RECORDS][5] as *mut Owner;
    unsafe { heap.release(released).unwrap() };
    let fresh = heap.allocate(4, 8, 8, true).unwrap();
    assert_eq!(
        unsafe { (*(fresh[5] as *const Owner)).slot },
        owner_storage::RECORDS
    );
    assert_eq!(
        unsafe { std::slice::from_raw_parts(fresh[0] as *const u64, 4) },
        [0; 4]
    );
    assert_eq!(budget.used_bytes(), before);
    heap.discard_private();
    assert_eq!(budget.used_bytes(), infrastructure);
    drop(heap);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn copy_and_growth_admit_destination_while_aliased_source_is_live() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
    let infrastructure = budget.used_bytes();
    let mut source = heap.allocate(8, 1, 1, false).unwrap();
    initialize(&mut source, &[17, 29], 2);
    let incoming = [21u8, 31];
    let borrowed = [incoming.as_ptr() as u64, 2, 2, 1, 2, 0];
    let mut output = source;
    let pressure = reserve_except(&budget, 15);
    let before = budget.used_bytes();
    for (input, consume) in [(&source, 1), (&borrowed, 0)] {
        let status = unsafe {
            mech_compact_writable(
                &mut heap,
                input.as_ptr(),
                consume,
                16,
                1,
                1,
                output.as_mut_ptr(),
            )
        };
        assert_eq!(
            (status, output, budget.used_bytes()),
            (ALLOCATION, source, before)
        );
    }
    assert_eq!(incoming, [21, 31]);
    assert_eq!(
        unsafe { std::slice::from_raw_parts(source[0] as *const u8, 2) },
        [17, 29]
    );
    assert_eq!(unsafe { (*(source[5] as *const Owner)).references }, 2);
    drop(pressure);
    assert_eq!(
        unsafe {
            mech_compact_writable(&mut heap, source.as_ptr(), 1, 16, 1, 1, output.as_mut_ptr())
        },
        0
    );
    assert_ne!(output[0], source[0]);
    assert_eq!(
        unsafe { std::slice::from_raw_parts(output[0] as *const u8, 2) },
        [17, 29]
    );
    let descriptor = if owner_storage::RECORDS == 1 {
        size_of::<Owner>() as u64
    } else {
        0
    };
    assert_eq!(budget.used_bytes(), infrastructure + 8 + 16 + descriptor);
    heap.discard_private();
    assert_eq!(budget.used_bytes(), infrastructure);
}

#[test]
fn terminal_append_with_vacant_borrowed_owner_still_admits_payload() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
    let infrastructure = budget.used_bytes();
    let bytes = [42u8, 43, 44, 45];
    let prefix = [bytes.as_ptr() as u64, 2, 5, 1, 2, 0];
    let mut output = [19; 6];
    let append = |heap: &mut Heap<'_>, output: &mut View| unsafe {
        mech_compact_finish_byte_appends(heap, output, &prefix, 91, 1, bytes.as_ptr().add(2), 2)
    };
    let pressure = reserve_except(&budget, 4);
    let (status, backing) = measured(|| append(&mut heap, &mut output));
    assert_eq!(status, ALLOCATION);
    assert_eq!(output, [19; 6]);
    assert_eq!((backing.allocated, backing.freed), (0, 0));
    assert_eq!(
        budget.used_bytes(),
        infrastructure + pressure.capacity_bytes()
    );
    drop(pressure);
    assert_eq!(append(&mut heap, &mut output), 0);
    assert_eq!(unsafe { (*(output[5] as *const Owner)).slot }, 0);
    let result = unsafe { heap.take_u8_owned(output).unwrap() };
    assert_eq!(result.as_slice(), [42, 43, 91, 44, 45]);
    assert_eq!(bytes, [42, 43, 44, 45]);
    assert_eq!(budget.used_bytes(), infrastructure + 5);
}

#[test]
fn transfer_preserves_failed_views_and_covers_both_empty_representations() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
    let infrastructure = budget.used_bytes();
    let canonical = heap.allocate(0, 1, 1, false).unwrap();
    let (empty, backing) = measured(|| unsafe { heap.take_u8_owned(canonical).unwrap() });
    assert_eq!(
        (empty.is_empty(), empty.len(), empty.capacity()),
        (true, 0, 0)
    );
    assert_eq!(
        (backing.allocated, backing.freed, budget.used_bytes()),
        (0, 0, infrastructure)
    );
    let borrowed = [9u8];
    let borrowed = [borrowed.as_ptr() as u64, 1, 1, 1, 1, 0];
    assert!(matches!(
        unsafe { heap.take_u8_owned(borrowed) },
        Err(INVALID)
    ));
    let mut view = heap.allocate(32, 1, 1, false).unwrap();
    initialize(&mut view, &[], 2);
    assert!(matches!(unsafe { heap.take_u8_owned(view) }, Err(INVALID)));
    assert!(matches!(unsafe { heap.take_u8(view) }, Err(INVALID)));
    initialize(&mut view, &[], 1);
    let mut bad = view;
    bad[3] = 2;
    assert!(matches!(unsafe { heap.take_u8_owned(bad) }, Err(INVALID)));
    bad = view;
    bad[0] = borrowed[0];
    assert!(matches!(unsafe { heap.take_u8_owned(bad) }, Err(INVALID)));
    assert_eq!(budget.used_bytes(), infrastructure + 32);
    let (result, backing) = measured(|| unsafe { heap.take_u8_owned(view).unwrap() });
    assert_eq!((result.is_empty(), result.capacity()), (true, 32));
    assert_eq!((backing.allocated, backing.freed), (0, 0));
    assert_eq!(heap.counters.live_payload_bytes, 0);
    drop(heap);
    assert_eq!(budget.used_bytes(), 32);
    drop((empty, result));
    assert_eq!(budget.used_bytes(), 0);
    assert!(matches!(
        unsafe { Heap::new().take_u8_owned(canonical) },
        Err(INVALID)
    ));
}

#[test]
fn retained_output_survives_heap_and_storage_and_denies_other_heap_backing() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let (output, infrastructure) = {
        let original = budget.clone();
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &original).unwrap();
        let infrastructure = original.used_bytes();
        let mut source = heap.allocate(16, 1, 1, false).unwrap();
        initialize(&mut source, &[42, 8], 1);
        let result = unsafe { heap.take_u8_owned(source).unwrap() };
        assert_eq!(heap.counters.live_payload_bytes, 0);
        (result, infrastructure)
    };
    assert_eq!(output.as_slice(), [42, 8]);
    assert_eq!(budget.used_bytes(), 16);
    let mut storage = OwnerStorage::default();
    let view = budget.with_limits(infrastructure + 16, 3);
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &view).unwrap();
    let mut packet = [68; 6];
    assert_eq!(allocate_bytes(&mut heap, 16, &mut packet), ALLOCATION);
    assert_eq!(packet, [68; 6]);
    drop(output);
    assert_eq!(allocate_bytes(&mut heap, 16, &mut packet), 0);
    heap.discard_private();
    assert_eq!(budget.used_bytes(), infrastructure);
    drop(heap);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn bounded_parallel_refuses_before_workers_or_output_and_cannot_adopt() {
    static WORKER_CALLS: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn worker(_: *mut Heap, _: *const u64, _: *mut u64) -> NativeStatus {
        WORKER_CALLS.fetch_add(1, Ordering::Relaxed);
        NativeStatus {
            status: 0,
            origin: 0,
        }
    }
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
    let before = budget.used_bytes();
    let input = [1, 2];
    let mut output = [25, 26];
    let (status, backing) = measured(|| unsafe {
        mech_compact_parallel(
            &mut heap,
            worker as *const () as usize,
            input.as_ptr(),
            1,
            1,
            2,
            output.as_mut_ptr(),
        )
    });
    assert_eq!((status.status, status.origin), (INVALID, u64::MAX));
    assert_eq!(WORKER_CALLS.load(Ordering::Relaxed), 0);
    assert_eq!(
        (backing.allocated, backing.freed, budget.used_bytes()),
        (0, 0, before)
    );
    assert_eq!(output, [25, 26]);
    assert_eq!(heap.parallel_batches, 0);
    let mut diagnostic = Heap::new();
    diagnostic.allocate(1, 1, 1, false).unwrap();
    assert_eq!(heap.adopt(&mut diagnostic), Err(INVALID));
    assert_eq!(diagnostic.counters.live_payload_bytes, 1);
    assert_eq!(budget.used_bytes(), before);
}

macro_rules! typed_transfer_cases {
    ($test:ident, $element:ty, $take:ident) => {
        #[test]
        fn $test() {
            let budget = ManagedMemoryBudget::new(64 * 1024);
            let width = size_of::<$element>();
            let alignment = align_of::<$element>();
            let values = [<$element>::MAX - 17, <$element>::MAX - 29];
            let ((result, allocated_empty, canonical_empty), backing) = measured(|| {
                let mut storage = OwnerStorage::default();
                let mut heap =
                    Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
                // Keep the first registration occupied so the result can use
                // a secondary descriptor and its separate capacity claim.
                let _private = heap.allocate(4, 1, 1, false).unwrap();
                let canonical = heap.allocate(0, width, alignment, false).unwrap();
                let empty = heap.allocate(5, width, alignment, false).unwrap();
                let mut view = heap.allocate(8, width, alignment, false).unwrap();
                // SAFETY: the two descriptors and the nonempty backing are live.
                // The allocation has exactly this element layout and sufficient space.
                unsafe {
                    ptr::copy_nonoverlapping(
                        values.as_ptr(),
                        view[0] as *mut $element,
                        values.len(),
                    );
                    (*(view[5] as *mut Owner)).references = 1;
                    (*(empty[5] as *mut Owner)).references = 1;
                }
                view[1] = values.len() as u64;
                view[4] = view[1];
                let before = budget.used_bytes();
                // These descriptors and pointers remain genuine and live for
                // every validation call. Restore changes before checking results.
                let token = view[5] as *mut Owner;
                for dimension in [0, 1, 2] {
                    let bad_view = match dimension {
                        0 => [
                            values.as_ptr() as u64,
                            view[1],
                            view[2],
                            1,
                            view[4],
                            view[5],
                        ],
                        1 => [view[0], view[1], view[2] + 1, 1, view[4], view[5]],
                        _ => [view[0], view[1], view[2], 2, view[4], view[5]],
                    };
                    assert!(matches!(unsafe { heap.$take(bad_view) }, Err(INVALID)));
                }
                let mut bad_columns = view;
                bad_columns[4] += 1;
                assert!(matches!(unsafe { heap.$take(bad_columns) }, Err(INVALID)));
                let mut bad_length = view;
                bad_length[1] = view[2] + 1;
                bad_length[4] = bad_length[1];
                assert!(matches!(unsafe { heap.$take(bad_length) }, Err(INVALID)));
                let borrowed = [values.as_ptr() as u64, 2, 2, 1, 2, 0];
                assert!(matches!(unsafe { heap.$take(borrowed) }, Err(INVALID)));
                {
                    let mut separate = OwnerStorage::default();
                    let mut other =
                        Heap::try_with_owner_storage_and_budget(&mut separate, &budget).unwrap();
                    assert!(matches!(unsafe { other.$take(view) }, Err(INVALID)));
                }
                for (stride, layout, references) in [
                    (width + 1, alignment, 1),
                    (width, alignment * 2, 1),
                    (width, alignment | Owner::MAPPED, 1),
                    (width, alignment, 2),
                ] {
                    // SAFETY: the real descriptor remains registered and its
                    // original layout is restored before any owner destruction.
                    let refused = unsafe {
                        (*token).stride = stride;
                        (*token).alignment_and_mapping = layout;
                        (*token).references = references;
                        let refused = heap.$take(view);
                        (*token).stride = width;
                        (*token).alignment_and_mapping = alignment;
                        (*token).references = 1;
                        refused
                    };
                    assert!(matches!(refused, Err(INVALID)));
                    assert_eq!(budget.used_bytes(), before);
                }
                heap.counters = Counters::default();
                // SAFETY: all three views belong to this live heap and any
                // initialized prefix has the matching scalar element type.
                let rows = unsafe {
                    (
                        heap.$take(view).unwrap(),
                        heap.$take(empty).unwrap(),
                        heap.$take(canonical).unwrap(),
                    )
                };
                heap.counters = Counters::default();
                rows
            });
            assert_eq!(result.as_slice(), values);
            assert_eq!((result.len(), result.capacity()), (2, 8));
            assert!(allocated_empty.is_empty() && canonical_empty.is_empty());
            assert_eq!(
                (allocated_empty.capacity(), canonical_empty.capacity()),
                (5, 0)
            );
            assert_eq!(backing.allocated - backing.freed, 13 * width);
            assert_eq!(budget.used_bytes(), (13 * width) as u64);
            let (_, freed) = measured(|| drop((result, allocated_empty, canonical_empty)));
            assert_eq!(freed.freed, 13 * width);
            assert_eq!(budget.used_bytes(), 0);
        }
    };
}

typed_transfer_cases!(
    u16_typed_transfer_retains_exact_backing,
    u16,
    take_u16_owned
);
typed_transfer_cases!(
    u32_typed_transfer_retains_exact_backing,
    u32,
    take_u32_owned
);
typed_transfer_cases!(
    u64_typed_transfer_retains_exact_backing,
    u64,
    take_u64_owned
);
