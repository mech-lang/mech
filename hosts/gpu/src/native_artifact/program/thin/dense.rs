//! Count U64 keys using contiguous, bounded or ordered probe ranges.
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

// Keep optional counters within 512 KiB and at most eight words per probe.
const MAX_COUNTERS: i64 = 64 * 1024;
const PROBE_DENSITY_SHIFT: i64 = 3;

fn address(b: &mut FunctionBuilder<'_>, words: Value, index: Value) -> Value {
    let offset = b.ins().ishl_imm(index, 3);
    b.ins().iadd(words, offset)
}

/// Select before any writes. A contiguous interval counts directly into the
/// output; a sparse interval needs a checked span and a temporary counter array.
pub(super) fn select(
    b: &mut FunctionBuilder<'_>,
    probes: Value,
    np: Value,
    nk: Value,
    out: Value,
    count: Block,
    bounded: Block,
    fallback: Block,
    done: Block,
) {
    let endpoints = b.create_block();
    let check = b.create_block();
    let probe = b.create_block();
    let bounds = b.create_block();
    let scan = b.create_block();
    let candidate = b.create_block();
    b.append_block_param(check, types::I64);
    for _ in 0..3 {
        b.append_block_param(bounds, types::I64);
    }

    let one = b.ins().iconst(types::I64, 1);
    let have_probes = b.ins().icmp_imm(IntCC::NotEqual, np, 0);
    let have_keys = b.ins().icmp_imm(IntCC::NotEqual, nk, 0);
    let nonempty = b.ins().band(have_probes, have_keys);
    b.ins().brif(nonempty, endpoints, &[], done, &[]);

    b.switch_to_block(endpoints);
    let first = b.ins().load(types::I64, MemFlags::new(), probes, 0);
    let last_index = b.ins().iadd_imm(np, -1);
    let last_ptr = address(b, probes, last_index);
    let last = b.ins().load(types::I64, MemFlags::new(), last_ptr, 0);
    let ordered = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, last, first);
    let span = b.ins().isub(last, first);
    let matches_length = b.ins().icmp(IntCC::Equal, span, last_index);
    let eligible = b.ins().band(ordered, matches_length);
    let start_bounds = [one.into(), first.into(), first.into()];
    b.ins()
        .brif(eligible, check, &[one.into()], bounds, &start_bounds);

    b.switch_to_block(check);
    let index = b.block_params(check)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, np);
    b.ins().brif(
        more,
        probe,
        &[],
        count,
        &[first.into(), np.into(), out.into()],
    );

    b.switch_to_block(probe);
    let probe_ptr = address(b, probes, index);
    let actual = b.ins().load(types::I64, MemFlags::new(), probe_ptr, 0);
    let expected = b.ins().iadd(first, index);
    let matches = b.ins().icmp(IntCC::Equal, actual, expected);
    let next_probe = b.ins().iadd_imm(index, 1);
    // All preceding probes matched first through expected - 1.
    let previous = b.ins().iadd_imm(expected, -1);
    b.ins().brif(
        matches,
        check,
        &[next_probe.into()],
        bounds,
        &[index.into(), first.into(), previous.into()],
    );

    b.switch_to_block(bounds);
    let index = b.block_params(bounds)[0];
    let min = b.block_params(bounds)[1];
    let max = b.block_params(bounds)[2];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, np);
    b.ins().brif(more, scan, &[], candidate, &[]);

    b.switch_to_block(scan);
    let ptr = address(b, probes, index);
    let value = b.ins().load(types::I64, MemFlags::new(), ptr, 0);
    let next_min = b.ins().umin(min, value);
    let next_max = b.ins().umax(max, value);
    let next_index = b.ins().iadd_imm(index, 1);
    b.ins().jump(
        bounds,
        &[next_index.into(), next_min.into(), next_max.into()],
    );

    b.switch_to_block(candidate);
    // Since max >= min, span is the exact difference even at u64::MAX.
    // span < MAX_COUNTERS proves width and its byte size fit before allocation.
    // (span >> 3) < np expresses width <= 8*np without multiplying np.
    let span = b.ins().isub(max, min);
    let fits = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThan, span, MAX_COUNTERS);
    let min_probe_count = b.ins().ushr_imm(span, PROBE_DENSITY_SHIFT);
    let dense_enough = b.ins().icmp(IntCC::UnsignedLessThan, min_probe_count, np);
    let eligible = b.ins().band(fits, dense_enough);
    let width = b.ins().iadd(span, one);
    b.ins().brif(
        eligible,
        bounded,
        &[min.into(), width.into()],
        fallback,
        &[],
    );
}

