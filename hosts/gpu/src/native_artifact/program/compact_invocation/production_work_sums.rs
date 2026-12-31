//! Compress nonnegative work sums without weakening checked evaluation.
//!
//! Treat length, division, min, saturating subtraction and nonconstant
//! products as independent terms. Reassociation of sums and distribution
//! of a strictly positive constant preserve overflow: every intermediate
//! is bounded by the exact mathematical result. For max(c+x,c+y) we can
//! charge c once and keep max(x,y). Both sides of every opaque operation
//! are still evaluated, including a product whose other operand is zero.
use super::{Expr, Op, WorkDag};
use std::collections::BTreeMap;

#[cfg(test)]
#[path = "production_work_sum_tests.rs"]
mod tests;

// Limit the compiler's working set per expression. Wider sums remain
// shared nodes in the output DAG instead of expanding their consumers.
const MAX_TERMS: usize = 32;

#[derive(Clone, Default)]
struct Sum {
    constant: u64,
    terms: BTreeMap<Expr, u64>,
}

impl Sum {
    fn term(id: Expr) -> Self {
        Self {
            constant: 0,
            terms: BTreeMap::from([(id, 1)]),
        }
    }

    fn add(&self, rhs: &Self) -> Option<Self> {
        let mut sum = self.clone();
        sum.constant = sum.constant.checked_add(rhs.constant)?;
        for (&id, &n) in &rhs.terms {
            let weight = sum.terms.entry(id).or_default();
            *weight = weight.checked_add(n)?;
        }
        (sum.terms.len() <= MAX_TERMS).then_some(sum)
    }

    fn scale(&self, rhs: &Self) -> Option<Self> {
        if !rhs.terms.is_empty() || rhs.constant == 0 {
            return None;
        }
        let mut sum = self.clone();
        sum.constant = sum.constant.checked_mul(rhs.constant)?;
        for weight in sum.terms.values_mut() {
            *weight = weight.checked_mul(rhs.constant)?;
        }
        Some(sum)
    }

    fn is_zero(&self) -> bool {
        self.constant == 0 && self.terms.is_empty()
    }

    fn maximum(&self, rhs: &Self, out: &mut WorkDag) -> Option<Self> {
        let (mut left, mut right) = (self.clone(), rhs.clone());
        let mut shared = Self {
            constant: left.constant.min(right.constant),
            ..Self::default()
        };
        left.constant -= shared.constant;
        right.constant -= shared.constant;
        for (id, a) in &mut left.terms {
            if let Some(b) = right.terms.get_mut(id) {
                let n = (*a).min(*b);
                shared.terms.insert(*id, n);
                *a -= n;
                *b -= n;
            }
        }
        left.terms.retain(|_, n| *n != 0);
        right.terms.retain(|_, n| *n != 0);
        if left.is_zero() {
            return Some(rhs.clone());
        }
        if right.is_zero() {
            return Some(self.clone());
        }
        let a = left.emit(out);
        let b = right.emit(out);
        shared.add(&Self::term(pair(out, Op::Maximum, a, b)))
    }

    fn emit(&self, out: &mut WorkDag) -> Expr {
        let mut result = (self.constant != 0).then(|| out.constant(self.constant));
        for (&term, &weight) in &self.terms {
            let part = if weight == 1 {
                term
            } else {
                let factor = out.constant(weight);
                pair(out, Op::Multiply, term, factor)
            };
            result = Some(match result {
                None => part,
                Some(sum) => pair(out, Op::Add, sum, part),
            });
        }
        result.unwrap_or_else(|| out.constant(0))
    }
}

// Preserve even an always-overflowing pair for the checked runtime. The
// ordinary construction helpers would try to fold two literal operands.
fn pair(out: &mut WorkDag, op: Op, a: Expr, b: Expr) -> Expr {
    out.intern([op as u64, a.min(b).0 as u64, a.max(b).0 as u64])
}

impl WorkDag {
    pub(super) fn factor_sums(&self, live: &[bool]) -> Option<(Self, Vec<bool>)> {
        let mut out = Self::default();
        let mut sums = vec![Sum::default(); live.len()];
        for (i, &needed) in live.iter().enumerate() {
            if !needed {
                continue;
            }
            let [code, l, r] = self.nodes[i];
            let op = Op::decode(code)?;
            sums[i] = match op {
                Op::Constant => Sum {
                    constant: l,
                    ..Sum::default()
                },
                Op::RowLength => Sum::term(out.intern([code, l, r])),
                Op::FloorDivide | Op::SaturatingSubtract => {
                    let input = sums[l as usize].emit(&mut out);
                    Sum::term(out.intern([code, input.0 as u64, r]))
                }
                Op::Add | Op::Multiply | Op::Minimum | Op::Maximum => {
                    let (a, b) = (&sums[l as usize], &sums[r as usize]);
                    let combined = match op {
                        Op::Add => a.add(b),
                        Op::Multiply => a.scale(b).or_else(|| b.scale(a)),
                        Op::Maximum => a.maximum(b, &mut out),
                        _ => None,
                    };
                    combined.unwrap_or_else(|| {
                        let left = a.emit(&mut out);
                        let right = b.emit(&mut out);
                        Sum::term(pair(&mut out, op, left, right))
                    })
                }
            };
        }
        let root = sums.last()?.emit(&mut out);
        let live = out.live_nodes(root)?;
        Some((out, live))
    }
}
