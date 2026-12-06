use super::{
    collection_work::{Atom, CollectionWork, Extent},
    contract::{self, digest},
    tests::encoding,
    *,
};
use crate::native_artifact::{
    compact_runtime::{backing_probe::measured, invocation_abi},
    identity::host_target_tag,
};
use sha2::{Digest, Sha256};

const ROW: [u64; 7] = [5, 0, 1, 1, 0, u64::MAX, 0];

fn set(bytes: &mut [u8], offset: usize, value: u64) {
    bytes[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

pub(super) fn v4(extent: [u64; 6]) -> Vec<u8> {
    collection_record(
        4,
        &[
            [2, 0, 0, 0, 0, 0, 0],
            [5, 1, 1, 1, 0, u64::MAX, 0],
            [1, 7, 0, 0, 0, 0, 0],
            [5, 8, 1, 1, 1, 4, 0],
        ],
        ROW,
        extent,
    )
}

pub(super) fn v5(inputs: &[[u64; 7]], output: [u64; 7], extent: [u64; 6]) -> Vec<u8> {
    collection_record(5, inputs, output, extent)
}

fn collection_record(
    version: u64,
    inputs: &[[u64; 7]],
    output: [u64; 7],
    extent: [u64; 6],
) -> Vec<u8> {
    let mut bytes = encoding(inputs, output, 1);
    bytes[..8].copy_from_slice(if version == 4 {
        contract::MAGIC_V4
    } else {
        contract::MAGIC_V5
    });
    set(&mut bytes, 8, version);
    set(&mut bytes, 64, version);
    set(
        &mut bytes,
        112,
        contract::wrapper_work(inputs.len() as u64, true).unwrap() + 17,
    );
    bytes[24..56].copy_from_slice(&invocation_abi::fingerprint(
        host_target_tag().unwrap(),
        version,
    ));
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
        ([1, 2, 1, 0, 0, 0], Extent::Row(1), 7),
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
            element_bytes: 1,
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
            extent: Extent::Row(0),
            pass,
            element_bytes: 1,
            prefix_copies: copies,
        };
        assert_eq!(work.required(fixed, visits), None);
    }
}

#[test]
fn typed_collection_records_derive_work_from_output_width_and_elements() {
    let row = |tag, offset| [tag, offset, 1, 1, 0, u64::MAX, 0];
    for (input, output, arg, n, width) in [
        (6, 5, CompactInput::u16_row(&[3; 7]), 7, 1),
        (5, 7, CompactInput::bytes(&[3; 7]), 7, 4),
        (7, 6, CompactInput::u32_row(&[3; 7]), 7, 2),
        (8, 8, CompactInput::u64_row(&[3; 7]), 7, 8),
    ] {
        let bytes = v5(
            &[row(input, 0), row(8, 6)],
            row(output, 0),
            [1, 2, 0, 0, 0, 0],
        );
        let (parsed, observed) = measured(|| CompactContract::parse(&bytes));
        let parsed = parsed.unwrap();
        assert_eq!(observed.attempts, 0);
        assert_eq!(
            (parsed.format_version(), parsed.work_policy_version()),
            (5, 5)
        );
        let bound = parsed.collection_work().unwrap();
        assert_eq!(bound.extent, Extent::Row(0));
        assert_eq!(
            bound.extent.visits(&[arg, CompactInput::u64_row(&[0; 19])]),
            n
        );
        assert_eq!(bound.element_bytes, width);
        assert_eq!(
            bound.required(parsed.fixed_work(), n),
            Some(parsed.fixed_work() + n * 17 + 2 * (n + 1) * 2 * n * width)
        );
    }
    let from_length = v5(&[row(8, 0)], row(7, 0), [3, 0, 0, 2, 0, 64]);
    let bound = CompactContract::parse(&from_length)
        .unwrap()
        .collection_work()
        .unwrap();
    assert_eq!(bound.extent.visits(&[CompactInput::u64_row(&[1, 2, 3])]), 4);
    assert_eq!(bound.element_bytes, 4);
}

