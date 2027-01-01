#![allow(dead_code)]
mod compact_runtime;
use compact_runtime::{INVALID, NativeStatus};

enum Output {
    Matrix(usize, usize, usize),
}

include!("packets.rs");
include!("factors.rs");

unsafe extern "C" {
    fn mech_compact_f64_group_into_v1(
        packet: *const u64,
        result: *mut u64,
        cells: u64,
    ) -> NativeStatus;
}

const CANARY: u64 = 0xfeed_5150_5afe_cafe;

fn packet(loans: [&[u64]; 2], steps: u64) -> [u64; INPUT_WORDS] {
    let mut input = [0; INPUT_WORDS];
    let [(domain, _), (remaining, _)] = *SCALARS else { panic!("stencil inputs") };
    input[domain] = loans[0].len() as u64;
    input[remaining] = steps;
    for (&(at, rows, columns, _), cells) in MATRICES.iter().zip(loans) {
        let len = cells.len() as u64;
        input[at..at + 6].copy_from_slice(&[cells.as_ptr() as u64, len, len, rows, columns, 0]);
    }
    input
}

fn reference(loans: [&[u64]; 2], steps: u64) -> Vec<u64> {
    let [mut a, mut b] = loans.map(|v| v.iter().copied().map(f64::from_bits).collect::<Vec<_>>());
    fn advance(source: &[f64], destination: &mut [f64], coefficient: f64) {
        for (triplet, value) in source.windows(3).zip(destination.iter_mut().skip(1)) {
            *value = coefficient * ((triplet[0] + triplet[1]) + triplet[2]);
        }
    }
    for _ in 0..steps {
        advance(&a, &mut b, FACTORS[0]);
        advance(&b, &mut a, FACTORS[1]);
    }
    a.into_iter().map(f64::to_bits).collect()
}

fn success(label: &str, loans: [&[u64]; 2], steps: u64) {
    let count = loans[0].len();
    let args = packet(loans, steps);
    let expected = reference(loans, steps);
    let mut result = vec![CANARY; count + 2];
    let status = unsafe {
        mech_compact_f64_group_into_v1(args.as_ptr(), result[1..].as_mut_ptr(), count as u64)
    };
    assert_eq!((status.status, status.origin), (0, 0), "{label}");
    assert_eq!(&result[1..=count], expected.as_slice(), "{label}");
    assert_eq!((result[0], result[count + 1]), (CANARY, CANARY), "{label}");
    println!("success {label}");
}

fn refused(label: &str, mut args: [u64; INPUT_WORDS], arg_change: impl FnOnce(&mut [u64]), count: usize) {
    arg_change(&mut args);
    let mut result = vec![CANARY; count + 2];
    let status = unsafe {
        mech_compact_f64_group_into_v1(args.as_ptr(), result[1..].as_mut_ptr(), count as u64)
    };
    assert_eq!((status.status, status.origin), (INVALID as u64, 0), "{label}");
    assert!(result.iter().all(|&word| word == CANARY), "{label}");
    println!("refused {label}");
}

