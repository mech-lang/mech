//! Outline one disjoint interval of rows, plane pairs or full stream bands.
//! Captures are immutable; only result and lane-local scratch are writable.
use super::*;
use crate::native_artifact::compiler::{backend, compiled_stack_bytes};
use cranelift_codegen::ir::{AbiParam, StackSlotData, StackSlotKind};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::Module;

pub(super) struct Range {
    pub begin: Value,
    pub end: Value,
    pub lane: Value,
}

pub(super) fn join<M: Module>(
    module: &mut M,
    parent: &mut FunctionBuilder<'_>,
    heap: Value,
    workers: u8,
    units: Value,
    args: &[Value],
    emit: impl FnOnce(
        &mut M,
        &mut FunctionBuilder<'_>,
        &[Value],
        Range,
    ) -> Result<Option<Value>, NativeCompileError>,
) -> Result<leaf::Leaf, NativeCompileError> {
    // Give each pointer, integer and splatted double one aligned slot.
    let slot = parent.create_sized_stack_slot(StackSlotData::new(
        StackSlotKind::ExplicitSlot,
        (16 * args.len()) as u32,
        4,
    ));
    let mut sig = module.make_signature();
    sig.params = vec![AbiParam::new(types::I64); 4];
    sig.returns.push(AbiParam::new(types::I64));
    let id = module.declare_anonymous_function(&sig).map_err(backend)?;
    let mut ctx = module.make_context();
    ctx.func.signature = sig;
    let mut frontend = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(&mut ctx.func, &mut frontend);
    let b = &mut builder;
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [base, begin, end, lane] = *b.block_params(entry) else {
        unreachable!()
    };
    let mut captures = Vec::new();
    for (i, &arg) in args.iter().enumerate() {
        let ty = parent.func.dfg.value_type(arg);
        assert!(ty == types::I64 || ty == types::F64X2);
        let offset = (16 * i) as i32;
        parent.ins().stack_store(arg, slot, offset);
        captures.push(b.ins().load(ty, MemFlags::new(), base, offset));
    }
    let bound = emit(module, b, &captures, Range { begin, end, lane })?;
    let result = bound.unwrap_or_else(|| b.ins().iconst(types::I64, 1));
    b.ins().return_(&[result]);
    b.seal_all_blocks();
    builder.finalize();
    module.define_function(id, &mut ctx).map_err(backend)?;
    let code = ctx
        .compiled_code()
        .ok_or_else(|| backend("missing grid worker code"))?;
    let stack = compiled_stack_bytes(&code.buffer)? as usize;
    let function = module.declare_func_in_func(id, parent.func);
    let function = parent.ins().func_addr(types::I64, function);
    let packet = parent.ins().stack_addr(types::I64, slot, 0);
    let join = arrays::declare_import(module, "mech_compact_grid_join", 5, 1)?;
    let join = module.declare_func_in_func(join, parent.func);
    let max = parent.ins().iconst(types::I64, i64::from(workers));
    let large = parent
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, args[0], 64);
    let one = parent.ins().iconst(types::I64, 1);
    let workers = parent.ins().select(large, max, one);
    let call = parent
        .ins()
        .call(join, &[heap, function, packet, units, workers]);
    Ok(leaf::Leaf {
        code: code.code_info().total_size,
        stack,
        result: bound.map(|_| parent.inst_results(call)[0]),
    })
}
