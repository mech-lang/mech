//! Scoped preparation of complete, source-certified sliding history fills.
use super::{Heap, NativeStatus, Owner};
#[path = "sliding_match_groups.rs"]
mod groups;
use mech_core::{ManagedMemoryBudget, ManagedMemoryReservation};
use std::{
    alloc::{Layout, alloc_zeroed},
    cell::Cell,
    ffi::c_void,
    mem::MaybeUninit,
    ptr::{self, NonNull},
    slice,
    sync::{
        Condvar, Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
};

const INPUT_RESERVE: usize = 4;
const STRIPE_PAGES: usize = 8;
const LEAD_PAGES: usize = 48;
const MAX_WORKERS: usize = LEAD_PAGES / STRIPE_PAGES;

/// The source stores a length below a distance and a block-relative position.
/// Distances cross the query boundary as halfwords. The adjacent shifts must
/// leave the whole halfword intact and reserve at least one bit for position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "canonical-native-program", derive(serde::Serialize))]
pub(in crate::native_artifact) struct RelativeFields {
    distance: u32,
    position: u32,
}

impl RelativeFields {
    pub const fn new(distance: u64, position: u64) -> Option<Self> {
        Self::bounded(distance, position, u16::MAX as u64)
    }

    pub const fn bounded(distance: u64, position: u64, max_gap: u64) -> Option<Self> {
        if distance == 0 || distance >= position || position >= u64::BITS as u64 {
            return None;
        }
        let fields = Self { distance: distance as u32, position: position as u32 };
        if max_gap > fields.distance_mask() {
            return None;
        }
        Some(fields)
    }

    pub const fn length_mask(self) -> u64 {
        (1 << self.distance) - 1
    }

    pub const fn distance_mask(self) -> u64 {
        (1 << (self.position - self.distance)) - 1
    }

    pub const fn position_limit(self) -> u64 {
        u64::MAX >> self.position
    }

    #[cfg(feature = "canonical-native-program")]
    pub const fn shifts(self) -> [u64; 2] {
        [self.distance as u64, self.position as u64]
    }
}

/// The schedule partitions a bounded lead ring into whole stripes.
pub fn supports_history_workers(workers: usize) -> bool {
    (1..=MAX_WORKERS).contains(&workers) && MAX_WORKERS % workers == 0
}

// The ordinal and patch index must both fit in a halfword. Two aligned
// tiles form an epoch. Each bank must retain at least one epoch of links.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "canonical-native-program", derive(serde::Serialize))]
pub(in crate::native_artifact) struct HistoryLayout {
    pub window: usize,
    pub bank: usize,
    pub row: usize,
    pub tile: usize,
    pub workers: usize,
}

impl HistoryLayout {
    pub fn new(window: usize, row: usize, workers: usize) -> Option<Self> {
        let bank = row.checked_sub(window)?;
        if !window.is_power_of_two() || window < 2 * INPUT_RESERVE
            || window > (usize::from(u16::MAX) + 1) / 2
            || !bank.is_power_of_two() || bank < window
            || row / 4 > usize::from(u16::MAX) + 1
            || !supports_history_workers(workers)
        {
            return None;
        }
        Some(Self { window, bank, row, tile: window / 2, workers })
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn schedule(self, workers: usize) -> Option<Self> {
        Self::new(self.window, self.row, workers)
    }

    #[cfg(feature = "canonical-native-program")]
    pub fn permits(self, selected: Self) -> bool {
        self.schedule(selected.workers) == Some(selected)
    }

    pub fn minimum(self) -> usize { 2 * self.window + INPUT_RESERVE }
    fn patches(self) -> usize { self.row / 8 }
    fn meta(self) -> usize { (self.row + 2 * self.tile) / 4 }
    fn words(self) -> usize { self.meta() + 1 }
    fn scratch(self) -> usize { self.row / 2 }
    fn marker(self) -> u64 { (self.window as u64) * 0x0001_0001_0001_0001 }

    // Pass geometry by value. Reject noncanonical encodings before any
    // allocation, indexing or borrow of the invocation's input.
    pub fn packed(self) -> i64 {
        self.window as i64 | ((self.row as i64) << 16) | ((self.workers as i64) << 36)
    }

    fn unpack(word: i64) -> Option<Self> {
        let layout = Self::new((word & 0xffff) as usize, ((word >> 16) & 0xfffff) as usize,
                               (word >> 36) as usize)?;
        (layout.packed() == word).then_some(layout)
    }
}

const WORKER_STACK: usize = 64 * 1024;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) const HOST_SCOPE_STACK: u64 = 32 * 1024;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) const PREPARED_CALL_STACK: u64 = 8 * 1024;
// Halfword ordinals give an upper bound of 2^14 positions per tile.
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) const PREPARED_APPLY_WORK: u64 = 256 * (1 << (u16::BITS - 2));

