//! Set inclusion for immutable word sequences in a linear program.
//! A projection may remove values. A distinct operation only removes
//! duplicates. Nothing here assumes a particular source or use of a count.
use super::{Arg, Helper, Step};

/// Prove values(keys) ⊆ values(probes). Strip aliases and distinct on
/// either side, but only follow gathers on the subset side. All paths
/// follow earlier registers, and an unknown operation ends the proof.
pub(super) fn covers(steps: &[Step], keys: Arg, probes: Arg) -> bool {
    let (Arg::Register(mut key), Arg::Register(mut probe)) = (keys, probes) else {
        return false;
    };
    while let Some(step) = steps.get(probe) {
        match source(step, false) {
            Some(previous) if previous < probe => probe = previous,
            _ => break,
        }
    }
    while let Some(step) = steps.get(key) {
        if key == probe {
            return true;
        }
        match source(step, true) {
            Some(previous) if previous < key => key = previous,
            _ => break,
        }
    }
    false
}

fn source(step: &Step, subset: bool) -> Option<usize> {
    match step {
        Step::Alias(Arg::Register(i)) => Some(*i),
        Step::Call(helper, args) => match (helper, args.as_slice()) {
            (Helper::Unique, [Arg::Register(i)]) => Some(*i),
            (Helper::Gather, [Arg::Register(i), _]) if subset => Some(*i),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Arg::Register as R;

    #[test]
    fn inclusion_has_a_direction() {
        let steps = [
            Step::Call(Helper::Stdin, vec![]),
            Step::Call(Helper::Present, vec![R(0)]),
            Step::Call(Helper::Unique, vec![R(1)]),
            Step::Alias(R(2)),
            Step::Call(Helper::Range, vec![Arg::Literal(1), Arg::Literal(2)]),
            Step::Call(Helper::Gather, vec![R(3), R(4)]),
            Step::Call(Helper::Unique, vec![R(5)]),
        ];
        assert!(covers(&steps, R(1), R(3)));
        assert!(covers(&steps, R(5), R(3)));
        assert!(covers(&steps, R(6), R(1)));
        assert!(covers(&steps, R(5), R(6)));
        assert!(!covers(&steps, R(1), R(6)));
        assert!(!covers(&steps, R(4), R(5)));
        assert!(!covers(&steps, R(1), R(4)));
        assert!(!covers(&steps, R(1), R(9)));
    }
}
