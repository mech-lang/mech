//! Bounded row register tiles share RHS loads and k control. Each scalar or
//! column-SIMD accumulator keeps its original +0 and ordered dot product.
use super::*;
use super::super::numeric_product_epilogues::CompactProductCell;
fn tile(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    row: Value,
    column: Value,
    columns: Value,
    inner: Value,
    row_width: usize,
    vector: bool,
    epilogue: Option<&dyn ProductCell>,
    transposed_left: bool,
    rows: Value,
    four_columns: bool,
    nan_cancelled: Option<Block>,
) {
    debug_assert!([1, 2, 4].contains(&row_width));
    let left0 = if transposed_left {
        row
    } else {
        b.ins().imul(row, inner)
    };
    let index0 = b.ins().imul(row, columns);
    let index0 = b.ins().iadd(index0, column);
    let mut states = vec![(row, index0)];
    let mut prior_index = index0;
    for offset in 1..row_width {
        let r = b.ins().iadd_imm(row, offset as i64);
        let index = b.ins().iadd(prior_index, columns);
        states.push((r, index));
        prior_index = index;
    }
    let left_step = if transposed_left {
        b.ins().imul_imm(rows, 8)
    } else {
        b.ins().iconst(types::I64, 8)
    };
    let right_step = b.ins().imul_imm(columns, 8);
    let right_pointer = address(b, right, column);
    // The input loan admits the whole rectangle. At fixed k, stepping to the
    // next logical row advances one row pitch, or one cell in a transpose.
    let row_pitch = if transposed_left {
        b.ins().iconst(types::I64, 8)
    } else {
        b.ins().imul_imm(inner, 8)
    };
    let first = Stream {
        pointer: address(b, left, left0),
        step: left_step,
        vector: false,
    };
    let right = Stream {
        pointer: right_pointer,
        step: right_step,
        vector,
    };
    if four_columns {
        debug_assert!(row_width == 4 && vector && !transposed_left);
        debug_assert!(epilogue.is_none() && nan_cancelled.is_none());
        let sums = numeric_dot_core::emit_four_columns(b, first, row_pitch, right, inner);
        for ((_, index), [lower, upper]) in states.into_iter().zip(sums) {
            let destination = address(b, output, index);
            b.ins().store(MemFlags::new(), lower, destination, 0);
            b.ins().store(MemFlags::new(), upper, destination, 16);
        }
        return;
    }
    let sums = numeric_dot_core::emit_rows(b, first, row_pitch, row_width, right, inner, vector);
    for ((r, index), result) in states.iter().zip(sums) {
        if let Some(cancelled) = nan_cancelled {
            super::super::numeric_product_epilogues::not_nan(b, result, vector, cancelled);
        }
        let result = if let Some(e) = epilogue {
            e.apply(b, result, *r, column, *index, vector)
        } else {
            result
        };
        let destination = address(b, output, *index);
        b.ins().store(MemFlags::new(), result, destination, 0);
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
    epilogue: Option<&dyn ProductCell>,
    quartets: bool,
    transposed_left: bool,
    wide_dense_tiles: bool,
    nan_cancelled: Option<Block>,
    done: Block,
) {
    let nonempty = b.create_block();
    let valid = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
    // No division, either axis traversal or address is reached for empty output.
    b.ins().brif(valid, nonempty, &[], done, &[]);
    b.switch_to_block(nonempty);
    if cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && quartets && !transposed_left && epilogue.is_none()
        && nan_cancelled.is_none() && !wide_dense_tiles
    {
        let column = b.create_block();
        let ordinary = b.create_block();
        let one = b.ins().icmp_imm(IntCC::Equal, columns, 1);
        b.ins().brif(one, column, &[], ordinary, &[]);
        b.switch_to_block(column);
        // With one column the admitted output count is the row count.
        emit_contiguous_column(b, [left, right, output], [count, inner], done);
        b.switch_to_block(ordinary);
    }
    let rows = b.ins().udiv(count, columns);
    row_bands(b, rows, quartets, done, |b, row, width, zero| {
        emit_band(
            b, left, right, output, row, columns, inner, width, zero,
            epilogue, transposed_left, rows, wide_dense_tiles, nan_cancelled,
        )
    });
}

/// Advance the admitted source and destination spans together. Each
/// complete quartet finishes all of its ordered dots before storing them.
fn emit_contiguous_column(
    b: &mut FunctionBuilder<'_>,
    [left, right, output]: [Value; 3],
    [rows, inner]: [Value; 2],
    done: Block,
) {
    let band = b.create_block();
    let suffix = b.create_block();
    for _ in 0..3 {
        b.append_block_param(band, types::I64);
    }
    for _ in 0..2 {
        b.append_block_param(suffix, types::I64);
    }
    let pitch = b.ins().ishl_imm(inner, 3);
    let groups = b.ins().ushr_imm(rows, 2);
    let tail_rows = b.ins().band_imm(rows, 3);
    b.ins().brif(
        groups, band, &[left, output, groups].map(Into::into),
        suffix, &[left, output].map(Into::into),
    );
    b.switch_to_block(band);
    let [left, output, groups] = <[Value; 3]>::try_from(b.block_params(band)).unwrap();
    let row1 = b.ins().iadd(left, pitch);
    let row2 = b.ins().iadd(row1, pitch);
    let row3 = b.ins().iadd(row2, pitch);
    let [first, second] = paired_terms::emit_four_contiguous_packs(
        b, [left, row1, row2, row3], right, inner,
    );
    b.ins().store_f64x2_pair(MemFlags::new(), first, second, output, 0);
    let left = b.ins().iadd(row3, pitch);
    let output = b.ins().iadd_imm(output, (PRODUCT_TILE_ROWS * 8) as i64);
    let groups = b.ins().iadd_imm(groups, -1);
    b.ins().brif(
        groups, band, &[left, output, groups].map(Into::into),
        suffix, &[left, output].map(Into::into),
    );
    b.switch_to_block(suffix);
    let [left, output] = <[Value; 2]>::try_from(b.block_params(suffix)).unwrap();
    let one = b.ins().iconst(types::I64, 1);
    row_bands(b, tail_rows, false, done, |b, row, width, zero| {
        emit_band(
            b, left, right, output, row, one, inner, width, zero,
            None, false, tail_rows, false, None,
        )
    });
}

/// Contract one admitted column, then finish each output in its current
/// register. Exact matrix epilogue leaves share its contiguous output layout.
pub(in crate::native_artifact::program) fn emit_column_epilogue(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    [rows, inner]: [Value; 2],
    epilogue: &CompactProductCell<'_>,
    contiguous_pitch: Option<i32>,
    done: Block,
) {
    let scalar_step = b.ins().iconst(types::I64, 8);
    let packed_step = b.ins().iconst(types::I64, 16);
    let transposed = epilogue.transposed_left;
    let (stride, row_pitch) = if transposed {
        (b.ins().ishl_imm(rows, 3), scalar_step)
    } else {
        (scalar_step, b.ins().ishl_imm(inner, 3))
    };
    let right = Stream { pointer: right, step: scalar_step, vector: false };
    row_bands(b, rows, true, done, |b, row, width, zero| {
        // In a virtual transpose adjacent rows share a physical input row.
        // Otherwise, share the RHS across independently ordered scalar rows.
        let packed = transposed && width > 1;
        let lanes = if packed { 2 } else { 1 };
        let first = if transposed { row } else { b.ins().imul(row, inner) };
        let first = Stream { pointer: address(b, left, first), step: stride, vector: packed };
        let spacing = if packed { packed_step } else { row_pitch };
        let sums = if !transposed && width == PRODUCT_TILE_ROWS
            && let Some(pitch) = contiguous_pitch
        {
            super::super::numeric_map_dots::paired_terms::emit_contiguous_four_rows(
                b, first.pointer, right.pointer, inner, pitch, false,
            ).to_vec()
        } else {
            numeric_dot_core::emit_strided_rows(
                b, first, spacing, width / lanes, right, inner, packed,
            )
        };
        let destination = address(b, output, row);
        for (pack, sum) in sums.into_iter().enumerate() {
            let offset = (pack * lanes) as i64;
            let index = b.ins().iadd_imm(row, offset);
            let value = epilogue.apply(b, sum, index, zero, index, packed);
            b.ins().store(MemFlags::new(), value, destination, (8 * offset) as i32);
        }
        b.current_block().expect("ordered column tile")
    });
}

pub(in crate::native_artifact::program) const PRODUCT_TILE_ROWS: usize = 4;

/// Traverse row bands using the same full quartets and paired or single tails.
pub(in crate::native_artifact::program) fn row_bands(
    b: &mut FunctionBuilder<'_>,
    rows: Value,
    quartets: bool,
    done: Block,
    mut emit: impl FnMut(&mut FunctionBuilder<'_>, Value, usize, Value) -> Block,
) {
    let row = b.declare_var(types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.def_var(row, zero);
    let header = b.create_block();
    let body = b.create_block();
    b.ins().jump(header, &[]);
    b.switch_to_block(header);
    let at_row = b.use_var(row);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at_row, rows);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let remaining = b.ins().isub(rows, at_row);
    let mut entries = Vec::new();
    if quartets {
        let four = b.create_block();
        let tails = b.create_block();
        let enough = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, PRODUCT_TILE_ROWS as i64);
        b.ins().brif(enough, four, &[], tails, &[]);
        b.switch_to_block(tails);
        entries.push((four, PRODUCT_TILE_ROWS));
    }
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let pair = b.create_block();
    let single = b.create_block();
    b.ins().brif(two, pair, &[], single, &[]);
    entries.extend([(pair, 2), (single, 1)]);
    for (entry, step) in entries {
        b.switch_to_block(entry);
        let next_rows = emit(b, at_row, step, zero);
        b.switch_to_block(next_rows);
        let next = b.ins().iadd_imm(at_row, step as i64);
        b.def_var(row, next);
        b.ins().jump(header, &[]);
    }
}

/// Emit one already admitted band without rechecking its height. The returned
/// block follows all its column tiles.
pub(super) fn emit_band(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    at_row: Value,
    columns: Value,
    inner: Value,
    step: usize,
    zero: Value,
    epilogue: Option<&dyn ProductCell>,
    transposed_left: bool,
    rows: Value,
    wide_dense_tiles: bool,
    nan_cancelled: Option<Block>,
) -> Block {
    let column = b.declare_var(types::I64);
    b.def_var(column, zero);
    let columns_header = b.create_block();
    let columns_body = b.create_block();
    let next_rows = b.create_block();
    if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && step == PRODUCT_TILE_ROWS && !transposed_left && epilogue.is_none()
        && nan_cancelled.is_none() && !wide_dense_tiles
    {
        // A single output column makes the entire RHS a unit-stride
        // stream. The enclosing band proves four complete, adjacent LHS
        // rows. SIMD lanes carry separate ordered sums.
        let single = b.create_block();
        let ordinary = b.create_block();
        let one = b.ins().icmp_imm(IntCC::Equal, columns, 1);
        b.ins().brif(one, single, &[], ordinary, &[]);
        b.switch_to_block(single);
        let first = b.ins().imul(at_row, inner);
        let pitch = b.ins().ishl_imm(inner, 3);
        let row0 = address(b, left, first);
        let row1 = b.ins().iadd(row0, pitch);
        let row2 = b.ins().iadd(row1, pitch);
        let row3 = b.ins().iadd(row2, pitch);
        let sums = paired_terms::emit_four_contiguous_streams(
            b, [row0, row1, row2, row3], right, inner,
        );
        let destination = address(b, output, at_row);
        for (row, value) in sums.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), value, destination, (row * 8) as i32);
        }
        b.ins().jump(next_rows, &[]);
        b.switch_to_block(ordinary);
    }
    b.ins().jump(columns_header, &[]);
    b.switch_to_block(columns_header);
    let at_column = b.use_var(column);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at_column, columns);
    b.ins().brif(more, columns_body, &[], next_rows, &[]);
    b.switch_to_block(columns_body);
    let remaining = b.ins().isub(columns, at_column);
    if wide_dense_tiles && step == 4 {
        let tile_columns = b.create_block();
        let tail_columns = b.create_block();
        let four = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 4);
        b.ins().brif(four, tile_columns, &[], tail_columns, &[]);
        b.switch_to_block(tile_columns);
        tile(
            b,
            left,
            right,
            output,
            at_row,
            at_column,
            columns,
            inner,
            step,
            true,
            epilogue,
            transposed_left,
            rows,
            true,
            nan_cancelled,
        );
        let next = b.ins().iadd_imm(at_column, 4);
        b.def_var(column, next);
        b.ins().jump(columns_header, &[]);
        b.switch_to_block(tail_columns);
    }
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let paired_columns = b.create_block();
    let scalar_column = b.create_block();
    b.ins().brif(two, paired_columns, &[], scalar_column, &[]);
    for (block, vector, width) in [(paired_columns, true, 2), (scalar_column, false, 1)] {
        b.switch_to_block(block);
        tile(
            b,
            left,
            right,
            output,
            at_row,
            at_column,
            columns,
            inner,
            step,
            vector,
            epilogue,
            transposed_left,
            rows,
            false,
            nan_cancelled,
        );
        let next = b.ins().iadd_imm(at_column, width);
        b.def_var(column, next);
        b.ins().jump(columns_header, &[]);
    }
    next_rows
}

