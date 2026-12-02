#![cfg(feature = "canonical-native-program-runtime")]
//! Count allocations made through the physical compact array ABI.

#[path = "../../../src/core/tests/support/allocation_probe.rs"]
pub mod allocation_probe;
#[global_allocator]
static ALLOCATOR: allocation_probe::ProbeAllocator = allocation_probe::ProbeAllocator;

#[test]
fn compact_workspace_services_make_no_system_allocations_on_success_or_exhaustion() {
    use mech_gpu::native_artifact::compact_runtime::{
        ALLOCATION, Heap, Owner, Workspace, WorkspaceRequirements, WorkspaceSlot,
        mech_compact_allocate, mech_compact_free,
    };
    use std::mem::MaybeUninit;
    let mut bound = WorkspaceRequirements::default();
    // More simultaneous owners than the system heap's inline registry.
    for width in 1..=32 {
        bound.require_f64_matrix(1, width).unwrap();
    }
    let mut words = [MaybeUninit::new(u64::MAX); 528];
    let mut slots: [WorkspaceSlot; 32] = std::array::from_fn(|_| WorkspaceSlot::default());
    let (_, requests, bytes) = allocation_probe::measured_with_bytes(|| {
        let mut workspace = Workspace::new(bound, &mut words, &mut slots).unwrap();
        let mut heap = Heap::with_workspace(&mut workspace).unwrap();
        for _ in 0..2 {
            let mut views = [[0u64; 6]; 32];
            for (index, view) in views.iter_mut().enumerate() {
                // SAFETY: this exclusive heap is live and the disjoint lane holds six words.
                let status = unsafe {
                    mech_compact_allocate(&mut heap, (index + 1) as u64, 8, 8, 1, view.as_mut_ptr())
                };
                assert_eq!(status, 0);
                assert_ne!(view[5], 0);
            }
            let mut denied = [u64::MAX; 6];
            // SAFETY: the same caller-owned heap and a disjoint output packet.
            let status =
                unsafe { mech_compact_allocate(&mut heap, 1, 8, 8, 0, denied.as_mut_ptr()) };
            assert_eq!((status, denied), (ALLOCATION, [u64::MAX; 6]));
            for view in views {
                // SAFETY: these fresh, unpublished handles have no references.
                assert_eq!(
                    unsafe { mech_compact_free(&mut heap, view[5] as *mut Owner) },
                    0
                );
            }
            heap.reset_workspace().unwrap();
        }
        assert_eq!(heap.counters.payload_requests, 64);
        assert_eq!(heap.counters.live_payload_bytes, 0);
    });
    assert_eq!((requests, bytes), (0, 0));
}
