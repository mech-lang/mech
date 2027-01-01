use super::{
    contract::{self, digest},
    iteration_work::IterationWork,
    tests::encoding,
    *,
};
pub(super) fn v2() -> Vec<u8> {
    let row = [5, 0, 1, 1, 0, u64::MAX, 0];
    let mut b = encoding(&[row], row, 2);
    b[..8].copy_from_slice(contract::MAGIC_V2);
    for (at, value) in [
        (8, 2u64),
        (64, 2),
        (112, contract::wrapper_work(1, true).unwrap() + 3),
    ] {
        b[at..at + 8].copy_from_slice(&value.to_le_bytes());
    }
    let target = crate::native_artifact::identity::host_target_tag().unwrap();
    b[24..56].copy_from_slice(
        &crate::native_artifact::compact_runtime::invocation_abi::fingerprint(target, 2),
    );
    b.splice(
        136..136,
        [0u64, 7, 2, 3, 1, 1].into_iter().flat_map(u64::to_le_bytes),
    );
    b
}
#[test]
fn fixed_policy_rejects_mixed_records_and_inconsistent_resources() {
    let good = v2();
    let c = CompactContract::parse(&good).unwrap();
    assert_eq!(
        (c.format_version(), c.work_policy_version(), c.input_count()),
        (2, 2, 1)
    );
    assert_eq!(c.inputs().next().unwrap().kind, CompactPortKind::U8);
    for (at, n) in [
        (8, 1u64),
        (64, 1),
        (72, 0),
        (80, 2),
        (112, 1),
        (136, 1),
        (144, 0),
        (160, 0),
        (184, 1),
        (240, 1),
    ] {
        let mut b = good.clone();
        b[at..at + 8].copy_from_slice(&n.to_le_bytes());
        assert!(CompactContract::parse(&b).is_err(), "offset {at}");
    }
    for port in [184, 240] {
        let mut impossible_row = good.clone();
        for field in [16, 24] {
            impossible_row[port + field..port + field + 8].copy_from_slice(&2u64.to_le_bytes());
        }
        assert!(CompactContract::parse(&impossible_row).is_err());
    }
    for at in [0, 24] {
        let mut b = good.clone();
        b[at] ^= 1;
        assert!(CompactContract::parse(&b).is_err());
    }
    assert!(CompactContract::parse(&good[..good.len() - 1]).is_err());
    let mut other = good.clone();
    other[152] ^= 1;
    assert_ne!(digest(&good, 2), digest(&other, 2));
}
#[test]
fn prepaid_trips_growth_copy_and_total_use_checked_arithmetic() {
    let p = IterationWork {
        payload_port: 0,
        prefix_port: None,
        outside_growth: 0,
        chunk: 7,
        growth: 2,
        pass: 3,
        prefix_copies: 2,
        span_copies: 1,
    };
    for (n, trips) in [(0u64, 1), (1, 1), (6, 1), (7, 1), (8, 2), (14, 2), (15, 3)] {
        let extent = n + 2 * trips;
        let expected = 100 + trips * 3 + 2 * (trips + 1) * (2 * extent + n.min(7));
        assert_eq!(p.required(100, n, 0), Some(expected));
    }
    let no_copies = IterationWork {
        payload_port: 0,
        prefix_port: None,
        outside_growth: 0,
        chunk: 1,
        growth: 0,
        pass: 1,
        prefix_copies: 0,
        span_copies: 0,
    };
    assert_eq!(no_copies.required(0, u64::MAX / 2, 0), None);
    let m = u64::MAX;
    for (input, fixed, len) in [
        (IterationWork { chunk: 0, ..p }, 0, 1),
        (IterationWork { chunk: 1, ..p }, 0, m),
        (IterationWork { growth: m, ..p }, 0, 8),
        (IterationWork { pass: m, ..p }, 0, 8),
        (
            IterationWork {
                prefix_copies: m,
                ..p
            },
            0,
            1,
        ),
        (
            IterationWork {
                span_copies: m,
                ..p
            },
            0,
            7,
        ),
        (
            IterationWork {
                prefix_copies: 1,
                span_copies: m,
                ..p
            },
            0,
            1,
        ),
        (IterationWork { pass: m / 2, ..p }, 1, 8),
        (p, m, 0),
    ] {
        assert_eq!(input.required(fixed, len, 0), None);
    }
}

pub(super) fn v3() -> Vec<u8> {
    let row = |offset, lo, hi| [5, offset, 1, 1, lo, hi, 0];
    let inputs = [
        row(0, 0, u64::MAX),
        [1, 6, 0, 0, 0, 0, 0],
        row(7, 1, 8),
        row(13, 0, u64::MAX),
    ];
    let mut b = encoding(&inputs, row(0, 0, u64::MAX), 3);
    b[..8].copy_from_slice(contract::MAGIC_V3);
    for (offset, value) in [
        (8, 3u64),
        (64, 3),
        (112, contract::wrapper_work(4, true).unwrap() + 5),
    ] {
        b[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }
    let target = crate::native_artifact::identity::host_target_tag().unwrap();
    b[24..56].copy_from_slice(
        &crate::native_artifact::compact_runtime::invocation_abi::fingerprint(target, 3),
    );
    b.splice(
        136..136,
        [3u64, 2, 7, 4, 2, 5, 3, 1]
            .into_iter()
            .flat_map(u64::to_le_bytes),
    );
    b
}
#[test]
fn borrowed_destination_record_validates_roles_layout_and_work() {
    let good = v3();
    let c = CompactContract::parse(&good).unwrap();
    assert_eq!(
        (c.format_version(), c.work_policy_version(), c.input_count()),
        (3, 3, 4)
    );
    for (offset, bad) in [
        (8, 2u64),
        (64, 2),
        (72, 0),
        (80, 1),
        (112, c.fixed_work() + 1),
        (136, 4),
        (144, u64::MAX),
        (136, 2),
        (136, 1),
        (144, 1),
        (152, 0),
        (176, 0),
        (200 + 4 * 56, 2),
        (200 + 2 * 56 + 16, 2),
    ] {
        let mut bytes = good.clone();
        bytes[offset..offset + 8].copy_from_slice(&bad.to_le_bytes());
        assert!(CompactContract::parse(&bytes).is_err(), "offset {offset}");
    }
    let mut bytes = good.clone();
    bytes[..8].copy_from_slice(contract::MAGIC_V2);
    assert!(CompactContract::parse(&bytes).is_err());
    bytes = good.clone();
    bytes.push(0);
    assert!(CompactContract::parse(&bytes).is_err());
    assert!(CompactContract::parse(&good[..good.len() - 1]).is_err());
    let bound = c.iteration_work().unwrap();
    for (n, p) in [(0u64, 3u64), (7, 0), (8, 2), (15, 8)] {
        let t = n.div_ceil(7).max(1);
        assert_eq!(
            bound.required(c.fixed_work(), n, p),
            Some(c.fixed_work() + t * 5 + 2 * (t + 1) * (3 * (p + n + 4 + 2 * t) + n.min(7)))
        );
    }
    assert_eq!(bound.required(0, 1, u64::MAX), None);
    assert_eq!(
        IterationWork {
            outside_growth: u64::MAX,
            ..bound
        }
        .required(0, 1, 0),
        None
    );
}
