use super::{Root, invalid};
use crate::native_artifact::{
    CompactPort, CompactPortKind, NativeCompileError, compact_runtime::invocation_abi::BYTE_PAIR_CAPACITY_OFFSET,
    compiler::backend,
};
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, StackSlotData, StackSlotKind, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{DataDescription, DataId, FuncId, Linkage, Module};

pub(super) fn define<M: Module>(
    m: &mut M,
    root: &Root,
    ports: &[CompactPort],
    capacity_aware: bool,
    production: bool,
) -> Result<FuncId, NativeCompileError> {
    let mut ctx = m.make_context();
    let sig = &mut ctx.func.signature;
    sig.params = vec![AbiParam::new(types::I64); 3];
    sig.returns = vec![AbiParam::new(types::I64); 2];
    let id = m.declare_anonymous_function(sig).map_err(backend)?;
    let width = root
        .input_words
        .checked_mul(8)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n <= i32::MAX as u32)
        .ok_or_else(|| invalid("native packet exceeds stack offset range"))?;
    let mut fb = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fb);
    let block = b.create_block();
    b.append_block_params_for_function_params(block);
    b.switch_to_block(block);
    let heap = b.block_params(block)[0];
    let args = b.block_params(block)[1];
    let out = b.block_params(block)[2];
    let slot = b.create_sized_stack_slot(StackSlotData::new(
        StackSlotKind::ExplicitSlot,
        width.max(8),
        3,
    ));
    let one = b.ins().iconst(types::I64, 1);
    let zero = b.ins().iconst(types::I64, 0);
    let mut history_loan = None;
    for (i, port) in ports.iter().enumerate() {
        let src = i
            .checked_mul(24)
            .and_then(|n| n.checked_add(16))
            .and_then(|n| i32::try_from(n).ok())
            .ok_or_else(|| invalid("native argument offset overflow"))?;
        let dst = i32::try_from(port.word_offset * 8).map_err(backend)?;
        let load = |b: &mut FunctionBuilder<'_>, field, offset| {
            if production {
                b.set_srcloc(super::production_marks::Role::AdapterLoad.location(i * 3 + field));
            }
            b.ins().load(types::I64, MemFlags::trusted(), args, offset)
        };
        let payload = load(&mut b, 0, src - 8);
        b.ins().stack_store(payload, slot, dst);
        if port.kind.element_bytes().is_some() {
            let len = load(&mut b, 1, src);
            if root.history_worker.is_some_and(|worker| worker.port == i)
                && port.kind == CompactPortKind::U8
            {
                history_loan = Some((payload, len));
            }
            let capacity = if capacity_aware {
                load(&mut b, 2, BYTE_PAIR_CAPACITY_OFFSET as i32 + i as i32 * 8)
            } else {
                len
            };
            for (i, v) in [len, capacity, one, len, zero].into_iter().enumerate() {
                b.ins().stack_store(v, slot, dst + (i as i32 + 1) * 8);
            }
        }
    }
    b.set_srcloc(Default::default());
    let packet = b.ins().stack_addr(types::I64, slot, 0);
    let target = m.declare_func_in_func(root.function, b.func);
    let call = if let Some(worker) = root.history_worker {
        let (data, len) = history_loan.filter(|_| root.heap_abi && production && capacity_aware)
            .ok_or_else(|| invalid("sliding history needs its checked byte loan and heap"))?;
        let entry = b.ins().func_addr(types::I64, target);
        let fill = m.declare_func_in_func(worker.fill, b.func);
        let fill = b.ins().func_addr(types::I64, fill);
        let mut args = vec![heap, packet, out, entry, fill];
        let name = if let Some(prepared) = root.prepared_matches {
            for id in prepared.query_bodies {
                let query = m.declare_func_in_func(id, b.func);
                args.push(b.ins().func_addr(types::I64, query));
            }
            let table = m.declare_data_in_func(prepared.table, b.func);
            args.push(b.ins().global_value(types::I64, table));
            "mech_compact_with_prepared_matches_v5"
        } else {
            "mech_compact_with_sliding_history_v2"
        };
        args.push(b.ins().iconst(types::I64, worker.layout.packed()));
        args.extend([data, len]);
        let mut signature = m.make_signature();
        signature.params = vec![AbiParam::new(types::I64); args.len()];
        signature.returns.extend([AbiParam::new(types::I64); 2]);
        let provider = m.declare_function(name, Linkage::Import, &signature).map_err(backend)?;
        let provider = m.declare_func_in_func(provider, b.func);
        b.ins().call(provider, &args)
    } else if root.heap_abi {
        b.ins().call(target, &[heap, packet, out])
    } else {
        b.ins().call(target, &[packet, out])
    };
    if production {
        b.func.set_srcloc(call, super::production_marks::Role::AdapterCall.location(0));
    }
    let [status, origin] = b.inst_results(call) else {
        unreachable!()
    };
    let result = [*status, *origin];
    b.ins().return_(&result);
    b.seal_all_blocks();
    b.finalize();
    m.define_function(id, &mut ctx).map_err(backend)?;
    Ok(id)
}
fn local<M: Module>(m: &mut M, bytes: &[u8]) -> Result<DataId, NativeCompileError> {
    let id = m.declare_anonymous_data(false, false).map_err(backend)?;
    let mut desc = DataDescription::new();
    desc.define(bytes.into());
    desc.set_align(8);
    m.define_data(id, &desc).map_err(backend)?;
    Ok(id)
}
pub(super) fn record<M: Module>(
    m: &mut M,
    contract: &[u8],
    digest: &[u8; 32],
    entry: FuncId,
    capacity_aware: bool,
    evaluator: Option<FuncId>,
    projection: Option<(FuncId, usize)>,
) -> Result<DataId, NativeCompileError> {
    let data = local(m, contract)?;
    let binding = if let Some(evaluator) = evaluator {
        let id = m.declare_anonymous_data(false, false).map_err(backend)?;
        let mut bytes = vec![0; if projection.is_some() { 56 } else { 40 }];
        bytes[..32].copy_from_slice(digest);
        if let Some((_, prefix)) = projection {
            bytes[48..56].copy_from_slice(&(prefix as u64).to_le_bytes());
        }
        let mut desc = DataDescription::new();
        desc.define(bytes.into());
        desc.set_align(8);
        let function = m.declare_func_in_data(evaluator, &mut desc);
        desc.write_function_addr(32, function);
        if let Some((id, _)) = projection {
            let function = m.declare_func_in_data(id, &mut desc);
            desc.write_function_addr(40, function);
        }
        m.define_data(id, &desc).map_err(backend)?;
        id
    } else {
        local(m, digest)?
    };
    let mut record = vec![0; 64];
    let magic = if projection.is_some() {
        b"MECHCOMPACTAPPV2"
    } else if evaluator.is_some() {
        b"MECHCOMPACTWRKV2"
    } else if capacity_aware {
        b"MECHCOMPACTMODV2"
    } else {
        b"MECHCOMPACTMODV1"
    };
    record[..16].copy_from_slice(magic);
    record[16..24].copy_from_slice(&(1 + u64::from(capacity_aware)).to_le_bytes());
    record[24..32].copy_from_slice(&64u64.to_le_bytes());
    record[40..48].copy_from_slice(&(contract.len() as u64).to_le_bytes());
    let mut desc = DataDescription::new();
    desc.define(record.into());
    desc.set_align(8);
    for (off, id) in [(32, data), (48, binding)] {
        let data = m.declare_data_in_data(id, &mut desc);
        desc.write_data_addr(off, data, 0);
    }
    let fun = m.declare_func_in_data(entry, &mut desc);
    desc.write_function_addr(56, fun);
    let id = m.declare_anonymous_data(false, false).map_err(backend)?;
    m.define_data(id, &desc).map_err(backend)?;
    Ok(id)
}
