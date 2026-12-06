//! Validate and compact complete ASCII blocks from a joined text span.
use super::emit_period_search::MAX_PACKED_PERIOD_WIDTH;
use super::{Flow, IntCC, Result, types};
use cranelift_codegen::ir::{Endianness, InstBuilder, MemFlags, Value};
use cranelift_frontend::FunctionBuilder;

pub(super) const BYTE_MASK_WEIGHTS: [u8; 16] =
    [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];

/// Collect each group's eight boolean lanes into one byte.
pub(super) fn byte_mask_lanes(b: &mut FunctionBuilder<'_>, lanes: Value, weights: Value) -> Value {
    let bits = b.ins().band(lanes, weights);
    let pairs = b.ins().iadd_pairwise(bits, bits);
    let quads = b.ins().iadd_pairwise(pairs, pairs);
    b.ins().iadd_pairwise(quads, quads)
}

pub(super) struct ByteTables {
    pub(super) shift: u8,
    pub(super) keys: [u8; 16],
    pub(super) values: [u8; 16],
}

impl ByteTables {
    pub(super) fn new(palette: &[u8; 256], delimiters: &[u8]) -> Option<Self> {
        (0..=4).find_map(|shift| {
            let mut used = 0u16;
            let mut keys = [0; 16];
            let mut values = [0; 16];
            // An unoccupied cell must never agree with its own index.
            keys[0] = 1 << shift;
            for (byte, &value) in palette.iter().enumerate() {
                let byte = byte as u8;
                if value == 0 && !delimiters.contains(&byte) {
                    continue;
                }
                let index = usize::from((byte >> shift) & 15);
                let bit = 1 << index;
                if used & bit != 0 {
                    return None;
                }
                used |= bit;
                keys[index] = byte;
                values[index] = value;
            }
            Some(Self {
                shift,
                keys,
                values,
            })
        })
    }
}

/// An indexed 8-byte permutation followed by its kept length, aligned for
/// a single vector load. Only the initialized prefix advances the output.
fn permutations() -> Vec<u8> {
    (0..256u16)
        .flat_map(|keep| {
            let mut entry = [u8::MAX; 16];
            let mut used = 0;
            for lane in 0..8 {
                if keep & (1 << lane) != 0 {
                    entry[used] = lane;
                    used += 1;
                }
            }
            entry[8] = used as u8;
            entry
        })
        .collect()
}

