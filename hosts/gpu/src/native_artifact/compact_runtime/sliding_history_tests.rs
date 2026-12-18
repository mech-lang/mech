use super::*;

#[test]
fn first_producer_requires_a_window_and_trailing_read_reserve() {
    let min = PARALLEL_HISTORY_MIN;
    let budget = ManagedMemoryBudget::new(1);
    for n in [min - 1, min, min + 1] {
        let data = vec![0u8; n];
        let mut calls = 0;
        let result = with_windows(&data, &budget, noop_history_fill, None, |window| {
            calls += 1;
            assert!(window.page(WINDOW / CHUNK).is_none());
            assert_eq!(budget.used_bytes(), 0);
        });
        assert_eq!(result.is_some(), n >= min);
        assert_eq!(calls, usize::from(n >= min));
        assert_eq!(budget.used_bytes(), 0);
    }
}

#[test]
fn each_producer_partition_covers_every_full_page_once() {
    let first = WINDOW / CHUNK;
    for end in 2 * first..=LEAD_PAGES * 5 {
        let (workers, stripe) = stripes(end);
        assert!((1..=WORKERS).contains(&workers));
        assert!((1..=STRIPE_PAGES).contains(&stripe));
        let mut hits = vec![0u8; end];
        for worker in 0..workers {
            let begin = first + worker * stripe;
            assert!(begin < end);
            for start in (begin..end).step_by(workers * stripe) {
                for page in start..(start + stripe).min(end) {
                    assert!(page % LEAD_PAGES < end.min(LEAD_PAGES));
                    hits[page] += 1;
                }
            }
        }
        assert!(hits[..first].iter().all(|&n| n == 0));
        assert!(hits[first..].iter().all(|&n| n == 1));
    }
}

#[test]
fn alternate_route_never_reserves_scratch_and_retry_releases_every_claim() {
    let data = vec![0u8; super::super::indexed_history::INDEX_INPUT_MIN + INPUT_RESERVE];
    let end = (data.len() - INPUT_RESERVE) / CHUNK;
    let (workers, _) = stripes(end);
    let charge = ((end * HISTORY_WORDS + workers * SCRATCH_WORDS) * size_of::<u64>()
        + WORKERS * WORKER_STACK) as u64;
    let budget = ManagedMemoryBudget::new(charge);
    with_windows(&data, &budget, noop_history_fill, None, |window| {
        assert_eq!(budget.used_bytes(), 0);
        assert!(window.with_page(&data[1..], 2, |_| ()).is_none());
        assert_eq!(budget.used_bytes(), 0);
    })
    .unwrap();
    let held = budget.reserve_capacity(1).unwrap();
    with_windows(&data, &budget, noop_history_fill, None, |window| {
        assert!(window.page(2).is_none());
        assert_eq!(budget.used_bytes(), 1);
    })
    .unwrap();
    drop(held);
    for _ in 0..2 {
        with_windows(&data, &budget, noop_history_fill, None, |window| {
            let _first = window.page(2);
            assert_eq!(budget.used_bytes(), charge);
        })
        .unwrap();
        assert_eq!(budget.used_bytes(), 0);
    }
}

#[test]
fn failed_launch_closes_all_partial_groups_before_retry() {
    let data = vec![0u8; 2 * LEAD_PAGES * CHUNK + INPUT_RESERVE];
    let budget = ManagedMemoryBudget::new(1 << 28);
    for unavailable in 0..WORKERS {
        DENY_SPAWN.with(|slot| slot.set(Some(unavailable)));
        let mut calls = 0;
        with_windows(&data, &budget, noop_history_fill, None, |window| {
            calls += 1;
            let _page = window.page(2);
            assert!(window.shared.closed.load(Ordering::Acquire));
            assert!(budget.used_bytes() > 0);
        })
        .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(budget.used_bytes(), 0);
        DENY_SPAWN.with(|slot| slot.set(None));
        with_windows(&data, &budget, noop_history_fill, None, |window| {
            let _page = window.page(2);
            assert!(!window.shared.closed.load(Ordering::Acquire));
        })
        .unwrap();
        assert_eq!(budget.used_bytes(), 0);
    }
}
