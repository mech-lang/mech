//! Advance a private row in groups of neighboring ordered prefix dots.
//! Each group is checked before its stores. The admitted row stays current
//! until its first ordinary tail cell or the unchanged source recurrence latch.
use super::super::numeric_cell_prefix::row_runs::proved_folded_row;
use super::super::numeric_map_dots::paired_terms;
use super::super::numeric_product_epilogues::finite;
use super::super::{
    numeric_dot_core::{self, Stream},
    numeric_phase_reductions::{row_dots::Rows, source_geometry},
};
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    compiler::f64_arithmetic,
    program::{
        compact::PrivatePhase,
        prepare::{
            numeric_maps::dots::{Dot, Expr},
            numeric_phase::{Fold, pointwise::Pointwise},
            readonly_numeric::{Operation, Proof},
        },
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeMatchValue as Source,
    NativeProgramArtifactPlan as Plan, NativeProgramFacts as Facts,
    NativeScalarOp::{F64Add, F64Mul},
    NativeTailLoop,
};

#[path = "numeric_phase_paired_solve.rs"]
pub(in crate::native_artifact) mod solve;

pub(super) struct Run {
    pub site: usize,
    pub write: usize,
    pub after_write: u32,
    array: usize,
    stationary: u32,
    column: u32,
    incoming: u32,
    shape: [u64; 3],
    maximum: u64,
    shared_is_left: bool,
    direction: CoefficientDirection,
    epilogue: Pointwise<3>,
}

#[derive(Clone, Copy)]
enum CoefficientDirection {
    Rows,
    Columns,
}

impl CoefficientDirection {
    fn steps(self, pitch: i64) -> (i64, i64) {
        match self {
            Self::Rows => (8, pitch),
            Self::Columns => (pitch, 8),
        }
    }
}

/// The source prefix reads the solved part of a stationary row followed by
/// the matching term in the moving column. The private phase admits the
/// same full bank for both reads and the following triangular update.
fn staged_column_prefix(
    plan: &Plan,
    proof: &Proof,
    fold: &Fold,
    private: &PrivatePhase,
) -> Option<(usize, [u64; 3], u32)> {
    let shadow = private.shadow.as_ref()?;
    if shadow.projection.is_some() {
        return None;
    }
    let dot = Dot::derive(plan, &fold.source.region, None)?;
    let [left, right] = dot.operands;
    let [left_row, left_term] = left.indices.as_slice() else {
        return None;
    };
    let [right_term, right_column] = right.indices.as_slice() else {
        return None;
    };
    let Expr::Capture(row) = left_row.expr else {
        return None;
    };
    if left_term.expr != Expr::Coordinate(0)
        || right_term.expr != Expr::Coordinate(0)
        || right_column.expr != Expr::Capture(fold.source.last)
        || row == fold.source.last
    {
        return None;
    }
    let array = *fold.arrays.get(left.matrix)?;
    if fold.arrays.get(right.matrix) != Some(&array) {
        return None;
    }
    let bank = shadow.banks.iter().find(|bank| bank.array == array)?;
    let [rows, columns] = bank.shape;
    let shape = [bank.elements, rows, columns];
    let parent = proof.arrays.get(array)?;
    for operand in [left, right] {
        let child = fold.source.region.matrices.get(operand.matrix)?;
        if child.width != 8 || source_geometry(plan, parent, child)? != shape {
            return None;
        }
    }
    Some((array, shape, row))
}

fn column_prefixes<const WIDTH: usize>(
    b: &mut FunctionBuilder<'_>,
    common: Value,
    moving: Value,
    pitch: i64,
    count: Value,
) -> [Value; WIDTH] {
    let pitch = b.ins().iconst(types::I64, pitch);
    let lane = b.ins().iconst(types::I64, 8);
    let left = Stream {
        pointer: common,
        step: lane,
        vector: false,
    };
    let right = Stream {
        pointer: moving,
        step: pitch,
        vector: true,
    };
    let pairs =
        numeric_dot_core::emit_register_tile(b, left, pitch, 1, right, WIDTH / 2, count, true);
    std::array::from_fn(|cell| b.ins().extractlane(pairs[cell / 2], (cell % 2) as u8))
}

