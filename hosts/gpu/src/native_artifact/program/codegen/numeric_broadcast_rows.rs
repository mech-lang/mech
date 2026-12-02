//! Row-local broadcasts over the existing exact synchronous numeric loan.
//! Only scalar/exact/column/row modes admitted by shared resident geometry
//! reach this emitter. Each packed operation contains independent cells.
use super::numeric_binary::{address, flat};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;

/// Resolve one row before its inner loop. A scalar's matrix pointer may be
/// null, so its unused column-vector load must remain behind the mode branch.
fn row_operand(
    b: &mut FunctionBuilder<'_>,
    pointer: Value,
    scalar: Value,
    mode: Value,
    row: Value,
    row_start: Value,
    repeated: bool,
) -> (Value, Value) {
    if !repeated {
        let exact = b.ins().icmp_imm(IntCC::Equal, mode, 1);
        let zero = b.ins().iconst(types::I64, 0);
        let start = b.ins().select(exact, row_start, zero);
        return (address(b, pointer, start), scalar);
    }
    let column = b.create_block();
    let plain = b.create_block();
    let ready = b.create_block();
    b.append_block_param(ready, types::I64);
    let is_column = b.ins().icmp_imm(IntCC::Equal, mode, 2);
    b.ins().brif(is_column, column, &[], plain, &[]);
    b.switch_to_block(column);
    let at = address(b, pointer, row);
    let value = b.ins().load(types::I64, MemFlags::new(), at, 0);
    b.ins().jump(ready, &[value.into()]);
    b.switch_to_block(plain);
    b.ins().jump(ready, &[scalar.into()]);
    b.switch_to_block(ready);
    (pointer, b.block_params(ready)[0])
}

fn rows(
    b: &mut FunctionBuilder<'_>,
    op: NativeScalarOp,
    left: Value,
    right: Value,
    sleft: Value,
    sright: Value,
    output: Value,
    count: Value,
    columns: Value,
    lmode: Value,
    rmode: Value,
    left_repeated: bool,
    right_repeated: bool,
    done: Block,
) {
    let row = b.declare_var(types::I64);
    let start = b.declare_var(types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.def_var(row, zero);
    b.def_var(start, zero);
    let header = b.create_block();
    let body = b.create_block();
    let next_row = b.create_block();
    b.ins().jump(header, &[]);
    b.switch_to_block(header);
    let at = b.use_var(start);
    let current_row = b.use_var(row);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let (lp, ls) = row_operand(b, left, sleft, lmode, current_row, at, left_repeated);
    let (rp, rs) = row_operand(b, right, sright, rmode, current_row, at, right_repeated);
    let destination = address(b, output, at);
    // The current loan proves positive columns for nonempty count and a whole
    // number of rows. The shared flat kernel's tail stays inside this row.
    flat(
        b,
        op,
        lp,
        rp,
        ls,
        rs,
        destination,
        columns,
        left_repeated,
        right_repeated,
        None,
        next_row,
    );
    b.switch_to_block(next_row);
    let next = b.ins().iadd(at, columns);
    b.def_var(start, next);
    let next = b.ins().iadd_imm(current_row, 1);
    b.def_var(row, next);
    b.ins().jump(header, &[]);
}

pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    op: NativeScalarOp,
    left: Value,
    right: Value,
    sleft: Value,
    sright: Value,
    output: Value,
    count: Value,
    columns: Value,
    lmode: Value,
    rmode: Value,
    done: Block,
) {
    // The public call admits these exact modes. Resolve their repeated versus
    // contiguous class once, before either axis loop; no per-cell mode test.
    let left_column = b.ins().icmp_imm(IntCC::Equal, lmode, 2);
    let left_scalar = b.ins().icmp_imm(IntCC::Equal, lmode, 0);
    let left_repeated = b.ins().bor(left_column, left_scalar);
    let right_column = b.ins().icmp_imm(IntCC::Equal, rmode, 2);
    let right_scalar = b.ins().icmp_imm(IntCC::Equal, rmode, 0);
    let right_repeated = b.ins().bor(right_column, right_scalar);
    let repeated = b.create_block();
    let contiguous = b.create_block();
    b.ins().brif(left_repeated, repeated, &[], contiguous, &[]);
    for (block, ls) in [(repeated, true), (contiguous, false)] {
        b.switch_to_block(block);
        let repeated = b.create_block();
        let contiguous = b.create_block();
        b.ins().brif(right_repeated, repeated, &[], contiguous, &[]);
        for (block, rs) in [(repeated, true), (contiguous, false)] {
            b.switch_to_block(block);
            rows(
                b, op, left, right, sleft, sright, output, count, columns, lmode, rmode, ls, rs,
                done,
            );
        }
    }
}

#[cfg(test)]
#[path = "numeric_broadcast_rows_tests.rs"]
mod tests;
