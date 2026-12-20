//! Emit the admitted collection body with direct scalar instructions and
//! bounds-checked loads from its captured immutable rows.
use super::{Body, Result, bounds::Bounds};
use crate::native_artifact::compiler::primitive;
use crate::native_artifact::program::thin::{
    Arg, Helper, LoopArg, LoopStep, RangeResult, RangeRow, TextSource, WordRange,
};
use cranelift_codegen::ir::{
    InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,
};
use mech_engine::resident::collection_reductions::WordComparison;

#[derive(Clone, Copy)]
enum CapturedRow {
    Words { data: Value, length: Value },
    Bits { mask: Value, length: Value },
    Probes { source: Value, base: Value, length: Value },
}

impl CapturedRow {
    fn length(self) -> Value {
        match self {
            Self::Words { length, .. }
            | Self::Bits { length, .. }
            | Self::Probes { length, .. } => length,
        }
    }
}

const MAX_COUNT: usize =
    (isize::MAX as usize) / std::mem::size_of::<mech_core::snapshot::ValueDataDraft>() - 2;

pub(super) const ADJACENT_POSITION_LIMIT: u64 =
    if MAX_COUNT as u64 <= mech_core::PORTABLE_SELECTOR_INDEX_MAX {
        MAX_COUNT as u64
    } else {
        mech_core::PORTABLE_SELECTOR_INDEX_MAX
    };

// Fold the count only when all canonical range checks succeed. In
// particular, the inclusive case must also admit the final position.
fn static_count(range: &WordRange) -> Option<u64> {
    let (Arg::Literal(first), Arg::Literal(last)) = (range.first, range.last) else {
        return None;
    };
    let count = last.checked_sub(first)?.checked_add(u64::from(range.inclusive))?;
    (1..=MAX_COUNT as u64).contains(&count).then_some(count)
}

pub(super) fn adjacent_condition(comparison: WordComparison) -> IntCC {
    match comparison {
        WordComparison::Eq => IntCC::Equal,
        WordComparison::Ne => IntCC::NotEqual,
        WordComparison::Lt => IntCC::UnsignedLessThan,
        WordComparison::Le => IntCC::UnsignedLessThanOrEqual,
        WordComparison::Gt => IntCC::UnsignedGreaterThan,
        WordComparison::Ge => IntCC::UnsignedGreaterThanOrEqual,
    }
}

impl Body<'_, '_> {
    fn loop_arg(&mut self, arg: LoopArg, ordinal: Value, locals: &[Value]) -> Value {
        match arg {
            LoopArg::Ordinal => ordinal,
            LoopArg::Local(index) => locals[index],
            LoopArg::Capture(capture) => self.arg(capture),
        }
    }

