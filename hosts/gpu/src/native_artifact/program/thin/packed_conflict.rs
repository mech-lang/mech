//! Prove a sort and adjacent quotient comparison used only for existence.
//! A dense bucket holds the first remainder seen for each quotient.
use super::{
    Action, Flow, Id, IntCC, Matcher, Op, P, Read, Result, Source, after, generator, types,
};
use crate::native_artifact::program::thin::Helper;
use cranelift_codegen::ir::{InstBuilder, MemFlags, StackSlotData, StackSlotKind};

const BUCKETS: u32 = 4096;
const MAX_RANGE_LENGTH: u64 =
    isize::MAX as u64 / std::mem::size_of::<mech_core::snapshot::ValueDataDraft>() as u64 - 3;
const MAX_LENGTH: u64 = if MAX_RANGE_LENGTH < mech_core::PORTABLE_SELECTOR_INDEX_MAX {
    MAX_RANGE_LENGTH
} else {
    mech_core::PORTABLE_SELECTOR_INDEX_MAX
};

#[derive(Clone, Copy)]
pub(super) struct Query {
    keys: Id,
    divisor: u64,
    result: Id,
    next: u32,
}

impl Query {
    pub(super) fn divisor(self) -> u64 {
        self.divisor
    }

    pub(super) fn next(self) -> u32 {
        self.next
    }

    pub(super) fn result(self) -> Id {
        self.result
    }
}

impl Matcher<'_, '_> {
    fn consecutive_distinct_in_bucket(&self, id: u32, sorted: Id, length: Id) -> Option<u64> {
        let (_, g) = generator(self.plan, id)?;
        let Source::U64Range(range) = g.source() else {
            return None;
        };
        let [first, last] = *range.operands();
        if self.u64_constant(first) != Some(1)
            || range.template().primitive() != P::RangeInclusive
            || after(self.plan, range.prepare())? != g.initialize()
            || range.before_collection_begin()
        {
            return None;
        }
        let add = after(self.plan, self.collection(id)?.begin())?;
        let ([n, one], end) = self.primitive(add, Op::U64Add)? else {
            return None;
        };
        if *n != length
            || end != last
            || self.u64_constant(*one) != Some(1)
            || after(self.plan, add)? != range.prepare()
        {
            return None;
        }

        let i = g.element()?;
        let starts = after(self.plan, g.body())?;
        let (args, past_first) = self.primitive(starts, Op::U64Gt)?;
        if args != [i, first] {
            return None;
        }
        let ends = self.guard(starts, past_first, g.latch())?;
        let (args, in_bounds) = self.primitive(ends, Op::U64Le)?;
        if args != [i, length] {
            return None;
        }
        let predecessor = self.guard(ends, in_bounds, g.latch())?;
        let (args, j) = self.primitive(predecessor, Op::U64Sub)?;
        if args != [i, first] {
            return None;
        }
        let load_a = after(self.plan, predecessor)?;
        let (args, a) = self.library(load_a, P::MatrixScalarAccess)?;
        let load_b = after(self.plan, load_a)?;
        let (other, b) = self.library(load_b, P::MatrixScalarAccess)?;
        if args != [sorted, j] || other != [sorted, i] {
            return None;
        }
        let unequal = after(self.plan, load_b)?;
        let (args, distinct) = self.primitive(unequal, Op::U64Ne)?;
        if args != [a, b] {
            return None;
        }
        let div_a = self.guard(unequal, distinct, g.latch())?;
        let ([value, divisor], q1) = self.primitive(div_a, Op::U64Div)? else {
            return None;
        };
        let div_b = after(self.plan, div_a)?;
        let (args, q2) = self.primitive(div_b, Op::U64Div)?;
        if *value != a || args != [b, *divisor] {
            return None;
        }
        let eq = after(self.plan, div_b)?;
        let (args, same_bucket) = self.primitive(eq, Op::U64Eq)?;
        if args != [q1, q2] {
            return None;
        }
        self.push(self.guard(eq, same_bucket, g.latch())?, id, i)?;
        let divisor = self.u64_constant(*divisor)?;
        (1..=u64::from(u8::MAX))
            .contains(&divisor)
            .then_some(divisor)
    }

