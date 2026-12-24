//! Share a temporary integer index between independent consumers of an
//! immutable sequence. This operates on register identities, regardless of
//! how the sequence was obtained or what the program does with the results.
use super::{Arg, Helper, Step};
use cranelift_codegen::{
    ir::{InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types},
    isa::TargetFrontendConfig,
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
fn increment(b: &mut FunctionBuilder<'_>, table: Value, delta: Value, count: Value) -> Value {
    let ptr = addr(b, table, delta, 1);
    let old = b.ins().uload16(types::I64, MemFlags::new(), ptr, 0);
    let updated = b.ins().iadd_imm(old, 1);
    b.ins().istore16(MemFlags::new(), updated, ptr, 0);
    let new = b.ins().icmp_imm(IntCC::Equal, old, 0);
    let added = b.ins().uextend(types::I64, new);
    b.ins().iadd(count, added)
}

/// Zero cardinality denotes a miss. The input length bounds the largest
/// possible counter even if every position holds the same value.
pub(super) fn build(
    b: &mut FunctionBuilder<'_>,
    target: TargetFrontendConfig,
    data: Value,
    n: Value,
) -> Index {
    let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, BYTES, 4));
    let table = b.ins().stack_addr(types::I64, slot, 0);
    let start = b.create_block();
    let bulk = b.create_block();
    let tail = b.create_block();
    let end = b.create_block();
    for block in [bulk, tail, end] {
        b.append_block_param(block, types::I64);
        b.append_block_param(block, types::I64);
    }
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
    let bytes = b.ins().iconst(types::I64, i64::from(BYTES));
    let fill = b.ins().iconst(types::I8, 0);
    b.call_memset(target, table, fill, bytes);
    b.ins().jump(bulk, &miss);

    // WIDTH is a power of two. The OR fits iff every unsigned offset
    // fits, including wrapped differences for values below the base.
    for (head, lanes, done) in [(bulk, 4, tail), (tail, 1, end)] {
        let read = b.create_block();
        let write = b.create_block();
        b.switch_to_block(head);
        let i = b.block_params(head)[0];
        let mut count = b.block_params(head)[1];
        let next = b.ins().iadd_imm(i, lanes);
        let more = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, next, n);
        let finish = if done == end { base } else { i };
        b.ins()
            .brif(more, read, &[], done, &[finish.into(), count.into()]);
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
        for delta in deltas {
            count = increment(b, table, delta, count);
        }
        b.ins().jump(head, &[next.into(), count.into()]);
    }
    b.switch_to_block(end);
    Index {
        table,
        base: b.block_params(end)[0],
        cardinality: b.block_params(end)[1],
    }
}

/// Project the canonical, ascending set. Each iteration consumes the lowest
/// occupied lane of the group, hence emits exactly one key per nonzero
/// counter. The caller supplied exactly 'cardinality' output slots.
pub(super) fn distinct(b: &mut FunctionBuilder<'_>, index: Index, out: Value) {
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
    for part in 0..4 {
        let counts = b.ins().load(types::I16X8, MemFlags::new(), ptr, part * 16);
        let nonzero = b.ins().icmp(IntCC::NotEqual, counts, empty);
        let mask = b.ins().vhigh_bits(types::I64, nonzero);
        let shifted = b.ins().ishl_imm(mask, i64::from(part) * 8);
        packed = b.ins().bor(packed, shifted);
    }
    b.ins().jump(group, &[packed.into(), written.into()]);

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
    let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, offset, WIDTH);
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
    let head = b.create_block();
    let one = b.create_block();
    let end = b.create_block();
    b.append_block_param(head, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(head, &[zero.into()]);
    b.switch_to_block(head);
    let i = b.block_params(head)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, i, len);
    b.ins().brif(more, one, &[], end, &[]);
    b.switch_to_block(one);
    let ptr = addr(b, probes, i, 3);
    let key = b.ins().load(types::I64, MemFlags::new(), ptr, 0);
    let offset = b.ins().isub(key, index.base);
    let within = b.ins().icmp_imm(IntCC::UnsignedLessThan, offset, WIDTH);
    let slot = b.ins().band_imm(offset, WIDTH - 1);
    let ptr = addr(b, index.table, slot, 1);
    let found = b.ins().uload16(types::I64, MemFlags::new(), ptr, 0);
    let count = b.ins().select(within, found, zero);
    let ptr = addr(b, out, i, 3);
    b.ins().store(MemFlags::new(), count, ptr, 0);
    let next = b.ins().iadd_imm(i, 1);
    b.ins().jump(head, &[next.into()]);
    b.switch_to_block(end);
}

#[cfg(test)]
#[path = "word_index_tests.rs"]
mod tests;
