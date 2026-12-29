from pathlib import Path


def replace_once(text, old, new):
    assert text.count(old) == 1, old
    return text.replace(old, new, 1)


directory = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds")
kernel = directory / "kernel.rs"
padded = directory / "kernel/padded_pairs.rs"
text = kernel.read_text()
start = text.index("fn following_prefix(")
end = text.index("// Short suffixes", start)
text = text[:start] + """fn prefix_keys<const ROWS: usize>(
    b: &mut FunctionBuilder<'_>,
    keys: Value,
    stride: i64,
    first_row: usize,
) -> [[Value; 2]; ROWS] {
    std::array::from_fn(|row| load_pair(b, keys, ((first_row + row) as i64 * stride) as i32))
}

fn following_prefix<const ROWS: usize>(
    b: &mut FunctionBuilder<'_>,
    keys: Value,
    stride: i64,
    more: Value,
) -> [[Value; 2]; ROWS] {
    let read = b.create_block();
    let ready = b.create_block();
    let result = [(); ROWS].map(|_| [(); 2].map(|_| b.append_block_param(ready, types::I64)));
    // The terminal edge never carries these arguments into another row.
    // Reuse the live base for its unused slots.
    let unused = vec![keys.into(); 2 * ROWS];
    b.ins().brif(more, read, &[], ready, &unused);
    b.switch_to_block(read);
    // The continuing edge proves the next batch is in the admitted
    // immutable key bank. The consumer validates the raw keys before
    // using them for indirect reads.
    let prefix = prefix_keys::<ROWS>(b, keys, stride, ROWS);
    let args: Vec<_> = prefix.as_flattened().iter().copied().map(Into::into).collect();
    b.ins().jump(ready, &args);
    b.switch_to_block(ready);
    result
}

""" + text[end:]
text = replace_once(text,
    "pending = continuing.map(|more| following_prefix(b, keys, stride, more));",
    "pending = continuing.map(|more| following_prefix::<1>(b, keys, stride, more)[0]);")

pairs = padded.read_text()
pairs = replace_once(pairs, "Streams, load_pair, read_ahead", "Streams, following_prefix, load_pair, prefix_keys, read_ahead")
pairs = replace_once(pairs, "    InstBuilder, MemFlags, Value,", "    BlockArg, InstBuilder, MemFlags, Value,")
pairs = replace_once(pairs, "        let term = self.zero_product(b);", """        let carried = hint
            .map(|_| [(); 2].map(|_| [(); 2].map(|_| b.append_block_param(row, types::I64))));
        let term = self.zero_product(b);""")
pairs = replace_once(pairs, """        b.ins()
            .jump(row, &[self.weights.into(), self.keys.into(), output.into()]);""", """        let mut start = vec![self.weights.into(), self.keys.into(), output.into()];
        if carried.is_some() {
            let first = prefix_keys::<2>(b, self.keys, stride, 0);
            start.extend(first.as_flattened().iter().copied().map(BlockArg::Value));
        }
        b.ins().jump(row, &start);""")
pairs = replace_once(pairs, "        let second_weights = b.ins().iadd_imm(weights, stride);", """        let continuing = carried.map(|_| b.ins().icmp(IntCC::NotEqual, out, last));
        let second_weights = b.ins().iadd_imm(weights, stride);""")
pairs = replace_once(pairs, """        let first_keys = streams.each_ref().map(|row| load_pair(b, row.keys, 0));
        let first_sum = self.paired_terms(b, bias, [first_a, first_b], &first_keys, bound);
        let next_weights = [next_a, next_b];""", """        let first_keys =
            carried.unwrap_or_else(|| streams.each_ref().map(|row| load_pair(b, row.keys, 0)));
        let first_sum = self.paired_terms(b, bias, [first_a, first_b], &first_keys, bound);
        let next_weights = [next_a, next_b];
        // The distant prefetch covers complete cache lines. Stage only
        // the next complete pair's raw keys after consuming this pair.
        let pending = continuing.map(|more| following_prefix::<2>(b, keys, stride, more));""")
pairs = replace_once(pairs, """        let more = b.ins().icmp(IntCC::NotEqual, out, last);
        let args = [weights, keys, tail].map(Into::into);
        b.ins().brif(more, row, &args, done, &args);""", """        let more = continuing.unwrap_or_else(|| b.ins().icmp(IntCC::NotEqual, out, last));
        let args = [weights, keys, tail].map(Into::into);
        let mut next_args = args.to_vec();
        if let Some(keys) = pending {
            next_args.extend(keys.as_flattened().iter().copied().map(BlockArg::Value));
        }
        b.ins().brif(more, row, &next_args, done, &args);""")

kernel.write_text(text)
padded.write_text(pairs)
