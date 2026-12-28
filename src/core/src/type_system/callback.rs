//! Substitution at a function boundary, independent of the representation
//! used by the declaration resolver. The caller supplies normalized kinds
//! and the effective bounds after accounting for the available authority.

/// Each input is paired with its transfer mode (true for a consuming input).
/// A missing bound is open. The relation takes the receiving kind first.
pub fn callback_accepts<'a, K: 'a>(
    slot_inputs: impl ExactSizeIterator<Item = (&'a K, bool)>,
    target_inputs: impl ExactSizeIterator<Item = (&'a K, bool)>,
    slot_result: &K,
    target_result: &K,
    slot_bound: Option<u64>,
    target_bound: Option<u64>,
    accepts: impl Fn(&K, &K) -> bool,
) -> bool {
    slot_inputs.len() == target_inputs.len()
        && slot_bound.is_none_or(|limit| target_bound.is_some_and(|n| n <= limit))
        && slot_inputs
            .zip(target_inputs)
            .all(|((s, take), (t, consume))| take == consume && accepts(t, s))
        && accepts(slot_result, target_result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_result_mode_and_write_bound_are_independent() {
        // A kind here accepts values up to and including the given maximum.
        let slot = |max, consumes, result, writes| {
            callback_accepts(
                [(&9, false)].into_iter(),
                [(&max, consumes)].into_iter(),
                &5,
                &result,
                Some(1),
                writes,
                |receiver, source| receiver >= source,
            )
        };
        assert!(slot(10, false, 4, Some(1)));
        assert!(slot(9, false, 5, Some(0)));
        assert!(!slot(8, false, 4, Some(1)));
        assert!(!slot(10, false, 6, Some(1)));
        assert!(!slot(10, true, 4, Some(1)));
        assert!(!slot(10, false, 4, Some(2)));
        assert!(!slot(10, false, 4, None));
        assert!(!callback_accepts(
            [(&9, false)].into_iter(),
            core::iter::empty(),
            &5,
            &5,
            None,
            None,
            |_, _| true,
        ));
    }
}