/// Both inputs and the output were checked before selecting the exact
/// even width. Each term loads one left coefficient for all column pairs.
pub(super) fn emit_full_width(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    inner: Value,
    pairs: usize,
    done: Block,
) {
    let columns = (pairs * 2) as i64;
    let rows = b.ins().udiv_imm(count, columns);
    let input_pitch = b.ins().imul_imm(inner, 8);
    let output_pitch = b.ins().iconst(types::I64, columns * 8);
    let term_bytes = b.ins().iconst(types::I64, 8);
    let head = b.create_block();
    for _ in 0..3 {
        b.append_block_param(head, types::I64);
    }
    b.ins().brif(rows, head, &[left.into(), output.into(), rows.into()], done, &[]);
    b.switch_to_block(head);
    let params = b.block_params(head);
    let [input, destination, remaining] = [params[0], params[1], params[2]];
    let sums = numeric_dot_core::emit_register_tile(
        b,
        Stream {
            pointer: input,
            step: term_bytes,
            vector: false,
        },
        input_pitch,
        1,
        Stream {
            pointer: right,
            step: output_pitch,
            vector: true,
        },
        pairs,
        inner,
        false,
    );
    for (column, sum) in sums.into_iter().enumerate() {
        b.ins().store(MemFlags::new(), sum, destination, (column * 16) as i32);
    }
    let input = b.ins().iadd(input, input_pitch);
    let destination = b.ins().iadd(destination, output_pitch);
    let next = b.ins().iadd_imm(remaining, -1);
    b.ins().brif(next, head, &[input.into(), destination.into(), next.into()], done, &[]);
}

