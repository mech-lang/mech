from pathlib import Path
src=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/paired/origins.rs')
p=src.read_text()
p=p.replace('cranelift_codegen::ir::{BlockArg,', 'cranelift_codegen::ir::{Block, BlockArg,')
start=p.index('        let args = |next, sums:')
stop=p.index('        b.switch_to_block(head);',start)
p=p[:start]+'''        // Bound duplication of the general arithmetic body. The existing
        // proof already limits streams and carried accumulators.
        if self.guard.plan.arm.ops.len() <= 32 {
            self.emit_pairs(fold, b, start, stop, seeds, inputs, head, done);
        } else {
            b.ins().jump(head, &args(start, seeds));
        }

'''+p[stop:]
start=p.index('        let values = self')
stop=p.index('        let forward = args(next, &carried);',start)
compute=p[start:stop].replace('let carried = sums','sums').replace('.collect::<Vec<_>>();','.collect()')
p=p[:start]+'''        let carried = self.accumulate(fold, b, inputs, &cells, &sums);
'''+p[stop:]
start=p.index('    fn scalar_member(')
p=p[:start]+'''    fn accumulate(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        inputs: &Inputs,
        cells: &[Value],
        sums: &[Value],
    ) -> Vec<Value> {
'''+compute.replace('inputs, &cells,','inputs, cells,')+'''    }

    // Each lane is one independent origin. Test the first decisive
    // comparison for two consecutive members with one horizontal transfer.
    // Until both tests admit the arithmetic arm, keep the old sums and
    // cursor intact so the single-member loop can resume at that position.
    fn emit_pairs(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        start: Value,
        stop: Value,
        seeds: &[Value],
        inputs: &Inputs,
        single: Block,
        done: Block,
    ) {
        let pair = b.create_block();
        let update = b.create_block();
        let finish = b.create_block();
        let at = b.append_block_param(pair, types::I64);
        for _ in seeds {
            b.append_block_param(pair, types::F64X2);
        }
        // The admitted nonempty span is in bytes. A pair load must
        // end before or at its exclusive limit on every iteration.
        let last = b.ins().iadd_imm(stop, -8);
        let available = b.ins().icmp(IntCC::UnsignedLessThan, start, last);
        let initial = args(start, seeds);
        b.ins().brif(available, pair, &initial, single, &initial);

        b.switch_to_block(pair);
        let sums = b.block_params(pair)[1..].to_vec();
        let flags = MemFlags::new().with_readonly();
        let mut cells = [Vec::new(), Vec::new()];
        for (read, fixed) in fold.reads.iter().zip(&inputs.stable) {
            if let Some(value) = fixed {
                cells[0].push(*value);
                cells[1].push(*value);
            } else {
                let ptr = b.ins().iadd(inputs.pointers[&read.source.get()], at);
                let neighbors = b.ins().load(types::F64X2, flags, ptr, 0);
                for (i, fields) in cells.iter_mut().enumerate() {
                    let value = b.ins().extractlane(neighbors, i as u8);
                    fields.push(b.ins().splat(types::F64X2, value));
                }
            }
        }
        let [first, second] = cells.each_ref().map(|fields| {
            let [left, right] = self.guard.cells.map(|i| fields[i]);
            f64_comparison(b, self.guard.test, left, right)
        });
        let resume = args(at, &sums);
        if self.guard.take_if_true {
            let both = b.ins().band(first, second);
            let all = b.ins().vall_true(both);
            b.ins().brif(all, update, &[], single, &resume);
        } else {
            let either = b.ins().bor(first, second);
            let any = b.ins().vany_true(either);
            b.ins().brif(any, single, &resume, update, &[]);
        }

        b.switch_to_block(update);
        b.seal_block(update);
        let a = self.accumulate(fold, b, inputs, &cells[0], &sums);
        let carried = self.accumulate(fold, b, inputs, &cells[1], &a);
        let next = b.ins().iadd_imm(at, 16);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, last);
        let forward = args(next, &carried);
        b.ins().brif(more, pair, &forward, finish, &[]);
        b.seal_block(pair);
        b.switch_to_block(finish);
        b.seal_block(finish);
        let complete = b.ins().icmp(IntCC::Equal, next, stop);
        b.ins().brif(complete, done, &forward[1..], single, &forward);
    }

'''+p[start:]
p+='''
fn args(next: Value, sums: &[Value]) -> Vec<BlockArg> {
    std::iter::once(next)
        .chain(sums.iter().copied())
        .map(BlockArg::Value)
        .collect()
}
'''
Path('neighbor-guard-groups-src.rs').write_text(p)
file=Path('neighbor-guard-groups-src.rs')
p=file.read_text()
a=p.index('        if self.guard.take_if_true {',p.index('        let resume = args(at, &sums)'))
b=p.index('        b.switch_to_block(update);',a)
p=p[:a]+'''        let admitted = both_members_update(b, self.guard.take_if_true, first, second);
        b.ins().brif(admitted, update, &[], single, &resume);

'''+p[b:]
p+='''
// Each comparison has one all-ones or zero mask per origin.
// For a disjunction every first comparison must be true. For a
// conjunction every first comparison must be false.
fn both_members_update(
    b: &mut FunctionBuilder<'_>,
    take_if_true: bool,
    first: Value,
    second: Value,
) -> Value {
    if take_if_true {
        let both = b.ins().band(first, second);
        b.ins().vall_true(both)
    } else {
        let either = b.ins().bor(first, second);
        let any = b.ins().vany_true(either);
        b.ins().icmp_imm(IntCC::Equal, any, 0)
    }
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn grouped_guards_require_each_member_and_each_origin_to_agree() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder = JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut signature = module.make_signature();
    signature.params.push(AbiParam::new(types::I64));
    signature.returns.push(AbiParam::new(types::I64));
    let variants = [false, true].map(|take_if_true| {
        let function = module.declare_anonymous_function(&signature).unwrap();
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let base = b.block_params(entry)[0];
        let [first, second] = [0, 16].map(|at| b.ins().load(types::I64X2, MemFlags::new(), base, at));
        let decide = both_members_update(&mut b, take_if_true, first, second);
        let result = b.ins().uextend(types::I64, decide);
        b.ins().return_(&[result]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(function, &mut context).unwrap();
        (function, take_if_true)
    });
    module.finalize_definitions().unwrap();
    for (function, take_if_true) in variants {
        // The generated function reads exactly four initialized lane masks.
        let check: unsafe extern "C" fn(*const u64) -> u64 =
            unsafe { std::mem::transmute(module.get_finalized_function(function)) };
        for bits in 0..16 {
            let lanes = [1, 2, 4, 8].map(|mask| bits & mask != 0);
            let masks = lanes.map(|yes| if yes { u64::MAX } else { 0 });
            let expected = lanes.into_iter().all(|yes| yes == take_if_true);
            assert_eq!(unsafe { check(masks.as_ptr()) }, u64::from(expected));
        }
    }
}
'''
file.write_text(p)
