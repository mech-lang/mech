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

// A counted range can use the loop digits as contributions to its
// zero-based table index. Prove the same affine expression drives the
// stream start, multiplied by one constant record width. All discarded
// operations must be total on the original coordinates.
fn strides(origins: &[u64], steps: &[Step], index: Word, start: Word) -> Option<(Vec<u64>, u64)> {
    use Word::{Bits, FoldExpression as Expr};
    let mut scales = Vec::new();
    let mut record = None;
    for axis in 0..origins.len() {
        // A pair is the value at all lower bounds and the slope for
        // this digit. Multiplication requires an explicit constant,
        // excluding cross terms that a check at the origin would miss.
        let mut values = origins
            .iter()
            .enumerate()
            .map(|(i, &origin)| (origin, u64::from(i == axis)))
            .collect::<Vec<_>>();
        let get = |word, values: &[(u64, u64)]| match word {
            Bits(n) => Some((n, 0)),
            Expr(i) => values.get(i).copied(),
            _ => None,
        };
        for step in steps {
            let Step::Total(op, [a, c]) = *step else {
                return None;
            };
            let (x, dx) = get(a, &values)?;
            let (y, dy) = get(c, &values)?;
            let result = match (op, a, c) {
                (Op::U64Add, _, _) => (x.checked_add(y)?, dx.checked_add(dy)?),
                (Op::U64Sub, _, _) => (x.checked_sub(y)?, dx.checked_sub(dy)?),
                (Op::U64Mul, Bits(k), _) => (k.checked_mul(y)?, k.checked_mul(dy)?),
                (Op::U64Mul, _, Bits(k)) => (x.checked_mul(k)?, dx.checked_mul(k)?),
                _ => return None,
            };
            values.push(result);
        }
        let (1, scale) = get(index, &values)? else {
            return None;
        };
        let (1, step) = get(start, &values)? else {
            return None;
        };
        let width = step.checked_div(scale)?;
        if width == 0 || step % scale != 0 || *record.get_or_insert(width) != width {
            return None;
        }
        scales.push(scale);
    }
    Some((scales, record?))
}

// A range ending in start + table[index] can share a single dynamic
// bound. The coordinate proof supplies limits for both one-based indices.
// Every other operation in the producer retains its original checks.
struct Counted {
    table: u32,
    scales: Vec<u64>,
    width: u64,
    max_index: u64,
    max_offset: u64,
}

