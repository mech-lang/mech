//! Share a temporary integer index between independent consumers of an
//! immutable sequence. This operates on register identities, regardless of
//! how the sequence was obtained or what the program does with the results.
use super::{Arg, Helper, Step};
use cranelift_codegen::ir::{
    InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use std::collections::BTreeMap;

// One bounded page per linear function. An index holds one unsigned
// halfword per possible offset. Larger inputs use the ordinary operations.
pub(in super::super) const BYTES: u32 = 4096;
const WIDTH: i64 = BYTES as i64 / 2;

pub(super) fn column(prior: &[Step], step: &Step) -> Option<usize> {
    let mut source = match step {
        Step::Call(Helper::Unique, args) if args.len() == 1 => args[0],
        Step::Counts { keys, .. } => *keys,
        _ => return None,
    };
    while let Arg::Register(i) = source {
        match prior.get(i)? {
            Step::Alias(Arg::Register(j)) if *j < i => source = Arg::Register(*j),
            Step::Alias(_) => return None,
            _ => return Some(i),
        }
    }
    None
}

/// Make at most one index, on the most frequently queried column.
/// Even two unrelated probe lists can share it. No adjacency requirement.
pub(in super::super) fn candidate(steps: &[Step]) -> Option<usize> {
    let mut uses = BTreeMap::new();
    for (i, step) in steps.iter().enumerate() {
        if let Some(k) = column(&steps[..i], step) {
            *uses.entry(k).or_insert(0usize) += 1;
        }
    }
    uses.into_iter()
        .filter(|&(_, count)| count >= 2)
        .max_by_key(|&(_, count)| count)
        .map(|(k, _)| k)
}

#[derive(Clone, Copy)]
pub(super) struct Index {
    pub table: Value,
    pub base: Value,
    pub cardinality: Value,
}

fn addr(b: &mut FunctionBuilder<'_>, start: Value, offset: Value, shift: i64) -> Value {
    let bytes = b.ins().ishl_imm(offset, shift);
    b.ins().iadd(start, bytes)
}

// Preserve the order of the load/store pairs when several lanes contain
// the same key. The caller has checked the whole group before any update.
fn increment(b: &mut FunctionBuilder<'_>, table: Value, delta: Value, amount: i64) {
    let ptr = addr(b, table, delta, 1);
    let old = b.ins().uload16(types::I64, MemFlags::new(), ptr, 0);
    let updated = b.ins().iadd_imm(old, amount);
    b.ins().istore16(MemFlags::new(), updated, ptr, 0);
}

// Keep the number of distinct keys out of the insertion dependency chain.
// Each empty slot contributes -1. WIDTH plus their sum is the number of
// occupied slots, regardless of the magnitude or high bit of a counter.
fn cardinality(b: &mut FunctionBuilder<'_>, table: Value) -> Value {
    const CHUNK: i64 = 32;
    const _: () = assert!(WIDTH % CHUNK == 0 && WIDTH <= u16::MAX as i64);
    let head = b.create_block();
    let end = b.create_block();
    b.append_block_param(head, types::I64);
    b.append_block_param(head, types::I16X8);
    let zero = b.ins().iconst(types::I16, 0);
    let empty = b.ins().splat(types::I16X8, zero);
    let i = b.ins().iconst(types::I64, 0);
    b.ins().jump(head, &[i.into(), empty.into()]);
    b.switch_to_block(head);
    let offset = b.block_params(head)[0];
    let ptr = addr(b, table, offset, 1);
    let mut total = b.block_params(head)[1];
    let masks = [0, 16, 32, 48].map(|pos| {
        let v = b.ins().load(types::I16X8, MemFlags::new(), ptr, pos);
        b.ins().icmp(IntCC::Equal, v, empty)
    });
    for pair in masks.chunks_exact(2) {
        let local = b.ins().iadd(pair[0], pair[1]);
        total = b.ins().iadd(total, local);
    }
    let next = b.ins().iadd_imm(offset, CHUNK);
    let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, WIDTH);
    b.ins()
        .brif(more, head, &[next.into(), total.into()], end, &[]);
    b.switch_to_block(end);
    for _ in 0..3 {
        total = b.ins().iadd_pairwise(total, total);
    }
    let sum = b.ins().extractlane(total, 0);
    let sum = b.ins().iadd_imm(sum, WIDTH);
    b.ins().uextend(types::I64, sum)
}

