//! Scoped measurement of the ordinary resident matrix comprehension builder.
//! The policy applies to the current host thread, including an aborted turn.
//! It has no effect on the artifact, generator cardinality or result shape.
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FilterStats {
    /// Invocations that used a verified contiguous loop, including empty rows.
    pub packed_filters: u64,
    pub visited: u64,
    pub emitted: u64,
    /// Successful preallocations, excluding empty input rows.
    pub reservations: u64,
    /// Increases in draft capacity during production, excluding reservations.
    pub growths: u64,
    /// Occupied draft slots charged as work on growth. An allocator may
    /// sometimes grow in place, so this does not claim physical copies.
    pub growth_slots: u64,
    pub reserved_elements: u64,
}

type Scope = Option<(bool, bool, FilterStats)>;

thread_local! {
    static SCOPE: Cell<Scope> = const { Cell::new(None) };
}

/// Execute with the one-generator capacity optimization enabled or disabled.
/// The returned counters refer to operations executed within this scope only.
pub fn with_filter_reservation<R>(enabled: bool, run: impl FnOnce() -> R) -> (R, FilterStats) {
    with_filter_options(enabled, false, run)
}

/// Independently select reservation and packed execution for differential
/// testing. Neither option grants authority over a kernel or a memory limit.
pub fn with_filter_options<R>(
    reserve: bool,
    packed: bool,
    run: impl FnOnce() -> R,
) -> (R, FilterStats) {
    struct Restore(Scope);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCOPE.set(self.0);
        }
    }
    let _restore = Restore(SCOPE.replace(Some((reserve, packed, FilterStats::default()))));
    let result = run();
    (result, SCOPE.get().expect("installed filter scope").2)
}

pub(super) fn policy() -> Option<bool> {
    SCOPE.get().map(|(reserve, _, _)| reserve)
}

pub(super) fn packed_enabled() -> bool {
    SCOPE.get().is_none_or(|(_, enabled, _)| enabled)
}

pub(super) fn record(stats: FilterStats) {
    if let Some((reserve, packed, mut total)) = SCOPE.get() {
        total.packed_filters = total.packed_filters.saturating_add(stats.packed_filters);
        total.visited = total.visited.saturating_add(stats.visited);
        total.emitted = total.emitted.saturating_add(stats.emitted);
        total.growths = total.growths.saturating_add(stats.growths);
        total.growth_slots = total.growth_slots.saturating_add(stats.growth_slots);
        total.reservations = total.reservations.saturating_add(stats.reservations);
        total.reserved_elements = total
            .reserved_elements
            .saturating_add(stats.reserved_elements);
        SCOPE.set(Some((reserve, packed, total)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_scope_is_local_and_restored_on_unwind() {
        assert_eq!(policy(), None);
        let (_, outer) = with_filter_reservation(true, || {
            record(FilterStats {
                visited: 4,
                ..Default::default()
            });
            let _ = std::panic::catch_unwind(|| {
                with_filter_reservation(false, || {
                    assert_eq!(policy(), Some(false));
                    record(FilterStats {
                        visited: 200,
                        ..Default::default()
                    });
                    panic!("abort");
                });
            });
            assert_eq!(policy(), Some(true));
            record(FilterStats {
                visited: 2,
                ..Default::default()
            });
        });
        assert_eq!(outer.visited, 6);
        assert_eq!(policy(), None);
    }
}
