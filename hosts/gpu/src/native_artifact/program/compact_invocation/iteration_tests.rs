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
    assert_ne!(digest(&good), digest(&other));
}
#[test]
fn prepaid_trips_growth_copy_and_total_use_checked_arithmetic() {
    let p = IterationWork {
        chunk: 7,
        growth: 2,
        pass: 3,
        prefix_copies: 2,
        span_copies: 1,
    };
    for (n, trips) in [(0u64, 1), (1, 1), (6, 1), (7, 1), (8, 2), (14, 2), (15, 3)] {
        let extent = n + 2 * trips;
        let expected = 100 + trips * 3 + 2 * (trips + 1) * (2 * extent + n.min(7));
        assert_eq!(p.required(100, n), Some(expected));
    }
    let no_copies = IterationWork {
        chunk: 1,
        growth: 0,
        pass: 1,
        prefix_copies: 0,
        span_copies: 0,
    };
    assert_eq!(no_copies.required(0, u64::MAX / 2), None);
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
        assert_eq!(input.required(fixed, len), None);
    }
}
