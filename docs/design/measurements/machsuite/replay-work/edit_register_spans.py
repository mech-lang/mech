"""Produce a fixed-width register schedule for already-proved inward spans."""
from pathlib import Path
from recover_compilers import REPO
path=REPO/'hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/span_cycle.rs'
s=path.read_text()
i=s.index('            let single = b.create_block();')
j=s.index('        }\n\n        let group',i)
s=s[:i]+'''            // Bound straight-line selection to four live source cells.
            // Wider ranges retain the shared-progress loop below.
            for half in [1, 2] {
                if self.maximum_width < half {
                    break;
                }
                let short = b.create_block();
                let general = b.create_block();
                let matches = b.ins().icmp_imm(IntCC::Equal, width, half as i64);
                b.ins().brif(matches, short, &[], general, &[]);
                b.switch_to_block(short);
                let end = emit_short_spans(
                    b,
                    self.comparison,
                    input.lower,
                    scratch.lower,
                    first,
                    final_start,
                    half as usize,
                );
                words.write(b, run.cursor, end);
                b.ins().jump(ordinary, &[]);
                b.switch_to_block(general);
            }
'''+s[j:]
i=s.index('// When each side has a single cell')
j=s.index('    b.ins()\n        .icmp',i) if '    b.ins()\n        .icmp' in s[i:] else 0
k=s.index('    let more = b',i)
s=s[:i]+'''// The outer edge discards the inward cursors but both arrays are
// observable. Store the mirrored words to scratch and make each choice
// from the same words in registers. Neither half needs to be sorted.
fn emit_short_spans(
    b: &mut FunctionBuilder<'_>,
    comparison: IntCC,
    input: Value,
    scratch: Value,
    first: Value,
    final_start: Value,
    half: usize,
) -> Value {
    debug_assert!(matches!(half, 1 | 2));
    let group = b.create_block();
    let done = b.create_block();
    let data = b.append_block_param(group, types::I64);
    let out = b.append_block_param(group, types::I64);
    let start = b.append_block_param(group, types::I64);
    b.ins()
        .jump(group, &[input.into(), scratch.into(), first.into()]);
    b.switch_to_block(group);
    let flags = MemFlags::new();
    let cells = 2 * half;
    let mut live = Vec::with_capacity(cells);
    for pair in 0..half {
        let words = b.ins().load(types::I128, flags, data, (pair * 16) as i32);
        let (lo, hi) = b.ins().isplit(words);
        live.extend([lo, hi]);
    }
    live[half..].reverse();
    for (i, pair) in live.chunks_exact(2).enumerate() {
        let words = b.ins().iconcat(pair[0], pair[1]);
        b.ins().store(flags, words, out, (i * 16) as i32);
    }
    let mut selected = Vec::with_capacity(cells);
    for last in (1..cells).rev() {
        let take_high = b.ins().icmp(comparison, live[last], live[0]);
        selected.push(b.ins().select(take_high, live[last], live[0]));
        // Taking the high endpoint leaves the prefix. Taking the low
        // endpoint leaves the suffix. The final choice has a single value.
        for i in 0..last {
            live[i] = b.ins().select(take_high, live[i], live[i + 1]);
        }
    }
    selected.push(live[0]);
    for (i, pair) in selected.chunks_exact(2).enumerate() {
        let words = b.ins().iconcat(pair[0], pair[1]);
        b.ins().store(flags, words, data, (i * 16) as i32);
    }
    let next = b.ins().iadd_imm(start, cells as i64);
    let data = b.ins().iadd_imm(data, (cells * 8) as i64);
    let out = b.ins().iadd_imm(out, (cells * 8) as i64);
'''+s[k:]
s=s.replace('fn unit_pairs_preserve_both_views_and_stop_before_an_incomplete_pair() {','''fn unit_pairs_preserve_both_views_and_stop_before_an_incomplete_pair() {
    check_short_spans(1);
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn register_spans_preserve_reflection_and_each_inward_choice() {
    check_short_spans(2);
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
fn check_short_spans(half: usize) {''')
s=s.replace("let end = emit_unit_pairs(&mut b, cmp, data, scratch, first, last);","let end = emit_short_spans(&mut b, cmp, data, scratch, first, last, half);")
s=s.replace("            for length in 2..original.len() - offset {","            let cells = 2 * half;\n            for length in cells..original.len() - offset {")
i=s.index('                let stop = offset + length / 2 * 2;')
j=s.index('                let next = unsafe {',i)
s=s[:i]+'''                let stop = offset + length / cells * cells;
                copied[offset..stop].copy_from_slice(&original[offset..stop]);
                for start in (offset..stop).step_by(cells) {
                    copied[start + half..start + cells].reverse();
                    let mut lo = start;
                    let mut hi = start + cells - 1;
                    for word in &mut expected[start..start + cells] {
                        let take_high = if cmp == IntCC::SignedLessThan {
                            copied[hi] < copied[lo]
                        } else {
                            copied[hi] as u64 >= copied[lo] as u64
                        };
                        if take_high {
                            *word = copied[hi];
                            hi -= 1;
                        } else {
                            *word = copied[lo];
                            lo += 1;
                        }
                    }
                }
                // At least one complete span. The buffers are disjoint
                // and an untouched sentinel bounds both ends.
'''+s[j:]
s=s.replace('(offset + length - 1) as u64,','(offset + length - cells + 1) as u64,',1)
Path('register-spans-src.rs').write_text(s)
