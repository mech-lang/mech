//! A closed product tree needs the right product for every output row. Retain
//! it once, then produce and consume each left tile before reusing its storage.
use super::super::numeric_product;
use super::{address, get};
use crate::native_artifact::program::{
    prepare::numeric_product_epilogues::PRODUCT_TILE_ROWS,
    protocol::abi::{NumericProductFrame, NumericProductLeaf},
};
use cranelift_codegen::ir::{Block, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use std::mem::{offset_of, size_of};

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    roots: [[usize; 2]; 2],
    left_tile: Value,
    right_bank: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    row_pairs: bool,
    row_quartets: bool,
    cancelled: Block,
    done: Block,
) {
    let leaf =
        |index| offset_of!(NumericProductFrame, leaves) + index * size_of::<NumericProductLeaf>();
    let [[a, second], [c, fourth]] = roots.map(|pair| pair.map(leaf));
    let left_inner = get(b, frame, a + offset_of!(NumericProductLeaf, mode));
    let right_inner = get(b, frame, c + offset_of!(NumericProductLeaf, mode));
    let [a, second, c, fourth] = [a, second, c, fourth]
        .map(|off| get(b, frame, off + offset_of!(NumericProductLeaf, pointer)));
    // All five extents are positive and each rectangular allocation was
    // checked at entry. The right bank and the left tile are disjoint.
    let rows = b.ins().udiv(count, columns);
    let right_count = b.ins().imul(inner, columns);
    let first = b.ins().iconst(types::I64, 0);
    let tile_width = b.ins().iconst(types::I64, PRODUCT_TILE_ROWS as i64);

    // All three stages use the same ordered dot product. Carry the stage and
    // row through one copy of the SIMD kernel, dispatching only upon its return.
    const RIGHT_PRODUCT: i64 = 0;
    const LEFT_TILE: i64 = 1;
    const OUTPUT_TILE: i64 = 2;
    let kernel = b.create_block();
    for _ in 0..8 {
        b.append_block_param(kernel, types::I64);
    }
    start_product(
        b,
        kernel,
        RIGHT_PRODUCT,
        first,
        [c, fourth, right_bank],
        [right_count, columns, right_inner],
    );
    b.switch_to_block(kernel);
    let [stage, row, left, right, dest, cells, cols, terms] =
        <[Value; 8]>::try_from(b.block_params(kernel)).unwrap();
    let finished = b.create_block();
    numeric_product::emit_nan_checked(
        b,
        left,
        right,
        dest,
        cells,
        cols,
        terms,
        row_pairs,
        row_quartets,
        cancelled,
        finished,
    );

    b.switch_to_block(finished);
    let consume = b.create_block();
    let advance = b.create_block();
    let remaining = b.ins().isub(rows, row);
    let tile_rows = b.ins().umin(tile_width, remaining);
    let left_ready = b.ins().icmp_imm(IntCC::Equal, stage, LEFT_TILE);
    b.ins().brif(left_ready, consume, &[], advance, &[]);

    b.switch_to_block(consume);
    let start = b.ins().imul(row, columns);
    let destination = address(b, output, start);
    let output_cells = b.ins().imul(tile_rows, columns);
    start_product(
        b,
        kernel,
        OUTPUT_TILE,
        row,
        [left_tile, right_bank, destination],
        [output_cells, columns, inner],
    );

    b.switch_to_block(advance);
    let after_tile = b.ins().iadd(row, tile_rows);
    let right_ready = b.ins().icmp_imm(IntCC::Equal, stage, RIGHT_PRODUCT);
    let next_row = b.ins().select(right_ready, first, after_tile);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next_row, rows);
    let produce = b.create_block();
    b.ins().brif(more, produce, &[], done, &[]);

    b.switch_to_block(produce);
    let remaining = b.ins().isub(rows, next_row);
    let tile_rows = b.ins().umin(tile_width, remaining);
    let start = b.ins().imul(next_row, left_inner);
    let input = address(b, a, start);
    let tile_cells = b.ins().imul(tile_rows, inner);
    start_product(
        b,
        kernel,
        LEFT_TILE,
        next_row,
        [input, second, left_tile],
        [tile_cells, inner, left_inner],
    );
}

fn start_product(
    b: &mut FunctionBuilder<'_>,
    kernel: Block,
    stage: i64,
    row: Value,
    [left, right, dest]: [Value; 3],
    [cells, columns, inner]: [Value; 3],
) {
    let stage = b.ins().iconst(types::I64, stage);
    b.ins().jump(
        kernel,
        &[
            stage.into(),
            row.into(),
            left.into(),
            right.into(),
            dest.into(),
            cells.into(),
            columns.into(),
            inner.into(),
        ],
    );
}
