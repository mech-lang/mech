//! Transposed ordered contraction of a matrix as its rank updates are stored.
use super::super::numeric_product_epilogues::CompactProductCell;
use super::{address, outer_updates::Update};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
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
        let left: Vec<_> = self
            .updates
            .iter()
            .map(|update| {
                let cell = b.ins().iadd(update.left, scaled_index);
                let factor = b.ins().load(types::F64, flags, cell, 0);
                broadcast(b, factor)
            })
            .collect();
        let right = b.ins().iadd(self.right, scaled_index);
        let right = b.ins().load(types::F64, flags, right, 0);
        let right = broadcast(b, right);
        let transform = |b: &mut FunctionBuilder<'_>, mut value, pack| {
            for (update, (left, factors)) in self.updates.iter().zip(left.iter().zip(&factors)) {
                value = update.apply(b, value, *left, factors[pack], zero);
            }
            value
        };
        let accumulate = |b: &mut FunctionBuilder<'_>, value, sum| {
            let term = f64_arithmetic(b, F64Mul, value, right);
            let next = f64_arithmetic(b, F64Add, sum, term);
            b.func.preserve_value_placement(next);
            next
        };
        let mut next_sums = Vec::with_capacity(packs);
        let paired = if vector { packs / 2 } else { 0 };
        for group in 0..paired {
            let offset = (group * 32) as i32;
            let (first, second) = b.ins().load_f64x2_pair(kind, flags, input, offset);
            let first = transform(b, first, group * 2);
            let second = transform(b, second, group * 2 + 1);
            b.ins()
                .store_f64x2_pair(flags, first, second, updated, offset);
            next_sums.push(accumulate(b, first, sums[group * 2]));
            next_sums.push(accumulate(b, second, sums[group * 2 + 1]));
        }
        for (pack, &sum) in sums.iter().enumerate().skip(paired * 2) {
            let offset = (pack * 16) as i32;
            let base = b.ins().load(kind, flags, input, offset);
            let value = transform(b, base, pack);
            b.ins().store(flags, value, updated, offset);
            next_sums.push(accumulate(b, value, sum));
        }
        let k = b.ins().iadd_imm(k, 1);
        let input = b.ins().iadd_imm(input, self.pitch);
        let updated = b.ins().iadd_imm(updated, self.pitch);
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
