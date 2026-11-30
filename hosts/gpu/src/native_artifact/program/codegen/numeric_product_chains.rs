//! Two complete ordered products inside one sealed synchronous expression loan.
//! The producer buffer is private; a transpose is only an input stride choice.
use super::*;
use cranelift_frontend::Variable;
fn checked_bank(b: &mut FunctionBuilder<'_>, pointer: Value, count: Value, cancelled: Block) {
    let cursor: Variable = b.declare_var(types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.def_var(cursor, zero);
    let head = b.create_block();
    let body = b.create_block();
    let done = b.create_block();
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let at = b.use_var(cursor);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let remaining = b.ins().isub(count, at);
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let pair = b.create_block();
    let single = b.create_block();
    b.ins().brif(two, pair, &[], single, &[]);
    for (block, vector, width) in [(pair, true, 2), (single, false, 1)] {
        b.switch_to_block(block);
        let p = address(b, pointer, at);
        let kind = if vector {
            types::F64.by(2).unwrap()
        } else {
            types::F64
        };
        let value = b.ins().load(kind, MemFlags::new(), p, 0);
        finite(b, value, vector, cancelled);
        let next = b.ins().iadd_imm(at, width);
        b.def_var(cursor, next);
        b.ins().jump(head, &[]);
    }
    b.switch_to_block(done);
}
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    row_pairs: bool,
    row_quartets: bool,
    cancelled: Block,
    done: Block,
) {
    // Explicit ABI48 leaf-word packing of a complete first-stage frame. The
    // source recipe and issued-frame equality select this interpretation.
    let base = offset_of!(NumericProductFrame, leaves);
    let first_left = get(b, frame, base + offset_of!(NumericBinaryFrame, left));
    let first_right = get(b, frame, base + offset_of!(NumericBinaryFrame, right));
    let first_output = get(b, frame, base + offset_of!(NumericBinaryFrame, output));
    let first_count = get(b, frame, base + offset_of!(NumericBinaryFrame, count));
    let first_columns = get(b, frame, base + offset_of!(NumericBinaryFrame, columns));
    let first_inner = get(b, frame, base + offset_of!(NumericBinaryFrame, inner));
    let first_done = b.create_block();
    super::super::numeric_product::emit(
        b,
        first_left,
        first_right,
        first_output,
        first_count,
        first_columns,
        first_inner,
        row_pairs,
        row_quartets,
        first_done,
    );
    b.switch_to_block(first_done);
    checked_bank(b, first_output, first_count, cancelled);
    let second_done = b.create_block();
    super::super::numeric_product::emit_transposed(
        b,
        left,
        right,
        output,
        count,
        columns,
        inner,
        row_pairs,
        row_quartets,
        second_done,
    );
    b.switch_to_block(second_done);
    checked_bank(b, output, count, cancelled);
    b.ins().jump(done, &[]);
}
