//! One pass over an exact matrix and a sequence of single-term products.
use super::super::numeric_binary::{address, flat_cells};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;

pub(in crate::native_artifact::program) struct Update {
    pub left: Value,
    pub right: Value,
    pub operation: NativeScalarOp,
    pub product_first: bool,
}

pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    updates: &[Update],
    output: Value,
    [rows, columns]: [Value; 2],
    done: Block,
) {
    let row = b.create_block();
    let next = b.create_block();
    for _ in 0..3 {
        b.append_block_param(row, types::I64);
    }
    let zero_row = b.ins().iconst(types::I64, 0);
    let zero = b.ins().f64const(0.0);
    let zero_pair = b.ins().splat(types::F64X2, zero);
    let pitch = b.ins().ishl_imm(columns, 3);
    let has_rows = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
    let has_columns = b.ins().icmp_imm(IntCC::NotEqual, columns, 0);
    let nonempty = b.ins().band(has_rows, has_columns);
    b.ins().brif(nonempty, row, &[input, output, zero_row].map(Into::into), done, &[]);
    b.switch_to_block(row);
    let [base, destination, index] = <[Value; 3]>::try_from(b.block_params(row)).unwrap();
    let factors: Vec<_> = updates.iter().map(|update| {
        let at = address(b, update.left, index);
        let factor = b.ins().load(types::F64, MemFlags::new(), at, 0);
        let pair = b.ins().splat(types::F64X2, factor);
        (factor, pair)
    }).collect();
    flat_cells(b, destination, columns, next, |b, column, vector| {
        let (kind, initial) = if vector { (types::F64X2, zero_pair) } else { (types::F64, zero) };
        let at = address(b, base, column);
        let initial_matrix = b.ins().load(kind, MemFlags::new(), at, 0);
        updates.iter().zip(&factors).fold(initial_matrix, |current, (update, &(scalar, pair))| {
            let left = if vector { pair } else { scalar };
            let at = address(b, update.right, column);
            let right = b.ins().load(kind, MemFlags::new(), at, 0);
            let term = b.ins().fmul(left, right);
            let product = b.ins().fadd(initial, term);
            let (left, right) = if update.product_first { (product, current) } else { (current, product) };
            f64_arithmetic(b, update.operation, left, right)
        })
    });
    b.switch_to_block(next);
    let advanced = b.ins().iadd_imm(index, 1);
    let base = b.ins().iadd(base, pitch);
    let destination = b.ins().iadd(destination, pitch);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, advanced, rows);
    b.ins().brif(more, row, &[base, destination, advanced].map(Into::into), done, &[]);
}
