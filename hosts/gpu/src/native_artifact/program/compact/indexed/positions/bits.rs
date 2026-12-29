//! Abstract interpretation over binary digits of the range cursor. A
//! projection either copies one original bit or has a known zero at each
//! position. Products and additions must be exact unsigned operations.
use super::Op;
const ZERO: u8 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Mask {
    pub fixed: u64,
    pub value: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Expr {
    Literal(u64),
    Projection([u8; 64]),
    Test(Mask),
}
impl Expr {
    pub fn cursor() -> Self {
        Self::Projection(std::array::from_fn(|i| i as u8))
    }

    fn equal(bits: [u8; 64], literal: u64) -> Option<Self> {
        let mut m = Mask { fixed: 0, value: 0 };
        for (i, bit) in bits.iter().enumerate() {
            let one = literal >> i & 1;
            if *bit == ZERO {
                if one != 0 {
                    return None;
                }
            } else {
                let pos = 1u64 << *bit;
                if m.fixed & pos != 0 && (m.value >> *bit & 1) != one {
                    return None;
                }
                m.fixed |= pos;
                m.value |= one << *bit;
            }
        }
        Some(Self::Test(m))
    }

    pub fn apply(self, op: Op, other: Self) -> Option<Self> {
        use Expr::*;
        match (op, self, other) {
            (Op::U64Mul, Literal(a), Literal(b)) => Some(Literal(a.checked_mul(b)?)),
            (Op::U64Div, Literal(a), Literal(b)) => Some(Literal(a.checked_div(b)?)),
            (Op::U64Add, Literal(a), Literal(b)) => Some(Literal(a.checked_add(b)?)),
            (Op::U64Rem, Literal(a), Literal(b)) => Some(Literal(a.checked_rem(b)?)),
            (Op::U64Div, Projection(mut a), Literal(k)) if k.is_power_of_two() => {
                let shift = k.trailing_zeros() as usize;
                a.rotate_left(shift);
                a[64 - shift..].fill(ZERO);
                Some(Projection(a))
            }
            (Op::U64Rem, Projection(mut a), Literal(k)) if k.is_power_of_two() => {
                a[k.trailing_zeros() as usize..].fill(ZERO);
                Some(Projection(a))
            }
            (Op::U64Mul, Projection(mut a), Literal(k))
            | (Op::U64Mul, Literal(k), Projection(mut a))
                if k.is_power_of_two() =>
            {
                let shift = k.trailing_zeros() as usize;
                if a[64 - shift..].iter().any(|&x| x != ZERO) {
                    return None;
                }
                a.rotate_right(shift);
                Some(Projection(a))
            }
            (Op::U64Add, Projection(mut a), Projection(b)) => {
                for (slot, x) in a.iter_mut().zip(b) {
                    if *slot == ZERO {
                        *slot = x;
                    } else if x != ZERO {
                        return None;
                    }
                }
                Some(Projection(a))
            }
            (Op::U64Eq, Projection(a), Literal(k)) | (Op::U64Eq, Literal(k), Projection(a)) => {
                Self::equal(a, k)
            }
            (Op::BoolAnd, Test(a), Test(b)) if (a.value ^ b.value) & a.fixed & b.fixed == 0 => {
                Some(Test(Mask {
                    fixed: a.fixed | b.fixed,
                    value: a.value | b.value,
                }))
            }
            _ => None,
        }
    }
    // Dropping the fixed positions must leave the varying bits exactly
    // once, in increasing significance order. The resulting word is the
    // zero-based ordinal of this selected cursor in a complete range.
    pub fn is_ordinal(self, m: Mask) -> bool {
        let Self::Projection(a) = self else {
            return false;
        };
        let mut varying = (0..64).filter(|i| m.fixed & (1u64 << i) == 0);
        a.iter().all(|&b| b == varying.next().unwrap_or(ZERO))
    }
}

#[cfg(test)]
mod tests {
    use super::{Expr::*, Op::*, *};

    #[test]
    fn reject_carries_overflow_and_reordered_digits() {
        let x = Expr::cursor();
        assert!(x.apply(U64Add, x).is_none());
        assert!(x.apply(U64Mul, Literal(2)).is_none());
        assert!(Literal(1 << 63).apply(U64Mul, Literal(2)).is_none());
        assert!(x.apply(U64Div, Literal(3)).is_none());
        let mut shifted = x.apply(U64Div, Literal(2)).unwrap();
        let m = Mask { fixed: 1, value: 0 };
        assert!(shifted.is_ordinal(m));
        if let Projection(ref mut bits) = shifted {
            bits.swap(0, 1);
        }
        assert!(!shifted.is_ordinal(m));
    }
    #[test]
    fn test_projection_agrees_with_cursor_arithmetic() {
        let x = Expr::cursor();
        for stride in [2, 4, 8, 16, 32] {
            let low = x.apply(U64Rem, Literal(stride)).unwrap();
            let high = x.apply(U64Div, Literal(stride)).unwrap();
            let rank = low
                .apply(U64Div, Literal(2))
                .unwrap()
                .apply(
                    U64Add,
                    high.apply(U64Div, Literal(2))
                        .unwrap()
                        .apply(U64Mul, Literal(stride / 2))
                        .unwrap(),
                )
                .unwrap();
            for even in [0, 1] {
                let parity = |v: Expr, r| {
                    v.apply(U64Rem, Literal(2))
                        .unwrap()
                        .apply(U64Eq, Literal(r))
                        .unwrap()
                };
                let a = parity(x, even);
                assert!(a.apply(BoolAnd, parity(x, 1 - even)).is_none());
                let Test(m) = a.apply(BoolAnd, parity(high, 1)).unwrap() else {
                    panic!()
                };
                assert!(rank.is_ordinal(m));
                for i in 0..256u64 {
                    assert_eq!(i & m.fixed == m.value, i % 2 == even && i / stride % 2 == 1);
                }
            }
        }
    }

    #[test]
    fn enumerate_fixed_bits_in_order() {
        for fixed in 1u64..128 {
            for value in 0u64..128 {
                if value & !fixed != 0 {
                    continue;
                }
                let mut cursor = value;
                for i in (0u64..256).filter(|&i| i & fixed == value) {
                    assert_eq!(cursor, i);
                    cursor = ((cursor | fixed) + 1) & !fixed | value;
                }
                assert!(cursor >= 256);
            }
        }
    }
}
