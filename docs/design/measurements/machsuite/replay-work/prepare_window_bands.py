from pathlib import Path
from sys import argv

source = Path(argv[1])
script = source.read_text()

def replace(old, new):
    global script
    assert script.count(old) == 1, old[:100]
    script = script.replace(old, new)

replace(
    '    mut body: impl FnMut(&mut FunctionBuilder<\'_>, Value),\n) -> Value {\n    let end = count',
    '    mut body: impl FnMut(&mut FunctionBuilder<\'_>, Value),\n) -> Value {\n    let end = count',
)
replace(
    '''    let stop = b.ins().iadd_imm(start, end as i64);
    let loop_body = b.create_block();''',
    '''    let stop = b.ins().iadd_imm(start, end as i64);
    chunk_loop(b, start, stop, width, body);
    stop
}

// Both endpoints must describe at least one complete chunk.
fn chunk_loop(
    b: &mut FunctionBuilder<'_>,
    start: Value,
    stop: Value,
    width: u64,
    mut body: impl FnMut(&mut FunctionBuilder<'_>, Value),
) {
    let loop_body = b.create_block();''',
)
replace(
    '''    b.switch_to_block(done);
    stop
}

// For an immutable window''',
    '''    b.switch_to_block(done);
}

// For an immutable window''',
)
begin = script.index('    fn row_batch(&self, window: &Window)')
end = script.index('    fn batched_rows(', begin)
batch = script[begin:end].replace(
    '    fn row_batch(&self, window: &Window) -> Option<RowBatch> {',
    '    fn for_window(window: &Window) -> Option<Self> {',
)
batch = batch.replace('self.expression.cells.len()', 'window.interior.cells.len()')
batch = batch.replace('''        let offsets = self
            .expression
            .cells''', '''        let offsets = window
            .interior
            .cells''')
