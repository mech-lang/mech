//! Check the selected edges from allocation to the loaded and retained owner.

use super::Operand;
use crate::native_artifact::program::{
    codegen::cfg_cleanup::masked_integer_comparison, compact::layout::ARRAY_OWNER,
};
use cranelift_codegen::{
    flowgraph::ControlFlowGraph,
    ir::{self, InstructionData, Opcode, ValueDef, condcodes::IntCC, types},
};
use std::collections::BTreeSet;

#[derive(Eq, PartialEq)]
struct ConditionalOwner {
    owner: ir::Value,
    compared: [ir::Value; 2],
    present_when_equal: bool,
}

fn conditional_owner(f: &ir::Function, value: ir::Value) -> Option<ConditionalOwner> {
    let resolve = |word| f.dfg.try_resolve_aliases(word);
    let value = resolve(value)?;
    if f.dfg.value_type(value) != types::I64 {
        return None;
    }
    let ValueDef::Result(select, 0) = f.dfg.value_def(value) else {
        return None;
    };
    let InstructionData::Ternary { opcode: Opcode::Select, args: [test, yes, no] } =
        f.dfg.insts[select]
    else {
        return None;
    };
    let ValueDef::Result(compare, 0) = f.dfg.value_def(resolve(test)?) else {
        return None;
    };
    let compare = masked_integer_comparison(f, &f.dfg.insts[compare], resolve).unwrap_or(test);
    let ValueDef::Result(compare, 0) = f.dfg.value_def(resolve(compare)?) else {
        return None;
    };
    let InstructionData::IntCompare { opcode: Opcode::Icmp, cond, args: [lhs, rhs] } =
        f.dfg.insts[compare]
    else {
        return None;
    };
    let equal = match cond {
        IntCC::Equal => true,
        IntCC::NotEqual => false,
        _ => return None,
    };
    let (owner, present_when_equal) =
        if Operand::selected(f, yes) == Some(Operand::Constant(0)) {
            (resolve(no)?, !equal)
        } else if Operand::selected(f, no) == Some(Operand::Constant(0)) {
            (resolve(yes)?, equal)
        } else {
            return None;
        };
    let mut compared = [resolve(lhs)?, resolve(rhs)?];
    compared.sort_unstable();
    Some(ConditionalOwner { owner, compared, present_when_equal })
}

/// A rematerialized nullable owner must use the same current backing and
/// the same predicate. Matching the data pointer or refcount width alone
/// cannot substitute for this identity.
pub(in crate::native_artifact::program::compact::checked_entry) fn same_owner(f: &ir::Function, expected: ir::Value, actual: ir::Value) -> bool {
    let Some(expected) = f.dfg.try_resolve_aliases(expected) else { return false };
    if f.dfg.try_resolve_aliases(actual) == Some(expected) {
        return true;
    }
    conditional_owner(f, expected).is_some_and(|owner| {
        conditional_owner(f, actual) == Some(owner)
    })
}

pub(in crate::native_artifact::program::compact::checked_entry) fn owner_when_changed(
    f: &ir::Function,
    actual: ir::Value,
    owner: ir::Value,
    other: ir::Value,
) -> bool {
    let Some(owner) = f.dfg.try_resolve_aliases(owner) else { return false };
    let Some(other) = f.dfg.try_resolve_aliases(other) else { return false };
    if Operand::selected(f, other) == Some(Operand::Constant(0)) && same_owner(f, owner, actual) {
        return true;
    }
    let mut compared = [owner, other];
    compared.sort_unstable();
    conditional_owner(f, actual) == Some(ConditionalOwner {
        owner,
        compared,
        present_when_equal: false,
    })
}

fn predecessor(cfg: &ControlFlowGraph, block: ir::Block) -> Option<(ir::Block, ir::Inst)> {
    let mut edges = cfg.pred_iter(block);
    let edge = edges.next()?;
    edges.next().is_none().then_some((edge.block, edge.inst))
}

