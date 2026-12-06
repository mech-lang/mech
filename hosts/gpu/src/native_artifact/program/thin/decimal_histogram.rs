//! Count validated fixed-width decimal rows directly from input bytes.
//! Other layouts use the general U64 decimal histogram.

use super::{Arg, Body, Helper, Result};
use crate::native_artifact::program::thin::HistogramRanks;
use cranelift_codegen::ir::{
    Block, Endianness, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value,
    condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::Module;

const BINS: i64 = 1024;
pub(in crate::native_artifact::program::thin) const COUNTER_BYTES: u32 = BINS as u32 * 4;
const INVALID_BITS: i64 = 0xfff0_f0f0u32 as i32 as i64;

#[derive(Clone, Copy)]
struct Decoder {
    hundreds: Value,
    tens: Value,
    bias: Value,
    ending: Value,
    tail: Value,
}

impl<M: Module> Body<'_, '_, M> {
    pub(super) fn decimal_histogram(
        &mut self,
        text: Arg,
        ranks: Option<HistogramRanks>,
    ) -> Result<Value> {
        let text = self.arg(text);
        let len_slot =
            self.b
                .create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
        let len_out = self.b.ins().stack_addr(types::I64, len_slot, 0);
        let bytes = self.handle(Helper::TextBytes, &[text, len_out])?;
        let len = self.b.ins().stack_load(types::I64, len_slot, 0);

        let heap = if self.decimal_counters.is_none() {
            Some((
                self.c_import("calloc", 2, Some(types::I64))?,
                self.c_import("free", 1, None)?,
            ))
        } else {
            None
        };
        let target = self.module.target_config();
        // Keep decimal multipliers and validation masks in registers across
        // the scan. On some targets an immediate would be rematerialized on
        // every iteration.
        let coefficients = self.static_data(
            [
                100u32,
                10,
                0x0006_0606,
                u32::from_le_bytes(*b"000\n"),
                u32::from_le_bytes(*b"000\r"),
                0x0030_3030,
            ]
            .into_iter()
            .flat_map(u32::to_ne_bytes)
            .collect(),
            4,
        )?;
        let b = &mut self.b;
        let allocate = b.create_block();
        let layout = b.create_block();
        let lf = b.create_block();
        let crlf = b.create_block();
        let finish = b.create_block();
        b.append_block_param(finish, types::I64); // Scratch to release.
        b.append_block_param(finish, types::I64); // Valid histogram, or null.

        let zero = b.ins().iconst(types::I64, 0);
        let enough = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, len, 4);
        // Each processed row consumes at least four bytes, except the optional
        // final three digits. Even if all rows repeat one key, U32 fits.
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, len, i64::from(u32::MAX) * 4);
        let eligible = b.ins().band(enough, fits);
        b.ins()
            .brif(eligible, allocate, &[], finish, &[zero.into(), zero.into()]);

        b.switch_to_block(allocate);
        let counters = if let Some(slot) = self.decimal_counters {
            let counters = b.ins().stack_addr(types::I64, slot, 0);
            if cfg!(target_arch = "aarch64") {
                clear_counters(b, counters, layout);
            } else {
                b.emit_small_memset(target, counters, 0, u64::from(COUNTER_BYTES), 16, MemFlags::trusted());
                b.ins().jump(layout, &[]);
            }
            counters
        } else {
            let width = b.ins().iconst(types::I64, BINS);
            let counter_bytes = b.ins().iconst(types::I64, 4);
            let allocation = b.ins().call(heap.expect("heap counter allocator").0, &[width, counter_bytes]);
            let counters = b.inst_results(allocation)[0];
            b.ins()
                .brif(counters, layout, &[], finish, &[zero.into(), zero.into()]);
            counters
        };

        b.switch_to_block(layout);
        let [hundreds, tens, bias, lf_mask, cr_mask, tail] = [0, 4, 8, 12, 16, 20].map(|offset| {
            b.ins()
                .load(types::I32, MemFlags::new(), coefficients, offset)
        });
        let decoder = Decoder {
            hundreds,
            tens,
            bias,
            ending: lf_mask,
            tail,
        };
        let terminator = b.ins().load(types::I8, MemFlags::new(), bytes, 3);
        let has_cr = b.ins().icmp_imm(IntCC::Equal, terminator, i64::from(b'\r'));
        b.ins().brif(has_cr, crlf, &[], lf, &[]);
        b.switch_to_block(lf);
        accumulate(b, bytes, len, counters, false, decoder, finish);
        b.switch_to_block(crlf);
        let decoder = Decoder {
            ending: cr_mask,
            ..decoder
        };
        accumulate(b, bytes, len, counters, true, decoder, finish);

        b.switch_to_block(finish);
        let release = b.block_params(finish)[0];
        let valid_counters = b.block_params(finish)[1];
        let width = b.ins().iconst(types::I64, BINS);
        let result = if let Some(ranks) = ranks {
            let first = b.ins().iconst(types::I64, ranks.ends.first as i64);
            let last = b.ins().iconst(types::I64, ranks.ends.last as i64);
            let directions =
                i64::from(ranks.count_descending) | (i64::from(ranks.key_descending) << 1);
            let directions = b.ins().iconst(types::I64, directions);
            self.raw(
                Helper::RankedHistogram,
                &[text, valid_counters, width, first, last, directions],
            )?
        } else {
            let estimated_rows = b.ins().ushr_imm(len, 2);
            let estimated_rows = b.ins().iadd_imm(estimated_rows, 1);
            self.raw(
                Helper::DecimalHistogram,
                &[text, valid_counters, width, estimated_rows],
            )?
        };
        if let Some((_, free)) = heap {
            self.b.ins().call(free, &[release]);
        }
        let failed = self.b.ins().icmp_imm(IntCC::Equal, result, 0);
        self.reject(failed, self.failure);
        Ok(result)
    }
}

