//! Fuse the private delimited pair reader with compact adjacency construction.
use super::{Flow, Result, Value};
use cranelift_codegen::ir::{Block, Endianness, InstBuilder, MemFlags, condcodes::IntCC, types};

impl Flow<'_, '_, '_> {
    fn text_byte(&mut self, address: Value, offset: i32) -> Value {
        self.body
            .b
            .ins()
            .load(types::I8, MemFlags::trusted(), address, offset)
    }

    fn text_decimal(
        &mut self,
        cursor: Value,
        end: Value,
        fallback: Block,
        constants: [Value; 4],
    ) -> Result<[Value; 2]> {
        let remaining = self.body.b.ins().isub(end, cursor);
        let four_available =
            self.body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 4);
        self.graph_if(
            four_available,
            |emitter| {
                let flags = MemFlags::new()
                    .with_notrap()
                    .with_endianness(Endianness::Little);
                let word = emitter.body.b.ins().load(types::I32, flags, cursor, 0);
                let b = &mut emitter.body.b;
                // For an ASCII digit, adding 0x46 keeps the high bit clear
                // and adding 0x50 sets it. No digit can carry into the next
                // byte, so the first failed byte is exact.
                let upper = b.ins().iadd(word, constants[0]);
                let lower = b.ins().iadd(word, constants[1]);
                let invalid = b.ins().bor(word, upper);
                let invalid = b.ins().bor_not(invalid, lower);
                let invalid = b.ins().band_imm(invalid, 0x8080_8080_u32 as i64);
                let zeros = b.ins().ctz(invalid);
                let count = b.ins().ushr_imm(zeros, 3);
                let nonempty = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
                emitter.graph_guard(nonempty, fallback);

                let b = &mut emitter.body.b;
                // Pad on the left and reduce digit pairs in parallel.
                let shift = b.ins().irsub_imm(count, 4);
                let shift = b.ins().ishl_imm(shift, 3);
                let digits = b.ins().band_imm(word, 0x0f0f_0f0f);
                let digits = b.ins().ishl(digits, shift);
                let pairs = b.ins().imul(digits, constants[2]);
                let pairs = b.ins().ushr_imm(pairs, 8);
                let pairs = b.ins().band_imm(pairs, 0x00ff_00ff);
                let number = b.ins().imul(pairs, constants[3]);
                let number = b.ins().ushr_imm(number, 16);
                let number = b.ins().uextend(types::I64, number);
                let count = b.ins().uextend(types::I64, count);
                let next = b.ins().iadd(cursor, count);
                Ok([number, next])
            },
            |emitter| {
                let block = emitter.body.b.current_block().expect("decimal tail block");
                emitter.body.b.set_cold_block(block);
                // Only the final three bytes need a scalar tail.
                let head = emitter.graph_block(2);
                let inspect = emitter.graph_block(0);
                let advance = emitter.graph_block(0);
                let done = emitter.graph_block(0);
                let zero = emitter.iconst(0);
                emitter.graph_jump(head, &[zero, cursor]);
                emitter.body.b.switch_to_block(head);
                let [value, position] = emitter.graph_params(head);
                let more = emitter
                    .body
                    .b
                    .ins()
                    .icmp(IntCC::UnsignedLessThan, position, end);
                emitter.body.b.ins().brif(more, inspect, &[], done, &[]);
                emitter.body.b.switch_to_block(inspect);
                let byte = emitter.text_byte(position, 0);
                let digit = emitter.body.b.ins().iadd_imm(byte, -48);
                let is_digit = emitter
                    .body
                    .b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThan, digit, 10);
                emitter.body.b.ins().brif(is_digit, advance, &[], done, &[]);
                emitter.body.b.switch_to_block(advance);
                let digit = emitter.body.b.ins().uextend(types::I64, digit);
                let shifted = emitter.body.b.ins().imul_imm(value, 10);
                let number = emitter.body.b.ins().iadd(shifted, digit);
                let next = emitter.body.b.ins().iadd_imm(position, 1);
                emitter.graph_jump(head, &[number, next]);
                emitter.body.b.switch_to_block(done);
                let nonempty = emitter.body.b.ins().icmp(IntCC::NotEqual, position, cursor);
                emitter.graph_guard(nonempty, fallback);
                Ok([value, position])
            },
        )
    }

    pub(super) fn emit_text_adjacency(
        &mut self,
        text: [Value; 3],
        delimiters: [u8; 2],
        fallback: Block,
    ) -> Result<Value> {
        let [_, _, length] = text;
        let [row_separator, pair_separator] = delimiters.map(i64::from);
        let data = self.call("mech_thin_flow_span_data", &text)?;
        let valid = self.body.b.ins().icmp_imm(IntCC::NotEqual, data, 0);
        self.graph_guard(valid, fallback);

        // A compact layout is a speculation about numeric width and density.
        // The general builder can replay the original text if a guard fails.
        let estimate = self.body.b.ins().ushr_imm(length, 3);
        let estimate = self.body.b.ins().iadd_imm(estimate, 16);
        // A decimal field with at most four digits also leaves room for
        // the one-based sentinel encoding in a 16-bit neighbor lane.
        const DECIMAL_EXTENT: u64 = 10_000;
        const _: () = assert!(DECIMAL_EXTENT <= u16::MAX as u64);
        let narrow_extent = self.iconst(DECIMAL_EXTENT);
        let capacity = self.body.b.ins().umin(estimate, narrow_extent);
        let (packed, groups) = self.graph_alloc(capacity)?;
        let input_end = self.body.b.ins().iadd(data, length);
        // Share the decimal constants across both scanning loops.
        let constants = [0x4646_4646_u32, 0x5050_5050, 2_561, 6_553_601];
        let bytes = constants.into_iter().flat_map(u32::to_ne_bytes).collect();
        let pool = self.body.static_data(bytes, 4)?;
        let constants = [0, 4, 8, 12].map(|offset| {
            self.body.b.ins().load(
                types::I32,
                MemFlags::trusted().with_readonly(),
                pool,
                offset,
            )
        });
        let zero = self.iconst(0);

        let row = self.graph_block(2);
        let start_row = self.graph_block(0);
        let item = self.graph_block(2);
        let start_items = self.graph_block(0);
        let item_separator = self.graph_block(0);
        let row_end = self.graph_block(2);
        let newline = self.graph_block(0);
        let carriage = self.graph_block(0);
        let done = self.graph_block(1);
        self.graph_jump(row, &[data, zero]);

        self.body.b.switch_to_block(row);
        let [cursor, extent] = self.graph_params(row);
        let finished = self.body.b.ins().icmp(IntCC::Equal, cursor, input_end);
        self.body
            .b
            .ins()
            .brif(finished, done, &[extent.into()], start_row, &[]);
        self.body.b.switch_to_block(start_row);
        let [left, separator] = self.text_decimal(cursor, input_end, fallback, constants)?;
        let has_separator = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, separator, input_end);
        self.graph_guard(has_separator, fallback);
        let separator_byte = self.text_byte(separator, 0);
        let correct = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, separator_byte, row_separator);
        self.graph_guard(correct, fallback);
        let tail = self.body.b.ins().iadd_imm(separator, 1);
        let empty_tail = self.body.b.ins().icmp(IntCC::Equal, tail, input_end);
        self.body
            .b
            .ins()
            .brif(empty_tail, done, &[extent.into()], start_items, &[]);
        self.body.b.switch_to_block(start_items);
        let next_byte = self.text_byte(tail, 0);
        let lf = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, next_byte, i64::from(b'\n'));
        let cr = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, next_byte, i64::from(b'\r'));
        let empty = self.body.b.ins().bor(lf, cr);
        let next = [tail.into(), extent.into()];
        self.body.b.ins().brif(empty, row_end, &next, item, &next);

        self.body.b.switch_to_block(item);
        let [cursor, extent] = self.graph_params(item);
        let [right, separator] = self.text_decimal(cursor, input_end, fallback, constants)?;
        let maximum = self.body.b.ins().umax(left, right);
        let fits = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, maximum, capacity);
        self.graph_guard(fits, fallback);
        let observed = self.body.b.ins().iadd_imm(maximum, 1);
        let extent = self.body.b.ins().umax(extent, observed);
        self.add_packed_pair(groups, left, right, fallback);
        let finished = self.body.b.ins().icmp(IntCC::Equal, separator, input_end);
        self.body
            .b
            .ins()
            .brif(finished, done, &[extent.into()], item_separator, &[]);
        self.body.b.switch_to_block(item_separator);
        let byte = self.text_byte(separator, 0);
        let another_item = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, byte, pair_separator);
        let next = self.body.b.ins().iadd_imm(separator, 1);
        self.body.b.ins().brif(
            another_item,
            item,
            &[next.into(), extent.into()],
            row_end,
            &[separator.into(), extent.into()],
        );

        self.body.b.switch_to_block(row_end);
        let [cursor, extent] = self.graph_params(row_end);
        let byte = self.text_byte(cursor, 0);
        let lf = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, byte, i64::from(b'\n'));
        self.body.b.ins().brif(lf, newline, &[], carriage, &[]);
        self.body.b.switch_to_block(newline);
        let next = self.body.b.ins().iadd_imm(cursor, 1);
        self.graph_jump(row, &[next, extent]);
        self.body.b.switch_to_block(carriage);
        let cr = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, byte, i64::from(b'\r'));
        let tail = self.body.b.ins().isub(input_end, cursor);
        let room = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, tail, 2);
        let maybe_crlf = self.body.b.ins().band(cr, room);
        self.graph_guard(maybe_crlf, fallback);
        let trailing = self.text_byte(cursor, 1);
        let lf = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::Equal, trailing, i64::from(b'\n'));
        self.graph_guard(lf, fallback);
        let next = self.body.b.ins().iadd_imm(cursor, 2);
        self.graph_jump(row, &[next, extent]);

        self.body.b.switch_to_block(done);
        let [extent] = self.graph_params(done);
        self.graph_truncate(packed, extent)?;
        Ok(packed)
    }
}