/// A branch where reaching `target` requires the tested value to be zero or nonzero.
fn test(f: &ir::Function, inst: ir::Inst, target: ir::Block) -> Option<(ir::Value, bool)> {
    let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[inst] else {
        return None;
    };
    let [yes, no] = blocks.map(|block| block.block(&f.dfg.value_lists));
    let taken = match (yes == target, no == target) {
        (true, false) => true,
        (false, true) => false,
        _ => return None,
    };
    let arg = f.dfg.resolve_aliases(arg);
    let ValueDef::Result(value, 0) = f.dfg.value_def(arg) else {
        return Some((arg, taken));
    };
    let is_zero = |value| Operand::selected(f, value) == Some(Operand::Constant(0));
    let (cond, tested) = match f.dfg.insts[value] {
        InstructionData::IntCompareImm { cond, arg, imm, .. } if imm.bits() == 0 => (cond, arg),
        InstructionData::IntCompare {
            cond,
            args: [left, zero],
            ..
        } if is_zero(zero) => (cond, left),
        InstructionData::IntCompare {
            cond,
            args: [zero, right],
            ..
        } if is_zero(zero) => (cond, right),
        _ => return Some((arg, taken)),
    };
    let nonzero = match cond {
        IntCC::Equal => !taken,
        IntCC::NotEqual => taken,
        _ => return None,
    };
    Some((f.dfg.resolve_aliases(tested), nonzero))
}

pub(super) fn packet_word(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    load: ir::Inst,
    allocation: u32,
) -> bool {
    let slot = match f.dfg.insts[load] {
        InstructionData::StackLoad {
            opcode: Opcode::StackLoad,
            stack_slot,
            offset,
        } if i32::from(offset) == (ARRAY_OWNER * 8) as i32 => stack_slot,
        InstructionData::Load {
            opcode: Opcode::Load,
            offset,
            ..
        } => {
            let Some(Operand::LocalAddress(slot, base)) =
                Operand::selected(f, f.dfg.inst_args(load)[0])
            else {
                return false;
            };
            if base.checked_add(offset.into()) != Some((ARRAY_OWNER * 8) as i32) {
                return false;
            }
            slot
        }
        _ => return false,
    };
    if f.dfg.ctrl_typevar(load) != types::I64 {
        return false;
    }
    let Some(mut block) = f.layout.inst_block(load) else {
        return false;
    };
    let mut before = load;
    let mut success = BTreeSet::new();
    let mut visited = BTreeSet::new();
    while visited.insert(block) {
        while let Some(inst) = f.layout.prev_inst(before) {
            before = inst;
            let opcode = f.dfg.insts[inst].opcode();
            if opcode == Opcode::Call && f.srcloc(inst).bits() == allocation {
                let args = f.dfg.inst_args(inst);
                let results = f.dfg.inst_results(inst);
                return args.len() == 6
                    && results.len() == 1
                    && success.contains(&f.dfg.resolve_aliases(results[0]))
                    && Operand::selected(f, args[5]) == Some(Operand::LocalAddress(slot, 0));
            }
            // No path from another producer or intervening write can supply
            // the packet, even when the operation uses the same stack slot.
            if opcode.is_call() || opcode.can_store() {
                return false;
            }
        }
        let Some((previous, edge)) = predecessor(cfg, block) else {
            return false;
        };
        if let Some((condition, false)) = test(f, edge, block) {
            success.insert(condition);
        }
        block = previous;
        before = edge;
    }
    false
}

pub(super) fn guarded(f: &ir::Function, cfg: &ControlFlowGraph, access: ir::Inst) -> bool {
    let store = f.dfg.insts[access].opcode().can_store();
    let Some(owner) = Operand::selected(f, f.dfg.inst_args(access)[usize::from(store)]) else {
        return false;
    };
    let Some(mut block) = f.layout.inst_block(access) else {
        return false;
    };
    let mut visited = BTreeSet::new();
    while visited.insert(block) {
        // A call could retire or change this owner between test and access.
        if f.layout
            .block_insts(block)
            .take_while(|&inst| inst != access)
            .any(|inst| f.dfg.insts[inst].opcode().is_call())
        {
            return false;
        }
        let Some((previous, edge)) = predecessor(cfg, block) else {
            return false;
        };
        if let Some((condition, true)) = test(f, edge, block)
            && Operand::selected(f, condition).as_ref() == Some(&owner)
        {
            return true;
        }
        block = previous;
    }
    false
}