// The fixed, aligned stack buffer can be cleared with vector stores
// without importing the platform memset routine.
fn clear_counters(b: &mut FunctionBuilder<'_>, counters: Value, done: Block) {
    const STRIDE: i32 = 128;
    const _: () = assert!(COUNTER_BYTES % STRIDE as u32 == 0);
    let start = b.create_block();
    let cursor = b.append_block_param(start, types::I64);
    let limit = b.ins().iadd_imm(counters, i64::from(COUNTER_BYTES));
    let zero = b.ins().iconst(types::I32, 0);
    let zeros = b.ins().splat(types::I32X4, zero);
    b.ins().jump(start, &[counters.into()]);

    b.switch_to_block(start);
    for offset in (0..STRIDE).step_by(16) {
        b.ins().store(MemFlags::trusted(), zeros, cursor, offset);
    }
    let next = b.ins().iadd_imm(cursor, i64::from(STRIDE));
    let more = b.ins().icmp(IntCC::NotEqual, next, limit);
    b.ins().brif(more, start, &[next.into()], done, &[]);
}

fn accumulate(
    b: &mut FunctionBuilder<'_>,
    bytes: Value,
    len: Value,
    counters: Value,
    crlf: bool,
    decoder: Decoder,
    finish: Block,
) {
    let stride = if crlf { 5 } else { 4 };
    let little = MemFlags::new().with_endianness(Endianness::Little);

    let row = b.create_block();
    let exhausted = b.create_block();
    let tail = b.create_block();
    let last = b.create_block();
    let checked = b.create_block();
    for block in [row, exhausted] {
        b.append_block_param(block, types::I64);
        b.append_block_param(block, types::I64);
        b.append_block_param(block, types::I32);
    }
    b.append_block_param(checked, types::I32);
    let (bytes, len, flags) = if crlf {
        (bytes, len, b.ins().iconst(types::I32, 0))
    } else {
        accumulate_lf_blocks(b, bytes, len, counters, decoder)
    };
    let start = [bytes.into(), len.into(), flags.into()];
    let have_row = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, len, stride);
    b.ins().brif(have_row, row, &start, exhausted, &start);

    b.switch_to_block(row);
    let cursor = b.block_params(row)[0];
    let remaining = b.block_params(row)[1];
    let invalid = b.block_params(row)[2];
    let word = b.ins().load(types::I32, little, cursor, 0);
    let flags = record(b, word, decoder.ending, counters, decoder);
    let flags = if crlf {
        let lf = b.ins().load(types::I8, MemFlags::new(), cursor, 4);
        let lf = b.ins().uextend(types::I32, lf);
        let lf = b.ins().bxor_imm(lf, i64::from(b'\n'));
        let lf = b.ins().ishl_imm(lf, 24);
        b.ins().bor(flags, lf)
    } else {
        flags
    };
    let invalid_next = b.ins().bor(invalid, flags);
    let next = b.ins().iadd_imm(cursor, stride);
    let remaining_next = b.ins().iadd_imm(remaining, -stride);
    let next_row = [next.into(), remaining_next.into(), invalid_next.into()];
    let have_next = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining_next, stride);
    b.ins()
        .brif(have_next, row, &next_row, exhausted, &next_row);

    b.switch_to_block(exhausted);
    let cursor = b.block_params(exhausted)[0];
    let remaining = b.block_params(exhausted)[1];
    let invalid = b.block_params(exhausted)[2];
    b.ins()
        .brif(remaining, tail, &[], checked, &[invalid.into()]);

    b.switch_to_block(tail);
    let three_digits = b.ins().icmp_imm(IntCC::Equal, remaining, 3);
    let no_histogram = b.ins().iconst(types::I64, 0);
    b.ins().brif(
        three_digits,
        last,
        &[],
        finish,
        &[counters.into(), no_histogram.into()],
    );

    b.switch_to_block(last);
    let pair = b.ins().load(types::I16, little, cursor, 0);
    let first_two = b.ins().uextend(types::I32, pair);
    let third = b.ins().load(types::I8, MemFlags::new(), cursor, 2);
    let third = b.ins().uextend(types::I32, third);
    let third = b.ins().ishl_imm(third, 16);
    let digits = b.ins().bor(first_two, third);
    let flags = record(b, digits, decoder.tail, counters, decoder);
    let invalid = b.ins().bor(invalid, flags);
    b.ins().jump(checked, &[invalid.into()]);

    b.switch_to_block(checked);
    let invalid = b.block_params(checked)[0];
    let invalid = b.ins().band_imm(invalid, INVALID_BITS);
    let no_histogram = b.ins().iconst(types::I64, 0);
    let valid_counters = b.ins().select(invalid, no_histogram, counters);
    b.ins()
        .jump(finish, &[counters.into(), valid_counters.into()]);
}

