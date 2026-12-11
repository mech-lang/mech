//! Recover a lexicographic product of bounded digits from a flat cursor.
//! The rejected arm must be an infallible, empty inner interval. A checked
//! admission below accounts for *all* source coordinates, including those
//! we will skip. On failure the untouched scalar carrier is still current.
use super::*;
use std::ops::Range;

struct Axis {
    id: usize,
    base: u32,
    stride: u64,
    width: u64,
    allowed: Range<u64>,
}

pub(super) struct Grid {
    axes: Vec<Axis>,
    pub(super) active: Arm,
}

// Prove that the discarded producer has no observable action. Even a
// constant error on the way to an empty range rules out this schedule.
fn empty(arm: &Arm, offset: usize) -> Option<()> {
    let mut constants = Vec::new();
    for step in &arm.steps {
        let Step::Scalar(op, [a, b]) = *step else {
            return None;
        };
        let literal = |w: Word| match w {
            Word::Bits(k) => Some(k),
            Word::FoldExpression(i) => constants.get(i.checked_sub(offset)?).copied(),
            _ => None,
        };
        let (a, b) = (literal(a)?, literal(b)?);
        constants.push(match op {
            Op::U64Add => a.checked_add(b)?,
            Op::U64Mul => a.checked_mul(b)?,
            Op::U64Sub => a.checked_sub(b)?,
            _ => return None,
        });
    }
    (arm.bounds[0] == arm.bounds[1]).then_some(())
}

// Each coordinate must have the form base + ((cursor / stride) % width).
// The leading digit can omit the remainder. Prefix values not used by
// the guard must still be safe, so visit every step in evaluation order.
fn axes(steps: &[Step], guard: usize, end: u64) -> Option<Vec<Axis>> {
    use Op::*;
    use Word::{Bits, Cursor, FoldExpression as Expr, FoldExternal as Param};
    let mut axes = Vec::<Axis>::new();
    let mut predicates = BTreeMap::<usize, Vec<(usize, Range<u64>)>>::new();
    let quotient = |word| match word {
        Cursor => Some(1),
        Expr(i) => match *steps.get(i)? {
            Step::Scalar(U64Div, [Cursor, Bits(d)]) if d != 0 => Some(d),
            _ => None,
        },
        _ => None,
    };
    for (id, step) in steps.iter().enumerate() {
        let Step::Scalar(op, args) = *step else {
            return None;
        };
        match (op, args) {
            (U64Div | U64Rem, [_, Bits(n)]) if n != 0 => (),
            (U64Add, [Param(v), Expr(i)] | [Expr(i), Param(v)]) => {
                let (stride, width) = match *steps.get(i)? {
                    Step::Scalar(U64Rem, [src, Bits(width)]) => (quotient(src)?, width),
                    Step::Scalar(U64Div, _) => {
                        let stride = quotient(Expr(i))?;
                        if end % stride != 0 {
                            return None;
                        }
                        (stride, end / stride)
                    }
                    _ => return None,
                };
                if width < 2 || axes.len() == 4 {
                    return None;
                }
                axes.push(Axis {
                    id,
                    base: v.get(),
                    stride,
                    width,
                    allowed: 0..u64::MAX,
                });
            }
            (U64Lt | U64Gt | U64Ge | U64Le, [Expr(i), Bits(k)]) => {
                let range = match op {
                    U64Lt => 0..k,
                    U64Gt => k.checked_add(1)?..u64::MAX,
                    U64Ge => k..u64::MAX,
                    U64Le => 0..k.checked_add(1)?,
                    _ => unreachable!(),
                };
                predicates.insert(id, vec![(i, range)]);
            }
            (BoolAnd, [Expr(i), Expr(j)]) => {
                // Consume each subtree once. Reject shared conditions
                // rather than expanding a DAG into an unbounded tree.
                let mut terms = predicates.remove(&i)?;
                terms.extend(predicates.remove(&j)?);
                predicates.insert(id, terms);
            }
            _ => return None,
        }
    }
    for (id, range) in predicates.remove(&guard)? {
        let axis = axes.iter_mut().find(|a| a.id == id)?;
        axis.allowed.start = axis.allowed.start.max(range.start);
        axis.allowed.end = axis.allowed.end.min(range.end);
    }
    // No missing, repeated or partial digits. The fastest axis has stride
    // one. In descending stride order the visits preserve the source fold.
    axes.sort_by_key(|a| std::cmp::Reverse(a.stride));
    let mut stride = 1;
    for axis in axes.iter().rev() {
        if axis.stride != stride || axis.allowed.is_empty() {
            return None;
        }
        stride = stride.checked_mul(axis.width)?;
    }
    (axes.len() >= 2 && stride == end).then_some(axes)
}