/// Follow an exact zero or nonzero edge through intervening jumps.
pub(in crate::native_artifact::program::compact::checked_entry) fn publication_guard(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    block: ir::Block,
    value: ir::Value,
    nonzero: bool,
) -> Option<ir::Inst> {
    let value = f.dfg.try_resolve_aliases(value)?;
    guarded_by(f, cfg, block, nonzero, |tested| tested == value)
}

pub(in crate::native_artifact::program::compact::checked_entry) fn guarded_by(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    mut block: ir::Block,
    nonzero: bool,
    matches: impl Fn(ir::Value) -> bool,
) -> Option<ir::Inst> {
    let mut visited = BTreeSet::new();
    while visited.insert(block) {
        let (previous, edge) = predecessor(cfg, block)?;
        if f.dfg.insts[edge].opcode() == Opcode::Jump {
            block = previous;
        } else {
            let (tested, taken) = test(f, edge, block)?;
            return (taken == nonzero && matches(tested)).then_some(edge);
        }
    }
    None
}

/// A nullable owner guard can cover a joined corridor, for example after
/// the release of an alias with its own successful and failed exit paths.
pub(in crate::native_artifact::program::compact::checked_entry) fn dominating_owner_guard(
    context: &cranelift_codegen::Context,
    mut block: ir::Block,
    matches: impl Fn(ir::Value) -> bool,
) -> Option<ir::Inst> {
    let f = &context.func;
    while let Some(dominator) = context.domtree.idom(block) {
        if let Some((_, branch)) = predecessor(&context.cfg, block)
            && test(f, branch, block).is_some_and(|(tested, nonzero)| nonzero && matches(tested))
        {
            return Some(branch);
        }
        block = dominator;
    }
    None
}

/// Find the count available at a selected reference update along a single
/// incoming path. Intervening calls or writes end the proof.
pub(in crate::native_artifact::program::compact::checked_entry) fn reaching_count(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    update: ir::Inst,
    owner: ir::Value,
) -> Option<(ir::Inst, ir::Value)> {
    use ir::MemFlags;
    let mut block = f.layout.inst_block(update)?;
    let mut before = update;
    let mut visited = BTreeSet::new();
    while visited.insert(block) && visited.len() <= 64 {
        while let Some(at) = f.layout.prev_inst(before) {
            before = at;
            let data = f.dfg.insts[at];
            match data {
                InstructionData::Store { opcode: Opcode::Store, flags, args: [count, pointer], offset }
                    if flags == MemFlags::new() && offset == 0.into()
                        && f.dfg.ctrl_typevar(at) == types::I64 && same_owner(f, owner, pointer) =>
                {
                    return Some((at, count));
                }
                InstructionData::Load { opcode: Opcode::Load, flags, arg, offset }
                    if flags == MemFlags::new() && offset == 0.into()
                        && f.dfg.ctrl_typevar(at) == types::I64 && same_owner(f, owner, arg) =>
                {
                    return Some((at, f.dfg.first_result(at)));
                }
                _ if data.opcode().is_call() || data.opcode().can_store()
                    || data.opcode().can_trap() || data.opcode().other_side_effects() =>
                {
                    return None;
                }
                _ => {}
            }
        }
        let (previous, edge) = predecessor(cfg, block)?;
        if !matches!(f.dfg.insts[edge].opcode(), Opcode::Jump | Opcode::Brif) {
            return None;
        }
        block = previous;
        before = edge;
    }
    None
}