// The whole fixed-size page is live until the last probe. A vector loop
// avoids a call with live input registers and touches each byte once.
fn clear_page(b: &mut FunctionBuilder<'_>, table: Value, zero: Value) {
    const _: () = assert!(BYTES % 64 == 0);
    let clear = b.create_block();
    b.append_block_param(clear, types::I64);
    let zero_word = b.ins().splat(types::I64X2, zero);
    b.ins().jump(clear, &[zero.into()]);
    b.switch_to_block(clear);
    let offset = b.block_params(clear)[0];
    let p = b.ins().iadd(table, offset);
    for j in 0..4 {
        b.ins().store(MemFlags::new(), zero_word, p, j * 16);
    }
    let cursor = b.ins().iadd_imm(offset, 64);
    let more = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThan, cursor, i64::from(BYTES));
    let ready = b.create_block();
    b.ins().brif(more, clear, &[cursor.into()], ready, &[]);
    b.switch_to_block(ready);
}

/// Zero cardinality denotes a miss. The input length bounds the largest
/// possible counter even if every position holds the same value.
pub(super) fn build(b: &mut FunctionBuilder<'_>, data: Value, n: Value) -> Index {
    let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, BYTES, 4));
    let table = b.ins().stack_addr(types::I64, slot, 0);
    let start = b.create_block();
    let bulk = b.create_block();
    let tail = b.create_block();
    let end = b.create_block();
    let occupied = b.create_block();
    b.append_block_param(bulk, types::I64);
    b.append_block_param(tail, types::I64);
    b.append_block_param(end, types::I64);
    b.append_block_param(end, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    let miss = [zero.into(), zero.into()];
    let enough = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, n, WIDTH / 8);
    let fits = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThanOrEqual, n, i64::from(u16::MAX));
    let ok = b.ins().band(enough, fits);
    b.ins().brif(ok, start, &[], end, &miss);

    b.switch_to_block(start);
    let first = b.ins().load(types::I64, MemFlags::new(), data, 0);
    let base = b.ins().band_imm(first, -WIDTH);
    clear_page(b, table, zero);
    b.ins().jump(bulk, &[zero.into()]);

    // WIDTH is a power of two. The OR fits iff every unsigned offset
    // fits, including wrapped differences for values below the base.
    for (head, lanes, done) in [(bulk, 8, tail), (tail, 1, occupied)] {
        let read = b.create_block();
        let write = b.create_block();
        b.switch_to_block(head);
        let i = b.block_params(head)[0];
        let next = b.ins().iadd_imm(i, lanes);
        let more = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, next, n);
        if done == occupied {
            b.ins().brif(more, read, &[], occupied, &[]);
        } else {
            b.ins().brif(more, read, &[], done, &[i.into()]);
        }
        b.switch_to_block(read);
        let ptr = addr(b, data, i, 3);
        let deltas: Vec<_> = (0..lanes)
            .map(|j| {
                let value = b
                    .ins()
                    .load(types::I64, MemFlags::new(), ptr, (j * 8) as i32);
                b.ins().isub(value, base)
            })
            .collect();
        let group = deltas
            .iter()
            .copied()
            .reduce(|a, c| b.ins().bor(a, c))
            .unwrap();
        let same = b.ins().icmp_imm(IntCC::UnsignedLessThan, group, WIDTH);
        b.ins().brif(same, write, &[], end, &miss);
        b.switch_to_block(write);
        if lanes > 1 {
            let run = b.create_block();
            let scalar = b.create_block();
            // AND equals OR exactly when every bit agrees across the batch.
            // The shared offset was checked above. The total input bound
            // guarantees even a single long run fits its unsigned counter.
            let common = deltas
                .iter()
                .copied()
                .reduce(|a, v| b.ins().band(a, v))
                .unwrap();
            let uniform = b.ins().icmp(IntCC::Equal, common, group);
            b.ins().brif(uniform, run, &[], scalar, &[]);
            b.switch_to_block(run);
            increment(b, table, group, lanes);
            b.ins().jump(head, &[next.into()]);
            b.switch_to_block(scalar);
        }
        for delta in deltas {
            increment(b, table, delta, 1);
        }
        b.ins().jump(head, &[next.into()]);
    }
    b.switch_to_block(occupied);
    let size = cardinality(b, table);
    b.ins().jump(end, &[base.into(), size.into()]);
    b.switch_to_block(end);
    Index {
        table,
        base: b.block_params(end)[0],
        cardinality: b.block_params(end)[1],
    }
}

