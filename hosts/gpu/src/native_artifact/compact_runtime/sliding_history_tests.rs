use super::*;

const WINDOW: usize = 1 << 15;
const CHUNK: usize = WINDOW / 2;
const ROW: usize = 3 * WINDOW;
const WORKERS: usize = 3;
const HEAD_META: usize = (ROW + 2 * CHUNK) / 4;
const HISTORY_WORDS: usize = HEAD_META + 1;
const SCRATCH_WORDS: usize = ROW / 2;
const MAX_HEAD_PATCHES: usize = ROW / 8;
fn layout() -> HistoryLayout {
    HistoryLayout::new(WINDOW, ROW, WORKERS).unwrap()
}

#[test]
fn layout_rejects_partial_banks_overflow_and_unrepresentable_stripes() {
    for (window, row, workers) in [
        (0, ROW, 1),
        (WINDOW, WINDOW, 2),
        (WINDOW, ROW - 1, 3),
        (2 * WINDOW, 2 * ROW, 3),
        (WINDOW, ROW, 0),
        (WINDOW, ROW, 4),
        (WINDOW, (1 << 18) + WINDOW, 2),
    ] {
        assert!(HistoryLayout::new(window, row, workers).is_none());
    }
    assert!(HistoryLayout::unpack(-1).is_none());
}

#[test]
fn smaller_epoch_runs_the_same_workers_and_installs_its_own_banks() {
    let layout = HistoryLayout::new(1 << 14, 3 << 14, 2).unwrap();
    assert_eq!(HistoryLayout::unpack(layout.packed()), Some(layout));
    let data = vec![0; 8 * layout.tile + INPUT_RESERVE];
    let budget = ManagedMemoryBudget::new(1 << 26);
    with_windows(
        layout,
        &data,
        &budget,
        noop_history_fill,
        None,
        |consumer| {
            let _ = consumer.page(2);
            assert_eq!(stripes(layout, consumer.shared.end).0, 2);
            assert!(budget.used_bytes() > 0);
        },
    )
    .unwrap();
    assert_eq!(budget.used_bytes(), 0);
    let mut words = vec![0; layout.words()];
    let mut heads = vec![0; layout.row];
    let mut links = vec![0; layout.row];
    heads[8] = layout.window as u16;
    prepare_heads(layout, &heads, layout.window, &mut words);
    heads.fill(0);
    words[layout.row / 4..layout.meta()].fill(u64::MAX);
    let page = Page {
        layout,
        base: layout.window,
        words: &words,
    };
    assert!(page.install_rows(
        layout.window,
        layout.window + layout.tile,
        &mut heads,
        &mut links
    ));
    assert_eq!(heads[8] as usize, layout.window);
    assert_eq!(
        links.iter().filter(|&&x| x == u16::MAX).count(),
        layout.window
    );
}

#[test]
fn first_producer_requires_a_window_and_trailing_read_reserve() {
    let min = layout().minimum();
    let budget = ManagedMemoryBudget::new(1);
    for n in [min - 1, min, min + 1] {
        let data = vec![0u8; n];
        let mut calls = 0;
        let result = with_windows(
            layout(),
            &data,
            &budget,
            noop_history_fill,
            None,
            |window| {
                calls += 1;
                assert!(window.page(WINDOW / CHUNK).is_none());
                assert_eq!(budget.used_bytes(), 0);
            },
        );
        assert_eq!(result.is_some(), n >= min);
        assert_eq!(calls, usize::from(n >= min));
        assert_eq!(budget.used_bytes(), 0);
    }
}

