//! The loan owns a zeroed, disjoint result bank until every epilogue passes.
//! Across each right-hand row, all output columns can consume the same left
//! term. Each individual cell still accumulates in increasing reduction order.
use super::chains::{broadcast, indices, lane_type, pairs_and_tail};
use super::{Epilogue, address, f64_arithmetic};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};

struct Product<'a> {
    left: Value,
    right: Value,
    output: Value,
    columns: Value,
    inner: Value,
    epilogue: &'a Epilogue<'a>,
}

impl Product<'_> {
    fn rows(&self, b: &mut FunctionBuilder<'_>, first_row: Value, height: usize) {
        let rows = (0..height)
            .map(|offset| {
                let row = b.ins().iadd_imm(first_row, offset as i64);
                let start = b.ins().imul(row, self.columns);
                let out = address(b, self.output, start);
                let left_start = b.ins().imul(row, self.inner);
                let left = address(b, self.left, left_start);
                (row, start, out, left)
            })
            .collect::<Vec<_>>();
        indices(b, self.inner, |b, k| {
            let right_start = b.ins().imul(k, self.columns);
            let right = address(b, self.right, right_start);
            let factors = rows
                .iter()
                .map(|&(_, _, _, left)| {
                    let at = address(b, left, k);
                    b.ins().load(types::F64, MemFlags::new(), at, 0)
                })
                .collect::<Vec<_>>();
            pairs_and_tail(b, self.columns, |b, column, vector| {
                let kind = lane_type(vector);
                let at = address(b, right, column);
                let rhs = b.ins().load(kind, MemFlags::new(), at, 0);
                for (&(_, _, out, _), &lhs) in rows.iter().zip(&factors) {
                    let lhs = broadcast(b, lhs, vector);
                    let product = f64_arithmetic(b, F64Mul, lhs, rhs);
                    let dest = address(b, out, column);
                    let previous = b.ins().load(kind, MemFlags::new(), dest, 0);
                    let next = f64_arithmetic(b, F64Add, previous, product);
                    b.ins().store(MemFlags::new(), next, dest, 0);
                }
            });
        });
        for &(row, start, out, _) in &rows {
            pairs_and_tail(b, self.columns, |b, column, vector| {
                let dest = address(b, out, column);
                let sum = b.ins().load(lane_type(vector), MemFlags::new(), dest, 0);
                let index = b.ins().iadd(start, column);
                let result = self.epilogue.apply(b, sum, row, column, index, vector);
                b.ins().store(MemFlags::new(), result, dest, 0);
            });
        }
    }
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    epilogue: &Epilogue<'_>,
) {
    // Entry has at least four adjacent SIMD pairs, so columns is nonzero.
    let rows = b.ins().udiv(count, columns);
    let product = Product {
        left,
        right,
        output,
        columns,
        inner,
        epilogue,
    };
    let quartets = b.ins().ushr_imm(rows, 2);
    indices(b, quartets, |b, quartet| {
        let first = b.ins().ishl_imm(quartet, 2);
        product.rows(b, first, 4);
    });
    let full = b.ins().ishl_imm(quartets, 2);
    let remaining = b.ins().isub(rows, full);
    indices(b, remaining, |b, offset| {
        let first = b.ins().iadd(full, offset);
        product.rows(b, first, 1);
    });
}