// An eight-bit empty-lane mask describes eight consecutive counters.
// Each entry packs the occupied lane numbers in ascending order, one
// byte per result. The high nibble of the last byte stores the count.
// The table depends only on the vector width and occupies 2 KiB.
pub(super) fn projection_table() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(256 * 8);
    for empty in 0..=u8::MAX {
        let mut lanes = [0; 8];
        let mut count = 0;
        for lane in 0..8 {
            if empty & (1 << lane) == 0 {
                lanes[count] = lane;
                count += 1;
            }
        }
        lanes[7] |= (count as u8) << 4;
        bytes.extend_from_slice(&lanes);
    }
    bytes
}

// Emit a full packet only when all 32 stores fit, including padding.
// Each vector advances the cursor by its actual population. Subsequent
// stores replace every padding word before publication: exactly
// index.cardinality counters in this immutable page are nonzero.
fn expand_packet(
    b: &mut FunctionBuilder<'_>,
    table: Value,
    empty: [Value; 4],
    base: Value,
    out: Value,
    mut cursor: Value,
) -> Value {
    let little = MemFlags::new().with_endianness(cranelift_codegen::ir::Endianness::Little);
    for (group, mask) in empty.into_iter().enumerate() {
        let entry = addr(b, table, mask, 3);
        let encoded = b.ins().load(types::I64, little, entry, 0);
        let count = b.ins().ushr_imm(encoded, 60);
        let lanes = b.ins().band_imm(encoded, 0x0707_0707_0707_0707);
        let lanes = b.ins().splat(types::I64X2, lanes);
        let lanes = b.ins().bitcast(types::I8X16, little, lanes);
        let shorts = b.ins().uwiden_low(lanes);
        let low = b.ins().uwiden_low(shorts);
        let high = b.ins().uwiden_high(shorts);
        let first = b.ins().iadd_imm(base, group as i64 * 8);
        let first = b.ins().splat(types::I64X2, first);
        let target = addr(b, out, cursor, 3);
        for (i, part) in [low, high].into_iter().enumerate() {
            let x = b.ins().uwiden_low(part);
            let y = b.ins().uwiden_high(part);
            let x = b.ins().iadd(x, first);
            let y = b.ins().iadd(y, first);
            b.ins().store(MemFlags::new(), x, target, i as i32 * 32);
            b.ins()
                .store(MemFlags::new(), y, target, i as i32 * 32 + 16);
        }
        cursor = b.ins().iadd(cursor, count);
    }
    cursor
}

