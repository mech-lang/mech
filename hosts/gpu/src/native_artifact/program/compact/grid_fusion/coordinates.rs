//! Exact index facts for a flat row-major grid. A digit of the cursor is
//! (i / n^axis) % n. Removing its contribution leaves a nonnegative base.
//! Putting back a wrapped digit cannot move a read outside the same grid.
//! The caller admits 4 <= n <= 2^18 and checks count = n^3, first = 0.
//! All intermediate unsigned expressions below are bounded by 3*n^3.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Index {
    Power(u8), // n^k, including n^0
    Cursor,
    Quotient(u8),
    Digit(u8, i8, u8), // digit + delta + wraps*n, before remainder
    Wrapped(u8, i8),
    Scaled(u8, i8),
    OneBased,
    Base(u8),
    Cell(u8, i8),
}

impl Index {
    pub(super) fn apply(self, op: Op, rhs: Self) -> Option<Self> {
        use Index::*;
        match (op, self, rhs) {
            (Op::U64Div, Cursor, Power(k)) if k < 3 => Some(Quotient(k)),
            (Op::U64Rem, Cursor, Power(1)) => Some(Digit(0, 0, 0)),
            (Op::U64Rem, Quotient(k), Power(1)) => Some(Digit(k, 0, 0)),
            (Op::U64Mul, Power(x), Power(y)) if x + y <= 3 => Some(Power(x + y)),
            (Op::U64Add, Digit(k, d, 0), Power(1)) | (Op::U64Add, Power(1), Digit(k, d, 0)) => {
                Some(Digit(k, d, 1))
            }
            (Op::U64Sub, Digit(k, 0, 1), Power(0)) => Some(Digit(k, -1, 1)),
            (Op::U64Add, Digit(k, 0, w), Power(0)) | (Op::U64Add, Power(0), Digit(k, 0, w)) => {
                Some(Digit(k, 1, w))
            }
            (Op::U64Rem, Digit(k, d, _), Power(1)) => Some(Wrapped(k, d)),
            (Op::U64Add, Power(0), Cursor) | (Op::U64Add, Cursor, Power(0)) => Some(OneBased),
            (Op::U64Mul, Power(a), Digit(k, 0, 0)) | (Op::U64Mul, Digit(k, 0, 0), Power(a))
                if a == k =>
            {
                Some(Scaled(k, 0))
            }
            (Op::U64Mul, Power(a), Wrapped(k, d)) | (Op::U64Mul, Wrapped(k, d), Power(a))
                if a == k =>
            {
                Some(Scaled(k, d))
            }
            (Op::U64Sub, OneBased, Scaled(k, 0)) => Some(Base(k)),
            (Op::U64Add, Base(a), Scaled(k, d)) | (Op::U64Add, Scaled(k, d), Base(a)) if a == k => {
                Some(Cell(k, d))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Index::*, Op::*};
    #[test]
    fn coordinate_checks_the_removed_and_replaced_strides() {
        for k in 0..3 {
            let q = Cursor.apply(U64Div, Power(k)).unwrap();
            let lane = q.apply(U64Rem, Power(1)).unwrap();
            let old = lane.apply(U64Mul, Power(k)).unwrap();
            let base = OneBased.apply(U64Sub, old).unwrap();
            let plus = lane
                .apply(U64Add, Power(0))
                .unwrap()
                .apply(U64Rem, Power(1))
                .unwrap();
            let minus = lane
                .apply(U64Add, Power(1))
                .unwrap()
                .apply(U64Sub, Power(0))
                .unwrap()
                .apply(U64Rem, Power(1))
                .unwrap();
            assert_eq!(
                base.apply(U64Add, plus.apply(U64Mul, Power(k)).unwrap()),
                Some(Cell(k, 1))
            );
            assert_eq!(
                base.apply(U64Add, minus.apply(U64Mul, Power(k)).unwrap()),
                Some(Cell(k, -1))
            );
            assert_eq!(lane.apply(U64Sub, Power(0)), None);
            assert_eq!(plus.apply(U64Mul, Power((k + 1) % 3)), None);
            assert_eq!(base.apply(U64Add, Scaled((k + 1) % 3, 1)), None);
        }
    }
}
