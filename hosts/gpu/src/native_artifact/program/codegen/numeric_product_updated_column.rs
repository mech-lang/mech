//! Transposed ordered contraction of a matrix as its rank updates are stored.
use super::super::numeric_product_epilogues::{CompactProductCell, require_finite_mask};
use super::{address, outer_updates::Update};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{Block, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};

struct UpdatedColumn<'a> {
    input: Value,
    updated: Value,
    right: Value,
    output: Value,
    rows: usize,
    pitch: i64,
    updates: &'a [Update],
    nonnegative_factors: bool,
}

impl UpdatedColumn<'_> {
    fn tile(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        packs: usize,
        vector: bool,
        epilogue: &CompactProductCell<'_>,
    ) {
        let flags = MemFlags::new();
        let kind = if vector { types::F64X2 } else { types::F64 };
        let broadcast = |b: &mut FunctionBuilder<'_>, scalar| {
            if vector {
                b.ins().splat(kind, scalar)
            } else {
                scalar
            }
        };
        let zero = b.ins().f64const(0.0);
        let zero = broadcast(b, zero);
        let factors: Vec<Vec<_>> = self
            .updates
            .iter()
            .map(|update| {
                let start = address(b, update.right, column);
                (0..packs)
                    .map(|pack| b.ins().load(kind, flags, start, (pack * 16) as i32))
                    .collect()
            })
            .collect();
        let input = address(b, self.input, column);
        let updated = address(b, self.updated, column);
        let row = b.create_block();
        let done = b.create_block();
        for _ in 0..3 {
            b.append_block_param(row, types::I64);
        }
        for _ in 0..packs {
            b.append_block_param(row, kind);
            b.append_block_param(done, kind);
        }
        let first = b.ins().iconst(types::I64, 0);
        let state: Vec<_> = [input, updated, first]
            .into_iter()
            .chain(std::iter::repeat_n(zero, packs))
            .map(Into::into)
            .collect();
        b.ins().jump(row, &state);
        b.switch_to_block(row);
        let state = b.block_params(row).to_vec();
        let [input, updated, k] = <[Value; 3]>::try_from(&state[..3]).unwrap();
        let sums = &state[3..];
        let scaled_index = b.ins().ishl_imm(k, 3);
        let indexed = vector && self.nonnegative_factors && cfg!(target_arch = "aarch64");
        if indexed {
            b.func.aarch64_indexed_product_loads = true;
        }
        // The admitted even extent makes both row coefficients readable.
        // Keep their two lanes together, then feed the existing ordered
        // accumulator with the earlier row followed by the later row.
        let rows_per_iteration = if indexed && self.rows.is_multiple_of(2) { 2 } else { 1 };
        let coefficient_kind = if rows_per_iteration == 2 { types::F64X2 } else { types::F64 };
        let left: Vec<_> = self
            .updates
            .iter()
            .map(|update| {
                let cell = b.ins().iadd(update.left, scaled_index);
                let factor = b.ins().load(coefficient_kind, flags, cell, 0);
                if indexed {
                    b.func.preserve_value_placement(factor);
                }
                factor
            })
            .collect();
        let right = b.ins().iadd(self.right, scaled_index);
        let right = b.ins().load(coefficient_kind, flags, right, 0);
        if indexed {
            b.func.preserve_value_placement(right);
        }
        let row_factor = |b: &mut FunctionBuilder<'_>, value, lane| {
            let scalar = if rows_per_iteration == 2 {
                b.ins().extractlane(value, lane as u8)
            } else {
                value
            };
            broadcast(b, scalar)
        };
        let seed = (!self.nonnegative_factors).then_some(zero);
        let mut next_sums = sums.to_vec();
        for lane in 0..rows_per_iteration {
            let left: Vec<_> = left.iter().map(|&value| row_factor(b, value, lane)).collect();
            let right = row_factor(b, right, lane);
            let offset = (lane * self.pitch as usize) as i32;
            let sums = &next_sums;
            let transform = |b: &mut FunctionBuilder<'_>, mut value, pack| {
                for (update, (left, factors)) in self.updates.iter().zip(left.iter().zip(&factors)) {
                    // The factor guard excludes NaNs and negative signs. The
                    // multiply can place the scalar on the indexed right operand
                    // while the update retains its original operand order.
                    let (left, right) = if indexed { (factors[pack], *left) } else { (*left, factors[pack]) };
                    value = update.apply(b, value, left, right, seed);
                }
                value
            };
            let accumulate = |b: &mut FunctionBuilder<'_>, value, sum| {
                let term = f64_arithmetic(b, F64Mul, value, right);
                let next = f64_arithmetic(b, F64Add, sum, term);
                b.func.preserve_value_placement(next);
                next
            };
            let mut completed = Vec::with_capacity(packs);
            let paired = if vector { packs / 2 } else { 0 };
            for group in 0..paired {
                let offset = offset + (group * 32) as i32;
                let (first, second) = b.ins().load_f64x2_pair(kind, flags, input, offset);
                let first = transform(b, first, group * 2);
                let second = transform(b, second, group * 2 + 1);
                b.ins()
                    .store_f64x2_pair(flags, first, second, updated, offset);
                completed.push(accumulate(b, first, sums[group * 2]));
                completed.push(accumulate(b, second, sums[group * 2 + 1]));
            }
            for (pack, &sum) in sums.iter().enumerate().skip(paired * 2) {
                let offset = offset + (pack * 16) as i32;
                let base = b.ins().load(kind, flags, input, offset);
                let value = transform(b, base, pack);
                b.ins().store(flags, value, updated, offset);
                completed.push(accumulate(b, value, sum));
            }
            next_sums = completed;
        }
        let rows_per_iteration = rows_per_iteration as i64;
        let k = b.ins().iadd_imm(k, rows_per_iteration);
        let input = b.ins().iadd_imm(input, self.pitch * rows_per_iteration);
        let updated = b.ins().iadd_imm(updated, self.pitch * rows_per_iteration);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, k, self.rows as i64);
        let next: Vec<_> = [input, updated, k]
            .into_iter()
            .chain(next_sums.iter().copied())
            .map(Into::into)
            .collect();
        let sums: Vec<_> = next_sums.into_iter().map(Into::into).collect();
        b.ins().brif(more, row, &next, done, &sums);
        b.switch_to_block(done);

        let destination = address(b, self.output, column);
        let sums = b.block_params(done).to_vec();
        for (pack, sum) in sums.into_iter().enumerate() {
            let index = b.ins().iadd_imm(column, (pack * 2) as i64);
            let value = epilogue.apply_products(b, &[sum], index, vector);
            b.ins().store(flags, value, destination, (pack * 16) as i32);
        }
    }
}

