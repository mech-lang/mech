//! Advance a private row in pairs around its neighboring ordered prefix dots.
//! Each pair is checked before either store. The admitted row stays current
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
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, condcodes::IntCC, types};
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
        b.ins().jump(body, &[column.into(), first_moving.into()]);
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
        let future_last = b.ins().iadd_imm(current, 3);
        let fits_span = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, future, last_column);
        let off_diagonal = b.ins().icmp(IntCC::UnsignedLessThan, future_last, row);
        let more = b.ins().band(fits_span, off_diagonal);
        let next_moving = b.ins().iadd_imm(adjacent, pitch);
        let done = b.create_block();
        b.ins().brif(more, body, &[future.into(), next_moving.into()], done, &[]);

        b.switch_to_block(done);
        // Reenter the ordinary successor with the coordinate of its just
        // completed write. Its existing latch advances to the remaining cell.
        let last = b.ins().iadd_imm(current, 1);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), second);
        words.write(b, self.column as usize, last);
        words.write(b, self.incoming as usize, bits);
        b.ins().jump(after_write, &[]);
    }
}
