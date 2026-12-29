from pathlib import Path
root = Path("hosts/gpu/src/native_artifact/program")

def edit(body, old, new):
    assert body.count(old) == 1, old
    return body.replace(old, new)

state_file = root / "codegen/numeric_phase_reductions.rs"
state = state_file.read_text()
state = edit(state, """    pub sum: cranelift_frontend::Variable,
    pub valid: cranelift_frontend::Variable,
}""", """    pub sum: cranelift_frontend::Variable,
    pub valid: cranelift_frontend::Variable,
    pub(super) packed_tiles: i64,
}""")
state = edit(state, """    pub fn declare(b: &mut FunctionBuilder<'_>) -> Self {
        let sum = b.declare_var(types::F64);
        let valid = b.declare_var(types::I8);
        let state = Self { sum, valid };""", """    pub fn declare(b: &mut FunctionBuilder<'_>) -> Self {
        Self::with_tiles(b, 1)
    }

    pub fn declare_outlined(b: &mut FunctionBuilder<'_>) -> Self {
        Self::with_tiles(b, 2)
    }

    fn with_tiles(b: &mut FunctionBuilder<'_>, packed_tiles: i64) -> Self {
        let sum = b.declare_var(types::F64);
        let valid = b.declare_var(types::I8);
        let state = Self { sum, valid, packed_tiles };""")

leaf_file = root / "compact/linear_map_body.rs"
leaf = edit(leaf_file.read_text(), "let squares = fold_squares.then(|| MapSquares::declare(&mut b));",
                                   "let squares = fold_squares.then(|| MapSquares::declare_outlined(&mut b));")

cells_file = root / "codegen/numeric_map_dots/cells.rs"
cells = cells_file.read_text()
cells = edit(cells, """/// Consume two consecutive F64 packs per iteration. A packed inner
/// stride and the full group bound are checked once per row. Remaining
/// columns keep their existing pair/scalar path and its ordered carry.""", """/// Consume full four-cell tiles over the proved packed inner strides.
/// An outlined map shares the row addresses across two tiles per backedge.
/// The checked pair/scalar tail retains the same ordered accumulator.""")
cells = edit(cells, """    let full = b.ins().band_imm(columns, -4);""", """    let group_bytes = squares.packed_tiles * 32;
    let full = b.ins().band_imm(columns, -(group_bytes / 8));""")
cells = edit(cells, """    let inputs = bases
        .iter()
        .map(|&(broadcast, value)| {
            if broadcast {
                [value; 2]
            } else {
                let ptr = b.ins().iadd(value, at);
                let (first, second) = b.ins().load_f64x2_pair(types::F64X2, flags, ptr, 0);
                [first, second]
            }
        })
        .collect::<Vec<_>>();
    let first = evaluate(b, context.captures, path, true, |_, i| inputs[i][0])?;
    let second = evaluate(b, context.captures, path, true, |_, i| inputs[i][1])?;
    debug_assert!(masks.high_words);
    masks.push_high_words(b, first, second);
    let address = b.ins().iadd(destination, at);
    b.ins().store_f64x2_pair(flags, first, second, address, 0);
    let sum = super::paired_terms::add_pair(b, sum, first, first);
    let sum = super::paired_terms::add_pair(b, sum, second, second);
    b.def_var(squares.sum, sum);
    let next = b.ins().iadd_imm(at, 32);""", """    let mut addresses = vec![None; bases.len()];
    let mut destination_address = None;
    let mut sum = sum;
    debug_assert!(masks.high_words);
    for offset in (0..group_bytes as i32).step_by(32) {
        let inputs = bases
            .iter()
            .zip(&mut addresses)
            .map(|(&(broadcast, value), address)| {
                if broadcast {
                    [value; 2]
                } else {
                    let pointer = *address.get_or_insert_with(|| b.ins().iadd(value, at));
                    let (first, second) =
                        b.ins().load_f64x2_pair(types::F64X2, flags, pointer, offset);
                    [first, second]
                }
            })
            .collect::<Vec<_>>();
        let first = evaluate(b, context.captures, path, true, |_, i| inputs[i][0])?;
        let second = evaluate(b, context.captures, path, true, |_, i| inputs[i][1])?;
        masks.push_high_words(b, first, second);
        let address = *destination_address.get_or_insert_with(|| b.ins().iadd(destination, at));
        b.ins().store_f64x2_pair(flags, first, second, address, offset);
        sum = super::paired_terms::add_pair(b, sum, first, first);
        sum = super::paired_terms::add_pair(b, sum, second, second);
    }
    b.def_var(squares.sum, sum);
    let next = b.ins().iadd_imm(at, group_bytes);""")

for file, contents in [(state_file, state), (leaf_file, leaf), (cells_file, cells)]:
    file.write_text(contents)