/// Each admitted column accumulates the freshly updated cells in row order.
/// The same rounded cells remain available to the following forward product.
pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    [input, updated, right, output]: [Value; 4],
    [rows, columns]: [usize; 2],
    updates: &[Update],
    nonnegative_factors: bool,
    epilogue: &CompactProductCell<'_>,
) {
    let kernel = UpdatedColumn {
        input,
        updated,
        right,
        output,
        rows,
        pitch: (columns * 8) as i64,
        updates,
        nonnegative_factors,
    };
    // Reserve vector registers for the immutable column factors and the
    // ordered accumulator of each pack, plus space for one pair's updates.
    let packs_per_tile = (12 / (updates.len() + 1)).max(1);
    let pairs = columns / 2;
    let full = pairs / packs_per_tile;
    if full > 0 {
        let head = b.create_block();
        let done = b.create_block();
        let column = b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(head, &[zero.into()]);
        b.switch_to_block(head);
        kernel.tile(b, column, packs_per_tile, true, epilogue);
        let next = b.ins().iadd_imm(column, (packs_per_tile * 2) as i64);
        let more = b.ins().icmp_imm(
            IntCC::UnsignedLessThan,
            next,
            (full * packs_per_tile * 2) as i64,
        );
        b.ins().brif(more, head, &[next.into()], done, &[]);
        b.switch_to_block(done);
    }
    let last = pairs % packs_per_tile;
    if last != 0 {
        let column = b
            .ins()
            .iconst(types::I64, (full * packs_per_tile * 2) as i64);
        kernel.tile(b, column, last, true, epilogue);
    }
    if columns % 2 != 0 {
        let column = b.ins().iconst(types::I64, (columns - 1) as i64);
        kernel.tile(b, column, 1, false, epilogue);
    }
}

/// A product of nonnegative finite factors cannot produce negative zero.
/// The high half of each binary64 contains its sign and exponent.
/// Keep an unsigned maximum per 32-bit lane and check the two high
/// halves once against the encoding of positive infinity.
pub(in crate::native_artifact::program) fn guard_nonnegative_factors(
    b: &mut FunctionBuilder<'_>,
    [rows, columns]: [usize; 2],
    updates: &[Update],
    ordinary: Block,
) {
    let flags = MemFlags::new();
    let halves = flags.with_endianness(Endianness::Little);
    let zero = b.ins().iconst(types::I64, 0);
    let empty = b.ins().iconst(types::I32, 0);
    let mut combined = b.ins().splat(types::I32X4, empty);
    for (count, left) in [(rows, true), (columns, false)] {
        let pointers = updates.iter().map(|update| if left { update.left } else { update.right });
        let packed = (count / 4 * 4) as i64;
        if packed != 0 {
            let head = b.create_block();
            let done = b.create_block();
            let index = b.append_block_param(head, types::I64);
            let prior = b.append_block_param(head, types::I32X4);
            let result = b.append_block_param(done, types::I32X4);
            b.ins().jump(head, &[zero.into(), combined.into()]);
            b.switch_to_block(head);
            let mut bits = prior;
            for pointer in pointers.clone() {
                let at = address(b, pointer, index);
                let (low, high) = b.ins().load_f64x2_pair(types::F64X2, flags, at, 0);
                let low = b.ins().bitcast(types::I32X4, halves, low);
                let high = b.ins().bitcast(types::I32X4, halves, high);
                let pair = b.ins().umax(low, high);
                bits = b.ins().umax(bits, pair);
            }
            let next = b.ins().iadd_imm(index, 4);
            let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, packed);
            b.ins().brif(more, head, &[next.into(), bits.into()], done, &[bits.into()]);
            b.switch_to_block(done);
            combined = result;
        }
        for at in packed..count as i64 {
            for pointer in pointers.clone() {
                let bits = b.ins().load(types::I64, flags, pointer, (at * 8) as i32);
                let lane = b.ins().scalar_to_vector(types::I64X2, bits);
                let halves = b.ins().bitcast(types::I32X4, halves, lane);
                combined = b.ins().umax(combined, halves);
            }
        }
    }
    let combined = b.ins().bitcast(types::I64X2, halves, combined);
    let high = b.ins().ushr_imm(combined, 32);
    let infinity = b.ins().iconst(types::I64, (f64::INFINITY.to_bits() >> 32) as i64);
    let limit = b.ins().splat(types::I64X2, infinity);
    let invalid = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, high, limit);
    require_finite_mask(b, invalid, true, ordinary);
}
