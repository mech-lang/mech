use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactInput, CompactInvocationError, CompactInvocationLimits, CompactOutput,
    LinkedCompactProgram, NativeWorkMeter,
    compact_runtime::{Heap, Owner, OwnerStorage, mech_compact_allocate},
};
mod compact_backing_probe;
use compact_backing_probe::{infrastructure, measured};
include!("compact_module_binding.rs");

enum Arg {
    Scalar(u64),
    U8(Vec<u8>),
    U16(Vec<u16>),
    U32(Vec<u32>),
    U64(Vec<u64>),
}
impl Arg {
    fn input(&self) -> CompactInput<'_> {
        match self {
            Self::Scalar(n) => CompactInput::u64(*n),
            Self::U8(v) => CompactInput::bytes(v),
            Self::U16(v) => CompactInput::u16_row(v),
            Self::U32(v) => CompactInput::u32_row(v),
            Self::U64(v) => CompactInput::u64_row(v),
        }
    }
    fn overwrite(&mut self) {
        match self {
            Self::Scalar(n) => *n = u64::MAX,
            Self::U8(v) => v.fill(u8::MAX),
            Self::U16(v) => v.fill(u16::MAX),
            Self::U32(v) => v.fill(u32::MAX),
            Self::U64(v) => v.fill(u64::MAX),
        }
    }
    fn n(&self, tag: u64) -> u64 {
        match (self, tag) {
            (Self::Scalar(n), 1) => *n,
            (Self::U8(v), 2) => v.len() as u64,
            (Self::U16(v), 2) => v.len() as u64,
            (Self::U32(v), 2) => v.len() as u64,
            (Self::U64(v), 2) => v.len() as u64,
            _ => unreachable!(),
        }
    }
}

fn snapshot(result: &CompactOutput) -> (Vec<u64>, usize, usize) {
    fn row<T: Into<u64> + Copy>(values: &[T], capacity: usize) -> (Vec<u64>, usize, usize) {
        (
            values.iter().copied().map(Into::into).collect(),
            capacity,
            size_of::<T>(),
        )
    }
    match result {
        CompactOutput::Bytes(v) => row(v.as_slice(), v.capacity()),
        CompactOutput::U16Row(v) => row(v.as_slice(), v.capacity()),
        CompactOutput::U32Row(v) => row(v.as_slice(), v.capacity()),
        CompactOutput::U64Row(v) => row(v.as_slice(), v.capacity()),
        _ => panic!("expected an owned row"),
    }
}

fn work(program: &LinkedCompactProgram, args: &[Arg], visits: u64, descriptor: &[u64]) -> u64 {
    let [k, b, _, f, p, rest @ ..] = descriptor else {
        unreachable!()
    };
    let (loops, builders) = rest.split_at(8 * *k as usize);
    let mut extents = Vec::new();
    let mut totals = Vec::new();
    for words in loops.chunks_exact(8) {
        let [parent, _, domain, tag1, first, tag2, second, max]: [u64; 8] =
            words.try_into().unwrap();
        let atom = |tag, n| if tag == 0 { n } else { args[n as usize].n(tag) };
        let start = atom(tag1, first);
        let n = if domain == 1 {
            start
        } else {
            atom(tag2, second)
                .checked_sub(start)
                .and_then(|n| n.checked_add(u64::from(domain == 3)))
                .filter(|n| n <= &max)
                .unwrap_or(0)
        };
        let active = if parent == 0 {
            1
        } else {
            totals[parent as usize - 1]
        };
        totals.push(active * n);
        extents.push(n);
    }
    assert_eq!(totals.iter().sum::<u64>(), visits);
    let mut copies = 0;
    for words in builders.chunks_exact(4) {
        let [first, last, kind, cp]: [u64; 4] = words.try_into().unwrap();
        let parent = loops[first as usize * 8];
        if parent != 0 && totals[parent as usize - 1] == 0 {
            continue;
        }
        let mut bound = extents[last as usize];
        let mut next = last;
        while next != first {
            next = loops[next as usize * 8] - 1;
            bound *= extents[next as usize];
        }
        copies += bound * cp * (1 << (kind - 5));
    }
    assert_eq!(builders.len(), *b as usize * 4);
    let fixed = 64 + 512 * 27 + 16 * args.len() as u64 + f + p;
    assert_eq!(fixed, program.contract().fixed_work());
    fixed + visits * f + 2 * (1 + visits) * copies
}

