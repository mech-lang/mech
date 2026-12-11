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
    active: Arm,
    counted: Option<Counted>,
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

// A range ending in start + table[index] can share a single dynamic
// bound. The coordinate proof supplies limits for both one-based indices.
// Every other operation in the producer retains its original checks.
struct Counted {
    table: u32,
    index: Word,
    max_index: u64,
    max_offset: u64,
}

impl Counted {
    fn prove(active: &Arm, limits: &[Option<Bounds>]) -> Option<Self> {
        use Word::{Bits, FoldExpression as Expr};
        let [
            ..,
            Step::Read(source, index),
            Step::Scalar(Op::U64Add, args),
        ] = active.steps.as_slice()
        else {
            return None;
        };
        let [start, end] = active.bounds;
        let count = Expr(limits.len().checked_sub(2)?);
        if end != Expr(limits.len() - 1) || (*args != [start, count] && *args != [count, start]) {
            return None;
        }
        let positive_max = |word| {
            let Bounds(lo, hi) = match word {
                Bits(k) => Bounds(k, k),
                Expr(i) => limits.get(i).copied().flatten()?,
                _ => return None,
            };
            (lo != 0 && hi <= (isize::MAX / 8) as u64).then_some(hi)
        };
        Some(Self {
            table: source.get(),
            index: *index,
            max_index: positive_max(*index)?,
            max_offset: positive_max(start)? - 1,
        })
    }
}

// Keep the active arm's original evaluation order. A reference into the
// discarded prefix must be exactly one of the carried coordinates. After
// a table read, a dynamic count still goes through checked arithmetic.
fn rebase(arm: &Arm, offset: usize, axes: &[Axis]) -> Option<(Arm, Option<Counted>)> {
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
    let active = Arm {
        steps,
        bounds: [remap(arm.bounds[0])?, remap(arm.bounds[1])?],
    };
    let counted = Counted::prove(&active, &limits);
    Some((active, counted))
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
        let (active, counted) = rebase(active, prefix.len(), &axes)?;
        Some(Self {
            axes,
            active,
            counted,
        })
    }

    pub(super) fn rank(&self) -> usize {
        self.axes.len()
    }

    pub(super) fn admit_counts(
        &self,
        b: &mut FunctionBuilder<'_>,
        tables: &BTreeMap<u32, (Value, Value)>,
        bound: Value,
        ordinary: Block,
    ) {
        if let Some(proof) = &self.counted {
            let length = tables[&proof.table].1;
            let readable = b.ins().icmp_imm(
                IntCC::UnsignedGreaterThanOrEqual,
                length,
                proof.max_index as i64,
            );
            let starts = b.ins().icmp_imm(
                IntCC::UnsignedGreaterThanOrEqual,
                bound,
                proof.max_offset as i64,
            );
            let valid = b.ins().band(readable, starts);
            require(b, valid, ordinary);
        }
    }

    pub(super) fn produce(
        &self,
        b: &mut FunctionBuilder<'_>,
        env: &Environment,
        coordinates: &[Value],
        bound: Value,
        failure: Block,
        ordinary: Block,
    ) -> ([Value; 2], Option<Value>) {
        let mut values = coordinates.to_vec();
        let Some(proof) = &self.counted else {
            env.emit(b, &self.active.steps, &mut values, failure, ordinary);
            return (
                self.active.bounds.map(|word| env.value(b, &values, word)),
                None,
            );
        };
        let prefix = &self.active.steps[..self.active.steps.len() - 2];
        env.emit(b, prefix, &mut values, failure, ordinary);
        let ptr = env.tables[&proof.table].0;
        let index = env.value(b, &values, proof.index);
        let address = cell_pointer(b, ptr, index);
        let count = b.ins().load(types::I64, MemFlags::new(), address, 0);
        let start = env.value(b, &values, self.active.bounds[0]);
        // The entry check proves 0 <= start - 1 <= bound. The bound is
        // at most isize::MAX / 8. Thus this comparison proves both that
        // start + count cannot wrap and that its last read is in range.
        let offset = b.ins().iadd_imm(start, -1);
        let remaining = b.ins().isub(bound, offset);
        let fits = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, count, remaining);
        require(b, fits, ordinary);
        let end = b.ins().iadd(start, count);
        let nonempty = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        ([start, end], Some(nonempty))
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
