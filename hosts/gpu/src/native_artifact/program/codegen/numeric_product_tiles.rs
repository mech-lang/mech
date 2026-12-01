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
    let ready = b.create_block();
    numeric_product::emit_nan_checked(
        b,
        c,
        fourth,
        right_bank,
        right_count,
        columns,
        right_inner,
        row_pairs,
        row_quartets,
        cancelled,
        ready,
    );
    b.switch_to_block(ready);
    let header = b.create_block();
    let body = b.create_block();
    b.append_block_param(header, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    let width = b.ins().iconst(types::I64, PRODUCT_TILE_ROWS as i64);
    b.ins().jump(header, &[zero.into()]);
    b.switch_to_block(header);
    let row = b.block_params(header)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, row, rows);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let remaining = b.ins().isub(rows, row);
    let tile_rows = b.ins().umin(width, remaining);
    let start = b.ins().imul(row, left_inner);
    let input = address(b, a, start);
    let tile_cells = b.ins().imul(tile_rows, inner);
    let produced = b.create_block();
    numeric_product::emit_nan_checked(
        b,
        input,
        second,
        left_tile,
        tile_cells,
        inner,
        left_inner,
        row_pairs,
        row_quartets,
        cancelled,
        produced,
    );
    b.switch_to_block(produced);
    let start = b.ins().imul(row, columns);
    let destination = address(b, output, start);
    let output_cells = b.ins().imul(tile_rows, columns);
    let next = b.create_block();
    numeric_product::emit_nan_checked(
        b,
        left_tile,
        right_bank,
        destination,
        output_cells,
        columns,
        inner,
        row_pairs,
        row_quartets,
        cancelled,
        next,
    );
    b.switch_to_block(next);
    let advanced = b.ins().iadd(row, tile_rows);
    b.ins().jump(header, &[advanced.into()]);
}
