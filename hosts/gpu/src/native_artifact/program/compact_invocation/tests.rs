use super::{
    binding::AdapterEntry,
    contract::{self, digest},
    *,
};
use crate::native_artifact::{
    NativeWorkMeter,
    compact_runtime::{Heap, NativeStatus, Owner, mech_compact_allocate},
    identity::host_target_tag,
};
use core::{cell::Cell, ffi::c_void};
use mech_core::ManagedMemoryBudget;

pub(super) fn encoding(inputs: &[[u64; 7]], output: [u64; 7], appends: u64) -> Vec<u8> {
    let target = host_target_tag().unwrap();
    let mut b = Vec::new();
    b.extend(contract::MAGIC);
    b.extend(1u64.to_le_bytes());
    b.extend(target);
    b.extend(crate::native_artifact::compact_runtime::invocation_abi::fingerprint(target, 1));
    let width = |v: u64| if (5..=8).contains(&v) { 6 } else { 1 };
    for v in [
        1,
        1,
        (appends != 0 || output[0] == 5) as u64,
        inputs.len() as u64,
        inputs.iter().map(|p| width(p[0])).sum(),
        width(output[0]),
        64,
        15000,
        appends,
        24,
    ] {
        b.extend(v.to_le_bytes());
    }
    for port in inputs.iter().chain([&output]) {
        for word in port {
            b.extend(word.to_le_bytes())
        }
    }
    b
}
const BOOL: [u64; 7] = [1, 0, 0, 0, 0, 0, 0];
const ROW: [u64; 7] = [5, 0, 1, 1, 0, u64::MAX, 0];
thread_local! { pub(super) static ENTERED:Cell<usize>=const{Cell::new(0)}; }
pub(super) unsafe extern "C" fn production_byte_probe(
    heap: *mut c_void,
    input: *const CompactInput<'static>,
    out: *mut u64,
) -> NativeStatus {
    ENTERED.with(|count| count.set(count.get() + 1));
    // SAFETY: this test stub receives the invocation's bounded heap, validated
    // one-byte input and six-word temporary output.
    let status = unsafe { mech_compact_allocate(heap.cast::<Heap>(), 1, 1, 1, 0, out) };
    if status == 0 {
        unsafe {
            let byte = *((*input).payload[0] as *const u8);
            (out.read() as *mut u8).write(byte);
            out.add(1).write(1);
            out.add(4).write(1);
            // The initialized row leaves the heap with one live result reference.
            (*(out.add(5).read() as *mut Owner)).references = 1;
        }
    }
    NativeStatus { status, origin: 0 }
}

unsafe extern "C" fn invalid_bool(
    _: *mut c_void,
    _: *const CompactInput<'static>,
    out: *mut u64,
) -> NativeStatus {
    ENTERED.with(|c| c.set(c.get() + 1));
    // SAFETY: the private test invokes this stub with a writable six-word staged packet.
    unsafe { out.write(2) };
    NativeStatus {
        status: 0,
        origin: 0,
    }
}
unsafe extern "C" fn invalid_owned(
    heap: *mut c_void,
    _: *const CompactInput<'static>,
    out: *mut u64,
) -> NativeStatus {
    ENTERED.with(|c| c.set(c.get() + 1));
    // SAFETY: the private test lends the real bounded heap and a writable six-word packet.
    // A real owned allocation is retained for cleanup when its geometry fails validation.
    let status = unsafe { mech_compact_allocate(heap.cast::<Heap>(), 4, 1, 1, 1, out) };
    assert_eq!(status, 0);
    unsafe { out.add(3).write(2) };
    NativeStatus {
        status: 0,
        origin: 0,
    }
}
fn stub(bytes: Vec<u8>, entry: AdapterEntry) -> LinkedCompactProgram {
    let contract = CompactContract::parse(Box::leak(bytes.into_boxed_slice())).unwrap();
    LinkedCompactProgram {
        contract,
        entry,
        capacity_aware: false,
        byte_work: None,
        terminal: None,
        last_byte_work: Default::default(),
    }
}
#[test]
fn malformed_contract_fields_and_extents_are_rejected() {
    let good = encoding(&[ROW], BOOL, 0);
    assert!(CompactContract::parse(&good).is_ok());
    for (offset, value, error) in [
        (0, 0, CompactLinkError::Contract),
        (8, 2, CompactLinkError::Contract),
        (16, 0, CompactLinkError::Target),
        (24, 0, CompactLinkError::RuntimeAbi),
        (56, 2, CompactLinkError::Target),
        (64, 2, CompactLinkError::Contract),
        (72, 2, CompactLinkError::Contract),
        (80, u64::MAX, CompactLinkError::Contract),
        (88, 1, CompactLinkError::Contract),
        (96, 6, CompactLinkError::Contract),
        (136, 7, CompactLinkError::Contract),
        (144, 1, CompactLinkError::Contract),
        (160, 0, CompactLinkError::Contract),
        (184, 2, CompactLinkError::Contract),
        (200, 2, CompactLinkError::Contract),
        (208, 1, CompactLinkError::Contract),
    ] {
        let mut bytes = good.clone();
        bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
        assert_eq!(
            CompactContract::parse(&bytes).err(),
            Some(error),
            "offset {offset}"
        );
    }
    for n in [0, 8, 135, 136, good.len() - 1, good.len() + 1] {
        let mut bytes = good.clone();
        bytes.resize(n, 0);
        assert!(CompactContract::parse(&bytes).is_err())
    }
    assert_ne!(digest(&good, 1), digest(&good[..good.len() - 1], 1));
}

