//! Ordered product epilogues keep each complete output rectangle private.
//! A small tile reuses left and right inputs across independent sums in SSA.
use super::super::numeric_dot_core::{self, Stream};
use super::chains::{indices, pairs_and_tail};
use super::{ProductCell, address};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;

struct Product<'a> {
    left: Value,
    right: Value,
    output: Value,
    columns: Value,
    inner: Value,
    epilogue: &'a dyn ProductCell,
    packs: usize,
    combine_loads: bool,
}

struct Rows<'a> {
    product: &'a Product<'a>,
    first: Value,
    start: Value,
    left: Value,
    height: usize,
}

impl Rows<'_> {
    fn tile(&self, b: &mut FunctionBuilder<'_>, column: Value, vector: bool, packs: usize) {
        let p = self.product;
        let row_pitch = b.ins().imul_imm(p.inner, 8);
        let left = Stream {
            pointer: self.left,
            step: b.ins().iconst(types::I64, 8),
            vector: false,
        };
        let right = Stream {
            pointer: address(b, p.right, column),
            step: b.ins().imul_imm(p.columns, 8),
            vector,
        };
        let sums = numeric_dot_core::emit_register_tile(
            b,
            left,
            row_pitch,
            self.height,
            right,
            packs,
            p.inner,
            p.combine_loads,
        );
        for (pack, sums) in sums.chunks_exact(self.height).enumerate() {
            let cell = b.ins().iadd_imm(column, 2 * pack as i64);
            let mut index = b.ins().iadd(self.start, cell);
            for (offset, &sum) in sums.iter().enumerate() {
                let row = b.ins().iadd_imm(self.first, offset as i64);
                let value = p.epilogue.apply(b, sum, row, cell, index, vector);
                let dest = address(b, p.output, index);
                b.ins().store(MemFlags::new(), value, dest, 0);
                index = b.ins().iadd(index, p.columns);
            }
        }
    }
}

impl Product<'_> {
    fn row_band(&self, b: &mut FunctionBuilder<'_>, first: Value, height: usize) {
        let start = b.ins().imul(first, self.columns);
        let left_start = b.ins().imul(first, self.inner);
        let rows = Rows {
            product: self,
            first,
            start,
            left: address(b, self.left, left_start),
            height,
        };
        let width = self.packs * 2;
        debug_assert!(width.is_power_of_two());
        let tiles = b.ins().ushr_imm(self.columns, width.trailing_zeros() as i64);
        indices(b, tiles, |b, t| {
            let column = b.ins().imul_imm(t, width as i64);
            rows.tile(b, column, true, self.packs);
        });
        let full = b.ins().imul_imm(tiles, width as i64);
        let rest = b.ins().isub(self.columns, full);
        pairs_and_tail(b, rest, |b, offset, vector| {
            let column = b.ins().iadd(full, offset);
            rows.tile(b, column, vector, 1);
        });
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
    epilogue: &dyn ProductCell,
    packs: usize,
    combine_loads: bool,
) {
    // The wide-path test proves nonzero columns before entry.
    let rows = b.ins().udiv(count, columns);
    let product = Product {
        left,
        right,
        output,
        columns,
        inner,
        epilogue,
        packs,
        combine_loads,
    };
    let quartets = b.ins().ushr_imm(rows, 2);
    indices(b, quartets, |b, quartet| {
        let first = b.ins().ishl_imm(quartet, 2);
        product.row_band(b, first, 4);
    });
    let full = b.ins().ishl_imm(quartets, 2);
    let remaining = b.ins().isub(rows, full);
    indices(b, remaining, |b, offset| {
        let first = b.ins().iadd(full, offset);
        product.row_band(b, first, 1);
    });
}
