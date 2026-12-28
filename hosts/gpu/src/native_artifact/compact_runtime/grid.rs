//! Synchronous execution of a compiler-proved partition of a periodic grid.
//! No worker owns a heap or a view. The caller owns all storage until join.
use super::Heap;

type Visit = unsafe extern "C" fn(*const u64, u64, u64, u64) -> u64;

/// # Safety
/// The entry is a generated leaf with the Visit ABI. All captures stay
/// live for this call. Writable ranges (including per-lane scratch) are
/// disjoint from other lanes' reads and writes. Each task returns a positive
/// exponent bound, or zero if the checked traversal must be replayed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_grid_join(
    heap: *mut Heap,
    visit: Visit,
    packet: *const u64,
    units: u64,
    workers: u64,
) -> u64 {
    if heap.is_null()
        || packet.is_null()
        || !(1..=8).contains(&workers)
        || units == 0
        || units > 1 << 18
    {
        return 0;
    }
    let count = workers.min(units);
    let args = packet as usize;
    let run = |lane| {
        let begin = units * lane / count;
        let end = units * (lane + 1) / count;
        // SAFETY: contiguous nonempty partitions of the compiler-verified
        // range. Nothing outlives the synchronous call.
        unsafe { visit(args as *const u64, begin, end, lane) }
    };
    if count == 1 {
        return run(0);
    }
    let combine = |a: u64, b: u64| if a == 0 || b == 0 { 0 } else { a.max(b) };
    let mut active = 1;
    let result = std::thread::scope(|scope| {
        let mut jobs = Vec::with_capacity(count as usize - 1);
        let mut peak = 1;
        for lane in 1..count {
            match std::thread::Builder::new().spawn_scoped(scope, move || run(lane)) {
                Ok(job) => jobs.push(job),
                // A failed spawn still has an untouched partition. Compute
                // exactly that partition on the caller before joining.
                Err(_) => peak = combine(peak, run(lane)),
            }
        }
        active += jobs.len() as u64;
        peak = combine(peak, run(0));
        for job in jobs {
            peak = combine(peak, job.join().expect("native grid worker"));
        }
        peak
    });
    // SAFETY: no worker receives the heap and all have joined.
    let heap = unsafe { &mut *heap };
    heap.parallel_peak_workers = heap.parallel_peak_workers.max(active);
    heap.parallel_batches += 1;
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    unsafe extern "C" fn visit(args: *const u64, lo: u64, hi: u64, lane: u64) -> u64 {
        let output = unsafe { *args } as *const AtomicU64;
        for i in lo..hi {
            unsafe { &*output.add(i as usize) }.fetch_add(1, Ordering::Relaxed);
        }
        if unsafe { *args.add(1) } == lane {
            0
        } else {
            lane + 1
        }
    }

    #[test]
    fn partitions_cover_once_and_keep_any_failure() {
        let mut heap = Heap::new();
        for (units, workers) in [(1, 2), (4, 8), (21, 4), (66, 3)] {
            let lanes = units.min(workers);
            for fail in 0..=lanes {
                let output = (0..units).map(|_| AtomicU64::new(0)).collect::<Vec<_>>();
                let args = [output.as_ptr() as u64, fail];
                // SAFETY: packets and every atomic remain live through join.
                let result = unsafe {
                    mech_compact_grid_join(&mut heap, visit, args.as_ptr(), units, workers)
                };
                assert_eq!(result, if fail == lanes { lanes } else { 0 });
                assert!(output.iter().all(|v| v.load(Ordering::Relaxed) == 1));
            }
        }
    }
}
