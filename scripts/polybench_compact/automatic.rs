//! Complete-call and direct-final-output comparisons for automatically placed temporaries.
use super::*;
use compact_runtime::{Owner, mech_compact_release_owner};
use std::time::Duration;

#[cfg(direct_output)]
unsafe extern "C" {
    fn mech_compact_f64_into_v1(
        input: *const u64,
        output: *mut f64,
        capacity_cells: u64,
    ) -> NativeStatus;
}

#[derive(Default)]
struct AllocationCount {
    calls: usize,
    bytes: usize,
}
impl AllocationCount {
    #[inline(always)]
    fn track<T>(&mut self, operation: impl FnOnce() -> T) -> T {
        #[cfg(all(automatic_storage, allocation_probe))]
        {
            let (result, calls, bytes) = allocation_probe::measured_with_bytes(operation);
            self.calls += calls;
            self.bytes += bytes;
            result
        }
        #[cfg(not(all(automatic_storage, allocation_probe)))]
        {
            operation()
        }
    }
}
#[cfg(not(compact_borrowed_f64_inputs))]
fn current_packet(bindings: &Bindings) -> [u64; INPUT_WORDS] {
    let mut input = [0; INPUT_WORDS];
    for &(offset, value) in SCALARS {
        input[offset] = value;
    }
    for (cells, &(offset, rows, cols, _)) in bindings.arrays.iter().zip(MATRICES) {
        let count = cells.len() as u64;
        input[offset..offset + 6].copy_from_slice(&[
            cells.as_ptr() as u64,
            count,
            count,
            rows,
            cols,
            0,
        ]);
    }
    input
}

fn inspect_status(label: &str, status: NativeStatus) {
    println!("call {label} {} {}", status.status, status.origin);
    assert_eq!(status.status, 0, "source origin {}", status.origin);
}

fn seconds(start: Option<Instant>) -> Duration {
    start.map(|start| start.elapsed()).unwrap_or_default()
}

#[cfg(compact_f64_group_into)]
const GROUP_OUTPUT_CELLS: usize = {
    let mut outputs = OUTPUTS;
    let mut cells = 0;
    while let [Output::Matrix(_, rows, columns), rest @ ..] = outputs {
        cells += *rows * *columns;
        outputs = rest;
    }
    assert!(outputs.is_empty(), "direct results require matrix outputs");
    cells
};

#[cfg(compact_f64_group_into)]
unsafe extern "C" {
    // The final destination is exclusive and unpublished until success.
    // Any refusal is handled by the ordinary compact call.
    fn mech_compact_f64_group_into_v1(
        input: *const u64,
        data: *mut u64,
        capacity: u64,
    ) -> NativeStatus;
}

#[cfg(compact_f64_group_into)]
#[inline(never)]
fn try_group_into(
    label: &str, bindings: &Bindings, expected: &[u64], start: Option<Instant>,
) -> bool {
    // The frame and the destination lifetime both belong to this call.
    let input = current_packet(bindings);
    let mut result = std::mem::MaybeUninit::<[u64; GROUP_OUTPUT_CELLS]>::uninit();
    let mut allocations = AllocationCount::default();
    let status = allocations.track(|| unsafe {
        mech_compact_f64_group_into_v1(
            black_box(input.as_ptr().cast()),
            black_box(result.as_mut_ptr().cast()),
            GROUP_OUTPUT_CELLS as u64,
        )
    });
    if status.status != 0 {
        return false;
    }
    let compute = seconds(start);
    inspect_status(label, status);
    // The entry returns the statically laid out payload. Build views for the
    // common inspector after the clock, where no result preparation occurs.
    let mut output = [0; OUTPUT_WORDS];
    let mut data = result.as_ptr().cast::<u64>();
    for leaf in OUTPUTS {
        let Output::Matrix(at, rows, columns) = *leaf else { unreachable!() };
        let cells = rows * columns;
        output[at..at + 6].copy_from_slice(&[
            data as u64, cells as u64, cells as u64, rows as u64, columns as u64, 0,
        ]);
        data = data.wrapping_add(cells);
    }
    inspect(&output, expected);
    #[cfg(all(automatic_storage, allocation_probe))]
    {
        println!("logical 0 0 0 0 0");
        println!("allocator {} {}", allocations.calls, allocations.bytes);
    }
    if start.is_some() {
        println!("sample {:.17e}", compute.as_secs_f64());
    }
    true
}