#[test]
fn typed_contract_is_strict_about_tags_shapes_and_offsets() {
    let row = |tag, offset| [tag, offset, 1, 1, 0, u64::MAX, 0];
    let inputs = [row(6, 0), [2, 6, 0, 0, 0, 0, 0], row(8, 7)];
    let good = v5(&inputs, row(7, 0), [1, 2, 0, 0, 0, 0]);
    let c = CompactContract::parse(&good).unwrap();
    let digest_bytes: [u8; 32] = Sha256::new()
        .chain_update(b"mech.checked-compact.contract.v5\0")
        .chain_update(&good)
        .finalize()
        .into();
    assert_eq!(digest(&good, 5), digest_bytes);
    assert_ne!(digest(&good, 4), digest_bytes);
    for (offset, word) in [
        (8, 4),
        (64, 4),
        (72, 0),
        (80, u64::MAX),
        (88, 12),
        (96, 1),
        (112, c.fixed_work() + 1),
        (120, 0),
        (120, 2),
        (136, 0),
        (136, 7),
        (144, 1),
        (152, 1),
        (152, 3),
        (160, 2),
        (168, 1),
        (176, 1),
        (184, 0),
        (200, 9),
        (208, 1),
        (224, 0),
        (248, 2),
        (264, 7),
        (200 + 3 * 56, 4),
    ] {
        let mut bad = good.clone();
        set(&mut bad, offset, word);
        assert!(CompactContract::parse(&bad).is_err(), "field at {offset}");
    }
    let mut mixed = good.clone();
    mixed[..8].copy_from_slice(contract::MAGIC_V4);
    assert!(CompactContract::parse(&mixed).is_err());
    for length in [135, 136, 199, good.len() - 1, good.len() + 1] {
        let mut bytes = good.clone();
        bytes.resize(length, 0);
        assert!(CompactContract::parse(&bytes).is_err());
    }
    let no_wider = v5(&[ROW], ROW, [1, 2, 0, 0, 0, 0]);
    assert!(CompactContract::parse(&no_wider).is_err());
    let wide_as_scalar = v5(&inputs, row(7, 0), [3, 0, 0, 1, 2, 64]);
    assert!(CompactContract::parse(&wide_as_scalar).is_err());
    let no_maximum = v5(&inputs, row(7, 0), [3, 0, 0, 1, 1, 0]);
    assert!(CompactContract::parse(&no_maximum).is_err());
}

#[test]
fn all_legacy_ports_refuse_the_new_row_tags() {
    for (header, old) in [
        (136, encoding(&[ROW], ROW, 1)),
        (184, super::iteration_tests::v2()),
        (200, super::iteration_tests::v3()),
        (200, v4([1, 2, 1, 0, 0, 0])),
    ] {
        let valid = CompactContract::parse(&old).unwrap();
        for index in 0..=valid.input_count() {
            for tag in 6..=8 {
                let mut bad = old.clone();
                set(&mut bad, header + 56 * index, tag);
                assert!(
                    CompactContract::parse(&bad).is_err(),
                    "version {} port {index} tag {tag}",
                    valid.format_version()
                );
            }
        }
    }
}

#[test]
fn typed_collection_policy_checks_each_arithmetic_term() {
    let m = u64::MAX;
    for (visits, element_bytes, pass, prefix_copies, fixed) in [
        (m, 1, 1, 0, 0),         // N + 1
        (m / 8 + 1, 8, 1, 0, 0), // N * S
        (2, 8, 1, m, 0),         // Cp * B
        (m / 2, 1, 1, 0, 0),     // E * 2
        (1, 2, 1, m / 4, 0),     // (E * 2) * P
        (2, 2, m, 0, 0),         // N * F
        (1, 2, 2, 0, m - 1),     // fixed + N * F
        (1, 8, 1, 1, m - 2),     // final addition
    ] {
        let bound = CollectionWork {
            extent: Extent::Row(0),
            element_bytes,
            pass,
            prefix_copies,
        };
        assert_eq!(bound.required(fixed, visits), None);
    }
}
