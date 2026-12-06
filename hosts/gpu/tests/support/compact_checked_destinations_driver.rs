use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactInput as Input, CompactInvocationError as Error, CompactInvocationLimits as Limits,
    CompactOutput as Output, LinkedCompactProgram as Program, NativeCompactModule,
    NativeScalarValue, NativeWorkMeter as Meter, compact_runtime::ALLOCATION,
};
mod compact_backing_probe;
use compact_backing_probe::{infrastructure, measured};
const BUDGET: u64 = 8 * 1024 * 1024;
macro_rules! bind {
    ($s:ident) => {{
        unsafe extern "C" { static $s: NativeCompactModule; }
        // SAFETY: the test links this exact compiler-emitted module and adapter for the life of the process.
        unsafe { Program::from_compiled_module(&$s) }.unwrap()
    }};
}
fn module(name: &str) -> (Program, &'static [u8], [u64; 8]) {
    match name {
        "stored" => (bind!(mech_compact_stored_v1), STORED_PORTS, STORED_WORDS),
        "frame" => (bind!(mech_compact_frame_v1), FRAME_PORTS, FRAME_WORDS),
        "plain" => (bind!(mech_compact_plain_v1), PLAIN_PORTS, PLAIN_WORDS),
        "epilogue" => (
            bind!(mech_compact_epilogue_v1),
            EPILOGUE_PORTS,
            EPILOGUE_WORDS,
        ),
        "multi" => (bind!(mech_compact_multi_v1), MULTI_PORTS, MULTI_WORDS),
        "permuted" => (
            bind!(mech_compact_permuted_v1),
            PERMUTED_PORTS,
            PERMUTED_WORDS,
        ),
        "reordered" => (
            bind!(mech_compact_reordered_v1),
            REORDERED_PORTS,
            REORDERED_WORDS,
        ),
        "division" => (
            bind!(mech_compact_division_v1),
            DIVISION_PORTS,
            DIVISION_WORDS,
        ),
        _ => unreachable!(),
    }
}
fn data(n: usize) -> Vec<u8> {
    (0..n).map(|i| ((i + 3) & 255) as u8).collect()
}
fn args<'a>(
    ports: &[u8],
    data: &'a [u8],
    prefix: &'a [u8],
    extra: &'a [u8],
    marker: bool,
) -> Vec<Input<'a>> {
    ports
        .iter()
        .map(|&v| match v {
            0 => Input::bytes(data),
            1 => Input::bytes(prefix),
            2 => Input::bytes(extra),
            3 => Input::bool(marker),
            _ => unreachable!(),
        })
        .collect()
}
fn bytes(out: &Option<Output>) -> &mech_gpu::native_artifact::CompactOwnedBytes {
    match out {
        Some(Output::Bytes(v)) => v,
        _ => panic!("expected owned byte output"),
    }
}
fn write(file: &str, output: &Option<Output>) {
    std::fs::write(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file),
        bytes(output).as_slice(),
    )
    .unwrap();
}
fn run_case(index: usize, (name, n, kind, enabled, aux): (&str, usize, &str, bool, usize)) {
    let (p, ports, words) = module(name);
    let m = ManagedMemoryBudget::new(BUDGET);
    let mut input = data(n);
    let extra = vec![42; aux];
    let prefix: &[u8] = match kind {
        "generic" => &[9, 8],
        "empty" => &[],
        "external" => &[17, 34, 51],
        "part" => &input[..3],
        "same" => &input,
        "one" => &[1],
        _ => unreachable!(),
    };
    let before_data = input.clone();
    let before_prefix = prefix.to_vec();
    let before_extra = extra.clone();
    let a = args(ports, &input, prefix, &extra, enabled);
    let (req, checks) = measured(|| p.requirements(&a).unwrap());
    assert_eq!(checks.attempts, 0);
    let [_, _, k, b, g, f, cp, cs] = words;
    let n64 = n as u64;
    let t = (n64 / k + u64::from(n64 % k != 0)).max(1);
    let l = prefix.len() as u64 + n64 + b + g * t;
    let expected = p.contract().fixed_work() + t * f + 2 * (t + 1) * (cp * l + cs * n64.min(k));
    assert_eq!(req.work, expected);
    let exact = Limits {
        max_native_stack_bytes: req.native_stack_bytes,
    };
    let mut out = Some(Output::Scalar(NativeScalarValue::U64(91)));
    let mut short = Meter::new(req.work - 1).unwrap();
    let (result, probe) = measured(|| p.invoke_into(&a, &mut short, &m, exact, &mut out));
    assert!(matches!(result, Err(Error::Account(_))));
    assert_eq!((probe.attempts, short.used()), (0, 0));
    let mut meter = Meter::new(req.work).unwrap();
    let (result, probe) = measured(|| {
        p.invoke_into(
            &a,
            &mut meter,
            &m,
            Limits {
                max_native_stack_bytes: req.native_stack_bytes - 1,
            },
            &mut out,
        )
    });
    assert!(matches!(result, Err(Error::StackLimit { .. })));
    assert_eq!((probe.attempts, meter.used()), (0, 0));
    let mut wrong = args(ports, &input, prefix, &extra, enabled);
    wrong[words[0] as usize] = Input::u64(1);
    let (result, probe) = measured(|| p.invoke_into(&wrong, &mut meter, &m, exact, &mut out));
    assert!(matches!(result, Err(Error::ArgumentKind { .. })));
    assert_eq!((probe.attempts, m.used_bytes(), meter.used()), (0, 0, 0));
    assert!(matches!(
        out,
        Some(Output::Scalar(NativeScalarValue::U64(91)))
    ));
    let (r, used) = measured(|| p.invoke_into(&a, &mut meter, &m, exact, &mut out).unwrap());
    assert_eq!((r.work_charged, meter.used()), (req.work, req.work));
    assert_eq!(input, before_data);
    assert_eq!(prefix, before_prefix);
    assert_eq!(extra, before_extra);
    let cap = bytes(&out).capacity() as u64;
    assert_eq!(m.used_bytes(), cap);
    assert_eq!(used.allocated - used.freed, cap as usize);
    drop(wrong);
    drop(a);
    input.fill(0);
    drop(input);
    drop(extra);
    write(&format!("case-{index}.out"), &out);
    let (_, release) = measured(|| drop(out.take()));
    assert_eq!((release.freed, m.used_bytes()), (cap as usize, 0));
    println!(
        "destination-call case={index} program={name} n={n} p={} auxiliary={aux} enabled={enabled} work={} debit={} stack={} attempts={} allocated={} freed={} capacity={cap} drop_freed={} final_account=0",
        before_prefix.len(),
        req.work,
        meter.used(),
        req.native_stack_bytes,
        used.attempts,
        used.allocated,
        used.freed,
        release.freed
    );
}

