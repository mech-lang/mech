//! Schedule the one/two-cell components of a source-proved affine involution.
//! All guards and the unchanged complete source debit precede every write.
use super::numeric_map_dots::{ReflectedDotUpdate, paired_terms::{add_pair, reverse_pair}};
use super::numeric_transaction::LoopBound;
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
/// Only an ordered `current + reflected * scale` cell can use the packed
/// multiply. The scalar may originally precede the reflected operand.
fn packed_scale(recipe: &Recipe) -> Option<(&CellValue, bool)> {
    let path = &recipe.active;
    if path.values.len() != 5 {
        return None;
    }
    let CellValue::Binary(Op::F64Add, [current, product]) = path.values[path.result] else {
        return None;
    };
    let CellValue::Read(at) = path.values[current] else {
        return None;
    };
    if recipe.reads[at] != Read::Current {
        return None;
    }
    let CellValue::Binary(Op::F64Mul, [left, right]) = path.values[product] else {
        return None;
    };
    match (&path.values[left], &path.values[right]) {
        (scale @ (CellValue::Constant(_) | CellValue::Capture(_)), CellValue::Read(at))
            if recipe.reads[*at] == Read::Reflected => Some((scale, true)),
        (CellValue::Read(at), scale @ (CellValue::Constant(_) | CellValue::Capture(_)))
            if recipe.reads[*at] == Read::Reflected => Some((scale, false)),
        _ => None,
    }
}

fn emit_vector_prefix(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    cutoff: Value,
    pairs: Value,
    scale: Value,
    swapped: bool,
    dot: Option<&ReflectedDotUpdate<'_>>,
    stores: &mut impl FnMut(&mut FunctionBuilder<'_>, i64),
) -> (Value, Block, Option<Value>) {
    let groups = b.ins().ushr_imm(pairs, 1);
    let two_pairs = b.ins().icmp_imm(IntCC::NotEqual, groups, 0);
    let ready = if swapped {
        // A finite scale cannot compete with the reflected input for NaN
        // propagation. Signed zero, infinities in the input and rounding then
        // match either operand order. Exceptional scales use the scalar loop.
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), scale);
        let magnitude = b.ins().band_imm(bits, i64::MAX);
        let finite = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, magnitude, 0x7ff0_0000_0000_0000);
        b.ins().band(two_pairs, finite)
    } else {
        two_pairs
    };
    let zero = b.ins().iconst(types::I64, 0);
    let prepare = b.create_block();
    let packed = b.create_block();
    let rest = b.create_block();
    for _ in 0..3 {
        b.append_block_param(packed, types::I64);
    }
    b.append_block_param(rest, types::I64);
    let mut idle = vec![zero.into()];
    let seed = dot.map(|_| {
        b.append_block_param(packed, types::I64);
        b.append_block_param(packed, types::F64);
        b.append_block_param(rest, types::F64);
        let zero = b.ins().f64const(0.0);
        idle.push(zero.into());
        zero
    });
    b.ins().brif(ready, prepare, &[], rest, &idle);

    b.switch_to_block(prepare);
    let high_index = b.ins().iadd_imm(cutoff, -2);
    let high = address(b, base, high_index);
    let consumed = b.ins().band_imm(pairs, -2);
    let scale = b.ins().splat(types::F64X2, scale);
    let mut entry = vec![base.into(), high.into(), groups.into()];
    if let Some((dot, seed)) = dot.zip(seed) {
        let offset = b.ins().imul_imm(high_index, 8);
        let capture = b.ins().iadd(dot.capture, offset);
        entry.push(capture.into());
        entry.push(seed.into());
    }
    b.ins().jump(packed, &entry);

    b.switch_to_block(packed);
    let low = b.block_params(packed)[0];
    let high = b.block_params(packed)[1];
    let remaining = b.block_params(packed)[2];
    let old_low = b.ins().load(types::F64X2, MemFlags::new(), low, 0);
    let old_high = b.ins().load(types::F64X2, MemFlags::new(), high, 0);
    let opposite_low = reverse_pair(b, old_high);
    let opposite_high = reverse_pair(b, old_low);
    let low_term = b.ins().fmul(opposite_low, scale);
    let high_term = b.ins().fmul(opposite_high, scale);
    let new_low = b.ins().fadd(old_low, low_term);
    let new_high = b.ins().fadd(old_high, high_term);
    // The four source cells are all loaded before publishing either pair.
    b.ins().store(MemFlags::new(), new_low, low, 0);
    b.ins().store(MemFlags::new(), new_high, high, 0);
    stores(b, 4);
    let next_low = b.ins().iadd_imm(low, 16);
    let next_high = b.ins().iadd_imm(high, -16);
    let next = b.ins().iadd_imm(remaining, -1);
    let mut backedge = vec![next_low.into(), next_high.into(), next.into()];
    let mut result = vec![consumed.into()];
    if let Some(dot) = dot {
        // Low cells are produced in source order. The admitted disjoint
        // capture supplies the next cutoff's weights in reverse order.
        let capture = b.block_params(packed)[3];
        let prior = b.block_params(packed)[4];
        let weights = b.ins().load(types::F64X2, MemFlags::new(), capture, 0);
        let weights = reverse_pair(b, weights);
        let (left, right) = if dot.capture_first { (weights, new_low) } else { (new_low, weights) };
        let sum = add_pair(b, prior, left, right);
        let backward = b.ins().iadd_imm(capture, -16);
        backedge.push(backward.into());
        backedge.push(sum.into());
        result.push(sum.into());
    }
    b.ins().brif(next, packed, &backedge, rest, &result);
    b.switch_to_block(rest);
    let sum = dot.map(|_| b.block_params(rest)[1]);
    (b.block_params(rest)[0], packed, sum)
}