fn normal(
    program: LinkedCompactProgram,
    name: &str,
    case: usize,
    mut args: Vec<Arg>,
    expected: &[u64],
    visits: u64,
    descriptor: &[u64],
) {
    let expected_work = work(&program, &args, visits, descriptor);
    let borrowed: Vec<_> = args.iter().map(Arg::input).collect();
    let memory = ManagedMemoryBudget::new(8 * 1024 * 1024);
    assert!(infrastructure(&memory) > 0);
    let (req, probe) = measured(|| program.requirements(&borrowed).unwrap());
    assert_eq!((req.work, probe.attempts), (expected_work, 0));
    let limits = CompactInvocationLimits {
        max_native_stack_bytes: req.native_stack_bytes,
    };
    let mut out = None;
    let mut short = NativeWorkMeter::new(req.work - 1).unwrap();
    let (denied, backing) =
        measured(|| program.invoke_into(&borrowed, &mut short, &memory, limits, &mut out));
    assert!(matches!(denied, Err(CompactInvocationError::Account(_))));
    assert_eq!(
        (short.used(), memory.used_bytes(), backing.attempts),
        (0, 0, 0)
    );
    let mut meter = NativeWorkMeter::new(req.work).unwrap();
    let (result, backing) = measured(|| {
        program
            .invoke_into(&borrowed, &mut meter, &memory, limits, &mut out)
            .unwrap()
    });
    assert_eq!(
        (result.work_charged, meter.used()),
        (expected_work, expected_work)
    );
    drop(borrowed);
    args.iter_mut().for_each(Arg::overwrite);
    drop(args);
    let (values, capacity, width) = snapshot(out.as_ref().unwrap());
    assert_eq!(values, expected, "{name}/{case}");
    let retained = capacity * width;
    assert_eq!(backing.allocated - backing.freed, retained);
    assert_eq!(memory.used_bytes(), retained as u64);
    let (_, release) = measured(|| drop(out));
    assert_eq!((release.freed, memory.used_bytes()), (retained, 0));
    let category = if case == 4 {
        "composition-skipped-range"
    } else {
        "composition-call"
    };
    println!(
        "{category} program={name} case={case} visits={visits} work={expected_work} length={} capacity={capacity} width={width} allocated={} freed={} retained={retained} drop_freed={}",
        values.len(),
        backing.allocated,
        backing.freed,
        release.freed
    );
}

fn main() {
    linked_cases();
}

// OwnerStorage also contains space for paired F64 outputs. Its total size
// cannot tell us whether a second, independent row needs a boxed descriptor.
// Observe the charge separately from the generated code under test.
fn second_owner_bytes(account: &ManagedMemoryBudget) -> usize {
    let before = account.used_bytes();
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, account).unwrap();
    let baseline = account.used_bytes();
    let (_, backing) = measured(|| {
        for _ in 0..2 {
            let mut view = [0; 6];
            // SAFETY: the heap and disjoint six-word output are live throughout
            // the call. Both one-byte owners stay registered until heap drop.
            assert_eq!(
                unsafe { mech_compact_allocate(&mut heap, 1, 1, 1, 1, view.as_mut_ptr()) },
                0
            );
        }
    });
    assert_eq!(backing.freed, 0);
    assert_eq!(account.used_bytes() - baseline, backing.allocated as u64);
    let descriptor = backing.allocated - 2;
    assert!(descriptor == 0 || descriptor == size_of::<Owner>());
    drop(heap);
    assert_eq!(account.used_bytes(), before);
    descriptor
}

