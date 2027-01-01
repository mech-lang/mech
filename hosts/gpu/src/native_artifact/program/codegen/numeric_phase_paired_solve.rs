//! Share the already solved prefix across two consecutive triangular solves.
//! Carry an admitted run through the same stable matrix and RHS spans.
//! Each pair is checked before either private result cell is committed.
use super::super::super::{
    numeric_cell_prefix::row_runs::proved_solve_step, numeric_map::fixed_geometry,
};
use super::{Rows, Suffix, finite, paired_terms};
use crate::native_artifact::program::compact::PrivatePhase;
use crate::native_artifact::program::prepare::numeric_phase::pointwise::Pointwise;
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    compiler::f64_arithmetic,
    program::prepare::readonly_numeric::{ArrayStorage, Operation, Proof},
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeProgramFacts as Facts,
    NativeScalarOp::{F64Add, F64Mul},
    NativeTailLoop,
};

pub(in crate::native_artifact::program::codegen) struct Solve {
    pub site: usize,
    pub write: usize,
    pub after_write: u32,
    pub row: u32,
    pub incoming: u32,
    sum: u32,
    epilogue: Pointwise<3>,
    scalar_sites: Vec<usize>,
    pub reads: [usize; 2],
    limit: u32,
    matrix: usize,
    solution: usize,
    rhs: usize,
    matrix_shape: [u64; 3],
    solution_shape: [u64; 3],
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
            let unique = |word, at: usize| {
                matches!(facts.definition_sites(word), Ok([d]) if d.site() == Some(at as u32))
            };
            if *index != row
                || rhs_value.get() != *rhs_word
                || !unique(*rhs_word, read_rhs)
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
            // Bind the ordered reduction, independent row input and diagonal
            // by their definitions. Consume the pure slice through its sole
            // write. The diagonal may be read before or after other arithmetic.
            let mut slots = std::collections::BTreeMap::from([
                (rhs_value.get(), 0usize), (output.get(), 1),
            ]);
            let mut steps = Vec::new();
            let mut scalar_sites = Vec::new();
            let mut diagonal = None;
            let write = loop {
                let at = suffix.advance()?;
                if matches!(proof.action(at), Some(Operation::Write { .. })) {
                    break at;
                }
                let (word, slot) = match plan.blocks()[at].action() {
                    Action::LibraryCall { output, .. } => {
                        let Operation::CellRead { array, row: y, column: x, output: read } =
                            proof.action(at)? else { return None };
                        if (*array, *y, *x, *read) != (matrix, row, row, output.get())
                            || diagonal.replace(at).is_some()
                        {
                            return None;
                        }
                        (*output, 2)
                    }
                    Action::Scalar(Scalar::Primitive { op, operands, output }) => {
                        let [left, right] = operands.as_ref() else { return None };
                        steps.push((*op, [*slots.get(&left.get())?, *slots.get(&right.get())?]));
                        scalar_sites.push(at);
                        (*output, 2 + steps.len())
                    }
                    _ => return None,
                };
                // The empty-prefix path must consume these same definitions.
                // Only the fold itself may have a distinct seed definition.
                if !unique(word.get(), at) || slots.insert(word.get(), slot).is_some() {
                    return None;
                }
                suffix.definitions.push(word);
            };
            let diagonal_site = diagonal?;
            let Operation::Write {
                array,
                index,
                incoming,
            } = proof.action(write)?
            else {
                return None;
            };
            let epilogue = Pointwise::prove(steps, *slots.get(incoming)?, Some(2))?;
            if (*array, *index) != (solution, row)
                || suffix.definitions.iter().copied().any(|word| {
                    word.get() != *incoming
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
                sum: output.get(),
                epilogue,
                scalar_sites,
                reads: [read_rhs, diagonal_site],
                limit,
                matrix,
                solution,
                rhs: *rhs,
                matrix_shape,
                solution_shape,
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
        let solution_end = b
            .ins()
            .iadd_imm(solution, (self.solution_shape[0] * 8) as i64);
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
        let pitch = self.pitch();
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

        let [first, second] = self.pair(b, first_row, views.rhs, views.solution, row0, miss);
        let bytes = b.ins().ishl_imm(row0, 3);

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
        let previous = b.ins().load(types::F64, MemFlags::new(), at, -8);
        b.ins().jump(finish, &[row0.into(), previous.into()]);

        b.switch_to_block(finish);
        words.write(b, self.row as usize, last);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), result);
        words.write(b, self.incoming as usize, bits);
        b.ins().jump(after_write, &[]);
    }

    fn finish(
        &self,
        b: &mut FunctionBuilder<'_>,
        rhs: Value,
        sum: Value,
        diagonal: Value,
    ) -> Value {
        self.epilogue
            .lower([rhs, sum, diagonal], |op, a, c| f64_arithmetic(b, op, a, c))
    }

    fn pitch(&self) -> i64 {
        (self.matrix_shape[2] * 8) as i64
    }

    fn pair(
        &self,
        b: &mut FunctionBuilder<'_>,
        first_row: Value,
        rhs: Value,
        solution: Value,
        row0: Value,
        miss: Block,
    ) -> [Value; 2] {
        let pitch = self.pitch();
        let second_row = b.ins().iadd_imm(first_row, pitch);
        let prefix = if self.maximum >= 16 && pitch % 16 == 0 {
            paired_terms::emit_blocked_contiguous_rows
        } else {
            paired_terms::emit_contiguous_rows
        };
        let [first_sum, second_prefix] = prefix(
            b,
            [first_row, second_row],
            solution,
            row0,
            self.solution_is_left,
        );
        finite(b, first_sum, false, miss);
        let bytes = b.ins().ishl_imm(row0, 3);
        let first_diagonal = b.ins().iadd(first_row, bytes);
        let second_coefficient = b.ins().iadd(second_row, bytes);
        let rhs = b.ins().iadd(rhs, bytes);
        let load = |b: &mut FunctionBuilder<'_>, address, offset| {
            b.ins().load(types::F64, MemFlags::new(), address, offset)
        };
        let first_rhs = load(b, rhs, 0);
        let first_diagonal = load(b, first_diagonal, 0);
        let first = self.finish(b, first_rhs, first_sum, first_diagonal);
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
        let second = self.finish(b, second_rhs, second_sum, second_diagonal);
        finite(b, second, false, miss);
        [first, second]
    }
}

