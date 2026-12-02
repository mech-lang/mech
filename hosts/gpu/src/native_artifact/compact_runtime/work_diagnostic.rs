//! Serial diagnostic host for compact source work. Include beside `mod compact_runtime`
//! in a standalone worker linked to a source-work Object. Never use this host for scoring.
use crate::compact_runtime::{Counters, Heap};
use std::{cell::RefCell, collections::BTreeMap};
#[path = "work_events.rs"]
mod events;

fn decode(event: u64) -> Option<(u8, Option<u32>)> {
    (event >> 56 == events::PREFIX >> 56).then(|| {
        (
            ((event >> 48) & 255) as u8,
            (event & (1 << 32) != 0).then_some(event as u32),
        )
    })
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Row {
    pub payload_requests: u64,
    pub requested_bytes: u64,
    pub heap_copy_bytes: u64,
    pub emitted_copy_bytes: u64,
    pub zeroed_bytes: u64,
    pub materialized_cells: u64,
    pub phase_calls: u64,
    pub range_input_reads: u64,
    pub range_certificates: u64,
    pub reused_range_certificates: u64,
    pub live_on_last_exit: u64,
    pub peak_while_active: u64,
}
#[derive(Clone, Copy)]
struct Totals {
    requests: u64,
    bytes: u64,
    copied: u64,
    zeroed: u64,
}
impl From<&Counters> for Totals {
    fn from(c: &Counters) -> Self {
        Self {
            requests: c.payload_requests,
            bytes: c.requested_payload_bytes,
            copied: c.initialized_bytes_copied,
            zeroed: c.zeroed_bytes,
        }
    }
}
pub type SiteRows = BTreeMap<Option<u32>, Row>;
struct Capture {
    heap_id: usize,
    site: Option<u32>,
    previous: Totals,
    overall_peak: u64,
    rows: SiteRows,
}
impl Capture {
    // The existing peak counter collects the exact interval high-water mark,
    // including transient peaks within runtime helpers. Only the observer can
    // see these intervals; collect() restores the cumulative peak on return.
    fn close_interval(&mut self, c: &mut Counters) {
        let now = Totals::from(&*c);
        let row = self.rows.entry(self.site).or_default();
        row.payload_requests += now.requests - self.previous.requests;
        row.requested_bytes += now.bytes - self.previous.bytes;
        row.heap_copy_bytes += now.copied - self.previous.copied;
        row.zeroed_bytes += now.zeroed - self.previous.zeroed;
        row.live_on_last_exit = c.live_payload_bytes;
        row.peak_while_active = row.peak_while_active.max(c.peak_payload_bytes);
        self.overall_peak = self.overall_peak.max(c.peak_payload_bytes);
        c.peak_payload_bytes = c.live_payload_bytes;
        self.previous = now;
    }
}
thread_local! { static CURRENT: RefCell<Option<Capture>> = const { RefCell::new(None) }; }

/// Collect exactly one complete serial invocation. None is unscoped work.
/// Scope ends before the host reads or releases outputs. The only temporarily
/// rebased counter is the diagnostic peak, which does not control allocation.
pub fn collect<T>(heap: &mut Heap<'_>, run: impl FnOnce(&mut Heap<'_>) -> T) -> (T, SiteRows) {
    let heap_id = heap as *mut Heap as usize;
    CURRENT.with_borrow_mut(|current| {
        assert!(current.is_none(), "nested source-work collection");
        *current = Some(Capture {
            heap_id,
            site: None,
            previous: Totals::from(&heap.counters),
            overall_peak: heap.counters.peak_payload_bytes,
            rows: BTreeMap::new(),
        });
    });
    heap.counters.peak_payload_bytes = heap.counters.live_payload_bytes;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(heap)));
    let mut capture = CURRENT.with_borrow_mut(|current| current.take().unwrap());
    capture.close_interval(&mut heap.counters);
    heap.counters.peak_payload_bytes = capture.overall_peak;
    (
        result.unwrap_or_else(|error| std::panic::resume_unwind(error)),
        capture.rows,
    )
}

/// # Safety
/// Source-work Objects call with their active concrete Heap and only between
/// backing-service calls. No pointer from the invocation escapes the callback.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_phase_observe(
    heap: *mut Heap<'_>,
    event: u64,
    amount: u64,
) -> u64 {
    let Some((kind, source)) = decode(event) else {
        return 0;
    };
    CURRENT.with_borrow_mut(|capture| {
        let Some(capture) = capture else { return };
        if heap as usize != capture.heap_id {
            return;
        }
        // SAFETY: the active serial call passed the same heap to collect().
        let counters = unsafe { &mut (*heap).counters };
        if capture.site != source {
            capture.close_interval(counters);
            capture.site = source;
        }
        let row = capture.rows.entry(capture.site).or_default();
        match kind {
            events::CELLS => row.materialized_cells += amount,
            events::COPY => row.emitted_copy_bytes += amount,
            events::PHASE => row.phase_calls += amount,
            events::RANGE_READS => row.range_input_reads += amount,
            events::RANGE_CERTIFIED => row.range_certificates += amount,
            events::RANGE_REUSED => row.reused_range_certificates += amount,
            _ => {}
        }
    });
    0
}
