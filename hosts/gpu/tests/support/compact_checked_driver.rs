use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactInput as I, CompactInvocationError as Error, CompactInvocationLimits as Limits,
    CompactInvocationReport, CompactOutput as O, LinkedCompactProgram as Program,
    NativeCompactModule, NativeScalarValue as S, NativeWorkMeter as Meter,
    compact_runtime::{ALLOCATION, Heap, OwnerStorage},
};
mod compact_backing_probe;
use compact_backing_probe::measured;
include!("origins.rs");

macro_rules! linked {
    ($symbol:ident) => {{
        unsafe extern "C" {
            static $symbol: NativeCompactModule;
        }
        // SAFETY: the witness build links the unchanged checked object defining this exact
        // module and its private adapter and data against this runtime for the process lifetime.
        unsafe { Program::from_compiled_module(&$symbol) }.unwrap()
    }};
}
fn scalar(out: &Option<O>) -> S {
    match out {
        Some(O::Scalar(s)) => *s,
        _ => panic!("expected scalar"),
    }
}
fn bytes(out: &Option<O>) -> &mech_gpu::native_artifact::CompactOwnedBytes {
    match out {
        Some(O::Bytes(b)) => b,
        _ => panic!("expected owned bytes"),
    }
}
fn call(
    p: &Program,
    args: &[I],
    w: &mut Meter,
    m: &ManagedMemoryBudget,
    out: &mut Option<O>,
) -> Result<CompactInvocationReport, Error> {
    p.invoke_into(
        args,
        w,
        m,
        Limits {
            max_native_stack_bytes: p.contract().native_stack_bytes(),
        },
        out,
    )
}
fn scalar_calls() {
    let uint = linked!(mech_compact_uint_v1);
    let signed = linked!(mech_compact_signed_v1);
    let sum = linked!(mech_compact_sum_v1);
    let less = linked!(mech_compact_less_v1);
    let m = ManagedMemoryBudget::new(0);
    let mut out = Some(O::Scalar(S::U64(91)));
    let good = [I::u64(20), I::u64(22), I::u64(2)];
    let overflow = [I::u64(u64::MAX), I::u64(1), I::u64(1)];
    let zero = [I::u64(20), I::u64(22), I::u64(0)];
    let retry = [I::u64(1), I::u64(3), I::u64(2)];
    let (req, probe) = measured(|| uint.requirements(&good).unwrap());
    assert_eq!(probe.attempts, 0);
    assert!(!req.uses_heap);
    let mut w = Meter::new(req.work * 4).unwrap();
    let mut short = Meter::new(req.work - 1).unwrap();
    assert!(matches!(
        call(&uint, &good, &mut short, &m, &mut out),
        Err(Error::Account(_))
    ));
    assert_eq!(short.used(), 0);
    assert!(matches!(
        uint.invoke_into(
            &good,
            &mut w,
            &m,
            Limits {
                max_native_stack_bytes: req.native_stack_bytes - 1
            },
            &mut out
        ),
        Err(Error::StackLimit { .. })
    ));
    assert!(matches!(
        call(&uint, &good[..2], &mut w, &m, &mut out),
        Err(Error::ArgumentCount { .. })
    ));
    assert!(matches!(
        call(
            &uint,
            &[I::bool(true), I::u64(0), I::u64(1)],
            &mut w,
            &m,
            &mut out
        ),
        Err(Error::ArgumentKind { .. })
    ));
    assert_eq!(w.used(), 0);
    assert_eq!(scalar(&out), S::U64(91));
    let (ok, p1) = measured(|| call(&uint, &good, &mut w, &m, &mut out));
    assert_eq!(ok.unwrap().work_charged, req.work);
    assert_eq!(scalar(&out), S::U64(21));
    let (failed, p2) = measured(|| call(&uint, &overflow, &mut w, &m, &mut out));
    assert_eq!(
        failed,
        Err(Error::Native {
            status: 1,
            origin: ADD
        })
    );
    assert_eq!(p1.attempts + p2.attempts, 0);
    assert_eq!(scalar(&out), S::U64(21));
    assert_eq!(w.used(), 2 * req.work);
    assert_eq!(
        call(&uint, &zero, &mut w, &m, &mut out),
        Err(Error::Native {
            status: 1,
            origin: DIV
        })
    );
    assert_eq!(scalar(&out), S::U64(21));
    let other = ManagedMemoryBudget::new(0);
    assert!(matches!(
        call(&uint, &good, &mut w, &other, &mut out),
        Err(Error::Account(_))
    ));
    assert_eq!(w.used(), 3 * req.work);
    call(&uint, &retry, &mut w, &m, &mut out).unwrap();
    assert_eq!(scalar(&out), S::U64(2));
    assert_eq!(w.used(), 4 * req.work);
    assert!(matches!(
        call(&uint, &good, &mut w, &m, &mut out),
        Err(Error::Account(_))
    ));
    assert_eq!(m.used_bytes(), 0);
    assert_eq!(scalar(&out), S::U64(2));
    println!(
        "uint=21,1/{ADD},1/{DIV},2 work_per_call={} spent={} scalar_allocation_attempts={} memory_used=0",
        req.work,
        w.used(),
        p1.attempts + p2.attempts
    );
    let mut w = Meter::new(1_000_000).unwrap();
    for (enabled, left, divisor, want) in [
        (false, i64::MIN, 0, Some(i64::MIN)),
        (true, -21, 3, Some(-7)),
        (true, 1, 0, None),
        (true, i64::MIN, -1, None),
        (true, 18, 3, Some(6)),
    ] {
        let was = scalar(&out);
        let result = call(
            &signed,
            &[I::bool(enabled), I::i64(left), I::i64(divisor)],
            &mut w,
            &m,
            &mut out,
        );
        if let Some(x) = want {
            result.unwrap();
            assert_eq!(scalar(&out), S::I64(x));
        } else {
            assert_eq!(
                result,
                Err(Error::Native {
                    status: 1,
                    origin: SIGNED_DIV
                })
            );
            assert_eq!(scalar(&out), was);
        }
    }
    for (a, b) in [(1.25, 2.5), (-0.0, -0.0), (-0.0, 0.0)] {
        call(&sum, &[I::f64(a), I::f64(b)], &mut w, &m, &mut out).unwrap();
        assert_eq!(scalar(&out).to_bits(), (a + b).to_bits());
    }
    for (a, b) in [(1.25, 2.5), (-0.0, 0.0), (f64::NAN, 2.0), (2.0, f64::NAN)] {
        call(&less, &[I::f64(a), I::f64(b)], &mut w, &m, &mut out).unwrap();
        assert_eq!(scalar(&out), S::Bool(a < b));
    }
    println!(
        "signed=MIN,-7,1/{SIGNED_DIV},1/{SIGNED_DIV},6 f64_sum_and_signed_zero=exact nan_comparison=false"
    );
}
fn read_only() {
    let lengths = linked!(mech_compact_lengths_v1);
    let read = linked!(mech_compact_read_v1);
    let data = [11, 22, 33, 44, 55];
    let mut w = Meter::new(100000).unwrap();
    let m = ManagedMemoryBudget::new(0);
    let mut out = None;
    let a = [I::bytes(&data[..3]), I::bytes(&data[1..5])];
    assert!(!lengths.requirements(&a).unwrap().uses_heap);
    let (ok, p) = measured(|| call(&lengths, &a, &mut w, &m, &mut out));
    ok.unwrap();
    assert_eq!(p.attempts, 0);
    assert_eq!(scalar(&out), S::U64(7));
    for (i, want) in [
        (1, Some(11)),
        (5, Some(55)),
        (0, None),
        (6, None),
        (2, Some(22)),
    ] {
        let old = scalar(&out);
        let args = [I::bytes(&data), I::u64(i)];
        assert!(!read.requirements(&args).unwrap().uses_heap);
        let (result, p) = measured(|| call(&read, &args, &mut w, &m, &mut out));
        assert_eq!(p.attempts, 0);
        if let Some(v) = want {
            result.unwrap();
            assert_eq!(scalar(&out), S::U64(v));
        } else {
            assert_eq!(
                result,
                Err(Error::Native {
                    status: 0x19401,
                    origin: READ
                })
            );
            assert_eq!(scalar(&out), old);
        }
    }
    assert_eq!(m.used_bytes(), 0);
    println!(
        "overlapping_lengths=7 read=11,55,0x19401/{READ},0x19401/{READ},22 allocation_attempts=0 memory_used=0"
    );
}
fn owned() {
    let append = linked!(mech_compact_append_v1);
    let serial = linked!(mech_compact_serial_v1);
    let budget = ManagedMemoryBudget::new(64 * 1024);
    let infrastructure = {
        let mut storage = OwnerStorage::default();
        let _heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
        budget.used_bytes()
    };
    assert_eq!(budget.used_bytes(), 0);
    let mut w = Meter::new(10_000_000).unwrap();
    let data = [10, 20, 30, 40];
    let args = [I::bytes(&data[..3])];
    let req = append.requirements(&args).unwrap();
    assert!(req.uses_heap);
    assert_eq!(req.work, append.contract().fixed_work() + 2 * 2 * (3 + 2));
    let mut out = Some(O::Scalar(S::Bool(false)));
    let mut short = Meter::new(req.work - 1).unwrap();
    assert!(matches!(
        call(&append, &args, &mut short, &budget, &mut out),
        Err(Error::Account(_))
    ));
    assert_eq!(short.used(), 0);
    assert!(matches!(
        append.invoke_into(
            &args,
            &mut w,
            &budget,
            Limits {
                max_native_stack_bytes: req.native_stack_bytes - 1
            },
            &mut out
        ),
        Err(Error::StackLimit { .. })
    ));
    assert_eq!(scalar(&out), S::Bool(false));
    assert_eq!(w.used(), 0);
    let mut exact = Meter::new(req.work).unwrap();
    call(&append, &args, &mut exact, &budget, &mut out).unwrap();
    assert_eq!(bytes(&out).as_slice(), [10, 20, 30, 1]);
    let capacity = bytes(&out).capacity() as u64;
    assert_eq!(budget.used_bytes(), capacity);
    let mut fresh = Meter::new(req.work * 3).unwrap();
    let pressure = budget
        .reserve_capacity(budget.limit_bytes() - budget.used_bytes())
        .unwrap();
    assert_eq!(
        call(&append, &args, &mut fresh, &budget, &mut out),
        Err(Error::SetupAllocation)
    );
    assert_eq!(fresh.used(), req.work);
    assert_eq!(bytes(&out).as_slice(), [10, 20, 30, 1]);
    drop(pressure);
    // A failed first setup spent work but established no account binding.
    let separate = ManagedMemoryBudget::new(64 * 1024);
    let mut scratch = None;
    call(&append, &args, &mut fresh, &separate, &mut scratch).unwrap();
    drop(scratch);
    assert_eq!(separate.used_bytes(), 0);
    let pressure = budget
        .reserve_capacity(budget.limit_bytes() - budget.used_bytes() - infrastructure)
        .unwrap();
    let before = w.used();
    let (failure, b) = measured(|| call(&append, &args, &mut w, &budget, &mut out));
    let Err(Error::Native {
        status: ALLOCATION,
        origin,
    }) = failure
    else {
        panic!("native payload denial: {failure:?}")
    };
    assert_eq!(origin, APPEND_SHORT);
    assert_eq!(b.allocated, b.freed);
    assert_eq!(b.allocated as u64, infrastructure);
    assert_eq!(w.used() - before, req.work);
    assert_eq!(budget.used_bytes(), budget.limit_bytes() - infrastructure);
    assert_eq!(bytes(&out).as_slice(), [10, 20, 30, 1]);
    assert_eq!(data, [10, 20, 30, 40]);
    drop(pressure);
    assert_eq!(budget.used_bytes(), capacity);
    let mut last = None;
    let (ok, backing) = measured(|| call(&append, &args, &mut w, &budget, &mut last));
    ok.unwrap();
    let second = bytes(&last).capacity() as u64;
    assert_eq!(bytes(&last).as_slice(), bytes(&out).as_slice());
    assert_eq!(budget.used_bytes(), capacity + second);
    assert_eq!(backing.allocated - backing.freed, second as usize);
    let (_, released) = measured(|| drop(out.take()));
    assert_eq!(released.freed, capacity as usize);
    assert_eq!(budget.used_bytes(), second);
    let (_, released) = measured(|| drop(last.take()));
    assert_eq!(released.freed, second as usize);
    assert_eq!(budget.used_bytes(), 0);
    for n in [0, 1, 3, 4] {
        let args = [I::bytes(&data[..n])];
        call(&append, &args, &mut w, &budget, &mut out).unwrap();
        let mut expected = data[..n].to_vec();
        expected.push(if n < 4 { 1 } else { 2 });
        assert_eq!(bytes(&out).as_slice(), expected);
        assert_eq!(data, [10, 20, 30, 40]);
    }
    call(&serial, &args, &mut w, &budget, &mut out).unwrap();
    assert_eq!(bytes(&out).as_slice(), [10, 20, 30, 1, 2]);
    drop(out);
    assert_eq!(budget.used_bytes(), 0);
    println!(
        "append_lengths=0,1,3,4 serial=[10,20,30,1,2] setup_denied native_denial=0x{ALLOCATION:x}/{origin} spent_on_denial={} infrastructure={infrastructure} denied_allocated={} denied_freed={} retained={},{} after_drops={},0",
        req.work, b.allocated, b.freed, capacity, second, second
    );
}
fn main() {
    scalar_calls();
    read_only();
    owned();
}
