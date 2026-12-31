use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactInput as Input, CompactInvocationError as Error, CompactInvocationLimits as Limits,
    CompactOutput as Output, CompactPortKind, LinkedCompactProgram as Program, NativeScalarValue,
    NativeWorkMeter as Meter,
    compact_runtime::{ALLOCATION, INVALID},
};
use std::{
    fs,
    path::{Path, PathBuf},
};

mod compact_backing_probe;
use compact_backing_probe::{infrastructure, measured};

include!("compact_module_binding.rs");

const MEMORY: u64 = 8 * 1024 * 1024;
type Case = (&'static str, u64, bool, usize, u64);
type Descriptor = (Program, &'static [(&'static str, u64)], [u64; 8], u64);

fn module(name: &str) -> Descriptor {
    macro_rules! descriptor {
        ($entry:ident, $ports:ident, $words:ident, $width:ident) => {
            (bind!($entry), $ports, $words, $width)
        };
    }
    match name {
        "map16" => descriptor!(mech_compact_map16_v1, MAP16_PORTS, MAP16_WORDS, MAP16_WIDTH),
        "map32" => descriptor!(mech_compact_map32_v1, MAP32_PORTS, MAP32_WORDS, MAP32_WIDTH),
        "map64" => descriptor!(mech_compact_map64_v1, MAP64_PORTS, MAP64_WORDS, MAP64_WIDTH),
        "filter16" => descriptor!(
            mech_compact_filter16_v1,
            FILTER16_PORTS,
            FILTER16_WORDS,
            FILTER16_WIDTH
        ),
        "filter32" => descriptor!(
            mech_compact_filter32_v1,
            FILTER32_PORTS,
            FILTER32_WORDS,
            FILTER32_WIDTH
        ),
        "filter64" => descriptor!(
            mech_compact_filter64_v1,
            FILTER64_PORTS,
            FILTER64_WORDS,
            FILTER64_WIDTH
        ),
        "counted16" => descriptor!(
            mech_compact_counted16_v1,
            COUNTED16_PORTS,
            COUNTED16_WORDS,
            COUNTED16_WIDTH
        ),
        "counted32" => descriptor!(
            mech_compact_counted32_v1,
            COUNTED32_PORTS,
            COUNTED32_WORDS,
            COUNTED32_WIDTH
        ),
        "range64" => descriptor!(
            mech_compact_range64_v1,
            RANGE64_PORTS,
            RANGE64_WORDS,
            RANGE64_WIDTH
        ),
        "length_index32" => descriptor!(
            mech_compact_length_index32_v1,
            LENGTH_INDEX32_PORTS,
            LENGTH_INDEX32_WORDS,
            LENGTH_INDEX32_WIDTH
        ),
        "narrow_wildcard" => descriptor!(
            mech_compact_narrow_wildcard_v1,
            NARROW_WILDCARD_PORTS,
            NARROW_WILDCARD_WORDS,
            NARROW_WILDCARD_WIDTH
        ),
        "wide_wildcard" => descriptor!(
            mech_compact_wide_wildcard_v1,
            WIDE_WILDCARD_PORTS,
            WIDE_WILDCARD_WORDS,
            WIDE_WILDCARD_WIDTH
        ),
        "multi" => descriptor!(mech_compact_multi_v1, MULTI_PORTS, MULTI_WORDS, MULTI_WIDTH),
        "permuted" => descriptor!(
            mech_compact_permuted_v1,
            PERMUTED_PORTS,
            PERMUTED_WORDS,
            PERMUTED_WIDTH
        ),
        "renamed16" => descriptor!(
            mech_compact_renamed16_v1,
            RENAMED16_PORTS,
            RENAMED16_WORDS,
            RENAMED16_WIDTH
        ),
        _ => unreachable!("unknown typed witness {name}"),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Row {
    Bytes(Vec<u8>),
    U16(Vec<u16>),
    U32(Vec<u32>),
    U64(Vec<u64>),
}
impl Row {
    fn for_port(kind: u64, values: &[u64]) -> Self {
        match kind {
            5 => Self::Bytes(values.iter().map(|&v| u8::try_from(v).unwrap()).collect()),
            6 => Self::U16(values.iter().map(|&v| u16::try_from(v).unwrap()).collect()),
            7 => Self::U32(values.iter().map(|&v| u32::try_from(v).unwrap()).collect()),
            8 => Self::U64(values.to_vec()),
            _ => unreachable!("expected unsigned row"),
        }
    }

    fn input(&self) -> Input<'_> {
        match self {
            Self::Bytes(values) => Input::bytes(values),
            Self::U16(values) => Input::u16_row(values),
            Self::U32(values) => Input::u32_row(values),
            Self::U64(values) => Input::u64_row(values),
        }
    }

    fn overwrite(&mut self) {
        match self {
            Self::Bytes(values) => values.fill(u8::MAX),
            Self::U16(values) => values.fill(u16::MAX),
            Self::U32(values) => values.fill(u32::MAX),
            Self::U64(values) => values.fill(u64::MAX),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Published {
    values: Vec<u64>,
    capacity: usize,
    width: u64,
}
impl Published {
    fn row<T: Copy + Into<u64>>(values: &[T], capacity: usize, width: u64) -> Self {
        Self {
            values: values.iter().copied().map(Into::into).collect(),
            capacity,
            width,
        }
    }
    fn bytes(&self) -> u64 {
        self.capacity as u64 * self.width
    }
}
fn publication(out: &Option<Output>) -> Published {
    match out {
        Some(Output::Bytes(row)) => Published::row(row.as_slice(), row.capacity(), 1),
        Some(Output::U16Row(row)) => Published::row(row.as_slice(), row.capacity(), 2),
        Some(Output::U32Row(row)) => Published::row(row.as_slice(), row.capacity(), 4),
        Some(Output::U64Row(row)) => Published::row(row.as_slice(), row.capacity(), 8),
        _ => panic!("expected typed publication"),
    }
}

fn arguments<'a>(
    ports: &[(&str, u64)],
    data: &'a Row,
    auxiliary: &'a Row,
    count: u64,
    marker: bool,
) -> Vec<Input<'a>> {
    ports
        .iter()
        .map(|(name, _)| match *name {
            "input" | "incoming" => data.input(),
            "auxiliary" => auxiliary.input(),
            "count" => Input::u64(count),
            "marker" => Input::bool(marker),
            _ => unreachable!("unknown typed port {name}"),
        })
        .collect()
}

fn fixture(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(file)
}

fn row_tag(ports: &[(&str, u64)], name: impl Fn(&str) -> bool) -> u64 {
    ports
        .iter()
        .find(|(port, _)| name(port))
        .map_or(8, |(_, tag)| *tag)
}

fn visits(desc: &Descriptor, elements: usize, aux: usize, count: u64) -> u64 {
    let [domain, first_tag, first, second_tag, second, max, _, _] = desc.2;
    let atom = |tag, value| match tag {
        0 => value,
        1 => {
            assert_eq!(desc.1[value as usize], ("count", 2));
            count
        }
        2 => match desc.1[value as usize].0 {
            "input" | "incoming" => elements as u64,
            "auxiliary" => aux as u64,
            name => unreachable!("unexpected row length port {name}"),
        },
        _ => unreachable!("invalid extent atom"),
    };
    if domain == 1 {
        return atom(first_tag, first);
    }
    let n = i128::from(atom(second_tag, second)) - i128::from(atom(first_tag, first))
        + i128::from(domain == 3);
    if (1..=i128::from(max)).contains(&n) {
        n as u64
    } else {
        0
    }
}

fn expected_work(desc: &Descriptor, n: u64) -> u64 {
    let pass = desc.2[6];
    let copies = desc.2[7];
    let bytes = n * desc.3;
    let fixed = 64 + 512 * 27 + 16 * desc.1.len() as u64 + pass;
    assert_eq!(desc.0.contract().fixed_work(), fixed);
    fixed + n * pass + 2 * (n + 1) * copies * bytes
}

fn normal(index: usize, (name, count, marker, aux_len, n): Case) {
    let desc = module(name);
    let (program, ports, _, width) = &desc;
    let packed = fs::read(fixture(&format!("case-{index}.input"))).unwrap();
    let values: Vec<_> = packed
        .chunks_exact(8)
        .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
        .collect();
    assert_eq!(packed.len(), values.len() * 8);
    let mut source = Row::for_port(
        row_tag(ports, |name| matches!(name, "input" | "incoming")),
        &values,
    );
    let mut auxiliary = Row::for_port(
        row_tag(ports, |name| name == "auxiliary"),
        &vec![1; aux_len],
    );
    let snapshot = (source.clone(), auxiliary.clone());
    let args = arguments(ports, &source, &auxiliary, count, marker);
    assert_eq!(
        (
            program.contract().format_version(),
            program.contract().work_policy_version()
        ),
        (5, 5)
    );
    assert_eq!(visits(&desc, values.len(), aux_len, count), n);
    let memory = ManagedMemoryBudget::new(MEMORY);
    let (req, check) = measured(|| program.requirements(&args).unwrap());
    assert_eq!((check.attempts, memory.used_bytes()), (0, 0));
    assert!(req.uses_heap);
    assert_eq!(req.work, expected_work(&desc, n));
    let exact = Limits {
        max_native_stack_bytes: req.native_stack_bytes,
    };
    let mut out = Some(Output::Scalar(NativeScalarValue::U64(91)));
    let mut lacking = Meter::new(req.work - 1).unwrap();
    let (r, check) =
        measured(|| program.invoke_into(&args, &mut lacking, &memory, exact, &mut out));
    assert!(matches!(r, Err(Error::Account(_))));
    assert_eq!(
        (check.attempts, lacking.used(), memory.used_bytes()),
        (0, 0, 0)
    );
    let mut meter = Meter::new(req.work).unwrap();
    let short_stack = Limits {
        max_native_stack_bytes: req.native_stack_bytes - 1,
    };
    let (r, check) =
        measured(|| program.invoke_into(&args, &mut meter, &memory, short_stack, &mut out));
    assert!(matches!(r, Err(Error::StackLimit { .. })));
    assert_eq!(
        (check.attempts, meter.used(), memory.used_bytes()),
        (0, 0, 0)
    );
    assert!(matches!(
        out,
        Some(Output::Scalar(NativeScalarValue::U64(91)))
    ));

    let (r, backing) = measured(|| {
        program
            .invoke_into(&args, &mut meter, &memory, exact, &mut out)
            .unwrap()
    });
    assert_eq!(
        (r.work_charged, r.native_stack_bytes, meter.used()),
        (req.work, req.native_stack_bytes, req.work)
    );
    assert_eq!((&source, &auxiliary), (&snapshot.0, &snapshot.1));
    drop(args);
    source.overwrite();
    auxiliary.overwrite();
    drop((source, auxiliary));
    let result = publication(&out);
    let capacity_bytes = result.bytes();
    assert_eq!(result.width, *width);
    if result.values.is_empty() {
        assert_eq!(capacity_bytes, 0);
    }
    assert_eq!(
        (backing.allocated - backing.freed, memory.used_bytes()),
        (capacity_bytes as usize, capacity_bytes)
    );
    let output: Vec<u8> = result.values.iter().flat_map(|v| v.to_le_bytes()).collect();
    fs::write(fixture(&format!("case-{index}.out")), output).unwrap();
    let (_, drop_backing) = measured(|| drop(out));
    assert_eq!(
        (drop_backing.freed, memory.used_bytes()),
        (capacity_bytes as usize, 0)
    );
    println!(
        "typed-call case={index} program={name} input_elements={} visits={n} count={count} marker={marker} auxiliary={aux_len} work={} debit={} stack={} result_elements={} element_capacity={} width={width} capacity_bytes={capacity_bytes} requirements_attempts=0 work_denial_attempts=0 stack_denial_attempts=0 allocation_attempts={} allocated={} freed={} retained_account={capacity_bytes} drop_freed={} final_account=0",
        values.len(),
        req.work,
        meter.used(),
        req.native_stack_bytes,
        result.values.len(),
        result.capacity,
        backing.attempts,
        backing.allocated,
        backing.freed,
        drop_backing.freed,
    );
}

struct FailedCall<'a> {
    label: &'static str,
    prior: &'a [Input<'a>],
    bad: &'a [Input<'a>],
    retry: &'a [Input<'a>],
    visits: u64,
    status: u64,
    origin: u64,
    headroom: Option<u64>,
    payload: u64,
    retry_values: &'a [u64],
}

