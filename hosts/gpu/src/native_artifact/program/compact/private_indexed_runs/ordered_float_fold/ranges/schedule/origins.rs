//! Keep the result for an adjacent origin in invocation-local scratch.
//! A schedule rebuild invalidates it. A hit requires the exact origin
//! and seed bits under the same borrowed inputs and clipped range key.
use super::super::super::paired::OriginPair;
use super::*;

pub(super) struct Memo {
    slot: StackSlot,
    accumulators: usize,
}

impl Memo {
    pub(super) fn reserve(b: &mut FunctionBuilder<'_>, accumulators: usize) -> Self {
        let bytes = (8 * (1 + 2 * accumulators)) as u32;
        let slot =
            b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, bytes, 3));
        let memo = Self { slot, accumulators };
        memo.invalidate(b);
        memo
    }

    pub(super) fn invalidate(&self, b: &mut FunctionBuilder<'_>) {
        let invalid = b.ins().iconst(types::I64, 0);
        b.ins().stack_store(invalid, self.slot, 0);
    }

    fn seed_offset(lane: usize) -> i32 {
        ((1 + lane) * 8) as i32
    }

    fn result_offset(&self, lane: usize) -> i32 {
        Self::seed_offset(self.accumulators + lane)
    }

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        grid: &clipped::Grid,
        cache: &Cache,
        fold: &Kernel,
        pair: &OriginPair<'_>,
        words: &Words,
        records: Records,
        seeds: &[Value],
        pointers: &BTreeMap<u32, Value>,
        single: Block,
        finish: Block,
    ) {
        require(b, cache.reusable, single);
        let origin = words.read(b, fold.captures[&pair.origin.get()]);
        let expected = b.ins().stack_load(types::I64, self.slot, 0);
        let same = b.ins().icmp(IntCC::Equal, origin, expected);
        let check = b.create_block();
        let compute = b.create_block();
        b.ins().brif(same, check, &[], compute, &[]);

        b.switch_to_block(check);
        b.seal_block(check);
        let bits = |b: &mut FunctionBuilder<'_>, value| {
            b.ins().bitcast(types::I64, MemFlags::new(), value)
        };
        let mut matches = b.ins().iconst(types::I8, 1);
        for (lane, &seed) in seeds.iter().enumerate() {
            let saved = b
                .ins()
                .stack_load(types::I64, self.slot, Self::seed_offset(lane));
            let value = bits(b, seed);
            let equal = b.ins().icmp(IntCC::Equal, value, saved);
            matches = b.ins().band(matches, equal);
        }
        let load = b.create_block();
        b.ins().brif(matches, load, &[], compute, &[]);
        b.switch_to_block(load);
        b.seal_block(load);
        let saved = (0..self.accumulators)
            .map(|lane| {
                b.ins()
                    .stack_load(types::F64, self.slot, self.result_offset(lane))
                    .into()
            })
            .collect::<Vec<_>>();
        self.invalidate(b);
        b.ins().jump(finish, &saved);

        b.switch_to_block(compute);
        b.seal_block(compute);
        let both = b.ins().icmp(IntCC::UnsignedLessThan, origin, cache.bound);
        let useful = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThan, records.count, 1);
        let admitted = b.ins().band(both, useful);
        require(b, admitted, single);
        let (offset, limit) = grid.admit_adjacent_origin(b, &cache.tables, origin, single);

        let flags = MemFlags::new().with_readonly();
        let stable = fold
            .reads
            .iter()
            .map(|read| {
                read.fixed().map(|_| {
                    let ptr = cell_pointer(b, pointers[&read.source.get()], origin);
                    b.ins().load(types::F64X2, flags, ptr, 0)
                })
            })
            .collect();
        // Fixed origin cells have already been loaded from the original
        // inputs. A packed view may replace the streams used by the cursor.
        // Prepare on a miss if the remaining origins predict a single tail
        // that can reuse the span. An existing pack also serves the last pair.
        let prepare = cache.packed.as_ref().map(|_| {
            let parity = b.ins().bxor(offset, limit);
            let parity = b.ins().band_imm(parity, 1);
            b.ins().icmp_imm(IntCC::Equal, parity, 0)
        });
        let (records, count, pointers) = cache.cursor_storage(b, records, pointers.clone(), prepare);
        let inputs = Inputs {
            pointers,
            stable,
            external: BTreeMap::new(),
            keys: None,
            key_limit: None,
        };
        let packed = seeds
            .iter()
            .map(|&x| b.ins().splat(types::F64X2, x))
            .collect();
        let sums = fold_records(
            b,
            records,
            count,
            packed,
            |_| inputs,
            |b, start, stop, carried, inputs| pair.reduce(fold, b, start..stop, carried, inputs),
        );
        let mut result = Vec::new();
        for (lane, (&sum, &seed)) in sums.iter().zip(seeds).enumerate() {
            let a = b.ins().extractlane(sum, 0);
            let next = b.ins().extractlane(sum, 1);
            let seed = bits(b, seed);
            b.ins()
                .stack_store(seed, self.slot, Self::seed_offset(lane));
            b.ins()
                .stack_store(next, self.slot, self.result_offset(lane));
            result.push(BlockArg::Value(a));
        }
        // Publish the memo only after both exact results are present. The
        // original source carrier receives only the current lane.
        let next_origin = b.ins().iadd_imm(origin, 1);
        b.ins().stack_store(next_origin, self.slot, 0);
        b.ins().jump(finish, &result);
    }
}
