from difflib import unified_diff
from pathlib import Path
import sys

root = Path(sys.argv[1])
path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
old = (root / path).read_text()
new = old


def replace(before, after):
    global new
    assert new.count(before) == 1, before[:100]
    new = new.replace(before, after)


replace(
    "//! Emit packed signed arithmetic after checking the current immutable loans.\n",
    "//! Emit packed signed arithmetic after checking the current immutable loans.\nmod streamed_rows;\n",
)
replace(
    '''        at: Value,
        previous: Option<(&RowBatch, &[[Value; N]])>,
    ) -> Vec<[Value; N]> {
        debug_assert_eq!(N as u64 * 4, self.lane.group());
        let mut results: Vec<[Value; N]> = Vec::with_capacity(self.expression.cells.len());
        let mut origins = BTreeMap::new();
''',
    '''        previous: Option<(&RowBatch, &[[Value; N]])>,
        mut read: impl FnMut(&mut FunctionBuilder<'_>, usize, u32, Index) -> Value,
    ) -> Vec<[Value; N]> {
        debug_assert_eq!(N as u64 * 4, self.lane.group());
        let mut results: Vec<[Value; N]> = Vec::with_capacity(self.expression.cells.len());
''',
)
replace(
    "Some(self.narrow(b, input.get(), index, at, &mut origins))",
    "Some(read(b, i, input.get(), index))",
)
replace(
    "            let next = self.evaluate::<N>(b, row_at, batch.zip(values.as_deref()));",
    '''            let mut origins = BTreeMap::new();
            let next = self.evaluate::<N>(b, batch.zip(values.as_deref()), |b, _, input, index| {
                self.narrow(b, input, index, row_at, &mut origins)
            });''',
)
replace(
    """    let scratch = match window.packing {
        Packing::None => None,""",
    """    let stream = streamed_rows::Stream::derive(window);
    let packing = if stream.is_some() { Packing::None } else { window.packing };
    let scratch = match packing {
        Packing::None => None,""",
)
replace(
    """        if let Some(span) = &input.scan {
            let id = input.value.get();
            let destination""",
    """        if let Some(span) = &input.scan {
            let id = input.value.get();
            if stream.as_ref().is_some_and(|stream| stream.input == id) {
                continue;
            }
            let destination""",
)
replace(
    """    let zero = b.ins().iconst(types::I64, 0);
    bank.rows(&mut b, window, zero);""",
    """    if let Some(stream) = stream {
        stream.emit(&mut b, &bank, window, miss);
    } else {
        let zero = b.ins().iconst(types::I64, 0);
        bank.rows(&mut b, window, zero);
    }""",
)
source = Path("streamed-stencil-tiles.rs").read_text()
module = path.parent / "kernel/streamed_rows.rs"
assert not (root / module).exists()
for before, after, filename in ((old, new, path), ("", source, module)):
    sys.stdout.writelines(
        unified_diff(
            before.splitlines(True),
            after.splitlines(True),
            fromfile="a/" + str(filename) if before else "/dev/null",
            tofile="b/" + str(filename),
        )
    )