type Fill = unsafe extern "C" fn(*mut c_void, *const u64, *mut u64) -> NativeStatus;
type Entry = unsafe extern "C" fn(*mut c_void, *const u64, *mut u64) -> NativeStatus;

// Only the calling thread observes the heap token and reader pointer. The
// scope restores any previous activation before the reader borrow ends.
thread_local! {
    static ACTIVE: Cell<(*mut c_void, *mut c_void)> = const {
        Cell::new((ptr::null_mut(), ptr::null_mut()))
    };
}

struct Activation((*mut c_void, *mut c_void));
impl Drop for Activation {
    fn drop(&mut self) {
        ACTIVE.with(|active| active.set(self.0));
    }
}

fn patch_index(page: &[u64], ordinal: usize) -> usize {
    // The patch list is written as native-endian halfwords into word storage.
    let lane = ordinal & 3;
    let bytes = page[ordinal / 4].to_ne_bytes();
    u16::from_ne_bytes([bytes[2 * lane], bytes[2 * lane + 1]]) as usize
}

struct Storage {
    words: Box<[u64]>,
    _claim: ManagedMemoryReservation,
}

impl Storage {
    fn new(budget: &ManagedMemoryBudget, words: usize, workers: usize) -> Option<Self> {
        let layout = Layout::array::<u64>(words).ok()?;
        let backing = layout.size().checked_add(workers * WORKER_STACK)?;
        let claim = budget.reserve_capacity(u64::try_from(backing).ok()?).ok()?;
        // SAFETY: a nonempty, checked array layout. All zeros are valid u64
        // words. The box owns exactly that allocation until storage drops.
        let raw = NonNull::new(unsafe { alloc_zeroed(layout) })?.cast::<u64>();
        let slice = ptr::slice_from_raw_parts_mut(raw.as_ptr(), words);
        let words = unsafe { Box::from_raw(slice) };
        Some(Self {
            words,
            _claim: claim,
        })
    }
}

// Keep both predictions made at issue time. Learn at most once from each
// published page. No counts or predictions survive the synchronous call.
#[derive(Clone, Copy)]
struct Forecast {
    sample: u16,
    previous: u16,
}

impl Forecast {
    fn choose(sample: u64, history: usize) -> Option<(Self, u64)> {
        let previous = history as u16;
        let use_previous = (history >> u16::BITS) != 0;
        let issued = Self { sample: u16::try_from(sample).ok()?, previous };
        let floor = if use_previous && previous != 0 { u64::from(previous) } else { sample };
        Some((issued, floor))
    }

    fn observe(self, live: u16, score: &mut i64) -> usize {
        if self.previous != 0 {
            let change = i64::from(self.previous == live) - i64::from(self.sample == live);
            *score = score.saturating_add(change);
        }
        usize::from(live) | (usize::from(*score > 0) << u16::BITS)
    }
}

struct Slot<'a> {
    forecast: Option<Forecast>,
    page: Option<usize>,
    words: &'a mut [u64],
}
struct Shared<'a> {
    history: AtomicUsize,
    layout: HistoryLayout,
    slots: [Mutex<Slot<'a>>; LEAD_PAGES],
    frontier: AtomicUsize,
    end: usize,
    closed: AtomicBool,
    advance: Mutex<()>,
    changed: Condvar,
}

impl Shared<'_> {
    // One consumer advances monotonically. Publish and wake while sharing
    // the wait mutex so neither retirement nor shutdown can be lost.
    fn publish(&self, page: Option<usize>) {
        let _guard = self.advance.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(page) = page {
            self.frontier.store(page, Ordering::Release);
        } else {
            self.closed.store(true, Ordering::Release);
        }
        self.changed.notify_all();
    }

    fn ready(&self, page: usize) -> Option<usize> {
        let allowed = || page < self.frontier.load(Ordering::Acquire) + LEAD_PAGES;
        if !allowed() {
            let lock = self.advance.lock().ok()?;
            let _guard = self
                .changed
                .wait_while(lock, |_| !self.closed.load(Ordering::Acquire) && !allowed())
                .ok()?;
        }
        (!self.closed.load(Ordering::Acquire)).then(|| self.frontier.load(Ordering::Acquire))
    }
}
struct Consumer<'s, 'a> {
    score: i64,
    plan: Option<groups::Plan<'a>>,
    // The source may choose a different scan inside the same entry.
    // Only demand for a history page starts optional producers.
    start: Cell<Option<&'s mut dyn FnMut()>>,
    shared: &'s Shared<'a>,
    input: &'s [u8],
    pinned: Option<MutexGuard<'s, Slot<'a>>>,
}

