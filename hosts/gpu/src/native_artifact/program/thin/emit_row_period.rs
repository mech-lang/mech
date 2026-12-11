//! Run the proved line reduction directly on its borrowed byte span.
use super::JoinedPrefix;
use super::row_period::Query;
use super::{Flow, IntCC, Result, types};
use crate::native_artifact::compiler::backend;
use crate::native_artifact::program::thin::Helper;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value};

const STACK_ROW_WIDTH: u32 = 64;

impl Flow<'_, '_, '_> {
    pub(super) fn packed_text_period(
        &mut self,
        query: Query,
        prefix: Option<JoinedPrefix>,
    ) -> Result<()> {
        let [owner, first, length] = self
            .get(query.text)
            .try_into()
            .map_err(|_| backend("invalid selected text span"))?;
        let len_slot = self.body.b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            8,
            3,
        ));
        let full_length = self.body.b.ins().stack_addr(types::I64, len_slot, 0);
        let text = self.body.handle(Helper::TextBytes, &[owner, full_length])?;
        let capacity = self.body.b.ins().stack_load(types::I64, len_slot, 0);
        let table = self.body.static_data(query.masks.to_vec(), 16)?;
        let short_row = if query.join {
            None
        } else {
            let row = self.body.b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                // The short-row decoder can add eight bytes before its block.
                STACK_ROW_WIDTH + 16,
                4,
            ));
            let stack = self.body.b.ins().stack_addr(types::I64, row, 0);
            Some((stack, self.body.b.declare_var(types::I64)))
        };
        let buffer = self.body.b.declare_var(types::I64);

        let original = self.body.b.create_block();
        let start = self.body.b.create_block();
        let rows = self.body.b.create_block();
        let fill = self.body.b.create_block();
        let byte = self.body.b.create_block();
        let append = self.body.b.create_block();
        let put = self.body.b.create_block();
        let separate = self.body.b.create_block();
        let maybe_crlf = self.body.b.create_block();
        let crlf = self.body.b.create_block();
        let end_row = self.body.b.create_block();
        let count_period = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.word_params(rows, 3);
        self.word_params(fill, 2);
        self.word_params(end_row, 1);

        let (limit, overflow) = self.body.b.ins().uadd_overflow(first, length);
        let outside = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThan, limit, capacity);
        let invalid = self.body.b.ins().bor(overflow, outside);
        let zero = self.iconst(0);
        let cached = prefix.and_then(|shared| {
            let cached = query.join.then(|| {
                let cursor = self.body.b.use_var(shared.cursor);
                let length = self.body.b.use_var(shared.length);
                (cursor, length)
            });
            // Consume the prefix even if the joined search falls back.
            // A later entry must claim a fresh prefix before sharing storage.
            self.body.b.def_var(shared.length, zero);
            cached
        });
        let wildcard = self.iconst(u64::MAX);
        let memory = MemFlags::new().with_notrap();
        self.body.b.ins().brif(invalid, original, &[], start, &[]);

        self.body.b.switch_to_block(start);
        let mut staged = None;
        let (cursor, sum, packed, data) = if let Some((stack, capacity)) = short_row {
            let width = self.iconst(u64::from(STACK_ROW_WIDTH));
            self.body.b.def_var(capacity, width);
            let append = prefix.map(|_| self.period_storage());
            let (cursor, sum, packed) =
                self.mapped_short_rows(text, first, limit, stack, append, &query.masks)?;
            staged = Some((cursor, packed));
            let (cursor, sum) = self.packed_short_rows(text, cursor, sum, limit, &query.masks)?;
            (cursor, sum, zero, stack)
        } else {
            let data = self.period_buffer(length, original)?;
            let (cursor, preserved) = if let Some((end, packed)) = cached {
                (self.body.b.ins().select(packed, end, first), packed)
            } else {
                (first, zero)
            };
            let remaining = self.body.b.ins().isub(limit, cursor);
            let append = self.body.b.ins().iadd(data, preserved);
            let (cursor, packed) =
                self.packed_join_prefix(text, cursor, remaining, append, &query.masks)?;
            (
                cursor,
                zero,
                self.body.b.ins().iadd(packed, preserved),
                data,
            )
        };
        self.body.b.def_var(buffer, data);
        self.body
            .b
            .ins()
            .jump(rows, &[cursor.into(), sum.into(), packed.into()]);

        self.body.b.switch_to_block(rows);
        let next_row = self.body.b.block_params(rows)[0];
        let sum = self.body.b.block_params(rows)[1];
        let initial_width = self.body.b.block_params(rows)[2];
        let has_row = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, next_row, limit);
        let packed_input = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::NotEqual, initial_width, 0);
        let has_row = self.body.b.ins().bor(has_row, packed_input);
        self.body.b.ins().brif(
            has_row,
            fill,
            &[next_row.into(), initial_width.into()],
            done,
            &[],
        );

        self.body.b.switch_to_block(fill);
        let cursor = self.body.b.block_params(fill)[0];
        let width = self.body.b.block_params(fill)[1];
        let has_byte = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, cursor, limit);
        self.body
            .b
            .ins()
            .brif(has_byte, byte, &[], end_row, &[cursor.into()]);

        self.body.b.switch_to_block(byte);
        let address = self.body.b.ins().iadd(text, cursor);
        let key = self.body.b.ins().load(types::I8, memory, address, 0);
        let index = self.body.b.ins().uextend(types::I64, key);
        let lookup = self.body.b.ins().iadd(table, index);
        let mask = self.body.b.ins().load(types::I8, memory, lookup, 0);
        let next_byte = self.body.b.ins().iadd_imm(cursor, 1);
        self.body.b.ins().brif(mask, append, &[], separate, &[]);

        self.body.b.switch_to_block(append);
        if let Some((stack, capacity)) = short_row {
            let grow = self.body.b.create_block();
            self.body.b.set_cold_block(grow);
            let size = self.body.b.use_var(capacity);
            let fits = self.body.b.ins().icmp(IntCC::UnsignedLessThan, width, size);
            self.body.b.ins().brif(fits, put, &[], grow, &[]);

            self.body.b.switch_to_block(grow);
            let (wide, size) = self.grow_period_row(stack, size, length, original)?;
            self.body.b.def_var(buffer, wide);
            self.body.b.def_var(capacity, size);
            self.body.b.ins().jump(put, &[]);
        } else {
            // A joined scan can encode at most one byte per raw input byte.
            self.body.b.ins().jump(put, &[]);
        }

        self.body.b.switch_to_block(put);
        let data = self.body.b.use_var(buffer);
        let target = self.body.b.ins().iadd(data, width);
        self.body.b.ins().store(memory, mask, target, 0);
        let next_width = self.body.b.ins().iadd_imm(width, 1);
        self.body
            .b
            .ins()
            .jump(fill, &[next_byte.into(), next_width.into()]);

        self.body.b.switch_to_block(separate);
        let lf = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, key, i64::from(b'\n'));
        if query.join {
            self.body
                .b
                .ins()
                .brif(lf, fill, &[next_byte.into(), width.into()], maybe_crlf, &[]);
        } else {
            self.body
                .b
                .ins()
                .brif(lf, end_row, &[next_byte.into()], maybe_crlf, &[]);
        }

        self.body.b.switch_to_block(maybe_crlf);
        let cr = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, key, i64::from(b'\r'));
        let available = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, next_byte, limit);
        let inspect = self.body.b.ins().band(cr, available);
        self.body.b.ins().brif(inspect, crlf, &[], original, &[]);

        self.body.b.switch_to_block(crlf);
        let following = self.body.b.ins().load(types::I8, memory, address, 1);
        let lf = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, following, i64::from(b'\n'));
        let after_crlf = self.body.b.ins().iadd_imm(next_byte, 1);
        if query.join {
            self.body
                .b
                .ins()
                .brif(lf, fill, &[after_crlf.into(), width.into()], original, &[]);
        } else {
            self.body
                .b
                .ins()
                .brif(lf, end_row, &[after_crlf.into()], original, &[]);
        }

        self.body.b.switch_to_block(end_row);
        let after_line = self.body.b.block_params(end_row)[0];
        self.body.b.ins().brif(
            width,
            count_period,
            &[],
            rows,
            &[after_line.into(), sum.into(), zero.into()],
        );

        self.body.b.switch_to_block(count_period);
        let data = self.body.b.use_var(buffer);
        let padding = self.body.b.ins().iadd(data, width);
        self.body.b.ins().store(memory, wildcard, padding, 0);
        let cost = self.find_mask_period(data, width);
        // A row's period is at most its byte width. The running sum is
        // bounded by the length of the original borrowed byte span.
        let next_sum = self.body.b.ins().iadd(sum, cost);
        self.body
            .b
            .ins()
            .jump(rows, &[after_line.into(), next_sum.into(), zero.into()]);

        self.body.b.switch_to_block(done);
        if query.requires_nonempty {
            // Run the original integrity check when the joined value is empty.
            let publish = self.body.b.create_block();
            self.body.b.ins().brif(sum, publish, &[], original, &[]);
            self.body.b.switch_to_block(publish);
        }
        self.write(query.result, &[sum])?;
        if let (Some(shared), Some((cursor, length))) = (prefix, staged) {
            self.body.b.def_var(shared.cursor, cursor);
            self.body.b.def_var(shared.length, length);
        }
        self.body
            .b
            .ins()
            .jump(self.blocks[query.next as usize], &[]);

        self.body.b.switch_to_block(original);
        Ok(())
    }

    fn grow_period_row(
        &mut self,
        short_row: Value,
        capacity: Value,
        length: Value,
        fallback: Block,
    ) -> Result<(Value, Value)> {
        // This runs only while appending another raw byte to a full row.
        // The old capacity is then below the validated input span length,
        // which fits in isize, so doubling cannot overflow a U64.
        let doubled = self.body.b.ins().ishl_imm(capacity, 1);
        let beyond_input = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThan, doubled, length);
        let next_capacity = self.body.b.ins().select(beyond_input, length, doubled);
        let wide = self.reserve_period_bytes(next_capacity, fallback)?;

        let promote = self.body.b.create_block();
        let ready = self.body.b.create_block();
        self.body.b.set_cold_block(promote);
        self.body.b.set_cold_block(ready);
        let from_stack =
            self.body
                .b
                .ins()
                .icmp_imm(IntCC::Equal, capacity, i64::from(STACK_ROW_WIDTH));
        self.body.b.ins().brif(from_stack, promote, &[], ready, &[]);

        self.body.b.switch_to_block(promote);
        // Promoting a row copies exactly the initialized stack prefix.
        // A later grow keeps those bytes in the same host-owned buffer.
        let memory = MemFlags::new().with_notrap();
        for offset in (0..STACK_ROW_WIDTH as i32).step_by(8) {
            let word = self
                .body
                .b
                .ins()
                .load(types::I64, memory, short_row, offset);
            self.body.b.ins().store(memory, word, wide, offset);
        }
        self.body.b.ins().jump(ready, &[]);

        self.body.b.switch_to_block(ready);
        Ok((wide, next_capacity))
    }
}
