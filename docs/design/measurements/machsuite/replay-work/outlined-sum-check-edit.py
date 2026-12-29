from pathlib import Path
root = Path("hosts/gpu/src/native_artifact/program")

def edit(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new)

file = root / "codegen/numeric_phase_reductions.rs"
text = file.read_text()
if "pub(super) packed_tiles" in text:
    text = edit(text, "    pub(super) packed_tiles: i64,","    pub(super) packed_tiles: i64,\n    pub(super) check_completed_sum: bool,")
    text = edit(text, "let state = Self { sum, valid, packed_tiles };",
                      "let state = Self { sum, valid, packed_tiles, check_completed_sum: false };")
else:
    text = edit(text, "    pub valid: cranelift_frontend::Variable,\n}","    pub valid: cranelift_frontend::Variable,\n    pub(super) check_completed_sum: bool,\n}")
    text = edit(text, "let state = Self { sum, valid };",
                      "let state = Self { sum, valid, check_completed_sum: false };")
text = edit(text, "    pub fn reset(self, b: &mut FunctionBuilder<'_>) {", """    pub fn check_sum_at_exit(mut self) -> Self {
        self.check_completed_sum = true;
        self
    }

    pub fn reset(self, b: &mut FunctionBuilder<'_>) {""")

leaf = root / "compact/linear_map_body.rs"
leaf_text = leaf.read_text()
constructor = "declare_outlined" if "MapSquares::declare_outlined" in leaf_text else "declare"
leaf_text = edit(leaf_text, f"    let squares = fold_squares.then(|| MapSquares::{constructor}(&mut b));",
"""    // The outlined producer owns a fresh +0 sum and visits the complete
    // rectangular result before it can publish either value.
    let squares = fold_squares.then(|| {
        """+f"MapSquares::{constructor}(&mut b).check_sum_at_exit()"+"""
    });""")

cells = root / "codegen/numeric_map_dots/cells.rs"
cell_text = cells.read_text()
line = "masks.push_high_words(b, first, second);"
assert cell_text.count(line) == 1
n = cell_text.rfind("\n", 0, cell_text.index(line)) + 1
indent = cell_text[n:cell_text.index(line)]
cell_text = edit(cell_text, indent + line, "\n".join([
    indent + "if !squares.check_completed_sum {",
    indent + "    " + line,
    indent + "}",
]))
cell_text = edit(cell_text, """        masks.push(b, result, vector);
        if let Some(squares) = squares {""", """        if !squares.is_some_and(|squares| squares.check_completed_sum) {
            masks.push(b, result, vector);
        }
        if let Some(squares) = squares {""")
cell_text = edit(cell_text, """    masks.validate(b, slow);
    if let Some(squares) = squares {""", """    if let Some(squares) = squares.filter(|squares| squares.check_completed_sum) {
        // No nonfinite cell can contribute a finite square. All terms
        // are nonnegative and the ordered sum starts at +0. Overflow from
        // finite cells declines as well, preserving the ordinary FP path.
        let sum = b.use_var(squares.sum);
        super::super::numeric_product_epilogues::finite(b, sum, false, slow);
    } else {
        masks.validate(b, slow);
    }
    if let Some(squares) = squares {""")
for path, content in [(file, text), (leaf, leaf_text), (cells, cell_text)]:
    path.write_text(content)
