from pathlib import Path
root=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold')
out=Path('consecutive-origins-source')
out.mkdir(exist_ok=True)
def emit(file,src):
 p=out/file
 p.parent.mkdir(parents=True,exist_ok=True)
 p.write_text(src)
p='ranges/clipped.rs'
s=(root/p).read_text().replace('''    pub(super) fn admit_adjacent_origin(''','''    pub(super) fn supports_four_origins(&self) -> bool {
        self.counted.as_ref().is_some_and(|proof| proof.width >= 4)
    }

    pub(super) fn admit_adjacent_origin(''')
i=s.index('    pub(super) fn admit_adjacent_origin(')
s=s[:i]+s[i:].replace('    ) {','    ) -> Value {',1).replace('        require(b, inside, single);','''        require(b, inside, single);
        b.ins().isub(limit, offset)''',1)
emit(p,s)
p='ranges/schedule.rs'
s=(root/p).read_text().replace('.map(|count| origins::Memo::reserve(b, count));','''.map(|count| {
                // Keep two pairs of fixed values and reductions resident,
                // with room for their shared cursor and arithmetic operands.
                let wide = cfg!(target_arch = "aarch64")
                    && grid.supports_four_origins()
                    && count <= 4
                    && reads.len() <= 8;
                origins::Memo::reserve(b, count, wide)
            });''')
emit(p,s)
p='paired/origins.rs'
s=(root/p).read_text().replace('two consecutive origins','one or two pairs of origins').replace('Both output lanes see','All output lanes see')
i=s.index('        let cells: Vec<_> = fold')
j=s.index('        let next = b.ins().iadd_imm(offset, 8);',i)
s=s[:i]+'''        // A cursor operand is the same for every fixed origin. Read
        // it once and broadcast it to both pairs of independent sums.
        let cells = inputs.stable.chunks_exact(fold.reads.len());
        let mut shared = vec![None; fold.reads.len()];
        let groups = cells.map(|stable| {
            fold.reads.iter().zip(stable).enumerate().map(|(i, (read, fixed))| {
                fixed.unwrap_or_else(|| *shared[i].get_or_insert_with(|| {
                    let ptr = b.ins().iadd(inputs.pointers[&read.source.get()], offset);
                    let neighbor = b.ins().load(types::F64, flags, ptr, 0);
                    b.ins().splat(types::F64X2, neighbor)
                }))
            }).collect::<Vec<_>>()
        }).collect::<Vec<_>>();
        let count = self.guard.plan.reductions.len();
        debug_assert_eq!(count * groups.len(), sums.len());
''' +s[j:]
i=s.index('        let [left, right] = self.guard.cells')
j=s.index('        if self.guard.take_if_true {',i)
s=s[:i]+'''        let mut condition = None;
        for cells in &groups {
            let [left, right] = self.guard.cells.map(|i| cells[i]);
            let mask = f64_comparison(b, self.guard.test, left, right);
            condition = Some(match condition {
                None => mask,
                Some(prior) if self.guard.take_if_true => b.ins().band(prior, mask),
                Some(prior) => b.ins().bor(prior, mask),
            });
        }
        let condition = condition.expect("at least one origin pair");
''' +s[j:]
i=s.index('        let values = self',s.index('        b.seal_block(update);'))
j=s.index('        let forward = args(next, &carried);',i)
s=s[:i]+'''        let mut carried = Vec::with_capacity(sums.len());
        for (cells, sums) in groups.iter().zip(sums.chunks_exact(count)) {
            let values = self.guard.plan.evaluate(b, fold, inputs, cells, types::F64X2);
            for (&sum, &(op, term)) in sums.iter().zip(&self.guard.plan.reductions) {
                carried.push(f64_arithmetic(b, op, sum, values[term].expect("proved term")));
            }
        }
''' +s[j:]
i=s.index('        let [first, second] =',s.index('        b.seal_block(mixed);'))
j=s.index('        let forward = args(next, &carried);',i)
s=s[:i]+'''        // Do not speculate a division or update through a mixed
        // comparison. Revisit each lane with its original guard chain.
        let mut carried = Vec::with_capacity(sums.len());
        for (cells, sums) in groups.iter().zip(sums.chunks_exact(count)) {
            let [first, second] =
                [0, 1].map(|lane| self.scalar_member(fold, b, inputs, cells, sums, lane));
            for (a, c) in first.into_iter().zip(second) {
                carried.push(pack_pair(b, a, c));
            }
        }
''' +s[j:]
emit(p,s)
p='ranges/schedule/origins.rs'
s=(root/p).read_text().replace('the result for an adjacent origin','adjacent origin results').replace('    accumulators: usize,','    accumulators: usize,\n    wide: bool,',1)
s=s.replace('accumulators: usize) -> Self {','accumulators: usize, wide: bool) -> Self {')
s=s.replace('let bytes = (8 * (1 + 2 * accumulators)) as u32;','''// The key and exact seed words precede the results. With two
        // pairs, store the last origin as well as the next expected one.
        let bytes = (8 * if wide { 2 + 4 * accumulators } else { 1 + 2 * accumulators }) as u32;''')
