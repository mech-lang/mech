"""Emit a checked input proof and an ordered pointer loop for ragged gathers."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
s = path.read_text()
scan = '''    // The compact read loan covers every word in these immutable spans.
    // A failed summary repeats the checked source, including empty rows
    // and precise errors for the first reached invalid key.
    fn check_unsigned_bank(
        &self,
        b: &mut FunctionBuilder<'_>,
        base: Value,
        count: u64,
        limit: u64,
    ) {
        use cranelift_codegen::ir::Endianness;

        const GROUP: u64 = 16;
        let ty = types::I64X2;
        let flags = MemFlags::new().with_readonly();
        let little = MemFlags::new().with_endianness(Endianness::Little);
        let bound = b.ins().iconst(types::I64, limit as i64);
        let bounds = b.ins().splat(ty, bound);
        let clear = b.ins().iconst(types::I64, 0);
        let mut invalid = b.ins().splat(ty, clear);
        let full = count / GROUP * GROUP;
        let end = b.ins().iadd_imm(base, (full * 8) as i64);
        if full != 0 {
            let scan = b.create_block();
            let done = b.create_block();
            let at = b.append_block_param(scan, types::I64);
            let earlier = b.append_block_param(scan, ty);
            let seen = b.append_block_param(done, ty);
            b.ins().jump(scan, &[base.into(), invalid.into()]);
            b.switch_to_block(scan);
            invalid = earlier;
            for offset in (0..GROUP * 8).step_by(32) {
                let (first, second) =
                    b.ins()
                        .load_f64x2_pair(types::F64X2, flags, at, offset as i32);
                let [first, second] = [first, second].map(|value| {
                    let words = b.ins().bitcast(ty, little, value);
                    b.ins()
                        .icmp(IntCC::UnsignedGreaterThanOrEqual, words, bounds)
                });
                let pair = b.ins().bor(first, second);
                invalid = b.ins().bor(invalid, pair);
            }
            let next = b.ins().iadd_imm(at, (GROUP * 8) as i64);
            let more = b.ins().icmp(IntCC::NotEqual, next, end);
            b.ins()
                .brif(more, scan, &[next.into(), invalid.into()], done, &[invalid.into()]);
            b.switch_to_block(done);
            invalid = seen;
        }
        let pairs = (count - full) / 2;
        for pair in 0..pairs {
            let words = b.ins().load(ty, flags, end, (pair * 16) as i32);
            let outside =
                b.ins()
                    .icmp(IntCC::UnsignedGreaterThanOrEqual, words, bounds);
            invalid = b.ins().bor(invalid, outside);
        }
        let mut bad = b.ins().vany_true(invalid);
        if (count - full) % 2 != 0 {
            let word = b.ins().load(types::I64, flags, end, (pairs * 16) as i32);
            let outside =
                b.ins()
                    .icmp(IntCC::UnsignedGreaterThanOrEqual, word, bound);
            bad = b.ins().bor(bad, outside);
        }
        let admitted = b.create_block();
        b.ins().brif(bad, self.decline, &[], admitted, &[]);
        b.switch_to_block(admitted);
    }

    fn validated_segments(
        &self,
        b: &mut FunctionBuilder<'_>,
        table: Value,
        out: Value,
        seed: Value,
        rows: u64,
        capacity: u64,
    ) {
        self.check_unsigned_bank(b, table, rows + 1, capacity + 1);
        self.check_unsigned_bank(b, self.keys, capacity, self.length);

        let flags = MemFlags::new().with_readonly();
        let row = b.create_block();
        let active = b.create_block();
        let dot = b.create_block();
        let store = b.create_block();
        let done = b.create_block();
        let ordinal = b.append_block_param(row, types::I64);
        let first = b.append_block_param(row, types::I64);
        let cursor = b.append_block_param(dot, types::I64);
        let sum = b.append_block_param(dot, types::F64);
        let answer = b.append_block_param(store, types::F64);
        let zero = b.ins().iconst(types::I64, 0);
        let start = b.ins().load(types::I64, flags, table, 0);
        b.ins().jump(row, &[zero.into(), start.into()]);
        b.switch_to_block(row);
        let next = b.ins().iadd_imm(ordinal, 1);
        let stop = address(b, table, next);
        let end = b.ins().load(types::I64, flags, stop, 0);
        let nonempty = b.ins().icmp(IntCC::UnsignedLessThan, first, end);
        b.ins().brif(nonempty, active, &[], store, &[seed.into()]);
        b.switch_to_block(active);

        // A negative displacement from the admitted end addresses avoids
        // carrying an additional bound into the ordered term loop.
        let displacement = b.ins().isub(first, end);
        let keys = address(b, self.keys, end);
        let weights = address(b, self.weights, end);
        b.ins().jump(dot, &[displacement.into(), seed.into()]);
        b.switch_to_block(dot);
        let key_ptr = address(b, keys, cursor);
        let key = b.ins().load(types::I64, flags, key_ptr, 0);
        let weight_ptr = address(b, weights, cursor);
        let weight = b.ins().load(types::F64, flags, weight_ptr, 0);
        let value_ptr = address(b, self.values, key);
        let value = b.ins().load(types::F64, flags, value_ptr, 0);
        let term = f64_arithmetic(b, Op::F64Mul, weight, value);
        let sum = f64_arithmetic(b, Op::F64Add, sum, term);
        let cursor = b.ins().iadd_imm(cursor, 1);
        b.ins().brif(cursor, dot, &[cursor.into(), sum.into()], store, &[sum.into()]);

        b.switch_to_block(store);
        let destination = address(b, out, ordinal);
        b.ins().store(MemFlags::new(), answer, destination, 0);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, rows as i64);
        b.ins().brif(more, row, &[next.into(), end.into()], done, &[]);
        b.switch_to_block(done);
    }

'''
needle = "    fn ordered(\n"
assert s.count(needle) == 1
s = s.replace(needle, scan + needle)
old = """                streams.fixed(b, out, seed, width, self.count, apple_silicon, None);
            }
        } else {
"""
new = """                streams.fixed(b, out, seed, width, self.count, apple_silicon, None);
            }
        } else if apple_silicon
            && let Some(table) = offsets
            && self.terms >= 16
            // Prefetch the immutable bank with its validation only while
            // the numerical inputs and result can share the L1 data cache.
            && self.terms
                .saturating_mul(2)
                .saturating_add(self.count.saturating_mul(2))
                .saturating_add(self.length)
                .saturating_add(1)
                .saturating_mul(8)
                <= super::super::APPLE_L1_DATA_BYTES
        {
            streams.validated_segments(b, table, out, seed, self.count, self.terms);
        } else {
"""
assert s.count(old) == 1
path.write_text(s.replace(old, new))