fn failure(name: &str) {
    let (p, ports, _) = module(name);
    let stored = name == "stored";
    let account = ManagedMemoryBudget::new(BUDGET);
    let infra = infrastructure(&account);
    let payload = data(if stored { 65_536 } else { 8 });
    let good: &[u8] = if stored { &[17, 34, 51] } else { &[1] };
    let bad: &[u8] = if stored { good } else { &[0] };
    let snapshot = payload.clone();
    let loans = (good.to_vec(), bad.to_vec());
    let prior = args(ports, &payload[..1], good, &[], false);
    let denied = args(ports, &payload, bad, &[], false);
    let retry = args(ports, &payload, good, &[], false);
    let allowance = [&prior, &denied, &retry]
        .into_iter()
        .try_fold(0u64, |s, a| s.checked_add(p.requirements(a).unwrap().work))
        .unwrap();
    let mut meter = Meter::new(allowance).unwrap();
    let limit = Limits {
        max_native_stack_bytes: p.contract().native_stack_bytes(),
    };
    let mut out = None;
    p.invoke_into(&prior, &mut meter, &account, limit, &mut out)
        .unwrap();
    let previous = bytes(&out).as_slice().to_vec();
    let cap = bytes(&out).capacity();
    let pressure = stored.then(|| {
        account
            .reserve_capacity(BUDGET - account.used_bytes() - infra)
            .unwrap()
    });
    let before = account.used_bytes();
    let work = meter.used();
    let charge = p.requirements(&denied).unwrap().work;
    let (r, alloc) = measured(|| p.invoke_into(&denied, &mut meter, &account, limit, &mut out));
    let (status, origin) = if stored {
        (ALLOCATION, STORED_ORIGIN)
    } else {
        (1, DIVISION_ORIGIN)
    };
    assert_eq!(r, Err(Error::Native { status, origin }));
    if stored {
        assert_eq!(alloc.allocated as u64, infra);
    } else {
        assert!(alloc.allocated as u64 > infra);
    }
    assert_eq!(alloc.allocated, alloc.freed);
    assert_eq!(meter.used() - work, charge);
    assert_eq!(bytes(&out).as_slice(), previous);
    assert_eq!(bytes(&out).capacity(), cap);
    assert_eq!(account.used_bytes(), before);
    assert_eq!(payload, snapshot);
    assert_eq!(good, loans.0);
    assert_eq!(bad, loans.1);
    println!(
        "destination-denial program={name} n={} status={status} origin={origin} work={charge} debit={} infrastructure={infra} attempts={} allocated={} freed={} account_before={before} account_after={} previous_capacity={cap}",
        payload.len(),
        meter.used() - work,
        alloc.attempts,
        alloc.allocated,
        alloc.freed,
        account.used_bytes()
    );
    drop(pressure);
    p.invoke_into(&retry, &mut meter, &account, limit, &mut out)
        .unwrap();
    assert_eq!(meter.used(), allowance);
    assert_eq!(bytes(&out).capacity() as u64, account.used_bytes());
    write(&format!("retry-{name}.out"), &out);
    drop(out);
    assert_eq!(account.used_bytes(), 0);
    println!("destination-retry program={name} total_debit={allowance} final_account=0");
}
fn main() {
    for (i, &case) in CASES.iter().enumerate() {
        run_case(i, case);
    }
    failure("stored");
    failure("division");
}
