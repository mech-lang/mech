//! Schedule the one/two-cell components of a source-proved affine involution.
//! All guards and the unchanged complete source debit precede every write.
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::compiler::{backend, f64_arithmetic};
use crate::native_artifact::program::prepare::{
    numeric_maps::dots::{CellPath, CellValue},
    numeric_phase::{
        matrix_maps::Replacement,
        paired_maps::{Read, Recipe},
    },
    readonly_numeric::Proof,
};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, Value, condcodes::IntCC, immediates::Ieee64, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp as Op;
use std::collections::BTreeMap;
fn require(b: &mut FunctionBuilder<'_>, good: Value, miss: Block) {
    let next = b.create_block();
    b.ins().brif(good, next, &[], miss, &[]);
    b.switch_to_block(next);
}
fn expression(
    b: &mut FunctionBuilder<'_>,
    path: &CellPath,
    reads: &[Read],
    captures: &BTreeMap<u32, Value>,
    current: Value,
    reflected: Value,
) -> Result<Value, NativeCompileError> {
    let mut values: Vec<Value> = Vec::new();
    for node in &path.values {
        let value = match *node {
            CellValue::Constant(bits) => b.ins().f64const(Ieee64::with_bits(bits)),
            CellValue::Capture(id) => *captures
                .get(&id)
                .ok_or_else(|| backend("paired map lost invariant F64 capture"))?,
            CellValue::Read(at) => match reads[at] {
                Read::Current => current,
                Read::Reflected => reflected,
            },
            CellValue::Unary(Op::F64Neg, at) => b.ins().fneg(values[at]),
            CellValue::Unary(Op::F64Sqrt, at) => b.ins().sqrt(values[at]),
            CellValue::Binary(op, [left, right]) => {
                f64_arithmetic(b, op, values[left], values[right])
            }
            _ => return Err(backend("paired map lost total scalar expression")),
        };
        values.push(value);
    }
    Ok(values[path.result])
}
fn address(b: &mut FunctionBuilder<'_>, base: Value, coordinate: Value) -> Value {
    let index = b.ins().iadd_imm(coordinate, -1);
    super::numeric_binary::address(b, base, index)
}
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    shadow: usize,
    proof: &Proof,
    replacement: &Replacement,
    recipe: &Recipe,
    first: Value,
    bytes: u32,
    miss: Block,
) -> Result<(), NativeCompileError> {
    // Only an emitted source-proved paired region enables the generic
    // dominator-scoped loop-context correction for this native function.
    b.func.egraph_restore_dominator_loop_context = true;
    let target = replacement.target;
    let view = shadow + proof.view(target);
    let owned = proof.map_bank(target);
    let current = words.read(b, view);
    let base = words.read(b, owned.map_or(view, |bank| shadow + bank));
    let private = words.read(b, shadow + proof.private_flag(target));
    let private = b.ins().icmp_imm(IntCC::Equal, private, 1);
    let same = b.ins().icmp(IntCC::Equal, current, base);
    let good = b.ins().band(private, same);
    require(b, good, miss);
    let one = b.ins().icmp_imm(IntCC::Equal, first, 1);
    require(b, one, miss);
    let nonnull = b.ins().icmp_imm(IntCC::NotEqual, base, 0);
    require(b, nonnull, miss);
    let size = b.ins().iconst(types::I64, i64::from(bytes));
    let (_, overflow) = b.ins().uadd_overflow(base, size);
    let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    require(b, valid, miss);
    let cutoff = words.read(b, recipe.cutoff as usize);
    let low = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, cutoff, 2);
    let high = b.ins().icmp_imm(
        IntCC::UnsignedLessThanOrEqual,
        cutoff,
        replacement.source.elements as i64,
    );
    let valid = b.ins().band(low, high);
    require(b, valid, miss);
    let mut captures = BTreeMap::new();
    for node in recipe.active.values.iter().chain(&recipe.endpoint.values) {
        if let CellValue::Capture(id) = *node {
            captures.entry(id).or_insert_with(|| {
                let raw = words.read(b, id as usize);
                b.ins().bitcast(types::F64, MemFlags::new(), raw)
            });
        }
    }
    emit_body(b, recipe, base, cutoff, &captures)?;
    words.write(b, view, base);
    let one = b.ins().iconst(types::I64, 1);
    words.write(b, shadow + proof.private_flag(target), one);
    Ok(())
}

fn emit_body(
    b: &mut FunctionBuilder<'_>,
    recipe: &Recipe,
    base: Value,
    cutoff: Value,
    captures: &BTreeMap<u32, Value>,
) -> Result<(), NativeCompileError> {
    // The interval1..cutoff is closed under p(i)=cutoff-i. Distinct
    // components never read one another. No helper/error/debit follows a store.
    let before = b.ins().iadd_imm(cutoff, -1);
    let pairs = b.ins().ushr_imm(before, 1);
    let zero = b.ins().iconst(types::I64, 0);
    let index = b.declare_var(types::I64);
    b.def_var(index, zero);
    let head = b.create_block();
    let body = b.create_block();
    let center_check = b.create_block();
    let center = b.create_block();
    let endpoint = b.create_block();
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let at = b.use_var(index);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, pairs);
    b.ins().brif(more, body, &[], center_check, &[]);
    b.switch_to_block(body);
    let left = b.ins().iadd_imm(at, 1);
    let right = b.ins().isub(cutoff, left);
    let left_pointer = address(b, base, left);
    let right_pointer = address(b, base, right);
    let old_left = b.ins().load(types::F64, MemFlags::new(), left_pointer, 0);
    let old_right = b.ins().load(types::F64, MemFlags::new(), right_pointer, 0);
    let left_result = expression(
        b,
        &recipe.active,
        &recipe.reads,
        captures,
        old_left,
        old_right,
    )?;
    let right_result = expression(
        b,
        &recipe.active,
        &recipe.reads,
        captures,
        old_right,
        old_left,
    )?;
    // Both complete source expressions use the old words before either store.
    b.ins().store(MemFlags::new(), left_result, left_pointer, 0);
    b.ins()
        .store(MemFlags::new(), right_result, right_pointer, 0);
    let next = b.ins().iadd_imm(at, 1);
    b.def_var(index, next);
    b.ins().jump(head, &[]);
    b.switch_to_block(center_check);
    let odd = b.ins().band_imm(cutoff, 1);
    let even = b.ins().icmp_imm(IntCC::Equal, odd, 0);
    b.ins().brif(even, center, &[], endpoint, &[]);
    b.switch_to_block(center);
    let middle = b.ins().ushr_imm(cutoff, 1);
    let pointer = address(b, base, middle);
    let old = b.ins().load(types::F64, MemFlags::new(), pointer, 0);
    let result = expression(b, &recipe.active, &recipe.reads, captures, old, old)?;
    b.ins().store(MemFlags::new(), result, pointer, 0);
    b.ins().jump(endpoint, &[]);
    b.switch_to_block(endpoint);
    let pointer = address(b, base, cutoff);
    let unused = b.ins().f64const(0.0);
    let result = expression(b, &recipe.endpoint, &[], captures, unused, unused)?;
    b.ins().store(MemFlags::new(), result, pointer, 0);
    Ok(())
}

#[cfg(test)]
#[path = "numeric_paired_maps_tests.rs"]
mod tests;
