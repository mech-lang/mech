//! Publish each ordered reduction directly into its broadcast consumer.
//! SIMD lanes of a sum remain independent. Both matrix inputs are immutable
//! throughout the loan, including when they pin the same source value.
use super::super::{
    numeric_binary::{address, flat},
    numeric_sum::{self, Input, Terms},
};
use super::{chains::indices, finite, get};
use crate::native_artifact::{
    compiler::f64_arithmetic,
    program::{
        prepare::numeric_product_epilogues::{ReducedOperand, ReductionBroadcast},
        protocol::abi::{NumericProductFrame, NumericProductLeaf},
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;
use std::mem::{offset_of, size_of};

struct Broadcast {
    source: Input,
    matrix: Value,
    route: ReductionBroadcast,
    scalar: Option<Value>,
    columns: Value,
    output_rows: Value,
    cancelled: Option<Block>,
}

fn apply(
    b: &mut FunctionBuilder<'_>,
    operand: ReducedOperand,
    sum: Value,
    external: Value,
) -> Value {
    let (left, right) = if operand.reduced_on_left {
        (sum, external)
    } else {
        (external, sum)
    };
    f64_arithmetic(b, operand.operation, left, right)
}

impl Terms for Broadcast {
    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        row: Value,
        column: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        self.source.emit(b, row, column, index, vector)
    }

    fn publish(
        &self,
        b: &mut FunctionBuilder<'_>,
        output: Value,
        index: Value,
        sum: Value,
        vector: bool,
    ) {
        if let Some(cancelled) = self.cancelled {
            finite(b, sum, vector, cancelled);
        }
        let kind = b.func.dfg.value_type(sum);
        let coefficient = if let Some(operand) = self.route.normalize {
            let scalar = self.scalar.expect("proved scalar normalization");
            let scalar = if vector {
                b.ins().splat(kind, scalar)
            } else {
                scalar
            };
            let normalized = apply(b, operand, sum, scalar);
            if let Some(cancelled) = self.cancelled {
                finite(b, normalized, vector, cancelled);
            }
            normalized
        } else {
            sum
        };
        if self.route.axis == 0 {
            // A pair of coefficients applies to the same two columns of every row.
            indices(b, self.output_rows, |b, row| {
                let base = b.ins().imul(row, self.columns);
                let at = b.ins().iadd(base, index);
                let source = address(b, self.matrix, at);
                let other = b.ins().load(kind, MemFlags::new(), source, 0);
                let result = apply(b, self.route.broadcast, coefficient, other);
                let destination = address(b, output, at);
                b.ins().store(MemFlags::new(), result, destination, 0);
            });
        } else {
            // The lanes name distinct rows. Reuse the contiguous pointwise
            // kernel for each entire row, including its odd final column.
            let op = self.route.broadcast;
            for lane in 0..if vector { 2 } else { 1 } {
                let row = if lane == 0 {
                    index
                } else {
                    b.ins().iadd_imm(index, 1)
                };
                let base = b.ins().imul(row, self.columns);
                let source = address(b, self.matrix, base);
                let destination = address(b, output, base);
                let value = if vector {
                    b.ins().extractlane(coefficient, lane)
                } else {
                    coefficient
                };
                let bits = b.ins().bitcast(types::I64, MemFlags::new(), value);
                let done = b.create_block();
                flat(
                    b,
                    op.operation,
                    source,
                    source,
                    bits,
                    bits,
                    destination,
                    self.columns,
                    op.reduced_on_left,
                    !op.reduced_on_left,
                    None,
                    done,
                );
                b.switch_to_block(done);
            }
        }
    }
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    route: ReductionBroadcast,
    input: Value,
    matrix: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    cancelled: Block,
    complete: Block,
) {
    let scalar = route.normalize.map(|op| {
        let offset = offset_of!(NumericProductFrame, leaves)
            + op.external * size_of::<NumericProductLeaf>()
            + offset_of!(NumericProductLeaf, scalar);
        let bits = get(b, frame, offset);
        b.ins().bitcast(types::F64, MemFlags::new(), bits)
    });
    // The checked geometry admits strictly positive axes for this schedule.
    let output_rows = if route.axis == 0 && route.input == route.broadcast.external {
        inner
    } else {
        b.ins().udiv(count, columns)
    };
    Broadcast {
        source: Input(input),
        matrix,
        route,
        scalar,
        columns,
        output_rows,
        cancelled: Some(cancelled),
    }.run(b, output, inner, complete);
}

impl Broadcast {
    fn run(&self, b: &mut FunctionBuilder<'_>, output: Value, inner: Value, done: Block) {
        let sums = if self.route.axis == 0 { self.columns } else { self.output_rows };
        numeric_sum::emit_terms(b, output, sums, inner, self.route.axis, self, done);
    }
}

/// The compact adapter checks both shapes and reads the sole immutable matrix
/// through its exact row-major view. Its arithmetic admits raw nonfinite F64.
pub(in crate::native_artifact::program) fn emit_compact(
    b: &mut FunctionBuilder<'_>,
    route: ReductionBroadcast,
    matrix: Value,
    scalar: Option<Value>,
    [rows, columns]: [Value; 2],
    output: Value,
    done: Block,
) {
    let scalar = scalar.map(|bits| b.ins().bitcast(types::F64, MemFlags::new(), bits));
    let inner = [rows, columns][route.axis];
    Broadcast {
        source: Input(matrix),
        matrix,
        route,
        scalar,
        columns,
        output_rows: rows,
        cancelled: None,
    }.run(b, output, inner, done);
}