    // The captured U64 set stores distinct keys in unsigned ascending order.
    pub(super) fn set_contains(&mut self, data: Value, length: Value, member: Value) -> Value {
        let search = self.b.create_block();
        self.b.append_block_param(search, types::I64);
        self.b.append_block_param(search, types::I64);
        let inspect = self.b.create_block();
        let narrow = self.b.create_block();
        let done = self.b.create_block();
        self.b.append_block_param(done, types::I64);
        let zero = self.arg(Arg::Literal(0));
        let one = self.arg(Arg::Literal(1));
        self.b.ins().jump(search, &[zero.into(), length.into()]);

        self.b.switch_to_block(search);
        let first = self.b.block_params(search)[0];
        let end = self.b.block_params(search)[1];
        let has_keys = self.b.ins().icmp(IntCC::UnsignedLessThan, first, end);
        self.b
            .ins()
            .brif(has_keys, inspect, &[], done, &[zero.into()]);

        self.b.switch_to_block(inspect);
        let width = self.b.ins().isub(end, first);
        let half = self.b.ins().ushr_imm(width, 1);
        let middle = self.b.ins().iadd(first, half);
        let offset = self.b.ins().ishl_imm(middle, 3);
        let pointer = self.b.ins().iadd(data, offset);
        let key = self
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), pointer, 0);
        let found = self.b.ins().icmp(IntCC::Equal, key, member);
        self.b.ins().brif(found, done, &[one.into()], narrow, &[]);

        self.b.switch_to_block(narrow);
        let after_middle = self.b.ins().icmp(IntCC::UnsignedLessThan, key, member);
        let middle_next = self.b.ins().iadd_imm(middle, 1);
        let next_first = self.b.ins().select(after_middle, middle_next, first);
        let next_end = self.b.ins().select(after_middle, end, middle);
        self.b
            .ins()
            .jump(search, &[next_first.into(), next_end.into()]);

        self.b.switch_to_block(done);
        self.b.block_params(done)[0]
    }

    pub(super) fn adjacent_words(
        &mut self,
        words: Value,
        length: Value,
        comparison: WordComparison,
    ) -> Result<(Value, Value)> {
        let empty = self.b.ins().icmp_imm(IntCC::Equal, length, 0);
        self.reject(empty, self.failure);
        let position_outside = self.b.ins().icmp_imm(
            IntCC::UnsignedGreaterThan,
            length,
            ADJACENT_POSITION_LIMIT as i64,
        );
        self.reject(position_outside, self.failure);
        let data = self.pointer(Helper::Data, words, length)?;
        let previous = self.b.ins().load(types::I64, MemFlags::trusted(), data, 0);
        let first = self.arg(Arg::Literal(1));
        let zero = self.arg(Arg::Literal(0));

        let header = self.b.create_block();
        let body = self.b.create_block();
        let done = self.b.create_block();
        for _ in 0..3 {
            self.b.append_block_param(header, types::I64);
        }
        self.b
            .ins()
            .jump(header, &[first.into(), previous.into(), zero.into()]);
        self.b.switch_to_block(header);
        let index = self.b.block_params(header)[0];
        let previous = self.b.block_params(header)[1];
        let count = self.b.block_params(header)[2];
        let more = self.b.ins().icmp(IntCC::UnsignedLessThan, index, length);
        self.b.ins().brif(more, body, &[], done, &[]);

        self.b.switch_to_block(body);
        let offset = self.b.ins().ishl_imm(index, 3);
        let pointer = self.b.ins().iadd(data, offset);
        let current = self
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), pointer, 0);
        let condition = adjacent_condition(comparison);
        let matched = self.b.ins().icmp(condition, current, previous);
        let matched = self.b.ins().uextend(types::I64, matched);
        let next_count = self.b.ins().iadd(count, matched);
        let next = self.b.ins().iadd_imm(index, 1);
        self.b
            .ins()
            .jump(header, &[next.into(), current.into(), next_count.into()]);

        self.b.switch_to_block(done);
        Ok((count, previous))
    }

    pub(super) fn word_range(
        &mut self, range: &WordRange, bounds: &[Bounds],
    ) -> Result<Value> {
        let first = self.arg(range.first);
        let last = self.arg(range.last);
        let count = if let Some(count) = static_count(range) {
            self.arg(Arg::Literal(count))
        } else {
            let (distance, underflow) = self.b.ins().usub_overflow(last, first);
            self.reject(underflow, self.failure);
            // The canonical range admits a nonempty result whose full draft
            // buffer and endpoint storage fit, even when lowered as a cursor.
            let bound = MAX_COUNT as i64 - i64::from(range.inclusive);
            let too_wide = self
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThan, distance, bound);
            self.reject(too_wide, self.failure);
            if range.inclusive {
                self.b.ins().iadd_imm(distance, 1)
            } else {
                let empty = self.b.ins().icmp_imm(IntCC::Equal, distance, 0);
                self.reject(empty, self.failure);
                distance
            }
        };

        let buffer = if range.result == RangeResult::All {
            let output = self.handle(Helper::Zeroed, &[count])?;
            Some((output, self.pointer(Helper::DataMut, output, count)?))
        } else {
            None
        };
        let first_slot = (range.result == RangeResult::First).then(|| {
            self.b
                .create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 16, 3))
        });
        const _: () = assert!(u64::BITS as u64 <= mech_core::PORTABLE_SELECTOR_INDEX_MAX);
        let stop = range.can_stop_at_first();
        let mut rows = Vec::with_capacity(range.rows.len());
        for row in &range.rows {
            let words = match *row {
                RangeRow::Words(words) => self.arg(words),
                RangeRow::GraphemeMembership { text, probes } => {
                    let (helper, text) = match text {
                        TextSource::Text(text) => (Helper::GraphemeMembership, text),
                        TextSource::JoinedLines(lines) => (Helper::JoinedGraphemeMembership, lines),
                    };
                    let text = self.arg(text);
                    let probes = self.arg(probes);
                    self.handle(helper, &[text, probes])?
                }
                RangeRow::JoinedAsciiBits { source, ref probes, ascii_source } => {
                    let source = self.arg(source);
                    let length = self.arg(Arg::Literal(probes.len() as u64));
                    let address = self.static_data(probes.to_vec(), 1)?;
                    // An earlier checked projection has already validated the entire
                    // input. A single-byte probe allocates nothing and creates no handle.
                    // Unicode captures still perform their full fallible setup here.
                    if stop && ascii_source {
                        rows.push(CapturedRow::Probes { source, base: address, length });
                        continue;
                    }
                    let helper = if ascii_source { Helper::JoinedByteBits } else { Helper::JoinedAsciiBits };
                    let mask = self.raw(helper, &[source, address, length])?;
                    let failed = self.b.ins().icmp_imm(IntCC::Equal, mask, -1);
                    self.reject(failed, self.failure);
                    rows.push(CapturedRow::Bits { mask, length });
                    continue;
                }
            };
            let length = self.raw(Helper::Length, &[words])?;
            let data = self.pointer(Helper::Data, words, length)?;
            rows.push(CapturedRow::Words { data, length });
        }

        let header = self.b.create_block();
        let body = self.b.create_block();
        let latch = self.b.create_block();
        let done = self.b.create_block();
        let arithmetic_error = self.b.create_block();
        self.b.append_block_param(arithmetic_error, types::I64);
        self.b.append_block_param(done, types::I64);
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
        self.b.ins().brif(more, body, &[], done, &[written.into()]);

        self.b.switch_to_block(body);
        let ordinal = self.b.ins().iadd(first, index);
        let mut locals = Vec::with_capacity(range.steps.len());
        let position_bounds = Bounds::ordinal(range, bounds);
        let mut local_bounds = Vec::with_capacity(range.steps.len());
        for step in &range.steps {
            let mut bound = Bounds::FULL;
            let result = match step {
                LoopStep::Scalar(op, args) => {
                    let operands = args
                        .iter()
                        .map(|&arg| self.loop_arg(arg, ordinal, &locals))
                        .collect::<Vec<_>>();
                    let fact = |arg: LoopArg| match arg {
                        LoopArg::Ordinal => position_bounds,
                        LoopArg::Capture(arg) => Bounds::of(arg, bounds),
                        LoopArg::Local(i) => local_bounds[i],
                    };
                    if let [a, c] = args.as_slice()
                        && let Some((word, proven)) = Bounds::proven(
                            &mut self.b,
                            *op,
                            (operands[0], fact(*a)),
                            (operands[1], fact(*c)),
                        )
                    {
                        bound = proven;
                        word
                    } else {
                        primitive(&mut self.b, *op, &operands, arithmetic_error)
                    }
                }
                LoopStep::Read { row, index } => {
                    let in_bounds = range.proves_read(*row, *index);
                    let row = rows[*row];
                    let length = row.length();
                    let position = self.loop_arg(*index, ordinal, &locals);
                    let offset = self.b.ins().iadd_imm(position, -1);
                    if !in_bounds {
                        let too_large = self.b.ins().icmp_imm(
                            IntCC::UnsignedGreaterThan, position,
                            mech_core::PORTABLE_SELECTOR_INDEX_MAX as i64,
                        );
                        self.reject(too_large, self.failure);
                        let outside = self.b.ins().icmp(
                            IntCC::UnsignedGreaterThanOrEqual, offset, length,
                        );
                        self.reject(outside, self.failure);
                    }
                    match row {
                        CapturedRow::Words { data, .. } => {
                            let bytes = self.b.ins().ishl_imm(offset, 3);
                            let pointer = self.b.ins().iadd(data, bytes);
                            self.b
                                .ins()
                                .load(types::I64, MemFlags::trusted(), pointer, 0)
                        }
                        CapturedRow::Probes { source, base, .. } => {
                            let probe = self.b.ins().iadd(base, offset);
                            let one = self.arg(Arg::Literal(1));
                            let bit = self.raw(Helper::JoinedByteBits, &[source, probe, one])?;
                            let failed = self.b.ins().icmp_imm(IntCC::Equal, bit, -1);
                            self.reject(failed, self.failure);
                            bit
                        }
                        CapturedRow::Bits { mask, .. } => {
                            let shifted = self.b.ins().ushr(mask, offset);
                            self.b.ins().band_imm(shifted, 1)
                        }
                    }
                }
                LoopStep::SetContains {
                    row,
                    member,
                    negated,
                } => {
                    let CapturedRow::Words { data, length } = rows[*row] else {
                        return Err(crate::native_artifact::compiler::backend(
                            "set membership requires a word row",
                        ));
                    };
                    let member = self.loop_arg(*member, ordinal, &locals);
                    let found = self.set_contains(data, length, member);
                    self.b.ins().bxor_imm(found, i64::from(*negated))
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
            local_bounds.push(bound);
            locals.push(result);
        }
        // All body operations have run, including checked operations used by
        // the yield. Only storing selected values can be elided.
        if let Some((_, destination)) = buffer {
            let value = self.loop_arg(range.yielded, ordinal, &locals);
            let bytes = self.b.ins().ishl_imm(written, 3);
            let pointer = self.b.ins().iadd(destination, bytes);
            self.b.ins().store(MemFlags::trusted(), value, pointer, 0);
        } else if let Some(slot) = first_slot {
            let value = self.loop_arg(range.yielded, ordinal, &locals);
            if stop {
                self.b.ins().stack_store(value, slot, 8);
            } else {
                // A later visit can still fail. Keep the first value, then
                // continue checking every remaining visit.
                let save_first = self.b.create_block();
                let next = self.b.create_block();
                let first = self.b.ins().icmp_imm(IntCC::Equal, written, 0);
                self.b.ins().brif(first, save_first, &[], next, &[]);
                self.b.switch_to_block(save_first);
                self.b.ins().stack_store(value, slot, 8);
                self.b.ins().jump(next, &[]);
                self.b.switch_to_block(next);
            }
        }
        let next_written = self.b.ins().iadd_imm(written, 1);
        if stop {
            self.b.ins().jump(done, &[next_written.into()]);
        } else {
            self.b.ins().jump(latch, &[index.into(), next_written.into()]);
        }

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
        let written = self.b.block_params(done)[0];
        if let Some((output, _)) = buffer {
            let status = self.raw(Helper::Truncate, &[output, written])?;
            self.reject(status, self.failure);
            Ok(output)
        } else if let Some(slot) = first_slot {
            self.b.ins().stack_store(written, slot, 0);
            Ok(self.b.ins().stack_addr(types::I64, slot, 0))
        } else {
            Ok(written)
        }
    }
}