/// Bound two full rows to 24 SIMD accumulators, leaving registers for
/// both left factors, the shared RHS vector and the update temporaries.
pub(in crate::native_artifact::program) const MAX_PAIRED_COLUMNS: i64 = 24;

/// Each admitted row group holds all its output columns in registers.
pub(in crate::native_artifact::program) fn emit_fixed_dense_rows(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    [rows, columns, inner]: [i64; 3],
    height: usize,
    done: Block,
) {
    let head = b.create_block();
    for _ in 0..3 {
        b.append_block_param(head, types::I64);
    }
    let groups = b.ins().iconst(types::I64, rows / height as i64);
    b.ins().jump(head, &[left, output, groups].map(Into::into));
    b.switch_to_block(head);
    let [left, output, remaining] = <[Value; 3]>::try_from(b.block_params(head)).unwrap();
    // Limit unrolling based on the ordered products and additions, paired
    // coefficient loads, and instructions to load and address the rows.
    const MAX_TILE_INSTRUCTIONS: i64 = 768;
    let term_instructions = height as i64 * (columns + 2) + (columns + 3) / 4 + 2;
    use numeric_dot_core::PairLanes::{Columns, SeparateRows};
    let unroll = inner <= MAX_TILE_INSTRUCTIONS / term_instructions;
    let packing = if unroll && height == PRODUCT_TILE_ROWS {
        // Each vector holds two different rows. The coefficient is the
        // second multiply operand, so its lane can feed both row pairs.
        SeparateRows { stride_bytes: (inner * 8) as i32 }
    } else {
        Columns { indexed_left: false }
    };
    let sums = if unroll {
        numeric_dot_core::emit_unrolled_register_tile(b, left, right, columns, inner, height, packing)
    } else {
        numeric_dot_core::emit_peeled_register_tile(b, left, right, columns, inner, height, packing)
    };
    let packs = columns as usize / 2;
    let sums = if matches!(packing, SeparateRows { .. }) {
        let mut contiguous = Vec::with_capacity(sums.len());
        for pack in 0..packs {
            for pair in 0..height / 2 {
                let first = sums[pack * height + pair];
                let second = sums[pack * height + height / 2 + pair];
                contiguous.extend(packed_rows::interleave(b, first, second));
            }
        }
        contiguous
    } else {
        sums
    };
    for row in 0..height {
        for pack in (0..packs).step_by(2) {
            let first = sums[pack * height + row];
            let offset = (row * columns as usize * 8 + pack * 16) as i32;
            if pack + 1 < packs {
                let second = sums[(pack + 1) * height + row];
                b.ins().store_f64x2_pair(MemFlags::new(), first, second, output, offset);
            } else {
                b.ins().store(MemFlags::new(), first, output, offset);
            }
        }
    }
    let left = b.ins().iadd_imm(left, inner * height as i64 * 8);
    let output = b.ins().iadd_imm(output, columns * height as i64 * 8);
    let remaining = b.ins().iadd_imm(remaining, -1);
    b.ins().brif(remaining, head, &[left, output, remaining].map(Into::into), done, &[]);
}

