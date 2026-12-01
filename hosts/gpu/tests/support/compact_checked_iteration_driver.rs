use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactInput, CompactInvocationError as Error, CompactInvocationLimits as Limits,
    CompactOutput, LinkedCompactProgram as Program, NativeCompactModule, NativeScalarValue,
    NativeWorkMeter as Meter,
    compact_runtime::{ALLOCATION, Heap, OwnerStorage},
};
mod compact_backing_probe;
use compact_backing_probe::measured;
use std::path::Path;
include!("header.rs");
const BUDGET: u64 = 8 * 1024 * 1024;
macro_rules! bind {
    ($name:ident) => {{
        unsafe extern "C" {
            static $name: NativeCompactModule;
        }
        // SAFETY: the test links this genuine unchanged module and its local code and data
        // for the process lifetime, against the runtime which verified the contract.
        unsafe { Program::from_compiled_module(&$name) }.unwrap()
    }};
}
fn data(n: usize) -> Vec<u8> {
    (0..n).map(|i| ((i + 3) & 255) as u8).collect()
}
fn bytes(out: &Option<CompactOutput>) -> &mech_gpu::native_artifact::CompactOwnedBytes {
    match out {
        Some(CompactOutput::Bytes(v)) => v,
        _ => panic!("expected owned bytes"),
    }
}
fn work(p: &Program, data: &[u8]) -> u64 {
    p.requirements(&[CompactInput::bytes(data)]).unwrap().work
}
fn sum(iter: impl Iterator<Item = u64>) -> u64 {
    iter.fold(0u64, |a, b| a.checked_add(b).unwrap())
}
fn write(name: &str, n: usize, value: &[u8]) {
    std::fs::write(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("{name}-{n}.out")),
        value,
    )
    .unwrap();
}
fn run(name: &str, p: &Program, sizes: &[usize]) {
    let m = ManagedMemoryBudget::new(BUDGET);
    let data = data(*sizes.iter().max().unwrap());
    let allowance = sum(sizes.iter().map(|&n| work(p, &data[..n])));
    let mut meter = Meter::new(allowance).unwrap();
    for (index, &n) in sizes.iter().enumerate() {
        let args = [CompactInput::bytes(&data[..n])];
        let mut out = Some(CompactOutput::Scalar(NativeScalarValue::U64(91)));
        let (req, probe) = measured(|| p.requirements(&args).unwrap());
        assert_eq!(probe.attempts, 0);
        assert_eq!(m.used_bytes(), 0);
        let used = meter.used();
        let remaining = allowance - used;
        if index + 1 == sizes.len() {
            assert_eq!(remaining, req.work);
        }
        let exact = Limits {
            max_native_stack_bytes: req.native_stack_bytes,
        };
        let mut short = Meter::new(req.work - 1).unwrap();
        let (error, probe) = measured(|| p.invoke_into(&args, &mut short, &m, exact, &mut out));
        assert!(matches!(error, Err(Error::Account(_))));
        assert_eq!(probe.attempts, 0);
        assert_eq!(short.used(), 0);
        let short_stack = Limits {
            max_native_stack_bytes: req.native_stack_bytes - 1,
        };
        let (error, probe) =
            measured(|| p.invoke_into(&args, &mut meter, &m, short_stack, &mut out));
        assert!(matches!(error, Err(Error::StackLimit { .. })));
        assert_eq!(probe.attempts, 0);
        assert!(matches!(
            out,
            Some(CompactOutput::Scalar(NativeScalarValue::U64(91)))
        ));
        assert_eq!(meter.used(), used);
        assert_eq!(m.used_bytes(), 0);
        let (ok, alloc) = measured(|| p.invoke_into(&args, &mut meter, &m, exact, &mut out));
        assert_eq!(ok.unwrap().work_charged, req.work);
        assert_eq!(meter.used() - used, req.work);
        let value = bytes(&out);
        let cap = value.capacity() as u64;
        if name == "plain" && n == 0 {
            assert_eq!(cap, 0);
            assert!(value.as_slice().is_empty());
        }
        assert_eq!(m.used_bytes(), cap);
        assert_eq!(alloc.allocated - alloc.freed, cap as usize);
        assert!(
            data.iter()
                .enumerate()
                .all(|(i, &b)| b == ((i + 3) & 255) as u8)
        );
        write(name, n, value.as_slice());
        let (_, release) = measured(|| drop(out.take()));
        assert_eq!(release.freed, cap as usize);
        assert_eq!(m.used_bytes(), 0);
        println!(
            "iteration-call program={name} n={n} work={} delta={} remaining_before={remaining} stack={} check_attempts=0 short_attempts=0 attempts={} allocated={} freed={} capacity={} drop_freed={} final_account=0",
            req.work,
            meter.used() - used,
            req.native_stack_bytes,
            alloc.attempts,
            alloc.allocated,
            alloc.freed,
            cap,
            release.freed
        );
    }
    assert_eq!(
        meter.used(),
        sum(sizes.iter().map(|&n| work(p, &data[..n])))
    );
}
fn late_denial(p: &Program) {
    let m = ManagedMemoryBudget::new(BUDGET);
    let infrastructure = {
        let mut storage = OwnerStorage::default();
        let heap = Heap::try_with_owner_storage_and_budget(&mut storage, &m).unwrap();
        let used = m.used_bytes();
        drop(heap);
        used
    };
    let input = data(65_536);
    let schedule = [65_535, 65_535, 65_536, 65_536];
    let allowance = sum(schedule.iter().map(|&n| work(p, &input[..n])));
    let mut meter = Meter::new(allowance).unwrap();
    let mut out = None;
    let exact = Limits {
        max_native_stack_bytes: p.contract().native_stack_bytes(),
    };
    let mut pressure = None;
    for (i, n) in schedule.into_iter().enumerate() {
        let args = [CompactInput::bytes(&input[..n])];
        let before = meter.used();
        let used = m.used_bytes();
        let (result, alloc) = measured(|| p.invoke_into(&args, &mut meter, &m, exact, &mut out));
        let after = m.used_bytes();
        let delta = meter.used() - before;
        assert_eq!(delta, work(p, &input[..n]));
        if i == 2 {
            assert_eq!(
                result,
                Err(Error::Native {
                    status: ALLOCATION,
                    origin: HEADER_ORIGIN
                })
            );
            assert_eq!(alloc.allocated, alloc.freed);
            assert_eq!(m.used_bytes(), used);
            assert_eq!(bytes(&out).capacity(), 65_540);
            let old = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("stored-65535.out"))
                .unwrap();
            assert_eq!(bytes(&out).as_slice(), old);
            drop(pressure.take());
        } else {
            result.unwrap();
            if i < 2 {
                assert_eq!(bytes(&out).capacity(), 65_540);
                let expected =
                    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("stored-65535.out"))
                        .unwrap();
                assert_eq!(bytes(&out).as_slice(), expected);
            }
            if i == 0 {
                pressure = Some(
                    m.reserve_capacity(BUDGET - m.used_bytes() - infrastructure - 131_072)
                        .unwrap(),
                );
            }
            if i == 3 {
                write("retry", n, bytes(&out).as_slice());
            }
        }
        println!(
            "iteration-pressure call={i} n={n} work={delta} origin={} status={} attempts={} allocated={} freed={} infrastructure={infrastructure} account_before={used} account_after={after} capacity={}",
            if i == 2 { HEADER_ORIGIN } else { 0 },
            if i == 2 { ALLOCATION } else { 0 },
            alloc.attempts,
            alloc.allocated,
            alloc.freed,
            bytes(&out).capacity()
        );
    }
    assert!(
        input
            .iter()
            .enumerate()
            .all(|(i, &b)| b == ((i + 3) & 255) as u8)
    );
    assert_eq!(meter.used(), allowance);
    drop(out);
    assert_eq!(m.used_bytes(), 0);
}
fn main() {
    let stored = bind!(mech_compact_stored_v1);
    run(
        "stored",
        &stored,
        &[0, 1, 65_535, 65_536, 131_071, 1_769_446],
    );
    run("frame", &bind!(mech_compact_frame_v1), &[0, 1, 7, 8, 15]);
    run("plain", &bind!(mech_compact_plain_v1), &[0, 8]);
    late_denial(&stored);
}
