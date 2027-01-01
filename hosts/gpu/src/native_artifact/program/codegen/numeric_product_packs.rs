//! Ordered final field kernels under one source-closed aggregate loan.
use super::hooks::Hooks;
use crate::native_artifact::program::{
    prepare::numeric_product_packs::Candidate,
    protocol::{GlobalHelper, abi::NumericProductFrame},
};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, guard},
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeMatchValue;

pub(in crate::native_artifact) fn emit_entry(
    b: &mut FunctionBuilder<'_>,
    hooks: &Hooks,
    site: usize,
    recipe: &Candidate,
    locals: Value,
    is_scalar: impl Fn(NativeMatchValue) -> bool,
    row_pairs: bool,
    row_quartets: bool,
    target: Block,
    error: Block,
) -> Result<(), NativeCompileError> {
    if recipe.entry as usize != site
        || recipe.fields.len() < 2
        || recipe.fields.len() > super::super::prepare::numeric_product_packs::MAX_OUTPUTS
    {
        return Err(backend("numeric output region lost source entry"));
    }
    hooks.library_operation(
        b,
        site,
        GlobalHelper::NumericProductPackPrepare.raw(),
        &recipe.scalars.iter().map(|(_, v)| *v).collect::<Vec<_>>(),
        locals,
        &is_scalar,
        error,
    )?;
    let frame = b.ins().load(types::I64, MemFlags::new(), hooks.result, 0);
    let native = b.create_block();
    let ordinary = b.create_block();
    let cancelled = b.create_block();
    b.ins().brif(frame, native, &[], ordinary, &[]);
    b.switch_to_block(native);
    let finished = b.create_block();
    if let Some(pair) = recipe.shared_product_pair() {
        super::numeric_product_epilogues::shared_matvec::emit(
            b, frame, recipe, pair, &is_scalar, cancelled, finished,
        );
    }
    for (at, field) in recipe.fields.iter().enumerate() {
        let pointer = b.ins().iadd_imm(
            frame,
            (at * std::mem::size_of::<NumericProductFrame>()) as i64,
        );
        let complete = b.create_block();
        super::numeric_product_epilogues::emit_at(
            b,
            pointer,
            field,
            &is_scalar,
            row_pairs,
            row_quartets,
            cancelled,
            complete,
        );
        b.switch_to_block(complete);
    }
    b.ins().jump(finished, &[]);
    b.switch_to_block(finished);
    let count = b.ins().iconst(types::I64, recipe.fields.len() as i64);
    let status = b.ins().iconst(types::I64, 0);
    hooks.call(
        b,
        site,
        GlobalHelper::NumericProductPackFinish,
        [frame, count, status],
        error,
    );
    let actual = b.ins().load(types::I64, MemFlags::new(), hooks.result, 0);
    let accepted = b.ins().icmp_imm(IntCC::Equal, actual, 1);
    let declined = b.create_block();
    b.ins().brif(accepted, target, &[], declined, &[]);
    b.switch_to_block(declined);
    let valid = b.ins().icmp_imm(IntCC::Equal, actual, 2);
    guard(
        b,
        valid,
        error,
        crate::native_artifact::abi::STATUS_INTEGRITY,
    );
    b.ins().jump(ordinary, &[]);
    b.switch_to_block(cancelled);
    let count = b.ins().iconst(types::I64, recipe.fields.len() as i64);
    let status = b.ins().iconst(types::I64, 1);
    hooks.call(
        b,
        site,
        GlobalHelper::NumericProductPackFinish,
        [frame, count, status],
        error,
    );
    let actual = b.ins().load(types::I64, MemFlags::new(), hooks.result, 0);
    let valid = b.ins().icmp_imm(IntCC::Equal, actual, 0);
    guard(
        b,
        valid,
        error,
        crate::native_artifact::abi::STATUS_INTEGRITY,
    );
    b.ins().jump(ordinary, &[]);
    b.switch_to_block(ordinary);
    Ok(())
}