struct Suffix<'a, 'p> {
    facts: &'a Facts<'p>,
    proof: &'a Proof,
    at: u32,
    remaining: usize,
    definitions: Vec<Source>,
}

impl Suffix<'_, '_> {
    fn advance(&mut self) -> Option<usize> {
        loop {
            self.remaining = self.remaining.checked_sub(1)?;
            let at = self.at as usize;
            if !self.proof.sites.contains(&at) {
                return None;
            }
            let block = self.facts.plan().blocks().get(at)?;
            let Term::Scalar(Branch::Jump(next)) = block.terminator() else {
                return None;
            };
            self.at = next;
            if !matches!(block.action(), Action::Scalar(Scalar::None)) {
                return Some(at);
            }
        }
    }

    /// Follow a closed slice to the row writer. Loads are identified by bank
    /// and coordinates. Their order and the operations using them are free.
    fn row_expression(
        &mut self,
        array: usize,
        row: u32,
        column: u32,
        sum: Source,
    ) -> Option<(usize, Pointwise<3>)> {
        let mut slots = std::collections::BTreeMap::from([(sum.get(), 1usize)]);
        let mut loaded = [false; 2];
        let mut steps = Vec::new();
        loop {
            let at = self.advance()?;
            if let Some(Operation::CellWrite { incoming, .. }) = self.proof.action(at) {
                let result = *slots.get(incoming)?;
                return Some((at, Pointwise::prove(steps, result, Some(2))?));
            }
            let (word, slot) = match self.facts.plan().blocks()[at].action() {
                Action::LibraryCall { output, .. } => {
                    let Operation::CellRead {
                        array: bank,
                        row: y,
                        column: x,
                        output: id,
                    } = self.proof.action(at)?
                    else {
                        return None;
                    };
                    if (*bank, *x, *id) != (array, column, output.get()) {
                        return None;
                    }
                    let index = if *y == row {
                        0
                    } else if *y == column {
                        1
                    } else {
                        return None;
                    };
                    if std::mem::replace(&mut loaded[index], true) {
                        return None;
                    }
                    (*output, index * 2)
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let [left, right] = operands.as_ref() else {
                        return None;
                    };
                    steps.push((*op, [*slots.get(&left.get())?, *slots.get(&right.get())?]));
                    (*output, 2 + steps.len())
                }
                _ => return None,
            };
            if slots.insert(word.get(), slot).is_some() {
                return None;
            }
            self.definitions.push(word);
        }
    }
}