// A complete fixed traversal owns a fresh uninitialized destination. The
// ordinary paired phase remains available for shorter shapes and cold replay.
pub(in crate::native_artifact) struct CompleteSolve {
    solve: Solve,
    pub row_field: usize,
    pub limit: u32,
}

impl CompleteSolve {
    pub fn derive(
        facts: &Facts<'_>,
        frames: &NativeBufferFrames,
        proof: &Proof,
        tail: &NativeTailLoop,
        private: &PrivatePhase,
    ) -> Option<Self> {
        use crate::native_artifact::program::prepare::numeric_phase::fixed_state::Source;
        use mech_engine::native_artifact::NativeProgramProducerRole as Role;

        let solve = Solve::derive(facts, frames, proof, tail, private)?;
        let plan = facts.plan();
        let cells = solve.solution_shape[0];
        // The even tail uses signed native load/store displacements. No
        // traversal or unrolling proportional to the extent is needed.
        if cells < 3
            || solve.maximum < cells
            || i32::try_from((cells - 1).checked_mul(8)?).is_err()
            || proof.result.direct_array() != Some(solve.solution)
            || !matches!(facts.definition_sites(solve.limit).ok()?, [d]
                if matches!(d.role(), Role::Input | Role::Constant))
            || proof.actions.iter().any(|(site, action)| match action {
                Operation::Frame | Operation::Aggregate | Operation::ArrayCopy => false,
                Operation::Read { .. } | Operation::CellRead { .. } => !solve.reads.contains(site),
                Operation::Reduce { .. } => *site != solve.site,
                Operation::Write { .. } => *site != solve.write,
                _ => true,
            })
        {
            return None;
        }
        let iteration = plan.blocks().get(tail.header() as usize)?.iteration()?;
        let source = Source {
            facts,
            frames,
            tail,
            iteration,
        };
        let active = proof.tagged.as_ref()?.prefix.as_ref()?.longest;
        let row_field = carrier_field(facts, tail, solve.row, active)?;
        let ArrayStorage::TaggedCarrier { value, field } = proof.arrays[solve.solution].storage
        else {
            return None;
        };
        if value != tail.carrier().get() {
            return None;
        }
        let constructors = source.constructors(tail.next())?;
        let mut terminal = constructors
            .iter()
            .filter(|state| state.tag != Some(active));
        let ended = terminal.next()?;
        let ended_tag = ended.tag?;
        if terminal.next().is_some()
            || carrier_field(facts, tail, ended.payload.get(), active) != Some(field)
        {
            return None;
        }

        let route = |rows, tag| {
            Trace {
                facts,
                tail,
                proof,
                solve: &solve,
                rows,
                tag,
            }
            .walk()
        };
        let first = route([1, 1], active)?;
        let definitions = facts.definition_sites(solve.sum).ok()?;
        let mut sum_definitions = definitions
            .iter()
            .filter_map(|definition| definition.site().map(|site| site as usize))
            .filter(|site| first.contains(site));
        let sum = sum_definitions.next()?;
        let Action::Scalar(Scalar::Copy { source, .. }) = plan.blocks()[sum].action() else {
            return None;
        };
        if first.last() != Some(&solve.write)
            || !solve.reads.iter().all(|site| first.contains(site))
            || !first
                .iter()
                .filter(|site| solve.scalar_sites.contains(site))
                .copied()
                .eq(solve.scalar_sites.iter().copied())
            || sum_definitions.next().is_some()
            || !plan.constants().iter().any(|constant| {
                constant.value() == *source
                    && matches!(constant.constant().data(),
                        mech_core::ValueData::F64(bits) if bits.bits() == 0)
            })
        {
            return None;
        }
        // A single path proves the entire closed interior. Ambiguous tests
        // (including equality with a constant inside the interval) decline.
        if route([2, cells], active)?.last() != Some(&solve.site) {
            return None;
        }
        let past = route([cells + 1; 2], active)?;
        let end = route([cells + 1; 2], ended_tag)?;
        if past.last() != Some(&(tail.latch() as usize))
            || !past.contains(&ended.site)
            || constructors
                .iter()
                .any(|state| state.site != ended.site && past.contains(&state.site))
            || end.last() != Some(&(tail.exit() as usize))
            || past
                .iter()
                .chain(&end)
                .any(|site| solve.reads.contains(site))
        {
            return None;
        }
        Some(Self {
            row_field,
            limit: solve.limit,
            solve,
        })
    }

