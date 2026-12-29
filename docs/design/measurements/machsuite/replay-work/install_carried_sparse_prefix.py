from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds")

def rewrite(name, edits):
    file = root / name
    text = file.read_text()
    for old, new in edits:
        assert text.count(old) == 1, (name, old)
        text = text.replace(old, new)
    file.write_text(text)

rewrite("kernel.rs", [
    ("""// Leave short streams alone. For longer ones issue both hints about four
// cache lines ahead, rounded up to the next row boundary. The fixed fold
// has already proved count * width accessible words in each linear bank.
// The returned limit is exclusive, so the final hint names the first word
// of the last complete row. No key is used to compute a hint address.
pub(super) fn read_ahead(width: u64, count: u64) -> Option<(u64, u64)> {
    const LINE_BYTES: u64 = 128;
    if !(4..=MAX_UNROLLED_TERMS).contains(&width) {
        return None;
    }
    let stride = width * 8;
    let lead = (4 * LINE_BYTES).div_ceil(stride);
    (count >= 2 * lead).then(|| (count - lead, lead * stride))
}""",
     """// Amortize the prologue and the extra carried registers over streams
// with at least eight Apple Silicon cache lines, rounded up to whole rows.
pub(super) fn carry_prefix(width: u64, count: u64) -> bool {
    (4..=MAX_UNROLLED_TERMS).contains(&width)
        && count >= 2 * 512_u64.div_ceil(width * 8)
}"""),
    ("""// Short suffixes can keep their decoded keys in integer registers.""",
     """fn prefix_keys<const ROWS: usize>(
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
    let unused = b.ins().iconst(types::I64, 0);
    let unused = vec![unused.into(); 2 * ROWS];
    b.ins().brif(more, read, &[], ready, &unused);
    b.switch_to_block(read);
    // The continuing edge proves that every next row is in the admitted
    // immutable key bank. These are raw linear reads. Only the consumer
    // checks and dereferences the keys, in the original source order.
    let keys = prefix_keys::<ROWS>(b, keys, stride, ROWS);
    let arguments: Vec<_> = keys.as_flattened().iter().copied().map(Into::into).collect();
    b.ins().jump(ready, &arguments);
    b.switch_to_block(ready);
    result
}

// Short suffixes can keep their decoded keys in integer registers."""),
    ("""        prefetch: bool,
        zero_product: Option<Value>,
    ) {
        let row = b.create_block();""",
     """        pipeline: bool,
        zero_product: Option<Value>,
    ) {
        let row = b.create_block();"""),
    ("""        let last = b.ins().iadd_imm(output, ((count - 1) * 8) as i64);
        let lookahead =
            prefetch
                .then(|| read_ahead(width, count))
                .flatten()
                .map(|(rows, bytes)| {
                    let cutoff = b.ins().iadd_imm(output, (rows * 8) as i64);
                    b.func.preserve_value_placement(cutoff);
                    (cutoff, bytes)
                });
        if lookahead.is_some() {
            // Both limits are invariant while the output cursor advances.
            b.func.preserve_value_placement(last);
        }""",
     """        let last = b.ins().iadd_imm(output, ((count - 1) * 8) as i64);
        let stride = (width * 8) as i64;
        let carried = (pipeline && carry_prefix(width, count)).then(|| {
            b.func.preserve_value_placement(last);
            [(); 2].map(|_| b.append_block_param(row, types::I64))
        });"""),
    ("""        b.ins()
            .jump(row, &[self.weights.into(), self.keys.into(), output.into()]);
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
        }""",
     """        let mut start = vec![self.weights.into(), self.keys.into(), output.into()];
        if carried.is_some() {
            let [first] = prefix_keys::<1>(b, self.keys, stride, 0);
            start.extend(first.map(cranelift_codegen::ir::BlockArg::Value));
        }
        b.ins().jump(row, &start);
        b.switch_to_block(row);
        let continuing = carried.map(|_| b.ins().icmp(IntCC::NotEqual, out, last));
        let pending = continuing.map(|more| {
            let [keys] = following_prefix::<1>(b, keys, stride, more);
            keys
        });"""),
    ("""                let first_keys = pair(b, lane, &tail_keys);
                let second_keys = if lane == 0 {""",
     """                let first_keys = if lane == 0 {
                    carried.unwrap_or_else(|| pair(b, lane, &tail_keys))
                } else {
                    pair(b, lane, &tail_keys)
                };
                let second_keys = if lane == 0 {"""),
    ("""        let stride = (width * 8) as i64;
        let weights = b.ins().iadd_imm(weights, stride);
        let keys = b.ins().iadd_imm(keys, stride);
        let next = b.ins().iadd_imm(out, 8);
        let more = b.ins().icmp(IntCC::NotEqual, out, last);
        b.ins().brif(
            more,
            row,
            &[weights.into(), keys.into(), next.into()],
            done,
            &[],
        );""",
     """        let weights = b.ins().iadd_imm(weights, stride);
        let keys = b.ins().iadd_imm(keys, stride);
        let next = b.ins().iadd_imm(out, 8);
        let more = continuing.unwrap_or_else(|| b.ins().icmp(IntCC::NotEqual, out, last));
        let mut arguments = vec![weights.into(), keys.into(), next.into()];
        if let Some(keys) = pending {
            arguments.extend(keys.map(cranelift_codegen::ir::BlockArg::Value));
        }
        b.ins().brif(more, row, &arguments, done, &[]);"""),
    ("""        let prefetch = cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().name() == "aarch64";
        self.emit(&mut b, entry, prefetch);""",
     """        let apple_silicon = cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().name() == "aarch64";
        self.emit(&mut b, entry, apple_silicon);"""),
    ("""    fn emit(&self, b: &mut FunctionBuilder<'_>, entry: Block, prefetch: bool) {""",
     """    fn emit(&self, b: &mut FunctionBuilder<'_>, entry: Block, apple_silicon: bool) {"""),
    ("""            if prefetch
                && width >= 8""",
     """            if apple_silicon
                && width >= 8"""),
    ("""streams.fixed(b, out, seed, width, self.count, prefetch, None);""",
     """streams.fixed(b, out, seed, width, self.count, apple_silicon, None);"""),
])

