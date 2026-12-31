//! Exclusive, host-thread resident turn timings. The caller supplies an
//! optional allocation counter so the engine never owns a global allocator.
//! Only benchmark builds install phase boundaries.
use std::{cell::RefCell, marker::PhantomData, rc::Rc, time::Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Admission,
    Grants,
    Validation,
    Scheduling,
    Footprint,
    Derivation,
    Refinement,
    History,
    Filter,
    Execution,
    Staging,
    Publication,
    Delivery,
    Other,
}

use Phase::*;
pub const PHASES: [Phase; 14] = [
    Admission,
    Grants,
    Validation,
    Scheduling,
    Footprint,
    Derivation,
    Refinement,
    History,
    Filter,
    Execution,
    Staging,
    Publication,
    Delivery,
    Other,
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Cost {
    pub ns: u128,
    pub requests: usize,
    pub bytes: usize,
}

pub type Profile = [Cost; PHASES.len()];

struct Recorder {
    totals: Profile,
    phase: Phase,
    since: Instant,
    counts: (usize, usize),
    allocation_counts: fn() -> (usize, usize),
}

impl Recorder {
    fn switch(&mut self, phase: Phase) -> Phase {
        let now = Instant::now();
        let counts = (self.allocation_counts)();
        let cost = &mut self.totals[self.phase as usize];
        cost.ns += now.duration_since(self.since).as_nanos();
        cost.requests += counts.0 - self.counts.0;
        cost.bytes += counts.1 - self.counts.1;
        self.since = now;
        self.counts = counts;
        std::mem::replace(&mut self.phase, phase)
    }
}

thread_local! {
    static ACTIVE: RefCell<Option<Recorder>> = const { RefCell::new(None) };
}

/// Profile a synchronous turn. Read counts from the same thread throughout.
/// The callback must be allocation free and return monotone counters.
pub fn measure<T>(
    allocation_counts: fn() -> (usize, usize),
    run: impl FnOnce() -> T,
) -> (T, Profile) {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            ACTIVE.take();
        }
    }
    let recorder = Recorder {
        totals: Profile::default(),
        phase: Other,
        counts: allocation_counts(),
        allocation_counts,
        since: Instant::now(),
    };
    ACTIVE.with_borrow_mut(|slot| {
        assert!(slot.is_none(), "nested turn recording");
        *slot = Some(recorder);
    });
    let _reset = Reset;
    let result = run();
    let mut recorder = ACTIVE.take().unwrap();
    recorder.switch(Other);
    (result, recorder.totals)
}

#[must_use]
pub struct Scope(Option<Phase>, PhantomData<Rc<()>>);

pub fn enter(phase: Phase) -> Scope {
    Scope(
        ACTIVE.with_borrow_mut(|r| r.as_mut().map(|r| r.switch(phase))),
        PhantomData,
    )
}

impl Drop for Scope {
    fn drop(&mut self) {
        if let Some(phase) = self.0 {
            ACTIVE.with_borrow_mut(|r| {
                if let Some(recorder) = r {
                    recorder.switch(phase);
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_phases_partition_work_even_on_early_return() {
        thread_local! { static COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
        fn counts() -> (usize, usize) {
            (COUNT.get(), COUNT.get() * 4)
        }
        let (result, profile) = measure(counts, || {
            let _outer = enter(Scheduling);
            COUNT.set(2);
            {
                let _inner = enter(Filter);
                COUNT.set(7);
            }
            COUNT.set(8);
            Err::<(), _>("abort")
        });
        assert!(result.is_err());
        assert_eq!(profile[Scheduling as usize].requests, 3);
        assert_eq!(profile[Filter as usize].bytes, 20);
        assert_eq!(profile.iter().map(|c| c.requests).sum::<usize>(), 8);
        assert_eq!(measure(counts, || ()).1[Other as usize].bytes, 0);
    }
}
