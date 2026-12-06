//! Share the already solved prefix across two consecutive triangular solves.
//! Carry an admitted run through the same stable matrix and RHS spans.
//! Each pair is checked before either private result cell is committed.
use super::super::super::{
    numeric_cell_prefix::row_runs::proved_solve_step, numeric_map::fixed_geometry,
};
use super::{Rows, Suffix, finite, paired_terms};
use crate::native_artifact::program::compact::PrivatePhase;
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    compiler::f64_arithmetic,
    program::prepare::readonly_numeric::{ArrayStorage, Operation, Proof},
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeIterationAction as Action, NativeMatchAction as Scalar,
    NativeProgramFacts as Facts,
    NativeScalarOp::{F64Add, F64Div, F64Mul, F64Sub},
    NativeTailLoop,
};

pub(in crate::native_artifact::program::codegen) struct Solve {
    pub site: usize,
    pub write: usize,
    pub after_write: u32,
    pub row: u32,
    pub incoming: u32,
    pub reads: [usize; 2],
    limit: u32,
    matrix: usize,
    solution: usize,
    rhs: usize,
    matrix_shape: [u64; 3],
    solution_cells: u64,
    rhs_shape: [u64; 3],
    maximum: u64,
    solution_is_left: bool,
}

pub(in crate::native_artifact::program::codegen) struct Views {
    matrix: Value,
    solution: Value,
    rhs: Value,
    validated: Value,
}