rewrite("kernel/padded_pairs.rs", [
    ("use super::{PADDING_PREFIX, Streams, load_pair, read_ahead};",
     "use super::{PADDING_PREFIX, Streams, carry_prefix, following_prefix, load_pair, prefix_keys};"),
    ("""        let hint = read_ahead(width, count).and_then(|(rows, bytes)| {
            let paired = rows & !1;
            (paired != 0).then(|| {
                let cutoff = b.ins().iadd_imm(output, (paired * 8) as i64);
                b.func.preserve_value_placement(cutoff);
                (cutoff, bytes as i64)
            })
        });""",
     """        let carried = carry_prefix(width, count)
            .then(|| [(); 2].map(|_| [(); 2].map(|_| b.append_block_param(row, types::I64))));"""),
    ("""        b.ins()
            .jump(row, &[self.weights.into(), self.keys.into(), output.into()]);
        b.switch_to_block(row);
        if let Some((cutoff, bytes)) = hint {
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
        }""",
     """        let mut start = vec![self.weights.into(), self.keys.into(), output.into()];
        if carried.is_some() {
            let first = prefix_keys::<2>(b, self.keys, stride, 0);
            start.extend(first.as_flattened().iter().copied().map(cranelift_codegen::ir::BlockArg::Value));
        }
        b.ins().jump(row, &start);
        b.switch_to_block(row);
        let continuing = carried.map(|_| b.ins().icmp(IntCC::NotEqual, out, last));
        let pending = continuing.map(|more| following_prefix::<2>(b, keys, stride, more));"""),
    ("""        let first_keys = streams.each_ref().map(|row| load_pair(b, row.keys, 0));""",
     """        let first_keys = carried.unwrap_or_else(|| streams.each_ref().map(|row| load_pair(b, row.keys, 0)));"""),
    ("""        let more = b.ins().icmp(IntCC::NotEqual, out, last);
        let args = [weights, keys, tail].map(Into::into);
        b.ins().brif(more, row, &args, done, &args);""",
     """        let more = continuing.unwrap_or_else(|| b.ins().icmp(IntCC::NotEqual, out, last));
        let args = [weights, keys, tail].map(Into::into);
        let mut next = args.to_vec();
        if let Some(keys) = pending {
            next.extend(keys.as_flattened().iter().copied().map(cranelift_codegen::ir::BlockArg::Value));
        }
        b.ins().brif(more, row, &next, done, &args);"""),
])

