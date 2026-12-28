//! Uniform unsigned decisions. Domain facts authorize selector folding only.
//! They do not authorize a load or a mutation.
use super::{NativeScalarOp as Op, Tag, comparison, known_binary};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Rank {
    Independent,
    Pivot,
    LaterColumn,
}

#[derive(Clone, Copy)]
pub(super) struct Span {
    pub bounds: [u64; 2],
    pub rank: Rank,
    /// A repeated interval has a contiguous residue inside every period.
    pub residue: Option<(u64, [u64; 2])>,
}

impl Span {
    pub fn new(bounds: [u64; 2]) -> Self {
        Self {
            bounds,
            rank: Rank::Independent,
            residue: None,
        }
    }

    fn of(tag: Tag) -> Option<Self> {
        match tag {
            Tag::Known(k) => Some(Self::new([k, k])),
            Tag::Span(span) => Some(span),
            _ => None,
        }
    }

    pub fn binary(op: Op, lhs: Tag, rhs: Tag) -> Option<Tag> {
        let (x, y) = (Self::of(lhs)?, Self::of(rhs)?);
        let ([a, b], [c, d]) = (x.bounds, y.bounds);
        if comparison(op, false).is_some() {
            // Only row-prefix domains carry ranks. Identical ranks denote
            // identical variables, including scalar copies. Arithmetic below
            // always erases ranks. LaterColumn is strictly above Pivot.
            if x.rank != Rank::Independent && y.rank != Rank::Independent {
                return known_binary(op, x.rank as u64, y.rank as u64);
            }
            return uniform_comparison(op, x.bounds, y.bounds).map(Tag::Bool);
        }
        let bounds = match op {
            Op::U64Add => [a.checked_add(c)?, b.checked_add(d)?],
            Op::U64Sub => [a.checked_sub(d)?, b.checked_sub(c)?],
            Op::U64Mul => [a.checked_mul(c)?, b.checked_mul(d)?],
            Op::U64Div => [a.checked_div(d)?, b.checked_div(c)?],
            Op::U64Rem if c == d && c != 0 => {
                if let Some((m, bounds)) = x.residue.filter(|(m, _)| *m == c) {
                    debug_assert!(bounds[1] < m);
                    bounds
                } else if a / c == b / c {
                    [a % c, b % c]
                } else {
                    [0, c - 1]
                }
            }
            _ => return None,
        };
        Some(Tag::Span(Self::new(bounds)))
    }
}

/// A decision must hold throughout the Cartesian product of both intervals.
pub(in crate::native_artifact) fn uniform_comparison(
    op: Op,
    [a, b]: [u64; 2],
    [c, d]: [u64; 2],
) -> Option<bool> {
    if a > b || c > d {
        return None;
    }
    let (always, never) = match op {
        Op::U64Eq => (a == b && a == c && c == d, b < c || d < a),
        Op::U64Ne => (b < c || d < a, a == b && a == c && c == d),
        Op::U64Lt => (b < c, a >= d),
        Op::U64Le => (b <= c, a > d),
        Op::U64Gt => (a > d, b <= c),
        Op::U64Ge => (a >= d, b < c),
        _ => return None,
    };
    (always || never).then_some(always)
}
