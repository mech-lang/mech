//! Ordered products over admitted row-major F64 banks. SIMD lanes compute
//! independent columns; each cell keeps the ordinary +0 identity and k order.
use super::numeric_binary::address;
use super::numeric_dot_core::{self, Stream};
use super::numeric_map_dots::paired_terms;
use super::numeric_product_epilogues::ProductCell;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
#[path = "numeric_product_gram.rs"]
pub(in crate::native_artifact::program) mod gram;
#[path = "numeric_product_packed_rows.rs"]
pub(in crate::native_artifact::program) mod packed_rows;

#[path = "numeric_product_rows.rs"]
mod rows;

#[path = "numeric_product_outer_updates.rs"]
pub(in crate::native_artifact::program) mod outer_updates;
#[cfg(feature = "canonical-native-program")]
#[path = "numeric_product_reflected.rs"]
pub(in crate::native_artifact::program) mod reflected;
#[cfg(feature = "canonical-native-program")]
#[path = "numeric_product_unit_upper.rs"]
pub(in crate::native_artifact::program) mod unit_upper;
#[path = "numeric_product_updated_column.rs"]
pub(in crate::native_artifact::program) mod updated_column;

pub(in crate::native_artifact::program) use rows::{
    MAX_PAIRED_COLUMNS, PRODUCT_TILE_ROWS, PairOperands, emit_column_epilogue,
    emit_fixed_dense_rows, emit_interleaved_row_pair, emit_paired_full_width,
    emit_peeled_full_width_pair, row_bands,
};

/// Both the inputs and destination start at the first row of this band.
pub(in crate::native_artifact::program) fn emit_epilogue_row_band(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    columns: Value,
    inner: Value,
    width: usize,
    zero: Value,
    epilogue: &dyn ProductCell,
) -> Block {
    rows::emit_band(
        b,
        left,
        right,
        output,
        zero,
        columns,
        inner,
        width,
        zero,
        Some(epilogue),
        false,
        zero,
        false,
        None,
    )
}

/// Evaluate two independent ordered products of one borrowed column.
pub(in crate::native_artifact::program) fn emit_shared_column(
    b: &mut FunctionBuilder<'_>,
    matrices: [Value; 2],
    column: Value,
    output: Value,
    rows: Value,
    inner: Value,
    done: Block,
    mut finish: impl FnMut(&mut FunctionBuilder<'_>, [Value; 2]) -> Value,
) {
    let head = b.create_block();
    let remainder = b.create_block();
    let tail = b.create_block();
    for _ in 0..4 {
        b.append_block_param(head, types::I64);
    }
    let pitch = b.ins().imul_imm(inner, 8);
    b.ins().jump(
        head,
        &[matrices[0], matrices[1], output, rows].map(Into::into),
    );
    b.switch_to_block(head);
    let [left, right, destination, remaining] =
        <[Value; 4]>::try_from(b.block_params(head)).unwrap();

    // With 32 vector registers, eight input packs, four independent
    // accumulators and a common pack fit alongside the product shuffles.
    // The four-stream loop handles partial tiles on every target.
    let pair_test = b.create_block();
    if cfg!(target_arch = "aarch64") {
        let wide = b.create_block();
        let four = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 4);
        b.ins().brif(four, wide, &[], pair_test, &[]);
        b.switch_to_block(wide);
        let mut moving = [left, right];
        let mut streams = [left; 8];
        for row in 0..4 {
            for side in 0..2 {
                streams[side * 4 + row] = moving[side];
                moving[side] = b.ins().iadd(moving[side], pitch);
            }
        }
        let sums = paired_terms::emit_contiguous_streams(b, streams, column, inner);
        for row in 0..4 {
            let value = finish(b, [sums[row], sums[row + 4]]);
            b.ins()
                .store(MemFlags::new(), value, destination, row as i32 * 8);
        }
        let destination = b.ins().iadd_imm(destination, 32);
        let remaining = b.ins().iadd_imm(remaining, -4);
        b.ins().jump(
            head,
            &[moving[0], moving[1], destination, remaining].map(Into::into),
        );
    } else {
        b.ins().jump(pair_test, &[]);
    }
    b.switch_to_block(pair_test);
    let pair = b.create_block();
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    b.ins().brif(two, pair, &[], remainder, &[]);
    b.switch_to_block(pair);
    let next_left = b.ins().iadd(left, pitch);
    let next_right = b.ins().iadd(right, pitch);
    let [left0, left1, right0, right1] = paired_terms::emit_contiguous_streams(
        b,
        [left, next_left, right, next_right],
        column,
        inner,
    );
    let first = finish(b, [left0, right0]);
    let second = finish(b, [left1, right1]);
    b.ins().store(MemFlags::new(), first, destination, 0);
    b.ins().store(MemFlags::new(), second, destination, 8);
    let left = b.ins().iadd(next_left, pitch);
    let right = b.ins().iadd(next_right, pitch);
    let destination = b.ins().iadd_imm(destination, 16);
    let remaining = b.ins().iadd_imm(remaining, -2);
    b.ins()
        .jump(head, &[left, right, destination, remaining].map(Into::into));

    b.switch_to_block(remainder);
    let [left, right, destination, remaining] =
        <[Value; 4]>::try_from(b.block_params(head)).unwrap();
    b.ins().brif(remaining, tail, &[], done, &[]);
    b.switch_to_block(tail);
    let sums = paired_terms::emit_contiguous_rows(b, [left, right], column, inner, false);
    let value = finish(b, sums);
    b.ins().store(MemFlags::new(), value, destination, 0);
    b.ins().jump(done, &[]);
}

