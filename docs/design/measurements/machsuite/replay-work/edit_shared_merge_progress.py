"""Give paired inward selections a single byte position relative to their ends."""
from pathlib import Path

source = Path("hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/span_cycle.rs")
text = source.read_text()
start = text.index("// Both ranges have the same positive length.")
end = text.index("// When each side has a single cell", start)
text = text[:start] + """// Both ranges have the same positive length. With k cells emitted, the
// distance from the last unread cell to the first unread cell depends
// only on k. A shared offset therefore locates both low cells and both
// output cells, while each exclusive high cursor moves independently.
fn emit_neighbor_ranges(
    b: &mut FunctionBuilder<'_>,
    comparison: IntCC,
    sources: [Value; 3],
    outputs: [Value; 2],
) {
    let [low, second, end] = sources;
    let first_offset = b.ins().isub(low, second);
    let output_ends = outputs.map(|out| b.ins().isub(out, first_offset));
    let zero = b.ins().iconst(types::I64, 0);
    let cell_bytes = b.ins().iconst(types::I64, 8);
    b.func.preserve_value_placement(cell_bytes);
    let body = b.create_block();
    let done = b.create_block();
    let [offset, high1, high2] = [(); 3].map(|_| b.append_block_param(body, types::I64));
    b.ins().jump(body, &[first_offset.into(), second.into(), end.into()]);
    b.switch_to_block(body);
    let step = |b: &mut FunctionBuilder<'_>, high: Value, output_end: Value| {
        let flags = MemFlags::new();
        let low = b.ins().iadd(high, offset);
        let left = b.ins().load(types::I64, flags, low, 0);
        let right = b.ins().load(types::I64, flags, high, -8);
        let take_high = b.ins().icmp(comparison, right, left);
        let high_choice = b.ins().iconcat(right, cell_bytes);
        let low_choice = b.ins().iconcat(left, zero);
        let choice = b.ins().select(take_high, high_choice, low_choice);
        let (selected, retreat) = b.ins().isplit(choice);
        let out = b.ins().iadd(output_end, offset);
        b.ins().store(flags, selected, out, 0);
        b.ins().isub(high, retreat)
    };
    let high1 = step(b, high1, output_ends[0]);
    let high2 = step(b, high2, output_ends[1]);
    let next = b.ins().iadd_imm(offset, 8);
    b.ins().brif(next, body, &[next.into(), high1.into(), high2.into()], done, &[]);
    b.seal_block(body);
    b.switch_to_block(done);
    b.seal_block(done);
}

""" + text[end:]
source.write_text(text)

isle = Path("vendor/cranelift-codegen/src/isa/aarch64/inst.isle")
text = isle.read_text()
anchor = ";; Helpers for generating select instruction sequences.\n"
assert text.count(anchor) == 1
text = text.replace(anchor, """;; A zero-extended arm can read the architectural zero register directly.
(decl select_pair_regs (Value) ValueRegs)
(rule 1 (select_pair_regs (uextend _ value @ (value_type $I64)))
      (value_regs value (zero_reg)))
(rule (select_pair_regs value)
      (put_in_regs value))

""" + anchor)
for word in ("rn", "rm"):
    old = f"({word} ValueRegs (put_in_regs {word}))"
    assert text.count(old) == 1
    text = text.replace(old, f"({word} ValueRegs (select_pair_regs {word}))")
isle.write_text(text)
