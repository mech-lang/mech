//! Two adjacent products feed the original ordered scalar accumulator.
use super::{Context, Expr, Index, Operand, require, streams::expression};
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::{
    NativeCompileError, program::codegen::numeric_transaction::LoopBound,
};
use cranelift_codegen::ir::{
    Block, ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul, U64Add, U64Sub};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(super) enum Direction {
    Forward,
    Reverse,
}
impl Direction {
    pub(super) fn unit(operand: &Operand, [_, rows, columns]: [u64; 3]) -> Option<Self> {
        let [index] = operand.indices.as_slice() else {
            return None;
        };
        if rows != 1 && columns != 1 {
            return None;
        }
        match slope(index)? {
            1 => Some(Self::Forward),
            -1 => Some(Self::Reverse),
            _ => None,
        }
    }
    fn step(self) -> i64 {
        match self {
            Self::Forward => 8,
            Self::Reverse => -8,
        }
    }
}
fn slope(index: &Index) -> Option<i64> {
    if !index.dependencies[0] {
        return Some(0);
    }
    match &index.expr {
        Expr::Coordinate(0) => Some(1),
        Expr::Binary {
            op: U64Add,
            left,
            right,
        } => slope(left)?.checked_add(slope(right)?),
        Expr::Binary {
            op: U64Sub,
            left,
            right,
        } => slope(left)?.checked_sub(slope(right)?),
        _ => None,
    }
}

pub(super) fn first_pointer(
    b: &mut FunctionBuilder<'_>,
    context: &Context<'_>,
    operand: &Operand,
    pointer: Value,
    cells: Value,
    start: Value,
    count: Value,
) -> Result<Value, NativeCompileError> {
    let tail = b.ins().iadd_imm(count, -1);
    let last = b.ins().iadd(start, tail);
    let zero = b.ins().iconst(types::I64, 0);
    let mut positions = [start, last];
    // Every selected index and subexpression is affine. Check endpoint
    // arithmetic and bounds before permitting the pair kernel to touch cells.
    for position in &mut positions {
        let source = expression(b, context, &operand.indices[0], [*position, zero])?;
        let ordinal = b.ins().iadd_imm(source, -1);
        let valid = b.ins().icmp(IntCC::UnsignedLessThan, ordinal, cells);
        require(b, valid, context.slow);
        *position = ordinal;
    }
    let first = b.ins().imul_imm(positions[0], 8);
    Ok(b.ins().iadd(pointer, first))
}

pub(in crate::native_artifact::program::codegen) fn reverse_pair(
    b: &mut FunctionBuilder<'_>,
    pair: Value,
) -> Value {
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let bytes = b.ins().bitcast(types::I8X16, flags, pair);
    // Take the middle 16 bytes of two copies, which lowers to AArch64 EXT.
    let reverse = ConstantData::from((8..24).collect::<Vec<u8>>());
    let mask = b.func.dfg.immediates.push(reverse);
    let ordered = b.ins().shuffle(bytes, bytes, mask);
    b.ins().bitcast(types::F64X2, flags, ordered)
}

fn load_pair(b: &mut FunctionBuilder<'_>, base: Value, direction: Direction) -> Value {
    match direction {
        Direction::Forward => b.ins().load(types::F64X2, MemFlags::new(), base, 0),
        Direction::Reverse => {
            let pair = b.ins().load(types::F64X2, MemFlags::new(), base, -8);
            reverse_pair(b, pair)
        }
    }
}

/// A closed numeric transaction records the exact bound of the paired loop.
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    streams: [(Value, Direction); 2],
    count: Value,
    maximum: u64,
) -> (Value, LoopBound) {
    let (sum, body) = emit_loop::<false>(b, streams, count, true, None);
    (
        sum,
        LoopBound {
            header: body,
            latches: BTreeSet::from([body]),
            maximum: maximum / 2,
        },
    )
}