impl<'s, 'a> Consumer<'s, 'a> {
    fn page(&self, page: usize) -> Option<MutexGuard<'s, Slot<'a>>> {
        if let Some(start) = self.start.take() {
            start();
        }
        if page < 2 || page >= self.shared.end {
            return None;
        }
        let shared = self.shared;
        let previous = shared.frontier.load(Ordering::Relaxed);
        if page < previous {
            return None;
        }
        if page > previous {
            shared.publish(Some(page));
        }
        let slot = shared.slots[page % LEAD_PAGES].try_lock().ok()?;
        (slot.page == Some(page)).then_some(slot)
    }

    fn pin(&mut self, source: *const u8, len: usize, through: usize, position: usize, floor: u64) -> Option<*const u64> {
        let layout = self.shared.layout;
        let page = position / layout.tile;
        if !ptr::eq(source, self.input.as_ptr()) || len != self.input.len()
            || (page + 1).checked_mul(layout.tile) != Some(through)
        {
            self.pinned.take();
            return None;
        }
        // Keep the published slot pinned while this scan stays on its page.
        if self.pinned.as_ref().and_then(|slot| slot.page) != Some(page) {
            self.pinned.take();
            self.pinned = self.page(page);
            if let Some(forecast) = self.pinned.as_mut().and_then(|slot| slot.forecast.take())
                && let Ok(live) = u16::try_from(floor)
                && self.plan.is_some_and(|plan| (1..plan.widths.len()).contains(&usize::from(live)))
            {
                // A stale hint can cost a refusal only. Both live checks are
                // independent of this value and the slot remains pinned.
                self.shared.history.store(forecast.observe(live, &mut self.score), Ordering::Relaxed);
            }
        }
        let slot = self.pinned.as_ref()?;
        let records = slot.words.get(layout.words()..)?;
        let (&prepared_floor, index) = records.split_first()?;
        #[cfg(test)]
        if floor == 0 || prepared_floor != floor {
            tests::observe(|audit| audit.floor_misses += 1);
        }
        (floor != 0 && prepared_floor == floor).then(|| index.as_ptr())
    }

    /// A borrow cannot escape this callback or overlap the next retirement.
    /// Missing or late pages take the ordinary scan. No producer can take
    /// an exclusive loan of these words until the callback returns.
    fn with_page<R>(
        &mut self,
        input: &[u8],
        page: usize,
        use_page: impl FnOnce(&[u64]) -> R,
    ) -> Option<R> {
        if !ptr::eq(input, self.input) {
            return None;
        }
        if let Some(slot) = self.pinned.as_ref().filter(|slot| slot.page == Some(page)) {
            return Some(use_page(slot.words));
        }
        let slot = self.page(page)?;
        Some(use_page(slot.words))
    }
}

struct Close<'s, 'a>(&'s Shared<'a>);
impl Drop for Close<'_, '_> {
    fn drop(&mut self) {
        self.0.publish(None);
    }
}

