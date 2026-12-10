//! Ordered checked prefix sums over contiguous private segments.
use super::{Op, Run, Word, Words, ascending, cell_pointer, guard_sole_owner, span};
use cranelift_codegen::ir::{InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

pub(super) fn primitive(op: Op, operands: &[Word]) -> Option<Word> {
    use Word::*;
    Some(match (op, operands) {
        (Op::U64Rem, [Ordinal, Bits(width)]) if *width >= 2 => PrefixRemainder(*width),
        (
            Op::U64Eq | Op::U64Ne,
            [PrefixRemainder(width), Bits(0)] | [Bits(0), PrefixRemainder(width)],
        ) => PrefixReset {
            width: *width,
            reset_when_true: op == Op::U64Eq,
        },
        (Op::U64Add, [Cell, PrefixPrevious] | [PrefixPrevious, Cell]) => PrefixSum,
        _ => return ascending(op, operands),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Segments {
    pub(super) last: u64,
    pub(super) width: u64,
}

impl Segments {
    pub(super) fn new(last: u64, width: u64) -> Option<Self> {
        (width >= 2 && (2..=(isize::MAX / 8) as u64).contains(&last))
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
        let destination = run.buffers.expect("proved prefix buffer").destination;
        let data = span(b, words, destination, zero, bytes, last);
        let valid = b.ins().band(valid, data.valid);
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        b.seal_block(inspect);
        guard_sole_owner(b, data.owner, ordinary);

        let flags = MemFlags::new();
        let cell = cell_pointer(b, data.data, cursor);
        let offset = b.ins().urem_imm(ordinal, self.width as i64);
        let at_seed = b.ins().icmp_imm(IntCC::Equal, offset, 0);
        let previous = b.ins().iadd_imm(cell, -8);
        // A partial segment starts with the cell already completed by source.
        let seed = b.ins().select(at_seed, cell, previous);
        let width = b.ins().iconst(types::I64, self.width as i64);
        let remaining_segment = b.ins().isub(width, offset);
        let remaining_total = b.ins().isub(last, ordinal);
        let count = b.ins().umin(remaining_segment, remaining_total);
        let bytes = b.ins().ishl_imm(count, 3);
        let end = b.ins().iadd(cell, bytes);

        let segment = b.create_block();
        let update = b.create_block();
        for block in [segment, update] {
            b.append_block_param(block, types::I64);
            b.append_block_param(block, types::I64);
        }
        let advance = b.create_block();
        let resume = b.create_block();
        b.append_block_param(resume, types::I64);
        b.ins().jump(segment, &[seed.into(), end.into()]);

        b.switch_to_block(segment);
        let [seed, end] = b.block_params(segment).try_into().expect("segment bounds");
        let cell = b.ins().iadd_imm(seed, 8);
        let has_update = b.ins().icmp(IntCC::UnsignedLessThan, cell, end);
        let read_seed = b.create_block();
        b.ins().brif(has_update, read_seed, &[], advance, &[]);
        b.switch_to_block(read_seed);
        b.seal_block(read_seed);
        let prefix = b.ins().load(types::I64, flags, seed, 0);
        b.ins().jump(update, &[cell.into(), prefix.into()]);

        b.switch_to_block(update);
        let [cell, prefix] = b.block_params(update).try_into().expect("prefix state");
        let value = b.ins().load(types::I64, flags, cell, 0);
        let (sum, wrapped) = b.ins().uadd_overflow(value, prefix);
        let put = b.create_block();
        // Earlier stores are complete. Replay the first untouched cell in
        // the checked source path to report its original error and origin.
        b.ins().brif(wrapped, resume, &[cell.into()], put, &[]);
        b.switch_to_block(put);
        b.seal_block(put);
        b.ins().store(flags, sum, cell, 0);
        let cell = b.ins().iadd_imm(cell, 8);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, cell, end);
        b.ins()
            .brif(more, update, &[cell.into(), sum.into()], advance, &[]);
        b.seal_block(update);

        b.switch_to_block(advance);
        b.seal_block(advance);
        let remaining = b.ins().isub(data.limit, end);
        let full = b
            .ins()
            .iconst(types::I64, (self.width.min(self.last) * 8) as i64);
        let bytes = b.ins().umin(remaining, full);
        let next_end = b.ins().iadd(end, bytes);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, end, data.limit);
        b.ins().brif(
            more,
            segment,
            &[end.into(), next_end.into()],
            resume,
            &[end.into()],
        );
        b.seal_block(segment);

        b.switch_to_block(resume);
        b.seal_block(resume);
        let cell = b.block_params(resume)[0];
        let bytes = b.ins().isub(cell, data.data);
        let ordinal = b.ins().ushr_imm(bytes, 3);
        let cursor = b.ins().iadd_imm(ordinal, 1);
        words.write(b, run.cursor, cursor);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}
