//! Prepare the compact storage adapter from the compiler's admitted allocation graph.
use super::*;
use compact_runtime::{
    ALLOCATION, INVALID, Owner, Workspace, WorkspaceRequirements, WorkspaceSlot,
    mech_compact_release_owner,
};
use std::collections::BTreeMap;
use std::mem::MaybeUninit;

enum Step {
    Copy(usize),
    Product(usize, usize),
    Broadcast(usize, usize),
}
include!("allocation_graph.rs");

fn broadcast_axis(a: usize, b: usize) -> Result<usize, u64> {
    let extent = if a == 1 {
        b
    } else if b == 1 || b == a {
        a
    } else {
        return Err(INVALID);
    };
    u32::try_from(extent).map_err(|_| INVALID)?;
    Ok(extent)
}

fn requirements(input: &[u64], short_payload: bool) -> Result<WorkspaceRequirements, u64> {
    let mut shapes = BTreeMap::new();
    let mut plan = WorkspaceRequirements::default();
    for &(value, offset, matrix) in INPUT_GEOMETRY {
        let shape = if matrix {
            let rows = usize::try_from(input[offset + 3]).map_err(|_| INVALID)?;
            let columns = usize::try_from(input[offset + 4]).map_err(|_| INVALID)?;
            let length = usize::try_from(input[offset + 1]).map_err(|_| INVALID)?;
            if rows.checked_mul(columns) != Some(length) || input[offset + 1] > input[offset + 2] {
                return Err(INVALID);
            }
            [rows, columns]
        } else {
            [1, 1]
        };
        assert!(shapes.insert(value, shape).is_none());
    }
    let last = GRAPH
        .iter()
        .rposition(|(_, _, s)| !matches!(s, Step::Copy(_)));
    for (index, &(_, output, ref step)) in GRAPH.iter().enumerate() {
        // The shortened budget is used only in the separate exhaustion test.
        let shrink = short_payload && Some(index) == last;
        let shape = match *step {
            Step::Copy(src) => shapes[&src],
            Step::Product(lhs, rhs) => {
                let (a, b) = (shapes[&lhs], shapes[&rhs]);
                if shrink {
                    if a[1] != b[0] {
                        return Err(INVALID);
                    }
                    [a[0], b[1]]
                } else {
                    plan.require_f64_product(a, b)?
                }
            }
            Step::Broadcast(lhs, rhs) => {
                let (a, b) = (shapes[&lhs], shapes[&rhs]);
                let shape = [broadcast_axis(a[0], b[0])?, broadcast_axis(a[1], b[1])?];
                if !shrink {
                    plan.require_f64_matrix(shape[0], shape[1])?;
                }
                shape
            }
        };
        if shrink {
            let cells = shape[0].checked_mul(shape[1]).ok_or(INVALID)?;
            plan.require_f64_matrix(1, cells.checked_sub(1).ok_or(INVALID)?)?;
        }
        assert!(shapes.insert(output, shape).is_none());
    }
    Ok(plan)
}

pub(super) fn release_outputs(heap: &mut Heap<'_>, output: &[u64]) {
    for &offset in OUTPUT_OWNERS {
        let owner = output[offset] as *mut Owner;
        if !owner.is_null() {
            // SAFETY: each published owner lane was admitted by the compact metadata.
            // Inspection has consumed this output and the caller holds its reference.
            assert_eq!(unsafe { mech_compact_release_owner(heap, owner) }, 0);
        }
    }
    assert_eq!(heap.counters.live_payload_bytes, 0);
}

fn reversed_expectations() -> Vec<u64> {
    let mut out = EXPECTED.to_vec();
    let mut at = 0;
    for leaf in OUTPUTS {
        match leaf {
            Output::Matrix(_, rows, columns) => {
                let end = at + rows * columns;
                out[at..end].reverse();
                at = end;
            }
            _ => at += 1,
        }
    }
    assert_eq!(at, out.len());
    out
}

fn deny(
    plan: WorkspaceRequirements,
    bindings: &Bindings,
    words: &mut [MaybeUninit<u64>],
    slots: &mut [WorkspaceSlot],
) {
    let n = plan.payload_words();
    let k = plan.owner_slots();
    assert!(n > 0 && k > 0);
    assert!(matches!(
        Workspace::new(plan, &mut words[..n - 1], slots),
        Err(ALLOCATION)
    ));
    assert!(matches!(
        Workspace::new(plan, words, &mut slots[..k - 1]),
        Err(ALLOCATION)
    ));
    let short = requirements(&bindings.input, true).unwrap();
    let mut ws = Workspace::new(short, words, slots).unwrap();
    let mut heap = Heap::with_workspace(&mut ws).unwrap();
    failed_call("payload", &mut heap, bindings);
    heap.discard_private();
    heap.reset_workspace().unwrap();

    // Exhaust owner records while leaving enough aligned payload for the entire
    // numerical entry. Keep the earlier allocation readable across the failure.
    let mut owner_limit = WorkspaceRequirements::default();
    owner_limit
        .require_allocation(
            plan.payload_bytes()
                .checked_add(plan.payload_alignment())
                .unwrap(),
            1,
            plan.payload_alignment(),
        )
        .unwrap();
    let mut spare = vec![MaybeUninit::new(0); owner_limit.payload_words()];
    let mut one = [WorkspaceSlot::default()];
    let mut isolated = Workspace::new(owner_limit, &mut spare, &mut one).unwrap();
    let mut held = Heap::with_workspace(&mut isolated).unwrap();
    let mut token = [0; 6];
    // SAFETY: the exclusive context and separate six-word result remain live.
    assert_eq!(
        unsafe {
            compact_runtime::mech_compact_allocate(&mut held, 1, 1, 1, 0, token.as_mut_ptr())
        },
        0
    );
    unsafe {
        (token[0] as *mut u8).write(73);
        (*(token[5] as *mut Owner)).references = 1;
    }
    failed_call("owners", &mut held, bindings);
    assert_eq!(unsafe { (token[0] as *const u8).read() }, 73);
    assert_eq!(held.counters.live_payload_bytes, 1);
    assert_eq!(
        unsafe { mech_compact_release_owner(&mut held, token[5] as *mut Owner) },
        0
    );
    held.discard_private();
    assert_eq!(held.counters.live_payload_bytes, 0);
    held.reset_workspace().unwrap();
}