/// Both caller-admitted banks cover the whole forward contiguous range.
pub(in crate::native_artifact::program::codegen) fn emit_contiguous(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    count: Value,
    branch_on_decrement: bool,
) -> Value {
    emit_loop::<false>(
        b,
        [(left, Direction::Forward), (right, Direction::Forward)],
        count,
        branch_on_decrement,
        None,
    ).0
}

/// Advance four pairs per backedge on a longer forward contiguous prefix.
pub(in crate::native_artifact::program::codegen) fn emit_contiguous_groups(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    count: Value,
) -> Value {
    emit_groups::<false>(b, left, right, count, None)
}

fn emit_groups<const SAME_STREAM: bool>(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    count: Value,
    seed: Option<Value>,
) -> Value {
    const TERMS: i64 = 8;
    let groups = b.ins().ushr_imm(count, 3);
    let remaining = b.ins().band_imm(count, TERMS - 1);
    let initial = seed.unwrap_or_else(|| b.ins().f64const(0.0));
    let body = b.create_block();
    let tail = b.create_block();
    for ty in [types::I64, types::I64, types::I64, types::F64] {
        b.append_block_param(body, ty);
    }
    for ty in [types::I64, types::I64, types::F64] {
        b.append_block_param(tail, ty);
    }
    b.ins().brif(
        groups,
        body,
        &[left, right, groups, initial].map(Into::into),
        tail,
        &[left, right, initial].map(Into::into),
    );
    b.switch_to_block(body);
    let [left, right, groups, mut sum] = <[Value; 4]>::try_from(b.block_params(body)).unwrap();
    for offset in (0..TERMS as i32 * 8).step_by(16) {
        let a = b.ins().load(types::F64X2, MemFlags::new(), left, offset);
        let c = if SAME_STREAM {
            a
        } else {
            b.ins().load(types::F64X2, MemFlags::new(), right, offset)
        };
        sum = add_pair(b, sum, a, c);
    }
    let left = b.ins().iadd_imm(left, TERMS * 8);
    let right = if SAME_STREAM { left } else { b.ins().iadd_imm(right, TERMS * 8) };
    let groups = b.ins().iadd_imm(groups, -1);
    b.ins().brif(
        groups,
        body,
        &[left, right, groups, sum].map(Into::into),
        tail,
        &[left, right, sum].map(Into::into),
    );
    b.switch_to_block(tail);
    let [left, right, sum] = <[Value; 3]>::try_from(b.block_params(tail)).unwrap();
    emit_loop::<SAME_STREAM>(
        b,
        [(left, Direction::Forward), (right, Direction::Forward)],
        remaining,
        true,
        Some(sum),
    ).0
}

pub(in crate::native_artifact::program::codegen) fn add_pair(b: &mut FunctionBuilder<'_>, sum: Value, left: Value, right: Value) -> Value {
    let terms = f64_arithmetic(b, F64Mul, left, right);
    let low = b.ins().extractlane(terms, 0);
    let high = b.ins().extractlane(terms, 1);
    let partial = f64_arithmetic(b, F64Add, sum, low);
    f64_arithmetic(b, F64Add, partial, high)
}

/// Each admitted row uses the same checked contiguous operand.
/// A shared load supplies both independent dots in their original term order.
pub(in crate::native_artifact::program::codegen) fn emit_contiguous_rows(
    b: &mut FunctionBuilder<'_>,
    rows: [Value; 2],
    shared: Value,
    count: Value,
    shared_is_left: bool,
) -> [Value; 2] {
    contiguous_rows(b, rows, shared, count, shared_is_left, false)
}

/// Load two adjacent packs per stream when the admitted prefix has
/// enough terms to amortize the two- and one-term tails.
pub(in crate::native_artifact::program::codegen) fn emit_blocked_contiguous_rows(
    b: &mut FunctionBuilder<'_>,
    rows: [Value; 2],
    shared: Value,
    count: Value,
    shared_is_left: bool,
) -> [Value; 2] {
    contiguous_rows(b, rows, shared, count, shared_is_left, true)
}

