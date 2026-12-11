//! Scoped preparation of complete, source-certified sliding history fills.
use super::{Heap, NativeStatus};
use mech_core::{ManagedMemoryBudget, ManagedMemoryReservation};
use std::{
    alloc::{Layout, alloc_zeroed},
    cell::Cell,
    ffi::c_void,
    ptr::{self, NonNull},
    slice,
    sync::{
        Condvar, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
};

const WINDOW: usize = 32768;
const CHUNK: usize = 16384;
const ROW: usize = 98304;
const INPUT_RESERVE: usize = 4;
const LARGE_ROUTE_BOUNDARY: usize = 1 << 20;
const STRIPE_PAGES: usize = 8;
const LEAD_PAGES: usize = 48;
const HEAD_META: usize = (ROW + 2 * CHUNK) / 4;
const PAGE_WORDS: usize = HEAD_META + 1;
const MAX_HEAD_PATCHES: usize = ROW / 8;
const HEAD_MARKER: u64 = 0x8000_8000_8000_8000;
const WORKERS: usize = 3;
const SCRATCH_WORDS: usize = ROW / 2;
const STORAGE_WORDS: usize = LEAD_PAGES * PAGE_WORDS + WORKERS * SCRATCH_WORDS;
const WORKER_STACK: usize = 64 * 1024;
// The generated fill's selected instruction count is charged separately.
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) const HOST_WORK_PER_PAGE: u64 = 192 * ROW as u64;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) const HOST_SCOPE_STACK: u64 = 32 * 1024;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) const HISTORY_TILE: u64 = CHUNK as u64;

const BACKING: u64 = (STORAGE_WORDS * size_of::<u64>() + WORKERS * WORKER_STACK) as u64;
const _: () = assert!(LEAD_PAGES % (WORKERS * STRIPE_PAGES) == 0 && ROW % 4 == 0);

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
    fn new(budget: &ManagedMemoryBudget) -> Option<Self> {
        let claim = budget.reserve_capacity(BACKING).ok()?;
        let layout = Layout::array::<u64>(STORAGE_WORDS).ok()?;
        // SAFETY: a nonempty, checked array layout. All zeros are valid u64
        // words. The box owns exactly that allocation until storage drops.
        let raw = NonNull::new(unsafe { alloc_zeroed(layout) })?.cast::<u64>();
        let slice = ptr::slice_from_raw_parts_mut(raw.as_ptr(), STORAGE_WORDS);
        let words = unsafe { Box::from_raw(slice) };
        Some(Self {
            words,
            _claim: claim,
        })
    }
}

struct Slot<'a> {
    page: Option<usize>,
    words: &'a mut [u64],
}
struct Shared<'a> {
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
    shared: &'s Shared<'a>,
    input: &'s [u8],
}

