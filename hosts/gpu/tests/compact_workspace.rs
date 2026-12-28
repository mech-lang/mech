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

#[test]
fn workspace_query_reuses_colors_and_restores_source_bounds_above_the_tier() {
    use mech_gpu::native_artifact::compact_runtime::{
        F64ProductPlacement, F64StackPlan, F64WorkspacePlan, F64WorkspaceStep, INVALID,
    };
    let steps = [
        (2, 2, F64WorkspaceStep::Product(0, 1)),
        (3, 3, F64WorkspaceStep::Product(2, 1)),
        (4, 4, F64WorkspaceStep::Product(3, 1)),
        (5, 5, F64WorkspaceStep::Product(4, 0)),
    ];
    let colors = [Some(0), Some(1), Some(0), None];
    let products: Vec<_> = steps
        .iter()
        .zip(colors)
        .map(|((_, output, step), scratch)| {
            let F64WorkspaceStep::Product(a, b) = step else {
                unreachable!()
            };
            F64ProductPlacement {
                operands: [*a, *b],
                output: *output,
                axes: [(Some(0), 0, None), (Some(1), 0, None)],
                scratch,
            }
        })
        .collect();
    let plan = F64WorkspacePlan {
        inputs: &[(0, 0, true), (1, 6, true)],
        steps: &steps,
        automatic: Some(F64StackPlan {
            tier_bytes: 64,
            slots: 2,
            inputs: &[(0, 0, None), (1, 6, None)],
            products: &products,
        }),
    };
    let backing = [1.0f64; 9];
    for (side, bytes, slots) in [(0, 0, 0), (2, 32, 1), (3, 288, 4)] {
        let words = [backing.as_ptr() as u64, side * side, 9, side, side, 0];
        let input = [words, words].concat();
        let bound = plan.requirements(&input).unwrap();
        assert_eq!((bound.payload_bytes(), bound.owner_slots()), (bytes, slots));
        assert_eq!(plan.requirements(&input[..8]), Err(INVALID));
    }
}

#[test]
fn workspace_query_sizes_only_the_final_epilogue_result_or_the_full_broadcast_fallback() {
    use mech_gpu::native_artifact::compact_runtime::{
        ALLOCATION, F64ProductPlacement, F64StackPlan, F64WorkspacePlan, F64WorkspaceStep, INVALID,
        Workspace, WorkspaceSlot,
    };
    let source = [
        (2, 5, F64WorkspaceStep::Product(0, 1)),
        (3, 6, F64WorkspaceStep::Broadcast(3, 5)),
        (4, 7, F64WorkspaceStep::Broadcast(4, 2)),
        (5, 8, F64WorkspaceStep::Broadcast(6, 7)),
    ];
    let steps = [(0, 1, 5), (3, 5, 6), (4, 2, 7), (6, 7, 8)].map(|(lhs, rhs, output)| {
        F64ProductPlacement {
            operands: [lhs, rhs],
            output,
            axes: [(Some(0), 0, None), (Some(1), 0, None)],
            scratch: None,
        }
    });
    let ports = [
        (0, 0, true),
        (1, 6, true),
        (2, 12, true),
        (3, 18, false),
        (4, 19, false),
    ];
    let positioned = ports.map(|(id, at, _)| (id, at, None));
    let plan = F64WorkspacePlan {
        inputs: &ports,
        steps: &source,
        automatic: Some(F64StackPlan {
            tier_bytes: 0,
            slots: 0,
            inputs: &positioned,
            products: &steps,
        }),
    };
    let backing = [0.0f64; 64];
    for (rows, columns, c_rows, c_columns, words, owners) in [
        (2, 4, 2, 4, 8, 1),
        (3, 2, 3, 2, 6, 1),
        (0, 4, 0, 4, 0, 0),
        // The third source matrix repeats along one or both axes. The ordinary
        // fallback reserves all four materializations in source order.
        (2, 4, 1, 4, 28, 4),
        (2, 4, 2, 1, 26, 4),
        (2, 4, 1, 1, 25, 4),
    ] {
        let mut packet = Vec::new();
        for (r, c) in [(rows, 3), (3, columns), (c_rows, c_columns)] {
            packet.extend([backing.as_ptr() as u64, r * c, 64, r, c, 0]);
        }
        packet.extend([(-0.0f64).to_bits(), f64::NAN.to_bits()]);
        let bound = plan.requirements(&packet).unwrap();
        assert_eq!(
            (bound.payload_words(), bound.owner_slots()),
            (words, owners)
        );
        if owners != 0 {
            let mut payload = vec![std::mem::MaybeUninit::<u64>::uninit(); words];
            let mut slots: Vec<_> = (0..owners).map(|_| WorkspaceSlot::default()).collect();
            assert!(Workspace::new(bound, &mut payload, &mut slots).is_ok());
            assert!(matches!(
                Workspace::new(bound, &mut payload[..words - 1], &mut slots),
                Err(ALLOCATION)
            ));
            assert!(matches!(
                Workspace::new(bound, &mut payload, &mut slots[..owners - 1]),
                Err(ALLOCATION)
            ));
        }
        assert_eq!(plan.requirements(&packet[..19]), Err(INVALID));
        if rows != 0 {
            packet[15] = 5;
            packet[13] = 5 * c_columns;
            assert_eq!(plan.requirements(&packet), Err(INVALID));
        }
    }
}
