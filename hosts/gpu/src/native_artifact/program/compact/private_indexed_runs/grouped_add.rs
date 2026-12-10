//! Add each constant-width group of offsets to an initialized private array.
use super::{Op, Run, Word, Words, guard_sole_owner, span};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

pub(super) fn primitive(op: Op, operands: &[Word]) -> Option<Word> {
    use Word::*;
    let (last, active_when_true) = match (op, operands) {
        (Op::U64Gt, [Cursor, Bits(last)]) | (Op::U64Lt, [Bits(last), Cursor]) => (*last, false),
        (Op::U64Le, [Cursor, Bits(last)]) | (Op::U64Ge, [Bits(last), Cursor]) => (*last, true),
        (Op::U64Ge, [Cursor, Bits(end)]) | (Op::U64Le, [Bits(end), Cursor]) => {
            (end.checked_sub(1)?, false)
        }
        (Op::U64Lt, [Cursor, Bits(end)]) | (Op::U64Gt, [Bits(end), Cursor]) => {
            (end.checked_sub(1)?, true)
        }
        (Op::U64Add, [Cursor, Bits(1)] | [Bits(1), Cursor]) => return Some(Next),
        (Op::U64Sub, [Cursor, Bits(1)]) => return Some(Ordinal),
        (Op::U64Div, [Ordinal, Bits(width)]) if *width >= 2 => return Some(GroupNumber(*width)),
        (Op::U64Add, [GroupNumber(width), Bits(1)] | [Bits(1), GroupNumber(width)]) => {
            return Some(GroupIndex(*width));
        }
        (Op::U64Add, [Cell, Offset(width)] | [Offset(width), Cell]) => return Some(Added(*width)),
        _ => return None,
    };
    Some(Through {
        last,
        active_when_true,
    })
}

#[derive(Clone, Copy)]
pub(super) struct Grouping {
    pub(super) last: u64,
    pub(super) width: u64,
}

impl Grouping {
    pub(super) fn new(last: u64, width: u64) -> Option<Self> {
        (width >= 2 && (1..=(isize::MAX as u64 / 8)).contains(&last))
            .then_some(Self { last, width })
    }

    pub(super) fn emit(&self, run: &Run, b: &mut FunctionBuilder<'_>, words: &Words) {
        let cursor = words.read(b, run.cursor);
        let ordinal = b.ins().iadd_imm(cursor, -1);
        let mut valid = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, ordinal, self.last as i64);
        if let Some((slot, tag)) = run.tag {
            let actual = words.read(b, slot);
            let matches = b.ins().icmp_imm(IntCC::Equal, actual, tag as i64);
            valid = b.ins().band(valid, matches);
        }

        let zero = b.ins().iconst(types::I64, 0);
        let last = b.ins().iconst(types::I64, self.last as i64);
        let bytes = b.ins().iconst(types::I64, (self.last * 8) as i64);
        let destination = span(b, words, run.destination, zero, bytes, last);
        let groups = self.last.div_ceil(self.width);
        let last_group = b.ins().iconst(types::I64, groups as i64);
        let offset_bytes = b.ins().iconst(types::I64, (groups * 8) as i64);
        let source = span(b, words, run.source, zero, offset_bytes, last_group);
        let before = b.ins().icmp(
            IntCC::UnsignedLessThanOrEqual,
            source.limit,
            destination.lower,
        );
        let after = b.ins().icmp(
            IntCC::UnsignedLessThanOrEqual,
            destination.limit,
            source.lower,
        );
        let disjoint = b.ins().bor(before, after);
        let different_owner = b
            .ins()
            .icmp(IntCC::NotEqual, source.owner, destination.owner);
        for check in [source.valid, destination.valid, disjoint, different_owner] {
            valid = b.ins().band(valid, check);
        }
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        b.seal_block(inspect);
        guard_sole_owner(b, destination.owner, ordinary);

        let group = b.ins().udiv_imm(ordinal, self.width as i64);
        let consumed = b.ins().imul_imm(group, self.width as i64);
        let in_group = b.ins().isub(ordinal, consumed);
        let width = b.ins().iconst(types::I64, self.width as i64);
        let first_count = b.ins().isub(width, in_group);
        let group_bytes = b.ins().ishl_imm(group, 3);
        let offsets = b.ins().iadd(source.data, group_bytes);
        let cell_bytes = b.ins().ishl_imm(ordinal, 3);
        let first_cell = b.ins().iadd(destination.data, cell_bytes);

