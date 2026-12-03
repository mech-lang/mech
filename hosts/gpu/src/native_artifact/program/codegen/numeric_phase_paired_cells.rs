//! Advance a private row in groups of neighboring ordered prefix dots.
//! Each group is checked before its stores. The admitted row stays current
//! until its first ordinary tail cell or the unchanged source recurrence latch.
use super::super::numeric_cell_prefix::row_runs::proved_folded_row;
use super::super::numeric_map_dots::paired_terms;
use super::super::numeric_phase_reductions::row_dots::Rows;
use super::super::numeric_product_epilogues::finite;
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    compiler::f64_arithmetic,
    program::{compact::PrivatePhase, prepare::readonly_numeric::{Operation, Proof}},
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeMatchValue as Source,
    NativeProgramFacts as Facts, NativeScalarOp::{self as Op, F64Add, F64Div, F64Mul, F64Sub},
    NativeTailLoop,
};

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
            let Term::Scalar(Branch::Jump(next)) = block.terminator() else { return None };
            self.at = next;
            if !matches!(block.action(), Action::Scalar(Scalar::None)) {
                return Some(at);
            }
        }
    }

    fn read(&mut self, bank: usize, y: u32, x: u32) -> Option<Source> {
        let at = self.advance()?;
        let Operation::CellRead { array, row, column, output } = self.proof.action(at)? else {
            return None;
        };
        let Action::LibraryCall { output: actual, .. } = self.facts.plan().blocks()[at].action() else {
            return None;
        };
        if (*array, *row, *column, *output) != (bank, y, x, actual.get()) {
            return None;
        }
        self.definitions.push(*actual);
        Some(*actual)
    }

    fn binary(&mut self, op: Op, left: Source, right: Source) -> Option<Source> {
        let at = self.advance()?;
        let Action::Scalar(Scalar::Primitive { op: actual, operands, output }) =
            self.facts.plan().blocks()[at].action()
        else {
            return None;
        };
        if *actual != op || operands.as_ref() != [left, right] {
            return None;
        }
        self.definitions.push(*output);
        Some(*output)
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
            let Operation::Reduce { fold } = action else { return None };
            let source = &fold.source;
            if source.inclusive || source.constant_count || !plan.constants().iter().any(|constant| {
                constant.value().get() == source.first
                    && matches!(constant.constant().data(), mech_core::ValueData::U64(1))
            }) {
                return None;
            }
            let (array, shape, stationary, shared_is_left) =
                Rows::derive(plan, fold)?.neighboring_prefix(fold)?;
            if !private.admits_row_fold_span(proof, array, shape) {
                return None;
            }
            let column = source.last;
            let fold_result = source.region.reduction.as_ref()?.scalar;
            let mut suffix = Suffix {
                facts, proof, at: source.after, remaining: 24, definitions: Vec::new(),
            };
            let copy = suffix.advance()?;
            let Action::Scalar(Scalar::Copy { source, output }) = plan.blocks()[copy].action() else {
                return None;
            };
            if source.get() != fold_result {
                return None;
            }
            suffix.definitions.extend([*source, *output]);
            let old = suffix.read(array, stationary, column)?;
            let difference = suffix.binary(F64Sub, old, *output)?;
            let diagonal = suffix.read(array, column, column)?;
            let value = suffix.binary(F64Div, difference, diagonal)?;
            let write = suffix.advance()?;
            let Operation::CellWrite { array: bank, row, column: x, incoming } = proof.action(write)? else {
                return None;
            };
            if (*bank, *row, *x, *incoming) != (array, stationary, column, value.get()) {
                return None;
            }
            // Only the new coordinate and the second result may enter the
            // original writer. Every expression word is dead across it.
            if suffix.definitions.iter().copied().any(|word| {
                word != value && facts.old_value_has_future_reads(word, write as u32).unwrap_or(true)
            }) {
                return None;
            }
            let stop = proved_folded_row(facts, frames, proof, tail, *site, write, 2)?;
            if stop != stationary {
                return None;
            }
            Some(Self {
                site: *site, write, after_write: suffix.at, array, stationary, column,
                incoming: *incoming,
                shape, maximum: fold.source.maximum, shared_is_left,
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
        let count = b.ins().iadd_imm(column, -1);
        let minimum = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, column, 2);
        let last_column = columns.saturating_sub(1).min(self.maximum) as i64;
        let maximum = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, column, last_column);
        let row_in_span = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, row, rows as i64);
        let follows = b.ins().icmp(IntCC::UnsignedLessThan, next, row);
        let even = b.ins().band_imm(count, 1);
        let paired = b.ins().icmp_imm(IntCC::Equal, even, 0);
        let fits = b.ins().band(minimum, maximum);
        let fits = b.ins().band(fits, row_in_span);
        let fits = b.ins().band(fits, follows);
        let fits = b.ins().band(fits, paired);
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
        let first_moving = row_start(b, column);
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
            let in_span = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, third, last_column);
            let before_stop = b.ins().icmp(IntCC::UnsignedLessThan, fourth, row);
            b.ins().band(in_span, before_stop)
        };
        let fits_pair = |b: &mut FunctionBuilder<'_>, column| {
            let second = b.ins().iadd_imm(column, 1);
            let in_span = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, column, last_column);
            let before_stop = b.ins().icmp(IntCC::UnsignedLessThan, second, row);
            b.ins().band(in_span, before_stop)
        };
        if rows >= 7 && last_column >= 5 && pitch % 16 == 0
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
            let future_moving = b.ins().iadd_imm(wide_moving, 4 * pitch);
            let advanced = [future.into(), future_moving.into()];
            let more_wide = fits_four(b, future);
            let finish_wide = b.create_block();
            b.ins().brif(more_wide, wide, &advanced, finish_wide, &[]);
            b.switch_to_block(finish_wide);

            let more_pair = fits_pair(b, future);
            let last_wide = b.ins().iadd_imm(wide_column, 3);
            b.ins().brif(more_pair, body, &advanced, done, &[last_wide.into(), fourth.into()]);
        } else {
            b.ins().jump(body, &[column.into(), first_moving.into()]);
        }
        b.switch_to_block(body);

        // A checked miss after earlier successful pairs resumes the ordinary
        // source at this exact column on the same current bank.
        words.write(b, self.column as usize, current);
        let count = b.ins().iadd_imm(current, -1);
        let adjacent = b.ins().iadd_imm(moving, pitch);
        let [total, prefix] = paired_terms::emit_contiguous_rows(
            b, [moving, adjacent], common, count, self.shared_is_left,
        );
        finite(b, total, false, ordinary);
        let bytes = b.ins().ishl_imm(count, 3);
        let load = |b: &mut FunctionBuilder<'_>, address, at| {
            b.ins().load(types::F64, MemFlags::new(), address, at)
        };
        let cell = b.ins().iadd(common, bytes);
        let diag = b.ins().iadd(moving, bytes);
        let first_old = load(b, cell, 0);
        let first_diag = load(b, diag, 0);
        let diff = f64_arithmetic(b, F64Sub, first_old, total);
        let first = f64_arithmetic(b, F64Div, diff, first_diag);
        finite(b, first, false, ordinary);
        let tail_row = b.ins().iadd(adjacent, bytes);
        let tail_value = load(b, tail_row, 0);
        let (left, right) = if self.shared_is_left { (first, tail_value) } else { (tail_value, first) };
        let term = f64_arithmetic(b, F64Mul, left, right);
        let total = f64_arithmetic(b, F64Add, prefix, term);
        finite(b, total, false, ordinary);
        let second_old = load(b, cell, 8);
        let second_diag = load(b, tail_row, 8);
        let diff = f64_arithmetic(b, F64Sub, second_old, total);
        let second = f64_arithmetic(b, F64Div, diff, second_diag);
        finite(b, second, false, ordinary);

        b.ins().store(MemFlags::new(), first, cell, 0);
        b.ins().store(MemFlags::new(), second, cell, 8);
        let future = b.ins().iadd_imm(current, 2);
        let more = fits_pair(b, future);
        let next_moving = b.ins().iadd_imm(adjacent, pitch);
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
        let pairs = b.ins().ushr_imm(count, 1);
        let prefixes = paired_terms::emit_contiguous_four_rows(
            b, moving, common, pairs, pitch, self.shared_is_left,
        );
        let bytes = b.ins().ishl_imm(count, 3);
        let targets = b.ins().iadd(common, bytes);
        let coefficients = b.ins().iadd(moving, bytes);
        let flags = MemFlags::new();
        let mut results = prefixes;
        for (index, mut sum) in prefixes.into_iter().enumerate() {
            let row_offset = index as i32 * pitch;
            for (prior, &result) in results[..index].iter().enumerate() {
                let coefficient = b.ins().load(
                    types::F64, flags, coefficients, row_offset + prior as i32 * 8,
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
            let diagonal = b.ins().load(types::F64, flags, coefficients, row_offset + at);
            let difference = f64_arithmetic(b, F64Sub, old, sum);
            let value = f64_arithmetic(b, F64Div, difference, diagonal);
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