s=s.replace('let memo = Self { slot, accumulators };','let memo = Self { slot, accumulators, wide };')
a=s.index('        let saved = (0..self.accumulators)')
b=s.index('        b.ins().jump(finish, &saved);',a)
s=s[:a]+'''        // No address is formed until the clipped key, the next origin,
        // and every seed agree. Results are stored in reverse order.
        // A matching key proves 0 <= last - origin <= 2. A hit consumes
        // exactly one result, and a schedule rebuild invalidates the key.
        let saved: Vec<BlockArg> = if self.wide {
            let last = b.ins().stack_load(types::I64, self.slot, self.result_offset(3 * self.accumulators));
            let index = b.ins().isub(last, origin);
            let bytes = b.ins().imul_imm(index, 8 * self.accumulators as i64);
            let base = b.ins().stack_addr(types::I64, self.slot, self.result_offset(0));
            let cell = b.ins().iadd(base, bytes);
            let next = b.ins().iadd_imm(origin, 1);
            let zero = b.ins().iconst(types::I64, 0);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, origin, last);
            let next = b.ins().select(more, next, zero);
            b.ins().stack_store(next, self.slot, 0);
            (0..self.accumulators).map(|lane| b.ins().load(types::F64, MemFlags::new(), cell, (lane*8) as i32).into()).collect()
        } else {
            self.invalidate(b);
            (0..self.accumulators).map(|lane| b.ins().stack_load(types::F64, self.slot, self.result_offset(lane)).into()).collect()
        };
''' +s[b:]
a=s.index('        grid.admit_adjacent_origin(')
b=s.index('        let inputs = Inputs {',a)
s=s[:a]+'''        let remaining = grid.admit_adjacent_origin(b, &cache.tables, origin, single);
        if self.wide {
            // The count predicts useful work. The physical bound must
            // independently cover the two extra fixed reads in every stream.
            let available = b.ins().isub(cache.bound, origin);
            let available = b.ins().umin(available, remaining);
            let fits = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, available, 3);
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
''' +s[b:]
s=s.replace('let packed = seeds\n            .iter()', 'let packed = seeds\n            .iter().cycle().take(seeds.len() * pairs)')
s=s.replace('let mut result = Vec::new();','''let mut result = Vec::new();
        let bits = |b: &mut FunctionBuilder<'_>, value| {
            b.ins().bitcast(types::I64, MemFlags::new(), value)
        };''')
s=s.replace('''            b.ins()
                .stack_store(next, self.slot, self.result_offset(lane));''','''            if pairs == 2 {
                let other = sums[self.accumulators + lane];
                let third = b.ins().extractlane(other, 0);
                let fourth = b.ins().extractlane(other, 1);
                b.ins().stack_store(fourth, self.slot, self.result_offset(lane));
                b.ins().stack_store(third, self.slot, self.result_offset(self.accumulators + lane));
            }
            let row = 2 * (pairs - 1);
            b.ins().stack_store(next, self.slot, self.result_offset(row * self.accumulators + lane));''')
s=s.replace('''        // Publish the memo only after both exact results are present. The''','''        if self.wide {
            let last = b.ins().iadd_imm(origin, (2 * pairs - 1) as i64);
            b.ins().stack_store(last, self.slot, self.result_offset(3 * self.accumulators));
        }
        // Publish the memo only after all exact results are present. The''')
