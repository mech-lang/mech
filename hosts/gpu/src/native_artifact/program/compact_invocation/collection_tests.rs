use super::{
    collection_work::{Atom, CollectionWork, Extent},
    contract::{self, digest},
    tests::encoding,
    *,
};
use crate::native_artifact::{
    NativeWorkMeter,
    compact_runtime::{NativeStatus, backing_probe::measured, invocation_abi},
    identity::host_target_tag,
};
use core::{cell::Cell, ffi::c_void};
use mech_core::ManagedMemoryBudget;
use sha2::{Digest, Sha256};

const ROW: [u64; 7] = [5, 0, 1, 1, 0, u64::MAX, 0];

fn set(bytes: &mut [u8], offset: usize, value: u64) {
    bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

fn v4(extent: [u64; 6]) -> Vec<u8> {
    let mut bytes = encoding(
        &[
            [2, 0, 0, 0, 0, 0, 0],
            [5, 1, 1, 1, 0, u64::MAX, 0],
            [1, 7, 0, 0, 0, 0, 0],
            [5, 8, 1, 1, 1, 4, 0],
        ],
        ROW,
        1,
    );
    bytes[..8].copy_from_slice(contract::MAGIC_V4);
    set(&mut bytes, 8, 4);
    set(&mut bytes, 64, 4);
    set(
        &mut bytes,
        112,
        contract::wrapper_work(4, true).unwrap() + 17,
    );
    bytes[24..56].copy_from_slice(&invocation_abi::fingerprint(host_target_tag().unwrap(), 4));
    bytes.splice(
        136..136,
        extent.into_iter().chain([17, 2]).flat_map(u64::to_le_bytes),
    );
    bytes
}

#[test]
fn collection_records_resolve_each_extent_without_allocating() {
    use Atom::{Input, Length, Literal};
    let args = [
        CompactInput::u64(4),
        CompactInput::bytes(&[0; 7]),
        CompactInput::bool(true),
        CompactInput::bytes(&[0; 3]),
    ];
    for (words, expected, visits) in [
        ([1, 2, 1, 0, 0, 0], Extent::Bytes(1), 7),
        (
            [2, 1, 0, 2, 1, 32],
            Extent::Range {
                start: Input(0),
                end: Length(1),
                inclusive: false,
                maximum: 32,
            },
            3,
        ),
        (
            [3, 1, 0, 1, 0, 32],
            Extent::Range {
                start: Input(0),
                end: Input(0),
                inclusive: true,
                maximum: 32,
            },
            1,
        ),
        (
            [3, 0, 0, 1, 0, 32],
            Extent::Range {
                start: Literal(0),
                end: Input(0),
                inclusive: true,
                maximum: 32,
            },
            5,
        ),
        (
            [3, 0, 0, 2, 1, 32],
            Extent::Range {
                start: Literal(0),
                end: Length(1),
                inclusive: true,
                maximum: 32,
            },
            8,
        ),
        (
            [3, 0, 3, 0, 5, 32],
            Extent::Range {
                start: Literal(3),
                end: Literal(5),
                inclusive: true,
                maximum: 32,
            },
            3,
        ),
        (
            [2, 2, 3, 0, 9, 32],
            Extent::Range {
                start: Length(3),
                end: Literal(9),
                inclusive: false,
                maximum: 32,
            },
            6,
        ),
    ] {
        let bytes = v4(words);
        let (decoded, observed) = measured(|| CompactContract::parse(&bytes));
        let contract = decoded.unwrap();
        assert_eq!(observed.attempts, 0);
        assert_eq!(
            (contract.format_version(), contract.work_policy_version()),
            (4, 4)
        );
        assert_eq!(contract.append_site_count(), 1);
        let work = contract.collection_work().unwrap();
        assert_eq!(work.extent, expected);
        assert_eq!(work.extent.visits(&args), visits);
        assert_eq!(
            work.required(contract.fixed_work(), visits),
            Some(contract.fixed_work() + 17 * visits + 4 * (visits + 1) * visits),
        );
    }
}

#[test]
fn malformed_collection_records_and_mixed_versions_are_refused() {
    let bytes = v4([1, 2, 1, 0, 0, 0]);
    for (offset, value) in [
        (8, 3),
        (64, 3),
        (72, 0),
        (80, u64::MAX),
        (112, 15000),
        (120, 0),
        (120, 2),
        (136, 0),
        (136, 5),
        (144, 0),
        (144, 1),
        (144, 3),
        (152, 0),
        (152, 2),
        (152, 4),
        (152, u64::MAX),
        (160, 2),
        (168, 1),
        (176, 1),
        (184, 0),
        (200 + 56 + 16, 2),
    ] {
        let mut bad = bytes.clone();
        set(&mut bad, offset, value);
        assert!(
            CompactContract::parse(&bad).is_err(),
            "byte-source field at {offset}"
        );
    }
    let out = 200 + 4 * 56;
    let mut scalar_output = bytes.clone();
    scalar_output[out..].fill(0);
    set(&mut scalar_output, out, 2);
    set(&mut scalar_output, 96, 1);
    assert!(CompactContract::parse(&scalar_output).is_err());

    let range = v4([3, 1, 0, 2, 1, 4]);
    for (offset, value) in [
        (144, 7),
        (152, 1),
        (160, 7),
        (168, 0),
        (168, 2),
        (168, 4),
        (176, 0),
    ] {
        let mut bad = range.clone();
        set(&mut bad, offset, value);
        assert!(
            CompactContract::parse(&bad).is_err(),
            "range field at {offset}"
        );
    }
    for length in [0, 135, 136, 199, range.len() - 1, range.len() + 1] {
        let mut bad = range.clone();
        bad.resize(length, 0);
        assert!(CompactContract::parse(&bad).is_err(), "length {length}");
    }
    for magic in [contract::MAGIC, contract::MAGIC_V2, contract::MAGIC_V3] {
        let mut bad = range.clone();
        bad[..8].copy_from_slice(magic);
        assert!(CompactContract::parse(&bad).is_err());
    }
}

#[test]
fn contract_digest_domains_follow_each_validated_version() {
    for (i, bytes) in [
        encoding(&[], [2, 0, 0, 0, 0, 0, 0], 0),
        super::iteration_tests::v2(),
        super::iteration_tests::v3(),
        v4([1, 2, 1, 0, 0, 0]),
    ]
    .into_iter()
    .enumerate()
    {
        let version = i as u64 + 1;
        let c = CompactContract::parse(&bytes).unwrap();
        assert_eq!(
            (c.format_version(), c.work_policy_version()),
            (version, version)
        );
        let domain = format!("mech.checked-compact.contract.v{version}\0");
        let expected: [u8; 32] = Sha256::new()
            .chain_update(domain)
            .chain_update(&bytes)
            .finalize()
            .into();
        assert_eq!(digest(&bytes, version), expected);
        assert_ne!(digest(&bytes, version), digest(&bytes, version % 4 + 1));
    }
}

#[test]
fn collection_policy_checks_every_arithmetic_term_and_invalid_range() {
    for (start, end, inclusive, maximum, expected) in [
        (5, 4, false, 100, 0),
        (7, 7, false, 100, 0),
        (0, u64::MAX, true, u64::MAX, 0),
        (0, 101, false, 100, 0),
        (0, 100, false, 100, 100),
        (u64::MAX, u64::MAX, true, 100, 1),
    ] {
        let extent = Extent::Range {
            start: Atom::Literal(start),
            end: Atom::Literal(end),
            inclusive,
            maximum,
        };
        let work = CollectionWork {
            extent,
            pass: 3,
            prefix_copies: 1,
        };
        assert_eq!(extent.visits(&[]), expected);
        assert_eq!(
            work.required(100, expected),
            Some(100 + 3 * expected + 2 * (expected + 1) * expected)
        );
    }
    let m = u64::MAX;
    for (visits, pass, copies, fixed) in [
        (m, 1, 0, 0),     // entries
        (m / 2, 1, 0, 0), // twice entries
        (2, 1, m, 0),     // prefix length times multiplicity
        (1, 1, m, 0),     // copy work
        (2, m, 0, 0),     // loop work
        (1, 2, 0, m - 1), // fixed + loop
        (1, 1, 1, m - 1), // fixed + loop + copies
    ] {
        let work = CollectionWork {
            extent: Extent::Bytes(0),
            pass,
            prefix_copies: copies,
        };
        assert_eq!(work.required(fixed, visits), None);
    }
}

thread_local! { static ENTRIES: Cell<usize> = const { Cell::new(0) }; }
unsafe extern "C" fn observe_entry(
    _: *mut c_void,
    _: *const CompactInput<'static>,
    _: *mut u64,
) -> NativeStatus {
    ENTRIES.with(|n| n.set(n.get() + 1));
    NativeStatus {
        status: 1,
        origin: 0,
    }
}

#[test]
fn collection_preflight_validates_later_arguments_before_extent_work() {
    use CompactInvocationError as Error;
    let bytes = v4([2, 0, 0, 1, 0, u64::MAX]);
    let contract = CompactContract::parse(Box::leak(bytes.into_boxed_slice())).unwrap();
    let p = LinkedCompactProgram {
        contract,
        entry: observe_entry,
    };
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
    assert_eq!(ENTRIES.with(Cell::get), 0);
}
