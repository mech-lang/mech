"""Use shared progress for the lone complete inward span as well as its paired form."""
from pathlib import Path

source = Path("hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/span_cycle.rs")
text = source.read_text()
old = """            b.switch_to_block(single);
        }
        ordered_selection::emit_range(b, self.comparison, scratch.data, first, last, data, stop);
"""
new = """            b.switch_to_block(single);
            let scratch_end = cell_pointer(b, scratch.data, end);
            emit_complete_ranges(b, self.comparison, out, [scratch_end], [data]);
        } else {
            ordered_selection::emit_range(b, self.comparison, scratch.data, first, last, data, stop);
        }
"""
assert text.count(old) == 1
text = text.replace(old, new)
old = """    let [low, second, end] = sources;
    let first_offset = b.ins().isub(low, second);
"""
new = """    let [low, second, end] = sources;
    emit_complete_ranges(b, comparison, low, [second, end], outputs);
}

fn emit_complete_ranges<const LANES: usize>(
    b: &mut FunctionBuilder<'_>,
    comparison: IntCC,
    low: Value,
    highs: [Value; LANES],
    outputs: [Value; LANES],
) {
    let first_offset = b.ins().isub(low, highs[0]);
"""
assert text.count(old) == 1
text = text.replace(old, new)
old = """    let [offset, high1, high2] = [(); 3].map(|_| b.append_block_param(body, types::I64));
    b.ins().jump(body, &[first_offset.into(), second.into(), end.into()]);
    b.switch_to_block(body);
"""
new = """    let offset = b.append_block_param(body, types::I64);
    let cursors = highs.map(|_| b.append_block_param(body, types::I64));
    let values = std::iter::once(first_offset)
        .chain(highs)
        .map(Into::into)
        .collect::<Vec<_>>();
    b.ins().jump(body, &values);
    b.switch_to_block(body);
"""
assert text.count(old) == 1
text = text.replace(old, new)
old = """    let high1 = step(b, high1, output_ends[0]);
    let high2 = step(b, high2, output_ends[1]);
    let next = b.ins().iadd_imm(offset, 8);
    b.ins().brif(next, body, &[next.into(), high1.into(), high2.into()], done, &[]);
"""
new = """    let cursors = cursors
        .into_iter()
        .zip(output_ends)
        .map(|(high, out)| step(b, high, out))
        .collect::<Vec<_>>();
    let next = b.ins().iadd_imm(offset, 8);
    let values = std::iter::once(next)
        .chain(cursors)
        .map(Into::into)
        .collect::<Vec<_>>();
    b.ins().brif(next, body, &values, done, &[]);
"""
assert text.count(old) == 1
source.write_text(text.replace(old, new))