    pub(super) fn sorted_conflict(&self, start: u32) -> Option<Query> {
        let ([keys, direction], indices) = self.library(start, P::SequenceValueSortIndices)? else {
            return None;
        };
        // Either sort direction groups equal quotients. Keep the original
        // check when the direction isn't a valid compiled constant.
        if !matches!(self.constant(*direction)?, mech_core::ValueData::Enum(_)) {
            return None;
        }
        let gather = after(self.plan, start)?;
        let (args, sorted) = self.library(gather, P::MatrixRangeAccess)?;
        let count = after(self.plan, gather)?;
        let (current, length) = self.library(count, P::SequenceLength)?;
        if args != [*keys, indices] || current != [sorted] {
            return None;
        }
        let (id, collection) = self.at_begin(after(self.plan, count)?)?;
        let divisor = self.consecutive_distinct_in_bucket(id, sorted, length)?;
        let count = after(self.plan, collection.finish())?;
        let (args, n) = self.library(count, P::SequenceLength)?;
        let end = after(self.plan, count)?;
        let ([word, zero], result) = self.primitive(end, Op::U64Eq)? else {
            return None;
        };
        if args != [collection.output()] || *word != n || self.u64_constant(*zero) != Some(0) {
            return None;
        }
        if !matches!(self.facts.read_roles(indices).ok()?, [Read::Action(site)] if *site == gather)
        {
            return None;
        }
        self.private_region(start, end)?;
        Some(Query {
            keys: *keys,
            divisor,
            result,
            next: after(self.plan, end)?,
        })
    }
}

impl Flow<'_, '_, '_> {
    pub(super) fn sorted_conflict(&mut self, query: Query) -> Result<()> {
        let original = self.body.b.create_block();
        let prepare = self.body.b.create_block();
        let header = self.body.b.create_block();
        let inspect = self.body.b.create_block();
        let check = self.body.b.create_block();
        let update = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.word_params(header, 1);
        self.word_params(done, 1);

        let keys = self.word(query.keys)?;
        let length = self.body.raw(Helper::Length, &[keys])?;
        let oversized =
            self.body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThan, length, MAX_LENGTH as i64);
        self.body
            .b
            .ins()
            .brif(oversized, original, &[], prepare, &[]);

        self.body.b.switch_to_block(prepare);
        let data = self.body.pointer(Helper::Data, keys, length)?;
        let scratch = self.body.b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            BUCKETS,
            4,
        ));
        let buckets = self.body.b.ins().stack_addr(types::I64, scratch, 0);
        let memset = self.body.c_import("memset", 3, None)?;
        let zero = self.iconst(0);
        let one = self.iconst(1);
        let width = self.iconst(u64::from(BUCKETS));
        self.body.b.ins().call(memset, &[buckets, zero, width]);
        self.body.b.ins().jump(header, &[zero.into()]);

        self.body.b.switch_to_block(header);
        let index = self.body.b.block_params(header)[0];
        let more = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, index, length);
        self.body
            .b
            .ins()
            .brif(more, inspect, &[], done, &[one.into()]);

        self.body.b.switch_to_block(inspect);
        let key = self.native_word_at(data, index);
        let divisor = self.iconst(query.divisor);
        let quotient = self.body.b.ins().udiv(key, divisor);
        let fits =
            self.body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, quotient, i64::from(BUCKETS));
        self.body.b.ins().brif(fits, check, &[], original, &[]);

        self.body.b.switch_to_block(check);
        let base = self.body.b.ins().imul(quotient, divisor);
        let remainder = self.body.b.ins().isub(key, base);
        let encoded = self.body.b.ins().iadd_imm(remainder, 1);
        let encoded = self.body.b.ins().ireduce(types::I8, encoded);
        let cell = self.body.b.ins().iadd(buckets, quotient);
        let existing = self
            .body
            .b
            .ins()
            .load(types::I8, MemFlags::trusted(), cell, 0);
        let occupied = self.body.b.ins().icmp_imm(IntCC::NotEqual, existing, 0);
        let different = self.body.b.ins().icmp(IntCC::NotEqual, existing, encoded);
        let conflict = self.body.b.ins().band(occupied, different);
        self.body
            .b
            .ins()
            .brif(conflict, done, &[zero.into()], update, &[]);

        self.body.b.switch_to_block(update);
        self.body
            .b
            .ins()
            .store(MemFlags::trusted(), encoded, cell, 0);
        let next = self.body.b.ins().iadd_imm(index, 1);
        self.body.b.ins().jump(header, &[next.into()]);

        self.body.b.switch_to_block(done);
        let result = self.body.b.block_params(done)[0];
        self.write(query.result, &[result])?;
        self.body
            .b
            .ins()
            .jump(self.blocks[query.next as usize], &[]);

        self.body.b.switch_to_block(original);
        Ok(())
    }
}