fn cell(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    index: Value,
    count: Value,
    columns: Value,
    inner: Value,
    vector: bool,
    epilogue: Option<&dyn ProductCell>,
    transposed_left: bool,
    nan_cancelled: Option<Block>,
) {
    let row = b.ins().udiv(index, columns);
    let column = b.ins().urem(index, columns);
    let left_base = if transposed_left {
        row
    } else {
        b.ins().imul(row, inner)
    };
    let left_pointer = address(b, left, left_base);
    let right_pointer = address(b, right, column);
    let left_step = if transposed_left {
        // Only reached for a nonempty output, hence columns is nonzero.
        let rows = b.ins().udiv(count, columns);
        b.ins().imul_imm(rows, 8)
    } else {
        b.ins().iconst(types::I64, 8)
    };
    let right_step = b.ins().imul_imm(columns, 8);
    let result = numeric_dot_core::emit(
        b,
        &[Stream {
            pointer: left_pointer,
            step: left_step,
            vector: false,
        }],
        Stream {
            pointer: right_pointer,
            step: right_step,
            vector,
        },
        inner,
        vector,
    )[0];
    if let Some(cancelled) = nan_cancelled {
        super::numeric_product_epilogues::not_nan(b, result, vector, cancelled);
    }
    let result = if let Some(epilogue) = epilogue {
        epilogue.apply(b, result, row, column, index, vector)
    } else {
        result
    };
    let destination = address(b, output, index);
    b.ins().store(MemFlags::new(), result, destination, 0);
}

pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    row_pairs: bool,
    row_quartets: bool,
    transposed_left: bool,
    done: Block,
) {
    emit_body(
        b,
        left,
        right,
        output,
        count,
        columns,
        inner,
        None,
        row_pairs,
        row_quartets,
        transposed_left,
        false,
        None,
        done,
    );
}
/// A right transpose leaves its rows contiguous in reduction order. Two
/// output columns consume the same left row without materializing the view.
pub(in crate::native_artifact::program) fn emit_right_transpose(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    [rows, columns, inner]: [Value; 3],
    borrowed: Value,
    done: Block,
) {
    let dense = b.create_block();
    let tiled = b.create_block();
    let single_column = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, columns, 1);
    let single_term = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, inner, 1);
    let contiguous = b.ins().bor(single_column, single_term);
    let materialized = b.ins().icmp_imm(IntCC::Equal, borrowed, 0);
    let canonical = b.ins().bor(contiguous, materialized);
    b.ins().brif(canonical, dense, &[], tiled, &[]);
    b.switch_to_block(dense);
    let count = b.ins().imul(rows, columns);
    emit(
        b, left, right, output, count, columns, inner, true, true, false, done,
    );

    b.switch_to_block(tiled);
    let pitch = b.ins().imul_imm(inner, 8);
    let row_loop = b.create_block();
    for _ in 0..3 {
        b.append_block_param(row_loop, types::I64);
    }
    b.ins().brif(
        rows,
        row_loop,
        &[left.into(), output.into(), rows.into()],
        done,
        &[],
    );
    b.switch_to_block(row_loop);
    let [left, output, rows] = <[Value; 3]>::try_from(b.block_params(row_loop)).unwrap();
    let column_loop = b.create_block();
    let tail = b.create_block();
    let advance = b.create_block();
    for _ in 0..3 {
        b.append_block_param(column_loop, types::I64);
        b.append_block_param(tail, types::I64);
    }
    b.ins()
        .jump(column_loop, &[right.into(), output.into(), columns.into()]);
    b.switch_to_block(column_loop);
    let [column, destination, remaining] =
        <[Value; 3]>::try_from(b.block_params(column_loop)).unwrap();
    let next_column = b.ins().iadd(column, pitch);
    let [first, second] =
        paired_terms::emit_contiguous_rows(b, [column, next_column], left, inner, true);
    b.ins().store(MemFlags::new(), first, destination, 0);
    b.ins().store(MemFlags::new(), second, destination, 8);
    let column = b.ins().iadd(next_column, pitch);
    let destination = b.ins().iadd_imm(destination, 16);
    let remaining = b.ins().iadd_imm(remaining, -2);
    let paired = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let next = [column.into(), destination.into(), remaining.into()];
    b.ins().brif(paired, column_loop, &next, tail, &next);
    b.switch_to_block(tail);
    let [column, destination, remaining] = <[Value; 3]>::try_from(b.block_params(tail)).unwrap();
    let last = b.create_block();
    b.ins().brif(remaining, last, &[], advance, &[]);
    b.switch_to_block(last);
    let value = paired_terms::emit_contiguous(b, left, column, inner, true);
    b.ins().store(MemFlags::new(), value, destination, 0);
    b.ins().jump(advance, &[]);
    b.switch_to_block(advance);
    let width = b.ins().imul_imm(columns, 8);
    let left = b.ins().iadd(left, pitch);
    let output = b.ins().iadd(output, width);
    let rows = b.ins().iadd_imm(rows, -1);
    b.ins().brif(
        rows,
        row_loop,
        &[left.into(), output.into(), rows.into()],
        done,
        &[],
    );
}

/// In a dense automatic chain, each admitted left term can serve four
/// neighboring output columns within the existing row tile.
pub(in crate::native_artifact::program) fn emit_wide_dense(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    done: Block,
) {
    emit_body(
        b, left, right, output, count, columns, inner, None, true, true, false, true, None, done,
    );
}

/// Use one register tile per row for a private dense right producer.
pub(in crate::native_artifact::program) fn emit_private_right_product(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    done: Block,
) {
    let ordinary = b.create_block();
    let mut widths = cranelift_frontend::Switch::new();
    // Sixteen independent SIMD sums leave room for both input streams and
    // temporaries. Choose the row width once for the whole admitted product.
    let entries: Vec<_> = (3..=numeric_dot_core::MAX_FULL_ROW_PAIRS)
        .map(|pairs| {
            let entry = b.create_block();
            widths.set_entry((pairs * 2) as u128, entry);
            (pairs, entry)
        })
        .collect();
    widths.emit(b, columns, ordinary);
    for (pairs, entry) in entries {
        b.switch_to_block(entry);
        rows::emit_full_width(b, left, right, output, count, inner, pairs, done);
    }
    b.switch_to_block(ordinary);
    emit_wide_dense(b, left, right, output, count, columns, inner, done);
}