fn failure(name: &str, desc: &Descriptor, f: FailedCall<'_>) {
    let (program, _, _, width) = desc;
    let memory = ManagedMemoryBudget::new(MEMORY);
    let infra = infrastructure(&memory);
    let work = |a| program.requirements(a).unwrap().work;
    let charge = work(f.bad);
    assert_eq!(charge, expected_work(desc, f.visits));
    let total = [f.prior, f.bad, f.retry]
        .into_iter()
        .try_fold(0u64, |sum, a| sum.checked_add(work(a)))
        .unwrap();
    let mut meter = Meter::new(total).unwrap();
    let exact = Limits {
        max_native_stack_bytes: program.contract().native_stack_bytes(),
    };
    let mut out = None;
    program
        .invoke_into(f.prior, &mut meter, &memory, exact, &mut out)
        .unwrap();
    let old = publication(&out);
    assert_eq!(memory.used_bytes(), old.bytes());
    let pressure = f.headroom.map(|bytes| {
        memory
            .reserve_capacity(MEMORY - old.bytes() - infra - bytes)
            .unwrap()
    });
    let before_work = meter.used();
    let before_memory = memory.used_bytes();
    let (err, backing) =
        measured(|| program.invoke_into(f.bad, &mut meter, &memory, exact, &mut out));
    assert_eq!(
        err,
        Err(Error::Native {
            status: f.status,
            origin: f.origin
        }),
        "{name}/{}",
        f.label
    );
    assert_eq!(backing.allocated, backing.freed);
    assert_eq!(backing.allocated as u64, infra + f.payload);
    assert_eq!(
        (memory.used_bytes(), meter.used() - before_work),
        (before_memory, charge)
    );
    assert_eq!(publication(&out), old);
    println!(
        "typed-failure program={name} case={} visits={} width={width} status={} origin={} debit={charge} infrastructure={infra} allocated={} freed={} account_before={before_memory} account_after={} prior_capacity_bytes={}",
        f.label,
        f.visits,
        f.status,
        f.origin,
        backing.allocated,
        backing.freed,
        memory.used_bytes(),
        old.bytes(),
    );
    drop(pressure);
    let (r, replacement) = measured(|| {
        program
            .invoke_into(f.retry, &mut meter, &memory, exact, &mut out)
            .unwrap()
    });
    let new = publication(&out);
    assert_eq!(new.values, f.retry_values);
    assert_eq!(
        replacement.allocated as u64 + old.bytes(),
        replacement.freed as u64 + new.bytes()
    );
    assert_eq!(
        (meter.used(), r.work_charged, memory.used_bytes()),
        (total, work(f.retry), new.bytes())
    );
    let (_, drop_backing) = measured(|| drop(out));
    assert_eq!(
        (drop_backing.freed, memory.used_bytes()),
        (new.bytes() as usize, 0)
    );
    println!(
        "typed-retry program={name} case={} work={} total_debit={total} width={width} capacity_bytes={} allocated={} freed={} drop_freed={} final_account=0",
        f.label,
        r.work_charged,
        new.bytes(),
        replacement.allocated,
        replacement.freed,
        drop_backing.freed,
    );
}