#[test]
fn port_shape_errors_and_resource_overflow_precede_native_entry() {
    let repeated = [5, 0, 1, 1, 0, 4, 1];
    let fixed = [5, 6, 1, 1, 2, 3, 0];
    let p = stub(encoding(&[repeated, fixed], BOOL, 0), invalid_bool);
    let account = ManagedMemoryBudget::new(0);
    let mut w = NativeWorkMeter::new(u64::MAX).unwrap();
    let mut out = Some(CompactOutput::Scalar(NativeScalarValue::U64(81)));
    ENTERED.with(|c| c.set(0));
    for args in [
        [CompactInput::bytes(&[1, 2]), CompactInput::bytes(&[1, 2])],
        [CompactInput::bytes(&[1]), CompactInput::bytes(&[])],
    ] {
        assert!(matches!(
            p.invoke_into(&args, &mut w, &account, Default::default(), &mut out),
            Err(CompactInvocationError::ArgumentShape { .. })
        ));
    }
    assert!(
        p.requirements(&[CompactInput::bytes(&[1]), CompactInput::bytes(&[1, 2, 3])])
            .is_ok()
    );
    let p = stub(encoding(&[ROW], BOOL, u64::MAX), invalid_bool);
    assert_eq!(
        p.invoke_into(
            &[CompactInput::bytes(&[1])],
            &mut w,
            &account,
            Default::default(),
            &mut out
        ),
        Err(CompactInvocationError::ResourceOverflow)
    );
    assert_eq!(ENTERED.with(Cell::get), 0);
    assert_eq!(w.used(), 0);
    assert!(matches!(
        out,
        Some(CompactOutput::Scalar(NativeScalarValue::U64(81)))
    ));
}
#[test]
fn invalid_result_is_private_work_stays_charged_and_backing_is_released() {
    for (output, entry) in [
        (BOOL, invalid_bool as AdapterEntry),
        (ROW, invalid_owned as AdapterEntry),
    ] {
        let p = stub(encoding(&[], output, 0), entry);
        let budget = ManagedMemoryBudget::new(32768);
        let mut w = NativeWorkMeter::new(p.contract.fixed_work()).unwrap();
        let mut out = Some(CompactOutput::Scalar(NativeScalarValue::U64(44)));
        ENTERED.with(|c| c.set(0));
        assert_eq!(
            p.invoke_into(&[], &mut w, &budget, Default::default(), &mut out),
            Err(CompactInvocationError::InvalidResult)
        );
        assert_eq!(w.used(), p.contract.fixed_work());
        assert_eq!(ENTERED.with(Cell::get), 1);
        assert_eq!(budget.used_bytes(), 0);
        assert!(matches!(
            out,
            Some(CompactOutput::Scalar(NativeScalarValue::U64(44)))
        ));
    }
}

#[test]
fn destination_preflight_uses_indexed_loans_and_preserves_publication() {
    use crate::native_artifact::compact_runtime::backing_probe::measured;
    let mut b = super::iteration_tests::v3();
    let p = stub(b.clone(), invalid_bool);
    let account = ManagedMemoryBudget::new(8192);
    let mut meter = NativeWorkMeter::new(50_000).unwrap();
    let mut out = Some(CompactOutput::Scalar(NativeScalarValue::U64(91)));
    let payload = [5u8; 8];
    let prefix = [9, 8];
    let args = |extra| {
        [
            CompactInput::bytes(extra),
            CompactInput::bool(true),
            CompactInput::bytes(&prefix),
            CompactInput::bytes(&payload),
        ]
    };
    let a = [42u8; 4096];
    assert_eq!(p.requirements(&args(&a[..1])), p.requirements(&args(&a)));
    ENTERED.with(|v| v.set(0));
    let mut wrong = args(&a);
    wrong[2] = CompactInput::bytes(&[]);
    let (refusal, probe) =
        measured(|| p.invoke_into(&wrong, &mut meter, &account, Default::default(), &mut out));
    assert_eq!(probe.attempts, 0);
    assert_eq!(
        refusal,
        Err(CompactInvocationError::ArgumentShape {
            index: 2,
            columns: 0
        })
    );
    b[160..168].copy_from_slice(&u64::MAX.to_le_bytes());
    let overflowing = stub(b, invalid_bool);
    let (refusal, probe) = measured(|| {
        overflowing.invoke_into(
            &args(&a),
            &mut meter,
            &account,
            Default::default(),
            &mut out,
        )
    });
    assert_eq!(probe.attempts, 0);
    assert_eq!(refusal, Err(CompactInvocationError::ResourceOverflow));
    assert_eq!(
        (meter.used(), account.used_bytes(), ENTERED.with(Cell::get)),
        (0, 0, 0)
    );
    assert!(matches!(
        out,
        Some(CompactOutput::Scalar(NativeScalarValue::U64(91)))
    ));
}

