"""Generate the ordered eight-cell map lowering patch from its published parent."""
from difflib import unified_diff
from pathlib import Path
import sys

root = Path(sys.argv[1])
cells = Path("hosts/gpu/src/native_artifact/program/codegen/numeric_map_dots/cells.rs")
old = (root / cells).read_text()
start = old.index("/// Consume two consecutive F64 packs per iteration.")
end = old.index("\nfn window(", start)
new = old[:start] + """fn square_tile(
    b: &mut FunctionBuilder<'_>,
    context: &Context<'_>,
    path: &CellPath,
    masks: ResultMasks,
    streams: &[(bool, Value)],
    output: Value,
    offset: i32,
    sum: Value,
) -> Result<Value, NativeCompileError> {
    let flags = MemFlags::new();
    let inputs = streams
        .iter()
        .map(|&(broadcast, value)| {
            if broadcast {
                [value; 2]
            } else {
                let (first, second) =
                    b.ins().load_f64x2_pair(types::F64X2, flags, value, offset);
                [first, second]
            }
        })
        .collect::<Vec<_>>();
    let first = evaluate(b, context.captures, path, true, |_, i| inputs[i][0])?;
    let second = evaluate(b, context.captures, path, true, |_, i| inputs[i][1])?;
    debug_assert!(masks.high_words);
    masks.push_high_words(b, first, second);
    b.ins().store_f64x2_pair(flags, first, second, output, offset);
    let sum = super::paired_terms::add_pair(b, sum, first, first);
    Ok(super::paired_terms::add_pair(b, sum, second, second))
}

/// Consume eight cells per backedge by sharing the addresses of two
/// consecutive four-cell tiles. Each tile feeds the same ordered carry.
fn square_prefix(
    b: &mut FunctionBuilder<'_>,
    context: &Context<'_>,
    path: &CellPath,
    masks: ResultMasks,
    squares: MapSquares,
    prepared: &[streams::Prepared],
    row_reads: &[Option<Value>],
    packed: Value,
    columns: Value,
    row: Value,
    source_columns: Value,
    output: Value,
) -> Result<Value, NativeCompileError> {
    let zero = b.ins().iconst(types::I64, 0);
    let four_cell_prefix = b.ins().band_imm(columns, -4);
    let count = b.ins().select(packed, four_cell_prefix, zero);
    let bytes = b.ins().ishl_imm(count, 3);
    let wide_bytes = b.ins().band_imm(bytes, -64);
    let group = b.create_block();
    let remainder = b.create_block();
    let last_tile = b.create_block();
    let done = b.create_block();
    let at = b.append_block_param(group, types::I64);
    let sum = b.append_block_param(group, types::F64);
    let seed = b.use_var(squares.sum);
    let bases = prepared
        .iter()
        .zip(row_reads)
        .map(|(source, scalar)| {
            if let Some(value) = scalar {
                (true, b.ins().splat(types::F64X2, *value))
            } else {
                (false, source.row_base(b, row))
            }
        })
        .collect::<Vec<_>>();
    let row_index = b.ins().imul(row, source_columns);
    let displacement = b.ins().ishl_imm(row_index, 3);
    let destination = b.ins().iadd(output, displacement);
    let addresses = |b: &mut FunctionBuilder<'_>, at| {
        let streams = bases
            .iter()
            .map(|&(broadcast, value)| {
                let value = if broadcast { value } else { b.ins().iadd(value, at) };
                (broadcast, value)
            })
            .collect::<Vec<_>>();
        (streams, b.ins().iadd(destination, at))
    };
    let active = b.ins().icmp_imm(IntCC::NotEqual, wide_bytes, 0);
    b.ins().brif(active, group, &[zero.into(), seed.into()], remainder, &[]);
    b.switch_to_block(group);
    let (streams, output) = addresses(b, at);
    let sum = square_tile(b, context, path, masks, &streams, output, 0, sum)?;
    let sum = square_tile(b, context, path, masks, &streams, output, 32, sum)?;
    b.def_var(squares.sum, sum);
    let next = b.ins().iadd_imm(at, 64);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, wide_bytes);
    b.ins().brif(more, group, &[next.into(), sum.into()], remainder, &[]);
    b.switch_to_block(remainder);
    // At most one complete four-cell tile remains. The caller handles the
    // final zero to three cells through its checked pair and scalar paths.
    let tail = b.ins().icmp(IntCC::NotEqual, wide_bytes, bytes);
    b.ins().brif(tail, last_tile, &[], done, &[]);
    b.switch_to_block(last_tile);
    let (streams, output) = addresses(b, wide_bytes);
    let sum = b.use_var(squares.sum);
    let sum = square_tile(b, context, path, masks, &streams, output, 0, sum)?;
    b.def_var(squares.sum, sum);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    Ok(count)
}
""" + old[end:]
other = "    // Two packs per varying stream leave room for arithmetic and\n    // validation. Only unrecorded, ordered maps use this extra backedge."
assert new.count(other) == 1
new = new.replace(other, "    // Process each pair of packs before loading the next pair. Only\n    // unrecorded, ordered maps use this extra backedge.")
sys.stdout.writelines(
    unified_diff(old.splitlines(True), new.splitlines(True), fromfile="a/" + str(cells), tofile="b/" + str(cells))
)
