from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
source = path.read_text()
old = """    fn rows(&self, b: &mut FunctionBuilder<'_>, window: &Window, start: Value) {
        if let Some(batch) = self.row_batch(window) {
            return self.batched_rows(b, window, start, &batch);
        }
        let width = window.axes[0].size;
        let outer = &window.axes[1..];
        chunks"""
new = """    fn rectangular_rows(
        &self,
        b: &mut FunctionBuilder<'_>,
        start: Value,
        window: &Window,
        outer: &[Extent],
    ) {
        let Some((axis, inner)) = outer.split_last() else {
            self.row(b, start, window);
            return;
        };
        // Each admitted axis stride spans a complete inner rectangle.
        // Copy consecutive boundary slabs directly and descend only for
        // slabs inside this axis's extent.
        let before = axis.valid.start * axis.stride;
        let length = (axis.valid.end - axis.valid.start) * axis.stride;
        self.edge(b, start, before);
        let interior = b.ins().iadd_imm(start, before as i64);
        let after = chunks(b, interior, length, axis.stride, |b, slab| {
            self.rectangular_rows(b, slab, window, inner);
        });
        self.edge(b, after, (axis.size - axis.valid.end) * axis.stride);
    }

    fn rows(&self, b: &mut FunctionBuilder<'_>, window: &Window, start: Value) {
        if let Some(batch) = self.row_batch(window) {
            return self.batched_rows(b, window, start, &batch);
        }
        let width = window.axes[0].size;
        let outer = &window.axes[1..];
        if outer.len() > 1 {
            self.rectangular_rows(b, start, window, outer);
            return;
        }
        chunks"""
assert source.count(old) == 1
path.write_text(source.replace(old, new))