fn contiguous_rows(
    b: &mut FunctionBuilder<'_>,
    [row0, row1]: [Value; 2],
    shared: Value,
    count: Value,
    shared_is_left: bool,
    blocked: bool,
) -> [Value; 2] {
    let operands = |row, shared| if shared_is_left { (shared, row) } else { (row, shared) };
    let groups = b.ins().ushr_imm(count, if blocked { 2 } else { 1 });
    let stride = if blocked { 32 } else { 16 };
    let add = |b: &mut FunctionBuilder<'_>, sums: [Value; 2], term: Value, rows: [Value; 2]| {
        let [row0, row1] = rows;
        let [sum0, sum1] = sums;
        let (left0, right0) = operands(row0, term);
        let (left1, right1) = operands(row1, term);
        [add_pair(b, sum0, left0, right0), add_pair(b, sum1, left1, right1)]
    };
    let add_one_pack = |b: &mut FunctionBuilder<'_>, [row0, row1, shared]: [Value; 3], sums: [Value; 2]| {
        let term = load_pair(b, shared, Direction::Forward);
        let part0 = load_pair(b, row0, Direction::Forward);
        let part1 = load_pair(b, row1, Direction::Forward);
        add(b, sums, term, [part0, part1])
    };
    let odd = b.ins().band_imm(count, 1);
    let zero = b.ins().f64const(0.0);
    let body = b.create_block();
    let remainder = b.create_block();
    let tail = b.create_block();
    let done = b.create_block();
    for ty in [types::I64, types::I64, types::I64, types::I64, types::F64, types::F64] {
        b.append_block_param(body, ty);
    }
    for ty in [types::I64, types::I64, types::I64, types::F64, types::F64] {
        b.append_block_param(remainder, ty);
    }
    for _ in 0..2 {
        b.append_block_param(done, types::F64);
    }
    b.ins().brif(
        groups,
        body,
        &[row0.into(), row1.into(), shared.into(), groups.into(), zero.into(), zero.into()],
        remainder,
        &[row0.into(), row1.into(), shared.into(), zero.into(), zero.into()],
    );
    b.switch_to_block(body);
    let [row0, row1, shared, remaining, sum0, sum1] =
        <[Value; 6]>::try_from(b.block_params(body)).unwrap();
    let [sum0, sum1] = if blocked {
        let pair = |b: &mut FunctionBuilder<'_>, pointer| {
            b.ins().load_f64x2_pair(types::F64X2, MemFlags::new(), pointer, 0)
        };
        let (early, late) = pair(b, shared);
        let (first0, second0) = pair(b, row0);
        let (first1, second1) = pair(b, row1);
        let sums = add(b, [sum0, sum1], early, [first0, first1]);
        add(b, sums, late, [second0, second1])
    } else {
        add_one_pack(b, [row0, row1, shared], [sum0, sum1])
    };
    let [row0, row1, shared] = [row0, row1, shared].map(|pointer| {
        b.ins().iadd_imm(pointer, stride)
    });
    let remaining = b.ins().iadd_imm(remaining, -1);
    b.ins().brif(
        remaining,
        body,
        &[row0.into(), row1.into(), shared.into(), remaining.into(), sum0.into(), sum1.into()],
        remainder,
        &[row0.into(), row1.into(), shared.into(), sum0.into(), sum1.into()],
    );
    b.switch_to_block(remainder);
    let mut rest = <[Value; 5]>::try_from(b.block_params(remainder)).unwrap();
    if blocked {
        let extra_pack = b.ins().band_imm(count, 2);
        let pack = b.create_block();
        let final_tail = b.create_block();
        for ty in [types::I64, types::I64, types::I64, types::F64, types::F64] {
            b.append_block_param(final_tail, ty);
        }
        b.ins().brif(extra_pack, pack, &[], final_tail, &rest.map(Into::into));
        b.switch_to_block(pack);
        let [row0, row1, shared, sum0, sum1] = rest;
        let [sum0, sum1] = add_one_pack(b, [row0, row1, shared], [sum0, sum1]);
        let [row0, row1, shared] = [row0, row1, shared].map(|pointer| {
            b.ins().iadd_imm(pointer, 16)
        });
        rest = [row0, row1, shared, sum0, sum1];
        b.ins().jump(final_tail, &rest.map(Into::into));
        b.switch_to_block(final_tail);
        rest = <[Value; 5]>::try_from(b.block_params(final_tail)).unwrap();
    }
    let [row0, row1, shared, sum0, sum1] = rest;
    b.ins().brif(odd, tail, &[], done, &[sum0.into(), sum1.into()]);
    b.switch_to_block(tail);
    let term = b.ins().load(types::F64, MemFlags::new(), shared, 0);
    let [sum0, sum1] = [(row0, sum0), (row1, sum1)].map(|(row, sum)| {
        let part = b.ins().load(types::F64, MemFlags::new(), row, 0);
        let (left, right) = operands(part, term);
        let product = f64_arithmetic(b, F64Mul, left, right);
        f64_arithmetic(b, F64Add, sum, product)
    });
    b.ins().jump(done, &[sum0.into(), sum1.into()]);
    b.switch_to_block(done);
    <[Value; 2]>::try_from(b.block_params(done)).unwrap()
}

