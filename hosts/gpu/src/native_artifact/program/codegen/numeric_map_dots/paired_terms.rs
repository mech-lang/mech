//! Two adjacent products feed the original ordered scalar accumulator.
use super::{Context, Expr, Index, Operand, require, streams::expression};
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::{
    NativeCompileError, program::codegen::numeric_transaction::LoopBound,
};
use cranelift_codegen::ir::{
    ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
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

fn load_pair(b: &mut FunctionBuilder<'_>, base: Value, direction: Direction) -> Value {
    match direction {
        Direction::Forward => b.ins().load(types::F64X2, MemFlags::new(), base, 0),
        Direction::Reverse => {
            let pair = b.ins().load(types::F64X2, MemFlags::new(), base, -8);
            let flags = MemFlags::new().with_endianness(Endianness::Little);
            let bytes = b.ins().bitcast(types::I8X16, flags, pair);
            // Take the middle 16 bytes of two copies. A contiguous shuffle
            // lowers to the native vector extract on AArch64.
            let reverse = ConstantData::from((8..24).collect::<Vec<u8>>());
            let mask = b.func.dfg.immediates.push(reverse);
            let ordered = b.ins().shuffle(bytes, bytes, mask);
            b.ins().bitcast(types::F64X2, flags, ordered)
        }
    }
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    [left, right]: [(Value, Direction); 2],
    count: Value,
    maximum: u64,
) -> (Value, LoopBound) {
    let zero = b.ins().f64const(0.0);
    let head = b.create_block();
    let pair = b.create_block();
    let remainder = b.create_block();
    let tail = b.create_block();
    let done = b.create_block();
    for ty in [types::I64, types::I64, types::I64, types::F64] {
        b.append_block_param(head, ty);
    }
    b.append_block_param(done, types::F64);
    b.ins().jump(
        head,
        &[left.0.into(), right.0.into(), count.into(), zero.into()],
    );
    b.switch_to_block(head);
    let [a, c, remaining, sum] = <[Value; 4]>::try_from(b.block_params(head)).unwrap();
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    b.ins().brif(two, pair, &[], remainder, &[]);
    b.switch_to_block(pair);
    let first = load_pair(b, a, left.1);
    let second = load_pair(b, c, right.1);
    let terms = f64_arithmetic(b, F64Mul, first, second);
    let low = b.ins().extractlane(terms, 0);
    let high = b.ins().extractlane(terms, 1);
    let partial = f64_arithmetic(b, F64Add, sum, low);
    let next = f64_arithmetic(b, F64Add, partial, high);
    let a_next = b.ins().iadd_imm(a, 2 * left.1.step());
    let c_next = b.ins().iadd_imm(c, 2 * right.1.step());
    let fewer = b.ins().iadd_imm(remaining, -2);
    b.ins().jump(
        head,
        &[a_next.into(), c_next.into(), fewer.into(), next.into()],
    );
    b.switch_to_block(remainder);
    let odd = b.ins().icmp_imm(IntCC::NotEqual, remaining, 0);
    b.ins().brif(odd, tail, &[], done, &[sum.into()]);
    b.switch_to_block(tail);
    let first = b.ins().load(types::F64, MemFlags::new(), a, 0);
    let second = b.ins().load(types::F64, MemFlags::new(), c, 0);
    let term = f64_arithmetic(b, F64Mul, first, second);
    let last = f64_arithmetic(b, F64Add, sum, term);
    b.ins().jump(done, &[last.into()]);
    b.switch_to_block(done);
    (
        b.block_params(done)[0],
        LoopBound {
            header: head,
            latches: BTreeSet::from([pair]),
            maximum: maximum / 2,
        },
    )
}