/// The paid source continuation retains this disjoint stack bank across
/// pivots. Its pointer and full span cannot change during a private attempt.
pub(super) fn emit_private(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    recipe: &Recipe,
    base: Value,
    elements: u64,
    bounded: bool,
    miss: Block,
    dot: Option<ReflectedDotUpdate<'_>>,
    stores: impl FnMut(&mut FunctionBuilder<'_>, i64),
) -> Result<Vec<LoopBound>, NativeCompileError> {
    let cutoff = words.read(b, recipe.cutoff as usize);
    if !bounded {
        let low = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, cutoff, 2);
        let high = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, cutoff, elements as i64);
        let valid = b.ins().band(low, high);
        require(b, valid, miss);
    }
    let mut captures = BTreeMap::new();
    for node in recipe.active.values.iter().chain(&recipe.endpoint.values) {
        if let CellValue::Capture(id) = *node {
            captures.entry(id).or_insert_with(|| {
                let raw = words.read(b, id as usize);
                b.ins().bitcast(types::F64, MemFlags::new(), raw)
            });
        }
    }
    emit_body(b, recipe, base, cutoff, elements, &captures, dot.as_ref(), stores)
}

fn emit_body(
    b: &mut FunctionBuilder<'_>,
    recipe: &Recipe,
    base: Value,
    cutoff: Value,
    elements: u64,
    captures: &BTreeMap<u32, Value>,
    dot: Option<&ReflectedDotUpdate<'_>>,
    mut stores: impl FnMut(&mut FunctionBuilder<'_>, i64),
) -> Result<Vec<LoopBound>, NativeCompileError> {
    // The interval 1..cutoff is closed under p(i)=cutoff-i. Distinct
    // components never read one another. No helper/error/debit follows a store.
    let before = b.ins().iadd_imm(cutoff, -1);
    let pairs = b.ins().ushr_imm(before, 1);
    let mut bounds = Vec::new();
    let (initial, prefix_sum) = if cfg!(target_arch = "aarch64")
        && let Some((scale, swapped)) = packed_scale(recipe)
    {
        let scale = match *scale {
            CellValue::Constant(bits) => b.ins().f64const(Ieee64::with_bits(bits)),
            CellValue::Capture(id) => *captures.get(&id)
                .ok_or_else(|| backend("paired map lost packed F64 scale"))?,
            _ => unreachable!("packed reflected scale"),
        };
        let (done, packed, sum) = emit_vector_prefix(b, base, cutoff, pairs, scale, swapped, dot, &mut stores);
        bounds.push(LoopBound {
            header: packed,
            latches: [packed].into_iter().collect(),
            maximum: (elements - 1) / 4,
        });
        (done, sum)
    } else {
        (b.ins().iconst(types::I64, 0), None)
    };
    let index = b.declare_var(types::I64);
    b.def_var(index, initial);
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
    stores(b, 2);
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
    stores(b, 1);
    b.ins().jump(endpoint, &[]);
    b.switch_to_block(endpoint);
    let pointer = address(b, base, cutoff);
    let unused = b.ins().f64const(0.0);
    let result = expression(b, &recipe.endpoint, &[], captures, unused, unused)?;
    b.ins().store(MemFlags::new(), result, pointer, 0);
    stores(b, 1);
    if let Some(dot) = dot {
        let sum = prefix_sum.unwrap_or_else(|| b.ins().f64const(0.0));
        dot.carry.record(b, cutoff, initial, sum);
    }
    bounds.push(LoopBound {
        header: head,
        latches: [body].into_iter().collect(),
        maximum: (elements - 1) / 2,
    });
    Ok(bounds)
}