    pub fn input_shapes(&self) -> [(usize, [u64; 3]); 3] {
        [
            (self.solve.matrix, self.solve.matrix_shape),
            (self.solve.rhs, self.solve.rhs_shape),
            (self.solve.solution, self.solve.solution_shape),
        ]
    }

    pub fn first(
        &self,
        b: &mut FunctionBuilder<'_>,
        matrix: Value,
        rhs: Value,
        miss: Block,
    ) -> Value {
        let flags = MemFlags::new();
        let rhs = b.ins().load(types::F64, flags, rhs, 0);
        let zero = b.ins().f64const(0.0);
        let diagonal = b.ins().load(types::F64, flags, matrix, 0);
        let result = self.solve.finish(b, rhs, zero, diagonal);
        finite(b, result, false, miss);
        result
    }

    pub fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        [matrix, rhs, output]: [Value; 3],
        first: Value,
        miss: Block,
    ) {
        let flags = MemFlags::new();
        let cells = self.solve.solution_shape[0] as i64;
        let pitch = self.solve.pitch();
        b.ins().store(flags, first, output, 0);
        let body = b.create_block();
        let row = b.append_block_param(body, types::I64);
        let coefficients = b.append_block_param(body, types::I64);
        let finish = b.create_block();
        let row_one = b.ins().iconst(types::I64, 1);
        let second = b.ins().iadd_imm(matrix, pitch);
        b.ins().jump(body, &[row_one.into(), second.into()]);
        b.switch_to_block(body);
        let [a, c] = self.solve.pair(b, coefficients, rhs, output, row, miss);
        let bytes = b.ins().ishl_imm(row, 3);
        let dest = b.ins().iadd(output, bytes);
        b.ins().store(flags, a, dest, 0);
        b.ins().store(flags, c, dest, 8);
        let next = b.ins().iadd_imm(row, 2);
        let coefficients = b.ins().iadd_imm(coefficients, 2 * pitch);
        let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, cells - 1);
        b.ins()
            .brif(more, body, &[next.into(), coefficients.into()], finish, &[]);
        b.switch_to_block(finish);
        if cells % 2 == 0 {
            // The even extent leaves one final row after row one and all
            // complete pairs. Its exclusive dot reads only published prefix cells.
            let row = cells - 1;
            let count = b.ins().iconst(types::I64, row);
            let coefficients = b.ins().iadd_imm(matrix, row * pitch);
            let (l, r) = if self.solve.solution_is_left {
                (output, coefficients)
            } else {
                (coefficients, output)
            };
            let sum = paired_terms::emit_contiguous(b, l, r, count, false);
            finite(b, sum, false, miss);
            let rhs = b.ins().load(types::F64, flags, rhs, (row * 8) as i32);
            let diagonal = b
                .ins()
                .load(types::F64, flags, coefficients, (row * 8) as i32);
            let result = self.solve.finish(b, rhs, sum, diagonal);
            finite(b, result, false, miss);
            b.ins().store(flags, result, output, (row * 8) as i32);
        }
    }
}

