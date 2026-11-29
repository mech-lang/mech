//! Same-source A' ** A: one ordered dot for each unordered coordinate pair.
//! Raw accumulator bits are reflected; epilogues still see each original cell.
use super::numeric_binary::address;
use super::numeric_dot_core::{self, Stream};
use super::numeric_product_epilogues::{Epilogue, finite};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

fn pair(b: &mut FunctionBuilder<'_>, first: Value, second: Value) -> Value {
    let vector = b.ins().splat(types::F64.by(2).unwrap(), first);
    b.ins().insertlane(vector, second, 1)
}
fn dot(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    row: Value,
    column: Value,
    step: Value,
    inner: Value,
    two_rows: bool,
    vector: bool,
) -> Vec<Value> {
    let mut left = vec![Stream {
        pointer: address(b, input, row),
        step,
        vector: false,
    }];
    if two_rows {
        let next = b.ins().iadd_imm(row, 1);
        left.push(Stream {
            pointer: address(b, input, next),
            step,
            vector: false,
        });
    }
    let right = Stream {
        pointer: address(b, input, column),
        step,
        vector,
    };
    numeric_dot_core::emit(b, &left, right, inner, vector)
}
fn store(
    b: &mut FunctionBuilder<'_>,
    output: Value,
    columns: Value,
    row: Value,
    column: Value,
    product: Value,
    vector: bool,
    epilogue: Option<&Epilogue<'_>>,
    cancelled: Block,
) {
    let index = b.ins().imul(row, columns);
    let index = b.ins().iadd(index, column);
    let result = if let Some(epilogue) = epilogue {
        epilogue.apply(b, product, row, column, index, vector)
    } else {
        finite(b, product, vector, cancelled);
        product
    };
    let destination = address(b, output, index);
    b.ins().store(MemFlags::new(), result, destination, 0);
}
fn diagonal(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    row: Value,
    columns: Value,
    step: Value,
    inner: Value,
    two: bool,
    epilogue: Option<&Epilogue<'_>>,
    cancelled: Block,
) {
    let upper = dot(b, input, row, row, step, inner, false, two)[0];
    store(
        b, output, columns, row, row, upper, two, epilogue, cancelled,
    );
    if two {
        let next = b.ins().iadd_imm(row, 1);
        let reflected = b.ins().extractlane(upper, 1);
        store(
            b, output, columns, next, row, reflected, false, epilogue, cancelled,
        );
        let last = dot(b, input, next, next, step, inner, false, false)[0];
        store(
            b, output, columns, next, next, last, false, epilogue, cancelled,
        );
    }
}
fn off_diagonal(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    row: Value,
    column: Value,
    columns: Value,
    step: Value,
    inner: Value,
    two_columns: bool,
    epilogue: Option<&Epilogue<'_>>,
    cancelled: Block,
) {
    // Two independent rows share every reached RHS load and k control. A
    // paired RHS has two independent columns; no dot is split or reassociated.
    let values = dot(b, input, row, column, step, inner, true, two_columns);
    let next_row = b.ins().iadd_imm(row, 1);
    for (r, value) in [(row, values[0]), (next_row, values[1])] {
        store(
            b,
            output,
            columns,
            r,
            column,
            value,
            two_columns,
            epilogue,
            cancelled,
        );
    }
    if two_columns {
        let a = b.ins().extractlane(values[0], 0);
        let c = b.ins().extractlane(values[1], 0);
        let first = pair(b, a, c);
        store(
            b, output, columns, column, row, first, true, epilogue, cancelled,
        );
        let a = b.ins().extractlane(values[0], 1);
        let c = b.ins().extractlane(values[1], 1);
        let second = pair(b, a, c);
        let next_column = b.ins().iadd_imm(column, 1);
        store(
            b,
            output,
            columns,
            next_column,
            row,
            second,
            true,
            epilogue,
            cancelled,
        );
    } else {
        let reflected = pair(b, values[0], values[1]);
        store(
            b, output, columns, column, row, reflected, true, epilogue, cancelled,
        );
    }
}
fn body(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    epilogue: Option<&Epilogue<'_>>,
    cancelled: Block,
    done: Block,
) {
    // This sanity check does not derive symmetry. Only the private same-source
    // recipe selects this emitter; the current synchronous host loan continues
    // to admit complete input/output spans, geometry, owners and source fees.
    let (expected, overflow) = b.ins().umul_overflow(columns, columns);
    let bounded = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    let exact = b.ins().icmp(IntCC::Equal, expected, count);
    let same = b.ins().icmp(IntCC::Equal, left, right);
    let good = b.ins().band(bounded, exact);
    let good = b.ins().band(good, same);
    let valid = b.create_block();
    b.ins().brif(good, valid, &[], cancelled, &[]);
    b.switch_to_block(valid);
    let step = b.ins().imul_imm(columns, 8);
    let row = b.declare_var(types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.def_var(row, zero);
    let header = b.create_block();
    let choose = b.create_block();
    b.ins().jump(header, &[]);
    b.switch_to_block(header);
    let r = b.use_var(row);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, r, columns);
    b.ins().brif(more, choose, &[], done, &[]);
    b.switch_to_block(choose);
    let remaining = b.ins().isub(columns, r);
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let paired = b.create_block();
    let single = b.create_block();
    b.ins().brif(two, paired, &[], single, &[]);
    b.switch_to_block(single);
    diagonal(
        b, left, output, r, columns, step, inner, false, epilogue, cancelled,
    );
    let next = b.ins().iadd_imm(r, 1);
    b.def_var(row, next);
    b.ins().jump(header, &[]);
    b.switch_to_block(paired);
    diagonal(
        b, left, output, r, columns, step, inner, true, epilogue, cancelled,
    );
    let column = b.declare_var(types::I64);
    let first_column = b.ins().iadd_imm(r, 2);
    b.def_var(column, first_column);
    let columns_head = b.create_block();
    let columns_body = b.create_block();
    let next_rows = b.create_block();
    b.ins().jump(columns_head, &[]);
    b.switch_to_block(columns_head);
    let c = b.use_var(column);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, c, columns);
    b.ins().brif(more, columns_body, &[], next_rows, &[]);
    b.switch_to_block(columns_body);
    let remaining = b.ins().isub(columns, c);
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let pair_columns = b.create_block();
    let single_column = b.create_block();
    b.ins().brif(two, pair_columns, &[], single_column, &[]);
    for (entry, vector, width) in [(pair_columns, true, 2), (single_column, false, 1)] {
        b.switch_to_block(entry);
        off_diagonal(
            b, left, output, r, c, columns, step, inner, vector, epilogue, cancelled,
        );
        let next = b.ins().iadd_imm(c, width);
        b.def_var(column, next);
        b.ins().jump(columns_head, &[]);
    }
    b.switch_to_block(next_rows);
    let next = b.ins().iadd_imm(r, 2);
    b.def_var(row, next);
    b.ins().jump(header, &[]);
}
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    epilogue: &Epilogue<'_>,
    done: Block,
) {
    body(
        b,
        left,
        right,
        output,
        count,
        columns,
        inner,
        Some(epilogue),
        epilogue.cancellation(),
        done,
    );
}
#[cfg(test)]
#[path = "numeric_gram_tests.rs"]
mod tests;
