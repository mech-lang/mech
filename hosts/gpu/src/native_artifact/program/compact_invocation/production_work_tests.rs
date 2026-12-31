use super::super::tests::{ENTERED, production_byte_probe};
use super::{super::*, *};
use crate::native_artifact::{
    NativeWorkMeter,
    compact_runtime::{backing_probe::measured, invocation_abi},
    identity::host_target_tag,
};
use core::cell::Cell;
use mech_core::ManagedMemoryBudget;

pub(in crate::native_artifact::program::compact_invocation) const ROW: [u64; 7] =
    [5, 0, 1, 1, 0, u64::MAX, 0];

fn set(bytes: &mut [u8], at: usize, value: u64) {
    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
}

pub(in crate::native_artifact::program::compact_invocation) fn encoding(
    dag: &WorkDag,
    root: Expr,
    selected_fixed: u64,
    inputs: &[[u64; 7]],
    output: [u64; 7],
) -> Vec<u8> {
    let heap = output[0] == 5;
    let (fixed, records) = dag
        .encode(root, selected_fixed, inputs.len() as u64, heap)
        .unwrap();
    let mut bytes = super::super::tests::encoding(inputs, output, u64::from(heap));
    bytes[..8].copy_from_slice(contract::MAGIC_V9);
    set(&mut bytes, 8, 9);
    set(&mut bytes, 64, 9);
    set(&mut bytes, 112, fixed);
    bytes[24..56].copy_from_slice(&invocation_abi::fingerprint(host_target_tag().unwrap(), 9));
    bytes.splice(HEADER..HEADER, records);
    bytes
}

// Exercise the real input-dependent cache extent independently of its maximum
// plus a separate whole-call rebase term.
#[test]
fn typed_lengths_minimum_and_slide_bound_evaluate_without_allocation() {
    let mut dag = WorkDag::default();
    let length = dag.row_length(0, CompactPortKind::U32Row).unwrap();
    let slide = dag
        .with_constant(Op::SaturatingSubtract, length, 1)
        .unwrap();
    let rebases = dag.with_constant(Op::FloorDivide, slide, 32_768).unwrap();
    let table_bytes = dag.constant(524_288);
    let rebase_work = dag.binary(Op::Multiply, rebases, table_bytes).unwrap();
    let length_cap = dag.constant(6000);
    let length_capped = dag.binary(Op::Minimum, length, length_cap).unwrap();
    let per_byte = dag.constant(257);
    let small_cache = dag.binary(Op::Multiply, length_capped, per_byte).unwrap();
    let cache_cap = dag.constant(1_500_513);
    let cache = dag.binary(Op::Minimum, small_cache, cache_cap).unwrap();
    let width = dag.constant(4);
    let cache_bytes = dag.binary(Op::Multiply, cache, width).unwrap();
    let work = dag.binary(Op::Add, cache_bytes, rebase_work).unwrap();
    let mut input = ROW;
    input[0] = CompactPortKind::U32Row as u64;
    let bytes = encoding(&dag, work, 17, &[input], ROW);
    let (parsed, allocation) = measured(|| CompactContract::parse(&bytes));
    assert_eq!(allocation.attempts, 0);
    let contract = parsed.unwrap();
    let recorded = contract.production_work().unwrap();
    for (n, cache, rebases) in [
        (0, 0, 0),
        (8, 2056, 0),
        (5838, 1_500_366, 0),
        (5839, 1_500_513, 0),
        (6000, 1_500_513, 0),
        (32_768, 1_500_513, 0),
        (32_769, 1_500_513, 1),
    ] {
        let (actual, allocation) = measured(|| {
            recorded.evaluate(|port| {
                assert_eq!(port, 0);
                n
            })
        });
        assert_eq!(actual, Some(4 * cache + 524_288 * rebases));
        assert_eq!(allocation.attempts, 0);
    }

    let args = [CompactInput::u32_row(&[0; 8])];
    assert_eq!(
        recorded.required(contract.fixed_work(), &args),
        Some(contract.fixed_work() + 8224)
    );
    let increased = encoding(&dag, work, 26, &[input], ROW);
    let increased = CompactContract::parse(&increased).unwrap();
    assert_eq!(
        increased
            .production_work()
            .unwrap()
            .required(increased.fixed_work(), &args),
        recorded.required(contract.fixed_work() + 9, &args),
    );
}