/// An unavailable reservation leaves all slots unpublished. On a partial
/// spawn, close the producers and use the ordinary fill for absent pages.
/// Never retry a consumer once it has entered.
/// Normal return, early refusal and unwind all close the workers first.
fn with_windows<R>(
    layout: HistoryLayout,
    data: &[u8],
    budget: &ManagedMemoryBudget,
    refill: Fill,
    queries: Option<groups::Queries<'_>>,
    consume: impl FnOnce(&mut Consumer<'_, '_>) -> R,
) -> Option<R> {
    if data.len() < layout.minimum() {
        return None;
    }
    let end = (data.len() - INPUT_RESERVE) / layout.tile;
    let (page_words, scratch_words) = if let Some(query) = queries {
        (layout.words() + groups::words(layout.tile), layout.scratch() + groups::token_words(layout.tile, query.plan.minimum))
    } else {
        (layout.words(), layout.scratch())
    };
    // Only pages below end can be addressed. Beyond one lead window
    // slots wrap modulo LEAD_PAGES, as in the full-size schedule.
    let page_storage = end.min(LEAD_PAGES) * page_words;
    let (workers, _) = stripes(layout, end);
    // Some paths never request history. Keep the budget untouched until the
    // first read. Storage outlives every slot and all scoped workers.
    let mut storage = None;
    let shared = Shared {
        history: AtomicUsize::new(0),
        layout,
        slots: std::array::from_fn(|_| {
            Mutex::new(Slot {
                page: None,
                forecast: None,
                words: &mut [],
            })
        }),
        frontier: AtomicUsize::new(0),
        end,
        closed: AtomicBool::new(false),
        advance: Mutex::new(()),
        changed: Condvar::new(),
    };
    thread::scope(|scope| {
        let shared = &shared;
        let close = Close(shared);
        let mut joins: [Option<thread::ScopedJoinHandle<'_, ()>>; MAX_WORKERS] =
            std::array::from_fn(|_| None);
        let mut pending = Some(&mut storage);
        let mut start = || {
            let Some(storage) = pending.take() else { return };
            let Some(backing) = Storage::new(budget, page_storage + workers * scratch_words, layout.workers) else {
                #[cfg(test)]
                tests::observe(|audit| audit.storage_refusals += 1);
                return;
            };
            let (pages, scratch) = storage.insert(backing).words.split_at_mut(page_storage);
            // No producer exists yet. An unpublished slot is never readable.
            for (slot, words) in shared.slots.iter().zip(pages.chunks_exact_mut(page_words)) {
                let Ok(mut slot) = slot.try_lock() else { return };
                slot.words = words;
            }
            for (worker, words) in scratch.chunks_exact_mut(scratch_words).enumerate() {
                let task = move || produce(data, worker, shared, refill, queries, words);
                let spawn = || thread::Builder::new()
                    .stack_size(WORKER_STACK)
                    .spawn_scoped(scope, task);
                #[cfg(test)]
                let spawn = if DENY_SPAWN.with(|slot| slot.get()) == Some(worker) {
                    Err(std::io::Error::other("injected spawn failure"))
                } else {
                    spawn()
                };
                #[cfg(not(test))]
                let spawn = spawn();
                let Ok(handle) = spawn else {
                    #[cfg(test)]
                    tests::observe(|audit| audit.spawn_refusals += 1);
                    shared.publish(None);
                    return;
                };
                joins[worker] = Some(handle);
            }
        };
        // A competing index build may consume the input without a single
        // history read. Defer optional work while both routes are possible.
        // Outside the index range, overlap setup with the initial serial scan.
        let pending = if data.len() > super::indexed_history::INDEX_INPUT_MAX {
            start();
            None
        } else {
            Some(&mut start as &mut dyn FnMut())
        };
        let answer = consume(&mut Consumer {
            score: 0,
            plan: queries.map(|q| q.plan),
            start: Cell::new(pending),
            shared,
            input: data,
            pinned: None,
        });
        drop(close);
        for handle in joins.into_iter().flatten() {
            if let Err(error) = handle.join() {
                std::panic::resume_unwind(error);
            }
            #[cfg(test)]
            tests::observe(|audit| audit.workers += 1);
        }
        Some(answer)
    })
}

fn prepare_heads(layout: HistoryLayout, heads: &[u16], begin: usize, page: &mut [u64]) {
    let values = page.as_mut_ptr();
    let indices = unsafe { values.add(layout.patches()).cast::<u16>() };
    // A head written during this bank has bit 15 set. For the second
    // bank in an epoch it also has bit 14 set.
    let first_bank = if begin & layout.tile == 0 { layout.marker() } else { 0 };
    let mut count = 0;
    for index in 0..layout.row / 4 {
        let block = unsafe { ptr::read_unaligned(heads.as_ptr().add(index * 4).cast::<u64>()) };
        let active = block & ((block << 1) | first_bank) & layout.marker() != 0;
        if count == layout.patches() {
            if !active {
                continue;
            }
            // As before, only the first excess patch requires a full row.
            unsafe { ptr::copy_nonoverlapping(heads.as_ptr(), values.cast::<u16>(), layout.row) };
            page[layout.meta()] = u64::MAX;
            return;
        }
        // Fill the next free cell speculatively. Both arrays have space
        // for layout.patches() cells. The published count advances only
        // for a live patch, so an inactive cell is never consumed.
        unsafe {
            values.add(count).write(block);
            indices.add(count).write(index as u16);
        }
        count += usize::from(active);
    }
    page[layout.meta()] = count as u64;
}

struct Page<'a> {
    layout: HistoryLayout,
    base: usize,
    words: &'a [u64],
}
impl Page<'_> {
    /// Install after the serial caller's ordinary epoch rebase. The two
    /// history banks correspond to exactly this aligned, complete fill.
    fn install_rows(
        &self,
        start: usize,
        stop: usize,
        heads: &mut [u16],
        history: &mut [u16],
    ) -> bool {
        let layout = self.layout;
        if start != self.base
            || stop != self.base + layout.tile
            || heads.len() != layout.row
            || history.len() != layout.row
        {
            return false;
        }
        let meta = self.words[layout.meta()];
        let snapshot = &self.words[..layout.meta()];
        let patches = &snapshot[layout.patches()..layout.row / 4];
        if meta != u64::MAX
            && (meta > layout.patches() as u64
                || (0..meta as usize).any(|i| patch_index(patches, i) >= layout.row / 4))
        {
            return false;
        }
        fn bank(words: &[u64]) -> &[u16] {
            // SAFETY: the producer writes native, initialized, aligned rows.
            // Each u64 contains exactly four contiguous u16 elements.
            unsafe { std::slice::from_raw_parts(words.as_ptr().cast(), words.len() * 4) }
        }
        if meta == u64::MAX {
            heads.copy_from_slice(bank(&snapshot[..layout.row / 4]));
        } else {
            for i in 0..meta as usize {
                let at = 4 * patch_index(patches, i);
                heads[at..at + 4].copy_from_slice(bank(&snapshot[i..i + 1]));
            }
        }
        let (long, short) = bank(&snapshot[layout.row / 4..]).split_at(layout.tile);
        let a = start & (layout.bank - 1);
        let b = layout.bank + (start & (layout.window - 1));
        history[a..a + layout.tile].copy_from_slice(long);
        history[b..b + layout.tile].copy_from_slice(short);
        true
    }
}
const PACKET_WORDS: usize = 18;