impl Flow<'_, '_, '_> {
    pub(super) fn packed_join_prefix(
        &mut self,
        text: Value,
        first: Value,
        length: Value,
        output: Value,
        palette: &[u8; 256],
    ) -> Result<(Value, Value)> {
        let zero = self.iconst(0);
        let Some(tables) =
            ByteTables::new(palette, b"\r\n").filter(|_| cfg!(target_arch = "aarch64"))
        else {
            return Ok((first, zero));
        };
        let b = &mut self.body.b;
        let setup = b.create_block();
        let scan = b.create_block();
        let copy = b.create_block();
        let done = b.create_block();
        for block in [scan, done] {
            b.append_block_param(block, types::I64);
            b.append_block_param(block, types::I64);
        }
        // The overlapping second load checks the successor of each CR byte.
        // Leave one to sixteen bytes for the original scalar continuation.
        let after_one_vector = b.ins().iadd_imm(length, -17);
        let eligible = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            after_one_vector,
            i64::from(MAX_PACKED_PERIOD_WIDTH - 17),
        );
        b.ins()
            .brif(eligible, setup, &[], done, &[first.into(), zero.into()]);

        self.body.b.switch_to_block(setup);
        let source = self
            .body
            .static_data(tables.keys.into_iter().chain(tables.values).collect(), 16)?;
        let pack = self.body.static_data(permutations(), 16)?;
        let weights = self.body.static_data(BYTE_MASK_WEIGHTS.to_vec(), 16)?;
        let b = &mut self.body.b;
        let memory = MemFlags::new().with_notrap();
        let keys = b.ins().load(types::I8X16, MemFlags::trusted(), source, 0);
        let masks = b.ins().load(types::I8X16, MemFlags::trusted(), source, 16);
        let weights = b.ins().load(types::I8X16, MemFlags::trusted(), weights, 0);
        let splat_byte = |b: &mut cranelift_frontend::FunctionBuilder<'_>, byte| {
            let value = b.ins().iconst(types::I8, byte);
            b.ins().splat(types::I8X16, value)
        };
        let cr = splat_byte(b, i64::from(b'\r'));
        let lf = splat_byte(b, i64::from(b'\n'));
        let nibble = splat_byte(b, 15);
        let eight = splat_byte(b, 8);
        let zero_lanes = splat_byte(b, 0);
        let last_complete = b.ins().iadd_imm(length, -1);
        let last_complete = b.ins().band_imm(last_complete, !15);
        let last_complete = b.ins().iadd(first, last_complete);
        b.ins().jump(scan, &[first.into(), zero.into()]);

        b.switch_to_block(scan);
        let cursor = b.block_params(scan)[0];
        let written = b.block_params(scan)[1];
        let address = b.ins().iadd(text, cursor);
        let raw = b.ins().load(types::I8X16, memory, address, 0);
        let following = b.ins().load(types::I8X16, memory, address, 1);
        let shifted = if tables.shift == 0 {
            raw
        } else {
            b.ins().ushr_imm(raw, i64::from(tables.shift))
        };
        let lookup = b.ins().band(shifted, nibble);
        let present = b.ins().swizzle(keys, lookup);
        let outside_palette = b.ins().bxor(raw, present);
        let carriage = b.ins().icmp(IntCC::Equal, raw, cr);
        let not_followed_by_lf = b.ins().icmp(IntCC::NotEqual, following, lf);
        let outside_line = b.ins().band(carriage, not_followed_by_lf);
        let invalid = b.ins().bor(outside_palette, outside_line);
        let invalid = b.ins().vany_true(invalid);
        // Keep the valid prefix and re-enter the scalar path at the exact
        // original byte. It reports any invalid key or line ending normally.
        b.ins()
            .brif(invalid, done, &[cursor.into(), written.into()], copy, &[]);

        b.switch_to_block(copy);
        let mapped = b.ins().swizzle(masks, lookup);
        let keep = b.ins().icmp(IntCC::NotEqual, mapped, zero_lanes);
        let octets = byte_mask_lanes(b, keep, weights);
        let a = b.ins().extractlane(octets, 0);
        let c = b.ins().extractlane(octets, 1);
        let mut slot = |mask| {
            let index = b.ins().uextend(types::I64, mask);
            let offset = b.ins().ishl_imm(index, 4);
            b.ins().iadd(pack, offset)
        };
        let a = slot(a);
        let c = slot(c);
        let a_order = b.ins().load(types::I8X16, MemFlags::trusted(), a, 0);
        let c_order = b.ins().load(types::I8X16, MemFlags::trusted(), c, 0);
        let c_order = b.ins().iadd(c_order, eight);
        let a_packed = b.ins().swizzle(mapped, a_order);
        let c_packed = b.ins().swizzle(mapped, c_order);
        let little = MemFlags::new().with_endianness(Endianness::Little);
        let a_packed = b.ins().bitcast(types::I64X2, little, a_packed);
        let c_packed = b.ins().bitcast(types::I64X2, little, c_packed);
        let a_low = b.ins().extractlane(a_packed, 0);
        let c_low = b.ins().extractlane(c_packed, 0);
        let a_length = b.ins().uload8(types::I64, memory, a, 8);
        let c_length = b.ins().uload8(types::I64, memory, c, 8);
        let dest = b.ins().iadd(output, written);
        let second = b.ins().iadd(dest, a_length);
        // The prefix contains at most one output per input byte. Both fixed
        // stores end at or before this input block's original end.
        b.ins().store(memory, a_low, dest, 0);
        b.ins().store(memory, c_low, second, 0);
        let written = b.ins().iadd(written, a_length);
        let written = b.ins().iadd(written, c_length);
        let cursor = b.ins().iadd_imm(cursor, 16);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, cursor, last_complete);
        b.ins().brif(
            more,
            scan,
            &[cursor.into(), written.into()],
            done,
            &[cursor.into(), written.into()],
        );

        b.switch_to_block(done);
        let params = b.block_params(done);
        Ok((params[0], params[1]))
    }
}
