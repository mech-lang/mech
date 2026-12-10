//! The ordinary literal allocation stubs restore the checked heap from their
//! caller's private frame and supply the unchanged three literal arguments.

use super::{CallConv, ReleaseStubs};
use crate::native_artifact::program::compact::inlining::module_callee;
use cranelift_codegen::{
    Context,
    ir::{self, AbiParam, InstructionData as Data, Opcode, ValueDef, types},
};
use cranelift_module::{FuncId, Linkage, ModuleDeclarations};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct FrameAllocations {
    slot: ir::StackSlot,
    store: ir::Inst,
    stubs: BTreeMap<FuncId, Geometry>,
}

#[derive(Clone, Copy)]
struct Geometry {
    provider: FuncId,
    stride: i64,
    zeroed: bool,
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct BoundAllocation {
    pub stub: FuncId,
    pub provider: FuncId,
    pub heap: ir::Value,
    pub capacity: ir::Value,
    pub stride: i64,
    pub zeroed: bool,
}

pub(in crate::native_artifact::program::compact) const INSTRUCTIONS: u64 = 6;

impl ReleaseStubs {
    pub fn literal_allocations(&self) -> Option<FrameAllocations> {
        let stubs: BTreeMap<_,_> = self.stubs.iter().filter_map(|stub| {
            let (stride, zeroed) = stub.allocation_geometry?;
            Some((stub.function, Geometry { provider: stub.target, stride: stride as i64, zeroed }))
        }).collect();
        (!stubs.is_empty()).then_some(FrameAllocations {
            slot: self.heap_slot,
            store: self.heap_store,
            stubs,
        })
    }
}

impl FrameAllocations {
    pub fn observe_counts(
        &self,
        context: &mut Context,
        counts: &mut BTreeMap<ir::Inst, usize>,
    ) -> Option<()> {
        for (&call, index) in counts {
            let f = &context.func;
            let Data::Call { opcode: Opcode::Call, func_ref, .. } = f.dfg.insts[call]
            else { continue };
            if !self.stubs.contains_key(&module_callee(f, func_ref)?) {
                continue;
            }
            let &[capacity] = f.dfg.inst_args(call) else { return None };
            if f.dfg.try_resolve_aliases(capacity)? != context.observed_value(*index)? {
                return None;
            }
            // Follow this same value at its physical position in the stub.
            *index = context.observe_operand(call, 0, capacity);
        }
        Some(())
    }

    pub fn bind(
        &self,
        context: &Context,
        declarations: &ModuleDeclarations,
    ) -> Option<BTreeMap<ir::Inst, BoundAllocation>> {
        let f = &context.func;
        let frame = context.compiled_code()?.buffer.frame_layout()?;
        let offset = frame.stackslots.get(self.slot)?.offset;
        if offset % 8 != 0 || offset / 8 > 4095
            || offset.checked_add(8)? > frame.frame_to_fp_offset
            || f.sized_stack_slots[self.slot].size != 8
        {
            return None;
        }
        let heap = self.heap_word(context)?;
        let mut calls = BTreeMap::new();
        let word = AbiParam::new(types::I64);
        for inst in f.layout.blocks().flat_map(|block| f.layout.block_insts(block)) {
            let Data::Call { opcode: Opcode::Call, func_ref, .. } = f.dfg.insts[inst]
            else { continue };
            let Some(stub) = module_callee(f, func_ref) else { continue };
            let Some(geometry) = self.stubs.get(&stub) else { continue };
            let [capacity] = f.dfg.inst_args(inst) else { return None };
            let declaration = declarations.get_function_decl(stub);
            let provider = declarations.get_function_decl(geometry.provider);
            let imported = &f.dfg.ext_funcs[func_ref];
            if declaration.linkage != Linkage::Local || !imported.colocated || imported.patchable
                || f.dfg.signatures[imported.signature] != declaration.signature
                || declaration.signature.call_conv != CallConv::AppleAarch64
                || declaration.signature.params.as_slice() != [word]
                || declaration.signature.returns.as_slice() != [word; 2]
                || provider.linkage != Linkage::Import
                || provider.name.as_deref() != Some("mech_compact_allocate_backing")
                || provider.signature.call_conv != CallConv::AppleAarch64
                || provider.signature.params.as_slice() != [word; 5]
                || provider.signature.returns.as_slice() != [word; 2]
                || !matches!(geometry.stride, 1 | 2 | 4 | 8)
                || !context.domtree.dominates(self.store, inst, &f.layout)
            {
                return None;
            }
            calls.insert(inst, BoundAllocation {
                stub, provider: geometry.provider, heap, capacity: *capacity,
                stride: geometry.stride, zeroed: geometry.zeroed,
            });
        }
        Some(calls)
    }

    fn heap_word(&self, context: &Context) -> Option<ir::Value> {
        let f = &context.func;
        let entry = f.layout.entry_block()?;
        if f.layout.inst_block(self.store)? != entry
            || f.dfg.ctrl_typevar(self.store) != types::I64
        {
            return None;
        }
        let mut addresses = BTreeSet::new();
        for inst in f.layout.blocks().flat_map(|block| f.layout.block_insts(block)) {
            if f.dfg.insts[inst].stack_slot() != Some(self.slot) || inst == self.store {
                continue;
            }
            let Data::StackLoad { opcode: Opcode::StackAddr, offset, .. } = f.dfg.insts[inst]
            else { return None };
            if i32::from(offset) != 0 {
                return None;
            }
            addresses.insert(f.dfg.first_result(inst));
        }
        let word = match f.dfg.insts[self.store] {
            Data::StackStore { stack_slot, arg, offset, .. }
                if stack_slot == self.slot && i32::from(offset) == 0 => arg,
            Data::Store { opcode: Opcode::Store, args: [arg, addr], offset, .. }
                if i32::from(offset) == 0 && addresses.contains(&f.dfg.try_resolve_aliases(addr)?) => arg,
            _ => return None,
        };
        if f.layout.blocks().flat_map(|block| f.layout.block_insts(block)).any(|inst| {
            inst != self.store && f.dfg.inst_values(inst)
                .any(|value| addresses.contains(&f.dfg.resolve_aliases(value)))
        }) {
            return None;
        }
        let word = f.dfg.try_resolve_aliases(word)?;
        (f.dfg.value_def(word) == ValueDef::Param(entry, 0)).then_some(word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{cursor::{Cursor, FuncCursor}, ir::{InstBuilder, StackSlotData, StackSlotKind}};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn caller_slot_requires_the_current_heap_and_cannot_escape() {
        let mut context = Context::new();
        let word = AbiParam::new(types::I64);
        context.func.signature.params.extend([word; 2]);
        context.func.signature.returns.push(word);
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [heap, other]: [_; 2] = b.block_params(entry).try_into().unwrap();
        let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
        let store = b.ins().stack_store(heap, slot, 0);
        let ret = b.ins().return_(&[heap]);
        b.seal_all_blocks();
        b.finalize();

        let proof = FrameAllocations { slot, store, stubs: BTreeMap::new() };
        assert_eq!(proof.heap_word(&context), Some(heap));
        context.func.dfg.inst_args_mut(store)[0] = other;
        assert!(proof.heap_word(&context).is_none());
        context.func.dfg.inst_args_mut(store)[0] = heap;

        let pointer = FuncCursor::new(&mut context.func).at_inst(ret).ins().stack_addr(types::I64, slot, 0);
        context.func.dfg.inst_args_mut(ret)[0] = pointer;
        assert!(proof.heap_word(&context).is_none());
    }
}
