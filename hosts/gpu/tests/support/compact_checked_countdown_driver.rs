use mech_core::ManagedMemoryBudget;
use mech_gpu::native_artifact::{
    CompactInput, CompactInvocationError as Error, CompactInvocationLimits, CompactOutput,
    LinkedCompactProgram, NativeWorkMeter,
};
mod compact_backing_probe;
use compact_backing_probe::{infrastructure, measured};
include!("compact_module_binding.rs");

fn receipt(
    program: &LinkedCompactProgram,
    args: &[CompactInput<'_>],
    visits: u64,
    payloads: &[(u64, u64)],
    witness: &[u64],
) -> u64 {
    let [loops, builders, exported, pass, allowance, rest @ ..] = witness else {
        unreachable!()
    };
    assert_eq!(*exported, u64::MAX);
    let shape = match payloads.len() {
        // Root plus one generator, with the one builder enclosed by the root.
        1 => (2, 1, 512 * (1 + 6 + 1 + 2 * (1 + 2) + 1)),
        // Root plus two nested generators, each owning its own builder.
        2 => (3, 2, 512 * (1 + 9 + 2 + 2 * (1 + 2 + 3) + 1 + 2)),
        _ => unreachable!(),
    };
    assert_eq!((*loops, *builders, *allowance), shape);
    let table = &rest[*loops as usize * 8..];
    assert_eq!(table.len(), *builders as usize * 4);
    let copies = table
        .chunks_exact(4)
        .map(|record| {
            let width = match record[2] {
                5 => 1,
                6 => 2,
                7 => 4,
                8 => 8,
                _ => unreachable!(),
            };
            record[3]
                * payloads
                    .iter()
                    .find(|(bytes, _)| *bytes == width)
                    .unwrap()
                    .1
        })
        .sum::<u64>();
    let wrapper = 64 + 27 * 512 + args.len() as u64 * 16;
    let fixed = wrapper + allowance + pass;
    assert_eq!(program.contract().fixed_work(), fixed);
    let expected = fixed + visits * pass + (visits + 1) * 2 * copies;
    let (needed, observations) = measured(|| program.requirements(args).unwrap());
    assert_eq!(observations.attempts, 0);
    assert!(needed.uses_heap);
    assert_eq!(needed.work, expected);
    println!(
        "countdown-receipt visits={visits} pass={pass} metadata={allowance} copies_bytes={copies} debit={expected}"
    );
    expected
}

fn scalar(output: &Option<CompactOutput>, expected: u64) {
    let Some(CompactOutput::Scalar(value)) = output else {
        panic!("expected scalar publication")
    };
    assert_eq!(value.to_bits(), expected);
}

fn normal(
    program: LinkedCompactProgram,
    name: &str,
    args: &[CompactInput<'_>],
    expected: u64,
    visits: u64,
    payloads: &[(u64, u64)],
    words: &[u64],
) {
    let need = receipt(&program, args, visits, payloads, words);
    let account = ManagedMemoryBudget::new(8 * 1024 * 1024);
    let mut output = None;
    let mut short = NativeWorkMeter::new(need - 1).unwrap();
    let (error, backing) = measured(|| {
        program.invoke_into(
            args,
            &mut short,
            &account,
            CompactInvocationLimits::default(),
            &mut output,
        )
    });
    assert!(matches!(error, Err(Error::Account(_))));
    assert_eq!(
        (short.used(), account.used_bytes(), backing.attempts),
        (0, 0, 0)
    );
    assert!(output.is_none());
    println!(
        "countdown-short program={name} offered={} debit=0 published=false entered=false",
        need - 1
    );

    let mut meter = NativeWorkMeter::new(need).unwrap();
    let (result, backing) = measured(|| {
        program.invoke_into(
            args,
            &mut meter,
            &account,
            CompactInvocationLimits::default(),
            &mut output,
        )
    });
    assert_eq!(result.unwrap().work_charged, need);
    scalar(&output, expected);
    assert_eq!((meter.used(), account.used_bytes()), (need, 0));
    assert_eq!(backing.allocated, backing.freed);
    println!(
        "countdown-success program={name} expected={expected} debit={need} allocated={} freed={} retained=0",
        backing.allocated, backing.freed
    );
}

fn preflight_overflow(program: LinkedCompactProgram, args: &[CompactInput<'_>]) {
    let account = ManagedMemoryBudget::new(1024 * 1024);
    let mut meter = NativeWorkMeter::new(u64::MAX).unwrap();
    let mut output = None;
    assert_eq!(program.requirements(args), Err(Error::ResourceOverflow));
    let (result, backing) = measured(|| {
        program.invoke_into(args, &mut meter, &account, Default::default(), &mut output)
    });
    assert_eq!(result, Err(Error::ResourceOverflow));
    assert_eq!(
        (meter.used(), account.used_bytes(), backing.attempts),
        (0, 0, 0)
    );
    assert!(output.is_none());
    println!(
        "countdown-overflow rank={} debit=0 published=false entered=false",
        u64::MAX
    );
}

fn arithmetic_underflow(
    program: LinkedCompactProgram,
    args: &[CompactInput<'_>],
    site: u64,
    visits: u64,
    payload: u64,
    words: &[u64],
) {
    let needed = receipt(&program, args, visits, &[(2, payload)], words);
    let account = ManagedMemoryBudget::new(1024 * 1024);
    let mut meter = NativeWorkMeter::new(needed).unwrap();
    let mut output = None;
    let (result, backing) = measured(|| {
        program.invoke_into(args, &mut meter, &account, Default::default(), &mut output)
    });
    assert_eq!(
        result,
        Err(Error::Native {
            status: 1,
            origin: site
        })
    );
    assert_eq!((meter.used(), account.used_bytes()), (needed, 0));
    assert_eq!(backing.allocated, backing.freed);
    assert!(output.is_none());
    println!(
        "countdown-underflow status=1 origin={site} debit={needed} allocated={} freed={} published=false entered=true",
        backing.allocated, backing.freed
    );
}

fn later_denial(
    program: LinkedCompactProgram,
    args: &[CompactInput<'_>],
    site: u64,
    words: &[u64],
) {
    let prior = bind!(mech_compact_map64_v1);
    let before = [CompactInput::u64_row(&[6, 8])];
    let first = prior.requirements(&before).unwrap().work;
    let need = receipt(&program, args, 30, &[(8, 40)], words);
    let account = ManagedMemoryBudget::new(1024 * 1024);
    let infra = infrastructure(&account);
    let mut meter = NativeWorkMeter::new(first + 2 * need).unwrap();
    let mut output = None;
    prior
        .invoke_into(
            &before,
            &mut meter,
            &account,
            Default::default(),
            &mut output,
        )
        .unwrap();
    let map = |output: &Option<CompactOutput>| {
        let Some(CompactOutput::U64Row(row)) = output else {
            panic!("expected the prior row")
        };
        assert_eq!(row.as_slice(), &[7, 9]);
        (row.capacity() * 8) as u64
    };
    let previous = map(&output);
    assert_eq!(account.used_bytes(), previous);
    let pressure = account
        .reserve_capacity(account.limit_bytes() - previous - infra - 32)
        .unwrap();
    let charged = account.used_bytes();
    let (failed, backing) = measured(|| {
        program.invoke_into(args, &mut meter, &account, Default::default(), &mut output)
    });
    assert_eq!(
        failed,
        Err(Error::Native {
            status: 0x19402,
            origin: site
        })
    );
    assert_eq!(backing.allocated, backing.freed);
    // Five 32-byte backings and only 32 bytes of available payload show
    // that the first four Tail activations had retired their private rows.
    assert_eq!(backing.allocated as u64, infra + 5 * 32);
    assert_eq!(account.used_bytes(), charged);
    assert_eq!(map(&output), previous);
    assert_eq!(meter.used(), first + need);
    drop(pressure);
    assert_eq!(account.used_bytes(), previous);
    let (retried, retry) = measured(|| {
        program.invoke_into(args, &mut meter, &account, Default::default(), &mut output)
    });
    assert_eq!(retried.unwrap().work_charged, need);
    scalar(&output, 25);
    assert_eq!((meter.used(), account.used_bytes()), (first + 2 * need, 0));
    assert_eq!(retry.allocated + previous as usize, retry.freed);
    println!(
        "countdown-late-denial status=103426 origin={site} debit={need} payload_headroom=32 prior_capacity={previous} allocated={} freed={} retry_debit={need} retry_allocated={} retry_freed={} retained=0",
        backing.allocated, backing.freed, retry.allocated, retry.freed
    );
}

#[allow(
    dead_code,
    reason = "the retained v7 objects predate the later-addition witness"
)]
fn later_addition_overflow(
    program: LinkedCompactProgram,
    bad: &[CompactInput<'_>],
    good: &[CompactInput<'_>],
    site: u64,
    words: &[u64],
) {
    let prior = bind!(mech_compact_map64_v1);
    let seed = [CompactInput::u64_row(&[6, 8])];
    let account = ManagedMemoryBudget::new(1024 * 1024);
    let infra = infrastructure(&account);
    let first = prior.requirements(&seed).unwrap().work;
    let denied = receipt(&program, bad, 4, &[(8, 8)], words);
    let retry = receipt(&program, good, 6, &[(8, 16)], words);
    let mut meter = NativeWorkMeter::new(first + denied + retry).unwrap();
    let mut output = None;
    prior
        .invoke_into(&seed, &mut meter, &account, Default::default(), &mut output)
        .unwrap();
    let prior_charge = account.used_bytes();
    assert!(prior_charge > 0);
    let (result, backing) = measured(|| {
        program.invoke_into(bad, &mut meter, &account, Default::default(), &mut output)
    });
    assert_eq!(
        result,
        Err(Error::Native {
            status: 1,
            origin: site
        })
    );
    assert_eq!(meter.used(), first + denied);
    assert_eq!(account.used_bytes(), prior_charge);
    let Some(CompactOutput::U64Row(row)) = &output else {
        panic!("expected prior row")
    };
    assert_eq!(row.as_slice(), &[7, 9]);
    assert_eq!((row.capacity() * 8) as u64, prior_charge);
    assert_eq!(backing.allocated as u64, infra + 2 * 32);
    assert_eq!(backing.allocated, backing.freed);
    let (result, recovered) = measured(|| {
        program.invoke_into(good, &mut meter, &account, Default::default(), &mut output)
    });
    assert_eq!(result.unwrap().work_charged, retry);
    scalar(&output, 5);
    assert_eq!(
        (meter.used(), account.used_bytes()),
        (first + denied + retry, 0)
    );
    assert_eq!(recovered.allocated + prior_charge as usize, recovered.freed);
    println!(
        "countdown-late-addition status=1 origin={site} debit={denied} allocated={} freed={} preserved_charge={prior_charge} retry_debit={retry} retained=0",
        backing.allocated, backing.freed
    );
}

fn main() {
    linked_cases();
}
