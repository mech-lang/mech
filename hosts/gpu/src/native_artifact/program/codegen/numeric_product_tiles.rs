//! A closed product tree needs the right product for every output row. Retain
//! it once. The admitted working height selects a whole left product or tiles.
use super::super::numeric_product;
use super::{address, get};
use crate::native_artifact::program::protocol::abi::{
    NumericBinaryFrame, NumericProductFrame, NumericProductLeaf,
};
use cranelift_codegen::ir::{Block, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use std::mem::{offset_of, size_of};

// A tree can consume its right bank or overwrite a left tile immediately.
// Check each completed dot before either event. Cancellation restores source
// order even when the physical bank order is reversed.
struct CheckedDot(Block);
impl super::ProductCell for CheckedDot {
    fn transposed_left(&self) -> bool {
        false
    }

    fn apply(
        &self,
        b: &mut FunctionBuilder<'_>,
        product: Value,
        _: Value,
        _: Value,
        _: Value,
        vector: bool,
    ) -> Value {
        super::finite(b, product, vector, self.0);
        product
    }
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    roots: [[usize; 2]; 2],
    row_pairs: bool,
    row_quartets: bool,
    cancelled: Block,
    done: Block,
) -> Value {
    let leaf =
        |index| offset_of!(NumericProductFrame, leaves) + index * size_of::<NumericProductLeaf>();
    let [[a, second], [c, fourth]] = roots.map(|pair| pair.map(leaf));
    // Each stage has fixed operand roles. The two producer results remain
    // private until the complete output is checked. Read the next stage's
    // pointers from the pinned frame only when its predecessor has finished.
    let count = get(b, frame, offset_of!(NumericBinaryFrame, count));
    let columns = get(b, frame, offset_of!(NumericBinaryFrame, columns));
    let inner = get(b, frame, offset_of!(NumericBinaryFrame, inner));
    let right_bank = get(b, frame, offset_of!(NumericBinaryFrame, right));
    let right_inner = get(b, frame, c + offset_of!(NumericProductLeaf, mode));
    let right_left = get(b, frame, c + offset_of!(NumericProductLeaf, pointer));
    let right_right = get(b, frame, fourth + offset_of!(NumericProductLeaf, pointer));
    let right_count = b.ins().imul(inner, columns);
    let right_ready = b.create_block();
    numeric_product::emit_epilogue(
        b,
        right_left,
        right_right,
        right_bank,
        right_count,
        columns,
        right_inner,
        &CheckedDot(cancelled),
        row_pairs,
        row_quartets,
        right_ready,
    );

    b.switch_to_block(right_ready);
    // All remaining tiles share these two pinned destination addresses.
    let left_tile = get(b, frame, offset_of!(NumericBinaryFrame, left));
    let output = get(b, frame, offset_of!(NumericBinaryFrame, output));
    let rows = b.ins().udiv(count, columns);
    let tile_width = get(b, frame, offset_of!(NumericBinaryFrame, left_mode));
    let zero = b.ins().iconst(types::I64, 0);
    let produce = b.create_block();
    b.append_block_param(produce, types::I64);
    let nonempty = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
    b.ins().brif(nonempty, produce, &[zero.into()], done, &[]);

    b.switch_to_block(produce);
    let row = b.block_params(produce)[0];
    let remaining = b.ins().isub(rows, row);
    let tile_rows = b.ins().umin(tile_width, remaining);
    let left_inner = get(b, frame, a + offset_of!(NumericProductLeaf, mode));
    let left_left = get(b, frame, a + offset_of!(NumericProductLeaf, pointer));
    let left_right = get(b, frame, second + offset_of!(NumericProductLeaf, pointer));
    let start = b.ins().imul(row, left_inner);
    let input = address(b, left_left, start);
    let tile_cells = b.ins().imul(tile_rows, inner);
    let left_ready = b.create_block();
    numeric_product::emit_epilogue(
        b,
        input,
        left_right,
        left_tile,
        tile_cells,
        inner,
        left_inner,
        &CheckedDot(cancelled),
        row_pairs,
        row_quartets,
        left_ready,
    );

    b.switch_to_block(left_ready);
    let start = b.ins().imul(row, columns);
    let destination = address(b, output, start);
    let output_cells = b.ins().imul(tile_rows, columns);
    let output_ready = b.create_block();
    numeric_product::emit_epilogue(
        b,
        left_tile,
        right_bank,
        destination,
        output_cells,
        columns,
        inner,
        &CheckedDot(cancelled),
        row_pairs,
        row_quartets,
        output_ready,
    );

    b.switch_to_block(output_ready);
    let next_row = b.ins().iadd(row, tile_rows);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next_row, rows);
    b.ins().brif(more, produce, &[next_row.into()], done, &[]);
    count
}