/// The packet still belongs to the synchronous original invocation. All
/// pointer lanes must have been proved by the compiler's typed packet bind
/// and owner guards. In particular both writable rows are initialized and
/// remain live through the call. An unrecognized geometry takes the serial
/// fill before any array is changed.
unsafe fn install_packet(
    consumer: &mut Consumer<'_, '_>,
    data: &[u8],
    packet: &[usize; PACKET_WORDS],
) -> bool {
    let [
        start,
        stop,
        heads,
        head_len,
        head_rows,
        head_cols,
        links,
        link_len,
        link_rows,
        link_cols,
        source,
        source_len,
        source_rows,
        source_cols,
        _,
        _,
        head_cap,
        link_cap,
    ] = *packet;

    let layout = consumer.shared.layout;
    if start < layout.window
        || start % layout.tile != 0
        || start.checked_add(layout.tile) != Some(stop)
        || source != data.as_ptr().addr()
        || source_len != data.len()
        || source_rows != 1
        || source_cols != source_len
        || [head_len, link_len, head_cols, link_cols] != [layout.row; 4]
        || [head_rows, link_rows] != [1; 2]
        || head_cap < head_len
        || link_cap < link_len
        || heads == 0
        || links == 0
        || heads % align_of::<u16>() != 0
        || links % align_of::<u16>() != 0
    {
        return false;
    }

    let Some(head_end) = heads.checked_add(layout.row * size_of::<u16>()) else {
        return false;
    };
    let Some(link_end) = links.checked_add(layout.row * size_of::<u16>()) else {
        return false;
    };
    let Some(source_end) = source.checked_add(source_len) else {
        return false;
    };
    let disjoint = |a, ae, b, be| ae <= b || be <= a;
    if !disjoint(heads, head_end, links, link_end)
        || !disjoint(heads, head_end, source, source_end)
        || !disjoint(links, link_end, source, source_end)
    {
        return false;
    }

    // The page borrow is scoped to this call. On a late page the original
    // phase receives the unchanged argument packet and original rows.
    consumer
        .with_page(data, start / layout.tile, |words| {
            let page = Page { layout, base: start, words };
            // SAFETY: the compiler established the two exclusive live rows.
            // The geometry checks above establish the complete fixed extents.
            let heads =
                unsafe { slice::from_raw_parts_mut(ptr::with_exposed_provenance_mut(heads), layout.row) };
            let links =
                unsafe { slice::from_raw_parts_mut(ptr::with_exposed_provenance_mut(links), layout.row) };
            page.install_rows(start, stop, heads, links)
        })
        .unwrap_or(false)
}

fn stripes(layout: HistoryLayout, end: usize) -> (usize, usize) {
    let pages = end - layout.window / layout.tile;
    let workers = (pages / (layout.window / layout.tile)).min(layout.workers);
    (workers, pages.div_ceil(workers).min(STRIPE_PAGES))
}