/// Advance an admitted pair of output rows through the reduction once.
/// Matrix leaves are based at the first output row of the pair.
pub(in crate::native_artifact::program) fn emit_paired_full_width(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    columns: Value,
    inner: Value,
    epilogue: &dyn ProductCell,
    done: Block,
    fallback: Block,
) {
    let mut widths = cranelift_frontend::Switch::new();
    let choices: Vec<_> = (6..=MAX_PAIRED_COLUMNS / 2).map(|pairs| {
        let entry = b.create_block();
        widths.set_entry(pairs as u128, entry);
        (pairs, entry)
    }).collect();
    let pairs = b.ins().ushr_imm(columns, 1);
    widths.emit(b, pairs, fallback);
    for (pairs, entry) in choices {
        b.switch_to_block(entry);
        let width = pairs * 2;
        emit_full_width_pair(b, left, right, output, width, inner, epilogue, done);
    }
}

pub(in crate::native_artifact::program) fn emit_full_width_pair(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    width: i64,
    inner: Value,
    epilogue: &dyn ProductCell,
    done: Block,
) {
    let left_pitch = b.ins().imul_imm(inner, 8);
    let right_pitch = b.ins().iconst(types::I64, width * 8);
    let lane = b.ins().iconst(types::I64, 8);
    let sums = numeric_dot_core::emit_register_tile(
        b,
        Stream { pointer: left, step: lane, vector: false },
        left_pitch,
        2,
        Stream { pointer: right, step: right_pitch, vector: true },
        (width / 2) as usize,
        inner,
        true,
    );
    store_full_width_pair(b, output, width, &sums, epilogue, done);
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program) enum PairOperands {
    SourceOrder,
    Indexed,
    IndexedWithReplay(Block),
}