/// Ordinary products use consumed-input coverage only with this checked
/// emission. Each original output recurrence rejects NaN before private store;
/// infinity remains ordinary data and no completed bank publishes on cancel.
pub(super) fn emit_nan_checked(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    row_pairs: bool,
    row_quartets: bool,
    cancelled: Block,
    done: Block,
) {
    emit_body(
        b,
        left,
        right,
        output,
        count,
        columns,
        inner,
        None,
        row_pairs,
        row_quartets,
        false,
        false,
        Some(cancelled),
        done,
    );
}
pub(in crate::native_artifact::program) fn emit_epilogue(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    epilogue: &dyn ProductCell,
    row_pairs: bool,
    row_quartets: bool,
    done: Block,
) {
    emit_body(
        b,
        left,
        right,
        output,
        count,
        columns,
        inner,
        Some(epilogue),
        row_pairs,
        row_quartets,
        epilogue.transposed_left(),
        false,
        None,
        done,
    );
}
fn emit_body(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    epilogue: Option<&dyn ProductCell>,
    row_pairs: bool,
    row_quartets: bool,
    transposed_left: bool,
    wide_dense_tiles: bool,
    nan_cancelled: Option<Block>,
    done: Block,
) {
    if row_pairs {
        rows::emit(
            b,
            left,
            right,
            output,
            count,
            columns,
            inner,
            epilogue,
            row_quartets,
            transposed_left,
            wide_dense_tiles,
            nan_cancelled,
            done,
        );
        return;
    }
    let index = b.declare_var(types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.def_var(index, zero);
    let header = b.create_block();
    let body = b.create_block();
    let pair = b.create_block();
    let single = b.create_block();
    b.ins().jump(header, &[]);
    b.switch_to_block(header);
    let at = b.use_var(index);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    // This body is reached only for a nonempty result, which certifies
    // columns>0. A vector may never straddle a row, even on an odd width.
    let column = b.ins().urem(at, columns);
    let remaining = b.ins().isub(columns, column);
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    b.ins().brif(two, pair, &[], single, &[]);
    for (block, vector, width) in [(pair, true, 2), (single, false, 1)] {
        b.switch_to_block(block);
        cell(
            b,
            left,
            right,
            output,
            at,
            count,
            columns,
            inner,
            vector,
            epilogue,
            transposed_left,
            nan_cancelled,
        );
        let advanced = b.ins().iadd_imm(at, width);
        b.def_var(index, advanced);
        b.ins().jump(header, &[]);
    }
}

#[cfg(test)]
#[path = "numeric_product_view_tests.rs"]
mod view_tests;

#[cfg(test)]
#[path = "numeric_product_checked_tests.rs"]
mod checked_tests;

/// Fixed widths use the whole row up to the register budget. Dynamic widths
/// take complete contiguous packs and an ordered scalar tail.
#[cfg(feature = "canonical-native-program")]
fn emit_column_tiles(
    b: &mut FunctionBuilder<'_>,
    columns: Value,
    fixed_columns: Option<usize>,
    zero: Value,
    paired: bool,
    mut emit: impl FnMut(&mut FunctionBuilder<'_>, Value, usize, bool),
) {
    if let Some(columns) = fixed_columns {
        let pairs = columns / 2;
        let tile = if paired && columns > MAX_PAIRED_COLUMNS as usize {
            pairs.div_ceil(2)
        } else {
            pairs
        };
        for first in (0..pairs).step_by(tile) {
            let column = b.ins().iconst(types::I64, first as i64 * 2);
            emit(b, column, tile.min(pairs - first), true);
        }
        if columns % 2 != 0 {
            let last = b.ins().iconst(types::I64, columns as i64 - 1);
            emit(b, last, 1, false);
        }
        return;
    }

    let columns_head = b.create_block();
    let columns_more = b.create_block();
    let next_row = b.create_block();
    let col = b.append_block_param(columns_head, types::I64);
    b.ins().jump(columns_head, &[zero.into()]);
    b.switch_to_block(columns_head);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, col, columns);
    b.ins().brif(more, columns_more, &[], next_row, &[]);
    b.switch_to_block(columns_more);
    let left = b.ins().isub(columns, col);
    for width in [8, 4, 2] {
        let tile = b.create_block();
        let tail = b.create_block();
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, left, width);
        b.ins().brif(fits, tile, &[], tail, &[]);
        b.switch_to_block(tile);
        emit(b, col, (width / 2) as usize, true);
        let next = b.ins().iadd_imm(col, width);
        b.ins().jump(columns_head, &[next.into()]);
        b.switch_to_block(tail);
    }
    emit(b, col, 1, false);
    let next = b.ins().iadd_imm(col, 1);
    b.ins().jump(columns_head, &[next.into()]);
    b.switch_to_block(next_row);
}