#[test]
fn collection_preflight_validates_later_arguments_before_extent_work() {
    use crate::native_artifact::compact_runtime::backing_probe::measured;
    use CompactInvocationError as Error;
    let p = stub(
        super::collection_tests::v4([2, 0, 0, 1, 0, u64::MAX]),
        invalid_bool,
    );
    ENTERED.with(|n| n.set(0));
    let m = ManagedMemoryBudget::new(8 * 1024 * 1024);
    let mut meter = NativeWorkMeter::new(1).unwrap();
    let mut previous = Some(CompactOutput::Scalar(NativeScalarValue::U64(91)));
    let good = [
        CompactInput::u64(u64::MAX),
        CompactInput::bytes(&[]),
        CompactInput::bool(false),
        CompactInput::bytes(&[1]),
    ];
    let mut bad_kind = good;
    bad_kind[3] = CompactInput::bool(false);
    let mut bad_shape = good;
    bad_shape[3] = CompactInput::bytes(&[]);
    for (inputs, want) in [
        (&good[..], Error::ResourceOverflow),
        (
            &bad_kind,
            Error::ArgumentKind {
                index: 3,
                expected: CompactPortKind::U8,
            },
        ),
        (
            &bad_shape,
            Error::ArgumentShape {
                index: 3,
                columns: 0,
            },
        ),
        (
            &good[..3],
            Error::ArgumentCount {
                expected: 4,
                actual: 3,
            },
        ),
    ] {
        let (r, backing) =
            measured(|| p.invoke_into(inputs, &mut meter, &m, Default::default(), &mut previous));
        assert_eq!(r, Err(want));
        assert_eq!((backing.attempts, meter.used(), m.used_bytes()), (0, 0, 0));
        assert!(matches!(
            previous,
            Some(CompactOutput::Scalar(NativeScalarValue::U64(91)))
        ));
    }
    assert_eq!(ENTERED.with(Cell::get), 0);
}

#[test]
fn typed_later_arguments_precede_extent_overflow_and_publication() {
    use crate::native_artifact::compact_runtime::backing_probe::measured;
    use CompactInvocationError as E;
    let row = |tag, offset, min, max| [tag, offset, 1, 1, min, max, 0];
    let p = stub(
        super::collection_tests::v5(
            &[
                [2, 0, 0, 0, 0, 0, 0],
                row(7, 1, 0, 4),
                row(6, 7, 1, 4),
                row(8, 13, 0, 4),
            ],
            row(7, 0, 0, u64::MAX),
            [2, 0, 0, 1, 0, u64::MAX],
        ),
        invalid_bool,
    );
    let account = ManagedMemoryBudget::new(8 * 1024 * 1024);
    let mut work = NativeWorkMeter::new(1).unwrap();
    let mut out = Some(CompactOutput::Scalar(NativeScalarValue::U64(91)));
    ENTERED.with(|n| n.set(0));
    let good = [
        CompactInput::u64(u64::MAX),
        CompactInput::u32_row(&[7]),
        CompactInput::u16_row(&[3]),
        CompactInput::u64_row(&[1]),
    ];
    for (i, arg, expected) in [
        (
            2,
            CompactInput::u32_row(&[3]),
            E::ArgumentKind {
                index: 2,
                expected: CompactPortKind::U16Row,
            },
        ),
        (
            2,
            CompactInput::u16_row(&[]),
            E::ArgumentShape {
                index: 2,
                columns: 0,
            },
        ),
        (
            3,
            CompactInput::u64(1),
            E::ArgumentKind {
                index: 3,
                expected: CompactPortKind::U64Row,
            },
        ),
        (
            0,
            CompactInput::u64_row(&[1]),
            E::ArgumentKind {
                index: 0,
                expected: CompactPortKind::U64,
            },
        ),
    ] {
        let mut args = good;
        args[i] = arg;
        let (result, backing) =
            measured(|| p.invoke_into(&args, &mut work, &account, Default::default(), &mut out));
        assert_eq!(result, Err(expected));
        assert_eq!(
            (backing.attempts, work.used(), account.used_bytes()),
            (0, 0, 0)
        );
        assert!(matches!(
            out,
            Some(CompactOutput::Scalar(NativeScalarValue::U64(91)))
        ));
    }
    for (args, expected) in [
        (
            &good[..3],
            E::ArgumentCount {
                expected: 4,
                actual: 3,
            },
        ),
        (&good[..], E::ResourceOverflow),
    ] {
        let (result, backing) =
            measured(|| p.invoke_into(args, &mut work, &account, Default::default(), &mut out));
        assert_eq!(result, Err(expected));
        assert_eq!(
            (backing.attempts, work.used(), account.used_bytes()),
            (0, 0, 0)
        );
        assert!(matches!(
            out,
            Some(CompactOutput::Scalar(NativeScalarValue::U64(91)))
        ));
    }
    assert_eq!(ENTERED.with(Cell::get), 0);
}