fn nan_propagating_maximum(b: &mut FunctionBuilder<'_>, values: &[Value]) -> Value {
    if let [only] = values {
        return *only;
    }
    let (first, second) = values.split_at(values.len() / 2);
    let first = nan_propagating_maximum(b, first);
    let second = nan_propagating_maximum(b, second);
    b.ins().fmax(first, second)
}

pub(in crate::native_artifact::program) fn emit_peeled_full_width_pair(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    width: i64,
    inner: i64,
    epilogue: &CompactProductCell<'_>,
    operands: PairOperands,
    done: Block,
) {
    let indexed = !matches!(operands, PairOperands::SourceOrder);
    let columns = numeric_dot_core::PairLanes::Columns { indexed_left: indexed };
    let sums = numeric_dot_core::emit_peeled_register_pair(b, left, right, width, inner, columns);
    if let PairOperands::IndexedWithReplay(replay) = operands {
        let any_nan = nan_propagating_maximum(b, &sums);
        super::super::numeric_product_epilogues::not_nan(b, any_nan, true, replay);
    }
    store_admitted_row_pair(b, output, width, &sums, epilogue, false);
    b.ins().jump(done, &[]);
}

/// The interleaved bank belongs to a single private producer and consumer.
/// A producer epilogue on this path may consume scalar leaves only.
pub(in crate::native_artifact::program) fn emit_interleaved_row_pair(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    width: i64,
    inner: i64,
    epilogue: &CompactProductCell<'_>,
    interleaved_input: bool,
    done: Block,
) {
    use numeric_dot_core::PairLanes::{InterleavedRows, SeparateRows};
    const MAX_TILE_INSTRUCTIONS: i64 = 384;
    if interleaved_input
        && let Some(columns) = [8, 4].into_iter().find(|&columns| {
            // Budget the unrolled arithmetic, weight loads and base updates.
            let term_instructions = 2 * columns + columns / 4 + 2;
            width % columns == 0 && inner <= MAX_TILE_INSTRUCTIONS / term_instructions
        })
    {
        emit_unrolled_consumer_tiles(b, left, right, output, width, inner, columns, epilogue, done);
        return;
    }
    let lanes = if interleaved_input {
        InterleavedRows
    } else {
        SeparateRows { stride_bytes: i32::try_from(inner * 8).expect("admitted row stride") }
    };
    let sums = numeric_dot_core::emit_peeled_register_pair(b, left, right, width, inner, lanes);
    if interleaved_input {
        store_admitted_row_pair(b, output, width, &sums, epilogue, true);
    } else {
        for (column_pair, values) in sums.chunks_exact(2).enumerate() {
            let offset = (column_pair * 32) as i32;
            let [first, second] = epilogue.apply_adjacent_pair(b, [values[0], values[1]], offset);
            b.ins().store_f64x2_pair(MemFlags::new(), first, second, output, offset);
        }
    }
    b.ins().jump(done, &[]);
}

