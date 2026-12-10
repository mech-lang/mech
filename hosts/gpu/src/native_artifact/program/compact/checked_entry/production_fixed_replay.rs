//! Validate a fixed transform's sole callback use before charging its body.
use super::super::production_marks;
use super::{literal, module_callee};
use cranelift_codegen::ir::{self, AbiParam, InstructionData, Opcode, ValueDef, types};
use cranelift_module::{FuncId, FunctionDeclaration, Linkage, ModuleDeclarations};

#[derive(Clone, Copy)]
pub(super) struct Replay {
    pub address: ir::Inst,
    pub target: FuncId,
    pub scalars: u8,
}

pub(super) fn is_provider(declaration: &FunctionDeclaration) -> bool {
    declaration.linkage == Linkage::Import
        && declaration.name.as_deref() == Some("mech_compact_fixed_transform")
}

pub(super) fn bind(
    f: &ir::Function,
    declarations: &ModuleDeclarations,
    provider: FuncId,
    call: ir::Inst,
) -> Option<Replay> {
    production_marks::outline_header(f.srcloc(call).bits())?;
    let InstructionData::Call { opcode: Opcode::Call, func_ref, .. } = f.dfg.insts[call]
    else { return None };
    let &[_, _, _, address, count] = f.dfg.inst_args(call) else { return None };
    let count = literal(f, count)?;
    let scalars = u8::try_from(count).ok().filter(|&count| count <= 4)?;
    let value = f.dfg.try_resolve_aliases(address)?;
    let ValueDef::Result(address, 0) = f.dfg.value_def(value) else { return None };
    let InstructionData::FuncAddr { func_ref: callback, .. } = f.dfg.insts[address]
    else { return None };
    let word = AbiParam::new(types::I64);
    let check_signature = |signature: &ir::Signature, params: usize| {
        signature.call_conv == f.signature.call_conv
            && signature.params.len() == params
            && signature.params.iter().all(|&abi| abi == word)
            && signature.returns.as_slice() == [word; 2]
    };
    let runtime = declarations.get_function_decl(provider);
    let target = module_callee(f, callback)?;
    let body = declarations.get_function_decl(target);
    let imported = &f.dfg.ext_funcs[callback];
    if !is_provider(runtime)
        || !check_signature(&runtime.signature, 5)
        || f.dfg.signatures[f.dfg.ext_funcs[func_ref].signature] != runtime.signature
        || body.linkage != Linkage::Local
        || !imported.colocated
        || imported.patchable
        || !check_signature(&body.signature, 3)
        || f.dfg.signatures[imported.signature] != body.signature
    {
        return None;
    }
    let uses = f.layout.blocks().flat_map(|block| f.layout.block_insts(block))
        .flat_map(|inst| f.dfg.inst_values(inst)
            .filter(move |&operand| f.dfg.try_resolve_aliases(operand) == Some(value))
            .map(move |_| inst));
    uses.eq([call]).then_some(Replay { address, target, scalars })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{InstBuilder, MemFlags};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    #[test]
    fn fixed_replay_requires_one_local_callback_use_and_a_bounded_packet() {
        for (count, escape, expected) in [(2, false, true), (5, false, false), (2, true, false)] {
            let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
            let mut phase = module.make_signature();
            let word = AbiParam::new(types::I64);
            phase.params.extend([word; 3]);
            phase.returns.extend([word; 2]);
            let target = module.declare_function("test_phase", Linkage::Local, &phase).unwrap();
            let mut wrapper = phase.clone();
            wrapper.params.extend([word; 2]);
            let provider = module
                .declare_function("mech_compact_fixed_transform", Linkage::Import, &wrapper)
                .unwrap();
            let mut context = module.make_context();
            context.func.signature = phase;
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let [heap, input, output]: [_; 3] = b.block_params(entry).try_into().unwrap();
            let callback = module.declare_func_in_func(target, b.func);
            let wrapper = module.declare_func_in_func(provider, b.func);
            let address = b.ins().func_addr(types::I64, callback);
            let count = b.ins().iconst(types::I64, count);
            let call = b.ins().call(wrapper, &[heap, input, output, address, count]);
            if escape {
                b.ins().store(MemFlags::new(), address, output, 0);
            }
            let [status, site]: [_; 2] = b.inst_results(call).try_into().unwrap();
            b.ins().return_(&[status, site]);
            b.seal_all_blocks();
            b.finalize();
            context.func.set_srcloc(call, production_marks::outline_call(17, 0).unwrap());
            let bound = bind(&context.func, module.declarations(), provider, call);
            assert_eq!(bound.map(|replay| replay.target), expected.then_some(target));
        }
    }
}
