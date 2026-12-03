use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactInput as Input, CompactInvocationError as Error, CompactInvocationLimits as Limits,
    CompactOutput as Output, CompactOwnedBytes, LinkedCompactProgram as Program,
    NativeCompactModule, NativeScalarValue, NativeWorkMeter as Meter,
    compact_runtime::{ALLOCATION, INVALID},
};
mod compact_backing_probe;
use compact_backing_probe::{infrastructure, measured};
use std::{
    fs,
    path::{Path, PathBuf},
};

const MEMORY: u64 = 8 * 1024 * 1024;
type Case = (&'static str, u64, u64, bool, usize, u64);
type Descriptor = (Program, &'static [&'static str], [u64; 8]);

macro_rules! bind {
    ($symbol:ident) => {{
        unsafe extern "C" { static $symbol: NativeCompactModule; }
        // SAFETY: the test links the compiler-emitted module with this symbol for the entire process.
        unsafe { Program::from_compiled_module(&$symbol) }.unwrap()
    }};
}
fn module(name: &str) -> Descriptor {
    match name {
        "map" => (bind!(mech_compact_map_v1), MAP_PORTS, MAP_WORDS),
        "filter" => (bind!(mech_compact_filter_v1), FILTER_PORTS, FILTER_WORDS),
        "wildcard" => (
            bind!(mech_compact_wildcard_v1),
            WILDCARD_PORTS,
            WILDCARD_WORDS,
        ),
        "counted" => (bind!(mech_compact_counted_v1), COUNTED_PORTS, COUNTED_WORDS),
        "exclusive" => (
            bind!(mech_compact_exclusive_v1),
            EXCLUSIVE_PORTS,
            EXCLUSIVE_WORDS,
        ),
        "inclusive" => (
            bind!(mech_compact_inclusive_v1),
            INCLUSIVE_PORTS,
            INCLUSIVE_WORDS,
        ),
        "length_range" => (
            bind!(mech_compact_length_range_v1),
            LENGTH_RANGE_PORTS,
            LENGTH_RANGE_WORDS,
        ),
        "literal_range" => (
            bind!(mech_compact_literal_range_v1),
            LITERAL_RANGE_PORTS,
            LITERAL_RANGE_WORDS,
        ),
        "multi" => (bind!(mech_compact_multi_v1), MULTI_PORTS, MULTI_WORDS),
        "permuted" => (
            bind!(mech_compact_permuted_v1),
            PERMUTED_PORTS,
            PERMUTED_WORDS,
        ),
        "renamed" => (bind!(mech_compact_renamed_v1), RENAMED_PORTS, RENAMED_WORDS),
        _ => unreachable!(),
    }
}

fn arguments<'a>(
    ports: &[&str],
    data: &'a [u8],
    aux: &'a [u8],
    start: u64,
    end: u64,
    marker: bool,
) -> Vec<Input<'a>> {
    ports
        .iter()
        .map(|name| match *name {
            "input" | "incoming" => Input::bytes(data),
            "auxiliary" => Input::bytes(aux),
            "start" => Input::u64(start),
            "end" | "count" => Input::u64(end),
            "marker" => Input::bool(marker),
            _ => unreachable!("unexpected canonical port {name}"),
        })
        .collect()
}