#[test]
fn each_producer_partition_covers_every_full_page_once() {
    let first = WINDOW / CHUNK;
    for end in 2 * first..=LEAD_PAGES * 5 {
        let (workers, stripe) = stripes(layout(), end);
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
    let (workers, _) = stripes(layout(), end);
    let charge = ((end * HISTORY_WORDS + workers * SCRATCH_WORDS) * size_of::<u64>()
        + WORKERS * WORKER_STACK) as u64;
    let budget = ManagedMemoryBudget::new(charge);
    with_windows(
        layout(),
        &data,
        &budget,
        noop_history_fill,
        None,
        |window| {
            assert_eq!(budget.used_bytes(), 0);
            assert!(window.with_page(&data[1..], 2, |_| ()).is_none());
            assert_eq!(budget.used_bytes(), 0);
        },
    )
    .unwrap();
    let held = budget.reserve_capacity(1).unwrap();
    with_windows(
        layout(),
        &data,
        &budget,
        noop_history_fill,
        None,
        |window| {
            assert!(window.page(2).is_none());
            assert_eq!(budget.used_bytes(), 1);
        },
    )
    .unwrap();
    drop(held);
    for _ in 0..2 {
        with_windows(
            layout(),
            &data,
            &budget,
            noop_history_fill,
            None,
            |window| {
                let _first = window.page(2);
                assert_eq!(budget.used_bytes(), charge);
            },
        )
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
        with_windows(
            layout(),
            &data,
            &budget,
            noop_history_fill,
            None,
            |window| {
                calls += 1;
                let _page = window.page(2);
                assert!(window.shared.closed.load(Ordering::Acquire));
                assert!(budget.used_bytes() > 0);
            },
        )
        .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(budget.used_bytes(), 0);
        DENY_SPAWN.with(|slot| slot.set(None));
        with_windows(
            layout(),
            &data,
            &budget,
            noop_history_fill,
            None,
            |window| {
                let _page = window.page(2);
                assert!(!window.shared.closed.load(Ordering::Acquire));
            },
        )
        .unwrap();
        assert_eq!(budget.used_bytes(), 0);
    }
}

#[test]
fn head_updates_publish_only_valid_patches_in_both_banks() {
    let mut heads = vec![0u16; ROW];
    let mut out = vec![u64::MAX; HISTORY_WORDS];
    for begin in [WINDOW, WINDOW + CHUNK] {
        for count in [
            0,
            1,
            7,
            MAX_HEAD_PATCHES - 1,
            MAX_HEAD_PATCHES,
            MAX_HEAD_PATCHES + 1,
        ] {
            heads.fill(if begin == WINDOW { 0x7fff } else { 0xbfff });
            for i in 0..count {
                let index = (i * 7) % (ROW / 4);
                heads[index * 4 + (i & 3)] = 0xc001 + (i as u16 & 127);
            }
            prepare_heads(layout(), &heads, begin, &mut out);
            if count > MAX_HEAD_PATCHES {
                assert_eq!(out[HEAD_META], u64::MAX);
                for (word, block) in out.iter().zip(heads.chunks_exact(4)) {
                    let [a, b, c, d]: [[u8; 2]; 4] =
                        word.to_ne_bytes().as_chunks::<2>().0.try_into().unwrap();
                    assert_eq!([a, b, c, d].map(u16::from_ne_bytes), block);
                }
                continue;
            }
            assert_eq!(out[HEAD_META] as usize, count);
            let mut ordinal = 0;
            for (index, block) in heads.chunks_exact(4).enumerate() {
                if block.iter().any(|w| *w >= 0xc000) {
                    assert_eq!(patch_index(&out[MAX_HEAD_PATCHES..], ordinal), index);
                    let mut bytes = [0u8; 8];
                    for (dst, src) in bytes.chunks_exact_mut(2).zip(block) {
                        dst.copy_from_slice(&src.to_ne_bytes());
                    }
                    assert_eq!(out[ordinal], u64::from_ne_bytes(bytes));
                    ordinal += 1;
                }
            }
            assert_eq!(ordinal, count);
        }
    }
}

#[test]
fn feedback_prefers_the_source_on_ties_and_never_crosses_calls() {
    let mut score = 0;
    let (first, floor) = Forecast::choose(6, 0).unwrap();
    assert_eq!(floor, 6);
    let next = first.observe(5, &mut score);
    let (second, floor) = Forecast::choose(7, next).unwrap();
    assert_eq!(floor, 7);
    let next = second.observe(5, &mut score);
    let (third, floor) = Forecast::choose(8, next).unwrap();
    assert_eq!(floor, 5);
    let next = third.observe(8, &mut score);
    assert_eq!(score, 0);
    assert_eq!(Forecast::choose(7, next).unwrap().1, 7);
    assert_eq!(Forecast::choose(7, 0).unwrap().1, 7);
    assert!(Forecast::choose(u64::MAX, 0).is_none());
}

// Observe completed worker launches independently of installed history pages
// and successful scans. The consumer owns every update, including joins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Usage {
    pub workers: usize,
    pub storage_refusals: usize,
    pub spawn_refusals: usize,
    pub installed: usize,
    pub serial_fills: usize,
    pub floor_misses: usize,
    pub apply_refusals: usize,
    pub applied: usize,
    pub groups: usize,
    pub tokens: usize,
}