/// When the span cannot index a table, try the probes themselves as an
/// ordered index. Both lengths are positive here and the output is still
/// zeroed. Finish the proof before writing anything. Equal or unordered
/// probes need independent counts, so leave the builder at the old scan.
pub(super) fn count_ordered(
    b: &mut FunctionBuilder<'_>,
    keys: Value,
    nk: Value,
    probes: Value,
    np: Value,
    out: Value,
    done: Block,
) {
    let verify = b.create_block();
    let adjacent = b.create_block();
    let scan = b.create_block();
    let read = b.create_block();
    let search = b.create_block();
    let probe = b.create_block();
    let add = b.create_block();
    let next = b.create_block();
    let fallback = b.create_block();
    for block in [verify, read, search, search] {
        b.append_block_param(block, types::I64);
    }
    let zero = b.ins().iconst(types::I64, 0);
    let one = b.ins().iconst(types::I64, 1);
    b.ins().jump(verify, &[one.into()]);
    b.switch_to_block(verify);
    let i = b.block_params(verify)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, i, np);
    b.ins().brif(more, adjacent, &[], scan, &[]);

    b.switch_to_block(adjacent);
    let p = address(b, probes, i);
    let prev = b.ins().load(types::I64, MemFlags::new(), p, -8);
    let current = b.ins().load(types::I64, MemFlags::new(), p, 0);
    let ordered = b.ins().icmp(IntCC::UnsignedLessThan, prev, current);
    let successor = b.ins().iadd_imm(i, 1);
    b.ins()
        .brif(ordered, verify, &[successor.into()], fallback, &[]);

    b.switch_to_block(scan);
    b.ins().jump(read, &[zero.into()]);
    b.switch_to_block(read);
    let j = b.block_params(read)[0];
    let ptr = address(b, keys, j);
    let key = b.ins().load(types::I64, MemFlags::new(), ptr, 0);
    b.ins().jump(search, &[zero.into(), np.into()]);

    // Only inspect the midpoint of a nonempty half-open range [lo, hi).
    b.switch_to_block(search);
    let lo = b.block_params(search)[0];
    let hi = b.block_params(search)[1];
    let nonempty = b.ins().icmp(IntCC::UnsignedLessThan, lo, hi);
    b.ins().brif(nonempty, probe, &[], next, &[]);
    b.switch_to_block(probe);
    let width = b.ins().isub(hi, lo);
    let half = b.ins().ushr_imm(width, 1);
    let mid = b.ins().iadd(lo, half);
    let candidate = address(b, probes, mid);
    let value = b.ins().load(types::I64, MemFlags::new(), candidate, 0);
    let equal = b.ins().icmp(IntCC::Equal, value, key);
    let lower = b.ins().icmp(IntCC::UnsignedLessThan, value, key);
    let after = b.ins().iadd_imm(mid, 1);
    let left = b.ins().select(lower, after, lo);
    let right = b.ins().select(lower, hi, mid);
    b.ins()
        .brif(equal, add, &[], search, &[left.into(), right.into()]);

    b.switch_to_block(add);
    let slot = address(b, out, mid);
    let old = b.ins().load(types::I64, MemFlags::new(), slot, 0);
    let value = b.ins().iadd_imm(old, 1);
    b.ins().store(MemFlags::new(), value, slot, 0);
    b.ins().jump(next, &[]);

    b.switch_to_block(next);
    let j = b.ins().iadd_imm(j, 1);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, j, nk);
    b.ins().brif(more, read, &[j.into()], done, &[]);
    b.switch_to_block(fallback);
}

