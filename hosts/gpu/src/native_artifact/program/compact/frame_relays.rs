//! Validate the checked heap carried by ordinary private call stubs.

use super::{CallConv, ReleaseStubs};
use crate::native_artifact::program::compact::{checked_entry::resources::AllocationCount, inlining::module_callee};
use cranelift_codegen::{
    Context,
    ir::{self, AbiParam, InstructionData as Data, Opcode, ValueDef, types},
};
use cranelift_module::{FuncId, Linkage, ModuleDeclarations};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct FrameRelays {
    slot: ir::StackSlot,
    store: ir::Inst,
    stubs: BTreeMap<FuncId, Geometry>,
    releases: BTreeMap<FuncId, (FuncId, usize)>,
    writables: BTreeMap<FuncId, WritableRelay>,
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

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct BoundRelease {
    pub stub: FuncId,
    pub provider: FuncId,
    pub heap: ir::Value,
    pub owner: ir::Value,
}

#[derive(Clone, Copy)]
struct WritableRelay {
    provider: FuncId,
    operands: u8,
    returns: usize,
    linkage: Linkage,
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct BoundWritable {
    pub stub: FuncId,
    pub provider: FuncId,
    pub heap: ir::Value,
}

#[derive(Default)]
pub(in crate::native_artifact::program::compact) struct BoundRelays {
    pub allocations: BTreeMap<ir::Inst, BoundAllocation>,
    pub releases: BTreeMap<ir::Inst, BoundRelease>,
    pub writables: BTreeMap<ir::Inst, BoundWritable>,
}

pub(in crate::native_artifact::program::compact) const ALLOCATION_INSTRUCTIONS: u64 = 6;
pub(in crate::native_artifact::program::compact) const RELEASE_INSTRUCTIONS: u64 = 3;
pub(in crate::native_artifact::program::compact) const WRITABLE_INSTRUCTIONS: u64 = 8;

impl ReleaseStubs {
    pub fn checked_relays(&self, declarations: &ModuleDeclarations) -> Option<FrameRelays> {
        let stubs: BTreeMap<_,_> = self.stubs.iter().filter_map(|stub| {
            let (stride, zeroed) = stub.allocation_geometry?;
            Some((stub.function, Geometry { provider: stub.target, stride: stride as i64, zeroed }))
        }).collect();
        let releases: BTreeMap<_,_> = self.stubs.iter().filter_map(|stub| {
            let name = declarations.get_function_decl(stub.target).name.as_deref()?;
            let owners = release_arity(name)?;
            (usize::from(stub.operands) == owners).then_some((stub.function, (stub.target, owners)))
        }).collect();
        let writables: BTreeMap<_, _> = self.stubs.iter().filter_map(|stub| {
            let name = declarations.get_function_decl(stub.target).name.as_deref()?;
            let (operands, returns, linkage) = match name {
                "mech_compact_writable_scalar_backing" => (6, 2, Linkage::Import),
                "mech_compact_append_backing_registers" => (6, 3, Linkage::Local),
                "mech_compact_append_backing_byte_consume" | "mech_compact_append_backing_byte_copy" =>
                    (5, 3, Linkage::Local),
                _ => return None,
            };
            (stub.operands == operands).then_some((stub.function, WritableRelay {
                provider: stub.target, operands, returns, linkage,
            }))
        }).collect();
        (!stubs.is_empty() || !releases.is_empty() || !writables.is_empty()).then_some(FrameRelays {
            slot: self.heap_slot,
            store: self.heap_store,
            stubs,
            releases,
            writables,
        })
    }
}

impl FrameRelays {
    pub fn uses_writable(&self, function: &ir::Function, call: ir::Inst) -> bool {
        let Data::Call { opcode: Opcode::Call, func_ref, .. } = function.dfg.insts[call]
        else { return false };
        module_callee(function, func_ref).is_some_and(|callee| self.writables.contains_key(&callee))
    }

    pub fn observe_counts(
        &self,
        context: &mut Context,
        counts: &mut BTreeMap<ir::Inst, AllocationCount>,
    ) -> Option<()> {
        for (&call, count) in counts {
            let f = &context.func;
            let Data::Call { opcode: Opcode::Call, func_ref, .. } = f.dfg.insts[call]
            else { continue };
            if !self.stubs.contains_key(&module_callee(f, func_ref)?) {
                continue;
            }
            let &[capacity] = f.dfg.inst_args(call) else { return None };
            if f.dfg.try_resolve_aliases(capacity)? != context.observed_value(count.observation)? {
                return None;
            }
            // Follow this same value at its physical position in the stub.
            count.observation = context.observe_operand(call, 0, capacity);
        }
        Some(())
    }

    pub fn bind(
        &self,
        context: &Context,
        declarations: &ModuleDeclarations,
    ) -> Option<BoundRelays> {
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
        let mut calls = BoundRelays::default();
        let word = AbiParam::new(types::I64);
        for inst in f.layout.blocks().flat_map(|block| f.layout.block_insts(block)) {
            let Data::Call { opcode: Opcode::Call, func_ref, .. } = f.dfg.insts[inst]
            else { continue };
            let Some(stub) = module_callee(f, func_ref) else { continue };
            let allocation = self.stubs.get(&stub);
            let release = self.releases.get(&stub);
            let writable = self.writables.get(&stub);
            let (provider, forwarded, params, results, linkage) = match (allocation, release, writable) {
                (Some(geometry), None, None) => (geometry.provider, 1, 5, 2, Linkage::Import),
                (None, Some(&(provider, owners)), None) => (provider, owners, owners + 1, 1, Linkage::Import),
                (None, None, Some(relay)) => {
                    let operands = usize::from(relay.operands);
                    (relay.provider, operands, operands + 1, relay.returns, relay.linkage)
                }
                (None, None, None) => continue,
                _ => return None,
            };
            let arguments = f.dfg.inst_args(inst);
            if arguments.len() != forwarded {
                return None;
            }
            let declaration = declarations.get_function_decl(stub);
            let runtime = declarations.get_function_decl(provider);
            let imported = &f.dfg.ext_funcs[func_ref];
            if declaration.linkage != Linkage::Local || !imported.colocated || imported.patchable
                || f.dfg.signatures[imported.signature] != declaration.signature
                || declaration.signature.call_conv != CallConv::AppleAarch64
                || declaration.signature.params.len() != forwarded
                || declaration.signature.params.iter().any(|&abi| abi != word)
                || declaration.signature.returns.len() != results
                || declaration.signature.returns.iter().any(|&abi| abi != word)
                || runtime.linkage != linkage
                || runtime.signature.call_conv != CallConv::AppleAarch64
                || runtime.signature.params.len() != params
                || runtime.signature.returns != declaration.signature.returns
                || runtime.signature.params.iter().any(|&abi| abi != word)
                || !context.domtree.dominates(self.store, inst, &f.layout)
            {
                return None;
            }
            let name = runtime.name.as_deref()?;
            if let Some(geometry) = allocation {
                if name != "mech_compact_allocate_backing" || !matches!(geometry.stride, 1 | 2 | 4 | 8) {
                    return None;
                }
                calls.allocations.insert(inst, BoundAllocation {
                    stub, provider, heap, capacity: arguments[0],
                    stride: geometry.stride, zeroed: geometry.zeroed,
                });
            } else if release.is_some() && release_arity(name) == Some(forwarded) {
                calls.releases.insert(inst, BoundRelease {
                    stub, provider, heap, owner: arguments[0],
                });
            } else if writable.is_some() {
                calls.writables.insert(inst, BoundWritable { stub, provider, heap });
            } else {
                return None;
            }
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

fn release_arity(name: &str) -> Option<usize> {
    Some(match name {
        "mech_compact_release_owner" | "mech_compact_release_nullable" => 1,
        "mech_compact_release_two" => 2,
        "mech_compact_release_three" => 3,
        "mech_compact_release_four" => 4,
        _ => return None,
    })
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

        let proof = FrameRelays {
            slot, store, stubs: BTreeMap::new(), releases: BTreeMap::new(), writables: BTreeMap::new(),
        };
        assert_eq!(proof.heap_word(&context), Some(heap));
        context.func.dfg.inst_args_mut(store)[0] = other;
        assert!(proof.heap_word(&context).is_none());
        context.func.dfg.inst_args_mut(store)[0] = heap;

        let pointer = FuncCursor::new(&mut context.func).at_inst(ret).ins().stack_addr(types::I64, slot, 0);
        context.func.dfg.inst_args_mut(ret)[0] = pointer;
        assert!(proof.heap_word(&context).is_none());
    }
}