fn produce(
    data: &[u8],
    worker: usize,
    shared: &Shared<'_>,
    refill: Fill,
    queries: Option<groups::Queries<'_>>,
    words: &mut [u64],
) {
    let layout = shared.layout;
    let (words, tokens) = words.split_at_mut(layout.scratch());
    let (heads, links) = {
        // SAFETY: these two exclusive U16 rows exactly cover the worker's
        // initialized word scratch allocation.
        let rows = unsafe { slice::from_raw_parts_mut(words.as_mut_ptr().cast::<u16>(), 2 * layout.row) };
        rows.split_at_mut(layout.row)
    };
    let (workers, stripe) = stripes(layout, shared.end);
    let first_page = layout.window / layout.tile + worker * stripe;
    for start in (first_page..shared.end).step_by(workers * stripe) {
        let end = (start + stripe).min(shared.end);
        if shared.closed.load(Ordering::Acquire) {
            return;
        }
        if end <= shared.frontier.load(Ordering::Acquire) {
            continue;
        }
        let left = start * layout.tile - layout.window;
        let mut indexed = left;
        heads.fill(0);
        links.fill(0);

        for index in start..end {
            let Some(frontier) = shared.ready(index) else {
                return;
            };
            let begin = index * layout.tile;
            let through = begin + layout.tile;
            for at in (indexed..through).step_by(layout.tile) {
                if at != left && at % layout.window == 0 {
                    for head in heads.iter_mut() {
                        *head = head.saturating_sub(layout.window as u16);
                    }
                }
                let args = [
                    at,
                    at + layout.tile,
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
                let mut out = 0u64;
                // SAFETY: the selected leaf needs only this packet and the
                // supplied slices. It has no heap effects and cannot retain
                // a pointer. The complete page reserves four lookahead bytes.
                let status = unsafe { refill(ptr::null_mut(), args.as_ptr().cast(), &mut out) };
                if status.status != 0 {
                    return;
                }
            }
            indexed = through;
            if index < frontier {
                continue;
            }
            let Ok(mut slot) = shared.slots[index % LEAD_PAGES].lock() else {
                return;
            };
            let slot = &mut *slot;
            slot.page = None;
            let page = &mut *slot.words;
            let long = begin & (layout.bank - 1);
            let short = layout.bank + (begin & (layout.window - 1));
            prepare_heads(layout, heads, begin, page);
            // SAFETY: the initialized word storage contains exactly two layout.tile
            // regions after the heads, both disjoint from the worker row.
            let snapshot = unsafe {
                slice::from_raw_parts_mut(page.as_mut_ptr().cast::<u16>(), layout.meta() * 4)
            };
            snapshot[layout.row..layout.row + layout.tile].copy_from_slice(&links[long..long + layout.tile]);
            snapshot[layout.row + layout.tile..layout.row + 2 * layout.tile].copy_from_slice(&links[short..short + layout.tile]);
            slot.forecast = queries.and_then(|queries| {
                let history = if queries.feedback { shared.history.load(Ordering::Relaxed) } else { 0 };
                let forecast = queries.prepare(
                    layout, data, links, begin, through, history, tokens, &mut page[layout.words()..],
                )?;
                queries.feedback.then_some(forecast)
            });
            slot.page = Some(index);
        }
    }
}

/// Invoke one checked root while workers prepare history pages from its
/// immutable loan. A declined reservation or spawn enters the same root
/// with the ordinary serial fills.
///
/// # Safety
/// The two callbacks and both packets must be bound by checked emission.
/// The byte loan is immutable and valid for the whole synchronous call.
/// The fill callback must require no heap and must not retain any pointer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_with_sliding_history_v2(
    heap: *mut c_void,
    input: *const u64,
    output: *mut u64,
    entry: Entry,
    fill: Fill,
    geometry: i64,
    bytes: *const u8,
    len: usize,
) -> NativeStatus {
    unsafe { with_scope(heap, input, output, entry, fill, geometry, bytes, len, None) }
}

