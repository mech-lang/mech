from pathlib import Path
import subprocess
import sys

baseline, = sys.argv[1:]
root = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds")

def original(name):
    return subprocess.check_output(["git", "show", f"{baseline}:{root / name}"], text=True)

paired = root / "kernel/padded_pairs.rs"
paired.write_text(original("kernel/padded_pairs.rs"))

kernel = root / "kernel.rs"
text = kernel.read_text()
old = original("kernel.rs")
start = old.index("// Leave short streams alone.")
stop = old.index("fn address(", start)
first = text.index("// Amortize the prologue")
last = text.index("fn address(", first)
text = text[:first] + old[start:stop] + text[last:]
first = text.index("fn prefix_keys<")
last = text.index("// Short suffixes can keep", first)
text = text[:first] + """fn following_prefix(
    b: &mut FunctionBuilder<'_>,
    keys: Value,
    stride: i64,
    more: Value,
) -> [Value; 2] {
    let read = b.create_block();
    let ready = b.create_block();
    let result = [(); 2].map(|_| b.append_block_param(ready, types::I64));
    // The terminal edge never carries these arguments into another row.
    // Reuse the live base for its unused slots.
    b.ins().brif(more, read, &[], &[keys.into(); 2]);
    b.switch_to_block(read);
    // The continuing edge proves that the next row is in the admitted
    // immutable key bank. The consumer validates these raw keys before
    // using them for indirect reads.
    let prefix = load_pair(b, keys, stride as i32);
    b.ins().jump(ready, &prefix.map(Into::into));
    b.switch_to_block(ready);
    result
}

""" + text[last:]

def swap(a, b):
    global text
    assert text.count(a) == 1, a
    text = text.replace(a, b)

# Keep the existing branch targets on the fixed path.
swap("b.ins().brif(more, read, &[], &[keys.into(); 2]);",
     "b.ins().brif(more, read, &[], ready, &[keys.into(); 2]);")
swap(
"""        let carried = (pipeline && carry_prefix(width, count)).then(|| {
            b.func.preserve_value_placement(last);
            [(); 2].map(|_| b.append_block_param(row, types::I64))
        });
""",
"""        let hint = pipeline.then(|| read_ahead(width, count)).flatten();
        // The scalar streamed suffix independently uses an integer bank.
        // Its short key carry can reuse the old prefix registers.
        let carry = hint.is_some() && streamed_keys(width, count, self.length);
        let lookahead = hint.filter(|_| !carry).map(|(rows, bytes)| {
            let cutoff = b.ins().iadd_imm(output, (rows * 8) as i64);
            b.func.preserve_value_placement(cutoff);
            (cutoff, bytes)
        });
        if hint.is_some() {
            b.func.preserve_value_placement(last);
        }
        let carried = carry.then(|| [(); 2].map(|_| b.append_block_param(row, types::I64)));
""")
swap("let [first] = prefix_keys::<1>(b, self.keys, stride, 0);",
     "let first = load_pair(b, self.keys, 0);")
swap(
"""        b.ins().jump(row, &start);
        b.switch_to_block(row);
        let continuing = carried.map(|_| b.ins().icmp(IntCC::NotEqual, out, last));""",
"""        b.ins().jump(row, &start);
        b.switch_to_block(row);
        if let Some((cutoff, bytes)) = lookahead {
            let hint = b.create_block();
            let compute = b.create_block();
            let valid = b.ins().icmp(IntCC::UnsignedLessThan, out, cutoff);
            b.ins().brif(valid, hint, &[], compute, &[]);
            b.switch_to_block(hint);
            for base in [weights, keys] {
                let future = b.ins().iadd_imm(base, bytes as i64);
                b.ins().prefetch_read(future);
            }
            b.ins().jump(compute, &[]);
            b.switch_to_block(compute);
        }
        let continuing = carried.map(|_| b.ins().icmp(IntCC::NotEqual, out, last));""")
swap(
"""                    pending = continuing.map(|more| {
                        let [keys] = following_prefix::<1>(b, keys, stride, more);
                        keys
                    });""",
"""                    pending = continuing.map(|more| following_prefix(b, keys, stride, more));""")
kernel.write_text(text)

tests = root / "tests.rs"
text = tests.read_text()
existing = original("tests.rs")
lo = existing.index("#[test]\nfn fixed_fold_read_ahead_stays_inside_both_linear_spans()")
hi = existing.index("#[test]\nfn fixed_fold_preserves_scalar_order")
position = text.index("#[test]\nfn carried_keys_keep_the_exact_tail")
text = text[:position] + existing[lo:hi] + text[position:]
text = text.replace("assert!(kernel::carry_prefix(width as u64, rows as u64));",
                    "assert!(kernel::read_ahead(width as u64, rows as u64).is_some());")
text = text.replace("(14, 10, 16384)]", "(14, 11, 16384)]")
tests.write_text(text)
