//! Cranelift callbacks for a proved indexed-history epoch.
use super::checked_entry::resources::{self, ResourceModule};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{
    AbiParam, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage};


const LITTLE: MemFlags = MemFlags::new()
    .with_endianness(Endianness::Little)
    .with_notrap();

fn hash(b: &mut FunctionBuilder<'_>, key: Value, factor: u32) -> Value {
    let product = b.ins().imul_imm(key, i64::from(factor));
    let high = b.ins().ushr_imm(product, 16);
    b.ins().uextend(types::I64, high)
}

fn slot(b: &mut FunctionBuilder<'_>, base: Value, index: Value) -> Value {
    let displacement = b.ins().ishl_imm(index, 1);
    b.ins().iadd(base, displacement)
}

fn insert(
    b: &mut FunctionBuilder<'_>,
    pointer: Value,
    ordinal: Value,
    previous: bool,
) -> Option<Value> {
    let current = b.ins().ireduce(types::I16, ordinal);
    let delta = if previous {
        let last = b.ins().uload16(types::I64, LITTLE, pointer, 0);
        Some(b.ins().isub(ordinal, last))
    } else {
        None
    };
    b.ins().store(LITTLE, current, pointer, 0);
    delta
}

pub(super) fn define<M: ResourceModule>(
    module: &mut M,
    name: &str,
    seed: bool,
    factor: u32,
) -> Result<FuncId, NativeCompileError> {
    let mut signature = module.make_signature();
    signature.params.extend([AbiParam::new(types::I64); 6]);
    let id = module
        .declare_function(name, Linkage::Local, &signature)
        .map_err(backend)?;
    let mut ctx = module.make_context();
    ctx.func.signature = signature;
    let mut context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut context);
    let entry = b.create_block();
    let words = b.create_block();
    let grouped_body = b.create_block();
    let tail = b.create_block();
    let next = b.create_block();
    let done = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.append_block_param(words, types::I64);
    b.append_block_param(tail, types::I64);

    b.switch_to_block(entry);
    let [data, heads, links, start, stop, bias] = b.block_params(entry).try_into().unwrap();
    b.ins().jump(words, &[start.into()]);

    b.switch_to_block(words);
    let position = b.block_params(words)[0];
    let after = b.ins().iadd_imm(position, 4);
    let enough = b.ins().icmp(IntCC::UnsignedLessThan, after, stop);
    b.ins()
        .brif(enough, grouped_body, &[], tail, &[position.into()]);
    b.switch_to_block(grouped_body);
    let address = b.ins().iadd(data, position);
    let key = b.ins().load(types::I64, LITTLE, address, 0);
    let encoded: [Value; 4] = core::array::from_fn(|lane| {
        let shifted = b.ins().ushr_imm(key, lane as i64 * 8);
        let low = b.ins().ireduce(types::I32, shifted);
        hash(&mut b, low, factor)
    });
    let ordinal = b.ins().iadd(position, bias);
    let mut packed = None;
    for (lane, bucket) in encoded.into_iter().enumerate() {
        let pointer = slot(&mut b, heads, bucket);
        let current = b.ins().iadd_imm(ordinal, lane as i64);
        if let Some(delta) = insert(&mut b, pointer, current, !seed) {
            let shifted = b.ins().ishl_imm(delta, lane as i64 * 16);
            packed = Some(packed.map_or(shifted, |prior| b.ins().bor(prior, shifted)));
        }
    }
    if let Some(packed) = packed {
        let link = slot(&mut b, links, position);
        b.ins().store(LITTLE, packed, link, 0);
    }
    b.ins().jump(words, &[after.into()]);

    b.switch_to_block(tail);
    let position = b.block_params(tail)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, position, stop);
    b.ins().brif(more, next, &[], done, &[]);
    b.switch_to_block(next);
    let address = b.ins().iadd(data, position);
    let key = b.ins().load(types::I32, LITTLE, address, 0);
    let bucket = hash(&mut b, key, factor);
    let pointer = slot(&mut b, heads, bucket);
    let current = b.ins().iadd(position, bias);
    if let Some(delta) = insert(&mut b, pointer, current, !seed) {
        let link = slot(&mut b, links, position);
        let delta = b.ins().ireduce(types::I16, delta);
        b.ins().store(LITTLE, delta, link, 0);
    }
    let after = b.ins().iadd_imm(position, 1);
    b.ins().jump(tail, &[after.into()]);
    b.switch_to_block(done);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    ctx.verify(module.isa()).map_err(backend)?;
    module.define_function(id, &mut ctx).map_err(backend)?;
    if module.tracks_production_scopes() {
        module.published_summary(id, resources::summarize_index_epoch(&ctx));
    }
    Ok(id)
}