/// Recognize a selected reference-count load forwarded from the last store.
pub(in crate::native_artifact::program::compact::checked_entry) fn uninterrupted(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    earlier: ir::Inst,
    later: ir::Inst,
) -> bool {
    let Some(mut block) = f.layout.inst_block(later) else {
        return false;
    };
    let mut before = later;
    let mut visited = BTreeSet::new();
    while visited.insert(block) {
        while let Some(inst) = f.layout.prev_inst(before) {
            before = inst;
            if inst == earlier {
                return true;
            }
            let opcode = f.dfg.insts[inst].opcode();
            if opcode.is_call() || opcode.can_store() || opcode.can_trap() {
                return false;
            }
        }
        let Some((previous, edge)) = predecessor(cfg, block) else {
            return false;
        };
        if f.dfg.insts[edge].opcode() != Opcode::Jump {
            return false;
        }
        block = previous;
        before = edge;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{
        AbiParam, ExtFuncData, ExternalName, InstBuilder, MemFlags, Signature, StackSlotData,
        StackSlotKind,
    };
    use cranelift_codegen::isa::CallConv;
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn rematerialized_owner_preserves_its_backing_and_nullable_predicate() {
        let mut function = ir::Function::new();
        function.signature.params.extend([AbiParam::new(types::I64); 3]);
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut function, &mut builder);
        let entry = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [old, current, stale] = b.block_params(entry).try_into().unwrap();
        let zero = b.ins().iconst(types::I64, 0);
        let equal = b.ins().icmp(IntCC::Equal, old, current);
        let different = b.ins().icmp(IntCC::NotEqual, current, old);
        let expected = b.ins().select(equal, zero, old);
        let selected = b.ins().select(different, old, zero);
        let wrong_backing = b.ins().select(different, stale, zero);
        let wrong_guard = b.ins().select(equal, old, zero);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();

        assert!(same_owner(&function, expected, selected));
        assert!(owner_when_changed(&function, selected, old, current));
        assert!(!same_owner(&function, expected, wrong_backing));
        assert!(!same_owner(&function, expected, wrong_guard));
    }

    #[test]
    fn allocation_requires_its_success_edge_current_packet_and_owner_guard() {
        let marker = ir::SourceLoc::new(17);
        for mutation in 0..6 {
            let mut function = ir::Function::new();
            function.signature.params.push(AbiParam::new(types::I64));
            let mut builder = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut function, &mut builder);
            let entry = b.create_block();
            let received = b.create_block();
            let adopt = b.create_block();
            let done = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let heap = b.block_params(entry)[0];
            let slot =
                b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 48, 3));
            let other =
                b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 48, 3));
            let mut signature = Signature::new(CallConv::SystemV);
            signature.params.extend([AbiParam::new(types::I64); 6]);
            signature.returns.push(AbiParam::new(types::I64));
            let signature = b.import_signature(signature);
            let callee = b.import_function(ExtFuncData {
                name: ExternalName::testcase("allocate"),
                signature,
                colocated: false,
                patchable: false,
            });
            let pointer = b.ins().stack_addr(types::I64, slot, 0);
            let one = b.ins().iconst(types::I64, 1);
            let call = b.ins().call(callee, &[heap, one, one, one, one, pointer]);
            b.func.set_srcloc(call, marker);
            let status = b.inst_results(call)[0];
            if mutation == 1 {
                b.ins().brif(status, received, &[], done, &[]);
            } else {
                b.ins().brif(status, done, &[], received, &[]);
            }
            b.switch_to_block(received);
            if mutation == 2 {
                b.ins().stack_store(one, slot, 40);
            }
            let owner = b.ins().stack_load(
                types::I64,
                if mutation == 3 { other } else { slot },
                if mutation == 4 { 32 } else { 40 },
            );
            let ValueDef::Result(load, 0) = b.func.dfg.value_def(owner) else {
                unreachable!()
            };
            let guard = if mutation == 5 { heap } else { owner };
            b.ins().brif(guard, adopt, &[], done, &[]);
            b.switch_to_block(adopt);
            let references = b.ins().load(types::I64, MemFlags::new(), owner, 0);
            let ValueDef::Result(refs, 0) = b.func.dfg.value_def(references) else {
                unreachable!()
            };
            b.ins().jump(done, &[]);
            b.switch_to_block(done);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let cfg = ControlFlowGraph::with_function(&function);
            assert_eq!(
                packet_word(&function, &cfg, load, marker.bits()),
                matches!(mutation, 0 | 5)
            );
            assert_eq!(guarded(&function, &cfg, refs), mutation != 5);
        }
    }
}
