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
        assert!(ctx.func.source_placed_insts.is_empty());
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
                assert_eq!(b.func.source_placed_insts.len(), 1);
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

#[test]
fn reduction_coefficients_stay_outside_the_row_loop() {
    let builder =
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap();
    let module = cranelift_jit::JITModule::new(builder);
    let mut ctx = module.make_context();
    ctx.func
        .signature
        .params
        .extend([types::F64X2, types::F64, types::I64, types::I64].map(AbiParam::new));
    let mut fb = FunctionBuilderContext::new();
    let (entry, body);
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fb);
        entry = b.create_block();
        let header = b.create_block();
        body = b.create_block();
        let exit = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.append_block_param(header, types::I64);
        b.switch_to_block(entry);
        let [sum, count, matrix, rows] = b.block_params(entry).try_into().unwrap();
        let root_count = b.ins().sqrt(count);
        b.func.preserve_value_placement(root_count);
        let counts = b.ins().splat(types::F64X2, count);
        let variance = b.ins().fdiv(sum, counts);
        let deviation = b.ins().sqrt(variance);
        let root_counts = b.ins().splat(types::F64X2, root_count);
        let scale = b.ins().fmul(root_counts, deviation);
        b.func.preserve_value_placement(scale);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(header, &[zero.into()]);
        b.switch_to_block(header);
        let row = b.block_params(header)[0];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, row, rows);
        b.ins().brif(more, body, &[], exit, &[]);
        b.switch_to_block(body);
        let offset = b.ins().ishl_imm(row, 4);
        let address = b.ins().iadd(matrix, offset);
        let cell = b.ins().load(types::F64X2, MemFlags::new(), address, 0);
        let value = b.ins().fdiv(cell, scale);
        b.ins().store(MemFlags::new(), value, address, 0);
        let next = b.ins().iadd_imm(row, 1);
        b.ins().jump(header, &[next.into()]);
        b.switch_to_block(exit);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    ctx.optimize(module.isa(), &mut Default::default()).unwrap();
    let function = &ctx.func;
    let blocks_for = |op| {
        function
            .layout
            .blocks()
            .flat_map(|block| {
                function
                    .layout
                    .block_insts(block)
                    .filter(move |&inst| function.dfg.insts[inst].opcode() == op)
                    .map(move |_| block)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(blocks_for(Opcode::Sqrt), [entry, entry]);
    assert_eq!(blocks_for(Opcode::Fmul), [entry]);
    assert_eq!(blocks_for(Opcode::Fdiv), [entry, body]);
}
