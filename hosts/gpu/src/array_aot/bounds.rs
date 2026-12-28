//! Sufficient bounds for a sequence of row operations. The caller checks
//! the two input matrices on every invocation. No bound is assumed for the
//! final matrix, so the consumer always verifies its own output.
use super::rows::{Fold, Operation};
use mech_compute::{BinaryOperation as B, ComparisonOperation as C, UnaryOperation as U};

const INPUT_EXP: u32 = 32;
pub(super) const LIMIT_BITS: u32 = (127 + INPUT_EXP) << 23;

#[derive(Clone, Copy, PartialEq)]
enum Witness {
    None,
    NonPositiveWithZero,
    NonNegativeWithZero,
    UnitWithOne,
}

// For extents through 2^20 the FP32 roundoff factor of any ordered prefix
// of products or sums is < 2 (u = 2^-24). Round absolute bounds up to a
// power of two. This also leaves room for subnormal rounding at zero.
pub(super) fn finite(inner: usize, width: usize, ops: &[Operation]) -> bool {
    use Witness::*;
    if !(1..=1 << 20).contains(&inner) || !(1..=1 << 20).contains(&width) {
        return false;
    }
    let mut exp = 2 * INPUT_EXP + inner.next_power_of_two().ilog2() + 1;
    let mut fact = None;
    for &op in ops {
        (exp, fact) = match op {
            Operation::Map(U::Sin | U::Cos) => (0, None),
            Operation::Map(U::Sqrt) if matches!(fact, NonNegativeWithZero | UnitWithOne) => {
                (exp.div_ceil(2), fact)
            }
            Operation::Map(U::Exp) if fact == NonPositiveWithZero => (0, UnitWithOne),
            Operation::Broadcast(Fold::Select(cmp), B::Subtract) => (
                exp + 1,
                if matches!(cmp, C::Greater | C::GreaterEqual) {
                    NonPositiveWithZero
                } else {
                    NonNegativeWithZero
                },
            ),
            Operation::Broadcast(fold, binary) => {
                let rhs = match fold {
                    Fold::Select(_) => exp,
                    Fold::Sum => exp + width.next_power_of_two().ilog2() + 1,
                };
                if rhs > 126 {
                    return false;
                }
                match binary {
                    B::Add | B::Subtract => (rhs.max(exp) + 1, None),
                    B::Multiply => (exp + rhs, None),
                    B::Divide if matches!(fold, Fold::Sum) && fact == UnitWithOne => (0, None),
                    _ => return false,
                }
            }
            _ => return false,
        };
        if exp > 126 {
            return false;
        }
    }
    true
}
