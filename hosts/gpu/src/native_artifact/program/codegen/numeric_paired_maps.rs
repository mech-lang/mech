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
        // The read proof establishes independence of the lane components.
        // Broadcast only invariant leaves. All other operations, including
        // noncommutative ones, use the original DAG and operand order.
        let value = if b.func.dfg.value_type(current) == types::F64X2
            && matches!(node, CellValue::Constant(_) | CellValue::Capture(_))
        {
            b.ins().splat(types::F64X2, value)
        } else {
            value
        };
        values.push(value);
    }
    Ok(values[path.result])
}
fn address(b: &mut FunctionBuilder<'_>, base: Value, coordinate: Value) -> Value {
    let index = b.ins().iadd_imm(coordinate, -1);
    super::numeric_binary::address(b, base, index)
}
fn emit_vector_prefix(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    cutoff: Value,
    pairs: Value,
    recipe: &Recipe,
    captures: &BTreeMap<u32, Value>,
    dot: Option<&ReflectedDotUpdate<'_>>,
    stores: &mut impl FnMut(&mut FunctionBuilder<'_>, i64),
) -> Result<(Value, Block, Option<Value>), NativeCompileError> {
    let groups = b.ins().ushr_imm(pairs, 1);
    let two_pairs = b.ins().icmp_imm(IntCC::NotEqual, groups, 0);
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
    b.ins().brif(two_pairs, prepare, &[], rest, &idle);

    b.switch_to_block(prepare);
    let high_index = b.ins().iadd_imm(cutoff, -2);
    let high = address(b, base, high_index);
    let consumed = b.ins().band_imm(pairs, -2);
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
    let new_low = expression(b, &recipe.active, &recipe.reads, captures, old_low, opposite_low)?;
    let new_high = expression(b, &recipe.active, &recipe.reads, captures, old_high, opposite_high)?;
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
    Ok((b.block_params(rest)[0], packed, sum))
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
    // A reflected update has no disjoint result bank. Validate the complete
    // result against the old bank before the first irreversible pair store.
    // The identity suffix is part of the checked matrix too.
    let mut bounds = Vec::new();
    if recipe.checked {
        let head = b.create_block();
        let active = b.create_block();
        let other = b.create_block();
        let join = b.create_block();
        let done = b.create_block();
        b.append_block_param(head, types::I64);
        b.append_block_param(join, types::F64);
        let one = b.ins().iconst(types::I64, 1);
        b.ins().jump(head, &[one.into()]);
        b.switch_to_block(head);
        let at = b.block_params(head)[0];
        let pointer = address(b, base, at);
        let old = b.ins().load(types::F64, MemFlags::new(), pointer, 0);
        let before = b.ins().icmp(IntCC::UnsignedLessThan, at, cutoff);
        b.ins().brif(before, active, &[], other, &[]);
        b.switch_to_block(active);
        let opposite = b.ins().isub(cutoff, at);
        let pointer = address(b, base, opposite);
        let reflected = b.ins().load(types::F64, MemFlags::new(), pointer, 0);
        let value = expression(b, &recipe.active, &recipe.reads, &captures, old, reflected)?;
        b.ins().jump(join, &[value.into()]);
        b.switch_to_block(other);
        let endpoint = expression(b, &recipe.endpoint, &[], &captures, old, old)?;
        let at_end = b.ins().icmp(IntCC::Equal, at, cutoff);
        let value = b.ins().select(at_end, endpoint, old);
        b.ins().jump(join, &[value.into()]);
        b.switch_to_block(join);
        let result = b.block_params(join)[0];
        super::numeric_product_epilogues::finite(b, result, false, miss);
        let next = b.ins().iadd_imm(at, 1);
        let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, at, elements as i64);
        bounds.push(LoopBound {
            header: head,
            latches: [b.current_block().unwrap()].into_iter().collect(),
            maximum: elements,
        });
        b.ins().brif(more, head, &[next.into()], done, &[]);
        b.switch_to_block(done);
    }
    bounds.extend(emit_body(b, recipe, base, cutoff, elements, &captures, dot.as_ref(), stores)?);
    Ok(bounds)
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
    let vector_prefix = cfg!(target_arch = "aarch64") && elements >= 5;
    let (initial, prefix_sum) = if vector_prefix {
        let (done, packed, sum) =
            emit_vector_prefix(b, base, cutoff, pairs, recipe, captures, dot, &mut stores)?;
        bounds.push(LoopBound {
            header: packed,
            latches: [packed].into_iter().collect(),
            maximum: (elements - 1) / 4,
        });
        (done, sum)
    } else {
        (b.ins().iconst(types::I64, 0), None)
    };
    // Each SIMD iteration consumes two disjoint pairs. Its residue is
    // exactly the low bit of the source pair count. A scalar domain whose
    // full bound is at most one pair also needs no loop or backedge.
    let one_pair = vector_prefix || (elements - 1) / 2 <= 1;
    let remainder_loop = (!one_pair).then(|| {
        let index = b.declare_var(types::I64);
        b.def_var(index, initial);
        (index, b.create_block())
    });
    let body = b.create_block();
    let center_check = b.create_block();
    let center = b.create_block();
    let endpoint = b.create_block();
    let (at, more) = if let Some((index, head)) = remainder_loop {
        b.ins().jump(head, &[]);
        b.switch_to_block(head);
        let at = b.use_var(index);
        (at, b.ins().icmp(IntCC::UnsignedLessThan, at, pairs))
    } else {
        (initial, b.ins().band_imm(pairs, 1))
    };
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
    if let Some((index, head)) = remainder_loop {
        let next = b.ins().iadd_imm(at, 1);
        b.def_var(index, next);
        b.ins().jump(head, &[]);
        bounds.push(LoopBound {
            header: head,
            latches: [body].into_iter().collect(),
            maximum: (elements - 1) / 2,
        });
    } else {
        b.ins().jump(center_check, &[]);
    }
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
    Ok(bounds)
}