fn failed_call(reason: &str, heap: &mut Heap<'_>, bindings: &Bindings) {
    let mut output = [u64::MAX; OUTPUT_WORDS];
    // SAFETY: the entire typed entry is invoked with the same valid packet and an
    // explicit bounded workspace. Failure may write private temporaries only.
    let call = || unsafe {
        mech_compact_closed_v2(
            (heap as *mut Heap).cast(),
            bindings.input.as_ptr(),
            output.as_mut_ptr(),
        )
    };
    #[cfg(all(workspace_graph, allocation_probe))]
    let (status, allocations) = allocation_probe::measured(call);
    #[cfg(all(workspace_graph, allocation_probe))]
    assert_eq!(allocations, 0);
    #[cfg(not(all(workspace_graph, allocation_probe)))]
    let status = {
        let mut call = call;
        call()
    };
    assert_eq!(status.status, ALLOCATION);
    assert_eq!(output, [u64::MAX; OUTPUT_WORDS]);
    println!(
        "denied {reason} {} {} {} {}",
        status.status,
        status.origin,
        heap.counters.payload_requests,
        heap.counters.live_payload_bytes
    );
}

pub(super) fn run() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [adapter, mode] = args.as_slice() else {
        panic!("expected adapter and mode")
    };
    assert!(
        matches!(adapter.as_str(), "system" | "workspace")
            && matches!(mode.as_str(), "check" | "sample" | "changed")
    );
    #[cfg(all(workspace_graph, allocation_probe))]
    assert_ne!(mode, "sample", "the allocator probe is diagnostic only");
    let mut bindings = Bindings::new();
    let requirement = requirements(&bindings.input, false).unwrap();
    let bounded = adapter == "workspace";
    let extended = mode == "changed";
    let changed = if extended {
        reversed_expectations()
    } else {
        Vec::new()
    };
    // For a scored run both contexts are prepared before timing. Backing is prepared
    // before entry; the changed-input trial also uses a NaN bit pattern. Source-required initialization stays in entry.
    let poison = if extended {
        0x7ff8_dead_beef_0001
    } else {
        0xa5a5_a5a5_a5a5_a5a5
    };
    let mut words = if bounded {
        vec![MaybeUninit::new(poison); requirement.payload_words()]
    } else {
        vec![]
    };
    let mut slots: Vec<_> = if bounded {
        (0..requirement.owner_slots())
            .map(|_| WorkspaceSlot::default())
            .collect()
    } else {
        vec![]
    };
    if extended && bounded {
        deny(requirement, &bindings, &mut words, &mut slots);
    }
    let mut ws = bounded.then(|| Workspace::new(requirement, &mut words, &mut slots).unwrap());
    println!(
        "bounds {} {} {} {}",
        requirement.payload_bytes(),
        requirement.payload_alignment(),
        requirement.owner_slots(),
        requirement.owner_bytes()
    );
    let trials: &[(&str, bool)] = if extended {
        &[("warm", false), ("changed", true), ("retry", false)]
    } else {
        &[("warm", false), ("actual", false)]
    };
    for &(label, perturb) in trials {
        bindings.restore();
        if perturb {
            // A full row-major reversal reverses each logical axis. The layouts
            // stay fixed, while each operator receives different actual words.
            for array in &mut bindings.arrays {
                array.reverse();
            }
        }
        let mut storage = OwnerStorage::default();
        let mut heap = match &mut ws {
            Some(ws) => Heap::with_workspace(ws).unwrap(),
            None => Heap::with_owner_storage(&mut storage),
        };
        invoke(
            label,
            &mut heap,
            &bindings,
            mode == "sample" && label == "actual",
            if perturb { &changed } else { EXPECTED },
        );
        if bounded {
            assert!(heap.counters.requested_payload_bytes <= requirement.payload_bytes() as u64);
            assert!(heap.counters.payload_requests <= requirement.owner_slots() as u64);
            heap.reset_workspace().unwrap();
        }
        // The caller supplied borrowed inputs. Check all actual bits after each
        // call, including the changed-input and retry invocations.
        for (array, &(_, _, _, original)) in bindings.arrays.iter().zip(MATRICES) {
            if perturb {
                assert!(array.iter().rev().eq(original));
            } else {
                assert_eq!(array, original);
            }
        }
    }
}
