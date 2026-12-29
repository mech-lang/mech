from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/codegen/numeric_product_rows.rs")
source = path.read_text()
old = """    b.switch_to_block(nonempty);
    let rows = b.ins().udiv(count, columns);"""
new = """    b.switch_to_block(nonempty);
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
    let rows = b.ins().udiv(count, columns);"""
assert source.count(old) == 1
source = source.replace(old, new)
old = """/// Contract one admitted column, then finish each output in its current"""
new = """/// Advance the admitted source and destination spans together. Each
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

/// Contract one admitted column, then finish each output in its current"""
assert source.count(old) == 1
source = source.replace(old, new)
old = """    if step == PRODUCT_TILE_ROWS && !transposed_left && epilogue.is_none()
        && nan_cancelled.is_none() && !wide_dense_tiles"""
new = """    if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && step == PRODUCT_TILE_ROWS && !transposed_left && epilogue.is_none()
        && nan_cancelled.is_none() && !wide_dense_tiles"""
assert source.count(old) == 1
source = source.replace(old, new)
begin = source.index("        let rows = [row0, row1, row2, row3];")
end = source.index("        b.ins().jump(next_rows", begin)
source = source[:begin] + """        let sums = paired_terms::emit_four_contiguous_streams(
            b, [row0, row1, row2, row3], right, inner,
        );
        let destination = address(b, output, at_row);
        for (row, value) in sums.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), value, destination, (row * 8) as i32);
        }
""" + source[end:]
path.write_text(source)
