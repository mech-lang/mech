//! Exact-bit native transpose over runtime-admitted disjoint typed banks.
use super::numeric_binary::address;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    count: Value,
    output_columns: Value,
    input_columns: Value,
    done: Block,
) {
    emit_cells(
        b,
        count,
        output_columns,
        input_columns,
        done,
        |b, from, to| {
            copy_f64(b, input, output, from, to);
        },
    );
}

fn copy_f64(b: &mut FunctionBuilder<'_>, input: Value, output: Value, from: Value, to: Value) {
    let from = address(b, input, from);
    let to = address(b, output, to);
    let word = b.ins().load(types::I64, MemFlags::new(), from, 0);
    b.ins().store(MemFlags::new(), word, to, 0);
}

/// Transpose coordinates for an operation's exact allocated element layout.
pub(in crate::native_artifact::program) fn emit_cells<R>(
    b: &mut FunctionBuilder<'_>,
    count: Value,
    output_columns: Value,
    input_columns: Value,
    done: Block,
    copy: impl FnOnce(&mut FunctionBuilder<'_>, Value, Value) -> R,
) -> R {
    let header = b.create_block();
    let body = b.create_block();
    b.append_block_param(header, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(header, &[zero.into()]);
    b.switch_to_block(header);
    let index = b.block_params(header)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    // A nonempty admitted product guarantees nonzero axes. Empty matrices
    // take the header's done edge before any division, load or store.
    let row = b.ins().udiv(index, output_columns);
    let column = b.ins().urem(index, output_columns);
    let source = b.ins().imul(column, input_columns);
    let source = b.ins().iadd(source, row);
    let result = copy(b, source, index);
    let next = b.ins().iadd_imm(index, 1);
    b.ins().jump(header, &[next.into()]);
    result
}

/// Traverse a standalone transpose by destination rows. Both axes and the
/// typed backing spans have already passed the caller's shape checks.
pub(in crate::native_artifact::program) fn emit_rows(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    count: Value,
    output_columns: Value,
    input_columns: Value,
    done: Block,
) {
    let rows = b.create_block();
    let begin = b.create_block();
    let cells = b.create_block();
    let source_start = b.append_block_param(rows, types::I64);
    let target_start = b.append_block_param(rows, types::I64);
    let source = b.append_block_param(cells, types::I64);
    let target = b.append_block_param(cells, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(rows, &[zero.into(), zero.into()]);
    b.switch_to_block(rows);
    let more_rows = b.ins().icmp(IntCC::UnsignedLessThan, target_start, count);
    b.ins().brif(more_rows, begin, &[], done, &[]);

    // The admitted count is the product of the two axes. Each destination
    // row reads one source column, with contiguous stores and strided loads.
    b.switch_to_block(begin);
    let target_end = b.ins().iadd(target_start, output_columns);
    let next_row = b.ins().iadd_imm(source_start, 1);
    b.ins()
        .jump(cells, &[source_start.into(), target_start.into()]);

    b.switch_to_block(cells);
    copy_f64(b, input, output, source, target);
    let next_source = b.ins().iadd(source, input_columns);
    let next_target = b.ins().iadd_imm(target, 1);
    let more_cells = b
        .ins()
        .icmp(IntCC::UnsignedLessThan, next_target, target_end);
    b.ins().brif(
        more_cells,
        cells,
        &[next_source.into(), next_target.into()],
        rows,
        &[next_row.into(), next_target.into()],
    );
}
