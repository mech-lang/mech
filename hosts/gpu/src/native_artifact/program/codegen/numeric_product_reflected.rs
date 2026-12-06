//! Ordered products over the two physical spans of a reflected triangle.
use super::super::numeric_product_epilogues::CompactProductCell;
use super::{Stream, address, emit_column_tiles, numeric_dot_core};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;

struct ReflectedRow {
    first: Stream,
    second: Stream,
    first_terms: Value,
    second_terms: Value,
    right: Value,
    suffix: Value,
    right_pitch: Value,
    output: Value,
    row_offset: Value,
}

impl ReflectedRow {
    fn tile(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        packs: usize,
        vector: bool,
        epilogue: &CompactProductCell<'_>,
    ) {
        let zero = b.ins().f64const(0.0);
        let identity = if vector {
            b.ins().splat(types::F64X2, zero)
        } else {
            zero
        };
        let right = Stream {
            pointer: address(b, self.right, column),
            step: self.right_pitch,
            vector,
        };
        let suffix = Stream {
            pointer: b.ins().iadd(right.pointer, self.suffix),
            ..right
        };
        let initial = vec![identity; packs];
        // A wide tile already keeps its ordered sums and epilogue operands
        // live. Stream the right-hand packs to bound the additional registers.
        let stream = vector && packs * 2 > super::MAX_PAIRED_COLUMNS as usize;
        let prefix = numeric_dot_core::emit_register_tile_from(
            b,
            self.first,
            self.first.step,
            1,
            right,
            self.first_terms,
            &initial,
            stream,
        );
        let sums = numeric_dot_core::emit_register_tile_from(
            b,
            self.second,
            self.second.step,
            1,
            suffix,
            self.second_terms,
            &prefix,
            stream,
        );
        let index = b.ins().iadd(self.row_offset, column);
        let inputs: Vec<_> = epilogue
            .inputs
            .iter()
            .map(|&(word, scalar)| {
                (
                    if scalar {
                        word
                    } else {
                        address(b, word, index)
                    },
                    scalar,
                )
            })
            .collect();
        let row_epilogue = CompactProductCell {
            ops: epilogue.ops,
            inputs: &inputs,
            transposed_left: false,
        };
        let destination = address(b, self.output, column);
        let paired = if vector { sums.len() / 2 } else { 0 };
        let flags = MemFlags::new();
        for (at, sums) in sums.chunks_exact(2).take(paired).enumerate() {
            let offset = (at * 32) as i32;
            let [first, second] = row_epilogue.apply_adjacent_pair(b, [sums[0], sums[1]], offset);
            b.ins()
                .store_f64x2_pair(flags, first, second, destination, offset);
        }
        for (at, &sum) in sums.iter().enumerate().skip(paired * 2) {
            let index = b.ins().iconst(types::I64, (at * 2) as i64);
            let value = row_epilogue.apply_products(b, &[sum], index, vector);
            b.ins().store(flags, value, destination, (at * 16) as i32);
        }
    }
}

/// Each output row reads its prefix and suffix in the original k order. The
/// two spans share the same accumulator, including the original +0 seed.
pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    [left, right, output, rows, columns]: [Value; 5],
    lower: bool,
    fixed_columns: Option<usize>,
    epilogue: &CompactProductCell<'_>,
    done: Block,
) {
    let columns = fixed_columns.map_or(columns, |width| b.ins().iconst(types::I64, width as i64));
    let left_pitch = b.ins().ishl_imm(rows, 3);
    let right_pitch = b.ins().ishl_imm(columns, 3);
    let element = b.ins().iconst(types::I64, 8);
    let zero = b.ins().iconst(types::I64, 0);
    let head = b.create_block();
    for _ in 0..5 {
        b.append_block_param(head, types::I64);
    }
    let initial = [left, left, output, zero, rows].map(Into::into);
    b.ins().brif(rows, head, &initial, done, &[]);
    b.switch_to_block(head);
    let [left_row, left_column, output, row, remaining] =
        <[Value; 5]>::try_from(b.block_params(head)).unwrap();
    let diagonal = address(b, left_row, row);
    let (start, first_step, second_step) = if lower {
        (left_row, element, left_pitch)
    } else {
        (left_column, left_pitch, element)
    };
    let first = Stream {
        pointer: start,
        step: first_step,
        vector: false,
    };
    let second = Stream {
        pointer: b.ins().iadd(diagonal, second_step),
        step: second_step,
        vector: false,
    };
    let next_row = b.ins().iadd_imm(row, 1);
    let suffix = b.ins().imul(next_row, right_pitch);
    let row_offset = b.ins().imul(row, columns);
    let remaining = b.ins().iadd_imm(remaining, -1);
    let kernels = ReflectedRow {
        first,
        second,
        first_terms: next_row,
        second_terms: remaining,
        right,
        suffix,
        right_pitch,
        output,
        row_offset,
    };
    emit_column_tiles(
        b,
        columns,
        fixed_columns,
        zero,
        false,
        |b, column, packs, vector| {
            kernels.tile(b, column, packs, vector, epilogue);
        },
    );
    let left_row = b.ins().iadd(left_row, left_pitch);
    let left_column = b.ins().iadd_imm(left_column, 8);
    let output = b.ins().iadd(output, right_pitch);
    let next = [left_row, left_column, output, next_row, remaining].map(Into::into);
    b.ins().brif(remaining, head, &next, done, &[]);
}
