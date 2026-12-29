from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program/codegen")
path = root / "numeric_map_dots/paired_terms.rs"
source = path.read_text()
lo = source.index("/// Four validated adjacent rows")
hi = source.index("/// Each bank and both reached endpoints", lo)
section = source[lo:hi]

def replace(before, after):
    global section
    assert section.count(before) == 1, before
    section = section.replace(before, after)

replace(
    """    four_rows(b, moving, shared, count, shared_is_left, |_, moving, row| {
        (moving, row as i32 * pitch)
    })""",
    """    let sums = four_rows(b, moving, shared, count, shared_is_left, |_, moving, row| {
        (moving, row as i32 * pitch)
    });
    scalar_rows(b, sums)""",
)
replace(
    """) -> [Value; 4] {
    let zero = b.ins().iconst(types::I64, 0);
    four_rows(b, zero, shared, count, false, |b, offset, row| {""",
    """) -> [Value; 4] {
    let sums = emit_four_contiguous_packs(b, rows, shared, count);
    scalar_rows(b, sums)
}

/// Keep the four ordered results in adjacent row pairs for packed consumers.
pub(in crate::native_artifact::program::codegen) fn emit_four_contiguous_packs(
    b: &mut FunctionBuilder<'_>,
    rows: [Value; 4],
    shared: Value,
    count: Value,
) -> [Value; 2] {
    let zero = b.ins().iconst(types::I64, 0);
    four_rows(b, zero, shared, count, false, |b, offset, row| {""",
)
replace(
    """    address: impl Fn(&mut FunctionBuilder<'_>, Value, usize) -> (Value, i32),
) -> [Value; 4] {""",
    """    address: impl Fn(&mut FunctionBuilder<'_>, Value, usize) -> (Value, i32),
) -> [Value; 2] {""",
)
replace(
    """    let [sum01, sum23] = <[Value; 2]>::try_from(b.block_params(done)).unwrap();
    [""",
    """    <[Value; 2]>::try_from(b.block_params(done)).unwrap()
}

fn scalar_rows(b: &mut FunctionBuilder<'_>, [sum01, sum23]: [Value; 2]) -> [Value; 4] {
    [""",
)
path.write_text(source[:lo] + section + source[hi:])

path = root / "numeric_product_rows.rs"
source = path.read_text()
old = """        let sums = paired_terms::emit_four_contiguous_streams(
            b, [row0, row1, row2, row3], right, inner,
        );
        let destination = address(b, output, at_row);
        for (row, value) in sums.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), value, destination, (row * 8) as i32);
        }"""
new = """        let rows = [row0, row1, row2, row3];
        if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
            let [first, second] = paired_terms::emit_four_contiguous_packs(b, rows, right, inner);
            let destination = address(b, output, at_row);
            // A full four-row band and one output column make both packs
            // adjacent. All four dots finish before the destination is written.
            b.ins().store_f64x2_pair(MemFlags::new(), first, second, destination, 0);
        } else {
            let sums = paired_terms::emit_four_contiguous_streams(b, rows, right, inner);
            let destination = address(b, output, at_row);
            for (row, value) in sums.into_iter().enumerate() {
                b.ins().store(MemFlags::new(), value, destination, (row * 8) as i32);
            }
        }"""
assert source.count(old) == 1
path.write_text(source.replace(old, new))

path = root / "numeric_dot_core_tests.rs"
source = path.read_text()
old = """        let sums = paired_terms::emit_four_contiguous_streams(&mut b, rows, right, count);
        for (row, sum) in sums.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), sum, output, (row * 8) as i32);
        }"""
new = """        let [first, second] = paired_terms::emit_four_contiguous_packs(&mut b, rows, right, count);
        b.ins().store_f64x2_pair(MemFlags::new(), first, second, output, 0);"""
assert source.count(old) == 1
path.write_text(source.replace(old, new))
