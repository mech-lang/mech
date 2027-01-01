//! Same-cell scalar expressions over one admitted dense output domain.
//! Two lanes are independent cells; every source operation keeps its rounding.
use super::{numeric_binary::address, numeric_sum::Terms};
use crate::native_artifact::compiler::f64_unary;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;

pub(super) struct Unary {
    pub pointer: Value,
    pub operation: NativeScalarOp,
}
impl Terms for Unary {
    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        _row: Value,
        _column: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        let kind = if vector {
            types::F64.by(2).unwrap()
        } else {
            types::F64
        };
        let pointer = address(b, self.pointer, index);
        let input = b.ins().load(kind, MemFlags::new(), pointer, 0);
        f64_unary(b, self.operation, input)
    }
}

pub(in crate::native_artifact::program) fn emit_unary(
    b: &mut FunctionBuilder<'_>,
    op: NativeScalarOp,
    input: Value,
    output: Value,
    count: Value,
    columns: Value,
    done: Block,
) {
    emit(
        b,
        output,
        count,
        columns,
        &Unary {
            pointer: input,
            operation: op,
        },
        done,
    )
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    output: Value,
    count: Value,
    columns: Value,
    terms: &impl Terms,
    done: Block,
) {
    let index = b.declare_var(types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.def_var(index, zero);
    let header = b.create_block();
    let body = b.create_block();
    b.ins().jump(header, &[]);
    b.switch_to_block(header);
    let at = b.use_var(index);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    // The current issued matrix loan proves columns>0 for nonempty count.
    // Never let a packed row/column broadcast cross a logical row boundary.
    let row = b.ins().udiv(at, columns);
    let column = b.ins().urem(at, columns);
    let remaining = b.ins().isub(columns, column);
    let paired = b.create_block();
    let single = b.create_block();
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    b.ins().brif(two, paired, &[], single, &[]);
    for (block, vector, width) in [(paired, true, 2), (single, false, 1)] {
        b.switch_to_block(block);
        let result = terms.emit(b, row, column, at, vector);
        let pointer = address(b, output, at);
        b.ins().store(MemFlags::new(), result, pointer, 0);
        let next = b.ins().iadd_imm(at, width);
        b.def_var(index, next);
        b.ins().jump(header, &[]);
    }
}
