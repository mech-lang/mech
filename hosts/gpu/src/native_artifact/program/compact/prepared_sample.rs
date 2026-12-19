//! Compile a call of the inlined source sampler on a complete page.
//! Its local zero row, indexed writes, byte sum, and guarded immutable
//! read come from the same typed tail certificates as the caller.
//! The worker borrows the page and receives only the scalar result.
use super::*;
use super::super::{
    checked_entry::{nested_table::Sample, provenance::{HEADER, LATCH, SITE_MASK}},
    constants::Initial,
};
use cranelift_codegen::ir::SourceLoc;
use cranelift_frontend::FunctionBuilderContext;
use std::collections::BTreeMap;

pub(in crate::native_artifact::program::compact) fn sample_function<M: Module>(
    module: &mut M,
    sample: &Sample,
    layout: &Layout,
    constants: &BTreeMap<usize, Initial>,
) -> Result<FuncId, NativeCompileError> {
    let slot = layout.slot(sample.table);
    let Some(&Initial::Table(table)) = constants.get(&slot) else {
        return Err(invalid("sample is missing its immutable source row"));
    };
    if !row(layout.ty(sample.table), 1)
        || !matches!(constants.get(&(slot+1)), Some(Initial::Bits(n)) if *n == sample.length)
    {
        return Err(invalid("sample must use the certified constant byte extent"));
    }
    lower(module, sample, table)
}

fn lower<M: Module>(
    module: &mut M,
    proof: &Sample,
    table: cranelift_module::DataId,
) -> Result<FuncId, NativeCompileError> {
    const DOMAIN: u32 = u8::MAX as u32 + 1;
    if proof.first > proof.end || proof.end > u64::from(DOMAIN)
        || proof.tail == proof.sum || (proof.tail | proof.sum) & !SITE_MASK != 0
        || proof.seed.checked_add((proof.end - proof.first)*u64::from(proof.mark)).is_none()
    {
        return Err(invalid("sample indices or reduction exceed the closed domain"));
    }
    let mut ctx = module.make_context();
    ctx.func.signature.params = vec![AbiParam::new(types::I64); 2];
    ctx.func.signature.returns = vec![AbiParam::new(types::I64)];
    let id = module.declare_anonymous_function(&ctx.func.signature).map_err(backend)?;
    let global = module.declare_data_in_func(table, &mut ctx.func);
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let &[source, count] = b.block_params(entry) else { unreachable!() };
    let finish = b.create_block();
    b.append_block_param(finish, types::I64);
    let start = b.create_block();
    let short = b.ins().iconst(types::I64, proof.short as i64);
    let small = b.ins().icmp_imm(IntCC::UnsignedLessThan, count, proof.cutoff as i64);
    b.ins().brif(small, finish, &[short.into()], start, &[]);
    b.switch_to_block(start);
    let used = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, DOMAIN, 3));
    let zero = b.ins().iconst(types::I64, 0);
    // Only this prefix is observable. The write index is a widened U8.
    for offset in (0..DOMAIN).step_by(size_of::<u64>()) {
        b.ins().stack_store(zero, used, offset as i32);
    }
    let base = b.ins().stack_addr(types::I64, used, 0);
    let cap = b.ins().iconst(types::I64, proof.limit as i64);
    let limit = b.ins().umin(cap, count);
    let mark = b.ins().iconst(types::I8, i64::from(proof.mark));
    let head = b.create_block();
    let fill = b.create_block();
    let reduce = b.create_block();
    let rank = b.append_block_param(head, types::I64);
    b.ins().jump(head, &[zero.into()]);
    b.switch_to_block(head);
    let live = b.ins().icmp(IntCC::UnsignedLessThan, rank, limit);
    let branch = b.ins().brif(live, fill, &[], reduce, &[]);
    b.func.set_srcloc(branch, SourceLoc::new(HEADER | proof.tail));
    b.switch_to_block(fill);
    let address = b.ins().iadd(source, rank);
    let key = b.ins().uload8(types::I64, MemFlags::new(), address, 0);
    let selected = b.ins().iadd(base, key);
    b.ins().store(MemFlags::new(), mark, selected, 0);
    let next = b.ins().iadd_imm(rank, 1);
    let latch = b.ins().jump(head, &[next.into()]);
    b.func.set_srcloc(latch, SourceLoc::new(LATCH | proof.tail));
    b.switch_to_block(reduce);
    let first = b.ins().iconst(types::I64, proof.first as i64);
    let seed = b.ins().iconst(types::I64, proof.seed as i64);
    let fold = b.create_block();
    let add = b.create_block();
    let choose = b.create_block();
    let at = b.append_block_param(fold, types::I64);
    let acc = b.append_block_param(fold, types::I64);
    b.ins().jump(fold, &[first.into(), seed.into()]);
    b.switch_to_block(fold);
    let live = b.ins().icmp_imm(IntCC::UnsignedLessThan, at, proof.end as i64);
    let branch = b.ins().brif(live, add, &[], choose, &[]);
    b.func.set_srcloc(branch, SourceLoc::new(HEADER | proof.sum));
    b.switch_to_block(add);
    let pos = b.ins().iadd(base, at);
    let byte = b.ins().uload8(types::I64, MemFlags::new(), pos, 0);
    let sum = b.ins().iadd(acc, byte);
    let next = b.ins().iadd_imm(at, 1);
    let latch = b.ins().jump(fold, &[next.into(), sum.into()]);
    b.func.set_srcloc(latch, SourceLoc::new(LATCH | proof.sum));
    b.switch_to_block(choose);
    let read = b.create_block();
    let default = b.ins().iconst(types::I64, proof.otherwise as i64);
    let within = b.ins().icmp_imm(IntCC::UnsignedLessThan, acc, proof.length as i64);
    b.ins().brif(within, read, &[], finish, &[default.into()]);
    b.switch_to_block(read);
    let data = b.ins().global_value(types::I64, global);
    let pos = b.ins().iadd(data, acc);
    let result = b.ins().uload8(types::I64, MemFlags::new(), pos, 0);
    b.ins().jump(finish, &[result.into()]);
    b.switch_to_block(finish);
    let result = b.block_params(finish)[0];
    b.ins().return_(&[result]);
    b.seal_all_blocks();
    b.finalize();
    module.define_function(id, &mut ctx).map_err(backend)?;
    Ok(id)
}