#[test]
fn dominated_work_branches_fit_the_node_limit_and_preserve_overflow_refusal() {
    let mut dag = WorkDag::default();
    let length = dag.row_length(0, CompactPortKind::U8).unwrap();
    let surcharge = MAX_NODES as u64 + 1;
    let charge = dag.constant(surcharge);
    let total = dag.binary(Op::Add, length, charge).unwrap();
    let mut root = dag.binary(Op::Maximum, total, length).unwrap();
    for bound in 1..=MAX_NODES {
        let smaller = dag.constant(bound as u64);
        root = dag.binary(Op::Maximum, root, smaller).unwrap();
    }
    let bytes = encoding(&dag, root, 17, &[ROW], ROW);
    let contract = CompactContract::parse(&bytes).unwrap();
    assert_eq!(word(&bytes, HEADER), 3);
    let work = contract.production_work().unwrap();
    assert_eq!(work.evaluate(|_| 0), Some(surcharge));
    assert_eq!(work.evaluate(|_| u64::MAX - surcharge), Some(u64::MAX));
    assert_eq!(work.evaluate(|_| u64::MAX - surcharge + 1), None);

    let mut irreducible = length;
    for _ in 0..MAX_NODES {
        irreducible = dag.with_constant(Op::FloorDivide, irreducible, 2).unwrap();
    }
    assert!(dag.encode(irreducible, 17, 1, true).is_none());
}

#[test]
fn shared_work_offsets_compact_without_hiding_a_distinct_input_or_overflow() {
    let mut dag = WorkDag::default();
    let input = dag.row_length(0, CompactPortKind::U8).unwrap();
    let prefix = dag.row_length(1, CompactPortKind::U8).unwrap();
    let one = dag.constant(1);
    let mut root = input;
    for _ in 0..MAX_NODES {
        let next = dag.binary(Op::Add, one, root).unwrap();
        let longer = dag.binary(Op::Add, next, one).unwrap();
        root = dag.binary(Op::Maximum, longer, next).unwrap();
    }
    let offset = 2 * MAX_NODES as u64;
    let with_prefix = dag.binary(Op::Maximum, prefix, root).unwrap();
    let mut prefix_port = ROW;
    prefix_port[1] = 6;
    let bytes = encoding(&dag, with_prefix, 17, &[ROW, prefix_port], ROW);
    assert_eq!(word(&bytes, HEADER), 5);
    let contract = CompactContract::parse(&bytes).unwrap();
    let work = contract.production_work().unwrap();
    assert_eq!(work.evaluate(|i| [7, 11][i]), Some(offset + 7));
    assert_eq!(work.evaluate(|i| [7, offset + 9][i]), Some(offset + 9));
    assert_eq!(work.evaluate(|_| u64::MAX - offset), Some(u64::MAX));
    assert_eq!(work.evaluate(|_| u64::MAX - offset + 1), None);

    let limit = dag.constant(u64::MAX);
    let excess = dag.binary(Op::Add, root, limit).unwrap();
    let bytes = encoding(&dag, excess, 17, &[ROW], ROW);
    let contract = CompactContract::parse(&bytes).unwrap();
    assert_eq!(contract.production_work().unwrap().evaluate(|_| 0), None);
}

