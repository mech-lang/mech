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
    four_rows(b, moving, shared, count, shared_is_left, RowAddresses::Pitched(pitch))
}

/// All five streams cover the same checked contiguous prefix with a
/// representable byte length. One packed load supplies the four ordered sums.
pub(in crate::native_artifact::program::codegen) fn emit_four_contiguous_streams(
    b: &mut FunctionBuilder<'_>,
    rows: [Value; 4],
    shared: Value,
    count: Value,
) -> [Value; 4] {
    let zero = b.ins().iconst(types::I64, 0);
    four_rows(b, zero, shared, count, false, RowAddresses::Independent(rows))
}

enum RowAddresses {
    Pitched(i32),
    Independent([Value; 4]),
}

fn four_rows(
    b: &mut FunctionBuilder<'_>,
    moving: Value,
    shared: Value,
    count: Value,
    shared_is_left: bool,
    addresses: RowAddresses,
) -> [Value; 4] {
    let rows = super::super::ordered_rows::OrderedRows::new(b);
    let pairs = b.ins().ushr_imm(count, 1);
    let odd = b.ins().band_imm(count, 1);
    let end_relative = cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && matches!(addresses, RowAddresses::Independent(_));
    let (addresses, moving, shared) = match addresses {
        RowAddresses::Independent(bases) if end_relative => {
            // Bias each base to the end of the full pairs. The signed offset
            // starts at the negative byte length and reaches zero after the
            // last pair, so it is also the loop's termination condition.
            let bytes = b.ins().ishl_imm(pairs, 4);
            let start = b.ins().ineg(bytes);
            let ends = bases.map(|base| b.ins().iadd(base, bytes));
            (RowAddresses::Independent(ends), start, b.ins().iadd(shared, bytes))
        }
        _ => (addresses, moving, shared),
    };
    let address = |b: &mut FunctionBuilder<'_>, moving, row: usize| match &addresses {
        RowAddresses::Pitched(pitch) => (moving, row as i32 * pitch),
        RowAddresses::Independent(bases) => (b.ins().iadd(bases[row], moving), 0),
    };
    let shared_address = |b: &mut FunctionBuilder<'_>, moving, cursor| {
        if end_relative { b.ins().iadd(shared, moving) } else { cursor }
    };
    let body = b.create_block();
    let tail = b.create_block();
    let scalar = b.create_block();
    let done = b.create_block();
    for _ in 0..3 {
        b.append_block_param(body, types::I64);
    }
    for _ in 0..2 {
        b.append_block_param(tail, types::I64);
    }
    for _ in 0..2 {
        b.append_block_param(body, types::F64X2);
        b.append_block_param(tail, types::F64X2);
        b.append_block_param(done, types::F64X2);
    }
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(types::F64X2, zero);
    let nonempty = if end_relative { moving } else { pairs };
    b.ins().brif(
        nonempty, body, &[moving, shared, pairs, zero, zero].map(Into::into),
        tail, &[moving, shared, zero, zero].map(Into::into),
    );
    b.switch_to_block(body);

    let [moving, shared, remaining, sum01, sum23] =
        <[Value; 5]>::try_from(b.block_params(body)).unwrap();
    let right = shared_address(b, moving, shared);
    let common = load_pair(b, right, Direction::Forward);
    let input = |b: &mut FunctionBuilder<'_>, row| {
        let (base, offset) = address(b, moving, row);
        b.ins().load(types::F64X2, MemFlags::new(), base, offset)
    };
    let [sum01, sum23] = if cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && !shared_is_left
    {
        let [row0, row1, row2, row3] = std::array::from_fn(|row| input(b, row));
        [
            rows.add_shared_right(b, sum01, [row0, row1], common),
            rows.add_shared_right(b, sum23, [row2, row3], common),
        ]
    } else {
        let terms: [Value; 4] = std::array::from_fn(|row| {
            let input = input(b, row);
            let (left, right) = if shared_is_left { (common, input) } else { (input, common) };
            f64_arithmetic(b, F64Mul, left, right)
        });
        [
            rows.apply(b, F64Add, sum01, [terms[0], terms[1]]),
            rows.apply(b, F64Add, sum23, [terms[2], terms[3]]),
        ]
    };
    let moving = b.ins().iadd_imm(moving, 16);
    let (shared, remaining, more) = if end_relative {
        (shared, remaining, moving)
    } else {
        let shared = b.ins().iadd_imm(shared, 16);
        let remaining = b.ins().iadd_imm(remaining, -1);
        (shared, remaining, remaining)
    };
    b.ins().brif(
        more,
        body,
        &[moving, shared, remaining, sum01, sum23].map(Into::into),
        tail,
        &[moving, shared, sum01, sum23].map(Into::into),
    );
    b.switch_to_block(tail);
    let [moving, shared, sum01, sum23] =
        <[Value; 4]>::try_from(b.block_params(tail)).unwrap();
    b.ins().brif(odd, scalar, &[], done, &[sum01, sum23].map(Into::into));
    b.switch_to_block(scalar);
    let right = shared_address(b, moving, shared);
    let common = b.ins().load(types::F64, MemFlags::new(), right, 0);
    let common = b.ins().splat(types::F64X2, common);
    let totals = [sum01, sum23].into_iter().enumerate().map(|(pair, sum)| {
        let (first, off) = address(b, moving, 2 * pair);
        let first = b.ins().load(types::F64, MemFlags::new(), first, off);
        let (second, off) = address(b, moving, 2 * pair + 1);
        let second = b.ins().load(types::F64, MemFlags::new(), second, off);
        let input = b.ins().splat(types::F64X2, first);
        let input = b.ins().insertlane(input, second, 1);
        let (left, right) = if shared_is_left { (common, input) } else { (input, common) };
        let term = f64_arithmetic(b, F64Mul, left, right);
        f64_arithmetic(b, F64Add, sum, term)
    }).collect::<Vec<_>>();
    b.ins().jump(done, &[totals[0].into(), totals[1].into()]);
    b.switch_to_block(done);
    let [sum01, sum23] = <[Value; 2]>::try_from(b.block_params(done)).unwrap();
    [
        b.ins().extractlane(sum01, 0),
        b.ins().extractlane(sum01, 1),
        b.ins().extractlane(sum23, 0),
        b.ins().extractlane(sum23, 1),
    ]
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