        let next_group = b.create_block();
        for _ in 0..3 {
            b.append_block_param(next_group, types::I64);
        }
        let resume = b.create_block();
        b.append_block_param(resume, types::I64);
        b.ins().jump(
            next_group,
            &[first_cell.into(), offsets.into(), first_count.into()],
        );

        b.switch_to_block(next_group);
        let [cell, offset, group_count] =
            b.block_params(next_group).try_into().expect("group lanes");
        let remaining = b.ins().isub(destination.limit, cell);
        let remaining = b.ins().ushr_imm(remaining, 3);
        let count = b.ins().umin(remaining, group_count);
        let group_bytes = b.ins().ishl_imm(count, 3);
        let limit = b.ins().iadd(cell, group_bytes);
        let bias = b.ins().load(types::I64, MemFlags::new(), offset, 0);

        emit_group(b, cell, limit, count, bias, resume);
        let offset = b.ins().iadd_imm(offset, 8);
        let more = b
            .ins()
            .icmp(IntCC::UnsignedLessThan, limit, destination.limit);
        b.ins().brif(
            more,
            next_group,
            &[limit.into(), offset.into(), width.into()],
            resume,
            &[limit.into()],
        );
        b.seal_block(next_group);

        b.switch_to_block(resume);
        b.seal_block(resume);
        let cell = b.block_params(resume)[0];
        let byte = b.ins().isub(cell, destination.data);
        let index = b.ins().ushr_imm(byte, 3);
        let cursor = b.ins().iadd_imm(index, 1);
        words.write(b, run.cursor, cursor);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}

fn emit_group(
    b: &mut FunctionBuilder<'_>,
    cell: Value,
    limit: Value,
    count: Value,
    bias: Value,
    resume: Block,
) {
    let pairs = b.create_block();
    b.append_block_param(pairs, types::I64);
    let tail = b.create_block();
    b.append_block_param(tail, types::I64);
    let pair_bias = b.ins().splat(types::I64X2, bias);
    let has_pair = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 2);
    b.ins()
        .brif(has_pair, pairs, &[cell.into()], tail, &[cell.into()]);

    b.switch_to_block(pairs);
    let cell = b.block_params(pairs)[0];
    let flags = MemFlags::new();
    let old = b.ins().load(types::I64X2, flags, cell, 0);
    let sum = b.ins().iadd(old, pair_bias);
    let wrapped = b.ins().icmp(IntCC::UnsignedLessThan, sum, old);
    let wrapped = b.ins().vany_true(wrapped);
    let put = b.create_block();
    // Leave both lanes untouched on wrap. The original native state
    // resumes at the first lane and reports any failure in source order.
    b.ins().brif(wrapped, resume, &[cell.into()], put, &[]);
    b.switch_to_block(put);
    b.seal_block(put);
    b.ins().store(flags, sum, cell, 0);
    let cell = b.ins().iadd_imm(cell, 16);
    let left = b.ins().isub(limit, cell);
    let has_pair = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, left, 16);
    b.ins()
        .brif(has_pair, pairs, &[cell.into()], tail, &[cell.into()]);
    b.seal_block(pairs);

    b.switch_to_block(tail);
    b.seal_block(tail);
    let cell = b.block_params(tail)[0];
    let has_cell = b.ins().icmp(IntCC::UnsignedLessThan, cell, limit);
    let scalar = b.create_block();
    let done = b.create_block();
    b.ins().brif(has_cell, scalar, &[], done, &[]);
    b.switch_to_block(scalar);
    b.seal_block(scalar);
    let old = b.ins().load(types::I64, flags, cell, 0);
    let (sum, wrapped) = b.ins().uadd_overflow(old, bias);
    let put = b.create_block();
    b.ins().brif(wrapped, resume, &[cell.into()], put, &[]);
    b.switch_to_block(put);
    b.seal_block(put);
    b.ins().store(flags, sum, cell, 0);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    b.seal_block(done);
}