impl Run {
    pub fn derive(
        facts: &Facts<'_>,
        frames: &NativeBufferFrames,
        proof: &Proof,
        tail: &NativeTailLoop,
        private: &PrivatePhase,
    ) -> Option<Self> {
        if proof.arrays.iter().filter(|array| array.writable).count() != 1 {
            return None;
        }
        let plan = facts.plan();
        proof.actions.iter().find_map(|(site, action)| {
            let Operation::Reduce { fold } = action else {
                return None;
            };
            let source = &fold.source;
            if source.inclusive
                || source.constant_count
                || !plan.constants().iter().any(|constant| {
                    constant.value().get() == source.first
                        && matches!(constant.constant().data(), mech_core::ValueData::U64(1))
                })
            {
                return None;
            }
            let (array, shape, stationary, shared_is_left, direction) = if private.shadow.is_some()
            {
                let (array, shape, row) = staged_column_prefix(plan, proof, fold, private)?;
                (array, shape, row, true, CoefficientDirection::Columns)
            } else {
                let (array, shape, row, shared_is_left) =
                    Rows::derive(plan, fold)?.neighboring_prefix(fold)?;
                if !private.admits_row_fold_span(proof, array, shape) {
                    return None;
                }
                (
                    array,
                    shape,
                    row,
                    shared_is_left,
                    CoefficientDirection::Rows,
                )
            };
            let column = source.last;
            let fold_result = source.region.reduction.as_ref()?.scalar;
            let mut suffix = Suffix {
                facts,
                proof,
                at: source.after,
                remaining: proof.sites.len(),
                definitions: Vec::new(),
            };
            let copy = suffix.advance()?;
            let Action::Scalar(Scalar::Copy { source, output }) = plan.blocks()[copy].action()
            else {
                return None;
            };
            if source.get() != fold_result {
                return None;
            }
            suffix.definitions.extend([*source, *output]);
            let (write, epilogue) = suffix.row_expression(array, stationary, column, *output)?;
            let Operation::CellWrite {
                array: bank,
                row,
                column: x,
                incoming,
            } = proof.action(write)?
            else {
                return None;
            };
            if (*bank, *row, *x) != (array, stationary, column) {
                return None;
            }
            // Only the new coordinate and the second result may enter the
            // original writer. Every expression word is dead across it.
            if suffix.definitions.iter().copied().any(|word| {
                word.get() != *incoming
                    && facts
                        .old_value_has_future_reads(word, write as u32)
                        .unwrap_or(true)
            }) {
                return None;
            }
            let stop = proved_folded_row(facts, frames, proof, tail, *site, write, 2)?;
            if stop != stationary {
                return None;
            }
            Some(Self {
                site: *site,
                write,
                after_write: suffix.at,
                array,
                stationary,
                column,
                incoming: *incoming,
                shape,
                maximum: fold.source.maximum,
                shared_is_left,
                direction,
                epilogue,
            })
        })
    }

