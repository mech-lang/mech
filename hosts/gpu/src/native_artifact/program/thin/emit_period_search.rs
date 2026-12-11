//! Emit the proved minimum-period search using eight constraint lanes per word.
use super::period_search::Query;
use super::{Flow, IntCC, Result, types};
use crate::native_artifact::program::thin::Helper;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value};

pub(super) const STACK_PERIOD_WIDTH: u32 = 32 * 1024;
const PERIOD_PADDING: u32 = 8;

impl Flow<'_, '_, '_> {
    pub(super) fn period_storage(&mut self) -> Value {
        let slot = *self.period_scratch.get_or_insert_with(|| {
            // Each selected search initializes its entire live mask span.
            // The address never escapes the compiler-owned invocation frame.
            self.body.b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                STACK_PERIOD_WIDTH + PERIOD_PADDING,
                4,
            ))
        });
        self.body.b.ins().stack_addr(types::I64, slot, 0)
    }

    pub(super) fn reserve_period_bytes(&mut self, width: Value, fallback: Block) -> Result<Value> {
        let reserve = self.body.b.create_block();
        let ready = self.body.b.create_block();
        self.body.b.set_cold_block(reserve);
        self.body.b.set_cold_block(ready);
        // The original search can form a one-based selector up to width + 1.
        let too_wide = self.body.b.ins().icmp_imm(
            IntCC::UnsignedGreaterThanOrEqual,
            width,
            mech_core::PORTABLE_SELECTOR_INDEX_MAX as i64,
        );
        self.body
            .b
            .ins()
            .brif(too_wide, fallback, &[], reserve, &[]);

        self.body.b.switch_to_block(reserve);
        let count = self.body.b.ins().iadd_imm(width, i64::from(PERIOD_PADDING));
        let buffer = self.call("mech_thin_scratch_bytes", &[count])?;
        self.body.b.ins().brif(buffer, ready, &[], fallback, &[]);
        self.body.b.switch_to_block(ready);
        Ok(buffer)
    }

    pub(super) fn period_buffer(&mut self, width: Value, fallback: Block) -> Result<Value> {
        let stack = self.period_storage();
        let try_heap = self.body.b.create_block();
        let ready = self.body.b.create_block();
        self.body.b.set_cold_block(try_heap);
        self.word_params(ready, 1);

        let fits = self.body.b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            width,
            i64::from(STACK_PERIOD_WIDTH),
        );
        self.body
            .b
            .ins()
            .brif(fits, ready, &[stack.into()], try_heap, &[]);

        self.body.b.switch_to_block(try_heap);
        let heap = self.reserve_period_bytes(width, fallback)?;
        self.body.b.ins().jump(ready, &[heap.into()]);

        self.body.b.switch_to_block(ready);
        Ok(self.body.b.block_params(ready)[0])
    }

    pub(super) fn bounded_period_search(&mut self, query: Query) -> Result<()> {
        let original = self.body.b.create_block();
        let prepare = self.body.b.create_block();
        let pack = self.body.b.create_block();
        let store = self.body.b.create_block();
        let search = self.body.b.create_block();
        self.word_params(pack, 1);

        let codes = self.word(query.codes)?;
        let length = self.body.raw(Helper::Length, &[codes])?;
        self.body.b.ins().brif(length, prepare, &[], original, &[]);

        self.body.b.switch_to_block(prepare);
        let words = self.body.pointer(Helper::Data, codes, length)?;
        let masks = self.period_buffer(length, original)?;
        let pad = self.body.b.ins().iadd(masks, length);
        let wildcard = self.iconst(u64::MAX);
        let zero = self.iconst(0);
        let one = self.iconst(1);
        let memory = MemFlags::new().with_notrap();
        self.body.b.ins().store(memory, wildcard, pad, 0);
        self.body.b.ins().jump(pack, &[zero.into()]);

        self.body.b.switch_to_block(pack);
        let index = self.body.b.block_params(pack)[0];
        let code = self.native_word_at(words, index);
        let in_palette =
            self.body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, code, query.colors as i64);
        self.body
            .b
            .ins()
            .brif(in_palette, store, &[], original, &[]);

        self.body.b.switch_to_block(store);
        let missing = self.body.b.ins().icmp_imm(IntCC::Equal, code, 0);
        let bit = self.body.b.ins().iadd_imm(code, -1);
        let color = self.body.b.ins().ishl(one, bit);
        let constraint = self.body.b.ins().select(missing, wildcard, color);
        let constraint = self.body.b.ins().ireduce(types::I8, constraint);
        let target = self.body.b.ins().iadd(masks, index);
        self.body.b.ins().store(memory, constraint, target, 0);
        let next = self.body.b.ins().iadd_imm(index, 1);
        let more = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, next, length);
        self.body
            .b
            .ins()
            .brif(more, pack, &[next.into()], search, &[]);

        self.body.b.switch_to_block(search);
        let period = self.find_mask_period(masks, length);
        self.write(query.result, &[period])?;
        self.body
            .b
            .ins()
            .jump(self.blocks[query.next as usize], &[]);

        self.body.b.switch_to_block(original);
        Ok(())
    }

    pub(super) fn find_mask_period(&mut self, masks: Value, length: Value) -> Value {
        let period_loop = self.body.b.create_block();
        let slots = self.body.b.create_block();
        let scan = self.body.b.create_block();
        let advance = self.body.b.create_block();
        let next_slots = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.word_params(period_loop, 1);
        self.word_params(slots, 1);
        self.word_params(scan, 2);
        self.word_params(done, 1);
        let zero = self.iconst(0);
        let one = self.iconst(1);
        let wildcard = self.iconst(u64::MAX);
        let byte_ones = self.iconst(0x0101_0101_0101_0101);
        let high_bits = self.iconst(0x8080_8080_8080_8080);
        self.body.b.ins().jump(period_loop, &[one.into()]);

        self.body.b.switch_to_block(period_loop);
        let period = self.body.b.block_params(period_loop)[0];
        // The row length is always feasible. All residues in a shorter period
        // have at least one position, so each first load is in bounds.
        let no_repeats = self.body.b.ins().icmp(IntCC::Equal, period, length);
        self.body
            .b
            .ins()
            .brif(no_repeats, done, &[period.into()], slots, &[zero.into()]);

        self.body.b.switch_to_block(slots);
        let first = self.body.b.block_params(slots)[0];
        self.body
            .b
            .ins()
            .jump(scan, &[first.into(), wildcard.into()]);

        self.body.b.switch_to_block(scan);
        let index = self.body.b.block_params(scan)[0];
        let prior = self.body.b.block_params(scan)[1];
        let pointer = self.body.b.ins().iadd(masks, index);
        // Contiguous bytes cover consecutive residues. Extra lanes near
        // the last slot are redundant residue checks. Padding is wildcard
        // so a final partial load adds no constraint.
        let packed = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::new().with_notrap(), pointer, 0);
        let feasible = self.body.b.ins().band(prior, packed);
        let borrow = self.body.b.ins().isub(feasible, byte_ones);
        let zero_lane = self.body.b.ins().band_not(borrow, feasible);
        let zero_lane = self.body.b.ins().band(zero_lane, high_bits);
        let longer = self.body.b.ins().iadd_imm(period, 1);
        self.body
            .b
            .ins()
            .brif(zero_lane, period_loop, &[longer.into()], advance, &[]);

        self.body.b.switch_to_block(advance);
        let next = self.body.b.ins().iadd(index, period);
        let more = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, next, length);
        self.body
            .b
            .ins()
            .brif(more, scan, &[next.into(), feasible.into()], next_slots, &[]);

        self.body.b.switch_to_block(next_slots);
        let next = self.body.b.ins().iadd_imm(first, 8);
        let more = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, next, period);
        self.body
            .b
            .ins()
            .brif(more, slots, &[next.into()], done, &[period.into()]);

        self.body.b.switch_to_block(done);
        self.body.b.block_params(done)[0]
    }
}