fn record(
    b: &mut FunctionBuilder<'_>,
    word: Value,
    expected: Value,
    counters: Value,
    decoder: Decoder,
) -> Value {
    let digits = b.ins().bxor(word, expected);
    let hundreds = b.ins().band_imm(word, 15);
    let tens = b.ins().ushr_imm(word, 8);
    let tens = b.ins().band_imm(tens, 15);
    let ones = b.ins().ushr_imm(word, 16);
    let ones = b.ins().band_imm(ones, 15);
    let hundreds = b.ins().imul(hundreds, decoder.hundreds);
    let tens = b.ins().imul(tens, decoder.tens);
    let prefix = b.ins().iadd(hundreds, tens);
    let id = b.ins().iadd(prefix, ones);
    // A failed row can contribute only to scratch. Mask before indexing so
    // even non-decimal bytes stay in bounds, then discard an invalid scan.
    let id = b.ins().band_imm(id, BINS - 1);
    increment_bin(b, counters, id);

    // On a valid row the high nibble of every digit and the entire separator
    // are zero. Adding six per digit exposes nibbles ten through fifteen.
    let biased = b.ins().iadd(digits, decoder.bias);
    b.ins().bor(digits, biased)
}

/// Decode and validate four complete LF records together. The scalar scan
/// handles the remainder and the optional unterminated final record.
fn accumulate_lf_blocks(
    b: &mut FunctionBuilder<'_>,
    bytes: Value,
    len: Value,
    counters: Value,
    decoder: Decoder,
) -> (Value, Value, Value) {
    const BLOCK_BYTES: i64 = 16;
    let prepare = b.create_block();
    let block = b.create_block();
    let reduce = b.create_block();
    let tail = b.create_block();
    for target in [block, tail] {
        b.append_block_param(target, types::I64);
        b.append_block_param(target, types::I64);
    }
    b.append_block_param(block, types::I32X4);
    b.append_block_param(tail, types::I32);
    let zero = b.ins().iconst(types::I32, 0);
    // Keep the scalar path for short streams, where setting up packed
    // coefficients would cost more than the saved record work.
    let packed = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, len, 64);
    b.ins().brif(
        packed,
        prepare,
        &[],
        tail,
        &[bytes.into(), len.into(), zero.into()],
    );

    b.switch_to_block(prepare);
    let splat = |b: &mut FunctionBuilder<'_>, word| {
        let scalar = b.ins().iconst(types::I32, word);
        b.ins().splat(types::I32X4, scalar)
    };
    let digit_mask = splat(b, 0x000f_0f0f);
    let pair_weights = splat(b, 0x0a01);
    let byte_mask = splat(b, 0xff);
    let bin_mask = splat(b, BINS - 1);
    let ending = b.ins().splat(types::I32X4, decoder.ending);
    let bias = b.ins().splat(types::I32X4, decoder.bias);
    let tens = b.ins().splat(types::I32X4, decoder.tens);
    let zero_vector = b.ins().splat(types::I32X4, zero);
    b.ins()
        .jump(block, &[bytes.into(), len.into(), zero_vector.into()]);

    b.switch_to_block(block);
    let cursor = b.block_params(block)[0];
    let remaining = b.block_params(block)[1];
    let invalid = b.block_params(block)[2];
    let little = MemFlags::new().with_endianness(Endianness::Little);
    let words = b.ins().load(types::I32X4, little, cursor, 0);
    let digits = b.ins().band(words, digit_mask);
    let pairs = b.ins().imul(digits, pair_weights);
    let pairs = b.ins().ushr_imm(pairs, 8);
    // For digits a + (b << 8) + (c << 16), the second byte of the
    // multiplication is 10*a + b. Even invalid nibbles cannot overflow it.
    let pairs = b.ins().band(pairs, byte_mask);
    let ones = b.ins().ushr_imm(digits, 16);
    let prefixes = b.ins().imul(pairs, tens);
    let ids = b.ins().iadd(prefixes, ones);
    let ids = b.ins().band(ids, bin_mask);
    for lane in 0..4 {
        let id = b.ins().extractlane(ids, lane);
        increment_bin(b, counters, id);
    }

    let digits = b.ins().bxor(words, ending);
    let biased = b.ins().iadd(digits, bias);
    let flags = b.ins().bor(digits, biased);
    let invalid = b.ins().bor(invalid, flags);
    let next = b.ins().iadd_imm(cursor, BLOCK_BYTES);
    let remaining = b.ins().iadd_imm(remaining, -BLOCK_BYTES);
    let have_block = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, BLOCK_BYTES);
    b.ins().brif(
        have_block,
        block,
        &[next.into(), remaining.into(), invalid.into()],
        reduce,
        &[],
    );

    b.switch_to_block(reduce);
    let mask = splat(b, INVALID_BITS);
    let invalid = b.ins().band(invalid, mask);
    let failed = b.ins().vany_true(invalid);
    let mask = b.ins().iconst(types::I32, INVALID_BITS);
    let invalid = b.ins().select(failed, mask, zero);
    b.ins()
        .jump(tail, &[next.into(), remaining.into(), invalid.into()]);

    b.switch_to_block(tail);
    let tail = b.block_params(tail);
    (tail[0], tail[1], tail[2])
}

fn increment_bin(b: &mut FunctionBuilder<'_>, counters: Value, id: Value) {
    let id = b.ins().uextend(types::I64, id);
    let offset = b.ins().ishl_imm(id, 2);
    let address = b.ins().iadd(counters, offset);
    let count = b.ins().load(types::I32, MemFlags::new(), address, 0);
    let next = b.ins().iadd_imm(count, 1);
    b.ins().store(MemFlags::new(), next, address, 0);
}