#[test]
fn malformed_nodes_and_metadata_fail_parsing() {
    let mut dag = WorkDag::default();
    let len = dag.row_length(0, CompactPortKind::U8).unwrap();
    let minimum = dag.constant(3);
    let branch = dag.binary(Op::Maximum, len, minimum).unwrap();
    let root = dag.with_constant(Op::FloorDivide, branch, 2).unwrap();
    let bytes = encoding(&dag, root, 7, &[ROW], ROW);
    assert!(CompactContract::parse(&bytes).is_ok());
    for (offset, value) in [
        (112, 7), // understatement of fixed work
        (HEADER, MAX_NODES as u64 + 1),
        (HEADER + 8, 1),     // non-final root
        (HEADER + 16, 0),    // missing selected fixed work
        (DAG_HEADER, 99),    // unknown node
        (DAG_HEADER + 8, 1), // missing public row
        (DAG_HEADER + 16, CompactPortKind::U16Row as u64),
        (DAG_HEADER + NODE_BYTES + 16, 1),     // constant arity
        (DAG_HEADER + 2 * NODE_BYTES + 8, 2),  // self-reference
        (DAG_HEADER + 2 * NODE_BYTES + 8, 3),  // forward reference
        (DAG_HEADER + 2 * NODE_BYTES + 8, 1),  // unused length record
        (DAG_HEADER + 3 * NODE_BYTES + 16, 0), // zero divisor
    ] {
        let mut invalid = bytes.clone();
        set(&mut invalid, offset, value);
        assert_eq!(
            CompactContract::parse(&invalid).err(),
            Some(CompactLinkError::Contract),
            "changed word {offset}"
        );
    }
    assert!(CompactContract::parse(&bytes[..bytes.len() - 1]).is_err());
    assert_ne!(contract::digest(&bytes, 9), contract::digest(&bytes, 8));
}

#[test]
fn dynamic_work_and_heap_denial_preserve_the_prior_output_and_allow_retry() {
    let mut dag = WorkDag::default();
    let len = dag.row_length(0, CompactPortKind::U8).unwrap();
    let coefficient = dag.constant(19);
    let root = dag.binary(Op::Multiply, len, coefficient).unwrap();
    let bytes = encoding(&dag, root, 13, &[[5, 0, 1, 1, 1, 1, 0]], ROW);
    let program = LinkedCompactProgram {
        contract: CompactContract::parse(Box::leak(bytes.into_boxed_slice())).unwrap(),
        entry: production_byte_probe,
        capacity_aware: false,
        byte_work: None,
        terminal: None,
        last_byte_work: Default::default(),
    };
    let memory = ManagedMemoryBudget::new(256 * 1024);
    let first = [CompactInput::bytes(&[31])];
    let second = [CompactInput::bytes(&[72])];
    let required = program.requirements(&first).unwrap().work;
    let mut output = None;
    let mut full = NativeWorkMeter::new(required * 3).unwrap();
    let mut short = NativeWorkMeter::new(required - 1).unwrap();
    let call = |inputs, meter: &mut _, memory: &_, output: &mut _| {
        program.invoke_into(inputs, meter, memory, Default::default(), output)
    };
    let saved = |output: &Option<CompactOutput>, expected| {
        let Some(CompactOutput::Bytes(bytes)) = output else {
            panic!("missing previous row");
        };
        assert_eq!(bytes.as_slice(), &[expected]);
    };

    ENTERED.with(|count| count.set(0));
    assert_eq!(
        call(&first, &mut full, &memory, &mut output)
            .unwrap()
            .work_charged,
        required
    );
    assert!(matches!(
        call(&second, &mut short, &memory, &mut output),
        Err(CompactInvocationError::Account(_))
    ));
    assert_eq!((short.used(), ENTERED.with(Cell::get)), (0, 1));
    saved(&output, 31);
    let denied = memory.with_limits(memory.used_bytes(), u64::MAX);
    assert!(call(&second, &mut full, &denied, &mut output).is_err());
    saved(&output, 31);
    assert_eq!(
        call(&second, &mut full, &memory, &mut output)
            .unwrap()
            .work_charged,
        required
    );
    saved(&output, 72);
    assert_eq!(full.used(), required * 3);
    drop(output);
    assert_eq!(memory.used_bytes(), 0);
}

