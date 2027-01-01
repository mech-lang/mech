//! The optional snapshot may use only otherwise unused backing.
use super::{FixedTransforms, Heap, mech_compact_fixed_transform, tests::increment};
use crate::native_artifact::compact_runtime::{ALLOCATION, OwnerStorage};
use mech_core::ManagedMemoryBudget;

fn visit(heap: &mut Heap<'_>, step: u64) -> u64 {
    let mut words = [9u32; 64];
    let packet = [
        step,
        words.as_mut_ptr().expose_provenance() as u64,
        64,
        1,
        64,
        0,
        64,
    ];
    let mut marker = 0;
    // SAFETY: the test stub operates synchronously on the complete writable
    // row and the one-word marker identifies a real invocation of the stub.
    let result =
        unsafe { mech_compact_fixed_transform(heap, packet.as_ptr(), &mut marker, increment, 1) };
    if step == 0 {
        assert_eq!((result.status, result.site, words[0]), (5, 123, 7));
    } else {
        assert_eq!((result.status, result.site), (0, 0));
        assert_eq!(words, [9 + step as u32; 64]);
    }
    marker
}

#[test]
fn private_snapshots_preserve_denials_retry_and_invocation_lifetime() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut storage = OwnerStorage::default();
    for _ in 0..2 {
        let mut heap = Heap::try_with_private_scratch(&mut storage, &budget, true).unwrap();
        let base = budget.used_bytes();
        let bytes = size_of::<FixedTransforms>() as u64;
        let pressure = budget
            .reserve_capacity(budget.limit_bytes() - base - bytes + 1)
            .unwrap();
        for _ in 0..2 {
            assert_eq!(visit(&mut heap, 3), 17);
            assert_eq!(budget.used_bytes(), base + pressure.capacity_bytes());
        }
        drop(pressure);
        assert_eq!(visit(&mut heap, 0), 17);
        assert_eq!(visit(&mut heap, 0), 17);
        assert_eq!(visit(&mut heap, 3), 17);
        assert_eq!(visit(&mut heap, 3), 0);
        assert_eq!(visit(&mut heap, 4), 17);
        assert_eq!(visit(&mut heap, 3), 0);
        assert_eq!(budget.used_bytes(), base + bytes);
        heap.discard_private();
        assert_eq!(budget.used_bytes(), base);
        assert_eq!(visit(&mut heap, 3), 17);
        drop(heap);
        assert_eq!(budget.used_bytes(), 0);
    }
}

#[test]
fn required_backing_takes_priority_over_optional_snapshot() {
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_private_scratch(&mut storage, &budget, true).unwrap();
    let base = budget.used_bytes();
    let available = (budget.limit_bytes() - base) as usize;
    assert_eq!(visit(&mut heap, 3), 17);
    assert_eq!(visit(&mut heap, 3), 0);
    assert_eq!(heap.allocate(available + 1, 1, 1, false), Err(ALLOCATION));
    assert_eq!(budget.used_bytes(), base);
    assert_eq!(visit(&mut heap, 3), 17);
    heap.allocate(available, 1, 1, false).unwrap();
    assert_eq!(budget.used_bytes(), budget.limit_bytes());
    assert_eq!(visit(&mut heap, 3), 17);
    heap.discard_private();
    assert_eq!(budget.used_bytes(), base);
    assert_eq!(visit(&mut heap, 3), 17);
    assert_eq!(visit(&mut heap, 3), 0);
    drop(heap);
    assert_eq!(budget.used_bytes(), 0);
}