/// Four validated adjacent rows share the same positive contiguous prefix.
/// Accumulator lanes hold independent rows. A trailing scalar contributes one
/// ordered term per row, including prefixes with no complete pair.
pub(in crate::native_artifact::program::codegen) fn emit_contiguous_four_rows(
    b: &mut FunctionBuilder<'_>,
    moving: Value,
    shared: Value,
    count: Value,
    pitch: i32,
    shared_is_left: bool,
) -> [Value; 4] {
    let done = packed_rows::<4>(b, moving, shared, count, shared_is_left, false, |_, moving, row| {
        (moving, row as i32 * pitch)
    });
    scalar_rows(b, done)
}

/// Consume independent contiguous streams in pairs of SIMD lanes. Each
/// shared input pack is loaded once for all rows, regardless of origin.
pub(in crate::native_artifact::program::codegen) fn emit_contiguous_streams<const N: usize>(
    b: &mut FunctionBuilder<'_>,
    rows: [Value; N],
    shared: Value,
    count: Value,
) -> [Value; N] {
    let zero = b.ins().iconst(types::I64, 0);
    let done = packed_rows::<N>(b, zero, shared, count, false, false, |b, offset, row| {
        (b.ins().iadd(rows[row], offset), 0)
    });
    scalar_rows(b, done)
}

/// Each output is a different row of the right operand. Keep the
/// common left operand first, including the final unpaired term.
pub(in crate::native_artifact::program::codegen) fn emit_shared_left_rows(
    b: &mut FunctionBuilder<'_>, rows: [Value; 4], shared: Value, count: Value,
) -> [Value; 4] {
    let zero = b.ins().iconst(types::I64, 0);
    let done = packed_rows::<4>(b, zero, shared, count, true, false, |b, offset, row| {
        (b.ins().iadd(rows[row], offset), 0)
    });
    scalar_rows(b, done)
}

/// Keep the four ordered results in adjacent row pairs for packed consumers.
/// The caller must prove a positive even count before selecting the pair-only loop.
pub(in crate::native_artifact::program::codegen) fn emit_four_contiguous_packs(
    b: &mut FunctionBuilder<'_>,
    rows: [Value; 4],
    shared: Value,
    count: Value,
    nonempty_even: bool,
) -> [Value; 2] {
    let zero = b.ins().iconst(types::I64, 0);
    let done = packed_rows::<4>(b, zero, shared, count, false, nonempty_even, |b, offset, row| {
        (b.ins().iadd(rows[row], offset), 0)
    });
    b.block_params(done).try_into().unwrap()
}

