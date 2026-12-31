//! Reconstruct each indexed-history stripe from its immediately preceding epoch.
use super::{Heap, sliding_history::exclusive_span};
use mech_core::ManagedMemoryReservation;
use std::{
    alloc::{Layout, alloc_zeroed},
    ptr::{self, NonNull},
    slice, thread,
};

pub(in crate::native_artifact) const INDEX_BUCKETS: usize = 1 << u16::BITS;
const INPUT_SUFFIX: usize = 3;
const MAX_WORKERS: usize = 4;
// Scheduling thresholds are input bytes, independent of source geometry.
const FULL_STRIPES_MIN: usize = 1 << 18;
const WORKER_STACK: usize = 64 * 1024;
pub(in crate::native_artifact) const INDEX_INPUT_MIN: usize = 1 << 17;
pub(in crate::native_artifact) const INDEX_INPUT_MAX: usize = 1 << 20;

pub(super) type Epoch = unsafe extern "C" fn(
    input: *const u8,
    heads: *mut u16,
    links: *mut u16,
    start: u64,
    stop: u64,
    bias: u64,
);

fn fill_stripe(
    epoch: usize,
    input: &[u8],
    links: &mut [u16],
    heads: &mut [u16],
    begin: usize,
    seed: Epoch,
    fill: Epoch,
) {
    if begin == 0 {
        heads[0] = epoch as u16;
        links[0] = epoch as u16;
    } else {
        let left = begin - epoch;
        let prior = &input[left..begin + INPUT_SUFFIX];
        // SAFETY: a seed visits one preceding epoch's keys in order.
        // It writes only the private head table. Position zero keeps
        // the original seeded head semantics.
        unsafe {
            seed(
                prior.as_ptr(),
                heads.as_mut_ptr(),
                ptr::null_mut(),
                u64::from(left == 0),
                epoch as u64,
                0,
            );
        }
    }

    let mut position = begin;
    for output in links.chunks_mut(epoch) {
        if position != begin {
            for head in &mut *heads {
                *head = head.saturating_sub(epoch as u16);
            }
        }
        let bytes = &input[position..position + output.len() + INPUT_SUFFIX];
        // SAFETY: this callback only reads the current epoch and its
        // three-byte suffix, and writes the current epoch's links.
        unsafe {
            fill(
                bytes.as_ptr(),
                heads.as_mut_ptr(),
                output.as_mut_ptr(),
                u64::from(position == 0),
                output.len() as u64,
                u64::from(epoch as u16),
            );
        }
        position += output.len();
    }
}

fn prepare(
    epoch: usize,
    input: &[u8],
    links: &mut [u16],
    heads: &mut [u16],
    seed: Epoch,
    fill: Epoch,
) -> std::io::Result<()> {
    let stop = links.len();
    let epochs = stop.div_ceil(epoch);
    let workers = heads.len() / INDEX_BUCKETS;
    thread::scope(|scope| {
        let mut remaining = links;
        let mut begin = 0;
        for (worker, heads) in heads.chunks_exact_mut(INDEX_BUCKETS).enumerate() {
            let end = stop.min(epoch * (epochs * (worker + 1) / workers));
            let (output, rest) = remaining.split_at_mut(end - begin);
            remaining = rest;
            if worker + 1 == workers {
                fill_stripe(epoch, input, output, heads, begin, seed, fill);
            } else {
                thread::Builder::new()
                    .stack_size(WORKER_STACK)
                    .spawn_scoped(scope, move || {
                        fill_stripe(epoch, input, output, heads, begin, seed, fill)
                    })?;
            }
            begin = end;
        }
        Ok(())
    })
}

/// Prepare the original index in the current, exclusive initialized links row.
/// On refusal, the generated serial route rewrites the entire row as usual.
/// # Safety
/// Checked emission binds this call to the original immutable byte loan,
/// the current initialized output view and both private Cranelift callbacks.
/// The call returns after all worker borrows end.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_prepare_striped_index_v2(
    heap: *mut Heap<'_>,
    bytes: *const u8,
    length: usize,
    links: usize,
    count: usize,
    owner: usize,
    epoch: usize,
    seed: Epoch,
    fill: Epoch,
) -> u64 {
    if bytes.is_null()
        || !epoch.is_power_of_two()
        || !(4..=1 << (u16::BITS - 1)).contains(&epoch)
        || !(INDEX_INPUT_MIN..=INDEX_INPUT_MAX).contains(&length)
        || count != length - INPUT_SUFFIX
    {
        return 0;
    }
    let Some(heap) = (unsafe { heap.as_mut() }) else {
        return 0;
    };
    let Some(output) = (unsafe { exclusive_span::<u16>(heap, links, count, owner) }) else {
        return 0;
    };
    let Some(input_end) = bytes.addr().checked_add(length) else {
        return 0;
    };
    let Some(output_end) = links.checked_add(count * size_of::<u16>()) else {
        return 0;
    };
    if bytes.addr() < output_end && links < input_end {
        return 0;
    }
    let Some(budget) = heap
        .bounded_mut()
        .and_then(|state| state.infrastructure.as_ref())
        .map(ManagedMemoryReservation::budget)
    else {
        return 0;
    };
    let workers = if length < FULL_STRIPES_MIN {
        2
    } else {
        MAX_WORKERS
    };
    let head_words = workers * INDEX_BUCKETS;
    let layout = Layout::array::<u16>(head_words).expect("bounded head table extent");
    let workspace = layout.size() + (workers - 1) * WORKER_STACK;
    let Ok(_claim) = budget.reserve_capacity(workspace as u64) else {
        return 0;
    };
    // SAFETY: the proved nonempty layout contains only u16 words.
    let Some(raw) = NonNull::new(unsafe { alloc_zeroed(layout) }) else {
        return 0;
    };
    let heads = ptr::slice_from_raw_parts_mut(raw.cast::<u16>().as_ptr(), head_words);
    let mut heads = unsafe { Box::from_raw(heads) };
    // SAFETY: the compiler supplies these two disjoint initialized views.
    let input = unsafe { slice::from_raw_parts(bytes, length) };
    let output = unsafe { slice::from_raw_parts_mut(output, count) };
    let ready = prepare(epoch, input, output, &mut heads, seed, fill).is_ok();
    if ready {
        heap.parallel_batches = heap.parallel_batches.saturating_add(1);
        heap.parallel_peak_workers = heap.parallel_peak_workers.max(workers as u64);
    }
    u64::from(ready)
}