emit(p,s)
p='ranges/schedule/origins.rs'
a=s.index('        // No address is formed')
b=s.index('        b.ins().jump(finish, &saved);',a)
take=s[a:b].replace('let saved: Vec<BlockArg> = if self.wide {', 'if self.wide {').replace('as i32).into()', 'as i32)').replace('self.result_offset(lane)).into()', 'self.result_offset(lane))').rstrip().removesuffix(';')
s=s[:a]+'''        let saved = self.take(b, origin).into_iter().map(BlockArg::Value).collect::<Vec<_>>();
''' +s[b:]
a=s.index('        let mut result = Vec::new();')
b=s.index('        b.ins().jump(finish, &result);',a)
save=s[a:b].replace('result.push(BlockArg::Value(a));','result.push(a);')
s=s[:a]+'''        let result = self.remember(b, origin, seeds, &sums).into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        b.ins().jump(finish, &result);
    }

    fn remember(&self, b: &mut FunctionBuilder<'_>, origin: Value, seeds: &[Value], sums: &[Value]) -> Vec<Value> {
        let pairs = sums.len() / self.accumulators;
        debug_assert_eq!(seeds.len(), self.accumulators);
        debug_assert!(pairs == 1 || (self.wide && pairs == 2));
'''+save+'''        result
    }

    fn take(&self, b: &mut FunctionBuilder<'_>, origin: Value) -> Vec<Value> {
'''+take+'''
    }
}

#[test]
fn origin_memo_preserves_every_pending_lane_and_expires_at_the_last() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};
    for (wide, pairs) in [(false,1), (true,1), (true,2)] {
        let builder = JITBuilder::with_flags(&[("opt_level","speed")], default_libcall_names()).unwrap();
        let mut module = JITModule::new(builder);
        let mut ctx = module.make_context();
        ctx.func.signature = module.make_signature();
        ctx.func.signature.params = vec![AbiParam::new(types::I64);2];
        let function = module.declare_anonymous_function(&ctx.func.signature).unwrap();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func,&mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [source,target] = b.block_params(entry).try_into().unwrap();
        let memo = Memo::reserve(&mut b,3,wide);
        let origin = b.ins().iconst(types::I64,17);
        let sums:Vec<_>=(0..pairs*3).map(|i| b.ins().load(types::F64X2,MemFlags::new(),source,(16*i) as i32)).collect();
        let seeds:Vec<_> = sums[..3].iter().map(|&v| b.ins().extractlane(v,0)).collect();
        let mut result=memo.remember(&mut b,origin,&seeds,&sums);
        for i in 0..pairs*2 {
            if i!=0 {
                let at=b.ins().iadd_imm(origin,i as i64);
                result=memo.take(&mut b,at);
            }
            let key=b.ins().stack_load(types::I64,memo.slot,0);
            for (j, &v) in result.iter().chain([&key]).enumerate() {
                b.ins().store(MemFlags::new(),v,target,((i*4+j)*8) as i32);
            }
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(function,&mut ctx).unwrap();
        module.finalize_definitions().unwrap();
        type Apply=unsafe extern "C" fn(*const u64,*mut u64);
        let apply:Apply=unsafe {std::mem::transmute(module.get_finalized_function(function))};
        let input=[0u64,1<<63,0x7ff8_0000_0000_0042,3,4,5,6,7,8,9,10,11];
        let mut output=[u64::MAX;16];
        // The generated function reads three pairs per group and
        // writes three results plus the next key for each origin.
        unsafe {apply(input.as_ptr(),output.as_mut_ptr());}
        for i in 0..pairs*2 {
            for j in 0..3 {
                assert_eq!(output[4*i+j],input[6*(i/2)+j*2+i%2]);
            }
            assert_eq!(output[4*i+3], if i+1==pairs*2 {0} else {18+i as u64});
        }
        assert!(output[8*pairs..].iter().all(|&v| v==u64::MAX));
    }
}
'''
emit(p,s)
p='paired/origins.rs'
s=(out/p).read_text()
block='''    // Use the same expression-size limit as the four-member fold.
    // Budget two sets of fixed inputs and sums plus one shared cursor
    // set. Leave at least twelve AArch64 vector registers for temporaries.
    pub(in super::super) fn two_pairs(&self, fold: &Kernel) -> bool {
        let fixed = fold.reads.iter().filter(|read| read.fixed().is_some()).count();
        cfg!(target_arch = "aarch64")
            && self.guard.plan.arm.ops.len() <= 28
            && fold.reads.len() + fixed + 2 * fold.accumulators.len() <= 20
    }

'''
mark='    pub(in super::super) fn reduce('
s=s.replace(mark,block+mark,1)
emit(p,s)
p='fixed_inputs.rs'
s=(root/p).read_text().replace('super::paired::OriginPair::prove(self).map(|_| self.accumulators.len())','super::paired::OriginPair::prove(self).map(|pair| (self.accumulators.len(),pair.two_pairs(self)))')
assert 'pair.two_pairs(self)' in s
emit(p,s)
for p in ('ranges.rs','ranges/schedule.rs'):
 s=(root/p).read_text().replace('origins: Option<usize>,','origins: Option<(usize, bool)>,')
 s=s.replace('.map(|count| origins::Memo::reserve(b, count));', '''.map(|(count, wide)| origins::Memo::reserve(b, count, wide && grid.supports_four_origins()));''')
 emit(p,s)