fn visits(words: [u64; 8], ports: &[&str], len: usize, aux: usize, start: u64, end: u64) -> u64 {
    let atom = |kind, value| -> u64 {
        match kind {
            0 => value,
            1 => match ports[value as usize] {
                "start" => start,
                "end" | "count" => end,
                _ => unreachable!(),
            },
            2 => match ports[value as usize] {
                "input" | "incoming" => len as u64,
                "auxiliary" => aux as u64,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        }
    };
    let [domain, sk, sp, ek, ep, max, _, _] = words;
    if domain == 1 {
        return atom(sk, sp);
    }
    let first = atom(sk, sp);
    let last = atom(ek, ep);
    let count = i128::from(last) - i128::from(first) + i128::from(domain == 3);
    if (1..=i128::from(max)).contains(&count) {
        count as u64
    } else {
        0
    }
}

fn output(out: &Option<Output>) -> &CompactOwnedBytes {
    match out {
        Some(Output::Bytes(bytes)) => bytes,
        _ => panic!("expected published bytes"),
    }
}

fn project(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(file)
}

fn normal(index: usize, (name, start, end, marker, aux_len, expected_visits): Case) {
    let (program, ports, words) = module(name);
    let m = ManagedMemoryBudget::new(MEMORY);
    let mut input = fs::read(project(&format!("case-{index}.input"))).unwrap();
    let mut auxiliary = vec![1; aux_len];
    let snapshot = (input.clone(), auxiliary.clone());
    let a = arguments(ports, &input, &auxiliary, start, end, marker);
    let (req, probe) = measured(|| program.requirements(&a).unwrap());
    assert_eq!((probe.attempts, m.used_bytes()), (0, 0));
    assert!(req.uses_heap);
    let n = visits(words, ports, input.len(), aux_len, start, end);
    assert_eq!(n, expected_visits, "{name}/{index}");
    let [_, _, _, _, _, _, pass, copies] = words;
    let expected = program.contract().fixed_work() + n * pass + 2 * (n + 1) * copies * n;
    assert_eq!(req.work, expected);
    let exact = Limits {
        max_native_stack_bytes: req.native_stack_bytes,
    };
    let mut out = Some(Output::Scalar(NativeScalarValue::U64(91)));
    let mut short = Meter::new(req.work - 1).unwrap();
    let (r, probe) = measured(|| program.invoke_into(&a, &mut short, &m, exact, &mut out));
    assert!(matches!(r, Err(Error::Account(_))));
    assert_eq!((probe.attempts, short.used(), m.used_bytes()), (0, 0, 0));
    let mut meter = Meter::new(req.work).unwrap();
    let (r, probe) = measured(|| {
        program.invoke_into(
            &a,
            &mut meter,
            &m,
            Limits {
                max_native_stack_bytes: req.native_stack_bytes - 1,
            },
            &mut out,
        )
    });
    assert!(matches!(r, Err(Error::StackLimit { .. })));
    assert_eq!((probe.attempts, meter.used(), m.used_bytes()), (0, 0, 0));
    assert!(matches!(
        out,
        Some(Output::Scalar(NativeScalarValue::U64(91)))
    ));
    let (r, probe) = measured(|| {
        program
            .invoke_into(&a, &mut meter, &m, exact, &mut out)
            .unwrap()
    });
    assert_eq!(
        (meter.used(), r.work_charged, r.native_stack_bytes),
        (req.work, req.work, req.native_stack_bytes)
    );
    assert_eq!(input, snapshot.0);
    assert_eq!(auxiliary, snapshot.1);
    let cap = output(&out).capacity();
    assert_eq!(probe.allocated - probe.freed, cap);
    assert_eq!(m.used_bytes(), cap as u64);
    if output(&out).as_slice().is_empty() {
        assert_eq!(cap, 0);
    }
    drop(a);
    input.fill(255);
    auxiliary.fill(255);
    drop(input);
    drop(auxiliary);
    fs::write(
        project(&format!("case-{index}.out")),
        output(&out).as_slice(),
    )
    .unwrap();
    let (_, drop_probe) = measured(|| drop(out.take()));
    assert_eq!((drop_probe.freed, m.used_bytes()), (cap, 0));
    println!(
        "collection-call case={index} program={name} n={n} input={} start={start} end={end} marker={marker} auxiliary={aux_len} work={} debit={} stack={} attempts={} allocated={} freed={} capacity={cap} drop_freed={} final_account=0",
        snapshot.0.len(),
        req.work,
        meter.used(),
        req.native_stack_bytes,
        probe.attempts,
        probe.allocated,
        probe.freed,
        drop_probe.freed,
    );
}

fn native_failure(
    name: &str,
    descriptor: &Descriptor,
    prior: &[Input<'_>],
    bad: &[Input<'_>],
    retry: &[Input<'_>],
    n: u64,
    status: u64,
    origin: u64,
    headroom: Option<u64>,
    extra_allocated: u64,
    expected_retry: &[u8],
) {
    let (program, _, words) = descriptor;
    let m = ManagedMemoryBudget::new(MEMORY);
    let infra = infrastructure(&m);
    let mut out = None;
    let limit = Limits {
        max_native_stack_bytes: program.contract().native_stack_bytes(),
    };
    let work = |a| program.requirements(a).unwrap().work;
    let charge = work(bad);
    let fixed = program.contract().fixed_work();
    assert_eq!(charge, fixed + n * words[6] + 2 * (n + 1) * words[7] * n);
    let maximum = [prior, bad, retry]
        .into_iter()
        .try_fold(0u64, |sum, a| sum.checked_add(work(a)))
        .unwrap();
    let mut meter = Meter::new(maximum).unwrap();
    program
        .invoke_into(prior, &mut meter, &m, limit, &mut out)
        .unwrap();
    let previous = output(&out).as_slice().to_vec();
    let capacity = output(&out).capacity();
    let pressure = headroom.map(|bytes| {
        m.reserve_capacity(MEMORY - m.used_bytes() - infra - bytes)
            .unwrap()
    });
    let before = m.used_bytes();
    let used = meter.used();
    let (r, probe) = measured(|| program.invoke_into(bad, &mut meter, &m, limit, &mut out));
    assert_eq!(r, Err(Error::Native { status, origin }), "{name}");
    assert_eq!(probe.allocated, probe.freed);
    assert_eq!(probe.allocated as u64, infra + extra_allocated);
    assert_eq!((m.used_bytes(), meter.used() - used), (before, charge));
    assert_eq!(
        (output(&out).as_slice(), output(&out).capacity()),
        (previous.as_slice(), capacity)
    );
    println!(
        "collection-failure case={name} n={n} status={status} origin={origin} fixed={fixed} work={charge} debit={} infrastructure={infra} attempts={} allocated={} freed={} account_before={before} account_after={} previous_capacity={capacity}",
        meter.used() - used,
        probe.attempts,
        probe.allocated,
        probe.freed,
        m.used_bytes(),
    );
    drop(pressure);
    let (r, replaced) = measured(|| {
        program
            .invoke_into(retry, &mut meter, &m, limit, &mut out)
            .unwrap()
    });
    assert_eq!(output(&out).as_slice(), expected_retry);
    let cap = output(&out).capacity();
    assert_eq!(replaced.allocated + capacity, replaced.freed + cap);
    assert_eq!(
        (meter.used(), r.work_charged, m.used_bytes()),
        (maximum, work(retry), cap as u64)
    );
    let (_, released) = measured(|| drop(out));
    assert_eq!((released.freed, m.used_bytes()), (cap, 0));
    println!(
        "collection-retry case={name} work={} total_debit={maximum} allocated={} freed={} replaced_capacity={capacity} capacity={cap} drop_freed={} final_account=0",
        r.work_charged, replaced.allocated, replaced.freed, released.freed,
    );
}

fn failures() {
    let map = module("map");
    for (name, bad, status, origin, headroom, extra) in [
        (
            "first-allocation",
            &[4][..],
            ALLOCATION,
            MAP_PUSH,
            Some(0),
            0,
        ),
        (
            "later-growth",
            &[1, 2, 3, 4, 5][..],
            ALLOCATION,
            MAP_PUSH,
            Some(4),
            4,
        ),
        ("late-arithmetic", &[1, 2, 255][..], 1, MAP_ADD, None, 4),
    ] {
        let good = vec![1, 2, 3];
        let bad = bad.to_vec();
        let retry = vec![4, 5, 6];
        let before = (good.clone(), bad.clone(), retry.clone());
        native_failure(
            name,
            &map,
            &[Input::bytes(&good)],
            &[Input::bytes(&bad)],
            &[Input::bytes(&retry)],
            bad.len() as u64,
            status,
            origin,
            headroom,
            extra,
            &[5, 6, 7],
        );
        assert_eq!((good, bad, retry), before);
    }
    for (case, program, start, end, origin) in [
        ("reversed-exclusive", "exclusive", 5, 4, EXCLUSIVE_RANGE),
        ("empty-exclusive", "exclusive", 7, 7, EXCLUSIVE_RANGE),
        (
            "inclusive-overflow",
            "inclusive",
            0,
            u64::MAX,
            INCLUSIVE_RANGE,
        ),
        (
            "above-captured-maximum",
            "exclusive",
            0,
            EXCLUSIVE_WORDS[5] + 1,
            EXCLUSIVE_RANGE,
        ),
    ] {
        let desc = module(program);
        let a = |s, e| arguments(desc.1, &[], &[], s, e, false);
        assert_eq!(visits(desc.2, desc.1, 0, 0, start, end), 0);
        let expected = if program == "inclusive" {
            &[7, 7, 7][..]
        } else {
            &[7, 7][..]
        };
        println!(
            "collection-invalid-range case={case} start={start} end={end} maximum={}",
            desc.2[5]
        );
        native_failure(
            case,
            &desc,
            &a(2, 4),
            &a(start, end),
            &a(3, 5),
            0,
            INVALID,
            origin,
            None,
            0,
            expected,
        );
    }
}

fn preflight() {
    let (program, ports, words) = module("exclusive");
    let memory = ManagedMemoryBudget::new(MEMORY);
    let prior = arguments(ports, &[], &[], 1, 3, false);
    let mut out = None;
    let good = program.requirements(&prior).unwrap().work;
    let mut meter = Meter::new(good).unwrap();
    program
        .invoke_into(&prior, &mut meter, &memory, Limits::default(), &mut out)
        .unwrap();
    let cap = memory.used_bytes();
    let maximum = words[5];
    let overflowing = arguments(ports, &[], &[], 0, maximum, false);
    assert_eq!(visits(words, ports, 0, 0, 0, maximum), maximum);
    let (r, probe) = measured(|| program.requirements(&overflowing));
    assert_eq!(r, Err(Error::ResourceOverflow));
    assert_eq!(probe.attempts, 0);
    let (r, probe) = measured(|| {
        program.invoke_into(
            &overflowing,
            &mut meter,
            &memory,
            Limits::default(),
            &mut out,
        )
    });
    assert_eq!(r, Err(Error::ResourceOverflow));
    assert_eq!(
        (probe.attempts, meter.used(), memory.used_bytes()),
        (0, good, cap)
    );

    let (multi, ports, words) = module("permuted");
    let mut args = arguments(ports, &[1, 2], &[1], 0, 0, true);
    let source = words[2] as usize;
    let later = ports.iter().position(|&p| p == "auxiliary").unwrap();
    assert!(later > source && ports[source] == "input");
    args[later] = Input::u64(2);
    for (supplied, expected) in [
        (
            &args[..],
            Error::ArgumentKind {
                index: later,
                expected: mech_gpu::native_artifact::CompactPortKind::U8,
            },
        ),
        (
            &args[..args.len() - 1],
            Error::ArgumentCount {
                expected: args.len(),
                actual: args.len() - 1,
            },
        ),
    ] {
        let (r, probe) = measured(|| {
            multi.invoke_into(supplied, &mut meter, &memory, Limits::default(), &mut out)
        });
        assert_eq!(r, Err(expected));
        assert_eq!(
            (probe.attempts, meter.used(), memory.used_bytes()),
            (0, good, cap)
        );
    }
    assert_eq!(output(&out).as_slice(), &[7, 7]);
    assert_eq!(output(&out).capacity() as u64, cap);
    println!(
        "collection-preflight maximum={maximum} work_before={good} work_after={} allocations=0 retained_capacity={cap} later_auxiliary={later}",
        meter.used()
    );
    drop(out);
    assert_eq!(memory.used_bytes(), 0);
}

fn main() {
    for (index, &case) in CASES.iter().enumerate() {
        normal(index, case);
    }
    failures();
    preflight();
}