tests = root / "tests.rs"
text = tests.read_text()
first = text.index("#[test]\nfn fixed_fold_read_ahead_stays_inside_both_linear_spans()")
last = text.index("#[test]\nfn fixed_fold_preserves_scalar_order", first)
new = """#[test]
fn carried_keys_keep_the_exact_tail_and_fail_at_their_own_row() {
    for (width, rows, length) in [(4usize, 33usize, 7usize), (8, 18, 7), (10, 17, 7), (14, 10, 16384)] {
        let cells = width * rows;
        assert!(kernel::carry_prefix(width as u64, rows as u64));
        let source = format!(r#"#Block(data<[f64]:{cells},1>, keys<[u64]:{cells},1>, samples<[f64]:{length},1>, first<u64>) => <f64>
  | :Step(at<u64>, sum<f64>)
  | :Done(sum<f64>).
#Block(data, keys, samples, first) -> :Step(first, 0.5)
  :Step(at, sum)
    | at < first + {width}u64 -> {{
        term := data[at] * samples[keys[at] + 1u64]
      }} -> :Step(at + 1u64, sum + term)
    | * -> :Done(sum)
  :Done(sum) => sum.

[#Block(data<[f64]:{cells},1>, keys<[u64]:{cells},1>, samples<[f64]:{length},1>, (i - 1u64) * {width}u64 + 1u64) | i <- 1u64..={rows}u64]
"#);
        let samples: Vec<_> = (0..length).map(|i| -2.5 + (i % 9) as f64).collect();
        let mut weights = vec![0.0; cells];
        let mut keys = vec![0; cells];
        for row in 0..rows {
            let active = (row + width / 2) % (width + 1);
            for at in 0..active {
                weights[row * width + at] = [1.0e20, -0.0, -1.0e20, 3.0][(row + at) % 4];
                keys[row * width + at] = ((row + at + i32::MAX as usize) % length) as u64;
            }
        }
        let reference: Vec<_> = (0..rows)
            .map(|row| (row * width..(row + 1) * width).fold(0.5, |sum, at| {
                sum + weights[at] * samples[keys[at] as usize]
            }))
            .collect();

        for form in forms(&source) {
            let fold = derive(&form).expect("immutable fixed row spans");
            assert_eq!(fold.count, rows as u64);
            assert_eq!(fold.terms, cells as u64);
            let mut module = JITModule::new(
                JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
            );
            let id = fold.define(&mut module).unwrap();
            module.finalize_definitions().unwrap();
            type Entry = unsafe extern "C" fn(*mut f64, *const f64, *const u64, *const f64) -> u64;
            // The three inputs and destination have the exact admitted spans.
            let call: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
            let run = |out: &mut [f64], keys: &[u64]| unsafe {
                call(out.as_mut_ptr(), weights.as_ptr(), keys.as_ptr(), samples.as_ptr())
            };
            let mut out = vec![f64::NAN; rows + 1];
            let expect_all = |actual: &[f64], expected: &[f64]| {
                for (value, expected) in actual.iter().zip(expected) {
                    assert_eq!(value.to_bits(), expected.to_bits());
                }
            };
            assert_eq!(run(&mut out, &keys), 0);
            expect_all(&out, &reference);
            assert!(out[rows].is_nan());
            for row in [2, rows - 1] {
                let at = row * width + 1;
                let saved = keys[at];
                for bad in [length as u64, u64::MAX] {
                    keys[at] = bad;
                    out.fill(f64::NAN);
                    assert_ne!(run(&mut out, &keys), 0, "{width} {rows} {at}");
                    // The first two rows finish even when the raw keys of
                    // the following row were already carried into the loop.
                    expect_all(&out[..2], &reference[..2]);
                    assert!(out[row..].iter().all(|value| value.is_nan()));
                }
                keys[at] = saved;
            }
            assert_eq!(run(&mut out, &keys), 0);
            expect_all(&out, &reference);
        }
    }
}

"""
tests.write_text(text[:first] + new + text[last:])
