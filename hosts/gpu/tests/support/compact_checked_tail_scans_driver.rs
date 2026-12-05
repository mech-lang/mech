//! Independently linked capacity-aware checked scan caller.
use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactByteLoan, CompactInput, CompactInvocationError, CompactInvocationLimits, CompactOutput,
    LinkedCompactProgram, NativeWorkMeter,
};
mod compact_backing_probe;
use compact_backing_probe::{infrastructure, measured};
include!("compact_module_binding.rs");

fn ordered<T: Copy>(a: T, b: T) -> [T; 2] {
    if FIRST == 0 { [a, b] } else { [b, a] }
}
fn loans<'a>(a: &'a [u8], b: &'a [u8]) -> [CompactByteLoan<'a>; 2] {
    ordered(initialized_byte_loan!(a), initialized_byte_loan!(b))
}
fn expected(a: u64, b: u64) -> u64 {
    let seeds = if GENERAL { [2, 2] } else { [3, 2] };
    let [loops, builders, export, pass, metadata, rest @ ..] = CONTRACT else {
        unreachable!()
    };
    assert_eq!((*loops, *builders, *export, *metadata), (5, 3, 2, 17920));
    let rows = &rest[..40];
    assert_eq!(rows[4] + 1, seeds[0]);
    assert_eq!(rows[12] + 1, seeds[1]);
    let [p, q] = ordered(1, 2);
    assert_eq!((rows[5], rows[13]), (p, q));
    let range = seeds[0] * a + seeds[1] * b;
    let visits = seeds.iter().sum::<u64>() + 2 * range;
    let mut copies = [0; 3];
    for row in rest[40..].chunks_exact(4) {
        assert_eq!(row[0], row[1]);
        assert_eq!(row[2], 5);
        copies[row[0] as usize - 2] = row[3];
    }
    let bytes = copies[0] * a + copies[1] * b + copies[2] * range;
    64 + 27 * 512 + 32 + metadata + (visits + 1) * pass + (visits + 1) * 2 * bytes
}
fn row(output: &Option<CompactOutput>) -> (&[u8], usize) {
    let Some(CompactOutput::Bytes(row)) = output else {
        panic!("expected owned bytes")
    };
    (row.as_slice(), row.capacity())
}
fn main() {
    let program: LinkedCompactProgram = bind!(mech_compact_multiple_tails_v2);
    let entry = program.byte_loans().unwrap();
    let account = ManagedMemoryBudget::new(1 << 20);
    let mixed_a = [1, 0, 2];
    let mixed_b = [0, 3];
    let dense_a = [1, 4, 2];
    let dense_b = [5, 3];
    let req = |a, b| {
        program
            .requirements(&ordered(CompactInput::bytes(a), CompactInput::bytes(b)))
            .unwrap()
            .work
    };
    let work = expected(3, 2);
    assert_eq!(req(&mixed_a[..], &mixed_b[..]), work);
    assert_eq!(req(&dense_a[..], &dense_b[..]), work);
    assert_eq!(req(&[][..], &[5][..]), expected(0, 1));
    let mut meter = NativeWorkMeter::new(work * 6).unwrap();
    let mut output = None;
    let invoke = |pair, meter: &mut _, budget: &_, output: &mut _| {
        entry.invoke_into(
            pair,
            meter,
            budget,
            CompactInvocationLimits::default(),
            output,
        )
    };
    for (pair, len) in [
        (loans(&mixed_a, &mixed_b), if GENERAL { 6 } else { 8 }),
        (loans(&dense_a, &dense_b), if GENERAL { 10 } else { 13 }),
        (loans(&[], &[5]), 2),
    ] {
        invoke(pair, &mut meter, &account, &mut output).unwrap();
        let (bytes, cap) = row(&output);
        assert_eq!(bytes, vec![if GENERAL { 9 } else { 7 }; len]);
        assert_eq!(account.used_bytes(), cap as u64);
    }
    let (bytes, cap) = row(&output);
    let prior = bytes.as_ptr();
    let spent = meter.used();
    let (failure, backing) = measured(|| {
        invoke(
            loans(&[0, 0, 0], &[0, 0]),
            &mut meter,
            &account,
            &mut output,
        )
    });
    assert_eq!(
        failure,
        Err(CompactInvocationError::Native {
            status: 0x19403,
            origin: RANGE
        })
    );
    assert_eq!(meter.used() - spent, work);
    assert_eq!(row(&output).0.as_ptr(), prior);
    assert_eq!(row(&output).0, &[if GENERAL { 9 } else { 7 }; 2]);
    assert_eq!(account.used_bytes(), cap as u64);
    assert_eq!(backing.allocated, backing.freed);
    invoke(loans(&[], &[5]), &mut meter, &account, &mut output).unwrap();
    drop(output.take());
    assert_eq!(account.used_bytes(), 0);
    println!("scan work={work} invalid_origin={RANGE} retained_charge={cap}");
    if GENERAL {
        return;
    }

    // The final range grows beyond the capacity needed by either child.
    // Find a budget between those costs and verify the denied native site.
    let big = [1; 64];
    let large_work = req(&big[..], &big[..]);
    let overhead = infrastructure(&account);
    for spare in [64, 96, 128, 160, 192, 256] {
        let account = ManagedMemoryBudget::new(overhead + spare);
        let mut meter = NativeWorkMeter::new(large_work * 4).unwrap();
        invoke(loans(&[], &[5]), &mut meter, &account, &mut output).unwrap();
        let (original, cap) = row(&output);
        let original = original.as_ptr();
        let spent = meter.used();
        let (failure, backing) =
            measured(|| invoke(loans(&big, &big), &mut meter, &account, &mut output));
        if failure
            == Err(CompactInvocationError::Native {
                status: 0x19402,
                origin: PUSH,
            })
        {
            assert_eq!(row(&output).0.as_ptr(), original);
            assert_eq!(account.used_bytes(), cap as u64);
            assert_eq!(meter.used() - spent, large_work);
            assert_eq!(backing.allocated, backing.freed);
            invoke(loans(&[], &[5]), &mut meter, &account, &mut output).unwrap();
            drop(output.take());
            assert_eq!(account.used_bytes(), 0);
            println!(
                "scan backing-denied after child activations origin={PUSH} debit={large_work} budget_spare={spare}"
            );
            return;
        }
        drop(output.take());
        assert_eq!(account.used_bytes(), 0);
    }
    panic!("expected a terminal range backing denial");
}
