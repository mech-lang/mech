//! Keep adjacent origin results in invocation-local scratch.
//! A schedule rebuild invalidates it. A hit requires the exact origin
//! and seed bits under the same borrowed inputs and clipped range key.
use super::super::super::paired::OriginPair;
use super::*;

pub(super) struct Memo {
    slot: StackSlot,
    accumulators: usize,
    wide: bool,
}

impl Memo {
    pub(super) fn reserve(b: &mut FunctionBuilder<'_>, accumulators: usize, wide: bool) -> Self {
        // The key and exact seed words precede the results. With two
        // pairs, store the last origin as well as the next expected one.
        let bytes = (8 * if wide {
            2 + 4 * accumulators
        } else {
            1 + 2 * accumulators
        }) as u32;
        let slot =
            b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, bytes, 3));
        let memo = Self {
            slot,
            accumulators,
            wide,
        };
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
        let saved = self
            .take(b, origin)
            .into_iter()
            .map(BlockArg::Value)
            .collect::<Vec<_>>();
        b.ins().jump(finish, &saved);

        b.switch_to_block(compute);
        b.seal_block(compute);
        let both = b.ins().icmp(IntCC::UnsignedLessThan, origin, cache.bound);
        let useful = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThan, records.count, 1);
        let admitted = b.ins().band(both, useful);
        require(b, admitted, single);
        let remaining = grid.admit_adjacent_origin(b, &cache.tables, origin, single);
        if self.wide {
            // The count predicts useful work. The physical bound must
            // independently cover the two extra fixed reads in every stream.
            let available = b.ins().isub(cache.bound, origin);
            let available = b.ins().umin(available, remaining);
            let fits = b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, available, 3);
            let four = b.create_block();
            let two = b.create_block();
            b.ins().brif(fits, four, &[], two, &[]);
            b.switch_to_block(four);
            b.seal_block(four);
            self.group(b, fold, pair, origin, records, seeds, pointers, 2, finish);
            b.switch_to_block(two);
            b.seal_block(two);
        }
        self.group(b, fold, pair, origin, records, seeds, pointers, 1, finish);
    }

    fn group(
        &self,
        b: &mut FunctionBuilder<'_>,
        fold: &Kernel,
        pair: &OriginPair<'_>,
        origin: Value,
        records: Records,
        seeds: &[Value],
        pointers: &BTreeMap<u32, Value>,
        pairs: usize,
        finish: Block,
    ) {
        let flags = MemFlags::new().with_readonly();
        let mut stable = Vec::with_capacity(pairs * fold.reads.len());
        for p in 0..pairs {
            stable.extend(fold.reads.iter().map(|read| {
                read.fixed().map(|_| {
                    let ptr = cell_pointer(b, pointers[&read.source.get()], origin);
                    b.ins().load(types::F64X2, flags, ptr, (16 * p) as i32)
                })
            }));
        }
        let inputs = Inputs {
            pointers: pointers.clone(),
            stable,
            external: BTreeMap::new(),
            keys: None,
            key_limit: None,
        };
        let packed = seeds
            .iter()
            .cycle()
            .take(seeds.len() * pairs)
            .map(|&x| b.ins().splat(types::F64X2, x))
            .collect();
        let sums = fold_records(
            b,
            records.base,
            records.count,
            packed,
            |_| inputs,
            |b, start, stop, carried, inputs| pair.reduce(fold, b, start..stop, carried, inputs),
        );
        let result = self
            .remember(b, origin, seeds, &sums)
            .into_iter()
            .map(BlockArg::Value)
            .collect::<Vec<_>>();
        b.ins().jump(finish, &result);
    }

    fn remember(
        &self,
        b: &mut FunctionBuilder<'_>,
        origin: Value,
        seeds: &[Value],
        sums: &[Value],
    ) -> Vec<Value> {
        let pairs = sums.len() / self.accumulators;
        debug_assert_eq!(seeds.len(), self.accumulators);
        debug_assert!(pairs == 1 || (self.wide && pairs == 2));
        let mut result = Vec::new();
        let bits = |b: &mut FunctionBuilder<'_>, value| {
            b.ins().bitcast(types::I64, MemFlags::new(), value)
        };
        for (lane, (&sum, &seed)) in sums.iter().zip(seeds).enumerate() {
            let a = b.ins().extractlane(sum, 0);
            let next = b.ins().extractlane(sum, 1);
            let seed = bits(b, seed);
            b.ins()
                .stack_store(seed, self.slot, Self::seed_offset(lane));
            if pairs == 2 {
                let other = sums[self.accumulators + lane];
                let third = b.ins().extractlane(other, 0);
                let fourth = b.ins().extractlane(other, 1);
                b.ins()
                    .stack_store(fourth, self.slot, self.result_offset(lane));
                b.ins().stack_store(
                    third,
                    self.slot,
                    self.result_offset(self.accumulators + lane),
                );
            }
            let row = 2 * (pairs - 1);
            b.ins().stack_store(
                next,
                self.slot,
                self.result_offset(row * self.accumulators + lane),
            );
            result.push(a);
        }
        if self.wide {
            let last = b.ins().iadd_imm(origin, (2 * pairs - 1) as i64);
            b.ins()
                .stack_store(last, self.slot, self.result_offset(3 * self.accumulators));
        }
        // Publish the memo only after all exact results are present. The
        // original source carrier receives only the current lane.
        let next_origin = b.ins().iadd_imm(origin, 1);
        b.ins().stack_store(next_origin, self.slot, 0);
        result
    }

    fn take(&self, b: &mut FunctionBuilder<'_>, origin: Value) -> Vec<Value> {
        // No address is formed until the clipped key, the next origin,
        // and every seed agree. Results are stored in reverse order.
        // A matching key proves 0 <= last - origin <= 2. A hit consumes
        // exactly one result, and a schedule rebuild invalidates the key.
        if self.wide {
            let last = b.ins().stack_load(
                types::I64,
                self.slot,
                self.result_offset(3 * self.accumulators),
            );
            let index = b.ins().isub(last, origin);
            let bytes = b.ins().imul_imm(index, 8 * self.accumulators as i64);
            let base = b
                .ins()
                .stack_addr(types::I64, self.slot, self.result_offset(0));
            let cell = b.ins().iadd(base, bytes);
            let next = b.ins().iadd_imm(origin, 1);
            let zero = b.ins().iconst(types::I64, 0);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, origin, last);
            let next = b.ins().select(more, next, zero);
            b.ins().stack_store(next, self.slot, 0);
            (0..self.accumulators)
                .map(|lane| {
                    b.ins()
                        .load(types::F64, MemFlags::new(), cell, (lane * 8) as i32)
                })
                .collect()
        } else {
            self.invalidate(b);
            (0..self.accumulators)
                .map(|lane| {
                    b.ins()
                        .stack_load(types::F64, self.slot, self.result_offset(lane))
                })
                .collect()
        }
    }
}

