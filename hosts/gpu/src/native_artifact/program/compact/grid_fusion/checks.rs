//! Select which source checks must execute in a private, pure traversal.
//! The caller has already proved complete coverage and bounded shifts.
use super::*;

pub(super) fn required(nodes: &[Node]) -> BTreeSet<usize> {
    // covered[i] means every nonfinite value of i must reach a later
    // retained check. One such use suffices, even if there are other uses.
    let mut covered = vec![false; nodes.len()];
    let mut keep = BTreeSet::new();
    for (i, &node) in nodes.iter().enumerate().rev() {
        match node {
            Node::Check(x) => {
                if !covered[i] {
                    keep.insert(i);
                }
                covered[x] = true;
            }
            // A translation on the full periodic domain is bijective.
            Node::Shift(x, ..) if covered[i] => covered[x] = true,
            // These operations propagate every NaN and infinity, including
            // infinity times zero, which becomes NaN. Division can mask
            // a nonfinite denominator, so do not generalize by arity.
            Node::Binary(Op::F64Add | Op::F64Sub | Op::F64Mul, x, y) if covered[i] => {
                covered[x] = true;
                covered[y] = true;
            }
            _ => {}
        }
    }
    keep
}

#[cfg(test)]
mod tests {
    use super::{Node::*, Op::*, *};

    #[test]
    fn a_checked_periodic_consumer_covers_both_operands() {
        for op in [F64Add, F64Sub, F64Mul] {
            let nodes = [
                Grid(0),
                Check(0),
                Shift(1, 2, -1),
                Grid(1),
                Check(3),
                Binary(op, 2, 4),
                Check(5),
            ];
            assert_eq!(required(&nodes), BTreeSet::from([6]));
        }
    }

    #[test]
    fn unchecked_result_preserves_all_upstream_checks() {
        let nodes = [Grid(0), Check(0), Grid(1), Check(2), Binary(F64Add, 1, 3)];
        assert_eq!(required(&nodes), BTreeSet::from([1, 3]));
    }

    #[test]
    fn a_finite_quotient_does_not_prove_a_finite_denominator() {
        let nodes = [
            Grid(0),
            Check(0),
            Constant(1),
            Binary(F64Div, 2, 1),
            Check(3),
        ];
        assert_eq!(required(&nodes), BTreeSet::from([1, 4]));
    }
}
