//! Both fields consume the same immutable matrix. The two words in a SIMD load
//! contribute to consecutive terms of the forward dot and independent reverse dots.
use super::{Epilogue, address, chains::indices, get};
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::program::{
    prepare::numeric_product_packs::Candidate,
    protocol::abi::{NumericBinaryFrame, NumericProductFrame},
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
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
impl Products {
    fn terms(
        &self,
        b: &mut FunctionBuilder<'_>,
        matrix_row: Value,
        y: Value,
        j: Value,
        sum: Value,
        pair: bool,
    ) -> Value {
        let kind = if pair {
            types::F64.by(2).unwrap()
        } else {
            types::F64
        };
        let a = address(b, matrix_row, j);
        let x = address(b, self.x, j);
        let out = address(b, self.reverse, j);
        let a = b.ins().load(kind, MemFlags::new(), a, 0);
        let x = b.ins().load(kind, MemFlags::new(), x, 0);
        let old = b.ins().load(kind, MemFlags::new(), out, 0);
        let y = if pair { b.ins().splat(kind, y) } else { y };
        let reverse_term = f64_arithmetic(b, F64Mul, a, y);
        let reverse = f64_arithmetic(b, F64Add, old, reverse_term);
        b.ins().store(MemFlags::new(), reverse, out, 0);
        let terms = f64_arithmetic(b, F64Mul, a, x);
        if pair {
            let first = b.ins().extractlane(terms, 0);
            let second = b.ins().extractlane(terms, 1);
            let partial = f64_arithmetic(b, F64Add, sum, first);
            f64_arithmetic(b, F64Add, partial, second)
        } else {
            f64_arithmetic(b, F64Add, sum, terms)
        }
    }
    fn row(&self, b: &mut FunctionBuilder<'_>, row: Value) {
        let start = b.ins().imul(row, self.columns);
        let matrix_row = address(b, self.matrix, start);
        let y = address(b, self.y, row);
        let y = b.ins().load(types::F64, MemFlags::new(), y, 0);
        let zero = b.ins().iconst(types::I64, 0);
        let initial = b.ins().f64const(0.0);
        let even = b.ins().band_imm(self.columns, -2);
        let head = b.create_block();
        let pair = b.create_block();
        let remainder = b.create_block();
        let tail = b.create_block();
        let store = b.create_block();
        b.append_block_param(head, types::I64);
        b.append_block_param(head, types::F64);
        b.append_block_param(store, types::F64);
        b.ins().jump(head, &[zero.into(), initial.into()]);
        b.switch_to_block(head);
        let j = b.block_params(head)[0];
        let sum = b.block_params(head)[1];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, j, even);
        b.ins().brif(more, pair, &[], remainder, &[]);
        b.switch_to_block(pair);
        let next_sum = self.terms(b, matrix_row, y, j, sum, true);
        let next_j = b.ins().iadd_imm(j, 2);
        b.ins().jump(head, &[next_j.into(), next_sum.into()]);
        b.switch_to_block(remainder);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, j, self.columns);
        b.ins().brif(more, tail, &[], store, &[sum.into()]);
        b.switch_to_block(tail);
        let final_sum = self.terms(b, matrix_row, y, j, sum, false);
        b.ins().jump(store, &[final_sum.into()]);
        b.switch_to_block(store);
        let sum = b.block_params(store)[0];
        let out = address(b, self.forward, row);
        b.ins().store(MemFlags::new(), sum, out, 0);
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
    indices(b, rows, |b, i| products.row(b, i));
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
