//! Inline selected private compact bodies with their original CLIF signature.

use super::checked_entry::{invalid, provenance, resources::FunctionFacts};
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::{
    cursor::{Cursor, FuncCursor},
    inline::{Inline, InlineCommand},
    ir::{DebugTag, ExternalName, FuncRef, Function, Inst, InstBuilder, Opcode, SourceLoc, Value},
};
use cranelift_module::FuncId;
use std::{borrow::Cow, collections::BTreeMap};

pub(super) struct OnceCalled<'a> {
    pub bodies: &'a BTreeMap<FuncId, &'a Function>,
    pub production: Option<&'a BTreeMap<FuncId, Result<FunctionFacts, NativeCompileError>>>,
}

const PRODUCTION_LOOP: u32 = u32::from_be_bytes(*b"MECH");

fn carry_loops(
    target: &Function,
    loops: impl Iterator<Item = (u32, cranelift_codegen::ir::Block, cranelift_codegen::ir::Block)>,
) -> Cow<'_, Function> {
    let mut loops = loops.peekable();
    if loops.peek().is_none() {
        return Cow::Borrowed(target);
    }
    let mut body = target.clone();
    for (scope, header, latch) in loops {
        for (block, marker) in [
            (header, provenance::HEADER | scope),
            (latch, provenance::LATCH | scope),
        ] {
            let control = body.layout.last_inst(block).expect("retained loop terminator");
            let point = FuncCursor::new(&mut body).at_inst(control).ins().sequence_point();
            body.debug_tags.set(point, [DebugTag::User(PRODUCTION_LOOP), DebugTag::User(marker)]);
        }
    }
    Cow::Owned(body)
}

/// Give the inlined terminators their retained source identities. Cranelift
/// carries the tagged sequence points through the actual call and block remap.
pub(super) fn restore_production_loops(function: &mut Function) -> Result<(), NativeCompileError> {
    let mut markers = Vec::new();
    for block in function.layout.blocks() {
        for point in function.layout.block_insts(block) {
            let [DebugTag::User(PRODUCTION_LOOP), DebugTag::User(marker)] = function.debug_tags.get(point) else {
                continue;
            };
            let control = function.layout.next_inst(point)
                .filter(|&inst| Some(inst) == function.layout.last_inst(block))
                .ok_or_else(|| invalid("inlining separated a source loop from its control edge"))?;
            let kind = marker & !provenance::SITE_MASK;
            if function.dfg.insts[point].opcode() != Opcode::SequencePoint
                || !matches!(kind, provenance::HEADER | provenance::LATCH)
                || !function.dfg.insts[control].opcode().is_branch()
                || kind == provenance::LATCH && function.dfg.insts[control].opcode() != Opcode::Jump
                || matches!(function.srcloc(control).bits() & !provenance::SITE_MASK,
                    provenance::HEADER | provenance::LATCH)
            {
                return Err(invalid("inlining changed a certified source loop edge"));
            }
            markers.push((point, control, *marker));
        }
    }
    for (point, control, marker) in markers {
        function.set_srcloc(control, SourceLoc::new(marker));
        function.debug_tags.set(point, []);
        function.layout.remove_inst(point);
    }
    Ok(())
}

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
        self.bodies
            .get(&id)
            .filter(|target| target.signature == caller.dfg.signatures[external.signature])
            .map_or(InlineCommand::KeepCall, |target| InlineCommand::Inline {
                callee: self.production
                    .and_then(|summaries| summaries.get(&id))
                    .and_then(|result| result.as_ref().ok())
                    .map_or_else(|| Cow::Borrowed(*target), |facts| carry_loops(target, facts.inlining_loops())),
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
        let name = caller.func.declare_imported_user_function(UserExternalName {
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

        assert!(caller.inline(OnceCalled { bodies: &BTreeMap::from([(id, &callee)]), production: None }).unwrap());
        let placed: Vec<_> = caller.func.source_placed_insts.iter().copied().collect();
        assert_eq!(placed.len(), 1);
        assert_eq!(caller.func.dfg.insts[placed[0]].opcode(), Opcode::Fadd);
        assert!(caller.func.layout.inst_block(placed[0]).is_some());
    }

    #[test]
    fn restores_the_inlined_header_and_backedge_at_their_selected_instructions() {
        let mut target = Function::new();
        let mut signature = Signature::new(CallConv::SystemV);
        signature.params.push(AbiParam::new(types::I64));
        target.signature = signature.clone();
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut target, &mut builder);
        let entry = b.create_block();
        let header = b.create_block();
        let latch = b.create_block();
        let done = b.create_block();
        let rank = b.append_block_param(header, types::I64);
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let initial = b.block_params(entry)[0];
        b.ins().jump(header, &[initial.into()]);
        b.switch_to_block(header);
        b.ins().brif(rank, latch, &[], done, &[]);
        b.switch_to_block(latch);
        let next = b.ins().iadd_imm(rank, -1);
        b.ins().jump(header, &[next.into()]);
        b.switch_to_block(done);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();

        let mut caller = Context::new();
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut caller.func, &mut builder);
        let entry = b.create_block();
        b.switch_to_block(entry);
        let signature = b.import_signature(signature);
        let target_id = FuncId::from_u32(7);
        let name = b.func.declare_imported_user_function(UserExternalName::new(0, target_id.as_u32()));
        let fun = b.import_function(ExtFuncData {
            name: ExternalName::user(name), signature, colocated: true, patchable: false,
        });
        let rank = b.ins().iconst(types::I64, 3);
        b.ins().call(fun, &[rank]);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();

        let tagged = carry_loops(&target, [(11, header, latch)].into_iter());
        let bodies = BTreeMap::from([(target_id, tagged.as_ref())]);
        assert!(caller.inline(OnceCalled { bodies: &bodies, production: None }).unwrap());
        let found = |function: &Function, opcode: u32| {
            function.layout.blocks().flat_map(|block| function.layout.block_insts(block))
                .find(|&inst| function.debug_tags.get(inst)
                    == [DebugTag::User(PRODUCTION_LOOP), DebugTag::User(opcode | 11)])
        };
        let mut wrong = caller.clone_for_recompile();
        let bad = found(&wrong.func, provenance::HEADER).unwrap();
        wrong.func.debug_tags.set(bad, [
            DebugTag::User(PRODUCTION_LOOP), DebugTag::User(provenance::LATCH | 11),
        ]);
        assert!(restore_production_loops(&mut wrong.func).is_err());

        let native_header = caller.func.layout.inst_block(found(&caller.func, provenance::HEADER).unwrap()).unwrap();
        let native_latch = caller.func.layout.inst_block(found(&caller.func, provenance::LATCH).unwrap()).unwrap();
        restore_production_loops(&mut caller.func).unwrap();
        let function = &caller.func;
        assert_eq!(function.srcloc(function.layout.last_inst(native_header).unwrap()).bits(),
            provenance::HEADER | 11);
        assert_eq!(function.srcloc(function.layout.last_inst(native_latch).unwrap()).bits(),
            provenance::LATCH | 11);
        assert_eq!(function.block_successors(native_latch).collect::<Vec<_>>(), [native_header]);
        assert!(function.debug_tags.is_empty());
    }
}
