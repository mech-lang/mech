//! Standalone PolyBench adapter. Link the complete Object and its concrete runtime.
#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, OwnerStorage, View};
use std::{ffi::c_void, hint::black_box, slice, time::Instant};

#[derive(Clone, Copy)]
enum Element { F64, U64, U8, I8, I32, I64 }
enum Output {
    Matrix(usize, usize, usize, Element),
    F64(usize),
    I64(usize),
    U64(usize),
}

include!("packets.rs");

unsafe extern "C" {
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64) -> NativeStatus;
}

struct Bindings {
    input: [u64; INPUT_WORDS],
    arrays: Vec<Vec<u64>>,
}

impl Bindings {
    fn new() -> Self {
        let arrays = MATRICES.iter().map(|(_, _, _, words)| words.to_vec()).collect();
        let mut bindings = Self { input: [0; INPUT_WORDS], arrays };
        bindings.restore();
        bindings
    }

    fn restore(&mut self) {
        for &(offset, value) in SCALARS {
            self.input[offset] = value;
        }
        for (array, &(offset, rows, columns, original)) in self.arrays.iter_mut().zip(MATRICES) {
            array.copy_from_slice(original);
            let count = rows * columns;
            self.input[offset..offset + 6].copy_from_slice(&[
                array.as_ptr() as u64, count, count, rows, columns, 0,
            ]);
        }
    }
}

fn flush_cache() {
    let cache = black_box(vec![0f64; 32770 * 1024 / 8]);
    let mut sum = 0.0;
    for value in black_box(&cache) {
        sum += *value;
    }
    black_box(sum);
}

fn check_value(expected_values: &[u64], at: &mut usize, actual: f64, max_error: &mut f64) {
    let expected = f64::from_bits(expected_values[*at]);
    let error = (actual - expected).abs();
    let tolerance = 1e-9_f64.max(1e-10 * actual.abs().max(expected.abs()));
    assert!(actual.is_finite() && expected.is_finite() && error <= tolerance,
            "live-out cell {}: got {actual:?}, expected {expected:?}", *at);
    *max_error = max_error.max(error);
    *at += 1;
}

fn inspect(packet: &[u64; OUTPUT_WORDS], expected_values: &[u64]) {
    let mut at = 0;
    let mut max_error = 0.0;
    for leaf in OUTPUTS {
        match *leaf {
            Output::Matrix(offset, expected_rows, expected_columns, element) => {
                let [data, length, capacity, rows, columns, _owner] =
                    View::try_from(&packet[offset..offset + 6]).unwrap();
                assert_eq!((rows, columns), (expected_rows as u64, expected_columns as u64));
                assert_eq!(rows.checked_mul(columns), Some(length));
                assert!(length <= capacity && length <= (isize::MAX / 8) as u64);
                println!("shape {rows} {columns}");
                if length != 0 {
                    assert!(data != 0 && data % 8 == 0);
                    // SAFETY: a successful typed entry returned this sized F64 view.
                    // Inputs, output slots and the complete owner heap are still alive.
                    for index in 0..length as usize {
                        let value = unsafe {
                            match element {
                                Element::F64 => (data as *const f64).add(index).read_unaligned(),
                                Element::U64 => (data as *const u64).add(index).read_unaligned() as f64,
                                Element::U8 => (data as *const u8).add(index).read() as f64,
                                Element::I8 => (data as *const i8).add(index).read() as f64,
                                Element::I32 => (data as *const i32).add(index).read_unaligned() as f64,
                                Element::I64 => (data as *const i64).add(index).read_unaligned() as f64,
                            }
                        };
                        if !matches!(element, Element::F64) {
                            assert_eq!(value, f64::from_bits(expected_values[at]), "integer live-out {at}");
                        }
                        check_value(expected_values, &mut at, value, &mut max_error);
                        println!("word {:016x}", value.to_bits());
                    }
                }
            }
            Output::F64(index) | Output::I64(index) | Output::U64(index) => {
                let word = packet[index];
                let value = match leaf {
                    Output::F64(_) => f64::from_bits(word),
                    Output::I64(_) => (word as i64) as f64,
                    _ => word as f64,
                };
                check_value(expected_values, &mut at, value, &mut max_error);
                println!("word {word:016x}");
            }
        }
    }
    assert_eq!(at, expected_values.len());
    println!("verified {at} {max_error:.17e}");
}

fn invoke(label: &str, heap: &mut Heap<'_>, bindings: &Bindings, timed: bool, expected: &[u64]) {
    let mut output = [u64::MAX; OUTPUT_WORDS];
    let packet = prepared_packet(bindings);
    let input = black_box(packet.as_ptr());
    let destination = black_box(output.as_mut_ptr());
    if timed {
        flush_cache();
    }
    let start = timed.then(Instant::now);
    // SAFETY: the Object and packet types were bound together at link time.
    #[cfg(not(all(workspace_graph, allocation_probe)))]
    let status = unsafe { active_entry((heap as *mut Heap).cast(), input, destination) };
    #[cfg(all(workspace_graph, allocation_probe))]
    let (status, allocations, allocated_bytes) = allocation_probe::measured_with_bytes(|| {
        unsafe { active_entry((heap as *mut Heap).cast(), input, destination) }
    });
    let elapsed = start.map(|start| start.elapsed());
    println!("call {label} {} {}", status.status, status.origin);
    assert_eq!(status.status, 0, "failed at source origin {}", status.origin);
    inspect(&output, expected);
    #[cfg(all(workspace_graph, allocation_probe))]
    println!("allocator {allocations} {allocated_bytes}");
    println!("storage {} {} {} {} {}", heap.counters.payload_requests,
             heap.counters.requested_payload_bytes, heap.counters.initialized_bytes_copied,
             heap.counters.zeroed_bytes, heap.counters.peak_payload_bytes);
    #[cfg(workspace_graph)]
    workspace::release_outputs(heap, &output);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    if let Some(duration) = elapsed {
        println!("sample {:.17e}", duration.as_secs_f64());
    }
}

