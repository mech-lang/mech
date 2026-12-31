//! Copy the two source-proved spans of a diagonal selection in row order.
use super::super::numeric_words::copy_f64_span;
use super::*;
use crate::native_artifact::program::prepare::numeric_maps::dots::RowSelection;

/// Frame geometry is already checked. Each selected read must also name the
/// same physical cell as the destination. A declined view has no stores.
pub(in crate::native_artifact::program::codegen) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    selection: &RowSelection,
    views: &[(Value, Value, Value, Value)],
    starts: [Value; 2],
    [columns, rows]: [Value; 2],
    count: Value,
    output: Value,
    complete: Block,
) {
    let slow = b.create_block();
    for start in starts {
        let one_based = b.ins().icmp_imm(IntCC::Equal, start, 1);
        require(b, one_based, slow);
    }
    let bytes = b.ins().ishl_imm(count, 3);
    let output_end = b.ins().iadd(output, bytes);
    let inputs = [selection.prefix, selection.suffix].map(|at| {
        let (input, cells, input_rows, input_columns) = views[at];
        for (actual, expected) in [(cells, count), (input_rows, rows), (input_columns, columns)] {
            let same = b.ins().icmp(IntCC::Equal, actual, expected);
            require(b, same, slow);
        }
        let end = b.ins().iadd(input, bytes);
        let before = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, output_end, input);
        let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, output);
        let disjoint = b.ins().bor(before, after);
        require(b, disjoint, slow);
        input
    });

    copy_rows(
        b,
        selection,
        inputs.map(Some),
        [columns, rows],
        count,
        output,
    );
    finish(b, frame, count, complete);
    b.switch_to_block(slow);
}

/// Copy only the spans with a source pointer. An absent pointer denotes cells
/// already present at the same coordinate in the admitted output owner.
pub(in crate::native_artifact::program) fn copy_rows(
    b: &mut FunctionBuilder<'_>,
    selection: &RowSelection,
    inputs: [Option<Value>; 2],
    [columns, rows]: [Value; 2],
    count: Value,
    output: Value,
) {
    let head = b.create_block();
    let done = b.create_block();
    let zero = b.ins().iconst(types::I64, 0);
    b.append_block_param(head, types::I64);
    b.append_block_param(head, types::I64);
    b.ins()
        .brif(count, head, &[zero.into(), zero.into()], done, &[]);
    b.switch_to_block(head);
    let row = b.block_params(head)[0];
    let offset = b.block_params(head)[1];
    let cut = b
        .ins()
        .iadd_imm(row, i64::from(selection.includes_diagonal));
    let inside = b.ins().icmp(IntCC::UnsignedLessThan, cut, columns);
    let prefix = b.ins().select(inside, cut, columns);
    let output_row = b.ins().iadd(output, offset);
    let prefix_bytes = b.ins().ishl_imm(prefix, 3);
    if let Some(input) = inputs[0] {
        let input_row = b.ins().iadd(input, offset);
        copy_f64_span(b, [input_row, output_row], prefix_bytes);
    }
    if let Some(input) = inputs[1] {
        let suffix = b.ins().isub(columns, prefix);
        let suffix_offset = b.ins().iadd(offset, prefix_bytes);
        let input_suffix = b.ins().iadd(input, suffix_offset);
        let output_suffix = b.ins().iadd(output_row, prefix_bytes);
        let suffix_bytes = b.ins().ishl_imm(suffix, 3);
        copy_f64_span(b, [input_suffix, output_suffix], suffix_bytes);
    }

    let stride = b.ins().ishl_imm(columns, 3);
    let next = b.ins().iadd_imm(row, 1);
    let offset = b.ins().iadd(offset, stride);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, rows);
    b.ins()
        .brif(more, head, &[next.into(), offset.into()], done, &[]);
    b.switch_to_block(done);
}