fn carrier_field(facts: &Facts<'_>, tail: &NativeTailLoop, value: u32, tag: u32) -> Option<usize> {
    use mech_engine::native_artifact::NativeStructuralStep as Step;
    let [definition] = facts.definition_sites(value).ok()? else {
        return None;
    };
    let Action::Structural { source, path, .. } = facts
        .plan()
        .blocks()
        .get(definition.site()? as usize)?
        .action()
    else {
        return None;
    };
    let [
        Step::EnumPayload { ordinal },
        Step::TupleItem { ordinal: field },
    ] = path.as_ref()
    else {
        return None;
    };
    (*source == tail.carrier() && *ordinal == tag).then_some(*field as usize)
}

use crate::native_artifact::program::prepare::numeric_maps::dots::uniform_comparison;

/// Inspect only the finite region's scalar selectors. Its proved fold
/// supplies the exact prefix, and its ordinary write proof supplies the
/// successor row, so neither the map body nor the write suffix is replayed.
struct Trace<'a, 'p> {
    facts: &'a Facts<'p>,
    tail: &'a NativeTailLoop,
    proof: &'a Proof,
    solve: &'a Solve,
    rows: [u64; 2],
    tag: u32,
}

impl Trace<'_, '_> {
    fn walk(&self) -> Option<Vec<usize>> {
        use mech_engine::native_artifact::NativeScalarOp as Op;
        use mech_engine::native_artifact::NativeStructuralObservation as Observation;
        use std::collections::BTreeMap;

        let plan = self.facts.plan();
        let number = |word| {
            if word == self.solve.row {
                Some(self.rows)
            } else if word == self.solve.limit {
                Some([self.solve.solution_shape[0]; 2])
            } else {
                plan.constants()
                    .iter()
                    .find_map(|constant| match constant.constant().data() {
                        mech_core::ValueData::U64(value) if constant.value().get() == word => {
                            Some([*value; 2])
                        }
                        _ => None,
                    })
            }
        };
        let mut selectors = BTreeMap::new();
        let mut sites = Vec::new();
        let mut at = self.tail.header() as usize;
        let boolean = |selectors: &BTreeMap<_, _>, word| {
            selectors.get(&word).copied().or_else(|| {
                plan.constants()
                    .iter()
                    .find_map(|constant| match constant.constant().data() {
                        mech_core::ValueData::Bool(value) if constant.value().get() == word => {
                            Some(*value)
                        }
                        _ => None,
                    })
            })
        };
        for _ in 0..self.proof.sites.len() + 1 {
            sites.push(at);
            if [
                self.solve.site,
                self.solve.write,
                self.tail.latch() as usize,
                self.tail.exit() as usize,
            ]
            .contains(&at)
            {
                return Some(sites);
            }
            if !self.proof.sites.contains(&at) {
                return None;
            }
            let block = plan.blocks().get(at)?;
            match block.action() {
                Action::Structural {
                    source,
                    path,
                    observation: Observation::EnumOrdinal { ordinal },
                    output,
                } if *source == self.tail.carrier() && path.is_empty() => {
                    selectors.insert(output.get(), *ordinal == self.tag);
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) if matches!(
                    op,
                    Op::U64Eq | Op::U64Ne | Op::U64Le | Op::U64Lt | Op::U64Ge | Op::U64Gt
                ) =>
                {
                    let [left, right] = operands.as_ref() else {
                        return None;
                    };
                    let (left, right) = (number(left.get())?, number(right.get())?);
                    let test = uniform_comparison(*op, left, right)?;
                    selectors.insert(output.get(), test);
                }
                Action::Scalar(Scalar::None | Scalar::Copy { .. }) => {}
                Action::Scalar(Scalar::Primitive { .. })
                    if self.solve.scalar_sites.contains(&at) => {}
                _ if self.proof.action(at).is_some_and(|op| {
                    matches!(
                        op,
                        Operation::Frame
                            | Operation::Aggregate
                            | Operation::ArrayCopy
                            | Operation::Read { .. }
                            | Operation::CellRead { .. }
                    )
                }) => {}
                _ => return None,
            }
            at = match block.terminator() {
                Term::TailHeader { body, .. } if at == self.tail.header() as usize => body,
                Term::Scalar(Branch::Jump(next)) => next,
                Term::Scalar(Branch::Branch { condition, yes, no }) => {
                    if boolean(&selectors, condition.get())? {
                        yes
                    } else {
                        no
                    }
                }
                Term::Scalar(Branch::LiteralBranch {
                    left,
                    right,
                    yes,
                    no,
                }) => {
                    if boolean(&selectors, left.get())? == boolean(&selectors, right.get())? {
                        yes
                    } else {
                        no
                    }
                }
                _ => return None,
            } as usize;
        }
        None
    }
}

#[cfg(test)]
mod interval_tests {
    use super::*;

    #[test]
    fn every_proved_comparison_holds_at_every_interior_point() {
        use mech_engine::native_artifact::NativeScalarOp::*;
        for op in [U64Eq, U64Ne, U64Lt, U64Le, U64Gt, U64Ge] {
            for a in 0..=6 {
                for b in a..=6 {
                    for c in 0..=6 {
                        for d in c..=6 {
                            let compare = |x, y| match op {
                                U64Eq => x == y,
                                U64Ne => x != y,
                                U64Lt => x < y,
                                U64Le => x <= y,
                                U64Gt => x > y,
                                U64Ge => x >= y,
                                _ => unreachable!(),
                            };
                            let first = compare(a, c);
                            let uniform = (a..=b).all(|x| (c..=d).all(|y| compare(x, y) == first));
                            assert_eq!(
                                uniform_comparison(op, [a, b], [c, d]),
                                uniform.then_some(first)
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(uniform_comparison(U64Eq, [2, 4096], [129, 129]), None);
        assert_eq!(
            uniform_comparison(U64Le, [2, 4096], [4096, 4096]),
            Some(true)
        );
    }
}