fn failures() {
    for (name, maximum, push, add) in [
        ("map16", u16::MAX as u64, MAP16_PUSH, MAP16_ADD),
        ("map32", u32::MAX as u64, MAP32_PUSH, MAP32_ADD),
        ("map64", u64::MAX, MAP64_PUSH, MAP64_ADD),
    ] {
        let desc = module(name);
        let tag = desc.1[0].1;
        let first = Row::for_port(tag, &[1, 2, 3]);
        let retry = Row::for_port(tag, &[4, 5, 6]);
        let width = desc.3;
        let overflow = [1, 2, maximum];
        for (label, values, status, origin, headroom, payload) in [
            ("first-allocation", &[4][..], ALLOCATION, push, Some(0), 0),
            (
                "later-growth",
                &[1, 2, 3, 4, 5][..],
                ALLOCATION,
                push,
                Some(4 * width),
                4 * width,
            ),
            ("late-arithmetic", &overflow[..], 1, add, None, 4 * width),
        ] {
            let bad = Row::for_port(tag, values);
            let snapshots = (first.clone(), bad.clone(), retry.clone());
            failure(
                name,
                &desc,
                FailedCall {
                    label,
                    prior: &[first.input()],
                    bad: &[bad.input()],
                    retry: &[retry.input()],
                    visits: values.len() as u64,
                    status,
                    origin,
                    headroom,
                    payload,
                    retry_values: &[5, 6, 7],
                },
            );
            assert_eq!(
                (&first, &bad, &retry),
                (&snapshots.0, &snapshots.1, &snapshots.2)
            );
        }
    }
    let range = module("range64");
    failure(
        "range64",
        &range,
        FailedCall {
            label: "inclusive-overflow",
            prior: &[Input::u64(2)],
            bad: &[Input::u64(u64::MAX)],
            retry: &[Input::u64(3)],
            visits: 0,
            status: INVALID,
            origin: RANGE64_RANGE,
            headroom: None,
            payload: 0,
            retry_values: &[0, 1, 2, 3],
        },
    );
}