    pub fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        ordinary: Block,
        after_write: Block,
    ) {
        let [_, rows, columns] = self.shape;
        let row = words.read(b, self.stationary as usize);
        let column = words.read(b, self.column as usize);
        let next = b.ins().iadd_imm(column, 1);
        let minimum = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, column, 2);
        let last_column = columns.saturating_sub(1).min(self.maximum) as i64;
        let maximum = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, column, last_column);
        let row_in_span = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, row, rows as i64);
        let follows = b.ins().icmp(IntCC::UnsignedLessThan, next, row);
        let fits = b.ins().band(minimum, maximum);
        let fits = b.ins().band(fits, row_in_span);
        let fits = b.ins().band(fits, follows);
        let admitted = b.create_block();
        b.ins().brif(fits, admitted, &[], ordinary, &[]);
        b.switch_to_block(admitted);

        let base = words.read(b, shadow + proof.view(self.array));
        let pitch = (columns * 8) as i64;
        let row_start = |b: &mut FunctionBuilder<'_>, index| {
            let index0 = b.ins().iadd_imm(index, -1);
            let offset = b.ins().imul_imm(index0, pitch);
            b.ins().iadd(base, offset)
        };
        let common = row_start(b, row);
        let (term_step, output_step) = self.direction.steps(pitch);
        let first_moving = match self.direction {
            CoefficientDirection::Rows => row_start(b, column),
            CoefficientDirection::Columns => {
                let column0 = b.ins().iadd_imm(column, -1);
                let bytes = b.ins().ishl_imm(column0, 3);
                b.ins().iadd(base, bytes)
            }
        };
        let body = b.create_block();
        let current = b.append_block_param(body, types::I64);
        let moving = b.append_block_param(body, types::I64);
        let done = b.create_block();
        let last = b.append_block_param(done, types::I64);
        let value = b.append_block_param(done, types::F64);

        // Four cells share the common prefix when the certified layout makes
        // every neighboring vector load a fixed displacement. The existing
        // pair covers a short row or the last two off-diagonal cells.
        let fits_four = |b: &mut FunctionBuilder<'_>, column| {
            let third = b.ins().iadd_imm(column, 2);
            let fourth = b.ins().iadd_imm(column, 3);
            let in_span = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, third, last_column);
            let before_stop = b.ins().icmp(IntCC::UnsignedLessThan, fourth, row);
            b.ins().band(in_span, before_stop)
        };
        let fits_pair = |b: &mut FunctionBuilder<'_>, column| {
            let second = b.ins().iadd_imm(column, 1);
            let in_span = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, column, last_column);
            let before_stop = b.ins().icmp(IntCC::UnsignedLessThan, second, row);
            b.ins().band(in_span, before_stop)
        };
        if rows >= 7
            && last_column >= 5
            && pitch % 16 == 0
            && pitch <= i64::from((i32::MAX - 24) / 3)
        {
            let wide = b.create_block();
            let wide_column = b.append_block_param(wide, types::I64);
            let wide_moving = b.append_block_param(wide, types::I64);
            let wide_fits = fits_four(b, column);
            let start = [column.into(), first_moving.into()];
            b.ins().brif(wide_fits, wide, &start, body, &start);
            b.switch_to_block(wide);

            // A miss recovers at the first cell of this group. No write of
            // this group has happened, and preceding writes stay committed.
            words.write(b, self.column as usize, wide_column);
            let count = b.ins().iadd_imm(wide_column, -1);
            let fourth = self.emit_four(b, common, wide_moving, count, pitch as i32, ordinary);
            let future = b.ins().iadd_imm(wide_column, 4);
            let future_moving = b.ins().iadd_imm(wide_moving, 4 * output_step);
            let advanced = [future.into(), future_moving.into()];
            let more_wide = fits_four(b, future);
            let finish_wide = b.create_block();
            b.ins().brif(more_wide, wide, &advanced, finish_wide, &[]);
            b.switch_to_block(finish_wide);

            let more_pair = fits_pair(b, future);
            let last_wide = b.ins().iadd_imm(wide_column, 3);
            b.ins().brif(
                more_pair,
                body,
                &advanced,
                done,
                &[last_wide.into(), fourth.into()],
            );
        } else {
            b.ins().jump(body, &[column.into(), first_moving.into()]);
        }
        b.switch_to_block(body);

        // A checked miss after earlier successful pairs resumes the ordinary
        // source at this exact column on the same current bank.
        words.write(b, self.column as usize, current);
        let count = b.ins().iadd_imm(current, -1);
        let adjacent = b.ins().iadd_imm(moving, output_step);
        let [total, prefix] = match self.direction {
            CoefficientDirection::Rows => paired_terms::emit_contiguous_rows(
                b,
                [moving, adjacent],
                common,
                count,
                self.shared_is_left,
            ),
            CoefficientDirection::Columns => column_prefixes(b, common, moving, pitch, count),
        };
        finite(b, total, false, ordinary);
        let bytes = b.ins().ishl_imm(count, 3);
        let load = |b: &mut FunctionBuilder<'_>, address, at| {
            b.ins().load(types::F64, MemFlags::new(), address, at)
        };
        let cell = b.ins().iadd(common, bytes);
        let coefficient_offset = if term_step == 8 {
            bytes
        } else {
            b.ins().imul_imm(count, term_step)
        };
        let diag = b.ins().iadd(moving, coefficient_offset);
        let first_old = load(b, cell, 0);
        let first_diag = load(b, diag, 0);
        let first = self
            .epilogue
            .lower([first_old, total, first_diag], |op, a, c| {
                f64_arithmetic(b, op, a, c)
            });
        finite(b, first, false, ordinary);
        let tail_row = b.ins().iadd(adjacent, coefficient_offset);
        let tail_value = load(b, tail_row, 0);
        let (left, right) = if self.shared_is_left {
            (first, tail_value)
        } else {
            (tail_value, first)
        };
        let term = f64_arithmetic(b, F64Mul, left, right);
        let total = f64_arithmetic(b, F64Add, prefix, term);
        finite(b, total, false, ordinary);
        let second_old = load(b, cell, 8);
        let second_diag = load(b, tail_row, term_step as i32);
        let second = self
            .epilogue
            .lower([second_old, total, second_diag], |op, a, c| {
                f64_arithmetic(b, op, a, c)
            });
        finite(b, second, false, ordinary);

        b.ins().store(MemFlags::new(), first, cell, 0);
        b.ins().store(MemFlags::new(), second, cell, 8);
        let future = b.ins().iadd_imm(current, 2);
        let more = fits_pair(b, future);
        let next_moving = b.ins().iadd_imm(adjacent, output_step);
        let last_pair = b.ins().iadd_imm(current, 1);
        b.ins().brif(
            more,
            body,
            &[future.into(), next_moving.into()],
            done,
            &[last_pair.into(), second.into()],
        );

        b.switch_to_block(done);
        // Reenter the ordinary successor with the coordinate of its just
        // completed write. Its existing latch advances to the remaining cell.
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), value);
        words.write(b, self.column as usize, last);
        words.write(b, self.incoming as usize, bits);
        b.ins().jump(after_write, &[]);
    }

    fn emit_four(
        &self,
        b: &mut FunctionBuilder<'_>,
        common: Value,
        moving: Value,
        count: Value,
        pitch: i32,
        ordinary: Block,
    ) -> Value {
        let prefixes = match self.direction {
            CoefficientDirection::Rows => paired_terms::emit_contiguous_four_rows(
                b,
                moving,
                common,
                count,
                pitch,
                self.shared_is_left,
            ),
            CoefficientDirection::Columns => {
                column_prefixes(b, common, moving, i64::from(pitch), count)
            }
        };
        let (term_step, output_step) = self.direction.steps(i64::from(pitch));
        let bytes = b.ins().ishl_imm(count, 3);
        let targets = b.ins().iadd(common, bytes);
        let coefficient_offset = if term_step == 8 {
            bytes
        } else {
            b.ins().imul_imm(count, term_step)
        };
        let coefficients = b.ins().iadd(moving, coefficient_offset);
        let flags = MemFlags::new();
        let mut results = prefixes;
        for (index, mut sum) in prefixes.into_iter().enumerate() {
            let output_offset = index as i32 * output_step as i32;
            for (prior, &result) in results[..index].iter().enumerate() {
                let coefficient = b.ins().load(
                    types::F64,
                    flags,
                    coefficients,
                    output_offset + prior as i32 * term_step as i32,
                );
                let (left, right) = if self.shared_is_left {
                    (result, coefficient)
                } else {
                    (coefficient, result)
                };
                let term = f64_arithmetic(b, F64Mul, left, right);
                sum = f64_arithmetic(b, F64Add, sum, term);
            }
            let at = index as i32 * 8;
            let old = b.ins().load(types::F64, flags, targets, at);
            let diagonal_offset = output_offset + index as i32 * term_step as i32;
            let diagonal = b
                .ins()
                .load(types::F64, flags, coefficients, diagonal_offset);
            let value = self
                .epilogue
                .lower([old, sum, diagonal], |op, a, c| f64_arithmetic(b, op, a, c));
            results[index] = value;
        }
        // A nonfinite prefix cannot become finite through subtraction and
        // division. Check all four corrections together before writing any
        // cell. The source continuation still replays from this group's first
        // cell, where it can recover the original exceptional value or error.
        let [first, second, third, fourth] = results.map(|value| b.ins().fabs(value));
        let low = b.ins().fmax(first, second);
        let high = b.ins().fmax(third, fourth);
        let largest = b.ins().fmax(low, high);
        finite(b, largest, false, ordinary);
        for (index, value) in results.into_iter().enumerate() {
            b.ins().store(flags, value, targets, index as i32 * 8);
        }
        results[3]
    }
}
