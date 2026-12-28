#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{BorrowedF64Input, Heap, INVALID, NativeStatus, OwnerStorage};
use std::{ffi::c_void, slice};

include!("layout.rs");

unsafe extern "C" {
    fn mech_compact_borrowed_f64_inputs_v1(
        heap: *mut c_void,
        inputs: *const BorrowedF64Input<'_>,
        output: *mut u64,
    ) -> NativeStatus;
    fn mech_compact_f64_group_into_v1(
        inputs: *const BorrowedF64Input<'_>,
        output: *mut u64,
        cells: u64,
    ) -> NativeStatus;
}
const CANARY: u64 = 0x7ff8_cac4_a314_725a;

fn payload(mode: usize, index: usize, port: usize) -> u64 {
    match mode {
        0 => (((index % 19) as f64 - 9.25) * (port + 1) as f64).to_bits(),
        1 => [1e16_f64, 1.0, -1e16, -0.0, f64::from_bits(1), 0.0][(index + port) % 6].to_bits(),
        2 if port == 0 || port > 2 => (-0.0_f64).to_bits(),
        2 => 1.0_f64.to_bits(),
        3 => [0x7ff8_0000_0000_01ab + port as u64, u64::MAX - port as u64,
            f64::INFINITY.to_bits(), f64::NEG_INFINITY.to_bits(), (-0.0_f64).to_bits(), 0][(index + port) % 6],
        _ => unreachable!(),
    }
}

fn expected(input: &[BorrowedF64Input<'_>; 5]) -> Vec<u64> {
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    let mut result = [CANARY; 12];
    let status = unsafe {
        mech_compact_borrowed_f64_inputs_v1(
            (&mut heap as *mut Heap<'_>).cast(), input.as_ptr(), result.as_mut_ptr(),
        )
    };
    assert_eq!((status.status, status.origin), (0, 0));
    let mut all = Vec::with_capacity(CELLS);
    for view in result.chunks_exact(6) {
        let words = unsafe { slice::from_raw_parts(view[0] as *const u64, view[1] as usize) };
        all.extend_from_slice(words);
    }
    assert_eq!(all.len(), CELLS);
    all
}

fn main() {
    let mut calls = 0;
    for mode in 0..4 {
        let banks = PORTS.map(|(r, c, role)| {
            // Padding keeps a complete sized span in bounds for refusal probes.
            // The initialized input loan still describes precisely r*c values.
            (0..(r * c).max(CELLS + 2))
                .map(|i| payload(mode, i, role))
                .collect::<Vec<_>>()
        });
        let before = banks.clone();
        let input = std::array::from_fn(|i| {
            let (r, c, _) = PORTS[i];
            BorrowedF64Input::from_bits(&banks[i][..r * c], r as u64, c as u64)
        });
        let want = expected(&input);
        let mut result = [CANARY; CELLS + 2];
        let destination = result[1..].as_mut_ptr();
        let status = unsafe { mech_compact_f64_group_into_v1(input.as_ptr(), destination, CELLS as u64) };
        calls += 1;
        assert_eq!((status.status, status.origin), (0, 0));
        assert_eq!(result[0], CANARY);
        assert_eq!(result[CELLS + 1], CANARY);
        for (index, (&a, &b)) in result[1..CELLS + 1].iter().zip(&want).enumerate() {
            assert_eq!(a, b, "mode {mode}, cell {index}");
        }
        let original = result;
        let inputs_before = unsafe { slice::from_raw_parts(input.as_ptr().cast::<u64>(), 20) }.to_vec();
        let mut refusals = vec![
            (destination, (CELLS - 1) as u64),
            (destination, (CELLS + 1) as u64),
            (std::ptr::null_mut(), CELLS as u64),
            (destination.cast::<u8>().wrapping_add(1).cast(), CELLS as u64),
            ((usize::MAX & !7) as *mut u64, CELLS as u64),
            (input.as_ptr().cast::<u64>().cast_mut(), CELLS as u64),
        ];
        refusals.extend(banks.iter().map(|bank| (bank.as_ptr().cast_mut(), CELLS as u64)));
        for (data, capacity) in refusals {
            let status = unsafe { mech_compact_f64_group_into_v1(input.as_ptr(), data, capacity) };
            calls += 1;
            assert_eq!((status.status, status.origin), (INVALID, 0));
        }
        assert_eq!(banks, before);
        assert_eq!(unsafe { slice::from_raw_parts(input.as_ptr().cast::<u64>(), 20) }, &inputs_before);
        assert_eq!(result, original);
        for misreported in 0..5 {
            for short in [false, true] {
                let wrong = std::array::from_fn::<_, 5, _>(|i| {
                    let (r, c, _) = PORTS[i];
                    let shape = if i == misreported && !short { (r + 1, c) } else { (r, c) };
                    let size = r*c - usize::from(i == misreported && short);
                    BorrowedF64Input::from_bits(&banks[i][..size], shape.0 as u64, shape.1 as u64)
                });
                let status = unsafe { mech_compact_f64_group_into_v1(wrong.as_ptr(), destination, CELLS as u64) };
                calls += 1;
                assert_eq!((status.status, status.origin), (INVALID, 0));
                assert_eq!(result, original);
            }
        }
        // The exact inputs can be used again after each refusal without changing the result.
        let status = unsafe { mech_compact_f64_group_into_v1(input.as_ptr(), destination, CELLS as u64) };
        calls += 1;
        assert_eq!((status.status, status.origin), (0, 0));
        assert_eq!(result, original);
    }
    println!("{calls} successful, refused, and retried calls checked");
}