#[test]
fn origin_memo_preserves_every_pending_lane_and_expires_at_the_last() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};
    for (wide, pairs) in [(false, 1), (true, 1), (true, 2)] {
        let builder =
            JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
        let mut module = JITModule::new(builder);
        let mut ctx = module.make_context();
        ctx.func.signature = module.make_signature();
        ctx.func.signature.params = vec![AbiParam::new(types::I64); 2];
        let function = module
            .declare_anonymous_function(&ctx.func.signature)
            .unwrap();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [source, target] = b.block_params(entry).try_into().unwrap();
        let memo = Memo::reserve(&mut b, 3, wide);
        let origin = b.ins().iconst(types::I64, 17);
        let sums: Vec<_> = (0..pairs * 3)
            .map(|i| {
                b.ins()
                    .load(types::F64X2, MemFlags::new(), source, (16 * i) as i32)
            })
            .collect();
        let seeds: Vec<_> = sums[..3]
            .iter()
            .map(|&v| b.ins().extractlane(v, 0))
            .collect();
        let mut result = memo.remember(&mut b, origin, &seeds, &sums);
        for i in 0..pairs * 2 {
            if i != 0 {
                let at = b.ins().iadd_imm(origin, i as i64);
                result = memo.take(&mut b, at);
            }
            let key = b.ins().stack_load(types::I64, memo.slot, 0);
            for (j, &v) in result.iter().chain([&key]).enumerate() {
                b.ins()
                    .store(MemFlags::new(), v, target, ((i * 4 + j) * 8) as i32);
            }
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(function, &mut ctx).unwrap();
        module.finalize_definitions().unwrap();
        type Apply = unsafe extern "C" fn(*const u64, *mut u64);
        let apply: Apply = unsafe { std::mem::transmute(module.get_finalized_function(function)) };
        let input = [
            0u64,
            1 << 63,
            0x7ff8_0000_0000_0042,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
        ];
        let mut output = [u64::MAX; 16];
        // The generated function reads three pairs per group and
        // writes three results plus the next key for each origin.
        unsafe {
            apply(input.as_ptr(), output.as_mut_ptr());
        }
        for i in 0..pairs * 2 {
            for j in 0..3 {
                assert_eq!(output[4 * i + j], input[6 * (i / 2) + j * 2 + i % 2]);
            }
            assert_eq!(
                output[4 * i + 3],
                if i + 1 == pairs * 2 { 0 } else { 18 + i as u64 }
            );
        }
        assert!(output[8 * pairs..].iter().all(|&v| v == u64::MAX));
    }
}
