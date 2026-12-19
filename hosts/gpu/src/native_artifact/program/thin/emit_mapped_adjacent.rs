use super::range::{ADJACENT_POSITION_LIMIT, adjacent_condition};
use super::{Body, Result};
use crate::native_artifact::program::thin::{
    AdjacentByteLookup, AdjacentByteTable, Arg, Helper,
};
use cranelift_codegen::ir::{
    Block, ConstantData, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value,
    condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::Module;
use mech_engine::resident::collection_reductions::WordComparison;

#[path = "emit_byte_window.rs"]
mod window;

impl Body<'_, '_> {
    pub(super) fn mapped_adjacent(
        &mut self,
        text: Arg,
        map: &[(Box<str>, u64)],
        table: &AdjacentByteTable,
        comparison: WordComparison,
    ) -> Result<Value> {
        let handle = self.arg(text);
        let len_slot =
            self.b
                .create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
        let len_out = self.b.ins().stack_addr(types::I64, len_slot, 0);
        let bytes = self.handle(Helper::TextBytes, &[handle, len_out])?;
        let len = self.b.ins().stack_load(types::I64, len_slot, 0);
        let slow = self.b.create_block();
        let done = self.b.create_block();
        for _ in 0..3 {
            self.b.append_block_param(done, types::I64);
        }

        let [extent, count, last] =
            self.scan_mapped_adjacent(bytes, len, table, comparison, slow)?;
        self.b
            .ins()
            .jump(done, &[extent.into(), count.into(), last.into()]);

        // The checked map has a single mapped prefix and excludes CR and
        // LF as keys. Carry its previous value across line endings, just
        // as in the borrowed entry, without allocating an intermediate row.
        self.b.switch_to_block(slow);
        let missing = self.b.create_block();
        self.b.set_cold_block(missing);
        let [length, count, last] =
            self.scan_joined_adjacent([bytes, len], map, table, comparison, missing)?;
        self.b
            .ins()
            .jump(done, &[length.into(), count.into(), last.into()]);

        self.b.switch_to_block(missing);
        self.raw(Helper::MissingMapKey, &[handle])?;
        self.b.ins().jump(self.failure, &[]);

        self.b.switch_to_block(done);
        let results = self.b.block_params(done).to_vec();
        self.array(&results).map(|(address, _)| address)
    }

    pub(super) fn scan_mapped_adjacent(
        &mut self,
        bytes: Value,
        len: Value,
        table: &AdjacentByteTable,
        comparison: WordComparison,
        slow: Block,
    ) -> Result<[Value; 3]> {
        let length = trim_line_ending(&mut self.b, bytes, len);
        let extent = self.b.ins().iadd_imm(length, 1);
        let beyond_limit = self.b.ins().icmp_imm(
            IntCC::UnsignedGreaterThan,
            extent,
            ADJACENT_POSITION_LIMIT as i64,
        );
        let scan = self.b.create_block();
        self.b.ins().brif(beyond_limit, slow, &[], scan, &[]);
        self.b.switch_to_block(scan);
        let condition = adjacent_condition(comparison);
        let prefix = self.b.ins().iconst(types::I8, i64::from(table.previous));
        let (count, last) = match &table.lookup {
            AdjacentByteLookup::Window { base, words, upper } => {
                // The scalar scan indexes the entire byte domain. Packed
                // lookups use the leading window of the same lookup table.
                let mut values = vec![0; usize::from(u8::MAX) + 1];
                values[..words.len()].copy_from_slice(words);
                let table = self.static_data(values, 16)?;
                window::ByteWindow { base: *base, table, upper: *upper }
                    .scan(&mut self.b, bytes, length, prefix, condition, slow)
            }
            AdjacentByteLookup::Hashed { shift, keys, words } => {
                let keys = self.static_data(keys.to_vec(), 16)?;
                let words = self.static_data(words.to_vec(), 16)?;
                PackedMap { keys, words, shift: *shift }
                    .scan(&mut self.b, bytes, length, prefix, condition, slow)
            }
        };
        Ok([extent, count, last])
    }

    /// The map admits only single ASCII keys and a mapped one-byte prefix.
    /// Skip line endings and count across line boundaries in the same scan.
    pub(super) fn scan_joined_adjacent(
        &mut self,
        [bytes, length]: [Value; 2],
        map: &[(Box<str>, u64)],
        table: &AdjacentByteTable,
        comparison: WordComparison,
        missing_key: Block,
    ) -> Result<[Value; 3]> {
        const LF: u16 = 256;
        const CR: u16 = 257;
        let mut lookup = [u16::MAX; 256];
        lookup[usize::from(b'\n')] = LF;
        lookup[usize::from(b'\r')] = CR;
        for (key, value) in map {
            lookup[usize::from(key.as_bytes()[0])] = *value as u16;
        }
        let lookup = self.static_data(
            lookup.into_iter().flat_map(u16::to_ne_bytes).collect(),
            2,
        )?;
        let previous = match &table.lookup {
            AdjacentByteLookup::Window { .. } => table.previous & 127,
            AdjacentByteLookup::Hashed { .. } => table.previous,
        };
        let b = &mut self.b;
        let header = b.create_block();
        let read = b.create_block();
        let compare = b.create_block();
        let separator = b.create_block();
        let skip_lf = b.create_block();
        let check_cr = b.create_block();
        let after_cr = b.create_block();
        let done = b.create_block();
        for kind in [types::I64, types::I64, types::I64, types::I8] {
            b.append_block_param(header, kind);
        }
        let zero = b.ins().iconst(types::I64, 0);
        let one = b.ins().iconst(types::I64, 1);
        let seed = b.ins().iconst(types::I8, i64::from(previous));
        b.ins().jump(header, &[zero.into(), one.into(), zero.into(), seed.into()]);

        b.switch_to_block(header);
        let [offset, extent, count, previous] = b.block_params(header).try_into().unwrap();
        let more = b.ins().icmp(IntCC::UnsignedLessThan, offset, length);
        b.ins().brif(more, read, &[], done, &[]);

        b.switch_to_block(read);
        let address = b.ins().iadd(bytes, offset);
        let key = b.ins().load(types::I8, MemFlags::trusted(), address, 0);
        let index = b.ins().uextend(types::I64, key);
        let index = b.ins().ishl_imm(index, 1);
        let address = b.ins().iadd(lookup, index);
        let mapped = b.ins().load(types::I16, MemFlags::trusted(), address, 0);
        let next = b.ins().iadd_imm(offset, 1);
        let valid = b.ins().icmp_imm(IntCC::UnsignedLessThan, mapped, i64::from(LF));
        b.ins().brif(valid, compare, &[], separator, &[]);

        b.switch_to_block(compare);
        let current = b.ins().ireduce(types::I8, mapped);
        let matched = b.ins().icmp(adjacent_condition(comparison), current, previous);
        let matched = b.ins().uextend(types::I64, matched);
        let count_next = b.ins().iadd(count, matched);
        let extent_next = b.ins().iadd_imm(extent, 1);
        b.ins().jump(
            header,
            &[next.into(), extent_next.into(), count_next.into(), current.into()],
        );

        b.switch_to_block(separator);
        let is_lf = b.ins().icmp_imm(IntCC::Equal, mapped, i64::from(LF));
        b.ins().brif(is_lf, skip_lf, &[], check_cr, &[]);

        b.switch_to_block(skip_lf);
        b.ins().jump(
            header,
            &[next.into(), extent.into(), count.into(), previous.into()],
        );

        b.switch_to_block(check_cr);
        let is_cr = b.ins().icmp_imm(IntCC::Equal, mapped, i64::from(CR));
        let has_next = b.ins().icmp(IntCC::UnsignedLessThan, next, length);
        let can_skip = b.ins().band(is_cr, has_next);
        b.ins().brif(can_skip, after_cr, &[], missing_key, &[]);

        b.switch_to_block(after_cr);
        let address = b.ins().iadd(bytes, next);
        let next_byte = b.ins().load(types::I8, MemFlags::trusted(), address, 0);
        let is_crlf = b.ins().icmp_imm(IntCC::Equal, next_byte, i64::from(b'\n'));
        let past_line = b.ins().iadd_imm(next, 1);
        b.ins().brif(
            is_crlf,
            header,
            &[past_line.into(), extent.into(), count.into(), previous.into()],
            missing_key,
            &[],
        );

        b.switch_to_block(done);
        let last = b.ins().uextend(types::I64, previous);
        // Validate the entire projection before checking its index bound.
        // A missing key takes precedence over an oversized result.
        let outside = b.ins().icmp_imm(
            IntCC::UnsignedGreaterThan,
            extent,
            ADJACENT_POSITION_LIMIT as i64,
        );
        self.reject(outside, self.failure);
        Ok([extent, count, last])
    }
}

/// Remove a single terminal LF or CRLF, leaving interior separators in the
/// buffer for the caller to detect. Every load stays within the original text.
fn trim_line_ending(b: &mut FunctionBuilder<'_>, bytes: Value, length: Value) -> Value {
    let final_byte = b.create_block();
    let lf = b.create_block();
    let preceding = b.create_block();
    let done = b.create_block();
    b.append_block_param(done, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().brif(length, final_byte, &[], done, &[zero.into()]);

    b.switch_to_block(final_byte);
    let end = b.ins().iadd(bytes, length);
    let last = b.ins().load(types::I8, MemFlags::trusted(), end, -1);
    let ends_lf = b.ins().icmp_imm(IntCC::Equal, last, i64::from(b'\n'));
    b.ins().brif(ends_lf, lf, &[], done, &[length.into()]);

    b.switch_to_block(lf);
    let without_lf = b.ins().iadd_imm(length, -1);
    b.ins()
        .brif(without_lf, preceding, &[], done, &[zero.into()]);

    b.switch_to_block(preceding);
    let penultimate = b.ins().load(types::I8, MemFlags::trusted(), end, -2);
    let ends_cr = b
        .ins()
        .icmp_imm(IntCC::Equal, penultimate, i64::from(b'\r'));
    let ends_cr = b.ins().uextend(types::I64, ends_cr);
    let trimmed = b.ins().isub(without_lf, ends_cr);
    b.ins().jump(done, &[trimmed.into()]);

    b.switch_to_block(done);
    b.block_params(done)[0]
}

struct PackedMap {
    keys: Value,
    words: Value,
    shift: u8,
}

impl PackedMap {
    fn scan(
        &self,
        b: &mut FunctionBuilder<'_>,
        bytes: Value,
        length: Value,
        prefix: Value,
        condition: IntCC,
        slow: Block,
    ) -> (Value, Value) {
        let chunk = b.create_block();
        let begin = b.create_block();
        let vector = b.create_block();
        let sum_chunk = b.create_block();
        let tail = b.create_block();
        let scalar = b.create_block();
        let scalar_count = b.create_block();
        let done = b.create_block();
        for block in [chunk, vector] {
            b.append_block_param(block, types::I64);
            b.append_block_param(block, types::I8X16);
        }
        b.append_block_param(chunk, types::I64);
        b.append_block_param(vector, types::I8X16);
        b.append_block_param(vector, types::I8X16);
        b.append_block_param(tail, types::I64);
        b.append_block_param(tail, types::I8);
        b.append_block_param(tail, types::I64);

        let aligned_length = b.ins().band_imm(length, !15);
        let zero = b.ins().iconst(types::I64, 0);
        let scalar_only = b.ins().icmp_imm(IntCC::Equal, aligned_length, 0);
        let packed = b.create_block();
        b.ins().brif(
            scalar_only,
            tail,
            &[zero.into(), prefix.into(), zero.into()],
            packed,
            &[],
        );

        b.switch_to_block(packed);
        let vector_keys = b
            .ins()
            .load(types::I8X16, MemFlags::trusted(), self.keys, 0);
        let vector_words = b
            .ins()
            .load(types::I8X16, MemFlags::trusted(), self.words, 0);
        let low_nibble = b.ins().iconst(types::I8, 15);
        let low_nibbles = b.ins().splat(types::I8X16, low_nibble);
        let zero_lane = b.ins().iconst(types::I8, 0);
        let zero_lanes = b.ins().splat(types::I8X16, zero_lane);
        let seed = b.ins().splat(types::I8X16, prefix);
        let shift = b
            .func
            .dfg
            .immediates
            .push(ConstantData::from((15u8..31).collect::<Vec<_>>()));
        b.ins()
            .jump(chunk, &[zero.into(), seed.into(), zero.into()]);

        b.switch_to_block(chunk);
        let first = b.block_params(chunk)[0];
        let previous = b.block_params(chunk)[1];
        let prior_count = b.block_params(chunk)[2];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, first, aligned_length);
        let last = b.ins().extractlane(previous, 15);
        b.ins().brif(
            more,
            begin,
            &[],
            tail,
            &[first.into(), last.into(), prior_count.into()],
        );

        b.switch_to_block(begin);
        // Each u8 accumulator sees at most 255 vectors before widening.
        let chunk_limit = b.ins().iadd_imm(first, 255 * 16);
        let limit = b.ins().umin(aligned_length, chunk_limit);
        b.ins().jump(
            vector,
            &[
                first.into(),
                previous.into(),
                zero_lanes.into(),
                zero_lanes.into(),
            ],
        );

        b.switch_to_block(vector);
        let offset = b.block_params(vector)[0];
        let previous = b.block_params(vector)[1];
        let counts = b.block_params(vector)[2];
        let mismatches = b.block_params(vector)[3];
        let address = b.ins().iadd(bytes, offset);
        let keys = b
            .ins()
            .load(types::I8X16, MemFlags::new().with_notrap(), address, 0);
        let shifted = if self.shift == 0 {
            keys
        } else {
            b.ins().ushr_imm(keys, i64::from(self.shift))
        };
        let indices = b.ins().band(shifted, low_nibbles);
        let expected = b.ins().swizzle(vector_keys, indices);
        let different = b.ins().bxor(keys, expected);
        let mismatches = b.ins().bor(mismatches, different);
        let mapped = b.ins().swizzle(vector_words, indices);
        let predecessor = b.ins().shuffle(previous, mapped, shift);
        let matches = b.ins().icmp(condition, mapped, predecessor);
        let counts = b.ins().isub(counts, matches);
        let next = b.ins().iadd_imm(offset, 16);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, limit);
        b.ins().brif(
            more,
            vector,
            &[next.into(), mapped.into(), counts.into(), mismatches.into()],
            sum_chunk,
            &[],
        );

        b.switch_to_block(sum_chunk);
        let invalid = b.ins().vany_true(mismatches);
        let valid_chunk = b.create_block();
        b.ins().brif(invalid, slow, &[], valid_chunk, &[]);
        b.switch_to_block(valid_chunk);
        let sum = sum_byte_counts(b, counts);
        let count = b.ins().iadd(prior_count, sum);
        b.ins()
            .jump(chunk, &[next.into(), mapped.into(), count.into()]);

        b.switch_to_block(tail);
        let offset = b.block_params(tail)[0];
        let previous = b.block_params(tail)[1];
        let count = b.block_params(tail)[2];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, offset, length);
        b.ins().brif(more, scalar, &[], done, &[]);

        b.switch_to_block(scalar);
        let address = b.ins().iadd(bytes, offset);
        let key = b.ins().load(types::I8, MemFlags::trusted(), address, 0);
        let shifted = if self.shift == 0 {
            key
        } else {
            b.ins().ushr_imm(key, i64::from(self.shift))
        };
        let index = b.ins().band_imm(shifted, 15);
        let index = b.ins().uextend(types::I64, index);
        let address = b.ins().iadd(self.keys, index);
        let expected = b.ins().load(types::I8, MemFlags::trusted(), address, 0);
        let valid = b.ins().icmp(IntCC::Equal, key, expected);
        b.ins().brif(valid, scalar_count, &[], slow, &[]);

        b.switch_to_block(scalar_count);
        let address = b.ins().iadd(self.words, index);
        let current = b.ins().load(types::I8, MemFlags::trusted(), address, 0);
        let matches = b.ins().icmp(condition, current, previous);
        let matches = b.ins().uextend(types::I64, matches);
        let count_next = b.ins().iadd(count, matches);
        let next = b.ins().iadd_imm(offset, 1);
        b.ins()
            .jump(tail, &[next.into(), current.into(), count_next.into()]);

        b.switch_to_block(done);
        (count, b.ins().uextend(types::I64, previous))
    }
}

fn sum_byte_counts(b: &mut FunctionBuilder<'_>, counts: Value) -> Value {
    let low = b.ins().uwiden_low(counts);
    let high = b.ins().uwiden_high(counts);
    let sum = b.ins().iadd_pairwise(low, high);
    let sum = b.ins().iadd_pairwise(sum, sum);
    let sum = b.ins().iadd_pairwise(sum, sum);
    let sum = b.ins().iadd_pairwise(sum, sum);
    let sum = b.ins().extractlane(sum, 0);
    b.ins().uextend(types::I64, sum)
}
