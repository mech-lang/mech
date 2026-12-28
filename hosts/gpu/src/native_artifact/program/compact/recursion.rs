//! Direct calls back into one checked lexical region. The first activation
//! runs in the caller. A recursive activation uses the compact owner's
//! ordinary input retain and output transfer conventions, with a decreasing
//! depth argument. The caller keeps all its live references across the call.
use super::{arrays::Arrays, layout::Layout};
use crate::native_artifact::{
    NativeCompileError,
    abi::STATUS_ADMISSION,
    codegen::common::ssa_words::Words,
    compiler::{backend, guard, offset},
};
use cranelift_codegen::ir::{
    AbiParam, Block, FuncRef, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value,
    condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::{Linkage, Module};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchValue, NativeProgramArtifactPlan as Plan,
    NativeRecursiveFrame as Frame,
};
use std::collections::BTreeMap;

pub(super) fn symbol(entry: u32) -> String {
    format!("mech_compact_frame_{entry}")
}

pub(super) fn frames(plan: &Plan) -> BTreeMap<u32, &Frame> {
    let mut frames = BTreeMap::new();
    for block in plan.blocks() {
        if let Action::RecursiveCall { frame, .. } = block.action() {
            frames.entry(frame.entry()).or_insert(frame);
        }
    }
    frames
}

pub(super) fn declare<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    plan: &Plan,
) -> Result<BTreeMap<u32, FuncRef>, NativeCompileError> {
    let mut refs = BTreeMap::new();
    for &entry in frames(plan).keys() {
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); 4];
        sig.returns = vec![AbiParam::new(types::I64); 2];
        let id = module
            .declare_function(&symbol(entry), Linkage::Local, &sig)
            .map_err(backend)?;
        refs.insert(entry, module.declare_func_in_func(id, b.func));
    }
    Ok(refs)
}

fn packet(b: &mut FunctionBuilder<'_>, words: usize) -> Result<Value, NativeCompileError> {
    let bytes = words
        .max(1)
        .checked_mul(8)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| backend("recursive argument packet size overflow"))?;
    let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, bytes, 3));
    Ok(b.ins().stack_addr(types::I64, slot, 0))
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    layout: &Layout,
    arrays: &Arrays,
    entry: FuncRef,
    remaining: Option<Value>,
    frame: &Frame,
    operands: &[NativeMatchValue],
    output: NativeMatchValue,
    error: Block,
) -> Result<(), NativeCompileError> {
    let depth =
        remaining.unwrap_or_else(|| b.ins().iconst(types::I64, frame.recursion_limit() as i64));
    let allowed = b.ins().icmp_imm(IntCC::NotEqual, depth, 0);
    guard(b, allowed, error, STATUS_ADMISSION);
    let next = b.ins().iadd_imm(depth, -1);
    let count = operands
        .iter()
        .try_fold(0usize, |n, v| n.checked_add(layout.ty(v.get()).words))
        .ok_or_else(|| backend("recursive argument count overflow"))?;
    let input = packet(b, count)?;
    let returned = layout.ty(output.get()).words;
    let result = packet(b, returned)?;
    let mut cursor = 0;
    for &v in operands {
        for lane in 0..layout.ty(v.get()).words {
            let value = words.read(b, layout.slot(v.get()) + lane);
            b.ins()
                .store(MemFlags::new(), value, input, offset(cursor)?);
            cursor += 1;
        }
    }
    let call = b.ins().call(entry, &[arrays.heap, input, result, next]);
    let status = b.inst_results(call)[0];
    let origin = b.inst_results(call)[1];
    let failed = b.create_block();
    let success = b.create_block();
    b.ins().brif(status, failed, &[], success, &[]);
    b.switch_to_block(failed);
    // Keep the exact failing site. The compact heap discards all private
    // allocations on a failed invocation; no result has been published.
    b.ins().return_(&[status, origin]);
    b.switch_to_block(success);
    for lane in 0..returned {
        let value = b
            .ins()
            .load(types::I64, MemFlags::new(), result, offset(lane)?);
        words.write(b, layout.slot(output.get()) + lane, value);
    }
    Ok(())
}