/// Project the canonical ascending set into exactly 'cardinality' slots.
pub(super) fn distinct(b: &mut FunctionBuilder<'_>, index: Index, out: Value, table: Value) {
    let head = b.create_block();
    let group = b.create_block();
    let emit = b.create_block();
    let next = b.create_block();
    let end = b.create_block();
    for _ in 0..2 {
        b.append_block_param(head, types::I64);
        b.append_block_param(group, types::I64);
    }
    b.append_block_param(next, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(head, &[zero.into(), zero.into()]);

    b.switch_to_block(head);
    let offset = b.block_params(head)[0];
    let written = b.block_params(head)[1];
    let ptr = addr(b, index.table, offset, 1);
    // One bit for each nonzero counter. The bitmap is independent
    // of the counter magnitude and the sign bit is never interpreted.
    let scalar = b.ins().iconst(types::I16, 0);
    let empty = b.ins().splat(types::I16X8, scalar);
    let mut packed = zero;
    let mut masks = [zero; 4];
    for (part, entry) in masks.iter_mut().enumerate() {
        let counts = b
            .ins()
            .load(types::I16X8, MemFlags::new(), ptr, part as i32 * 16);
        let absent = b.ins().icmp(IntCC::Equal, counts, empty);
        let mask = b.ins().vhigh_bits(types::I64, absent);
        *entry = mask;
        let shifted = b.ins().ishl_imm(mask, part as i64 * 8);
        packed = b.ins().bor(packed, shifted);
    }
    // Invert the 32 occupancy bits together after packing the empty lanes.
    let packed = b.ins().bxor_imm(packed, i64::from(u32::MAX));
    // Below one vector of occupied lanes it costs less to visit the
    // set bits individually. Keep this path for the final short output.
    let packet = b.create_block();
    let left = b.ins().isub(index.cardinality, written);
    let fits = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, left, 32);
    let pop = b.ins().popcnt(packed);
    let dense = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, pop, 8);
    let expand = b.ins().band(fits, dense);
    b.ins()
        .brif(expand, packet, &[], group, &[packed.into(), written.into()]);

    b.switch_to_block(packet);
    let base = b.ins().iadd(index.base, offset);
    let cursor = expand_packet(b, table, masks, base, out, written);
    b.ins().jump(next, &[cursor.into()]);

    b.switch_to_block(group);
    let bits = b.block_params(group)[0];
    let cursor = b.block_params(group)[1];
    b.ins().brif(bits, emit, &[], next, &[cursor.into()]);

    b.switch_to_block(emit);
    let lane = b.ins().ctz(bits);
    let at = b.ins().iadd(offset, lane);
    let key = b.ins().iadd(index.base, at);
    let target = addr(b, out, cursor, 3);
    b.ins().store(MemFlags::new(), key, target, 0);
    let previous = b.ins().iadd_imm(bits, -1);
    let rest = b.ins().band(bits, previous);
    let cursor = b.ins().iadd_imm(cursor, 1);
    b.ins().jump(group, &[rest.into(), cursor.into()]);

    b.switch_to_block(next);
    let written = b.block_params(next)[0];
    let offset = b.ins().iadd_imm(offset, 32);
    // Counted the same page before allocating the result. Once every key
    // has been written the rest of the page must be empty.
    let more = b
        .ins()
        .icmp(IntCC::UnsignedLessThan, written, index.cardinality);
    b.ins()
        .brif(more, head, &[offset.into(), written.into()], end, &[]);
    b.switch_to_block(end);
}

/// An out-of-page probe always has multiplicity zero. Mask the address
/// before the load so that it is valid even when the probe misses.
pub(super) fn lookup(
    b: &mut FunctionBuilder<'_>,
    index: Index,
    probes: Value,
    len: Value,
    out: Value,
) {
    let bulk = b.create_block();
    let tail = b.create_block();
    let end = b.create_block();
    b.append_block_param(bulk, types::I64);
    b.append_block_param(tail, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(bulk, &[zero.into()]);
    // Four independent reads can be in flight. The scalar tail only reads
    // the remaining probes, including a possibly empty list.
    for (head, block) in [(bulk, 4), (tail, 1)] {
        let read = b.create_block();
        b.switch_to_block(head);
        let i = b.block_params(head)[0];
        let next = b.ins().iadd_imm(i, block);
        let more = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, next, len);
        if head == tail {
            b.ins().brif(more, read, &[], end, &[]);
        } else {
            b.ins().brif(more, read, &[], tail, &[i.into()]);
        }
        b.switch_to_block(read);
        let source = addr(b, probes, i, 3);
        let target = addr(b, out, i, 3);
        for lane in 0..block {
            let pos = (lane * 8) as i32;
            let key = b.ins().load(types::I64, MemFlags::new(), source, pos);
            let offset = b.ins().isub(key, index.base);
            let within = b.ins().icmp_imm(IntCC::UnsignedLessThan, offset, WIDTH);
            let slot = b.ins().band_imm(offset, WIDTH - 1);
            let ptr = addr(b, index.table, slot, 1);
            let found = b.ins().uload16(types::I64, MemFlags::new(), ptr, 0);
            let count = b.ins().select(within, found, zero);
            b.ins().store(MemFlags::new(), count, target, pos);
        }
        b.ins().jump(head, &[next.into()]);
    }
    b.switch_to_block(end);
}

#[cfg(test)]
#[path = "word_index_tests.rs"]
mod tests;