fn emit_unrolled_consumer_tiles(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    width: i64,
    inner: i64,
    columns: i64,
    epilogue: &CompactProductCell<'_>,
    done: Block,
) {
    let tile = b.create_block();
    let column = b.append_block_param(tile, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(tile, &[zero.into()]);
    b.switch_to_block(tile);

    let offset = b.ins().ishl_imm(column, 3);
    let right = b.ins().iadd(right, offset);
    let sums = numeric_dot_core::emit_unrolled_packed_tile(
        b, left, right, width * 8, inner, columns,
    );
    for (group, sums) in sums.chunks_exact(4).enumerate() {
        let low = packed_rows::interleave(b, sums[0], sums[1]);
        let high = packed_rows::interleave(b, sums[2], sums[3]);
        let first_column = b.ins().iadd_imm(column, (group * 4) as i64);
        let next_column = b.ins().iadd_imm(first_column, 2);
        for row in 0..2 {
            let row_index = b.ins().iconst(types::I64, row as i64);
            let index = b.ins().iadd_imm(first_column, row as i64 * width);
            let next_index = b.ins().iadd_imm(index, 2);
            let low = epilogue.apply(b, low[row], row_index, first_column, index, true);
            let high = epilogue.apply(b, high[row], row_index, next_column, next_index, true);
            let offset = b.ins().ishl_imm(index, 3);
            let destination = b.ins().iadd(output, offset);
            b.ins().store_f64x2_pair(MemFlags::new(), low, high, destination, 0);
        }
    }
    let next = b.ins().iadd_imm(column, columns);
    let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, width);
    b.ins().brif(more, tile, &[next.into()], done, &[]);
}

fn store_admitted_row_pair(
    b: &mut FunctionBuilder<'_>,
    output: Value,
    width: i64,
    sums: &[Value],
    epilogue: &CompactProductCell<'_>,
    interleaved: bool,
) {
    // This exact schedule writes fully admitted, private rows. Pair the
    // completed adjacent vectors before either row is exposed to a consumer.
    let mut quartets = sums.chunks_exact(4);
    for (group, accumulators) in quartets.by_ref().enumerate() {
        let [first_low, first_high, second_low, second_high] = <[Value; 4]>::try_from(accumulators).unwrap();
        let (first, second) = if interleaved {
            (
                packed_rows::interleave(b, first_low, first_high),
                packed_rows::interleave(b, second_low, second_high),
            )
        } else {
            ([first_low, first_high], [second_low, second_high])
        };
        for row in 0..2 {
            let offset = (row as i64 * width + group as i64 * 4) * 8;
            let pair = [first[row], second[row]];
            let [low, high] = epilogue.apply_adjacent_pair(b, pair, offset as i32);
            b.ins().store_f64x2_pair(MemFlags::new(), low, high, output, offset as i32);
        }
    }
    if let [first, second] = quartets.remainder() {
        let pair = if interleaved {
            packed_rows::interleave(b, *first, *second)
        } else {
            [*first, *second]
        };
        let column = b.ins().iconst(types::I64, width - 2);
        for (row, sum) in pair.into_iter().enumerate() {
            let row_value = b.ins().iconst(types::I64, row as i64);
            let index = (row as i64 + 1) * width - 2;
            let at = b.ins().iconst(types::I64, index);
            let value = epilogue.apply(b, sum, row_value, column, at, true);
            b.ins().store(MemFlags::new(), value, output, (index * 8) as i32);
        }
    }
}