impl Consumer<'_, '_> {
    /// A borrow cannot escape this callback or overlap the next retirement.
    /// Missing or late pages take the ordinary scan. No producer can take
    /// an exclusive loan of these words until the callback returns.
    fn with_page<R>(
        &mut self,
        input: &[u8],
        page: usize,
        use_page: impl FnOnce(&[u64]) -> R,
    ) -> Option<R> {
        if !ptr::eq(input, self.input) || page < 2 || page >= self.shared.end {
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
        if slot.page != Some(page) {
            return None;
        }
        Some(use_page(slot.words))
    }
}

struct Close<'s, 'a>(&'s Shared<'a>);
impl Drop for Close<'_, '_> {
    fn drop(&mut self) {
        self.0.publish(None);
    }
}

/// An unavailable optional reservation or failed spawn declines before
/// entering the consumer. Once entered, the consumer runs exactly once.
/// Normal return, early refusal and unwind all close the workers first.
fn with_windows<R>(
    data: &[u8],
    budget: &ManagedMemoryBudget,
    refill: Fill,
    consume: impl FnOnce(&mut Consumer<'_, '_>) -> R,
) -> Option<R> {
    if data.len() <= LARGE_ROUTE_BOUNDARY {
        return None;
    }
    let end = (data.len() - INPUT_RESERVE) / CHUNK;
    let mut storage = Storage::new(budget)?;
    let (pages, scratch) = storage.words.split_at_mut(LEAD_PAGES * PAGE_WORDS);
    let mut pages = pages.chunks_exact_mut(PAGE_WORDS);
    let shared = Shared {
        slots: std::array::from_fn(|_| {
            Mutex::new(Slot {
                page: None,
                words: pages.next().unwrap(),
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
        let mut joins: [Option<thread::ScopedJoinHandle<'_, ()>>; WORKERS] =
            std::array::from_fn(|_| None);
        for (worker, words) in scratch.chunks_exact_mut(SCRATCH_WORDS).enumerate() {
            let task = move || produce(data, worker, shared, refill, words);
            // If spawn fails, Close runs before the scope joins earlier workers.
            joins[worker] = Some(
                thread::Builder::new()
                    .stack_size(WORKER_STACK)
                    .spawn_scoped(scope, task)
                    .ok()?,
            );
        }
        let answer = consume(&mut Consumer {
            shared,
            input: data,
        });
        drop(close);
        for handle in joins.into_iter().flatten() {
            if let Err(error) = handle.join() {
                std::panic::resume_unwind(error);
            }
        }
        Some(answer)
    })
}

fn prepare_heads(heads: &[u16], begin: usize, page: &mut [u64]) {
    let values = page.as_mut_ptr();
    let indices = unsafe { values.add(MAX_HEAD_PATCHES).cast::<u16>() };
    // A head written during this bank has bit 15 set. For the second
    // bank in an epoch it also has bit 14 set.
    let first_bank = if begin & CHUNK == 0 { HEAD_MARKER } else { 0 };
    let mut count = 0;
    for index in 0..ROW / 4 {
        let block = unsafe { ptr::read_unaligned(heads.as_ptr().add(index * 4).cast::<u64>()) };
        if block & ((block << 1) | first_bank) & HEAD_MARKER == 0 {
            continue;
        }
        if count == MAX_HEAD_PATCHES {
            unsafe { ptr::copy_nonoverlapping(heads.as_ptr(), values.cast::<u16>(), ROW) };
            page[HEAD_META] = u64::MAX;
            return;
        }
        unsafe {
            values.add(count).write(block);
            indices.add(count).write(index as u16);
        }
        count += 1;
    }
    page[HEAD_META] = count as u64;
}

struct Page<'a> {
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
        if start != self.base
            || stop != self.base + CHUNK
            || heads.len() != ROW
            || history.len() != ROW
        {
            return false;
        }
        let meta = self.words[HEAD_META];
        let snapshot = &self.words[..HEAD_META];
        let patches = &snapshot[MAX_HEAD_PATCHES..ROW / 4];
        if meta != u64::MAX
            && (meta > MAX_HEAD_PATCHES as u64
                || (0..meta as usize).any(|i| patch_index(patches, i) >= ROW / 4))
        {
            return false;
        }
        fn bank(words: &[u64]) -> &[u16] {
            // SAFETY: the producer writes native, initialized, aligned rows.
            // Each u64 contains exactly four contiguous u16 elements.
            unsafe { std::slice::from_raw_parts(words.as_ptr().cast(), words.len() * 4) }
        }
        if meta == u64::MAX {
            heads.copy_from_slice(bank(&snapshot[..ROW / 4]));
        } else {
            for i in 0..meta as usize {
                let at = 4 * patch_index(patches, i);
                heads[at..at + 4].copy_from_slice(bank(&snapshot[i..i + 1]));
            }
        }
        let (long, short) = bank(&snapshot[ROW / 4..]).split_at(CHUNK);
        let a = start & 65535;
        let b = 65536 + (start & 32767);
        history[a..a + CHUNK].copy_from_slice(long);
        history[b..b + CHUNK].copy_from_slice(short);
        true
    }
}
const PACKET_WORDS: usize = 18;
const ROW_BYTES: usize = ROW * size_of::<u16>();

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

    if start < WINDOW
        || start % CHUNK != 0
        || start.checked_add(CHUNK) != Some(stop)
        || source != data.as_ptr().addr()
        || source_len != data.len()
        || source_rows != 1
        || source_cols != source_len
        || [head_len, link_len, head_cols, link_cols] != [ROW; 4]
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

    let Some(head_end) = heads.checked_add(ROW_BYTES) else {
        return false;
    };
    let Some(link_end) = links.checked_add(ROW_BYTES) else {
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
        .with_page(data, start / CHUNK, |words| {
            let page = Page { base: start, words };
            // SAFETY: the compiler established the two exclusive live rows.
            // The geometry checks above establish the complete fixed extents.
            let heads =
                unsafe { slice::from_raw_parts_mut(ptr::with_exposed_provenance_mut(heads), ROW) };
            let links =
                unsafe { slice::from_raw_parts_mut(ptr::with_exposed_provenance_mut(links), ROW) };
            page.install_rows(start, stop, heads, links)
        })
        .unwrap_or(false)
}

fn produce(data: &[u8], worker: usize, shared: &Shared<'_>, refill: Fill, words: &mut [u64]) {
    let (heads, links) = {
        // SAFETY: these two exclusive U16 rows exactly cover the worker's
        // initialized word scratch allocation.
        let rows = unsafe { slice::from_raw_parts_mut(words.as_mut_ptr().cast::<u16>(), 2 * ROW) };
        rows.split_at_mut(ROW)
    };
    let first_page = 2 + worker * STRIPE_PAGES;
    for start in (first_page..shared.end).step_by(WORKERS * STRIPE_PAGES) {
        let end = (start + STRIPE_PAGES).min(shared.end);
        if shared.closed.load(Ordering::Acquire) {
            return;
        }
        if end <= shared.frontier.load(Ordering::Acquire) {
            continue;
        }
        let left = start * CHUNK - WINDOW;
        let mut indexed = left;
        heads.fill(0);
        links.fill(0);

        for index in start..end {
            let Some(frontier) = shared.ready(index) else {
                return;
            };
            let begin = index * CHUNK;
            let through = begin + CHUNK;
            for at in (indexed..through).step_by(CHUNK) {
                if at != left && at % WINDOW == 0 {
                    for head in heads.iter_mut() {
                        *head = head.saturating_sub(WINDOW as u16);
                    }
                }
                let args = [
                    at,
                    at + CHUNK,
                    heads.as_mut_ptr() as usize,
                    ROW,
                    1,
                    ROW,
                    links.as_mut_ptr() as usize,
                    ROW,
                    1,
                    ROW,
                    data.as_ptr() as usize,
                    data.len(),
                    1,
                    data.len(),
                    0,
                    0,
                    ROW,
                    ROW,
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
            slot.page = None;
            let page = &mut *slot.words;
            let long = begin & 65535;
            let short = 65536 + (begin & 32767);
            prepare_heads(heads, begin, page);
            // SAFETY: the initialized word storage contains exactly two CHUNK
            // regions after the heads, both disjoint from the worker row.
            let snapshot = unsafe {
                slice::from_raw_parts_mut(page.as_mut_ptr().cast::<u16>(), HEAD_META * 4)
            };
            snapshot[ROW..ROW + CHUNK].copy_from_slice(&links[long..long + CHUNK]);
            snapshot[ROW + CHUNK..ROW + 2 * CHUNK].copy_from_slice(&links[short..short + CHUNK]);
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
pub unsafe extern "C" fn mech_compact_with_sliding_history(
    heap: *mut c_void,
    input: *const u64,
    output: *mut u64,
    entry: Entry,
    fill: Fill,
    bytes: *const u8,
    len: usize,
) -> NativeStatus {
    let serial = || unsafe { entry(heap, input, output) };
    if len <= LARGE_ROUTE_BOUNDARY || len > isize::MAX as usize || bytes.is_null() {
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
    with_windows(data, &budget, fill, |window| {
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
            return NativeStatus {
                status: 0,
                origin: 0,
            };
        }
    }
    unsafe { serial(heap, input, output) }
}