#[cfg(workspace_graph)]
mod workspace;
#[cfg(all(any(workspace_graph, automatic_storage), allocation_probe))]
mod allocation_probe;
#[cfg(all(any(workspace_graph, automatic_storage), allocation_probe))]
#[global_allocator]
static PROBE: allocation_probe::ProbeAllocator = allocation_probe::ProbeAllocator;

#[cfg(workspace_graph)]
fn main() { workspace::run(); }

#[cfg(automatic_storage)]
mod automatic;
#[cfg(all(automatic_storage, not(durbin_controls)))]
fn main() { automatic::run(); }


// Count per-call binding, output/context setup, execution, and reclamation.
// The caller's typed input arrays are already available.
fn whole(label: &str, bindings: &Bindings, timed: bool) {
    if timed {
        flush_cache();
    }
    let start = timed.then(Instant::now);
    #[cfg(compact_borrowed_f64_inputs)]
    let packet = borrowed_packet(bindings);
    #[cfg(not(compact_borrowed_f64_inputs))]
    let packet = {
        let mut input = [0; INPUT_WORDS];
        for &(offset, value) in SCALARS {
            input[offset] = value;
        }
        for (cells, &(offset, rows, columns, _)) in bindings.arrays.iter().zip(MATRICES) {
            let count = rows * columns;
            input[offset..offset + 6].copy_from_slice(&[
                cells.as_ptr() as u64, count, count, rows, columns, 0,
            ]);
        }
        input
    };
    let mut output = [u64::MAX; OUTPUT_WORDS];
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    let entered = Instant::now();
    let status = unsafe {
        active_entry(
            (&mut heap as *mut Heap<'_>).cast(),
            black_box(packet.as_ptr()),
            black_box(output.as_mut_ptr()),
        )
    };
    let returned = Instant::now();
    println!("call {label} {} {}", status.status, status.origin);
    assert_eq!(status.status, 0, "failed at source origin {}", status.origin);
    inspect(&output, EXPECTED);
    println!("storage {} {} {} {} {}", heap.counters.payload_requests,
             heap.counters.requested_payload_bytes, heap.counters.initialized_bytes_copied,
             heap.counters.zeroed_bytes, heap.counters.peak_payload_bytes);
    let cleanup_start = timed.then(Instant::now);
    drop(heap);
    drop(storage);
    if let Some(clock) = cleanup_start {
        let cleaned = clock.elapsed();
        let a = entered.duration_since(start.unwrap()).as_nanos();
        let b = returned.duration_since(entered).as_nanos();
        println!("parts {} {} {}",a,b,cleaned.as_nanos());
    }
}

fn main() {
    let timed = std::env::args().nth(1).as_deref() == Some("sample");
    let mut bindings = Bindings::new();
    whole("warm", &bindings, false);
    for _ in 0..96 {
        bindings.restore();
        whole("actual", &bindings, timed);
    }
}

#[cfg(all(automatic_storage, durbin_controls))]
fn main() { automatic::durbin::run(); }

#[cfg(not(any(compact_borrowed_f64_inputs, compact_borrowed_f64_packet)))]
use mech_compact_closed_v2 as active_entry;

#[cfg(compact_borrowed_f64_packet)]
use mech_compact_borrowed_f64_packet_v1 as active_entry;

#[cfg(compact_borrowed_f64_packet)]
unsafe extern "C" {
    // Bindings and the complete-call packet use initialized shared slices.
    // Their backing arrays remain live and disjoint from the exclusive heap
    // and output packet throughout the call.
    fn mech_compact_borrowed_f64_packet_v1(
        heap: *mut c_void,
        input: *const u64,
        output: *mut u64,
    ) -> NativeStatus;
}

#[cfg(not(compact_borrowed_f64_inputs))]
#[inline(always)]
fn prepared_packet(bindings: &Bindings) -> &[u64; INPUT_WORDS] {
    &bindings.input
}

#[cfg(compact_borrowed_f64_inputs)]
use compact_runtime::BorrowedF64Input;
#[cfg(compact_borrowed_f64_inputs)]
use borrowed_packet as prepared_packet;
#[cfg(compact_borrowed_f64_inputs)]
use mech_compact_borrowed_f64_inputs_v1 as active_entry;

#[cfg(compact_borrowed_f64_inputs)]
unsafe extern "C" {
    fn mech_compact_borrowed_f64_inputs_v1(
        heap: *mut c_void,
        input: *const BorrowedF64Input<'_>,
        output: *mut u64,
    ) -> NativeStatus;
}

#[cfg(compact_borrowed_f64_inputs)]
fn borrowed_packet(bindings: &Bindings) -> [BorrowedF64Input<'_>; MATRICES.len()] {
    std::array::from_fn(|index| {
        let (_, rows, columns, _) = MATRICES[index];
        BorrowedF64Input::from_bits(&bindings.arrays[index], rows, columns)
    })
}