fn main() {
    let [(_, _, _, initial_a), (_, _, _, initial_b)] = *MATRICES else {
        panic!("two vector inputs");
    };
    let count = initial_a.len();
    let [a_slot, b_slot] = [MATRICES[0].0, MATRICES[1].0];
    let mut a = initial_a.to_vec();
    let mut b = initial_b.to_vec();
    a[0] = (-0.0f64).to_bits();
    b[count - 1] = 2.0f64.to_bits();
    let work = [&a[..], &b[..]];
    for (label, steps) in [("zero", 0), ("one", 1), ("odd", 3), ("longer", 29)] {
        success(label, work, steps);
    }
    success("aliased-inputs", [&a, &a], 3);
    let limit = 2.0f64.powi(512).to_bits();
    let bounded: Vec<u64> = (0..count).map(|i| limit | ((i as u64 % 2) << 63)).collect();
    success("exact-magnitude-bound", [&bounded, &bounded], 3);
    let just_below: Vec<u64> = bounded.iter().map(|&bits| bits - 1).collect();
    success("one-bit-below-bound", [&just_below, &bounded], 3);

    let args = packet(work, 3);
    let mut spare_input = a.clone();
    spare_input.push(CANARY);
    let mut spare_args = packet([&spare_input[..count], &b], 3);
    spare_args[a_slot + 2] += 1;
    let mut spare_result = vec![CANARY; count];
    let spare_status = unsafe {
        mech_compact_f64_group_into_v1(spare_args.as_ptr(), spare_result.as_mut_ptr(), count as u64)
    };
    assert_eq!((spare_status.status, spare_status.origin), (0, 0));
    assert_eq!(spare_result, reference(work, 3));
    assert_eq!(spare_input[count], CANARY);
    println!("success spare-source-capacity");

    refused("short-capacity", args, |_| {}, count - 1);
    refused("short-source-capacity", args, |p| p[a_slot + 2] -= 1, count);
    refused("wrapped-source-span", args, |p| p[b_slot] = (usize::MAX & !7) as u64, count);
    refused("long-capacity", args, |_| {}, count + 1);
    refused("selector", args, |p| p[SCALARS[0].0] -= 1, count);
    refused("geometry", args, |p| p[a_slot + 3] += 1, count);
    refused("null-input", args, |p| p[b_slot] = 0, count);
    refused("owned-input", args, |p| p[a_slot + 5] = 1, count);
    let mut bad_seed = b.clone();
    bad_seed[count - 1] = 0x7ff0000000000052;
    refused("signaling-nan-endpoint", packet([&a, &bad_seed], 3), |_| {}, count);
    bad_seed[count - 1] = limit + 1;
    refused("above-bound", packet([&a, &bad_seed], 3), |_| {}, count);
    for (label, word) in [
        ("negative-one-bit-above-bound", (limit + 1) | (1 << 63)),
        ("different-high-word", limit + (1 << 32)),
        ("negative-infinity", 0xfff0000000000000),
        ("quiet-nan", 0x7ff8000000000052),
    ] {
        let mut interior = a.clone();
        interior[count / 2] = word;
        refused(label, packet([&interior, &b], 3), |_| {}, count);
    }

    for dest in [std::ptr::null_mut(), (usize::MAX & !7) as *mut u64] {
        let status = unsafe { mech_compact_f64_group_into_v1(args.as_ptr(), dest, count as u64) };
        assert_eq!((status.status, status.origin), (INVALID as u64, 0));
    }
    println!("refused invalid-destination-span");

    let mut unaligned = vec![CANARY; count + 1];
    let dest = unsafe { unaligned.as_mut_ptr().cast::<u8>().add(1).cast::<u64>() };
    let status = unsafe { mech_compact_f64_group_into_v1(args.as_ptr(), dest, count as u64) };
    assert_eq!((status.status, status.origin), (INVALID as u64, 0));
    assert!(unaligned.iter().all(|&word| word == CANARY));
    println!("refused unaligned-destination");

    let mut aliases = [a, b];
    let saved = aliases.clone();
    for aliased in 0..aliases.len() {
        let destination = aliases[aliased].as_mut_ptr();
        let input = packet([&aliases[0], &aliases[1]], 3);
        let status = unsafe { mech_compact_f64_group_into_v1(input.as_ptr(), destination, count as u64) };
        assert_eq!((status.status, status.origin), (INVALID as u64, 0));
        assert_eq!(aliases, saved);
    }
    println!("refused overlapping-inputs");

    let mut shared = vec![CANARY; INPUT_WORDS + count + 1];
    shared[..INPUT_WORDS].copy_from_slice(&packet([&saved[0], &saved[1]], 3));
    let saved_packet = shared.clone();
    let pointer = shared.as_mut_ptr();
    let status = unsafe {
        mech_compact_f64_group_into_v1(pointer, pointer.add(INPUT_WORDS - 1), count as u64)
    };
    assert_eq!((status.status, status.origin), (INVALID as u64, 0));
    assert_eq!(shared, saved_packet);
    println!("refused overlapping-packet");

    let mut adjacent = vec![CANARY; count * 2];
    adjacent[..count].copy_from_slice(&saved[0]);
    let (first, destination) = adjacent.split_at_mut(count);
    let input = packet([first, &saved[1]], 3);
    let status = unsafe {
        mech_compact_f64_group_into_v1(input.as_ptr(), destination.as_mut_ptr(), count as u64)
    };
    assert_eq!((status.status, status.origin), (0, 0));
    assert_eq!(destination, reference([first, &saved[1]], 3));
    assert_eq!(first, saved[0].as_slice());
    println!("success adjacent-result");
}