/// Count each in-range key once. Outside keys fail the unsigned offset check,
/// including keys below a high base. The proven range never wraps.
pub(super) fn count_keys(
    b: &mut FunctionBuilder<'_>,
    keys: Value,
    nk: Value,
    base: Value,
    width: Value,
    counters: Value,
) {
    let count = b.create_block();
    let key = b.create_block();
    let increment = b.create_block();
    let advance = b.create_block();
    let finished = b.create_block();
    b.append_block_param(count, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(count, &[zero.into()]);
    b.switch_to_block(count);
    let index = b.block_params(count)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, nk);
    b.ins().brif(more, key, &[], finished, &[]);

    b.switch_to_block(key);
    let key_ptr = address(b, keys, index);
    let actual = b.ins().load(types::I64, MemFlags::new(), key_ptr, 0);
    let bin = b.ins().isub(actual, base);
    let inside = b.ins().icmp(IntCC::UnsignedLessThan, bin, width);
    b.ins().brif(inside, increment, &[], advance, &[]);

    b.switch_to_block(increment);
    let slot = address(b, counters, bin);
    let value = b.ins().load(types::I64, MemFlags::new(), slot, 0);
    let value = b.ins().iadd_imm(value, 1);
    b.ins().store(MemFlags::new(), value, slot, 0);
    b.ins().jump(advance, &[]);

    b.switch_to_block(advance);
    let next_key = b.ins().iadd_imm(index, 1);
    b.ins().jump(count, &[next_key.into()]);
    b.switch_to_block(finished);
}

/// The caller proved that every key occurs among the probes. The selected
/// counter interval covers every probe. Batches load independent keys first,
/// then perform ordered read-modify-writes so repeated keys keep every hit.
pub(super) fn count_covered(
    b: &mut FunctionBuilder<'_>,
    keys: Value,
    nk: Value,
    base: Value,
    counters: Value,
) {
    let batches = b.create_block();
    let body = b.create_block();
    let tail = b.create_block();
    let one = b.create_block();
    let finished = b.create_block();
    b.append_block_param(batches, types::I64);
    b.append_block_param(tail, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    let end = b.ins().band_imm(nk, -4);
    b.ins().jump(batches, &[zero.into()]);

    b.switch_to_block(batches);
    let index = b.block_params(batches)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, end);
    b.ins().brif(more, body, &[], tail, &[index.into()]);

    b.switch_to_block(body);
    increment_batch(b, keys, index, base, counters, [0, 8, 16, 24]);
    let next = b.ins().iadd_imm(index, 4);
    b.ins().jump(batches, &[next.into()]);

    b.switch_to_block(tail);
    let index = b.block_params(tail)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, nk);
    b.ins().brif(more, one, &[], finished, &[]);

    b.switch_to_block(one);
    increment_batch(b, keys, index, base, counters, [0]);
    let next = b.ins().iadd_imm(index, 1);
    b.ins().jump(tail, &[next.into()]);
    b.switch_to_block(finished);
}

fn increment_batch<const N: usize>(
    b: &mut FunctionBuilder<'_>,
    keys: Value,
    index: Value,
    base: Value,
    counters: Value,
    offsets: [i32; N],
) {
    let first = address(b, keys, index);
    let slots = offsets.map(|offset| {
        let key = b.ins().load(types::I64, MemFlags::new(), first, offset);
        let bin = b.ins().isub(key, base);
        address(b, counters, bin)
    });
    for slot in slots {
        let value = b.ins().load(types::I64, MemFlags::new(), slot, 0);
        let value = b.ins().iadd_imm(value, 1);
        b.ins().store(MemFlags::new(), value, slot, 0);
    }
}

/// Publish exactly the requested probes, preserving duplicates and order.
pub(super) fn gather(
    b: &mut FunctionBuilder<'_>,
    probes: Value,
    np: Value,
    out: Value,
    base: Value,
    counters: Value,
) {
    let head = b.create_block();
    let body = b.create_block();
    let finished = b.create_block();
    b.append_block_param(head, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(head, &[zero.into()]);
    b.switch_to_block(head);
    let i = b.block_params(head)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, i, np);
    b.ins().brif(more, body, &[], finished, &[]);
    b.switch_to_block(body);
    let ptr = address(b, probes, i);
    let probe = b.ins().load(types::I64, MemFlags::new(), ptr, 0);
    let bin = b.ins().isub(probe, base);
    let ptr = address(b, counters, bin);
    let count = b.ins().load(types::I64, MemFlags::new(), ptr, 0);
    let slot = address(b, out, i);
    b.ins().store(MemFlags::new(), count, slot, 0);
    let next = b.ins().iadd_imm(i, 1);
    b.ins().jump(head, &[next.into()]);
    b.switch_to_block(finished);
}

#[cfg(test)]
#[path = "dense_tests.rs"]
mod tests;
