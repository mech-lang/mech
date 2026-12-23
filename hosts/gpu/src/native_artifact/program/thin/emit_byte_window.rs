//! Count adjacent comparisons over a validated ASCII lookup window.
use super::sum_byte_counts;
use cranelift_codegen::ir::{
    Block, ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;

pub(super) struct ByteWindow {
    pub base: u8,
    pub table: Value,
    pub upper: bool,
}

const LANES: i64 = 16;
const VECTORS: usize = 4;
const GROUP: i64 = LANES * VECTORS as i64;
// Leave room for three full vectors and the final partial vector.
const CHUNK: i64 = (u8::MAX as i64 / VECTORS as i64 - 1) * GROUP;

struct VectorWindow {
    base: Value,
    low: Value,
    upper: Option<(Value, Value)>,
    predecessor: cranelift_codegen::ir::Immediate,
}

impl VectorWindow {
    fn load(&self, b: &mut FunctionBuilder<'_>, ptr: Value, offset: i32) -> Value {
        let raw = b.ins().load(types::I8X16, MemFlags::trusted(), ptr, offset);
        self.translate(b, raw)
    }

    fn translate(&self, b: &mut FunctionBuilder<'_>, raw: Value) -> Value {
        let index = b.ins().isub(raw, self.base);
        let low = b.ins().swizzle(self.low, index);
        if let Some((upper, adjust)) = self.upper {
            let upper_index = b.ins().iadd(index, adjust);
            let high = b.ins().swizzle(upper, upper_index);
            b.ins().bor(low, high)
        } else {
            low
        }
    }

    fn compare(
        &self,
        b: &mut FunctionBuilder<'_>,
        previous: Value,
        mapped: Value,
        condition: IntCC,
    ) -> Value {
        let before = b.ins().shuffle(previous, mapped, self.predecessor);
        b.ins().icmp(condition, mapped, before)
    }
}

impl ByteWindow {
    fn vector(&self, b: &mut FunctionBuilder<'_>) -> VectorWindow {
        let base = b.ins().iconst(types::I8, i64::from(self.base));
        let base = b.ins().splat(types::I8X16, base);
        let low = b
            .ins()
            .load(types::I8X16, MemFlags::trusted(), self.table, 0);
        let upper = self.upper.then(|| {
            let data = b
                .ins()
                .load(types::I8X16, MemFlags::trusted(), self.table, 16);
            let adjustment = b
                .func
                .dfg
                .constants
                .insert(ConstantData::from(vec![240u8; 16]));
            let adjustment = b.ins().vconst(types::I8X16, adjustment);
            (data, adjustment)
        });
        let predecessor = b
            .func
            .dfg
            .immediates
            .push(ConstantData::from((15u8..31).collect::<Vec<_>>()));
        VectorWindow {
            base,
            low,
            upper,
            predecessor,
        }
    }

    pub(super) fn scan(
        &self,
        b: &mut FunctionBuilder<'_>,
        bytes: Value,
        length: Value,
        prefix: Value,
        condition: IntCC,
        slow: Block,
    ) -> (Value, Value) {
        let short = b.create_block();
        let start = b.create_block();
        let done = b.create_block();
        b.append_block_param(done, types::I64);
        b.append_block_param(done, types::I8);

        let small = b.ins().icmp_imm(IntCC::UnsignedLessThan, length, LANES);
        b.ins().brif(small, short, &[], start, &[]);
        b.switch_to_block(short);
        let packed = b.create_block();
        let tiny = b.create_block();
        let can_pack = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, length, 8);
        b.ins().brif(can_pack, packed, &[], tiny, &[]);
        b.switch_to_block(tiny);
        self.scalar_tail(b, bytes, length, prefix, condition, slow, done);
        b.switch_to_block(packed);
        self.short_vector(b, bytes, length, prefix, condition, slow, done);

        b.switch_to_block(start);
        let lookup = self.vector(b);
        let zero = b.ins().iconst(types::I64, 0);
        let zero_byte = b.ins().iconst(types::I8, 0);
        let zeros = b.ins().splat(types::I8X16, zero_byte);
        let valid_bit = b.ins().iconst(types::I8, 128);
        let valid_lanes = b.ins().splat(types::I8X16, valid_bit);
        let seed = b.ins().splat(types::I8X16, prefix);
        let group_end = b.ins().band_imm(length, -GROUP);
        let full_end = b.ins().band_imm(length, -LANES);

        let chunk = b.create_block();
        let grouped = b.create_block();
        let group_done = b.create_block();
        let reduce = b.create_block();
        let remainder = b.create_block();
        let full = b.create_block();
        let partial = b.create_block();
        let overlap = b.create_block();
        let finish = b.create_block();
        for block in [chunk, grouped, remainder] {
            b.append_block_param(block, types::I64);
            b.append_block_param(block, types::I8X16);
        }
        b.append_block_param(chunk, types::I64);
        for block in [grouped, remainder] {
            b.append_block_param(block, types::I8X16);
            b.append_block_param(block, types::I8X16);
        }
        b.append_block_param(finish, types::I8X16);
        b.append_block_param(finish, types::I8X16);
        b.append_block_param(finish, types::I8);

        b.ins()
            .jump(chunk, &[zero.into(), seed.into(), zero.into()]);
        b.switch_to_block(chunk);
        let offset = b.block_params(chunk)[0];
        let previous = b.block_params(chunk)[1];
        let total = b.block_params(chunk)[2];
        let has_group = b.ins().icmp(IntCC::UnsignedLessThan, offset, group_end);
        let end = b.ins().iadd_imm(offset, CHUNK);
        let limit = b.ins().umin(end, group_end);
        b.ins().brif(
            has_group,
            grouped,
            &[
                offset.into(),
                previous.into(),
                zeros.into(),
                valid_lanes.into(),
            ],
            remainder,
            &[
                offset.into(),
                previous.into(),
                zeros.into(),
                valid_lanes.into(),
            ],
        );

        b.switch_to_block(grouped);
        let offset = b.block_params(grouped)[0];
        let previous = b.block_params(grouped)[1];
        let counts = b.block_params(grouped)[2];
        let valid = b.block_params(grouped)[3];
        let ptr = b.ins().iadd(bytes, offset);
        let mut prior = previous;
        let mut counts = counts;
        let mut valid = valid;
        for part in 0..VECTORS {
            let mapped = lookup.load(b, ptr, part as i32 * LANES as i32);
            let matching = lookup.compare(b, prior, mapped, condition);
            counts = b.ins().isub(counts, matching);
            valid = b.ins().band(valid, mapped);
            prior = mapped;
        }
        let next = b.ins().iadd_imm(offset, GROUP);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, limit);
        let forwarded = &[next.into(), prior.into(), counts.into(), valid.into()];
        b.ins().brif(more, grouped, forwarded, group_done, &[]);
        b.switch_to_block(group_done);
        let last_group = b.ins().icmp(IntCC::Equal, next, group_end);
        b.ins().brif(last_group, remainder, forwarded, reduce, &[]);
        b.switch_to_block(reduce);
        Self::check(b, valid, zeros, slow);
        let count = sum_byte_counts(b, counts);
        let next_total = b.ins().iadd(total, count);
        b.ins()
            .jump(chunk, &[next.into(), prior.into(), next_total.into()]);

        b.switch_to_block(remainder);
        let offset = b.block_params(remainder)[0];
        let previous = b.block_params(remainder)[1];
        let counts = b.block_params(remainder)[2];
        let valid = b.block_params(remainder)[3];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, offset, full_end);
        b.ins().brif(more, full, &[], partial, &[]);
        b.switch_to_block(full);
        let ptr = b.ins().iadd(bytes, offset);
        let mapped = lookup.load(b, ptr, 0);
        let matching = lookup.compare(b, previous, mapped, condition);
        let next = b.ins().iadd_imm(offset, LANES);
        let next_counts = b.ins().isub(counts, matching);
        let next_valid = b.ins().band(valid, mapped);
        b.ins().jump(
            remainder,
            &[
                next.into(),
                mapped.into(),
                next_counts.into(),
                next_valid.into(),
            ],
        );

        b.switch_to_block(partial);
        let remaining = b.ins().isub(length, offset);
        let last = b.ins().extractlane(previous, 15);
        b.ins().brif(
            remaining,
            overlap,
            &[],
            finish,
            &[counts.into(), valid.into(), last.into()],
        );
        b.switch_to_block(overlap);
        // Since at least one full vector exists, loading the final sixteen
        // bytes is in bounds. Every uncounted lane has its predecessor in
        // this same vector. Keep only those lanes in the count.
        let end = b.ins().iadd(bytes, length);
        let mapped = lookup.load(b, end, -16);
        let matching = lookup.compare(b, mapped, mapped, condition);
        let first = b.ins().irsub_imm(remaining, LANES);
        let first = b.ins().ireduce(types::I8, first);
        let first = b.ins().splat(types::I8X16, first);
        let lanes = b
            .func
            .dfg
            .constants
            .insert(ConstantData::from((0u8..16).collect::<Vec<_>>()));
        let lanes = b.ins().vconst(types::I8X16, lanes);
        let uncounted = b
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, lanes, first);
        let matching = b.ins().band(matching, uncounted);
        let counts = b.ins().isub(counts, matching);
        let valid = b.ins().band(valid, mapped);
        let last = b.ins().extractlane(mapped, 15);
        b.ins()
            .jump(finish, &[counts.into(), valid.into(), last.into()]);

        b.switch_to_block(finish);
        let counts = b.block_params(finish)[0];
        let valid = b.block_params(finish)[1];
        let last = b.block_params(finish)[2];
        Self::check(b, valid, zeros, slow);
        let count = sum_byte_counts(b, counts);
        let total = b.ins().iadd(total, count);
        b.ins().jump(done, &[total.into(), last.into()]);

        b.switch_to_block(done);
        let [count, last] = b.block_params(done).try_into().unwrap();
        let last = b.ins().band_imm(last, 127);
        (count, b.ins().uextend(types::I64, last))
    }

    fn check(b: &mut FunctionBuilder<'_>, valid: Value, zero: Value, slow: Block) {
        // Each valid lookup has bit seven set. One invalid lookup clears
        // that bit in its accumulator lane, regardless of position.
        let missing = b.ins().icmp(IntCC::SignedGreaterThanOrEqual, valid, zero);
        let missing = b.ins().vany_true(missing);
        let keep = b.create_block();
        b.ins().brif(missing, slow, &[], keep, &[]);
        b.switch_to_block(keep);
    }

    fn short_vector(
        &self,
        b: &mut FunctionBuilder<'_>,
        bytes: Value,
        length: Value,
        prefix: Value,
        condition: IntCC,
        slow: Block,
        done: Block,
    ) {
        // For 9..15 bytes, the first and final words cover the slice.
        let flags = MemFlags::trusted().with_endianness(Endianness::Little);
        let low = b.ins().load(types::I64, flags, bytes, 0);
        let end = b.ins().iadd(bytes, length);
        let high = b.ins().load(types::I64, flags, end, -8);
        let overlap = b.ins().irsub_imm(length, 16);
        let shift = b.ins().ishl_imm(overlap, 3);
        let high = b.ins().ushr(high, shift);
        let pair = b.ins().scalar_to_vector(types::I64X2, low);
        let pair = b.ins().insertlane(pair, high, 1);
        let little = MemFlags::new().with_endianness(Endianness::Little);
        let raw = b.ins().bitcast(types::I8X16, little, pair);
        let lookup = self.vector(b);
        let mapped = lookup.translate(b, raw);
        let limit = b.ins().ireduce(types::I8, length);
        let limit = b.ins().splat(types::I8X16, limit);
        let lanes = b
            .func
            .dfg
            .constants
            .insert(ConstantData::from((0u8..16).collect::<Vec<_>>()));
        let lanes = b.ins().vconst(types::I8X16, lanes);
        let active = b.ins().icmp(IntCC::UnsignedLessThan, lanes, limit);
        let zero = b.ins().iconst(types::I8, 0);
        let zero = b.ins().splat(types::I8X16, zero);
        let missing = b.ins().icmp(IntCC::SignedGreaterThanOrEqual, mapped, zero);
        let missing = b.ins().band(missing, active);
        let missing = b.ins().vany_true(missing);
        let ready = b.create_block();
        b.ins().brif(missing, slow, &[], ready, &[]);
        b.switch_to_block(ready);
        let seed = b.ins().splat(types::I8X16, prefix);
        let comparisons = lookup.compare(b, seed, mapped, condition);
        let comparisons = b.ins().band(comparisons, active);
        let counts = b.ins().isub(zero, comparisons);
        let count = sum_byte_counts(b, counts);
        let last_index = b.ins().iadd_imm(length, -1);
        let last_index = b.ins().ireduce(types::I8, last_index);
        let last_index = b.ins().scalar_to_vector(types::I8X16, last_index);
        let final_lane = b.ins().swizzle(mapped, last_index);
        let last = b.ins().extractlane(final_lane, 0);
        b.ins().jump(done, &[count.into(), last.into()]);
    }

    fn scalar_tail(
        &self,
        b: &mut FunctionBuilder<'_>,
        bytes: Value,
        length: Value,
        prefix: Value,
        condition: IntCC,
        slow: Block,
        done: Block,
    ) {
        let test = b.create_block();
        let read = b.create_block();
        let finish = b.create_block();
        b.append_block_param(test, types::I64);
        b.append_block_param(test, types::I8);
        b.append_block_param(test, types::I64);
        b.append_block_param(test, types::I8);
        let zero = b.ins().iconst(types::I64, 0);
        let valid = b.ins().iconst(types::I8, 128);
        b.ins().jump(
            test,
            &[zero.into(), prefix.into(), zero.into(), valid.into()],
        );
        b.switch_to_block(test);
        let offset = b.block_params(test)[0];
        let previous = b.block_params(test)[1];
        let count = b.block_params(test)[2];
        let valid = b.block_params(test)[3];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, offset, length);
        b.ins().brif(more, read, &[], finish, &[]);
        b.switch_to_block(read);
        let ptr = b.ins().iadd(bytes, offset);
        let raw = b.ins().load(types::I8, MemFlags::trusted(), ptr, 0);
        let index = b.ins().iadd_imm(raw, -i64::from(self.base));
        // The lookup covers every possible byte. Missing keys clear the
        // validation bit and make the entire scan take the checked fallback.
        let index = b.ins().uextend(types::I64, index);
        let ptr = b.ins().iadd(self.table, index);
        let mapped = b.ins().load(types::I8, MemFlags::trusted(), ptr, 0);
        let all_valid = b.ins().band(valid, mapped);
        let matching = b.ins().icmp(condition, mapped, previous);
        let matching = b.ins().uextend(types::I64, matching);
        let next_count = b.ins().iadd(count, matching);
        let next = b.ins().iadd_imm(offset, 1);
        b.ins().jump(
            test,
            &[
                next.into(),
                mapped.into(),
                next_count.into(),
                all_valid.into(),
            ],
        );
        b.switch_to_block(finish);
        b.ins()
            .brif(valid, done, &[count.into(), previous.into()], slow, &[]);
    }
}
