//! Both fields consume the same immutable matrix. The two words in a SIMD load
//! contribute to consecutive terms of the forward dot and independent reverse dots.
use super::{Epilogue, address, chains::indices, get};
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::program::{
    prepare::numeric_product_packs::Candidate,
    protocol::abi::{NumericBinaryFrame, NumericProductFrame},
};
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeMatchValue,
    NativeScalarOp::{F64Add, F64Mul},
};
use std::mem::{offset_of, size_of};

struct Products {
    matrix: Value,
    x: Value,
    y: Value,
    forward: Value,
    reverse: Value,
    columns: Value,
}
#[derive(Clone, Copy)]
struct InputRow {
    matrix: Value,
    reverse_factor: Value,
}

impl Products {
    fn column_group<const ROWS: usize>(
        &self,
        b: &mut FunctionBuilder<'_>,
        rows: &[InputRow; ROWS],
        column: Value,
        sums: [Value; ROWS],
        pair: bool,
    ) -> [Value; ROWS] {
        let ty = if pair {
            types::F64.by(2).unwrap()
        } else {
            types::F64
        };
        let x_addr = address(b, self.x, column);
        let x = b.ins().load(ty, MemFlags::new(), x_addr, 0);
        let reverse_addr = address(b, self.reverse, column);
        let mut reverse = b.ins().load(ty, MemFlags::new(), reverse_addr, 0);
        let next = std::array::from_fn(|i| {
            let matrix_addr = address(b, rows[i].matrix, column);
            let cells = b.ins().load(ty, MemFlags::new(), matrix_addr, 0);
            let y = if pair {
                b.ins().splat(ty, rows[i].reverse_factor)
            } else {
                rows[i].reverse_factor
            };
            // The row sequence is the source reduction order for each reverse output.
            let reverse_term = f64_arithmetic(b, F64Mul, cells, y);
            reverse = f64_arithmetic(b, F64Add, reverse, reverse_term);
            let terms = f64_arithmetic(b, F64Mul, cells, x);
            if pair {
                let low = b.ins().extractlane(terms, 0);
                let high = b.ins().extractlane(terms, 1);
                let partial = f64_arithmetic(b, F64Add, sums[i], low);
                f64_arithmetic(b, F64Add, partial, high)
            } else {
                f64_arithmetic(b, F64Add, sums[i], terms)
            }
        });
        b.ins().store(MemFlags::new(), reverse, reverse_addr, 0);
        next
    }

    fn row_group<const ROWS: usize>(&self, b: &mut FunctionBuilder<'_>, first: Value) {
        let rows: [InputRow; ROWS] = std::array::from_fn(|i| {
            let index = b.ins().iadd_imm(first, i as i64);
            let start = b.ins().imul(index, self.columns);
            let matrix = address(b, self.matrix, start);
            let y = address(b, self.y, index);
            let reverse_factor = b.ins().load(types::F64, MemFlags::new(), y, 0);
            InputRow {
                matrix,
                reverse_factor,
            }
        });
        let zero = b.ins().iconst(types::I64, 0);
        let initial = b.ins().f64const(0.0);
        let even = b.ins().band_imm(self.columns, -2);
        let head = b.create_block();
        let pair = b.create_block();
        let remainder = b.create_block();
        let tail = b.create_block();
        let store = b.create_block();
        b.append_block_param(head, types::I64);
        for _ in 0..ROWS {
            b.append_block_param(head, types::F64);
            b.append_block_param(store, types::F64);
        }
        let head_args = |column: Value, sums: [Value; ROWS]| {
            std::iter::once(column)
                .chain(sums)
                .map(BlockArg::from)
                .collect::<Vec<_>>()
        };
        b.ins().jump(head, &head_args(zero, [initial; ROWS]));
        b.switch_to_block(head);
        let j = b.block_params(head)[0];
        let sums = std::array::from_fn(|i| b.block_params(head)[1 + i]);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, j, even);
        b.ins().brif(more, pair, &[], remainder, &[]);
        b.switch_to_block(pair);
        let next_sums = self.column_group(b, &rows, j, sums, true);
        let next_j = b.ins().iadd_imm(j, 2);
        b.ins().jump(head, &head_args(next_j, next_sums));
        b.switch_to_block(remainder);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, j, self.columns);
        b.ins()
            .brif(more, tail, &[], store, &sums.map(BlockArg::from));
        b.switch_to_block(tail);
        let last = self.column_group(b, &rows, j, sums, false);
        b.ins().jump(store, &last.map(BlockArg::from));
        b.switch_to_block(store);
        for i in 0..ROWS {
            let sum = b.block_params(store)[i];
            let row = b.ins().iadd_imm(first, i as i64);
            let out = address(b, self.forward, row);
            b.ins().store(MemFlags::new(), sum, out, 0);
        }
    }
}