/// Prepare history and complete match groups from the checked byte loan.
///
/// # Safety
/// The adapter binds the root, fill, sampler and both read-only queries
/// to this invocation. The aligned table holds four bounds, two shifts and a policy followed by
/// exactly maximum + 1 width symbols and one window of distance symbols.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_with_prepared_matches_v6(
    heap: *mut c_void,
    input: *const u64,
    output: *mut u64,
    entry: Entry,
    fill: Fill,
    primary: groups::Probe,
    lazy: groups::Probe,
    sample: groups::Sample,
    table: *const u64,
    geometry: i64,
    bytes: *const u8,
    len: usize,
) -> NativeStatus {
    let Some(layout) = HistoryLayout::unpack(geometry) else {
        return unsafe { entry(heap, input, output) };
    };
    // SAFETY: the certified adapter provides a read-only, aligned constant.
    // The selected call binds the exact symbol rows and all three callbacks.
    let [minimum, maximum, cap, guard, distance, position, feedback] =
        unsafe { table.cast::<[u64; 7]>().read() };
    let Some(fields) = RelativeFields::new(distance, position) else {
        return unsafe { entry(heap, input, output) };
    };
    if minimum == 0 || !(minimum..=fields.length_mask()).contains(&maximum)
        || feedback > 1 || maximum > guard || cap < 2 || guard >= layout.tile as u64
        || layout.tile as u64 > fields.position_limit()
    {
        return unsafe { entry(heap, input, output) };
    }
    let n = maximum as usize + 1;
    let symbols = unsafe { slice::from_raw_parts(table.add(7).cast::<u16>(), n + layout.window) };
    let (widths, distances) = symbols.split_at(n);
    let plan = groups::Plan { fields, minimum: minimum as usize, widths, distances, cap: cap as usize, guard: guard as usize };
    let queries = groups::Queries { primary, lazy, plan, sample, feedback: feedback != 0 };
    unsafe { with_scope(heap, input, output, entry, fill, geometry, bytes, len, Some(queries)) }
}

unsafe fn with_scope(
    heap: *mut c_void,
    input: *const u64,
    output: *mut u64,
    entry: Entry,
    fill: Fill,
    geometry: i64,
    bytes: *const u8,
    len: usize,
    queries: Option<groups::Queries<'_>>,
) -> NativeStatus {
    let serial = || unsafe { entry(heap, input, output) };
    let Some(layout) = HistoryLayout::unpack(geometry) else { return serial() };
    if len < layout.minimum() || len > isize::MAX as usize || bytes.is_null() {
        return serial();
    }
    // SAFETY: heap is the current checked adapter's exclusive context.
    let budget = unsafe { heap.cast::<Heap<'_>>().as_mut() }
        .and_then(Heap::bounded_mut)
        .and_then(|bounded| bounded.infrastructure.as_ref())
        .map(ManagedMemoryReservation::budget);
    let Some(budget) = budget else {
        return serial();
    };
    // SAFETY: the bound loan stays immutable through the final worker join.
    let data = unsafe { slice::from_raw_parts(bytes, len) };
    with_windows(layout, data, &budget, fill, queries, |window| {
        let window = ptr::from_mut(window).cast();
        let _activation = Activation(ACTIVE.with(|active| active.replace((heap, window))));
        serial()
    })
    .unwrap_or_else(serial)
}

/// Reuse a complete page after the original phase's bounds and owner guard.
///
/// # Safety
/// The checked phase packet supplies live, exclusive history rows and the
/// currently borrowed input. The serial target must use this same packet.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_sliding_history_fill(
    heap: *mut c_void,
    input: *const u64,
    output: *mut u64,
    serial: Fill,
) -> NativeStatus {
    let (active_heap, reader) = ACTIVE.with(Cell::get);
    if !reader.is_null() && heap == active_heap {
        // SAFETY: the scope lent this reader to this exact heap on the
        // current thread. The input packet remains valid through the phase.
        let reader = unsafe { &mut *reader.cast::<Consumer<'_, '_>>() };
        let words = unsafe { &*input.cast::<[usize; PACKET_WORDS]>() };
        let data = reader.input;
        if unsafe { install_packet(reader, data, words) } {
            #[cfg(test)]
            tests::observe(|audit| audit.installed += 1);
            return NativeStatus {
                status: 0,
                origin: 0,
            };
        }
    }
    #[cfg(test)]
    tests::observe(|audit| audit.serial_fills += 1);
    unsafe { serial(heap, input, output) }
}

/// The index belongs to the scope's current pinned page. Its lifetime ends
/// at the next pin on this heap or when the synchronous scope ends.
///
/// # Safety
/// Generated code may only read the returned index within its checked page.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_pin_prepared_matches(
    heap: *mut c_void,
    data: *const u8,
    length: usize,
    through: usize,
    position: usize,
    floor: u64,
) -> *const u64 {
    let (active, reader) = ACTIVE.with(Cell::get);
    if reader.is_null() || heap != active {
        return ptr::null();
    }
    let consumer = unsafe { &mut *reader.cast::<Consumer<'_, '_>>() };
    consumer.pin(data, length, through, position, floor).unwrap_or(ptr::null())
}

const MATCH_PACKET_WORDS: usize = 16;