#[test]
fn remembered_byte_work_checks_both_lengths_and_is_optional_under_contention() {
    let mut dag = WorkDag::default();
    let data = dag.row_length(0, CompactPortKind::U8).unwrap();
    let prefix = dag.row_length(1, CompactPortKind::U8).unwrap();
    let data = dag.with_constant(Op::FloorDivide, data, 2).unwrap();
    let multiplier = dag.constant(u64::MAX);
    let prefix = dag.binary(Op::Multiply, prefix, multiplier).unwrap();
    let root = dag.binary(Op::Add, data, prefix).unwrap();
    let mut second = ROW;
    second[1] = 6;
    let bytes = encoding(&dag, root, 13, &[ROW, second], ROW);
    let program = LinkedCompactProgram {
        contract: CompactContract::parse(Box::leak(bytes.into_boxed_slice())).unwrap(),
        entry: production_byte_probe,
        capacity_aware: true,
        byte_work: None,
        terminal: None,
        last_byte_work: Default::default(),
    };
    let args = |data, prefix| [CompactInput::bytes(data), CompactInput::bytes(prefix)];
    let fixed = program.contract.fixed_work();
    for (data, prefix, expected) in [
        (&[31, 48][..], &[][..], Ok(fixed + 1)),
        (&[77, 82][..], &[][..], Ok(fixed + 1)),
        (&[77, 82][..], &[9][..], Err(CompactInvocationError::ResourceOverflow)),
        (&[77, 82, 91, 9][..], &[][..], Ok(fixed + 2)),
    ] {
        let result = program.requirements(&args(data, prefix)).map(|r| r.work);
        assert_eq!(result, expected);
    }

    let held = program.last_byte_work.lock().unwrap();
    assert_eq!(*held, Some(([4, 0], fixed + 2)));
    // Rebinding must neither inherit a prior value nor share its lock.
    let fresh = program.fresh_instance();
    assert_eq!(*fresh.last_byte_work.try_lock().unwrap(), None);
    let request = args(&[4; 8], &[]);
    assert_eq!(fresh.requirements(&request).unwrap().work, fixed + 4);
    assert_eq!(*fresh.last_byte_work.lock().unwrap(), Some(([8, 0], fixed + 4)));
    assert_eq!(*held, Some(([4, 0], fixed + 2)));
    let distinct = program.requirements(&args(&[4; 8], &[])).unwrap();
    assert_eq!(distinct.work, fixed + 4);
}

#[test]
fn arithmetic_overflow_refuses_before_entry_and_debit() {
    let mut dag = WorkDag::default();
    let len = dag.row_length(0, CompactPortKind::U8).unwrap();
    let coefficient = dag.constant(u64::MAX);
    let root = dag.binary(Op::Multiply, len, coefficient).unwrap();
    let bytes = encoding(&dag, root, 13, &[ROW], ROW);
    let program = LinkedCompactProgram {
        contract: CompactContract::parse(Box::leak(bytes.into_boxed_slice())).unwrap(),
        entry: production_byte_probe,
        capacity_aware: false,
        byte_work: None,
        terminal: None,
        last_byte_work: Default::default(),
    };
    let memory = ManagedMemoryBudget::new(1024);
    let mut meter = NativeWorkMeter::new(u64::MAX).unwrap();
    let mut output = None;
    ENTERED.with(|count| count.set(0));
    for bytes in [&[7][..], &[7, 8][..]] {
        let input = [CompactInput::bytes(bytes)];
        assert_eq!(
            program.invoke_into(&input, &mut meter, &memory, Default::default(), &mut output),
            Err(CompactInvocationError::ResourceOverflow)
        );
    }
    assert_eq!(meter.used(), 0);
    assert_eq!(ENTERED.with(Cell::get), 0);
    assert_eq!(memory.used_bytes(), 0);
}