/// Leaves the builder in the ordinary independent-field block. Any failure
/// from either epilogue discards both banks and replays original source order.
pub(in crate::native_artifact::program::codegen) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    recipe: &Candidate,
    [forward, reverse]: [usize; 2],
    is_scalar: &impl Fn(NativeMatchValue) -> bool,
    cancelled: Block,
    finished: Block,
) {
    let frames = [forward, reverse].map(|i| {
        b.ins()
            .iadd_imm(frame, (i * size_of::<NumericProductFrame>()) as i64)
    });
    let [a, t] = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, left)));
    let [x, y] = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, right)));
    let outputs = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, output)));
    let [rows, cols] = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, count)));
    let [k, kt] = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, inner)));
    let widths = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, columns)));
    let mut compatible = b.ins().icmp(IntCC::Equal, a, t);
    for width in widths {
        let one = b.ins().icmp_imm(IntCC::Equal, width, 1);
        compatible = b.ins().band(compatible, one);
    }
    for (count, inner) in [(rows, kt), (cols, k)] {
        let same = b.ins().icmp(IntCC::Equal, count, inner);
        let positive = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        let valid = b.ins().band(same, positive);
        compatible = b.ins().band(compatible, valid);
    }
    let shared = b.create_block();
    let independent = b.create_block();
    b.ins().brif(compatible, shared, &[], independent, &[]);
    b.switch_to_block(shared);
    let products = Products {
        matrix: a,
        x,
        y,
        forward: outputs[0],
        reverse: outputs[1],
        columns: cols,
    };
    let groups = b.ins().ushr_imm(rows, 2);
    indices(b, groups, |b, group| {
        let first = b.ins().ishl_imm(group, 2);
        products.row_group::<4>(b, first);
    });
    let after_groups = b.ins().band_imm(rows, -4);
    let remaining = b.ins().band_imm(rows, 3);
    indices(b, remaining, |b, tail| {
        let first = b.ins().iadd(after_groups, tail);
        products.row_group::<1>(b, first);
    });
    // Products are private until checked in their original evaluation order.
    // Scalar epilogue indices are logical rows of single-column result banks.
    for (field, recipe_field) in recipe.fields.iter().enumerate() {
        let order = usize::from(field == reverse);
        let output = outputs[order];
        let length = [rows, cols][order];
        let epilogue = Epilogue::new(b, frames[order], recipe_field, is_scalar, cancelled);
        let zero = b.ins().iconst(types::I64, 0);
        indices(b, length, |b, i| {
            let cell = address(b, output, i);
            let product = b.ins().load(types::F64, MemFlags::new(), cell, 0);
            let value = epilogue.apply(b, product, i, zero, i, false);
            if recipe_field.product_index().unwrap() + 1 < recipe_field.nodes.len() {
                b.ins().store(MemFlags::new(), value, cell, 0);
            }
        });
    }
    b.ins().jump(finished, &[]);
    b.switch_to_block(independent);
}
