//! Exact-bit native transpose over runtime-admitted typed banks.
use super::numeric_binary::address;
use cranelift_codegen::ir::{
    Block, ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;

pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    count: Value,
    output_columns: Value,
    input_columns: Value,
    done: Block,
) {
    emit_cells(
        b,
        count,
        output_columns,
        input_columns,
        done,
        |b, from, to| {
            copy_f64(b, input, output, from, to);
        },
    );
}

fn copy_f64(b: &mut FunctionBuilder<'_>, input: Value, output: Value, from: Value, to: Value) {
    let from = address(b, input, from);
    let to = address(b, output, to);
    let word = b.ins().load(types::I64, MemFlags::new(), from, 0);
    b.ins().store(MemFlags::new(), word, to, 0);
}

/// Transpose coordinates for an operation's exact allocated element layout.
pub(in crate::native_artifact::program) fn emit_cells<R>(
    b: &mut FunctionBuilder<'_>,
    count: Value,
    output_columns: Value,
    input_columns: Value,
    done: Block,
    copy: impl FnOnce(&mut FunctionBuilder<'_>, Value, Value) -> R,
) -> R {
    let header = b.create_block();
    let body = b.create_block();
    b.append_block_param(header, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(header, &[zero.into()]);
    b.switch_to_block(header);
    let index = b.block_params(header)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    // A nonempty admitted product guarantees nonzero axes. Empty matrices
    // take the header's done edge before any division, load or store.
    let row = b.ins().udiv(index, output_columns);
    let column = b.ins().urem(index, output_columns);
    let source = b.ins().imul(column, input_columns);
    let source = b.ins().iadd(source, row);
    let result = copy(b, source, index);
    let next = b.ins().iadd_imm(index, 1);
    b.ins().jump(header, &[next.into()]);
    result
}

/// Traverse a standalone transpose by destination rows. Both axes and the
/// typed backing spans have already passed the caller's shape checks.
pub(in crate::native_artifact::program) fn emit_rows(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    count: Value,
    output_columns: Value,
    input_columns: Value,
    done: Block,
) {
    let rows = b.create_block();
    let begin = b.create_block();
    let cells = b.create_block();
    let source_start = b.append_block_param(rows, types::I64);
    let target_start = b.append_block_param(rows, types::I64);
    let source = b.append_block_param(cells, types::I64);
    let target = b.append_block_param(cells, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(rows, &[zero.into(), zero.into()]);
    b.switch_to_block(rows);
    let more_rows = b.ins().icmp(IntCC::UnsignedLessThan, target_start, count);
    b.ins().brif(more_rows, begin, &[], done, &[]);

    // The admitted count is the product of the two axes. Each destination
    // row reads one source column, with contiguous stores and strided loads.
    b.switch_to_block(begin);
    let target_end = b.ins().iadd(target_start, output_columns);
    let next_row = b.ins().iadd_imm(source_start, 1);
    b.ins()
        .jump(cells, &[source_start.into(), target_start.into()]);

    b.switch_to_block(cells);
    copy_f64(b, input, output, source, target);
    let next_source = b.ins().iadd(source, input_columns);
    let next_target = b.ins().iadd_imm(target, 1);
    let more_cells = b
        .ins()
        .icmp(IntCC::UnsignedLessThan, next_target, target_end);
    b.ins().brif(
        more_cells,
        cells,
        &[next_source.into(), next_target.into()],
        rows,
        &[next_row.into(), next_target.into()],
    );
}

/// Copy even fixed rectangles in two-by-two tiles using the admitted pitches.
/// The two vector loads read adjacent cells in each input row. Interleaving
/// their bits yields two contiguous stores in the transposed output rows.
pub(in crate::native_artifact::program) fn emit_fixed_pairs(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    [rows, columns]: [u64; 2],
    done: Block,
) {
    let input_pitch = (rows * 8) as i32;
    let output_pitch = (columns * 8) as i32;
    let bands = b.create_block();
    let tiles = b.create_block();
    let input_start = b.append_block_param(bands, types::I64);
    let output_start = b.append_block_param(bands, types::I64);
    let remaining = b.append_block_param(bands, types::I64);
    let source = b.append_block_param(tiles, types::I64);
    let target = b.append_block_param(tiles, types::I64);
    let initial = b.ins().iconst(types::I64, (rows / 2) as i64);
    let args = [input, output, initial];
    b.ins().jump(bands, &args.map(Into::into));

    b.switch_to_block(bands);
    let target_end = b.ins().iadd_imm(output_start, i64::from(output_pitch));
    b.ins()
        .jump(tiles, &[input_start.into(), output_start.into()]);

    b.switch_to_block(tiles);
    let top = b.ins().load(types::F64X2, MemFlags::new(), source, 0);
    let bottom = b
        .ins()
        .load(types::F64X2, MemFlags::new(), source, input_pitch);
    let [first, second] = interleave(b, top, bottom);
    b.ins().store(MemFlags::new(), first, target, 0);
    b.ins().store(MemFlags::new(), second, target, output_pitch);
    let next_source = b.ins().iadd_imm(source, 2 * i64::from(input_pitch));
    let next_target = b.ins().iadd_imm(target, 16);
    let more_tiles = b
        .ins()
        .icmp(IntCC::UnsignedLessThan, next_target, target_end);
    let next_band = b.create_block();
    b.ins().brif(
        more_tiles,
        tiles,
        &[next_source.into(), next_target.into()],
        next_band,
        &[],
    );

    b.switch_to_block(next_band);
    let input_start = b.ins().iadd_imm(input_start, 16);
    let output_start = b.ins().iadd_imm(output_start, 2 * i64::from(output_pitch));
    let remaining = b.ins().iadd_imm(remaining, -1);
    let again = [input_start, output_start, remaining];
    b.ins()
        .brif(remaining, bands, &again.map(Into::into), done, &[]);
}

/// Transpose an exclusive, admitted even square. Each off-diagonal tile
/// exchanges with its partner across the diagonal. Load both before writing.
/// The diagonal tiles only exchange their two off-diagonal scalar words.
pub(in crate::native_artifact::program) fn emit_square_in_place(
    b: &mut FunctionBuilder<'_>,
    data: Value,
    extent: u64,
    done: Block,
) {
    let pitch = (extent * 8) as i32;
    let span = 2 * i64::from(pitch);
    let bands = b.create_block();
    let pairs = b.create_block();
    let advance = b.create_block();
    let diagonal = b.append_block_param(bands, types::I64);
    let bands_left = b.append_block_param(bands, types::I64);
    let across = b.append_block_param(pairs, types::I64);
    let down = b.append_block_param(pairs, types::I64);
    let pairs_left = b.append_block_param(pairs, types::I64);
    let initial = b.ins().iconst(types::I64, (extent / 2) as i64);
    b.ins().jump(bands, &[data.into(), initial.into()]);

    b.switch_to_block(bands);
    let flags = MemFlags::new();
    let east = b.ins().load(types::I64, flags, diagonal, 8);
    let south = b.ins().load(types::I64, flags, diagonal, pitch);
    b.ins().store(flags, south, diagonal, 8);
    b.ins().store(flags, east, diagonal, pitch);
    let remaining = b.ins().iadd_imm(bands_left, -1);
    let first_across = b.ins().iadd_imm(diagonal, 16);
    let first_down = b.ins().iadd_imm(diagonal, span);
    let args = [first_across, first_down, remaining];
    b.ins()
        .brif(remaining, pairs, &args.map(Into::into), done, &[]);

    b.switch_to_block(pairs);
    let north_top = b.ins().load(types::F64X2, flags, across, 0);
    let north_bottom = b.ins().load(types::F64X2, flags, across, pitch);
    let south_top = b.ins().load(types::F64X2, flags, down, 0);
    let south_bottom = b.ins().load(types::F64X2, flags, down, pitch);
    let [top, bottom] = interleave(b, north_top, north_bottom);
    b.ins().store(flags, top, down, 0);
    b.ins().store(flags, bottom, down, pitch);
    let [top, bottom] = interleave(b, south_top, south_bottom);
    b.ins().store(flags, top, across, 0);
    b.ins().store(flags, bottom, across, pitch);
    let next = [
        b.ins().iadd_imm(across, 16),
        b.ins().iadd_imm(down, span),
        b.ins().iadd_imm(pairs_left, -1),
    ];
    b.ins()
        .brif(next[2], pairs, &next.map(Into::into), advance, &[]);

    b.switch_to_block(advance);
    let diagonal = b.ins().iadd_imm(diagonal, span + 16);
    b.ins().jump(bands, &[diagonal.into(), remaining.into()]);
}

pub(super) fn interleave(b: &mut FunctionBuilder<'_>, a: Value, c: Value) -> [Value; 2] {
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let a = b.ins().bitcast(types::I8X16, flags, a);
    let c = b.ins().bitcast(types::I8X16, flags, c);
    [
        [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23],
        [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31],
    ]
    .map(|lanes: [u8; 16]| {
        let mask = b
            .func
            .dfg
            .immediates
            .push(ConstantData::from(lanes.as_slice()));
        let joined = b.ins().shuffle(a, c, mask);
        b.ins().bitcast(types::F64X2, flags, joined)
    })
}
