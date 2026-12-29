"""Use a bulk clear and proved nonzero overlays for sparse affine fills."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/fill.rs")
source = path.read_text()
old = """impl Series {
    fn first(axis: Axis) -> Self {"""
new = """impl Series {
    fn is_zero(self) -> bool {
        self.start == 0 && self.step == 0
    }

    fn first(axis: Axis) -> Self {"""
assert source.count(old) == 1
source = source.replace(old, new)
old = """        for piece in &self.pieces {
            piece.emit(&mut b, output, self.width);
        }"""
new = """        let zero_cells = self
            .pieces
            .iter()
            .filter(|piece| piece.series.is_zero())
            .map(|piece| {
                let [rows, columns] = &piece.rect;
                (rows.end - rows.start) * (columns.end - columns.start)
            })
            .sum::<u64>();
        // The pieces cover the complete fixed extent. Clearing the entire
        // private buffer avoids strided zero loops and rewrites at most a
        // quarter of the cells when the nonzero pieces are overlaid.
        let bulk_zero = zero_cells >= self.count - self.count / 4;
        if bulk_zero {
            let byte = b.ins().iconst(types::I8, 0);
            let bytes = b.ins().iconst(types::I64, (self.count * 8) as i64);
            b.call_memset(module.target_config(), output, byte, bytes);
        }
        for piece in self.pieces.iter().filter(|piece| !bulk_zero || !piece.series.is_zero()) {
            piece.emit(&mut b, output, self.width);
        }"""
assert source.count(old) == 1
path.write_text(source.replace(old, new))