batch = batch.replace('for cell in &self.expression.cells', 'for cell in &window.interior.cells')
assert 'self' not in batch.split('let invariants')[0]
batch = batch.replace(
    '''        let invariants = self
            .invariants
            .iter()
            .zip(used)
            .filter(|(value, live)| value.is_some() && *live)
            .count();''',
    '''        let invariants = window
            .interior
            .cells
            .iter()
            .zip(used)
            .filter(|(cell, live)| {
                *live && matches!(cell, Cell::Literal(_) | Cell::Load(_, Index::Literal(_)))
            })
            .count();''',
)
script = script[:begin] + script[end:]
replace('    fn bulk_rows(&self, height: u64, packing: Packing)', batch + '    fn bulk_rows(&self, height: u64, packing: Packing)')
replace('self.row_batch(window)', 'RowBatch::for_window(window)')
replace(
    '''struct Bank<'a> {''',
    '''// Keep one short run of checked rows close to its consumers. The moving
// span is exactly the original contiguous scan cut at complete row batches.
struct RowBands {
    input: u32,
    scan_start: u64,
    overlap: u64,
    height: u64,
    bytes: u32,
    batch: RowBatch,
}

impl RowBands {
    fn plan(window: &Window) -> Option<Self> {
        if window.lane != Lane::I16 || !matches!(window.packing, Packing::Output { .. }) {
            return None;
        }
        let batch = RowBatch::for_window(window)?;
        let [columns, rows] = window.axes.as_slice() else {
            return None;
        };
        let mut moving = window.inputs.iter().filter(|input| input.packed_offset.is_some());
        let input = moving.next()?;
        if moving.next().is_some()
            || window.interior.cells.iter().any(|cell| {
                matches!(cell, Cell::Load(source, Index::Literal(_)) if *source == input.value)
            })
        {
            // Invariant inputs must have already passed an independent check.
            return None;
        }
        let scan = input.scan.as_ref()?;
        let total_rows = rows.valid.end - rows.valid.start;
        let width = columns.size;
        let overlap = (scan.end - scan.start).checked_sub(total_rows * width)?;
        let capacity = super::proof::LOCAL_PACKED_BYTES / window.lane.bytes();
        let height = capacity.checked_sub(overlap)? / width / batch.rows * batch.rows;
        let body = height * width;
        if height >= total_rows || height < 2 * batch.rows || overlap > body / 8 {
            return None;
        }
        Some(Self {
            input: input.value.get(),
            scan_start: scan.start,
            overlap,
            height,
            bytes: ((body + overlap) * window.lane.bytes()) as u32,
            batch,
        })
    }
}

struct Bank<'a> {''',
)
replace(
    '''    fn batched_rows(''',
    '''    fn row_group(
        &self,
        b: &mut FunctionBuilder<'_>,
        row: Value,
        columns: &Extent,
        batch: &RowBatch,
    ) {
        for i in 0..batch.rows {
            let at = if i == 0 {
                row
            } else {
                b.ins().iadd_imm(row, i as i64 * batch.stride)
            };
            self.edge(b, at, columns.valid.start);
            let after = b.ins().iadd_imm(at, columns.valid.end as i64);
            self.edge(b, after, columns.size - columns.valid.end);
        }
        let inside = b.ins().iadd_imm(row, columns.valid.start as i64);
        self.interior(
            b,
            inside,
            columns.valid.end - columns.valid.start,
            Some(batch),
        );
    }

    fn banded_rows(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        window: &Window,
        bands: &RowBands,
        scratch: Value,
        miss: cranelift_codegen::ir::Block,
    ) {
        let columns = &window.axes[0];
        let rows = &window.axes[1].valid;
        let width = columns.size;
        let height = rows.end - rows.start;
        let first = rows.start * width;
        let end = rows.end * width;
        let remainder = height % bands.height;
        let tail = height % bands.batch.rows;

        let zero = b.ins().iconst(types::I64, 0);
        self.edge(b, zero, first);
        let first = b.ins().iconst(types::I64, first as i64);
        let end_at = b.ins().iconst(types::I64, end as i64);
        let advance = b.create_block();
        let at = b.append_block_param(advance, types::I64);
        let prepared = b.create_block();
        let band_end = b.append_block_param(prepared, types::I64);
        let done = b.create_block();
        b.ins().jump(advance, &[first.into()]);
        b.switch_to_block(advance);
        let shift = b.ins().isub(at, first);
        let from = b.ins().iadd_imm(shift, bands.scan_start as i64);
        let source = address(b, self.pointers[&bands.input], from);
        let full_end = b.ins().iadd_imm(at, (bands.height * width) as i64);
        let pack = |b: &mut FunctionBuilder<'_>, nrows, finish| {
            let count = nrows * width + bands.overlap;
            let bad = scan(b, source, 0..count, window.magnitude, Some(scratch), self.lane);
            // The caller discards the entire private output on a miss, even
            // when earlier bands already filled part of it.
            b.ins().brif(bad, miss, &[], prepared, &[finish]);
        };
        if remainder == 0 {
            pack(b, bands.height, full_end.into());
        } else {
            let full = b.create_block();
            let last = b.create_block();
            let fits = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, full_end, end_at);
            b.ins().brif(fits, full, &[], last, &[]);
            b.switch_to_block(full);
            pack(b, bands.height, full_end.into());
            b.switch_to_block(last);
            pack(b, remainder, end_at.into());
        }

        b.switch_to_block(prepared);
        // Rebase once per band. This is an integer address calculation
        // only. Every reached load still lands inside the initialized slot.
        let shift_bytes = b.ins().imul_imm(shift, self.lane.bytes() as i64);
        let packed = b.ins().isub(scratch, shift_bytes);
        self.packed.insert(bands.input, (packed, bands.scan_start));
        let bulk_at = b.ins().iconst(types::I64, (end - tail * width) as i64);
        let group_end = if tail == 0 {
            band_end
        } else {
            let full = b.ins().icmp(IntCC::UnsignedLessThan, band_end, bulk_at);
            b.ins().select(full, band_end, bulk_at)
        };

        // A final partial band can have fewer rows than one complete group.
        let after_groups = if remainder > 0 && remainder < bands.batch.rows {
            let groups = b.create_block();
            let after = b.create_block();
            let any = b.ins().icmp(IntCC::UnsignedLessThan, at, group_end);
            b.ins().brif(any, groups, &[], after, &[]);
            b.switch_to_block(groups);
            Some(after)
        } else {
            None
        };
        chunk_loop(b, at, group_end, bands.batch.rows * width, |b, row| {
            self.row_group(b, row, columns, &bands.batch);
        });
        if let Some(after) = after_groups {
            b.ins().jump(after, &[]);
            b.switch_to_block(after);
        }
        let more = b.ins().icmp(IntCC::UnsignedLessThan, band_end, end_at);
        b.ins().brif(more, advance, &[band_end.into()], done, &[]);
        b.switch_to_block(done);
        chunks(b, bulk_at, tail * width, width, |b, row| {
            self.row(b, row, window);
        });
        self.edge(b, end_at, window.count - end);
    }

    fn batched_rows(''',
)
begin = script.index('            for i in 0..batch.rows {', script.index('    fn batched_rows('))
end = script.index('        });', begin)
script = script[:begin] + '            self.row_group(b, row, columns, batch);\n' + script[end:]
replace(
    '''    let scratch = match window.packing {''',
    '''    let bands = RowBands::plan(window);
    let packing = bands.as_ref().map_or(window.packing, |bands| Packing::Stack {
        bytes: bands.bytes,
    });
    let scratch = match packing {''',
)
replace(
    '''    for input in &window.inputs {
        if let Some(span) = &input.scan''',
    '''    for input in &window.inputs {
        if bands.as_ref().is_some_and(|bands| bands.input == input.value.get()) {
            continue;
        }
        if let Some(span) = &input.scan''',
)
replace('    let bank = Bank {\n        output,\n        lane: window.lane,', '    let mut bank = Bank {\n        output,\n        lane: window.lane,')
replace(
    '''    let zero = b.ins().iconst(types::I64, 0);
    bank.rows(&mut b, window, zero);''',
    '''    if let Some(bands) = &bands {
        bank.banded_rows(&mut b, window, bands, scratch.expect("planned row band"), miss);
    } else {
        let zero = b.ins().iconst(types::I64, 0);
        bank.rows(&mut b, window, zero);
    }''',
)
Path('band-local-kernel.rs').write_text(script)
proof = source.with_name('proof.rs').read_text()
assert proof.count('const LOCAL_PACKED_BYTES') == 1
Path('band-local-proof.rs').write_text(proof.replace('const LOCAL_PACKED_BYTES', 'pub(super) const LOCAL_PACKED_BYTES'))