fn packed_rows<const N: usize>(
    b: &mut FunctionBuilder<'_>,
    moving: Value,
    shared: Value,
    count: Value,
    shared_is_left: bool,
    nonempty_even: bool,
    address: impl Fn(&mut FunctionBuilder<'_>, Value, usize) -> (Value, i32),
) -> Block {
    const { assert!(N > 0 && N % 2 == 0) }
    let packs = N / 2;
    let rows = super::super::ordered_rows::OrderedRows::new(b);
    let pairs = b.ins().ushr_imm(count, 1);
    let odd = (!nonempty_even).then(|| b.ins().band_imm(count, 1));
    let body = b.create_block();
    let remainder = odd.map(|odd| (b.create_block(), b.create_block(), odd));
    let done = b.create_block();
    for _ in 0..3 {
        b.append_block_param(body, types::I64);
    }
    if let Some((tail, _, _)) = remainder {
        for _ in 0..2 {
            b.append_block_param(tail, types::I64);
        }
    }
    for _ in 0..packs {
        b.append_block_param(body, types::F64X2);
        if let Some((tail, _, _)) = remainder {
            b.append_block_param(tail, types::F64X2);
        }
        b.append_block_param(done, types::F64X2);
    }
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(types::F64X2, zero);
    let mut args = vec![moving.into(), shared.into(), pairs.into()];
    args.resize(3 + packs, zero.into());
    let mut rest = vec![moving.into(), shared.into()];
    rest.extend_from_slice(&args[3..]);
    if let Some((tail, _, _)) = remainder {
        b.ins().brif(pairs, body, &args, tail, &rest);
    } else {
        b.ins().jump(body, &args);
    }
    b.switch_to_block(body);

    let [moving, shared, remaining] =
        <[Value; 3]>::try_from(&b.block_params(body)[..3]).unwrap();
    let sums = b.block_params(body)[3..].to_vec();
    let common = load_pair(b, shared, Direction::Forward);
    let shared_lane = cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && !shared_is_left;
    let terms: [Value; N] = std::array::from_fn(|row| {
        let (base, offset) = address(b, moving, row);
        let input = b.ins().load(types::F64X2, MemFlags::new(), base, offset);
        if shared_lane {
            return input;
        }
        let (left, right) = if shared_is_left { (common, input) } else { (input, common) };
        f64_arithmetic(b, F64Mul, left, right)
    });
    let sums = sums.into_iter().zip(terms.chunks_exact(2))
        .map(|(sum, terms)| {
            let pair = [terms[0], terms[1]];
            if shared_lane {
                rows.add_shared_right(b, sum, pair, common)
            } else {
                rows.apply(b, F64Add, sum, pair)
            }
        }).collect::<Vec<_>>();
    let moving = b.ins().iadd_imm(moving, 16);
    let shared = b.ins().iadd_imm(shared, 16);
    let remaining = b.ins().iadd_imm(remaining, -1);
    args[..3].copy_from_slice(&[moving.into(), shared.into(), remaining.into()]);
    for (slot, sum) in args[3..].iter_mut().zip(sums) {
        *slot = sum.into();
    }
    let Some((tail, scalar, odd)) = remainder else {
        b.ins().brif(remaining, body, &args, done, &args[3..]);
        b.switch_to_block(done);
        return done;
    };
    rest[..2].copy_from_slice(&args[..2]);
    rest[2..].copy_from_slice(&args[3..]);
    b.ins().brif(remaining, body, &args, tail, &rest);
    b.switch_to_block(tail);
    let [moving, shared] = <[Value; 2]>::try_from(&b.block_params(tail)[..2]).unwrap();
    let sums = b.block_params(tail)[2..].to_vec();
    let final_args: Vec<_> = sums.iter().copied().map(Into::into).collect();
    b.ins().brif(odd, scalar, &[], done, &final_args);
    b.switch_to_block(scalar);
    let common = b.ins().load(types::F64, MemFlags::new(), shared, 0);
    let common = b.ins().splat(types::F64X2, common);
    let totals = sums.into_iter().enumerate().map(|(pair, sum)| {
        let (first, off) = address(b, moving, 2 * pair);
        let first = b.ins().load(types::F64, MemFlags::new(), first, off);
        let (second, off) = address(b, moving, 2 * pair + 1);
        let second = b.ins().load(types::F64, MemFlags::new(), second, off);
        let input = b.ins().splat(types::F64X2, first);
        let input = b.ins().insertlane(input, second, 1);
        let (left, right) = if shared_is_left { (common, input) } else { (input, common) };
        let term = f64_arithmetic(b, F64Mul, left, right);
        f64_arithmetic(b, F64Add, sum, term).into()
    }).collect::<Vec<_>>();
    b.ins().jump(done, &totals);
    b.switch_to_block(done);
    done
}

fn scalar_rows<const N: usize>(b: &mut FunctionBuilder<'_>, done: Block) -> [Value; N] {
    debug_assert_eq!(b.block_params(done).len() * 2, N);
    std::array::from_fn(|row| {
        let pair = b.block_params(done)[row / 2];
        b.ins().extractlane(pair, (row % 2) as u8)
    })
}

/// Each bank and both reached endpoints were checked by its synchronous loan.
pub(super) fn emit_ordered(
    b: &mut FunctionBuilder<'_>,
    streams: [(Value, Direction); 2],
    count: Value,
) -> Value {
    emit_loop::<false>(b, streams, count, true, None).0
}

pub(super) fn emit_ordered_from(
    b: &mut FunctionBuilder<'_>,
    streams: [(Value, Direction); 2],
    count: Value,
    sum: Value,
) -> Value {
    emit_loop::<false>(b, streams, count, true, Some(sum)).0
}

pub(super) fn emit_square_from(
    b: &mut FunctionBuilder<'_>,
    data: Value,
    count: Value,
    sum: Value,
) -> Value {
    // Four independent pair loads and multiplies share a backedge. Each
    // pair still feeds its low and high lanes to the one ordered running sum.
    emit_groups::<true>(b, data, data, count, Some(sum))
}

fn emit_loop<const SAME_STREAM: bool>(
    b: &mut FunctionBuilder<'_>,
    [left, right]: [(Value, Direction); 2],
    count: Value,
    branch_on_decrement: bool,
    seed: Option<Value>,
) -> (Value, Block) {
    let pairs = b.ins().ushr_imm(count, 1);
    let one = b.ins().band_imm(count, 1);
    let initial_sum = seed.unwrap_or_else(|| b.ins().f64const(0.0));
    let body = b.create_block();
    let remainder = b.create_block();
    let tail = b.create_block();
    let done = b.create_block();
    for ty in [types::I64, types::I64, types::I64, types::F64] {
        b.append_block_param(body, ty);
    }
    for ty in [types::I64, types::I64, types::F64] {
        b.append_block_param(remainder, ty);
    }
    b.append_block_param(done, types::F64);
    let initial = [left.0.into(), right.0.into(), pairs.into(), initial_sum.into()];
    let more = b.ins().icmp_imm(IntCC::NotEqual, pairs, 0);
    b.ins().brif(
        more,
        body,
        &initial,
        remainder,
        &[left.0.into(), right.0.into(), initial_sum.into()],
    );
    b.switch_to_block(body);
    let [l, r, remaining, sum] = <[Value; 4]>::try_from(b.block_params(body)).unwrap();
    let first = load_pair(b, l, left.1);
    let second = if SAME_STREAM { first } else { load_pair(b, r, right.1) };
    let next = add_pair(b, sum, first, second);
    let l_next = b.ins().iadd_imm(l, 2 * left.1.step());
    let r_next = if SAME_STREAM { l_next } else { b.ins().iadd_imm(r, 2 * right.1.step()) };
    let fewer = b.ins().iadd_imm(remaining, -1);
    let args = [l_next.into(), r_next.into(), fewer.into(), next.into()];
    // Branch on the carried countdown itself. A separate comparison can
    // become a test of the old counter and keep it live across the update.
    let test = if branch_on_decrement {
        fewer
    } else {
        b.ins().icmp_imm(IntCC::NotEqual, fewer, 0)
    };
    b.ins().brif(
        test,
        body,
        &args,
        remainder,
        &[l_next.into(), r_next.into(), next.into()],
    );
    b.switch_to_block(remainder);
    let [l, r, sum] = <[Value; 3]>::try_from(b.block_params(remainder)).unwrap();
    let odd = b.ins().icmp_imm(IntCC::NotEqual, one, 0);
    b.ins().brif(odd, tail, &[], done, &[sum.into()]);
    b.switch_to_block(tail);
    let first = b.ins().load(types::F64, MemFlags::new(), l, 0);
    let second = if SAME_STREAM { first } else { b.ins().load(types::F64, MemFlags::new(), r, 0) };
    let product = f64_arithmetic(b, F64Mul, first, second);
    let sum = f64_arithmetic(b, F64Add, sum, product);
    b.ins().jump(done, &[sum.into()]);
    b.switch_to_block(done);
    (b.block_params(done)[0], body)
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn ordered_products_preserve_all_strides_seeds_and_partial_tails() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_module::{Linkage, Module, default_libcall_names};
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
    );
    for (index, (a, c)) in [
        (Direction::Forward, Direction::Forward), (Direction::Forward, Direction::Reverse),
        (Direction::Reverse, Direction::Forward), (Direction::Reverse, Direction::Reverse),
    ].into_iter().enumerate() {
        let mut context = module.make_context();
        context.func.signature = module.make_signature();
        context.func.signature.params = vec![AbiParam::new(types::I64); 4];
        context.func.signature.returns = vec![AbiParam::new(types::I64)];
        let mut fc = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut fc);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [left, right, count, bits] = <[Value; 4]>::try_from(b.block_params(entry)).unwrap();
        let seed = b.ins().bitcast(types::F64, MemFlags::new(), bits);
        let sum = emit_ordered_from(&mut b, [(left, a), (right, c)], count, seed);
        let result = b.ins().bitcast(types::I64, MemFlags::new(), sum);
        b.ins().return_(&[result]);
        b.seal_all_blocks();
        b.finalize();
        let id = module.declare_function(
            &format!("ordered_stream_{index}"), Linkage::Local, &context.func.signature,
        ).unwrap();
        module.define_function(id, &mut context).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: the retained module takes two pointers, a count and seed bits.
        let dot = unsafe {
            core::mem::transmute::<*const u8, unsafe extern "C" fn(*const f64, *const f64, u64, u64) -> u64>(
                module.get_finalized_function(id))
        };
        for n in 0..=67usize {
            let x: Vec<_> = (0..n).map(|i| match i % 7 {
                0 => 1e16, 1 => -1e16, 2 => -0.0, _ => i as f64 / 11.0,
            }).collect();
            let y: Vec<_> = (0..n).map(|i| (i % 11) as f64 / 5.0 - 1.0).collect();
            let at = |d: Direction, i| match d { Direction::Reverse => n - 1 - i, _ => i };
            let start = |values: &[f64], d| values.as_ptr().wrapping_add(if n == 0 { 0 } else { at(d, 0) });
            for seed in [0.0, -0.0, 1.0e16, -3.75, f64::from_bits(1)] {
                let mut total = seed;
                for i in 0..n {
                    total += x[at(a, i)] * y[at(c, i)];
                }
                // SAFETY: each admitted directed span covers n initialized cells.
                let actual = unsafe { dot(start(&x, a), start(&y, c), n as u64, seed.to_bits()) };
                assert_eq!(actual, total.to_bits(), "directions {index}, length {n}, seed {seed}");
            }
        }
    }
}