fn failure(
    program: LinkedCompactProgram,
    program_name: &str,
    label: &str,
    good: Vec<Arg>,
    bad: Vec<Arg>,
    expected: &[u64],
    allocation_retry: Option<(u64, &[u64])>,
    status: u64,
    origin: u64,
    minimum_payload: usize,
) {
    let good: Vec<_> = good.iter().map(Arg::input).collect();
    let bad: Vec<_> = bad.iter().map(Arg::input).collect();
    let account = ManagedMemoryBudget::new(8 * 1024 * 1024);
    let infra = infrastructure(&account);
    let good_req = program.requirements(&good).unwrap();
    let bad_req = program.requirements(&bad).unwrap();
    let (retry_args, retry_work, retry_expected) = match allocation_retry {
        Some((_, denied_expected)) => (&bad, bad_req.work, denied_expected),
        None => (&good, good_req.work, expected),
    };
    let exact = good_req.work + bad_req.work + retry_work;
    let mut meter = NativeWorkMeter::new(exact).unwrap();
    let limits = CompactInvocationLimits {
        max_native_stack_bytes: good_req.native_stack_bytes,
    };
    let mut out = None;
    program
        .invoke_into(&good, &mut meter, &account, limits, &mut out)
        .unwrap();
    let original = snapshot(out.as_ref().unwrap());
    assert_eq!(original.0, expected);
    let capacity = (original.1 * original.2) as u64;
    assert_eq!(account.used_bytes(), capacity);
    let descriptor_room = match label {
        "second-child-allocation" | "child-growth" => second_owner_bytes(&account),
        _ => 0,
    };
    let pressure = allocation_retry.map(|(bytes, _)| {
        account
            .reserve_capacity(
                account.limit_bytes() - capacity - infra - bytes - descriptor_room as u64,
            )
            .unwrap()
    });
    let before = account.used_bytes();
    let (failed, backing) =
        measured(|| program.invoke_into(&bad, &mut meter, &account, limits, &mut out));
    assert_eq!(
        failed,
        Err(CompactInvocationError::Native { status, origin }),
        "{program_name}/{label}"
    );
    assert_eq!(backing.allocated, backing.freed);
    if allocation_retry.is_some() {
        // A refused initial allocation never creates the second descriptor.
        let descriptors = if label == "child-growth" {
            descriptor_room
        } else {
            0
        };
        assert_eq!(
            backing.allocated,
            infra as usize + minimum_payload + descriptors,
            "{program_name}/{label}"
        );
    } else {
        assert!(
            backing.allocated >= infra as usize + minimum_payload,
            "{program_name}/{label}: {backing:?}"
        );
    }
    assert_eq!(account.used_bytes(), before);
    assert_eq!(meter.used(), good_req.work + bad_req.work);
    assert_eq!(snapshot(out.as_ref().unwrap()), original);
    drop(pressure);
    let (_, retry) = measured(|| {
        program
            .invoke_into(retry_args, &mut meter, &account, limits, &mut out)
            .unwrap()
    });
    let (values, elements, width) = snapshot(out.as_ref().unwrap());
    assert_eq!(values, retry_expected, "{program_name}/{label}");
    let retry_capacity = elements * width;
    assert_eq!(
        retry.allocated + capacity as usize,
        retry.freed + retry_capacity
    );
    assert_eq!(account.used_bytes(), retry_capacity as u64);
    assert_eq!(meter.used(), exact);
    let (_, release) = measured(|| drop(out));
    assert_eq!((release.freed, account.used_bytes()), (retry_capacity, 0));
    println!(
        "composition-failure program={program_name} case={label} status={status} origin={origin} debit={} allocated={} freed={} prior_capacity={capacity} descriptor_headroom={descriptor_room} retry_exact_denied={} retry_work={retry_work} retry_capacity={retry_capacity} retry_allocated={} retry_freed={}",
        bad_req.work,
        backing.allocated,
        backing.freed,
        allocation_retry.is_some(),
        retry.allocated,
        retry.freed
    );
}

fn overflow(program: LinkedCompactProgram, args: Vec<Arg>) {
    let mut args: Vec<_> = args.iter().map(Arg::input).collect();
    let (req, probe) = measured(|| program.requirements(&args));
    assert_eq!(req, Err(CompactInvocationError::ResourceOverflow));
    assert_eq!(probe.attempts, 0);
    let account = ManagedMemoryBudget::new(1);
    let mut meter = NativeWorkMeter::new(1).unwrap();
    let mut out = None;
    let (result, probe) =
        measured(|| program.invoke_into(&args, &mut meter, &account, Default::default(), &mut out));
    assert_eq!(result, Err(CompactInvocationError::ResourceOverflow));
    assert_eq!(
        (meter.used(), account.used_bytes(), probe.attempts),
        (0, 0, 0)
    );
    let index = args.len() - 1;
    let last = program.contract().input(index).unwrap().kind;
    args[index] = CompactInput::bool(false);
    let (result, probe) = measured(|| program.requirements(&args));
    assert_eq!(
        result,
        Err(CompactInvocationError::ArgumentKind {
            index,
            expected: last
        })
    );
    assert_eq!(probe.attempts, 0);
    println!(
        "composition-overflow extent_overflow=true late_argument_index={index} debit=0 allocated=0"
    );
}
