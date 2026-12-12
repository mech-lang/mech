//! Piecewise affine, input-free integer comprehensions. Each path is proved
//! over an entire rectangle. No element values are enumerated at compile time.
use super::super::{checked_maps, layout::Layout, owner_flow::OwnerFlow, recipes::Recipe};
use super::{kernel::chunks, proof::fixed_range};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Module};
use mech_core::ValueData;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeMatchValue as Id,
    NativeProgramArtifactPlan as Plan, NativeScalarKind as Kind, NativeScalarOp as Op,
};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

const MAX_PIECES: usize = 16;
const MAX_SITES: usize = 256;

type Rect = [Range<u64>; 2];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Axis {
    Row,
    Column,
    Ordinal,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Series {
    axis: Axis,
    start: i64,
    step: i64,
}

impl Series {
    fn is_zero(self) -> bool {
        self.start == 0 && self.step == 0
    }

    fn first(axis: Axis) -> Self {
        Self {
            axis,
            start: 0,
            step: 1,
        }
    }

    /// The extrema of a linear function on a finite axis are at its endpoints.
    /// Check every operation, even if a later operation cancels it.
    fn checked(self, count: u64, width: Option<u64>, unsigned: bool) -> Option<Self> {
        let len = match self.axis {
            Axis::Row => count / width?,
            Axis::Column => width?,
            Axis::Ordinal => count,
        };
        let end = i128::from(self.start) + i128::from(self.step) * i128::from(len - 1);
        let last = i64::try_from(end).ok()?;
        (!unsigned || self.start.min(last) >= 0).then_some(self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    Bits(u64),
    Linear(Series),
    Equal(Axis, u64),
}

impl Word {
    fn bits(self) -> Option<u64> {
        if let Self::Bits(n) = self {
            Some(n)
        } else {
            None
        }
    }

    fn scalar(self, unsigned: bool) -> Option<i64> {
        let bits = self.bits()?;
        if unsigned {
            i64::try_from(bits).ok()
        } else {
            Some(bits as i64)
        }
    }

    fn series(self) -> Option<Series> {
        match self {
            Self::Bits(k) => Some(Series {
                axis: Axis::Row,
                start: k as i64,
                step: 0,
            }),
            Self::Linear(s) if s.axis != Axis::Ordinal => Some(s),
            _ => None,
        }
    }
}

struct Grid {
    count: u64,
    width: Option<u64>,
}

impl Grid {
    fn primitive(&mut self, op: Op, args: &[Word]) -> Option<Word> {
        use Op::*;
        use Word::*;
        if let (U64ToI64, [a]) = (op, args) {
            // Unsigned expressions already had both endpoints checked
            // against i64::MAX. Reject a wider literal as well.
            if let Bits(v) = *a {
                i64::try_from(v).ok()?;
            }
            return Some(*a);
        }
        let &[a, b] = args else { return None };
        if matches!(op, U64Div | U64Rem) {
            if a != Linear(Series::first(Axis::Ordinal)) {
                return None;
            }
            let width = b.bits()?;
            if width < 2 || self.count % width != 0 || *self.width.get_or_insert(width) != width {
                return None;
            }
            return Some(Linear(Series::first(if op == U64Div {
                Axis::Row
            } else {
                Axis::Column
            })));
        }
        let (s, literal, reversed) = match (a, b) {
            (Linear(s), Bits(_)) => (s, b, false),
            (Bits(_), Linear(s)) => (s, a, true),
            _ => return None,
        };
        if op == U64Eq {
            if s.axis == Axis::Ordinal || s.step != 1 {
                return None;
            }
            let point = i128::from(literal.bits()?) - i128::from(s.start);
            return Some(u64::try_from(point).map_or(Bits(0), |at| Equal(s.axis, at)));
        }
        let unsigned = matches!(op, U64Add | U64Sub);
        let k = literal.scalar(unsigned)?;
        let (start, step) = match op {
            U64Add | I64Add => (s.start.checked_add(k)?, s.step),
            U64Sub | I64Sub if reversed => (k.checked_sub(s.start)?, s.step.checked_neg()?),
            U64Sub | I64Sub => (s.start.checked_sub(k)?, s.step),
            I64Mul => (s.start.checked_mul(k)?, s.step.checked_mul(k)?),
            _ => return None,
        };
        let result = Series {
            axis: s.axis,
            start,
            step,
        };
        Some(Linear(result.checked(self.count, self.width, unsigned)?))
    }

    fn whole(&self) -> Option<Rect> {
        let width = self.width?;
        Some([0..self.count / width, 0..width])
    }
}

// Continue down the equal path when the point is in the current rectangle.
// Revisit each nonempty side on its own. Every split is disjoint and exhaustive.
fn decide(word: Word, rect: &mut Rect, pending: &mut Vec<Rect>) -> Option<bool> {
    let Word::Equal(axis, at) = word else {
        return match word.bits()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        };
    };
    let dim = match axis {
        Axis::Row => 0,
        Axis::Column => 1,
        Axis::Ordinal => return None,
    };
    let span = rect[dim].clone();
    if !span.contains(&at) {
        return Some(false);
    }
    for part in [span.start..at, (at + 1)..span.end] {
        if !part.is_empty() {
            let mut other = rect.clone();
            other[dim] = part;
            pending.push(other);
        }
    }
    rect[dim] = at..at + 1;
    Some(true)
}

struct Piece {
    rect: Rect,
    series: Series,
}

pub(in crate::native_artifact::program::compact) struct Fill {
    pub collection: u32,
    pub first: u64,
    pub count: u64,
    width: u64,
    pieces: Vec<Piece>,
}

fn lookup(plan: &Plan, values: &BTreeMap<u32, Vec<Word>>, id: Id) -> Option<Vec<Word>> {
    if let Some(word) = values.get(&id.get()) {
        return Some(word.clone());
    }
    let constant = plan.constants().iter().find(|c| c.value() == id)?;
    let bits = match constant.constant().data() {
        ValueData::U64(k) => *k,
        ValueData::I64(k) => *k as u64,
        ValueData::Bool(k) => u64::from(*k),
        _ => return None,
    };
    Some(vec![Word::Bits(bits)])
}

impl Fill {
    pub(in crate::native_artifact::program::compact) fn derive(
        plan: &Plan,
        layout: &Layout,
        recipes: &[Recipe],
        owners: &OwnerFlow,
        owns: &impl Fn(usize) -> bool,
        iteration: u32,
    ) -> Option<Self> {
        let (cursor, first, count, push) = fixed_range(plan, layout, iteration)?;
        let mut grid = Grid { count, width: None };
        let ordinal = Series {
            axis: Axis::Ordinal,
            start: first.try_into().ok()?,
            step: 1,
        }
        .checked(count, None, true)?;
        let mut pieces = Vec::new();
        let mut pending = Vec::new();
        let mut visited = BTreeSet::new();
        let mut defined = BTreeMap::new();
        loop {
            let mut rect = pending.pop();
            let mut site = cursor.body();
            let mut values = BTreeMap::<u32, Vec<Word>>::new();
            let mut path = BTreeSet::new();
            loop {
                let block = plan.blocks().get(site as usize)?;
                if block.iteration() != Some(iteration)
                    || !owns(site as usize)
                    || plan.activation_boundary() == Some(site)
                    || !owners.retire_after(site as usize).is_empty()
                    || !path.insert(site)
                    || path.len() > MAX_SITES
                {
                    return None;
                }
                visited.insert(site);
                let words = |id: Id| lookup(plan, &values, id);
                let scalar = |id: Id| match words(id)?.as_slice() {
                    [v] => Some(*v),
                    _ => None,
                };
                let output = match recipes.get(site as usize)? {
                    Recipe::Aggregate(action) => Some(checked_maps::aggregate(
                        layout,
                        action,
                        Word::Bits,
                        Word::bits,
                        words,
                    )?),
                    Recipe::None => match block.action() {
                        Action::CollectionElement { iteration: root } if *root == iteration => {
                            Some((cursor.element()?, vec![Word::Linear(ordinal)]))
                        }
                        Action::Scalar(Scalar::None) => None,
                        Action::Scalar(Scalar::Primitive {
                            op,
                            operands,
                            output,
                        }) => {
                            let args = operands
                                .iter()
                                .map(|v| scalar(*v))
                                .collect::<Option<Vec<_>>>()?;
                            Some((*output, vec![grid.primitive(*op, &args)?]))
                        }
                        Action::CollectionPush { collection, value } => {
                            if site != push
                                || *collection != cursor.collection()
                                || plan.values()[value.get() as usize].scalar_kind()
                                    != Some(Kind::I64)
                                || block.terminator() != Term::Scalar(Branch::Jump(cursor.latch()))
                                || !owners
                                    .retire_on_edge(site as usize, cursor.latch() as usize)
                                    .is_empty()
                            {
                                return None;
                            }
                            pieces.push(Piece {
                                rect: rect?,
                                series: scalar(*value)?.series()?,
                            });
                            break;
                        }
                        _ => return None,
                    },
                    _ => return None,
                };
                if let Some((id, words)) = output {
                    let ty = layout.ty(id.get());
                    if ty.words != words.len() || !ty.owners.is_empty() {
                        return None;
                    }
                    defined.insert(id.get(), id);
                    values.insert(id.get(), words);
                }
                let after = |id: Id| match lookup(plan, &values, id)?.as_slice() {
                    [word] => Some(*word),
                    _ => None,
                };
                let mut test = |word| {
                    if rect.is_none() {
                        rect = grid.whole();
                    }
                    let take = decide(word, rect.as_mut()?, &mut pending)?;
                    (pending.len() + pieces.len() < MAX_PIECES).then_some(take)
                };
                let next = match block.terminator() {
                    Term::Scalar(Branch::Jump(to)) => to,
                    Term::Scalar(Branch::Branch { condition, yes, no }) => {
                        if test(after(condition)?)? { yes } else { no }
                    }
                    Term::Scalar(Branch::LiteralBranch {
                        left,
                        right,
                        yes,
                        no,
                    }) => {
                        let same = match (after(left)?, after(right)?) {
                            (Word::Bits(a), Word::Bits(b)) => a == b,
                            (w, Word::Bits(k)) | (Word::Bits(k), w) if k <= 1 => {
                                test(w)? == (k == 1)
                            }
                            _ => return None,
                        };
                        if same { yes } else { no }
                    }
                    _ => return None,
                };
                if !owners
                    .retire_on_edge(site as usize, next as usize)
                    .is_empty()
                {
                    return None;
                }
                site = next;
            }
            if pending.is_empty() {
                break;
            }
        }
        if pieces.len() < 2 {
            return None;
        }
        checked_maps::closed(plan, defined.values().copied(), |site| {
            visited.contains(&site)
        })?;
        Some(Self {
            collection: cursor.collection(),
            first,
            count,
            width: grid.width?,
            pieces,
        })
    }

    pub(in crate::native_artifact::program::compact) fn define<M: Module>(
        &self,
        module: &mut M,
    ) -> Result<FuncId, NativeCompileError> {
        let mut signature = module.make_signature();
        signature.params.push(AbiParam::new(types::I64));
        signature.returns.push(AbiParam::new(types::I64));
        let function = module
            .declare_anonymous_function(&signature)
            .map_err(backend)?;
        let mut context = module.make_context();
        context.func.signature = signature;
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let output = b.block_params(entry)[0];
        let zero_cells = self
            .pieces
            .iter()
            .filter(|piece| piece.series.is_zero())
            .map(|piece| {
                let [rows, columns] = &piece.rect;
                (rows.end - rows.start) * (columns.end - columns.start)
            })
            .sum::<u64>();
        // The pieces cover the complete fixed extent. Clearing the entire
        // private buffer avoids strided zero loops and rewrites at most a
        // quarter of the cells when the nonzero pieces are overlaid.
        let bulk_zero = zero_cells >= self.count - self.count / 4;
        if bulk_zero {
            let byte = b.ins().iconst(types::I8, 0);
            let bytes = b.ins().iconst(types::I64, (self.count * 8) as i64);
            b.call_memset(module.target_config(), output, byte, bytes);
        }
        for piece in self
            .pieces
            .iter()
            .filter(|piece| !bulk_zero || !piece.series.is_zero())
        {
            piece.emit(&mut b, output, self.width);
        }
        let success = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[success]);
        b.seal_all_blocks();
        b.finalize();
        module
            .define_function(function, &mut context)
            .map_err(backend)?;
        Ok(function)
    }
}

impl Piece {
    fn emit(&self, b: &mut FunctionBuilder<'_>, output: Value, width: u64) {
        let [rows, cols] = &self.rect;
        let series = self.series;
        let first = b.ins().iconst(types::I64, rows.start as i64);
        chunks(b, first, rows.end - rows.start, 1, |b, row| {
            let bytes = b.ins().imul_imm(row, (width * 8) as i64);
            let base = b.ins().iadd(output, bytes);
            let first = b.ins().iadd_imm(base, (cols.start * 8) as i64);
            let count = cols.end - cols.start;
            let (seed, step) = if series.axis == Axis::Column {
                let start = (i128::from(series.start)
                    + i128::from(series.step) * i128::from(cols.start))
                    as i64;
                (b.ins().iconst(types::I64, start), series.step)
            } else {
                let delta = b.ins().imul_imm(row, series.step);
                (b.ins().iadd_imm(delta, series.start), 0)
            };
            let zero = b.ins().iconst(types::I64, 0);
            let cell = |b: &mut FunctionBuilder<'_>, at| {
                let delta = b.ins().imul_imm(at, step);
                let value = b.ins().iadd(seed, delta);
                let bytes = b.ins().ishl_imm(at, 3);
                (value, b.ins().iadd(first, bytes))
            };
            let tail = chunks(b, zero, count, 2, |b, at| {
                let (value, destination) = cell(b, at);
                let mut pair = b.ins().splat(types::I64X2, value);
                if step != 0 {
                    let next = b.ins().iadd_imm(value, step);
                    pair = b.ins().insertlane(pair, next, 1);
                }
                b.ins().store(MemFlags::new(), pair, destination, 0);
            });
            if count % 2 != 0 {
                let (value, destination) = cell(b, tail);
                b.ins().store(MemFlags::new(), value, destination, 0);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_series_rejects_invalid_geometry_and_intermediate_overflow() {
        use Word::*;
        let mut grid = Grid {
            count: 420,
            width: None,
        };
        let n = Linear(Series::first(Axis::Ordinal));
        for width in [0, 1, 19, 421] {
            assert!(grid.primitive(Op::U64Div, &[n, Bits(width)]).is_none());
        }
        let col = grid.primitive(Op::U64Rem, &[n, Bits(21)]).unwrap();
        assert!(grid.primitive(Op::U64Div, &[n, Bits(20)]).is_none());
        assert!(grid.primitive(Op::U64ToI64, &[Bits(1 << 63)]).is_none());
        assert!(grid.primitive(Op::U64Sub, &[col, Bits(1)]).is_none());
        let signed = grid.primitive(Op::U64ToI64, &[col]).unwrap();
        for (op, x, y) in [
            (Op::I64Mul, signed, Bits(i64::MAX as u64)),
            (Op::I64Sub, Bits(i64::MIN as u64), signed),
            (Op::I64Add, signed, Bits(i64::MAX as u64 - 19)),
        ] {
            assert!(grid.primitive(op, &[x, y]).is_none());
        }
        assert!(
            grid.primitive(Op::I64Add, &[signed, Bits(i64::MAX as u64 - 20)])
                .is_some()
        );
    }

    #[test]
    fn equality_splits_cover_each_cell_once() {
        for axis in [Axis::Row, Axis::Column] {
            for at in 0..12 {
                let mut rect = [2..8, 3..10];
                let mut rest = Vec::new();
                let take = decide(Word::Equal(axis, at), &mut rect, &mut rest).unwrap();
                for row in 0..12 {
                    for col in 0..12 {
                        let inside = (2..8).contains(&row) && (3..10).contains(&col);
                        let hit = |p: &Rect| p[0].contains(&row) && p[1].contains(&col);
                        assert_eq!(
                            usize::from(hit(&rect)) + rest.iter().filter(|p| hit(p)).count(),
                            usize::from(inside)
                        );
                        let coordinate = if axis == Axis::Row { row } else { col };
                        assert_eq!(take && hit(&rect), inside && coordinate == at);
                    }
                }
            }
        }
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn disjoint_odd_spans_preserve_neighbors_and_signed_ramps() {
        use cranelift_jit::{JITBuilder, JITModule};
        use cranelift_module::default_libcall_names;
        let builder =
            JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
        let mut module = JITModule::new(builder);
        let mut pieces = Vec::new();
        for (rows, cols, axis, start, step) in [
            (1..6, 2..3, Axis::Row, 4, -5),
            (2..7, 3..10, Axis::Column, -25, 6),
            (7..8, 0..12, Axis::Row, 9, 0),
        ] {
            pieces.push(Piece {
                rect: [rows, cols],
                series: Series { axis, start, step },
            });
        }
        let fill = Fill {
            collection: 0,
            first: 7,
            count: 132,
            width: 12,
            pieces,
        };
        let function = fill.define(&mut module).unwrap();
        module.finalize_definitions().unwrap();
        let run: unsafe extern "C" fn(*mut i64) -> u64 =
            unsafe { std::mem::transmute(module.get_finalized_function(function)) };
        let mut data = [i64::MIN; 132];
        assert_eq!(unsafe { run(data.as_mut_ptr()) }, 0);
        for (i, cell) in data.into_iter().enumerate() {
            let expected = match (i / 12, i % 12) {
                (r @ 1..=5, 2) => 4 - 5 * r as i64,
                (2..=6, c @ 3..=9) => -25 + 6 * c as i64,
                (7, _) => 9,
                _ => i64::MIN,
            };
            assert_eq!(cell, expected, "at {i}");
        }
    }
}
