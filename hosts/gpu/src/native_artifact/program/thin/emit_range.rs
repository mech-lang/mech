//! Emit the admitted collection body with direct scalar instructions and
//! bounds-checked loads from its captured immutable rows.
use super::{Body, Result};
use crate::native_artifact::compiler::primitive;
use crate::native_artifact::program::thin::{Arg, Helper, LoopArg, LoopStep, WordRange};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};

impl Body<'_, '_> {
    fn loop_arg(&mut self, arg: LoopArg, ordinal: Value, locals: &[Value]) -> Value {
        match arg {
            LoopArg::Ordinal => ordinal,
            LoopArg::Local(index) => locals[index],
            LoopArg::Capture(capture) => self.arg(capture),
        }
    }

    pub(super) fn word_range(&mut self, range: &WordRange) -> Result<Value> {
        let first = self.arg(range.first);
        let last = self.arg(range.last);
        let (distance, underflow) = self.b.ins().usub_overflow(last, first);
        self.reject(underflow, self.failure);
        // The canonical range admits a nonempty result whose full draft
        // buffer and endpoint storage fit, even when lowered as a cursor.
        const MAX_COUNT: usize =
            (isize::MAX as usize) / std::mem::size_of::<mech_core::snapshot::ValueDataDraft>() - 2;
        let bound = MAX_COUNT as i64 - i64::from(range.inclusive);
        let too_wide = self
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThan, distance, bound);
        self.reject(too_wide, self.failure);
        let count = if range.inclusive {
            self.b.ins().iadd_imm(distance, 1)
        } else {
            let empty = self.b.ins().icmp_imm(IntCC::Equal, distance, 0);
            self.reject(empty, self.failure);
            distance
        };

        let buffer = if range.count_only {
            None
        } else {
            let output = self.handle(Helper::Zeroed, &[count])?;
            Some((output, self.pointer(Helper::DataMut, output, count)?))
        };
        let mut rows = Vec::with_capacity(range.rows.len());
        for &row in &range.rows {
            let row = self.arg(row);
            let length = self.raw(Helper::Length, &[row])?;
            rows.push((self.pointer(Helper::Data, row, length)?, length));
        }

        let header = self.b.create_block();
        let body = self.b.create_block();
        let latch = self.b.create_block();
        let done = self.b.create_block();
        let arithmetic_error = self.b.create_block();
        self.b.append_block_param(arithmetic_error, types::I64);
        for block in [header, latch] {
            self.b.append_block_param(block, types::I64);
            self.b.append_block_param(block, types::I64);
        }
        let zero = self.arg(Arg::Literal(0));
        self.b.ins().jump(header, &[zero.into(), zero.into()]);

        self.b.switch_to_block(header);
        let index = self.b.block_params(header)[0];
        let written = self.b.block_params(header)[1];
        let more = self.b.ins().icmp(IntCC::UnsignedLessThan, index, count);
        self.b.ins().brif(more, body, &[], done, &[]);

        self.b.switch_to_block(body);
        let ordinal = self.b.ins().iadd(first, index);
        let mut locals = Vec::with_capacity(range.steps.len());
        for step in &range.steps {
            let result = match step {
                LoopStep::Scalar(op, operands) => {
                    let operands = operands
                        .iter()
                        .map(|&arg| self.loop_arg(arg, ordinal, &locals))
                        .collect::<Vec<_>>();
                    primitive(&mut self.b, *op, &operands, arithmetic_error)
                }
                LoopStep::Read { row, index } => {
                    let (data, length) = rows[*row];
                    let position = self.loop_arg(*index, ordinal, &locals);
                    let too_large = self.b.ins().icmp_imm(
                        IntCC::UnsignedGreaterThan,
                        position,
                        mech_core::PORTABLE_SELECTOR_INDEX_MAX as i64,
                    );
                    self.reject(too_large, self.failure);
                    let offset = self.b.ins().iadd_imm(position, -1);
                    let outside =
                        self.b
                            .ins()
                            .icmp(IntCC::UnsignedGreaterThanOrEqual, offset, length);
                    self.reject(outside, self.failure);
                    let bytes = self.b.ins().ishl_imm(offset, 3);
                    let pointer = self.b.ins().iadd(data, bytes);
                    self.b
                        .ins()
                        .load(types::I64, MemFlags::trusted(), pointer, 0)
                }
                LoopStep::Guard {
                    condition,
                    expected,
                } => {
                    let condition = self.loop_arg(*condition, ordinal, &locals);
                    let skip = self.b.ins().icmp_imm(
                        if *expected {
                            IntCC::Equal
                        } else {
                            IntCC::NotEqual
                        },
                        condition,
                        0,
                    );
                    let next = self.b.create_block();
                    self.b
                        .ins()
                        .brif(skip, latch, &[index.into(), written.into()], next, &[]);
                    self.b.switch_to_block(next);
                    condition
                }
            };
            locals.push(result);
        }
        // All body operations have run, including checked operations used by
        // the yield. Only storing selected values can be elided.
        if let Some((_, destination)) = buffer {
            let value = self.loop_arg(range.yielded, ordinal, &locals);
            let bytes = self.b.ins().ishl_imm(written, 3);
            let pointer = self.b.ins().iadd(destination, bytes);
            self.b.ins().store(MemFlags::trusted(), value, pointer, 0);
        }
        let next_written = self.b.ins().iadd_imm(written, 1);
        self.b
            .ins()
            .jump(latch, &[index.into(), next_written.into()]);

        self.b.switch_to_block(latch);
        let index = self.b.block_params(latch)[0];
        let written_next = self.b.block_params(latch)[1];
        let next = self.b.ins().iadd_imm(index, 1);
        self.b
            .ins()
            .jump(header, &[next.into(), written_next.into()]);

        self.b.switch_to_block(arithmetic_error);
        self.b.ins().jump(self.overflow, &[]);

        self.b.switch_to_block(done);
        if let Some((output, _)) = buffer {
            let status = self.raw(Helper::Truncate, &[output, written])?;
            self.reject(status, self.failure);
            Ok(output)
        } else {
            Ok(written)
        }
    }
}
