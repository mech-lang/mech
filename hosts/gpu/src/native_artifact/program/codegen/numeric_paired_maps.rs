//! Schedule the one/two-cell components of a source-proved affine involution.
//! All guards and the unchanged complete source debit precede every write.
use super::numeric_map_dots::paired_terms::reverse_pair;
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::compiler::{backend, f64_arithmetic};
use crate::native_artifact::program::prepare::{
    numeric_maps::dots::{CellPath, CellValue},
    numeric_phase::paired_maps::{Read, Recipe},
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
    let kind = b.func.dfg.value_type(current);
    let lift = |b: &mut FunctionBuilder<'_>, word| {
        if kind.is_vector() { b.ins().splat(kind, word) } else { word }
    };
    let mut values: Vec<Value> = Vec::new();
    for node in &path.values {
        let value = match *node {
            CellValue::Constant(bits) => {
                let word = b.ins().f64const(Ieee64::with_bits(bits));
                lift(b, word)
            }
            CellValue::Capture(id) => {
                let word = *captures
                    .get(&id)
                    .ok_or_else(|| backend("paired map lost invariant F64 capture"))?;
                lift(b, word)
            }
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
/// The paid source continuation retains this disjoint stack bank across
/// pivots. Its pointer and full span cannot change during a private attempt.
pub(super) fn emit_private(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    recipe: &Recipe,
    base: Value,
    elements: u64,
    miss: Block,
    stores: impl FnMut(&mut FunctionBuilder<'_>, i64),
) -> Result<super::numeric_transaction::LoopBound, NativeCompileError> {
    let cutoff = words.read(b, recipe.cutoff as usize);
    let low = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, cutoff, 2);
    let high = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThanOrEqual, cutoff, elements as i64);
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
    let (header, latch) = emit_body(b, recipe, base, cutoff, &captures, stores)?;
    Ok(super::numeric_transaction::LoopBound {
        header,
        latches: [latch].into_iter().collect(),
        maximum: (elements - 1) / 4,
    })
}

fn emit_body(
    b: &mut FunctionBuilder<'_>,
    recipe: &Recipe,
    base: Value,
    cutoff: Value,
    captures: &BTreeMap<u32, Value>,
    mut stores: impl FnMut(&mut FunctionBuilder<'_>, i64),
) -> Result<(Block, Block), NativeCompileError> {
    // The interval 1..cutoff is closed under p(i)=cutoff-i. Two adjacent
    // low cells and their reflected high cells form disjoint components.
    let before = b.ins().iadd_imm(cutoff, -1);
    let groups = b.ins().ushr_imm(before, 2);
    let zero = b.ins().iconst(types::I64, 0);
    let index = b.declare_var(types::I64);
    b.def_var(index, zero);
    let head = b.create_block();
    let body = b.create_block();
    let tail_check = b.create_block();
    let tail = b.create_block();
    let center_check = b.create_block();
    let center = b.create_block();
    let endpoint = b.create_block();
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let at = b.use_var(index);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, groups);
    b.ins().brif(more, body, &[], tail_check, &[]);
    b.switch_to_block(body);
    let offset = b.ins().ishl_imm(at, 1);
    let left = b.ins().iadd_imm(offset, 1);
    let right = b.ins().isub(cutoff, left);
    let low = address(b, base, left);
    let high = address(b, base, right);
    // Within each bank the SIMD lanes follow ascending addresses. Reverse
    // the other bank's lanes when reading the corresponding reflected cells.
    let old_low = b.ins().load(types::F64X2, MemFlags::new(), low, 0);
    let old_high = b.ins().load(types::F64X2, MemFlags::new(), high, -8);
    let reflected_low = reverse_pair(b, old_high);
    let reflected_high = reverse_pair(b, old_low);
    let new_low = expression(b, &recipe.active, &recipe.reads, captures, old_low, reflected_low)?;
    let new_high = expression(b, &recipe.active, &recipe.reads, captures, old_high, reflected_high)?;
    // Both original vectors are read before either can be overwritten.
    b.ins().store(MemFlags::new(), new_low, low, 0);
    b.ins().store(MemFlags::new(), new_high, high, -8);
    stores(b, 4);
    let next = b.ins().iadd_imm(at, 1);
    b.def_var(index, next);
    b.ins().jump(head, &[]);

    b.switch_to_block(tail_check);
    let two_more = b.ins().band_imm(before, 2);
    b.ins().brif(two_more, tail, &[], center_check, &[]);
    b.switch_to_block(tail);
    let offset = b.ins().ishl_imm(groups, 1);
    let left = b.ins().iadd_imm(offset, 1);
    let right = b.ins().isub(cutoff, left);
    let left_pointer = address(b, base, left);
    let right_pointer = address(b, base, right);
    let old_left = b.ins().load(types::F64, MemFlags::new(), left_pointer, 0);
    let old_right = b.ins().load(types::F64, MemFlags::new(), right_pointer, 0);
    let left_result = expression(b, &recipe.active, &recipe.reads, captures, old_left, old_right)?;
    let right_result = expression(b, &recipe.active, &recipe.reads, captures, old_right, old_left)?;
    b.ins().store(MemFlags::new(), left_result, left_pointer, 0);
    b.ins().store(MemFlags::new(), right_result, right_pointer, 0);
    stores(b, 2);
    b.ins().jump(center_check, &[]);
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
    stores(b, 1);
    b.ins().jump(endpoint, &[]);
    b.switch_to_block(endpoint);
    let pointer = address(b, base, cutoff);
    let unused = b.ins().f64const(0.0);
    let result = expression(b, &recipe.endpoint, &[], captures, unused, unused)?;
    b.ins().store(MemFlags::new(), result, pointer, 0);
    stores(b, 1);
    Ok((head, body))
}