impl Solve {
    pub(in crate::native_artifact::program::codegen) fn derive(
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
            let ([(matrix, matrix_shape), (solution, solution_shape)], solution_is_left) =
                Rows::derive(plan, fold)?.solution_prefix(fold)?;
            if !private.admits_row_fold_span(proof, matrix, matrix_shape)
                || !private.admits_row_fold_span(proof, solution, solution_shape)
                || !proof.arrays[matrix].immutable_capture()
                || proof.arrays[solution].appends
                || !proof.arrays[solution].writable
            {
                return None;
            }
            let row = source.last;
            let result = source.region.reduction.as_ref()?.scalar;
            let mut suffix = Suffix {
                facts,
                proof,
                at: source.after,
                remaining: 24,
                definitions: Vec::new(),
            };
            let copy = suffix.advance()?;
            let Action::Scalar(Scalar::Copy {
                source: fold_scalar,
                output,
            }) = plan.blocks()[copy].action()
            else {
                return None;
            };
            if fold_scalar.get() != result {
                return None;
            }
            suffix.definitions.extend([*fold_scalar, *output]);
            let read_rhs = suffix.advance()?;
            let Operation::Read {
                array: rhs,
                index,
                output: rhs_word,
            } = proof.action(read_rhs)?
            else {
                return None;
            };
            let Action::LibraryCall {
                output: rhs_value, ..
            } = plan.blocks()[read_rhs].action()
            else {
                return None;
            };
            if *index != row
                || rhs_value.get() != *rhs_word
                || !proof.arrays[*rhs].immutable_capture()
                || proof.arrays[*rhs].width != 8
            {
                return None;
            }
            let ArrayStorage::Capture { value: rhs_source } = proof.arrays[*rhs].storage else {
                return None;
            };
            let rhs_shape =
                fixed_geometry(plan.values().get(rhs_source as usize)?.definition().body())?;
            let [rhs_cells, rhs_rows, rhs_columns] = rhs_shape;
            if (rhs_rows != 1 && rhs_columns != 1) || rhs_cells > isize::MAX as u64 / 8 {
                return None;
            }
            suffix.definitions.push(*rhs_value);
            let difference = suffix.binary(F64Sub, *rhs_value, *output)?;
            let diagonal = suffix.read(matrix, row, row)?;
            let diagonal_site = facts
                .definition_sites(diagonal.get())
                .ok()?
                .first()?
                .site()? as usize;
            let value = suffix.binary(F64Div, difference, diagonal)?;
            let write = suffix.advance()?;
            let Operation::Write {
                array,
                index,
                incoming,
            } = proof.action(write)?
            else {
                return None;
            };
            if (*array, *index, *incoming) != (solution, row, value.get())
                || suffix.definitions.iter().copied().any(|word| {
                    word != value
                        && facts
                            .old_value_has_future_reads(word, write as u32)
                            .unwrap_or(true)
                })
            {
                return None;
            }
            let limit = proved_solve_step(facts, frames, proof, tail, *site, write)?;
            // The second row adds the first new coefficient at the end of its
            // dot. Both row and diagonal coordinates must fit the matrix.
            let maximum = [
                matrix_shape[1],
                matrix_shape[2],
                solution_shape[0],
                rhs_cells,
                source.maximum.checked_add(1)?,
            ]
            .into_iter()
            .min()?;
            if maximum < 3 {
                return None;
            }
            Some(Self {
                site: *site,
                write,
                after_write: suffix.at,
                row,
                incoming: *incoming,
                reads: [read_rhs, diagonal_site],
                limit,
                matrix,
                solution,
                rhs: *rhs,
                matrix_shape,
                solution_cells: solution_shape[0],
                rhs_shape,
                maximum,
                solution_is_left,
            })
        })
    }

    pub(in crate::native_artifact::program::codegen) fn bind(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
    ) -> Views {
        let matrix = words.read(b, shadow + proof.view(self.matrix));
        let solution = words.read(b, shadow + proof.view(self.solution));
        let rhs_home = shadow + proof.view(self.rhs);
        let rhs = words.read(b, rhs_home);
        let mut validated = b.ins().icmp_imm(IntCC::NotEqual, rhs, 0);
        for (lane, expected) in self.rhs_shape.into_iter().enumerate() {
            let word = words.read(b, rhs_home + lane + 1);
            let exact = b.ins().icmp_imm(IntCC::Equal, word, expected as i64);
            validated = b.ins().band(validated, exact);
        }
        let bytes = b.ins().iconst(types::I64, (self.rhs_shape[0] * 8) as i64);
        let (rhs_end, overflow) = b.ins().uadd_overflow(rhs, bytes);
        let valid_span = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        validated = b.ins().band(validated, valid_span);
        // Current matrix and solution spans passed their caller's checks.
        // Preserve both immutable operands across all grouped writes.
        let matrix_end = b.ins().iadd_imm(matrix, (self.matrix_shape[0] * 8) as i64);
        let solution_end = b.ins().iadd_imm(solution, (self.solution_cells * 8) as i64);
        for (start, end) in [(matrix, matrix_end), (rhs, rhs_end)] {
            let before = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, solution_end, start);
            let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, solution);
            let disjoint = b.ins().bor(before, after);
            validated = b.ins().band(validated, disjoint);
        }
        Views {
            matrix,
            solution,
            rhs,
            validated,
        }
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        views: &Views,
        ordinary: Block,
        after_write: Block,
    ) {
        let row = words.read(b, self.row as usize);
        let limit = words.read(b, self.limit as usize);
        let maximum = b.ins().iconst(types::I64, self.maximum as i64);
        let within_shape = b.ins().icmp(IntCC::UnsignedLessThan, limit, maximum);
        let bound = b.ins().select(within_shape, limit, maximum);
        let nonempty = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, row, 1);
        let fits = b.ins().icmp(IntCC::UnsignedLessThan, row, bound);
        let fit = b.ins().band(nonempty, fits);
        let fit = b.ins().band(fit, views.validated);
        let admitted = b.create_block();
        b.ins().brif(fit, admitted, &[], ordinary, &[]);
        b.switch_to_block(admitted);

        // The source latch advances only the row and the private solution.
        // All pairs before this bound take the same proved prefix arm.
        let start = b.ins().iadd_imm(row, -1);
        let last_start = b.ins().iadd_imm(bound, -1);
        let pitch = (self.matrix_shape[2] * 8) as i64;
        let offset = b.ins().imul_imm(start, pitch);
        let matrix_row = b.ins().iadd(views.matrix, offset);
        let body = b.create_block();
        let row0 = b.append_block_param(body, types::I64);
        let first_row = b.append_block_param(body, types::I64);
        let finish = b.create_block();
        let last = b.append_block_param(finish, types::I64);
        let result = b.append_block_param(finish, types::F64);
        let miss = b.create_block();
        b.set_cold_block(miss);
        b.ins().jump(body, &[start.into(), matrix_row.into()]);
        b.switch_to_block(body);

        let second_row = b.ins().iadd_imm(first_row, pitch);
        let prefix = if self.maximum >= 16 && pitch % 16 == 0 {
            paired_terms::emit_blocked_contiguous_rows
        } else {
            paired_terms::emit_contiguous_rows
        };
        let [first_sum, second_prefix] = prefix(
            b,
            [first_row, second_row],
            views.solution,
            row0,
            self.solution_is_left,
        );
        finite(b, first_sum, false, miss);
        let bytes = b.ins().ishl_imm(row0, 3);
        let first_diagonal = b.ins().iadd(first_row, bytes);
        let second_coefficient = b.ins().iadd(second_row, bytes);
        let rhs = b.ins().iadd(views.rhs, bytes);
        let load = |b: &mut FunctionBuilder<'_>, address, offset| {
            b.ins().load(types::F64, MemFlags::new(), address, offset)
        };
        let first_rhs = load(b, rhs, 0);
        let first_diagonal = load(b, first_diagonal, 0);
        let difference = f64_arithmetic(b, F64Sub, first_rhs, first_sum);
        let first = f64_arithmetic(b, F64Div, difference, first_diagonal);
        finite(b, first, false, miss);
        let coefficient = load(b, second_coefficient, 0);
        let (left, right) = if self.solution_is_left {
            (first, coefficient)
        } else {
            (coefficient, first)
        };
        let term = f64_arithmetic(b, F64Mul, left, right);
        let second_sum = f64_arithmetic(b, F64Add, second_prefix, term);
        finite(b, second_sum, false, miss);
        let second_diagonal = load(b, second_coefficient, 8);
        let second_rhs = load(b, rhs, 8);
        let difference = f64_arithmetic(b, F64Sub, second_rhs, second_sum);
        let second = f64_arithmetic(b, F64Div, difference, second_diagonal);
        finite(b, second, false, miss);

        let destination = b.ins().iadd(views.solution, bytes);
        b.ins().store(MemFlags::new(), first, destination, 0);
        b.ins().store(MemFlags::new(), second, destination, 8);
        let future = b.ins().iadd_imm(row0, 2);
        let future_row = b.ins().iadd_imm(first_row, 2 * pitch);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, future, last_start);
        b.ins().brif(
            more,
            body,
            &[future.into(), future_row.into()],
            finish,
            &[future.into(), second.into()],
        );

        b.switch_to_block(miss);
        let first_pair = b.ins().icmp(IntCC::Equal, row0, start);
        let resume = b.create_block();
        b.set_cold_block(resume);
        b.ins().brif(first_pair, ordinary, &[], resume, &[]);
        b.switch_to_block(resume);
        // The missed pair has written nothing. Reconstruct the actual last
        // successful source state so the normal latch reaches the missed row.
        let bytes = b.ins().ishl_imm(row0, 3);
        let at = b.ins().iadd(views.solution, bytes);
        let previous = load(b, at, -8);
        b.ins().jump(finish, &[row0.into(), previous.into()]);

        b.switch_to_block(finish);
        words.write(b, self.row as usize, last);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), result);
        words.write(b, self.incoming as usize, bits);
        b.ins().jump(after_write, &[]);
    }
}
