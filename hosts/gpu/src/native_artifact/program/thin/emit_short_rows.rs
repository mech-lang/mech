//! Handle complete short rows with one word of color constraints.
use super::emit_packed_join::{BYTE_MASK_WEIGHTS, ByteTables, byte_mask_lanes};
use super::emit_period_search::MAX_PACKED_PERIOD_WIDTH;
use super::{Flow, IntCC, Result, types};
use cranelift_codegen::ir::{Endianness, InstBuilder, MemFlags, Value};

const BYTE_ONES: i64 = 0x0101_0101_0101_0101;
const BYTE_HIGH: i64 = 0x8080_8080_8080_8080_u64 as i64;

impl Flow<'_, '_, '_> {
    /// Decode complete blocks and collect their row ends in one word.
    pub(super) fn mapped_short_rows(
        &mut self,
        text: Value,
        first: Value,
        limit: Value,
        scratch: Value,
        joined: Option<Value>,
        palette: &[u8; 256],
    ) -> Result<(Value, Value, Value)> {
        let zero = self.iconst(0);
        if !cfg!(target_arch = "aarch64") {
            return Ok((first, zero, zero));
        }
        let prefix = self.map_short_row_batches(
            text, limit, scratch, joined, palette, (first, zero, zero), false,
        )?;
        // When a second reduction consumes the same packed rows, pass
        // the existing cursor and output position to the next decoder.
        if joined.is_some() {
            return self.map_short_row_batches(text, limit, scratch, joined, palette, prefix, true);
        }
        let (cursor, cost, written) = prefix;
        let b = &mut self.body.b;
        let retry = b.create_block();
        let done = b.create_block();
        for _ in 0..3 {
            b.append_block_param(done, types::I64);
        }
        let remaining = b.ins().isub(limit, cursor);
        let enough = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 65);
        b.ins().brif(enough, retry, &[], done, &[cursor.into(), cost.into(), written.into()]);

        self.body.b.switch_to_block(retry);
        let (cursor, cost, written) =
            self.map_short_row_batches(text, limit, scratch, joined, palette, prefix, true)?;
        let b = &mut self.body.b;
        b.ins().jump(done, &[cursor.into(), cost.into(), written.into()]);
        // Keep the alternate decoder out of the LF loop's instruction layout.
        let retry_blocks: Vec<_> = b.func.layout.blocks().skip_while(|block| *block != retry).collect();
        for block in retry_blocks {
            b.set_cold_block(block);
        }

        b.switch_to_block(done);
        let parts = b.block_params(done);
        Ok((parts[0], parts[1], parts[2]))
    }

    fn map_short_row_batches(
        &mut self,
        text: Value,
        limit: Value,
        scratch: Value,
        joined: Option<Value>,
        palette: &[u8; 256],
        start: (Value, Value, Value),
        crlf: bool,
    ) -> Result<(Value, Value, Value)> {
        let (first, initial_cost, initial_packed) = start;
        let zero = self.iconst(0);
        let delimiters: &[u8] = if crlf { b"\r\n" } else { b"\n" };
        let Some(mut tables) = ByteTables::new(palette, delimiters) else {
            return Ok(start);
        };
        if crlf {
            // A palette byte allows one color or all colors. Keep a
            // distinct marker so the row walk can exclude CR from its width.
            let index = usize::from((b'\r' >> tables.shift) & 15);
            tables.values[index] = b'\r';
        }
        let table = self
            .body
            .static_data(tables.keys.into_iter().chain(tables.values).collect(), 16)?;
        let weights = self.body.static_data(BYTE_MASK_WEIGHTS.to_vec(), 16)?;
        let b = &mut self.body.b;
        let batch = b.create_block();
        let map = b.create_block();
        let rows = b.create_block();
        let load = b.create_block();
        let solve = b.create_block();
        let advance = b.create_block();
        let done = b.create_block();
        for block in [batch, done] {
            for _ in 0..3 {
                b.append_block_param(block, types::I64);
            }
        }
        for _ in 0..4 {
            b.append_block_param(rows, types::I64);
        }
        let row_cost = b.append_block_param(advance, types::I64);
        let next_packed = b.append_block_param(advance, types::I64);
        let little = MemFlags::new().with_endianness(Endianness::Little);
        let memory = little.with_notrap();
        let expected = b.ins().load(types::I8X16, MemFlags::trusted(), table, 0);
        let colors = b.ins().load(types::I8X16, MemFlags::trusted(), table, 16);
        let weights = b.ins().load(types::I8X16, MemFlags::trusted(), weights, 0);
        let nibble = b.ins().iconst(types::I8, 15);
        let nibble = b.ins().splat(types::I8X16, nibble);
        let zero_byte = b.ins().iconst(types::I8, 0);
        let zero_vector = b.ins().splat(types::I8X16, zero_byte);
        let line_markers = crlf.then(|| {
            let cr = b.ins().iconst(types::I8, i64::from(b'\r'));
            let lf = b.ins().iconst(types::I8, i64::from(b'\n'));
            let cr = b.ins().splat(types::I8X16, cr);
            let lf = b.ins().splat(types::I8X16, lf);
            (cr, lf)
        });
        let scratch = if crlf {
            // A bare LF can occupy lane zero. Its preceding lane reads this pad.
            b.ins().store(memory, zero_byte, scratch, 7);
            b.ins().iadd_imm(scratch, 8)
        } else {
            scratch
        };
        let wildcard = b.ins().iconst(types::I64, -1);
        // The row slot already has room for a 64-byte row and this pad.
        // A final 8-byte load only uses the positions before its delimiter.
        b.ins().store(memory, wildcard, scratch, 64);
        if joined.is_some() {
            // Packing cannot grow past the original byte length.
            let size = b.ins().isub(limit, first);
            let fits = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                size,
                i64::from(MAX_PACKED_PERIOD_WIDTH),
            );
            b.ins().brif(
                fits,
                batch,
                &[first.into(), initial_cost.into(), initial_packed.into()],
                done,
                &[first.into(), initial_cost.into(), initial_packed.into()],
            );
        } else {
            b.ins()
                .jump(batch, &[first.into(), initial_cost.into(), initial_packed.into()]);
        }

        b.switch_to_block(batch);
        let batch_start = b.block_params(batch)[0];
        let running = b.block_params(batch)[1];
        let written = b.block_params(batch)[2];
        let remaining = b.ins().isub(limit, batch_start);
        // The CRLF path reads one extra byte to validate lane 63.
        let minimum = 64 + i64::from(crlf);
        let enough = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, minimum);
        b.ins().brif(
            enough,
            map,
            &[],
            done,
            &[batch_start.into(), running.into(), written.into()],
        );

        b.switch_to_block(map);
        let source = b.ins().iadd(text, batch_start);
        let mut invalid = zero_vector;
        let mut delimiters = zero;
        // These stores initialize a private slot. No row can observe a
        // block whose decoded keys differ from even one of the source bytes.
        for offset in [0, 16, 32, 48] {
            let raw = b.ins().load(types::I8X16, memory, source, offset);
            let shifted = if tables.shift == 0 {
                raw
            } else {
                b.ins().ushr_imm(raw, i64::from(tables.shift))
            };
            let indices = b.ins().band(shifted, nibble);
            let keys = b.ins().swizzle(expected, indices);
            let mismatch = b.ins().bxor(raw, keys);
            invalid = b.ins().bor(invalid, mismatch);
            let masks = b.ins().swizzle(colors, indices);
            if let Some((cr, lf)) = line_markers {
                let carriage = b.ins().icmp(IntCC::Equal, masks, cr);
                let next = b.ins().load(types::I8X16, memory, source, offset + 1);
                let followed_by_lf = b.ins().icmp(IntCC::Equal, next, lf);
                let bare_carriage = b.ins().band_not(carriage, followed_by_lf);
                invalid = b.ins().bor(invalid, bare_carriage);
            }
            b.ins().store(memory, masks, scratch, offset);
            let lf = b.ins().icmp(IntCC::Equal, masks, zero_vector);
            let bits = byte_mask_lanes(b, lf, weights);
            let bits = b.ins().bitcast(types::I16X8, little, bits);
            let bits = b.ins().extractlane(bits, 0);
            let bits = b.ins().uextend(types::I64, bits);
            let bits = b.ins().ishl_imm(bits, i64::from(offset));
            delimiters = b.ins().bor(delimiters, bits);
        }
        let invalid = b.ins().vany_true(invalid);
        let full_row = b.ins().icmp_imm(IntCC::NotEqual, delimiters, 0);
        let valid = b.ins().band_not(full_row, invalid);
        b.ins().brif(
            valid,
            rows,
            &[
                zero.into(),
                delimiters.into(),
                running.into(),
                written.into(),
            ],
            done,
            &[batch_start.into(), running.into(), written.into()],
        );

        b.switch_to_block(rows);
        let offset = b.block_params(rows)[0];
        let ends = b.block_params(rows)[1];
        let total = b.block_params(rows)[2];
        let packed = b.block_params(rows)[3];
        let end = b.ins().ctz(ends);
        let mut width = b.ins().isub(end, offset);
        if crlf {
            let delimiter = b.ins().iadd(scratch, end);
            let preceding = b.ins().load(types::I8, memory, delimiter, -1);
            let carriage = b.ins().icmp_imm(IntCC::Equal, preceding, i64::from(b'\r'));
            let carriage = b.ins().uextend(types::I64, carriage);
            width = b.ins().isub(width, carriage);
        }
        let cursor = b.ins().iadd(batch_start, offset);
        let short = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, width, 8);
        b.ins().brif(
            short,
            load,
            &[],
            done,
            &[cursor.into(), total.into(), packed.into()],
        );

        b.switch_to_block(load);
        b.ins()
            .brif(width, solve, &[], advance, &[zero.into(), packed.into()]);

        b.switch_to_block(solve);
        let address = b.ins().iadd(scratch, offset);
        let word = b.ins().load(types::I64, memory, address, 0);
        let keep = live_bytes(b, width);
        let colors = b.ins().bor_not(word, keep);
        let after = if let Some(target) = joined {
            let target = b.ins().iadd(target, packed);
            // Only this row's prefix is live. Later rows overwrite the
            // extra lanes, and the period search writes wildcard padding.
            b.ins().store(memory, word, target, 0);
            b.ins().iadd(packed, width)
        } else {
            packed
        };
        let count = self.short_mask_period(colors);
        let b = &mut self.body.b;
        b.ins().jump(advance, &[count.into(), after.into()]);

        b.switch_to_block(advance);
        let offset = b.ins().iadd_imm(end, 1);
        let cursor = b.ins().iadd(batch_start, offset);
        let previous = b.ins().iadd_imm(ends, -1);
        let ends = b.ins().band(ends, previous);
        let total = b.ins().iadd(total, row_cost);
        b.ins().brif(
            ends,
            rows,
            &[offset.into(), ends.into(), total.into(), next_packed.into()],
            batch,
            &[cursor.into(), total.into(), next_packed.into()],
        );

        b.switch_to_block(done);
        let params = b.block_params(done);
        Ok((params[0], params[1], params[2]))
    }

    pub(super) fn packed_short_rows(
        &mut self,
        text: Value,
        first: Value,
        running: Value,
        limit: Value,
        palette: &[u8; 256],
    ) -> Result<(Value, Value)> {
        let Some(tables) = ByteTables::new(palette, &[]).filter(|_| cfg!(target_arch = "aarch64"))
        else {
            return Ok((first, running));
        };
        let source = self
            .body
            .static_data(tables.keys.into_iter().chain(tables.values).collect(), 16)?;
        let b = &mut self.body.b;
        let scan = b.create_block();
        let load = b.create_block();
        let validate = b.create_block();
        let period = b.create_block();
        let done = b.create_block();
        for block in [scan, done] {
            b.append_block_param(block, types::I64);
            b.append_block_param(block, types::I64);
        }
        let little = MemFlags::new().with_endianness(Endianness::Little);
        let memory = little.with_notrap();
        let keys = b.ins().load(types::I8X16, MemFlags::trusted(), source, 0);
        let masks = b.ins().load(types::I8X16, MemFlags::trusted(), source, 16);
        let nibble = b.ins().iconst(types::I8, 15);
        let nibble = b.ins().splat(types::I8X16, nibble);
        b.ins().jump(scan, &[first.into(), running.into()]);

        b.switch_to_block(scan);
        let cursor = b.block_params(scan)[0];
        let total = b.block_params(scan)[1];
        let remaining = b.ins().isub(limit, cursor);
        let complete = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 9);
        b.ins()
            .brif(complete, load, &[], done, &[cursor.into(), total.into()]);

        b.switch_to_block(load);
        let address = b.ins().iadd(text, cursor);
        let bytes = b.ins().load(types::I64, memory, address, 0);
        let (width, short_row) = short_width(b, bytes, address, memory, b'\n');
        b.ins().brif(
            short_row,
            validate,
            &[],
            done,
            &[cursor.into(), total.into()],
        );

        b.switch_to_block(validate);
        let raw = b.ins().scalar_to_vector(types::I64X2, bytes);
        let raw = b.ins().bitcast(types::I8X16, little, raw);
        let shifted = if tables.shift == 0 {
            raw
        } else {
            b.ins().ushr_imm(raw, i64::from(tables.shift))
        };
        let indices = b.ins().band(shifted, nibble);
        let expect = b.ins().swizzle(keys, indices);
        let colors = b.ins().swizzle(masks, indices);
        // The expected keys omit CR and LF, so CRLF rows go through the
        // original line handling.
        let invalid = b.ins().bxor(raw, expect);
        let invalid = b.ins().bitcast(types::I64X2, little, invalid);
        let invalid = b.ins().extractlane(invalid, 0);
        let keep = live_bytes(b, width);
        let invalid = b.ins().band(invalid, keep);
        b.ins()
            .brif(invalid, done, &[cursor.into(), total.into()], period, &[]);

        b.switch_to_block(period);
        let colors = b.ins().bitcast(types::I64X2, little, colors);
        let colors = b.ins().extractlane(colors, 0);
        let padding = b.ins().bnot(keep);
        let colors = b.ins().bor(colors, padding);
        let count = self.short_mask_period(colors);
        let b = &mut self.body.b;
        let total = b.ins().iadd(total, count);
        let cursor = b.ins().iadd(cursor, width);
        let cursor = b.ins().iadd_imm(cursor, 1);
        b.ins().jump(scan, &[cursor.into(), total.into()]);

        b.switch_to_block(done);
        let params = b.block_params(done);
        Ok((params[0], params[1]))
    }

    fn short_mask_period(&mut self, colors: Value) -> Value {
        let b = &mut self.body.b;
        let result = b.create_block();
        let answer = b.append_block_param(result, types::I64);

        // Reuse the intersections of columns congruent modulo four
        // and two. Their low four and two bytes are the slot masks.
        let upper = b.ins().ushr_imm(colors, 32);
        let modulo_four = b.ins().band(colors, upper);
        let upper = b.ins().ushr_imm(modulo_four, 16);
        let modulo_two = b.ins().band(modulo_four, upper);
        let both = b.ins().iadd_imm(modulo_two, -0x0101);
        let missing = b.ins().band_not(both, modulo_two);
        let missing = b.ins().band_imm(missing, 0x8080);
        let wider = b.create_block();
        let at_most_two = b.create_block();
        b.ins().brif(missing, wider, &[], at_most_two, &[]);
        b.switch_to_block(at_most_two);
        let upper = b.ins().ushr_imm(modulo_two, 8);
        let shared = b.ins().band(modulo_two, upper);
        let shared = b.ins().band_imm(shared, 255);
        let no_common = b.ins().icmp_imm(IntCC::Equal, shared, 0);
        let no_common = b.ins().uextend(types::I64, no_common);
        let period = b.ins().iadd_imm(no_common, 1);
        b.ins().jump(result, &[period.into()]);
        b.switch_to_block(wider);

        for period in 3..8 {
            let slots = match period {
                3 => {
                    let upper = b.ins().ushr_imm(colors, 24);
                    let pairs = b.ins().band(colors, upper);
                    let upper = b.ins().ushr_imm(pairs, 24);
                    // The third slot has at most two positions.
                    let upper = b.ins().bor_imm(upper, 0xff0000);
                    b.ins().band(pairs, upper)
                }
                4 => modulo_four,
                distance => {
                    let upper = b.ins().ushr_imm(colors, distance * 8);
                    b.ins().band(colors, upper)
                }
            };
            let required = period.min(8 - period);
            let missing = if required == 1 {
                let slot = b.ins().band_imm(slots, 255);
                b.ins().icmp_imm(IntCC::Equal, slot, 0)
            } else {
                let live = (1i64 << (required * 8)) - 1;
                let borrow = b.ins().iadd_imm(slots, -(BYTE_ONES & live));
                let zeros = b.ins().band_not(borrow, slots);
                b.ins().band_imm(zeros, BYTE_HIGH & live)
            };
            let next = b.create_block();
            let period = b.ins().iconst(types::I64, period);
            b.ins().brif(missing, next, &[], result, &[period.into()]);
            b.switch_to_block(next);
        }
        let eight = b.ins().iconst(types::I64, 8);
        b.ins().jump(result, &[eight.into()]);
        b.switch_to_block(result);
        answer
    }
}