impl Counted {
    fn prove(active: &Arm, limits: &[Option<Bounds>], axes: &[Axis]) -> Option<Self> {
        use Word::{Bits, FoldExpression as Expr};
        let [
            prefix @ ..,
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
        let origins = axes.iter().map(|a| a.allowed.start).collect::<Vec<_>>();
        let (scales, width) = strides(&origins, prefix, *index, start)?;
        // Even the increment to the exclusive endpoint must fit.
        for (axis, scale) in axes.iter().zip(&scales) {
            (axis.allowed.end - axis.allowed.start).checked_mul(*scale)?;
        }
        Some(Self {
            table: source.get(),
            scales,
            width,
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
    let counted = Counted::prove(&active, &limits, axes);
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
        if let Some(valid) = self.counts_valid(b, tables, bound) {
            require(b, valid, ordinary);
        }
    }

    pub(super) fn counts_valid(
        &self,
        b: &mut FunctionBuilder<'_>,
        tables: &BTreeMap<u32, (Value, Value)>,
        bound: Value,
    ) -> Option<Value> {
        let proof = self.counted.as_ref()?;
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
        Some(b.ins().band(readable, starts))
    }

    pub(super) fn supports_adjacent_origins(&self) -> bool {
        self.counted.as_ref().is_some_and(|proof| proof.width >= 2)
    }

    pub(super) fn supports_four_origins(&self) -> bool {
        self.counted.as_ref().is_some_and(|proof| proof.width >= 4)
    }

    pub(super) fn admit_adjacent_origin(
        &self,
        b: &mut FunctionBuilder<'_>,
        tables: &BTreeMap<u32, (Value, Value)>,
        origin: Value,
        single: Block,
    ) -> Value {
        let region = self.counted.as_ref().expect("counted schedule");
        let position = b.ins().iadd_imm(origin, -1);
        let ordinal = b.ins().udiv_imm(position, region.width as i64);
        let readable = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, ordinal, region.max_index as i64);
        require(b, readable, single);
        // The descriptor admission covers this count table. This test
        // predicts a useful adjacent origin inside the same active run.
        // Memo lookup also checks the entire clipped key at the actual use.
        let index = b.ins().iadd_imm(ordinal, 1);
        let address = cell_pointer(b, tables[&region.table].0, index);
        let count = b
            .ins()
            .load(types::I64, MemFlags::new().with_readonly(), address, 0);
        let first = b.ins().imul_imm(ordinal, region.width as i64);
        let offset = b.ins().isub(origin, first);
        let width = b.ins().iconst(types::I64, region.width as i64);
        let limit = b.ins().umin(count, width);
        let inside = b.ins().icmp(IntCC::UnsignedLessThan, offset, limit);
        require(b, inside, single);
        b.ins().isub(limit, offset)
    }

    pub(super) fn schedule_capacity(&self) -> Option<u32> {
        self.counted.as_ref()?;
        let capacity = self.axes.iter().try_fold(1u64, |volume, axis| {
            volume.checked_mul(axis.width.min(axis.allowed.end - axis.allowed.start))
        })?;
        (capacity <= 32).then_some(capacity as u32)
    }

    pub(super) fn subspan_members(&self, clipped_capacity: u32) -> Option<u64> {
        let counted = self.counted.as_ref()?;
        let clipped_capacity = u64::from(clipped_capacity);
        // A temporary for the full domain can be as large as the original
        // cursor stream. Reserve optional packing only for a strict subspan.
        if clipped_capacity >= counted.max_index {
            return None;
        }
        clipped_capacity.checked_mul(counted.width)
    }

    pub(super) fn schedule_key(&self, params: &BTreeMap<u32, Value>) -> Vec<Value> {
        self.axes.iter().map(|axis| params[&axis.base]).collect()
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
        if self.counted.is_none() {
            env.emit(b, &self.active.steps, &mut values, failure, ordinary);
            return (
                self.active.bounds.map(|word| env.value(b, &values, word)),
                None,
            );
        }
        let (bounds, nonempty) = self.counted_range(b, &env.tables, coordinates, bound, ordinary);
        (bounds, Some(nonempty))
    }

    pub(super) fn counted_range(
        &self,
        b: &mut FunctionBuilder<'_>,
        tables: &BTreeMap<u32, (Value, Value)>,
        coordinates: &[Value],
        bound: Value,
        ordinary: Block,
    ) -> ([Value; 2], Value) {
        let proof = self.counted.as_ref().expect("counted schedule");
        // Each digit already includes its scale and has a zero origin.
        let ordinal = coordinates
            .iter()
            .copied()
            .reduce(|a, c| b.ins().iadd(a, c))
            .expect("nonempty grid");
        let ptr = tables[&proof.table].0;
        let bytes = b.ins().ishl_imm(ordinal, 3);
        let address = b.ins().iadd(ptr, bytes);
        let count = b.ins().load(types::I64, MemFlags::new(), address, 0);
        let offset = b.ins().imul_imm(ordinal, proof.width as i64);
        let start = b.ins().iadd_imm(offset, 1);
        // The entry check proves 0 <= start - 1 <= bound. The bound is
        // at most isize::MAX / 8. Thus this comparison proves both that
        // start + count cannot wrap and that its last read is in range.
        let remaining = b.ins().isub(bound, offset);
        let fits = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, count, remaining);
        require(b, fits, ordinary);
        let end = b.ins().iadd(start, count);
        let nonempty = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        ([start, end], nonempty)
    }

    pub(super) fn increment(&self, axis: usize) -> u64 {
        self.counted.as_ref().map_or(1, |proof| proof.scales[axis])
    }

    pub(super) fn intervals(
        &self,
        b: &mut FunctionBuilder<'_>,
        params: &BTreeMap<u32, Value>,
        first: Value,
        ordinary: Block,
        local_bounds: bool,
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
            if local_bounds {
                // A hit jumps directly to the ordered records. Keep the
                // clipping operations on the rebuild edge, even when their
                // inputs are invariant in the inner fold.
                for bound in [limit, start, end] {
                    b.func.preserve_value_placement(bound);
                }
            }
            // If base + width wrapped, end <= base <= start. Thus a
            // nonempty interval also proves every skipped addition safe.
            let valid = b.ins().icmp(IntCC::UnsignedLessThan, start, end);
            admitted = b.ins().band(admitted, valid);
            spans.push((start, end));
        }
        require(b, admitted, ordinary);
        if let Some(proof) = &self.counted {
            for ((span, axis), &scale) in spans.iter_mut().zip(&self.axes).zip(&proof.scales) {
                let mut weighted = |index| {
                    let zero_based = b
                        .ins()
                        .iadd_imm(index, axis.allowed.start.wrapping_neg() as i64);
                    b.ins().imul_imm(zero_based, scale as i64)
                };
                *span = (weighted(span.0), weighted(span.1));
            }
        }
        spans
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Word::{Bits as B, FoldExpression as E};

    #[test]
    fn only_strict_counted_subspans_use_local_placement() {
        let mut grid = Grid {
            axes: vec![Axis {
                id: 0,
                base: 0,
                stride: 1,
                width: 4,
                allowed: 1..5,
            }],
            active: Arm {
                steps: vec![],
                bounds: [B(1), B(1)],
            },
            counted: Some(Counted {
                table: 0,
                scales: vec![1],
                width: 7,
                max_index: 4,
                max_offset: 21,
            }),
        };
        let capacity = grid.schedule_capacity().unwrap();
        assert_eq!(grid.subspan_members(capacity), None);
        grid.axes[0].width -= 1;
        assert_eq!(
            grid.subspan_members(grid.schedule_capacity().unwrap()),
            Some(21)
        );
        grid.counted = None;
        assert_eq!(grid.subspan_members(1), None);
    }

    #[test]
    fn table_and_stream_must_use_the_same_scaled_digits() {
        let axes = [2, 3];
        let prefix = [
            Step::Total(Op::U64Sub, [E(0), B(2)]),
            Step::Total(Op::U64Mul, [E(2), B(7)]),
            Step::Total(Op::U64Sub, [E(1), B(3)]),
            Step::Total(Op::U64Add, [E(3), E(4)]),
            Step::Total(Op::U64Add, [B(1), E(5)]),
            Step::Total(Op::U64Mul, [B(13), E(5)]),
            Step::Total(Op::U64Add, [E(7), B(1)]),
        ];
        assert_eq!(strides(&axes, &prefix, E(6), E(8)), Some((vec![7, 1], 13)));
        assert_eq!(strides(&axes, &prefix, E(6), E(7)), None);
        assert_eq!(strides(&axes, &prefix, E(6), E(3)), None);
        let mut other = prefix.clone();
        other[6] = Step::Total(Op::U64Add, [E(7), E(1)]);
        assert_eq!(strides(&axes, &other, E(6), E(8)), None);
        other[6] = Step::Total(Op::U64Add, [E(7), B(1)]);
        other[5] = Step::Total(Op::U64Mul, [E(3), E(4)]);
        assert_eq!(strides(&axes, &other, E(6), E(8)), None);
        other[5] = Step::Scalar(Op::U64Mul, [E(5), B(13)]);
        assert_eq!(strides(&axes, &other, E(6), E(8)), None);
    }

    #[test]
    fn reject_incompatible_scales_even_with_matching_origins() {
        let p = [
            Step::Total(Op::U64Add, [E(0), E(1)]),
            Step::Total(Op::U64Add, [E(2), B(1)]),
            Step::Total(Op::U64Add, [E(3), E(0)]),
        ];
        assert_eq!(strides(&[0, 0], &p, E(3), E(4)), None);
        assert_eq!(strides(&[0, 0], &p, E(3), E(3)), Some((vec![1, 1], 1)));
        assert_eq!(strides(&[0, 0], &p, E(0), E(4)), None);
    }
}
