//! Remember exact repeats of the first block of an immutable input.
//! Byte comparison preserves every FP bit. Partial blocks and rows
//! straddling a boundary keep the original address.
use super::*;
use cranelift_codegen::ir::MemFlags;

pub(in crate::native_artifact::program) struct Repeated {
    flags: Value,
    groups: Value,
}

// One byte per 128 KiB block. A full directory covers 1 GiB.
// Larger traversals use original storage beyond the covered prefix.
const SHIFT: i64 = 17;
const BYTES: i64 = 1 << SHIFT;
pub(super) const LIMIT: i64 = 8192;

impl Repeated {
    // A synchronous parent has already called prepare for the same extent.
    pub(in crate::native_artifact::program) fn prepared(
        b: &mut FunctionBuilder<'_>,
        table: Value,
        cells: Value,
    ) -> Self {
        let flags = b.ins().iadd_imm(table, 8);
        let limit = b.ins().iconst(types::I64, LIMIT);
        let groups = b.ins().ushr_imm(cells, SHIFT - 3);
        let groups = b.ins().umin(groups, limit);
        Self { flags, groups }
    }

    pub(in crate::native_artifact::program) fn prepare(
        b: &mut FunctionBuilder<'_>,
        table: Value,
        base: Value,
        cells: Value,
    ) -> Self {
        let mem = MemFlags::new();
        // The caller has validated this input extent. Read at most the
        // newly admitted whole blocks, stopping at the first differing line.
        let previous = b.ins().load(types::I64, mem, table, 0);
        let flags = b.ins().iadd_imm(table, 8);
        let zero = b.ins().iconst(types::I64, 0);
        let limit = b.ins().iconst(types::I64, LIMIT);
        let groups = b.ins().ushr_imm(cells, SHIFT - 3);
        let groups = b.ins().umin(groups, limit);
        let todo = b.ins().icmp(IntCC::UnsignedGreaterThan, groups, previous);
        let outer = b.create_block();
        let group = b.append_block_param(outer, types::I64);
        let inner = b.create_block();
        let i = b.append_block_param(inner, types::I64);
        let advance = b.create_block();
        let finish = b.create_block();
        let ready = b.create_block();
        b.ins().brif(todo, outer, &[previous.into()], ready, &[]);
        b.switch_to_block(outer);
        let start = b.ins().ishl_imm(group, SHIFT);
        let other = b.ins().iadd(base, start);
        b.ins().jump(inner, &[zero.into()]);
        b.switch_to_block(inner);
        let a = b.ins().iadd(base, i);
        let d = b.ins().iadd(other, i);
        let mut diff = None;
        for off in [0, 16, 32, 48] {
            let x = b.ins().load(types::I64X2, mem, a, off);
            let y = b.ins().load(types::I64X2, mem, d, off);
            let v = b.ins().bxor(x, y);
            diff = Some(match diff {
                None => v,
                Some(old) => b.ins().bor(old, v),
            });
        }
        let mismatch = b.ins().vany_true(diff.unwrap());
        let equal = b.ins().icmp_imm(IntCC::Equal, mismatch, 0);
        let j = b.ins().iadd_imm(i, 64);
        let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, j, BYTES);
        let again = b.ins().band(equal, more);
        b.ins().brif(again, inner, &[j.into()], advance, &[]);
        b.switch_to_block(advance);
        let flag = b.ins().iadd(flags, group);
        b.ins().store(mem, equal, flag, 0);
        let next = b.ins().iadd_imm(group, 1);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, groups);
        b.ins().brif(more, outer, &[next.into()], finish, &[]);
        b.switch_to_block(finish);
        b.ins().store(mem, groups, table, 0);
        b.ins().jump(ready, &[]);
        b.switch_to_block(ready);
        Self { flags, groups }
    }

    pub(in crate::native_artifact::program) fn offset(
        &self,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        bytes: Value,
    ) -> Value {
        let index = b.ins().ushr_imm(at, SHIFT);
        let within = b.ins().band_imm(at, BYTES - 1);
        let until = b.ins().iadd(within, bytes);
        let whole = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, until, BYTES);
        let tracked = b.ins().icmp(IntCC::UnsignedLessThan, index, self.groups);
        let eligible = b.ins().band(whole, tracked);
        let zero = b.ins().iconst(types::I64, 0);
        let index = b.ins().select(eligible, index, zero);
        // The load always selects an initialized flag. An ineligible row
        // keeps its original address even if the first block matches.
        let flag = b.ins().iadd(self.flags, index);
        let repeated = b.ins().load(types::I8, MemFlags::new(), flag, 0);
        let known = b.ins().band(eligible, repeated);
        b.ins().select(known, within, at)
    }
}