fn whole(label: &str, bindings: &Bindings, expected: &[u64], timed: bool) {
    // Caller input values are already available in their original layout.
    // Charge ABI binding, result slots, storage-context setup and all numerical work.
    let mut allocations = AllocationCount::default();
    let start = timed.then(Instant::now);
    #[cfg(compact_f64_group_into)]
    if try_group_into(label, bindings, expected, start) {
        return;
    }
    let (input, mut output, mut storage) = allocations.track(|| {
        (
            current_packet(bindings),
            [u64::MAX; OUTPUT_WORDS],
            OwnerStorage::default(),
        )
    });
    let mut heap = allocations.track(|| Heap::with_owner_storage(&mut storage));
    // SAFETY: inputs borrow the caller's live F64 arrays, outputs use a separate complete packet.
    let status = allocations.track(|| unsafe {
        active_entry(
            (&mut heap as *mut Heap<'_>).cast(),
            black_box(input.as_ptr()),
            black_box(output.as_mut_ptr()),
        )
    });
    let compute = seconds(start);
    inspect_status(label, status);
    inspect(&output, expected);
    #[cfg(all(automatic_storage, allocation_probe))]
    println!(
        "logical {} {} {} {} {}",
        heap.counters.payload_requests,
        heap.counters.requested_payload_bytes,
        heap.counters.initialized_bytes_copied,
        heap.counters.zeroed_bytes,
        heap.counters.peak_payload_bytes
    );
    let cleanup_start = timed.then(Instant::now);
    allocations.track(|| {
        for leaf in OUTPUTS {
            if let Output::Matrix(offset, _, _) = *leaf && RELEASE_RESULTS_INDIVIDUALLY {
                let owner = output[offset + 5] as *mut Owner;
                if !owner.is_null() {
                    // SAFETY: the output was consumed above and the caller releases its returned reference.
                    assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owner) }, 0);
                }
            }
        }
        if RELEASE_RESULTS_INDIVIDUALLY { heap.discard_private(); }
        drop(heap);
    });
    drop(storage);
    let cleanup = seconds(cleanup_start);
    #[cfg(all(automatic_storage, allocation_probe))]
    println!("allocator {} {}", allocations.calls, allocations.bytes);
    if timed {
        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());
    }
}

#[cfg(direct_output)]
fn raw(label: &str, bindings: &Bindings, expected: &[u64], timed: bool, storage: &mut [u64]) {
    let [Output::Matrix(offset, rows, columns)] = OUTPUTS else {
        unreachable!()
    };
    let n = rows * columns;
    let mut allocations = AllocationCount::default();
    let first = storage[0];
    let last = storage[n + 1];
    let p = storage[1..=n].as_mut_ptr();
    let start = timed.then(Instant::now);
    // SAFETY: a separate caller-owned visible result spans exactly n initialized F64 words.
    // The Object proves and places its private intermediates inside the call.
    let status = allocations.track(|| unsafe {
        mech_compact_f64_into_v1(
            black_box(bindings.input.as_ptr()),
            black_box(p.cast()),
            n as u64,
        )
    });
    let elapsed = seconds(start);
    assert_eq!((first, last), (storage[0], storage[n + 1]));
    inspect_status(label, status);
    let mut visible = [0; OUTPUT_WORDS];
    visible[*offset..*offset + 6].copy_from_slice(&[
        p as u64,
        n as u64,
        n as u64,
        *rows as u64,
        *columns as u64,
        0,
    ]);
    inspect(&visible, expected);
    #[cfg(all(automatic_storage, allocation_probe))]
    println!("allocator {} {}", allocations.calls, allocations.bytes);
    if timed {
        println!("sample {:.17e}", elapsed.as_secs_f64());
    }
}