fn preflight() {
    let (program, _, words, _) = module("range64");
    let memory = ManagedMemoryBudget::new(MEMORY);
    let prior = [Input::u64(2)];
    let good = program.requirements(&prior).unwrap().work;
    let mut meter = Meter::new(good).unwrap();
    let mut out = None;
    program
        .invoke_into(&prior, &mut meter, &memory, Limits::default(), &mut out)
        .unwrap();
    let previous = publication(&out);
    let maximum = words[5];
    let huge = [Input::u64(maximum - 1)];
    let (r, backing) = measured(|| program.requirements(&huge));
    assert_eq!(r, Err(Error::ResourceOverflow));
    assert_eq!(backing.attempts, 0);
    let (r, backing) =
        measured(|| program.invoke_into(&huge, &mut meter, &memory, Limits::default(), &mut out));
    assert_eq!(r, Err(Error::ResourceOverflow));
    assert_eq!(
        (backing.attempts, meter.used(), memory.used_bytes()),
        (0, good, previous.bytes())
    );

    let (multi, ports, words, _) = module("permuted");
    let source = words[2] as usize;
    let later = ports
        .iter()
        .position(|&(name, _)| name == "auxiliary")
        .unwrap();
    assert!(later > source);
    let data = Row::U32(vec![1, 2, 3]);
    let auxiliary = Row::U16(vec![1]);
    let mut args = arguments(ports, &data, &auxiliary, 0, true);
    args[later] = Input::u32_row(&[1]);
    let (r, backing) =
        measured(|| multi.invoke_into(&args, &mut meter, &memory, Limits::default(), &mut out));
    assert_eq!(
        r,
        Err(Error::ArgumentKind {
            index: later,
            expected: CompactPortKind::U16Row
        })
    );
    assert_eq!(
        (backing.attempts, meter.used(), memory.used_bytes()),
        (0, good, previous.bytes())
    );
    assert_eq!(publication(&out), previous);
    println!(
        "typed-preflight maximum={maximum} work_before={good} work_after={} allocations=0 retained_capacity_bytes={} later_auxiliary={later}",
        meter.used(),
        previous.bytes()
    );
    drop(out);
    assert_eq!(memory.used_bytes(), 0);
}

fn main() {
    for (i, &case) in CASES.iter().enumerate() {
        normal(i, case);
    }
    failures();
    preflight();
}