#[derive(Clone, Copy)]
struct Bounds(u64, u64);

impl Bounds {
    fn result(self, op: Op, rhs: Self) -> Option<Self> {
        Some(match op {
            Op::U64Add => Self(self.0.checked_add(rhs.0)?, self.1.checked_add(rhs.1)?),
            Op::U64Sub => Self(self.0.checked_sub(rhs.1)?, self.1.checked_sub(rhs.0)?),
            Op::U64Mul => Self(self.0.checked_mul(rhs.0)?, self.1.checked_mul(rhs.1)?),
            _ => return None,
        })
    }
}

// Keep the active arm's original evaluation order. A reference into the
// discarded prefix must be exactly one of the carried coordinates. After
// a table read, a dynamic count still goes through checked arithmetic.
fn rebase(arm: &Arm, offset: usize, axes: &[Axis]) -> Option<Arm> {
    use Word::{Bits, Cursor, FoldExpression as Expr};
    let remap = |word| match word {
        Expr(i) if i >= offset => Some(Expr(axes.len() + (i - offset))),
        Expr(i) => axes.iter().position(|a| a.id == i).map(Expr),
        Cursor => None,
        _ => Some(word),
    };
    let mut limits = axes
        .iter()
        .map(|a| Some(Bounds(a.allowed.start, a.allowed.end - 1)))
        .collect::<Vec<_>>();
    let mut steps = Vec::new();
    for step in &arm.steps {
        let (step, bound) = match *step {
            Step::Read(source, index) => (Step::Read(source, remap(index)?), None),
            Step::Scalar(op, [a, b]) => {
                let args = [remap(a)?, remap(b)?];
                let bounds = |word| match word {
                    Bits(k) => Some(Bounds(k, k)),
                    Expr(i) => limits.get(i).copied().flatten(),
                    _ => None,
                };
                let result = bounds(args[0])
                    .zip(bounds(args[1]))
                    .and_then(|(a, b)| a.result(op, b));
                let step = if result.is_some() {
                    Step::Total(op, args)
                } else {
                    Step::Scalar(op, args)
                };
                (step, result)
            }
            Step::Total(..) => return None,
        };
        steps.push(step);
        limits.push(bound);
    }
    Some(Arm {
        steps,
        bounds: [remap(arm.bounds[0])?, remap(arm.bounds[1])?],
    })
}

impl Grid {
    pub(super) fn prove(
        prefix: &[Step],
        branch: Option<Branch>,
        arms: &[Arm],
        end: u64,
    ) -> Option<Self> {
        let [inactive, active] = arms else {
            return None;
        };
        empty(inactive, prefix.len())?;
        let axes = axes(prefix, branch?.expression, end)?;
        let active = rebase(active, prefix.len(), &axes)?;
        Some(Self { axes, active })
    }

    pub(super) fn rank(&self) -> usize {
        self.axes.len()
    }

    pub(super) fn intervals(
        &self,
        b: &mut FunctionBuilder<'_>,
        params: &BTreeMap<u32, Value>,
        first: Value,
        ordinary: Block,
    ) -> Vec<(Value, Value)> {
        let mut admitted = b.ins().icmp_imm(IntCC::Equal, first, 0);
        let mut spans = Vec::new();
        for axis in &self.axes {
            let base = params[&axis.base];
            let limit = b.ins().iadd_imm(base, axis.width as i64);
            let lo = b.ins().iconst(types::I64, axis.allowed.start as i64);
            let hi = b.ins().iconst(types::I64, axis.allowed.end as i64);
            let start = b.ins().umax(base, lo);
            let end = b.ins().umin(limit, hi);
            // If base + width wrapped, end <= base <= start. Thus a
            // nonempty interval also proves every skipped addition safe.
            let valid = b.ins().icmp(IntCC::UnsignedLessThan, start, end);
            admitted = b.ins().band(admitted, valid);
            spans.push((start, end));
        }
        require(b, admitted, ordinary);
        spans
    }
}