fn short_width(
    b: &mut cranelift_frontend::FunctionBuilder<'_>,
    word: Value,
    address: Value,
    memory: MemFlags,
    separator: u8,
) -> (Value, Value) {
    let ninth = b.ins().uload8(types::I64, memory, address, 8);
    let raw = if separator == 0 {
        word
    } else {
        b.ins().bxor_imm(word, i64::from(separator) * BYTE_ONES)
    };
    let borrow = b.ins().iadd_imm(raw, -BYTE_ONES);
    let marks = b.ins().band_not(borrow, raw);
    let marks = b.ins().band_imm(marks, BYTE_HIGH);
    // A borrow can mark higher lanes after a zero. The first mark is exact.
    // No mark gives ctz=64 and the ninth byte must be the separator.
    let width = b.ins().ctz(marks);
    let width = b.ins().ushr_imm(width, 3);
    let last = b.ins().icmp_imm(IntCC::Equal, ninth, i64::from(separator));
    let earlier = b.ins().icmp_imm(IntCC::NotEqual, marks, 0);
    let has_end = b.ins().bor(earlier, last);
    let has_data = b.ins().icmp_imm(IntCC::NotEqual, width, 0);
    let eligible = b.ins().band(has_end, has_data);
    (width, eligible)
}

fn live_bytes(b: &mut cranelift_frontend::FunctionBuilder<'_>, width: Value) -> Value {
    let tail = b.ins().irsub_imm(width, 8);
    let tail = b.ins().ishl_imm(tail, 3);
    let all = b.ins().iconst(types::I64, -1);
    b.ins().ushr(all, tail)
}