fn store_full_width_pair(
    b: &mut FunctionBuilder<'_>,
    output: Value,
    width: i64,
    sums: &[Value],
    epilogue: &dyn ProductCell,
    done: Block,
) {
    let first = b.ins().iconst(types::I64, 0);
    let second = b.ins().iconst(types::I64, 1);
    for (pair, results) in sums.chunks_exact(2).enumerate() {
        let col = (pair * 2) as i64;
        let column = b.ins().iconst(types::I64, col);
        for (&sum, (row, index)) in results.iter().zip([(first, col), (second, width + col)]) {
            let at = b.ins().iconst(types::I64, index);
            let value = epilogue.apply(b, sum, row, column, at, true);
            b.ins().store(MemFlags::new(), value, output, (index * 8) as i32);
        }
    }
    b.ins().jump(done, &[]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, Function, InstructionData, Opcode};
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_module::{Linkage, Module, default_libcall_names};
    type Product = unsafe extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64;
    fn function(paired: bool, quartets: bool) -> Function {
        let mut f = Function::new();
        f.signature.params = vec![AbiParam::new(types::I64); 6];
        f.signature.returns = vec![AbiParam::new(types::I64)];
        let mut ctx = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut f, &mut ctx);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let a = b.block_params(entry).to_vec();
            let done = b.create_block();
            super::super::emit(
                &mut b, a[0], a[1], a[2], a[3], a[4], a[5], paired, quartets, false, done,
            );
            b.switch_to_block(done);
            let one = b.ins().iconst(types::I64, 1);
            b.ins().return_(&[one]);
            b.seal_all_blocks();
            b.finalize();
        }
        f
    }
    #[test]
    fn numeric_product_rows_runtime_kernel_shares_right_ssa_and_keeps_order_tails_and_banks() {
        for paired in [false, true] {
            let f = function(paired, false);
            let shared = f
                .layout
                .blocks()
                .filter(|&block| {
                    let args = f
                        .layout
                        .block_insts(block)
                        .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Fmul)
                        .map(|i| f.dfg.inst_args(i)[1])
                        .collect::<Vec<_>>();
                    args.len() == 2 && args[0] == args[1]
                })
                .count();
            assert_eq!(shared, if paired { 2 } else { 0 }, "{}", f.display());
            let mut module = cranelift_jit::JITModule::new(
                cranelift_jit::JITBuilder::with_flags(
                    &[("opt_level", "speed")],
                    default_libcall_names(),
                )
                .unwrap(),
            );
            let mut ctx = module.make_context();
            ctx.func = f;
            ctx.func.signature.call_conv = module.make_signature().call_conv;
            ctx.set_disasm(true);
            let id = module
                .declare_function("ordered_product_rows", Linkage::Local, &ctx.func.signature)
                .unwrap();
            module.define_function(id, &mut ctx).unwrap();
            let assembly = ctx.compiled_code().unwrap().vcode.as_ref().unwrap();
            assert!(
                !assembly.contains("fmadd") && !assembly.contains("fmla"),
                "{assembly}"
            );
            module.finalize_definitions().unwrap();
            // SAFETY: retained Cranelift function has six word arguments and a
            // word result. Tiny banks are disjoint and match the admitted view.
            let product = unsafe {
                core::mem::transmute::<*const u8, Product>(module.get_finalized_function(id))
            };
            for rows in 0..=5u64 {
                for inner in 0..=5u64 {
                    for columns in 0..=5u64 {
                        let words = [1e16, 1.0, -1e16, -0.0, 2.5, -3.0];
                        let a = (0..rows * inner)
                            .map(|i| words[i as usize % words.len()])
                            .collect::<Vec<_>>();
                        let c = (0..inner * columns)
                            .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
                            .collect::<Vec<_>>();
                        let mut output =
                            vec![0xabcd_9876_1234_5678u64; (rows * columns) as usize + 2];
                        assert_eq!(
                            unsafe {
                                product(
                                    a.as_ptr() as u64,
                                    c.as_ptr() as u64,
                                    output.as_mut_ptr().add(1) as u64,
                                    rows * columns,
                                    columns,
                                    inner,
                                )
                            },
                            1
                        );
                        for row in 0..rows {
                            for column in 0..columns {
                                let mut sum = 0.0f64;
                                for k in 0..inner {
                                    let term = std::hint::black_box(
                                        a[(row * inner + k) as usize]
                                            * c[(k * columns + column) as usize],
                                    );
                                    sum = std::hint::black_box(sum + term);
                                }
                                assert_eq!(
                                    output[(row * columns + column) as usize + 1],
                                    sum.to_bits(),
                                    "{rows}x{inner}x{columns}, paired{paired}"
                                );
                            }
                        }
                        assert_eq!(output[0], 0xabcd_9876_1234_5678);
                        assert_eq!(output[output.len() - 1], output[0]);
                    }
                }
            }
            for (columns, inner) in [(0, 0), (0, u64::MAX), (u64::MAX, 0)] {
                // SAFETY: empty count must finish without division, traversal or access.
                assert_eq!(unsafe { product(0, 0, 0, 0, columns, inner) }, 1);
            }
        }
    }
    #[test]
    fn numeric_product_quartets_runtime_kernel_shares_four_rhs_uses_order_tails_and_banks() {
        for paired in [true] {
            let f = function(paired, true);
            let shared = f
                .layout
                .blocks()
                .filter(|&block| {
                    let args = f
                        .layout
                        .block_insts(block)
                        .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Fmul)
                        .map(|i| f.dfg.inst_args(i)[1])
                        .collect::<Vec<_>>();
                    if args.len() != 4 {
                        return false;
                    }
                    // The contiguous-column schedule shuffles four rows
                    // into independent accumulators. The other two schedules
                    // stride by pitch.
                    let shuffles = f
                        .layout
                        .block_insts(block)
                        .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Shuffle)
                        .count();
                    if shuffles != 0 {
                        assert_eq!(shuffles, 4);
                        let shared = if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
                            let mut shared = None;
                            for (term, &right) in args.iter().enumerate() {
                                let splat = f.dfg.value_def(right).unwrap_inst();
                                assert_eq!(f.dfg.insts[splat].opcode(), Opcode::Splat);
                                let lane = f.dfg.inst_args(splat)[0];
                                let extract = f.dfg.value_def(lane).unwrap_inst();
                                let InstructionData::BinaryImm8 {
                                    opcode: Opcode::Extractlane,
                                    arg: packed,
                                    imm: lane,
                                } = f.dfg.insts[extract]
                                else {
                                    panic!("expected a lane of the shared RHS");
                                };
                                assert_eq!(lane, (term % 2) as u8);
                                assert_eq!(*shared.get_or_insert(packed), packed);
                            }
                            shared.unwrap()
                        } else {
                            assert!(args.iter().all(|&v| v == args[0]));
                            args[0]
                        };
                        assert_eq!(f.dfg.value_type(shared), types::F64X2);
                        let load = f.dfg.value_def(shared).unwrap_inst();
                        assert_eq!(f.dfg.insts[load].opcode(), Opcode::Load);
                        assert_eq!(
                            f.layout.block_insts(block)
                                .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Load)
                                .count(),
                            5,
                        );
                        return true;
                    }
                    assert!(args.iter().all(|&v| v == args[0]));
                    // The first load is the shared RHS. Each successive LHS
                    // address derives from the preceding LHS by the same pitch.
                    let addresses = f
                        .layout
                        .block_insts(block)
                        .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Load)
                        .map(|i| f.dfg.inst_args(i)[0])
                        .collect::<Vec<_>>();
                    assert_eq!(addresses.len(), 5);
                    let mut pitch = None;
                    for pair in addresses[1..].windows(2) {
                        let add = f.dfg.value_def(pair[1]).unwrap_inst();
                        assert_eq!(f.dfg.insts[add].opcode(), Opcode::Iadd);
                        let inputs = f.dfg.inst_args(add);
                        assert_eq!(inputs[0], pair[0]);
                        assert_eq!(*pitch.get_or_insert(inputs[1]), inputs[1]);
                    }
                    true
                })
                .count();
            assert_eq!(shared, 3, "{}", f.display());
            let mut module = cranelift_jit::JITModule::new(
                cranelift_jit::JITBuilder::with_flags(
                    &[("opt_level", "speed")],
                    default_libcall_names(),
                )
                .unwrap(),
            );
            let mut ctx = module.make_context();
            ctx.func = f;
            ctx.func.signature.call_conv = module.make_signature().call_conv;
            ctx.set_disasm(true);
            let id = module
                .declare_function(
                    "ordered_product_quartets",
                    Linkage::Local,
                    &ctx.func.signature,
                )
                .unwrap();
            module.define_function(id, &mut ctx).unwrap();
            let assembly = ctx.compiled_code().unwrap().vcode.as_ref().unwrap();
            assert!(
                !assembly.contains("fmadd") && !assembly.contains("fmla"),
                "{assembly}"
            );
            module.finalize_definitions().unwrap();
            // SAFETY: retained Cranelift function has six word arguments and a
            // word result. Tiny banks are disjoint and match the admitted view.
            let product = unsafe {
                core::mem::transmute::<*const u8, Product>(module.get_finalized_function(id))
            };
            for rows in 0..=9u64 {
                for inner in 0..=7u64 {
                    for columns in 0..=7u64 {
                        let words = [1e16, 1.0, -1e16, -0.0, 2.5, -3.0];
                        let a = (0..rows * inner)
                            .map(|i| words[i as usize % words.len()])
                            .collect::<Vec<_>>();
                        let c = (0..inner * columns)
                            .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
                            .collect::<Vec<_>>();
                        let mut output =
                            vec![0xabcd_9876_1234_5678u64; (rows * columns) as usize + 2];
                        assert_eq!(
                            unsafe {
                                product(
                                    a.as_ptr() as u64,
                                    c.as_ptr() as u64,
                                    output.as_mut_ptr().add(1) as u64,
                                    rows * columns,
                                    columns,
                                    inner,
                                )
                            },
                            1
                        );
                        for row in 0..rows {
                            for column in 0..columns {
                                let mut sum = 0.0f64;
                                for k in 0..inner {
                                    let term = std::hint::black_box(
                                        a[(row * inner + k) as usize]
                                            * c[(k * columns + column) as usize],
                                    );
                                    sum = std::hint::black_box(sum + term);
                                }
                                assert_eq!(
                                    output[(row * columns + column) as usize + 1],
                                    sum.to_bits(),
                                    "{rows}x{inner}x{columns}, paired{paired}"
                                );
                            }
                        }
                        assert_eq!(output[0], 0xabcd_9876_1234_5678);
                        assert_eq!(output[output.len() - 1], output[0]);
                    }
                }
            }
            for (columns, inner) in [(0, 0), (0, u64::MAX), (u64::MAX, 0)] {
                // SAFETY: empty count must finish without division, traversal or access.
                assert_eq!(unsafe { product(0, 0, 0, 0, columns, inner) }, 1);
            }
        }
    }
}
