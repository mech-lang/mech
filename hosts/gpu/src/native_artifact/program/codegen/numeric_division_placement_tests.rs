use super::*;
use cranelift_codegen::ir::{AbiParam, Opcode};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Module, default_libcall_names};

#[test]
fn captured_scalar_division_preserves_one_definition_across_use_blocks() {
    let builder =
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap();
    let module = cranelift_jit::JITModule::new(builder);
    let mut ctx = module.make_context();
    for capture in [true, false] {
        assert!(ctx.func.source_placed_divisions.is_empty());
        ctx.func
            .signature
            .params
            .extend([types::F64, types::F64, types::I64, types::I64].map(AbiParam::new));
        let mut fb = FunctionBuilderContext::new();
        let entry;
        {
            let mut b = FunctionBuilder::new(&mut ctx.func, &mut fb);
            entry = b.create_block();
            let yes = b.create_block();
            let no = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let args = b.block_params(entry).to_vec();
            let q = b.ins().fdiv(args[0], args[1]);
            let bits = b.ins().bitcast(types::I64, MemFlags::new(), q);
            if capture {
                preserve_captured_division(&mut b, bits);
                preserve_captured_division(&mut b, args[3]);
                assert_eq!(b.func.source_placed_divisions.len(), 1);
            }
            b.ins().brif(args[3], yes, &[], no, &[]);
            for (block, offset) in [(yes, 0), (no, 8)] {
                b.switch_to_block(block);
                b.ins().store(MemFlags::new(), bits, args[2], offset);
                b.ins().return_(&[]);
            }
            b.seal_all_blocks();
            b.finalize();
        }
        ctx.optimize(module.isa(), &mut Default::default()).unwrap();
        let mut divisions = Vec::new();
        for block in ctx.func.layout.blocks() {
            for inst in ctx.func.layout.block_insts(block) {
                if ctx.func.dfg.insts[inst].opcode() == Opcode::Fdiv {
                    divisions.push(block);
                }
            }
        }
        if capture {
            assert_eq!(divisions, [entry]);
        } else {
            assert_eq!(divisions.len(), 2);
        }
        ctx.clear();
    }
}
