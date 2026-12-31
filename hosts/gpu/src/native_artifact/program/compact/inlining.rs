//! Inline selected private compact bodies with their original CLIF signature.

use cranelift_codegen::{
    inline::{Inline, InlineCommand},
    ir::{ExternalName, FuncRef, Function, Inst, Opcode, Value},
};
use cranelift_module::FuncId;
use std::{borrow::Cow, collections::BTreeMap};

pub(super) struct OnceCalled<'a>(pub(super) &'a BTreeMap<FuncId, &'a Function>);

pub(super) fn module_callee(caller: &Function, callee: FuncRef) -> Option<FuncId> {
    let ExternalName::User(name) = caller.dfg.ext_funcs[callee].name else {
        return None;
    };
    let name = &caller.params.user_named_funcs()[name];
    (name.namespace == 0).then(|| FuncId::from_u32(name.index))
}

impl Inline for OnceCalled<'_> {
    fn inline(
        &mut self,
        caller: &Function,
        _: Inst,
        opcode: Opcode,
        callee: FuncRef,
        _: &[Value],
    ) -> InlineCommand<'_> {
        let Some(id) = module_callee(caller, callee).filter(|_| opcode == Opcode::Call) else {
            return InlineCommand::KeepCall;
        };
        let external = &caller.dfg.ext_funcs[callee];
        self.0
            .get(&id)
            .filter(|target| target.signature == caller.dfg.signatures[external.signature])
            .map_or(InlineCommand::KeepCall, |target| InlineCommand::Inline {
                callee: Cow::Borrowed(*target),
                visit_callee: false,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{
        Context,
        ir::{AbiParam, ExtFuncData, InstBuilder, Signature, UserExternalName, types},
        isa::CallConv,
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn inlining_keeps_source_placed_values() {
        let mut signature = Signature::new(CallConv::Fast);
        signature.params = vec![AbiParam::new(types::F64X2); 2];
        signature.returns.push(AbiParam::new(types::F64X2));

        let mut callee = Function::new();
        callee.signature = signature.clone();
        let mut build = FunctionBuilderContext::new();
        {
            let mut builder = FunctionBuilder::new(&mut callee, &mut build);
            let entry = builder.create_block();
            builder.append_block_params_for_function_params(entry);
            builder.switch_to_block(entry);
            let values = builder.block_params(entry);
            let (left, right) = (values[0], values[1]);
            let sum = builder.ins().fadd(left, right);
            builder.func.preserve_value_placement(sum);
            builder.ins().return_(&[sum]);
            builder.seal_all_blocks();
            builder.finalize();
        }

        let mut caller = Context::new();
        caller.func.signature = signature.clone();
        let id = FuncId::from_u32(7);
        let name = caller
            .func
            .declare_imported_user_function(UserExternalName {
                namespace: 0,
                index: 7,
            });
        let sig = caller.func.import_signature(signature);
        let function = caller.func.import_function(ExtFuncData {
            name: ExternalName::User(name),
            signature: sig,
            colocated: true,
            patchable: false,
        });
        {
            let mut builder = FunctionBuilder::new(&mut caller.func, &mut build);
            let entry = builder.create_block();
            builder.append_block_params_for_function_params(entry);
            builder.switch_to_block(entry);
            let arguments = builder.block_params(entry).to_vec();
            let call = builder.ins().call(function, &arguments);
            let result = builder.inst_results(call)[0];
            builder.ins().return_(&[result]);
            builder.seal_all_blocks();
            builder.finalize();
        }

        assert!(
            caller
                .inline(OnceCalled(&BTreeMap::from([(id, &callee)])))
                .unwrap()
        );
        let placed: Vec<_> = caller.func.source_placed_insts.iter().copied().collect();
        assert_eq!(placed.len(), 1);
        assert_eq!(caller.func.dfg.insts[placed[0]].opcode(), Opcode::Fadd);
        assert!(caller.func.layout.inst_block(placed[0]).is_some());
    }
}
