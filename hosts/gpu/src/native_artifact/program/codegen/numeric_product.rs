//! Ordered products over admitted row-major F64 banks. SIMD lanes compute
//! independent columns; each cell keeps the ordinary +0 identity and k order.
use super::numeric_binary::address;
use super::numeric_dot_core::{self, Stream};
use super::numeric_product_epilogues::ProductCell;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
#[path = "numeric_product_gram.rs"]
pub(in crate::native_artifact::program) mod gram;
#[path = "numeric_product_packed_rows.rs"]
pub(in crate::native_artifact::program) mod packed_rows;

#[path = "numeric_product_rows.rs"]
mod rows;

pub(in crate::native_artifact::program) use rows::{
    MAX_PAIRED_COLUMNS, PRODUCT_TILE_ROWS, PairOperands, emit_paired_full_width,
    emit_interleaved_row_pair, emit_peeled_full_width_pair, row_bands,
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
        b, left, right, output, zero, columns, inner, width, zero,
        Some(epilogue), false, zero, false, None,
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
    mut finish: impl FnMut(&mut FunctionBuilder<'_>, Vec<Value>) -> Value,
) {
    let head = b.create_block();
    for _ in 0..4 {
        b.append_block_param(head, types::I64);
    }
    let pitch = b.ins().imul_imm(inner, 8);
    let step = b.ins().iconst(types::I64, 8);
    let initial = [matrices[0].into(), matrices[1].into(), output.into(), rows.into()];
    b.ins().brif(rows, head, &initial, done, &[]);
    b.switch_to_block(head);
    let params = b.block_params(head);
    let [left, right, destination, remaining] = [params[0], params[1], params[2], params[3]];
    let sources = [left, right].map(|pointer| Stream { pointer, step, vector: false });
    let shared = Stream { pointer: column, step, vector: false };
    let sums = numeric_dot_core::emit(b, &sources, shared, inner, false);
    let value = finish(b, sums);
    b.ins().store(MemFlags::new(), value, destination, 0);
    let left = b.ins().iadd(left, pitch);
    let right = b.ins().iadd(right, pitch);
    let destination = b.ins().iadd_imm(destination, 8);
    let remaining = b.ins().iadd_imm(remaining, -1);
    let next = [left.into(), right.into(), destination.into(), remaining.into()];
    b.ins().brif(remaining, head, &next, done, &[]);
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
/// In a dense automatic chain, each admitted left term can serve four
/// neighboring output columns within the existing row tile.
pub(in crate::native_artifact::program) fn emit_buffered_chain(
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
    emit_buffered_chain(b, left, right, output, count, columns, inner, done);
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