#[cfg(direct_output)]
fn refusals(bindings: &Bindings) {
    let n = EXPECTED.len();
    let poison = 0x7ff8_0012_0034_0056;
    let mut out = vec![poison; n + 2];
    // SAFETY: every pointer references a live, sized allocation. The short/overlapping
    // destinations exercise preflight refusal before any store, with all bytes inspected afterward.
    let short = unsafe {
        mech_compact_f64_into_v1(
            bindings.input.as_ptr(),
            out[1..].as_mut_ptr().cast(),
            (n - 1) as u64,
        )
    };
    assert_eq!(short.status, compact_runtime::INVALID);
    assert!(out.iter().all(|&v| v == poison));
    println!("refusal short {} {}", short.status, short.origin);
    // Pad the selected input allocation so even a faulty writer cannot overrun the diagnostic host.
    let offset = MATRICES[0].0;
    let mut backing = bindings.arrays[0].clone();
    backing.resize(backing.len().max(n + 1), poison);
    let before = backing.clone();
    let mut alias_input = bindings.input;
    alias_input[offset] = backing.as_ptr() as u64;
    let overlap = unsafe {
        mech_compact_f64_into_v1(alias_input.as_ptr(), backing.as_mut_ptr().cast(), n as u64)
    };
    assert_eq!(overlap.status, compact_runtime::INVALID);
    assert_eq!(backing, before);
    println!("refusal alias {} {}", overlap.status, overlap.origin);
}

#[cfg(not(any(gram_controls, deriche_controls)))]
pub(super) fn run() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let actor = args.first().unwrap().as_str();
    assert!(matches!(actor, "whole" | "raw"));
    let mode = args.get(1).map(String::as_str).unwrap_or("sample");
    assert!(matches!(mode, "check" | "sample" | "changed" | "denial"));
    #[cfg(all(automatic_storage, allocation_probe))]
    assert_ne!(mode, "sample");
    let mut inputs = Bindings::new();
    if mode == "denial" {
        #[cfg(direct_output)]
        {
            refusals(&inputs);
            return;
        }
        #[cfg(not(direct_output))]
        panic!("no direct final-output ABI in baseline");
    }
    // Only the externally visible result destination is prepared for a direct call.
    #[cfg(direct_output)]
    let mut visible: Vec<u64> = if actor == "raw" {
        vec![0x7ff8_dead_beef_cafe; EXPECTED.len() + 2]
    } else {
        Vec::new()
    };
    let mut reversed = EXPECTED.to_vec();
    reversed.reverse();
    for &label in if mode == "changed" {
        &["warm", "changed", "retry"][..]
    } else {
        &["warm", "actual"][..]
    } {
        inputs.restore();
        if label == "changed" {
            for cells in &mut inputs.arrays {
                cells.reverse();
            }
        }
        let expected = if label == "changed" {
            &reversed
        } else {
            EXPECTED
        };
        let timed = label == "actual" && mode == "sample";
        if timed {
            flush_cache();
        }
        if actor == "whole" {
            whole(label, &inputs, expected, timed);
        } else {
            #[cfg(direct_output)]
            raw(label, &inputs, expected, timed, &mut visible);
            #[cfg(not(direct_output))]
            panic!("no direct final-output ABI in baseline");
        }
        for (cells, &(_, _, _, old)) in inputs.arrays.iter().zip(MATRICES) {
            if label == "changed" {
                assert!(cells.iter().rev().eq(old));
            } else {
                assert_eq!(cells, old);
            }
        }
    }
}

#[cfg(durbin_controls)]
#[path = "durbin.rs"]
pub(super) mod durbin;

#[cfg(gram_controls)]
#[path = "gramschmidt.rs"]
mod gram;

#[cfg(gram_controls)]
pub(super) fn run() { gram::run(); }

#[cfg(deriche_controls)]
#[path = "durbin.rs"]
mod ordinary_prepared;
#[cfg(deriche_controls)]
#[path = "deriche.rs"]
mod deriche;
#[cfg(all(deriche_controls, not(deriche_edges)))]
pub(super) fn run() { deriche::run(); }

#[cfg(all(deriche_controls, deriche_edges))]
#[path = "deriche_edges.rs"]
mod deriche_edges;
#[cfg(all(deriche_controls, deriche_edges))]
pub(super) fn run() { deriche_edges::run(); }

// A caller that consumes a terminal inline pair can reclaim both owners at heap drop.
const RELEASE_RESULTS_INDIVIDUALLY: bool = !cfg!(any(feature = "compact-native-terminal-pair", feature = "compact-native-terminal-group"));

#[cfg(compact_borrowed_f64_inputs)]
use super::borrowed_packet as current_packet;