thread_local! { static USAGE: Cell<Usage> = Cell::new(Usage::default()); }

pub(super) fn observe(record: impl FnOnce(&mut Usage)) {
    USAGE.with(|slot| {
        let mut usage = slot.get();
        record(&mut usage);
        slot.set(usage);
    });
}

#[test]
fn repeated_prepared_scans_distinguish_workers_installs_and_live_progress() {
    use super::super::OwnerStorage;
    use std::time::{Duration, Instant};

    const TILE: usize = 512;
    const BASE: usize = 2 * TILE;
    const THROUGH: usize = BASE + TILE;
    const DATA: [u8; 6 * TILE + INPUT_RESERVE] = [3; 6 * TILE + INPUT_RESERVE];
    const PLAN: groups::Plan<'static> = groups::Plan {
        fields: RelativeFields::new(8, 24).unwrap(),
        minimum: 3,
        widths: &[305; 9],
        distances: &[351; 2 * TILE],
        cap: 16,
        guard: 8,
    };
    extern "C" fn sample(_: *const u8, _: usize) -> u64 {
        3
    }
    unsafe extern "C" fn matched(_: *const u64, reply: *mut u64) -> NativeStatus {
        // SAFETY: the probe ABI supplies two writable results. Eight equal
        // bytes at distance one are valid throughout this uniform page.
        unsafe { reply.cast::<[u64; 2]>().write([(8 << 16) | 1, 0]) };
        NativeStatus {
            status: 0,
            origin: 0,
        }
    }

    let queries = groups::Queries {
        primary: matched,
        lazy: matched,
        sample,
        plan: PLAN,
        feedback: true,
    };
    let layout = HistoryLayout::new(BASE, 3 * BASE, 2).unwrap();
    let data = DATA;
    let mut heads = vec![0u16; layout.row];
    let mut links = vec![0u16; layout.row];
    let fill = [
        BASE,
        THROUGH,
        heads.as_mut_ptr() as usize,
        layout.row,
        1,
        layout.row,
        links.as_mut_ptr() as usize,
        layout.row,
        1,
        layout.row,
        data.as_ptr() as usize,
        data.len(),
        1,
        data.len(),
        0,
        0,
        layout.row,
        layout.row,
    ];
    let budget = ManagedMemoryBudget::new(1 << 22);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, &budget).unwrap();
    let baseline = budget.used_bytes();
    let success = Usage {
        workers: 2,
        installed: 1,
        applied: 1,
        groups: 1,
        tokens: 4,
        ..Default::default()
    };
    for (case, expected) in [
        ("fresh", success),
        (
            "storage",
            Usage {
                storage_refusals: 1,
                serial_fills: 1,
                ..Default::default()
            },
        ),
        (
            "spawn",
            Usage {
                spawn_refusals: 1,
                serial_fills: 1,
                ..Default::default()
            },
        ),
        (
            "floor",
            Usage {
                workers: 2,
                installed: 1,
                floor_misses: 1,
                ..Default::default()
            },
        ),
        (
            "boundary",
            Usage {
                workers: 2,
                installed: 1,
                apply_refusals: 1,
                ..Default::default()
            },
        ),
        ("retry", success),
        ("reuse", success),
        (
            "two-groups",
            Usage {
                groups: 2,
                tokens: 8,
                ..success
            },
        ),
    ] {
        USAGE.with(|usage| usage.set(Usage::default()));
        let tokens = heap.allocate(16, 8, 8, true).unwrap().map(|v| v as usize);
        let counts = heap.allocate(352, 4, 4, true).unwrap().map(|v| v as usize);
        // SAFETY: both fresh owner records are live on the same heap.
        // Generated code retains one reference for each live scan row.
        unsafe {
            (*(tokens[5] as *mut Owner)).references = 1;
            (*(counts[5] as *mut Owner)).references = 1;
        }
        let held = (case == "storage").then(|| {
            budget
                .reserve_capacity(budget.limit_bytes() - budget.used_bytes())
                .unwrap()
        });
        DENY_SPAWN.with(|slot| slot.set((case == "spawn").then_some(0)));
        let before = budget.used_bytes();
        let addr = ptr::from_mut(&mut heap).cast::<c_void>();
        let mut reply = [u64::MAX; 3];
        with_windows(
            layout,
            &data,
            &budget,
            noop_history_fill,
            Some(queries),
            |window| {
                // Only this test waits. Production consumers must remain free
                // to take a serial fill immediately when a page is unavailable.
                if expected.installed != 0 {
                    let deadline = Instant::now() + Duration::from_secs(30);
                    while window.page(BASE / TILE).is_none() {
                        assert!(Instant::now() < deadline, "no prepared history page");
                        thread::yield_now();
                    }
                }
                let _activation = Activation(
                    ACTIVE.with(|active| active.replace((addr, ptr::from_mut(window).cast()))),
                );
                let mut scratch = 0;
                // SAFETY: the scope owns the live heap token, input and two
                // disjoint exclusive rows until all workers have joined.
                let status = unsafe {
                    mech_compact_sliding_history_fill(
                        addr,
                        fill.as_ptr().cast(),
                        &mut scratch,
                        noop_history_fill,
                    )
                };
                assert_eq!(status.status, 0);
                let floor = if case == "floor" { 4 } else { 3 };
                // SAFETY: the input is immutable throughout the pin and apply.
                let pin = unsafe {
                    mech_compact_pin_prepared_matches(
                        addr,
                        data.as_ptr(),
                        data.len(),
                        THROUGH,
                        BASE,
                        floor,
                    )
                };
                if pin.is_null() {
                    return;
                }
                // An exact upper boundary excludes the first eight-byte match.
                let limit = BASE
                    + match case {
                        "boundary" => 8,
                        "two-groups" => 65,
                        _ => 33,
                    };
                let packet = [
                    data.as_ptr() as usize,
                    data.len(),
                    THROUGH,
                    BASE,
                    BASE,
                    limit,
                    floor as usize,
                    tokens[0],
                    0,
                    tokens[2],
                    tokens[5],
                    counts[0],
                    352,
                    counts[2],
                    counts[5],
                    0,
                ];
                // SAFETY: both owners are live on this heap, initialized with
                // zeroes and disjoint from the pinned input and reply.
                let applied = unsafe {
                    mech_compact_apply_prepared_matches(addr, packet.as_ptr(), reply.as_mut_ptr())
                };
                assert_eq!(applied, expected.applied as u64);
            },
        )
        .unwrap();
        DENY_SPAWN.with(|slot| slot.set(None));
        let usage = USAGE.with(Cell::get);
        println!("history {case} {usage:?}");
        assert_eq!(usage, expected);
        assert_eq!(
            reply,
            if usage.applied == 0 {
                [u64::MAX; 3]
            } else {
                let tokens = usage.tokens as u64;
                [BASE as u64 + 8 * tokens, tokens, tokens]
            }
        );
        // SAFETY: zeroed owned rows remain live after the worker joins.
        let frequencies = unsafe { slice::from_raw_parts(counts[0] as *const u32, 352) };
        for (lane, &value) in frequencies.iter().enumerate() {
            let expected = if matches!(lane, 305 | 351) {
                usage.tokens
            } else {
                0
            };
            assert_eq!(value as usize, expected);
        }
        assert_eq!(budget.used_bytes(), before);
        drop(held);
        heap.discard_private();
        assert_eq!(budget.used_bytes(), baseline);
    }
    drop(heap);
    assert_eq!(budget.used_bytes(), 0);
}
