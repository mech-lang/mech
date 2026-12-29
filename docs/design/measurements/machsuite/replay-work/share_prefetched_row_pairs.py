"""Share the current in-bounds read hints with the full-width pair schedule."""
from pathlib import Path

source = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel/padded_pairs.rs")
text = source.read_text()
hint = """        let hint = read_ahead(width, count).and_then(|(rows, bytes)| {
            let paired = rows & !1;
            (paired != 0).then(|| {
                let cutoff = b.ins().iadd_imm(output, (paired * 8) as i64);
                b.func.preserve_value_placement(cutoff);
                (cutoff, bytes as i64)
            })
        });
"""
body = """        if let Some((cutoff, bytes)) = hint {
            let warm = b.create_block();
            let next = b.create_block();
            let in_span = b.ins().icmp(IntCC::UnsignedLessThan, out, cutoff);
            b.ins().brif(in_span, warm, &[], next, &[]);
            b.switch_to_block(warm);
            // Hint only when both future rows are inside the linear spans.
            for distance in [bytes, bytes + stride] {
                for base in [weights, keys] {
                    let future = b.ins().iadd_imm(base, distance);
                    b.ins().prefetch_read(future);
                }
            }
            b.ins().jump(next, &[]);
            b.switch_to_block(next);
        }
"""
assert text.count(hint) == text.count(body) == 1
text = text.replace(hint, "        let hint = Self::pair_read_ahead(b, output, width, count);\n")
text = text.replace(body, "        Self::hint_pair(b, hint, out, [weights, keys], stride);\n")
anchor = "        let stride = (width * 8) as i64;\n        let bound ="
assert text.count(anchor) == 1
text = text.replace(anchor, "        let stride = (width * 8) as i64;\n"
                    "        let hint = Self::pair_read_ahead(b, output, width, count);\n        let bound =")
anchor = "        b.switch_to_block(row);\n\n        // Execute two full"
assert text.count(anchor) == 1
text = text.replace(anchor, "        b.switch_to_block(row);\n"
                    "        Self::hint_pair(b, hint, out, [weights, keys], stride);\n\n"
                    "        // Execute two full")
helper = """    fn pair_read_ahead(
        b: &mut FunctionBuilder<'_>,
        output: Value,
        width: u64,
        count: u64,
    ) -> Option<(Value, i64)> {
""" + hint.removeprefix("        let hint = ").removesuffix(";\n").join(("        ", "\n")) + """    }

    fn hint_pair(
        b: &mut FunctionBuilder<'_>,
        hint: Option<(Value, i64)>,
        out: Value,
        bases: [Value; 2],
        stride: i64,
    ) {
""" + body.replace("for base in [weights, keys]", "for base in bases") + """    }

"""
anchor = "impl Streams {\n"
assert text.count(anchor) == 1
source.write_text(text.replace(anchor, anchor + helper))
