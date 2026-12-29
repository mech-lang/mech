from pathlib import Path
import subprocess
root=Path('./mech/hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/paired')
src=(root/'origins.rs').read_text()
p=Path('decisive-origin-pairs-origins.rs')
Path('before-'+p.name).write_text(src)
assert 'b.set_cold_block(mixed)' in src
src=src.replace('//! All output lanes see the source element order. On a mixed guard,\n//! finish only that member through the original scalar comparison chain.', '''//! All lanes see the original member order. A pair whose first comparison
//! decides both lanes stays packed even if a different pair needs scalar tests.''')
src=src.replace('use cranelift_codegen::ir::{BlockArg,','use cranelift_codegen::ir::{Block, BlockArg,')
src=src.replace('        let mut condition = None;', '''        let mut masks = Vec::with_capacity(groups.len());
        let mut condition = None;''').replace('            condition = Some(match condition {','''            masks.push(mask);
            condition = Some(match condition {''')
first=src.index('        if self.guard.take_if_true {')
last=src.index('    fn scalar_member(',first)
src=src[:first]+'''        branch_on_pair(b, condition, self.guard.take_if_true, update, mixed);

        b.switch_to_block(update);
        b.seal_block(update);
        let mut carried = Vec::with_capacity(sums.len());
        for (cells, sums) in groups.iter().zip(sums.chunks_exact(count)) {
            carried.extend(self.update_pair(fold, b, inputs, cells, sums));
        }
        record.advance(b, &carried);

        b.switch_to_block(mixed);
        b.seal_block(mixed);
        let mut carried = Vec::with_capacity(sums.len());
        for ((cells, sums), mask) in groups.iter().zip(sums.chunks_exact(count)).zip(masks) {
            // With one pair the combined test already failed. With two,
            // only a pair whose own test failed needs the remaining guards.
            let finish = if groups.len() > 1 {
                let ready = b.create_block();
                let uncertain = b.create_block();
                let finish = b.create_block();
                for _ in sums {
                    b.append_block_param(finish, types::F64X2);
                }
                branch_on_pair(b, mask, self.guard.take_if_true, ready, uncertain);
                b.switch_to_block(ready);
                b.seal_block(ready);
                let values = self.update_pair(fold, b, inputs, cells, sums);
                pass_sums(b, finish, &values);
                b.switch_to_block(uncertain);
                b.seal_block(uncertain);
                Some(finish)
            } else {
                None
            };
            let [first, second] =
                [0, 1].map(|lane| self.scalar_member(fold, b, inputs, cells, sums, lane));
            let values = first.into_iter().zip(second).map(|(a,c)| pack_pair(b,a,c)).collect::<Vec<_>>();
            if let Some(finish)=finish {
                pass_sums(b, finish, &values);
                b.switch_to_block(finish);
                b.seal_block(finish);
                carried.extend_from_slice(b.block_params(finish));
            } else {
                carried.extend(values);
            }
        }
        record.advance(b, &carried);
        record.finish(b)
    }

    fn update_pair(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        inputs: &Inputs,
        cells: &[Value],
        sums: &[Value],
    ) -> Vec<Value> {
        let values=self.guard.plan.evaluate(b, fold, inputs, cells, types::F64X2);
        sums.iter().zip(&self.guard.plan.reductions)
            .map(|(&sum,&(op,term))| f64_arithmetic(b,op,sum,values[term].expect("proved term"))).collect()
    }

'''+src[last:]
src+='''
// The first leaf settles OR on true and AND on false. Never execute
// arithmetic, including division, in a lane with an undecided guard.
fn branch_on_pair(b:&mut FunctionBuilder<'_>, mask:Value, take_if_true:bool, ready:Block, uncertain:Block) {
    if take_if_true {
        let both=b.ins().vall_true(mask);
        b.ins().brif(both,ready,&[],uncertain,&[]);
    } else {
        let any=b.ins().vany_true(mask);
        b.ins().brif(any,uncertain,&[],ready,&[]);
    }
}

fn pass_sums(b:&mut FunctionBuilder<'_>, finish:Block, values:&[Value]) {
    let args=values.iter().copied().map(BlockArg::Value).collect::<Vec<_>>();
    b.ins().jump(finish,&args);
}

#[cfg(all(test,target_arch="aarch64"))]
#[test]
fn first_comparison_must_settle_both_origin_lanes() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder,JITModule};
    use cranelift_module::{Module,default_libcall_names};
    for take_if_true in [true,false] {
        let mut module=JITModule::new(JITBuilder::with_flags(&[("opt_level","speed")],default_libcall_names()).unwrap());
        let mut ctx=module.make_context();
        ctx.func.signature=module.make_signature();
        ctx.func.signature.params.push(AbiParam::new(types::I64));
        ctx.func.signature.returns.push(AbiParam::new(types::I64));
        let func=module.declare_anonymous_function(&ctx.func.signature).unwrap();
        let mut front=FunctionBuilderContext::new();
        let mut b=FunctionBuilder::new(&mut ctx.func,&mut front);
        let entry=b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let ptr=b.block_params(entry)[0];
        let mask=b.ins().load(types::I64X2,MemFlags::new(),ptr,0);
        let ready=b.create_block();
        let uncertain=b.create_block();
        branch_on_pair(&mut b,mask,take_if_true,ready,uncertain);
        for (block,result) in [(ready,1),(uncertain,0)]{
            b.switch_to_block(block);
            let r=b.ins().iconst(types::I64,result);
            b.ins().return_(&[r]);
        }
        b.seal_all_blocks();
        b.finalize();
        module.define_function(func,&mut ctx).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: the declared function accepts one pointer to a two-word mask
        // and returns one I64. The module and both words outlive every call.
        let check:unsafe extern "C" fn(*const u64)->u64=unsafe{std::mem::transmute(module.get_finalized_function(func))};
        for left in [false,true] {
            for right in [false,true] {
                let mask=[left,right].map(|v|if v{u64::MAX}else{0});
                assert_eq!(unsafe { check(mask.as_ptr()) },u64::from(left==take_if_true && right==take_if_true));
            }
        }
    }
}
'''
p.write_text(src)
subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true',p],check=True)