pub(super) unsafe fn exclusive_span<T>(
    heap: &Heap<'_>,
    address: usize,
    capacity: usize,
    owner: usize,
) -> Option<*mut T> {
    if address == 0 || address % align_of::<T>() != 0 || owner == 0 || owner % align_of::<Owner>() != 0
        || capacity > isize::MAX as usize / size_of::<T>()
    {
        return None;
    }
    let pointer = ptr::with_exposed_provenance_mut::<Owner>(owner);
    // SAFETY: the compiler proved this is the current live descriptor in
    // the caller's row. Recheck the writable backing and heap membership.
    let live = unsafe { &*pointer };
    (heap.owner_at(live.slot) == Some(pointer)
        && live.references == 1
        && live.data.addr() == address
        && live.capacity >= capacity
        && live.stride == size_of::<T>())
        .then(|| live.data.cast::<T>())
}

unsafe fn apply_packet(
    heap: &Heap<'_>,
    consumer: &Consumer<'_, '_>,
    packet: &[usize; MATCH_PACKET_WORDS],
) -> Option<groups::State> {
    let &[
        data, length, through, position, begin, limit, floor,
        tokens, size, capacity, token_owner,
        counts, count_len, count_capacity, count_owner, observations,
    ] = packet;
    if data != consumer.input.as_ptr().addr() || length != consumer.input.len()
        || count_capacity < count_len
        || size > capacity || limit > length || position >= limit || position >= through
        || token_owner == count_owner
    {
        return None;
    }
    let layout = consumer.shared.layout;
    let page = consumer.pinned.as_ref()?;
    let base = page.page?.checked_mul(layout.tile)?;
    let records = page.words.get(layout.words()..)?;
    let page_input = consumer.input.get(base..base.checked_add(layout.tile)?)?;
    let scan = groups::Scan { begin, stop: limit, indexed_through: through, floor: floor as u64 };
    let view = groups::PageView::at(consumer.plan?, records, page_input, base, &scan)?;
    let token_ptr = unsafe { exclusive_span::<MaybeUninit<u64>>(heap, tokens, capacity, token_owner)? };
    let count_ptr = unsafe { exclusive_span::<u32>(heap, counts, count_capacity, count_owner)? };
    let token_end = tokens.checked_add(capacity * size_of::<u64>())?;
    let count_end = counts.checked_add(count_len * size_of::<u32>())?;
    let input_end = data.checked_add(length)?;
    let disjoint = |a, ae, b, be| ae <= b || be <= a;
    if !disjoint(tokens, token_end, counts, count_end)
        || !disjoint(tokens, token_end, data, input_end)
        || !disjoint(counts, count_end, data, input_end)
    {
        return None;
    }
    let state = groups::State { position, tokens: size, observations: observations as u64 };
    // SAFETY: the current checked caller loans disjoint exclusive owners.
    // Token slots beyond size are uninitialized and are only written.
    let tokens = unsafe { slice::from_raw_parts_mut(token_ptr, capacity) };
    let counts = unsafe { slice::from_raw_parts_mut(count_ptr, count_len) };
    view.consume(&scan, state, tokens, counts)
}

/// Apply only complete matches before the caller's live phase boundary.
///
/// # Safety
/// The checked caller supplies the current row descriptors and an exclusive
/// three-word reply slot. The input packet is valid for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_apply_prepared_matches(
    heap: *mut c_void,
    packet: *const usize,
    reply: *mut u64,
) -> u64 {
    let (active, reader) = ACTIVE.with(Cell::get);
    if reader.is_null() || heap != active {
        return 0;
    }
    let consumer = unsafe { &*reader.cast::<Consumer<'_, '_>>() };
    let heap = unsafe { &*heap.cast::<Heap<'_>>() };
    let packet = unsafe { &*packet.cast::<[usize; MATCH_PACKET_WORDS]>() };
    let Some(next) = (unsafe { apply_packet(heap, consumer, packet) }) else {
        #[cfg(test)]
        tests::observe(|audit| audit.apply_refusals += 1);
        return 0;
    };
    #[cfg(test)]
    tests::observe(|audit| {
        audit.applied += 1;
        audit.tokens += next.tokens - packet[8];
    });
    let result = [next.position as u64, next.tokens as u64, next.observations];
    unsafe { ptr::copy_nonoverlapping(result.as_ptr(), reply, result.len()) };
    1
}

#[cfg(test)]
thread_local! { static DENY_SPAWN: Cell<Option<usize>> = const { Cell::new(None) }; }

#[cfg(test)]
extern "C" fn noop_history_fill(_: *mut c_void, _: *const u64, _: *mut u64) -> NativeStatus {
    NativeStatus {
        status: 0,
        origin: 0,
    }
}

#[cfg(test)]
#[path = "sliding_history_tests.rs"]
mod tests;
