//! Row-streamed X' ** (Y ** Z). The first ordered dot feeds each consumer
//! once. Only the final, zero-initialized private matrix has storeable cells.
use super::super::numeric_dot_core::{self, Stream};
use super::super::numeric_map_dots::paired_terms;
use super::{address, finite, get};
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::program::protocol::abi::{NumericProductFrame, NumericProductLeaf};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;
use std::mem::{offset_of, size_of};

pub(super) fn indices(
    b: &mut FunctionBuilder<'_>,
    end: Value,
    body: impl FnOnce(&mut FunctionBuilder<'_>, Value),
) {
    let head = b.create_block();
    let next = b.create_block();
    let done = b.create_block();
    b.append_block_param(head, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(head, &[zero.into()]);
    b.switch_to_block(head);
    let index = b.block_params(head)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, end);
    b.ins().brif(more, next, &[], done, &[]);
    b.switch_to_block(next);
    body(b, index);
    let advanced = b.ins().iadd_imm(index, 1);
    b.ins().jump(head, &[advanced.into()]);
    b.switch_to_block(done);
}

pub(super) fn pairs_and_tail(
    b: &mut FunctionBuilder<'_>,
    count: Value,
    mut body: impl FnMut(&mut FunctionBuilder<'_>, Value, bool),
) {
    let pairs = b.ins().ushr_imm(count, 1);
    indices(b, pairs, |b, pair| {
        let index = b.ins().ishl_imm(pair, 1);
        body(b, index, true);
    });
    let tail = b.create_block();
    let done = b.create_block();
    let odd = b.ins().band_imm(count, 1);
    b.ins().brif(odd, tail, &[], done, &[]);
    b.switch_to_block(tail);
    let last = b.ins().iadd_imm(count, -1);
    body(b, last, false);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
}

pub(super) fn lane_type(vector: bool) -> cranelift_codegen::ir::Type {
    if vector {
        types::F64.by(2).unwrap()
    } else {
        types::F64
    }
}
pub(super) fn broadcast(b: &mut FunctionBuilder<'_>, scalar: Value, vector: bool) -> Value {
    if vector {
        b.ins().splat(lane_type(true), scalar)
    } else {
        scalar
    }
}

struct Chain {
    view: Value,
    producer_left: Value,
    producer_right: Value,
    producer_inner: Value,
    output: Value,
    rows: Value,
    columns: Value,
    shared: Value,
    cancelled: Option<Block>,
}
impl Chain {
    fn dot(
        &self,
        b: &mut FunctionBuilder<'_>,
        lhs_row: Value,
        column: Value,
        vector: bool,
    ) -> Value {
        let lhs_step = b.ins().iconst(types::I64, 8);
        let rhs_step = b.ins().imul_imm(self.columns, 8);
        let rhs = address(b, self.producer_right, column);
        let result = numeric_dot_core::emit(
            b,
            &[Stream {
                pointer: lhs_row,
                step: lhs_step,
                vector: false,
            }],
            Stream {
                pointer: rhs,
                step: rhs_step,
                vector,
            },
            self.producer_inner,
            vector,
        )[0];
        if let Some(cancelled) = self.cancelled {
            finite(b, result, vector, cancelled);
        }
        result
    }
    fn accumulate(
        b: &mut FunctionBuilder<'_>,
        dest: Value,
        offset: i32,
        terms: impl IntoIterator<Item = (Value, Value)>,
        vector: bool,
        initial: Option<Value>,
    ) {
        let mut sum = initial.unwrap_or_else(|| {
            b.ins()
                .load(lane_type(vector), MemFlags::new(), dest, offset)
        });
        for (coefficient, produced) in terms {
            let term = f64_arithmetic(b, NativeScalarOp::F64Mul, coefficient, produced);
            sum = f64_arithmetic(b, NativeScalarOp::F64Add, sum, term);
        }
        b.ins().store(MemFlags::new(), sum, dest, offset);
    }

    fn column_updates<const N: usize>(
        &self,
        b: &mut FunctionBuilder<'_>,
        rows: [(Value, Value); N],
        initial: Option<Value>,
    ) {
        let produced = rows.map(|(_, dot)| broadcast(b, dot, true));
        let initial_pair = initial.map(|value| broadcast(b, value, true));
        let complete_groups = b.ins().ushr_imm(self.rows, 3);
        let coefficient_bases = rows.map(|(view, _)| {
            let base = b.declare_var(types::I64);
            b.def_var(base, view);
            base
        });
        let output_base = b.declare_var(types::I64);
        b.def_var(output_base, self.output);
        // All eight cells in an admitted group are independent. Keep each
        // destination in a register across the source-ordered row terms.
        indices(b, complete_groups, |b, _| {
            let coefficients = coefficient_bases.map(|base| b.use_var(base));
            let output = b.use_var(output_base);
            for offset in [0, 16, 32, 48] {
                let terms: [_; N] = std::array::from_fn(|i| {
                    let pair =
                        b.ins()
                            .load(lane_type(true), MemFlags::new(), coefficients[i], offset);
                    (pair, produced[i])
                });
                Self::accumulate(b, output, offset, terms, true, initial_pair);
            }
            for (base, pointer) in coefficient_bases.into_iter().zip(coefficients) {
                let next = b.ins().iadd_imm(pointer, 64);
                b.def_var(base, next);
            }
            let next_output = b.ins().iadd_imm(output, 64);
            b.def_var(output_base, next_output);
        });
        let coefficients = coefficient_bases.map(|base| b.use_var(base));
        let output = b.use_var(output_base);
        let remaining = b.ins().band_imm(self.rows, 7);
        pairs_and_tail(b, remaining, |b, tail, vector| {
            let output = address(b, output, tail);
            let terms: [_; N] = std::array::from_fn(|i| {
                let cell = address(b, coefficients[i], tail);
                let coefficient = b.ins().load(lane_type(vector), MemFlags::new(), cell, 0);
                let dot = if vector { produced[i] } else { rows[i].1 };
                (coefficient, dot)
            });
            let initial = if vector { initial_pair } else { initial };
            Self::accumulate(b, output, 0, terms, vector, initial);
        });
    }
    fn row_inputs(&self, b: &mut FunctionBuilder<'_>, row: Value) -> (Value, Value) {
        let view_start = b.ins().imul(row, self.rows);
        let view = address(b, self.view, view_start);
        let lhs_start = b.ins().imul(row, self.producer_inner);
        let lhs = address(b, self.producer_left, lhs_start);
        (view, lhs)
    }

    fn column_contribution(&self, b: &mut FunctionBuilder<'_>, row: Value) -> (Value, Value) {
        let (view, lhs) = self.row_inputs(b, row);
        // Independent products share vector loads. Each dot retains its
        // original term order when adding the paired products.
        // Retain the existing counter schedule in the streamed product.
        let dot =
            paired_terms::emit_contiguous(b, lhs, self.producer_right, self.producer_inner, false);
        if let Some(cancelled) = self.cancelled {
            finite(b, dot, false, cancelled);
        }
        (view, dot)
    }

    fn column_row(&self, b: &mut FunctionBuilder<'_>, row: Value, initial: Option<Value>) {
        let term = self.column_contribution(b, row);
        self.column_updates(b, [term], initial);
    }

    fn rows(&self, b: &mut FunctionBuilder<'_>, one_column: bool) {
        indices(b, self.shared, |b, shared| {
            if one_column {
                self.column_row(b, shared, None);
            } else {
                let (view, lhs) = self.row_inputs(b, shared);
                pairs_and_tail(b, self.columns, |b, column, vector| {
                    let produced = self.dot(b, lhs, column, vector);
                    indices(b, self.rows, |b, row| {
                        let cell = address(b, view, row);
                        let scalar = b.ins().load(types::F64, MemFlags::new(), cell, 0);
                        let x = broadcast(b, scalar, vector);
                        let start = b.ins().imul(row, self.columns);
                        let index = b.ins().iadd(start, column);
                        let output = address(b, self.output, index);
                        Self::accumulate(b, output, 0, [(x, produced)], vector, None);
                    });
                });
            }
        });
    }
}

/// Dense compact inputs already have checked geometry and lifetimes.
/// The only written bank is a private result or the admitted direct destination.
pub(in crate::native_artifact::program) fn emit_compact_column(
    b: &mut FunctionBuilder<'_>,
    [view, producer_left, producer_right]: [Value; 3],
    output: Value,
    rows: Value,
    producer_inner: Value,
    shared: Value,
    done: Block,
) {
    let nonempty = b.create_block();
    let seed = b.create_block();
    let empty_reduction = b.create_block();
    b.ins().brif(rows, nonempty, &[], done, &[]);
    b.switch_to_block(nonempty);
    let zero = b.ins().f64const(0.0);
    b.ins().brif(shared, seed, &[], empty_reduction, &[]);

    b.switch_to_block(empty_reduction);
    let zeros = broadcast(b, zero, true);
    pairs_and_tail(b, rows, |b, index, vector| {
        let cell = address(b, output, index);
        b.ins()
            .store(MemFlags::new(), if vector { zeros } else { zero }, cell, 0);
    });
    b.ins().jump(done, &[]);

    b.switch_to_block(seed);
    let columns = b.ins().iconst(types::I64, 1);
    let chain = Chain {
        view,
        producer_left,
        producer_right,
        producer_inner,
        output,
        rows,
        columns,
        shared,
        cancelled: None,
    };
    // The first update lands directly in private result storage. Keep the
    // addition to positive zero, including for a negative-zero product.
    let first = b.ins().iconst(types::I64, 0);
    chain.column_row(b, first, Some(zero));
    let remaining = b.ins().iadd_imm(shared, -1);
    pairs_and_tail(b, remaining, |b, index, pair| {
        let row = b.ins().iadd_imm(index, 1);
        if pair {
            let (view, left) = chain.row_inputs(b, row);
            let next_view = address(b, view, chain.rows);
            let next_left = address(b, left, chain.producer_inner);
            let [dot0, dot1] = paired_terms::emit_contiguous_rows(
                b,
                [left, next_left],
                chain.producer_right,
                chain.producer_inner,
                false,
            );
            chain.column_updates(b, [(view, dot0), (next_view, dot1)], None);
        } else {
            chain.column_row(b, row, None);
        }
    });
    b.ins().jump(done, &[]);
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    roots: [usize; 3],
    output: Value,
    count: Value,
    columns: Value,
    shared: Value,
    cancelled: Block,
    done: Block,
) {
    let leaf =
        |index| offset_of!(NumericProductFrame, leaves) + index * size_of::<NumericProductLeaf>();
    let [view, lhs, rhs] = roots.map(leaf);
    let chain = Chain {
        view: get(b, frame, view + offset_of!(NumericProductLeaf, pointer)),
        producer_left: get(b, frame, lhs + offset_of!(NumericProductLeaf, pointer)),
        producer_right: get(b, frame, rhs + offset_of!(NumericProductLeaf, pointer)),
        producer_inner: get(b, frame, lhs + offset_of!(NumericProductLeaf, mode)),
        rows: get(b, frame, view + offset_of!(NumericProductLeaf, mode)),
        output,
        columns,
        shared,
        cancelled: Some(cancelled),
    };
    let choose = b.create_block();
    let single = b.create_block();
    let wide = b.create_block();
    let validate = b.create_block();
    // A zero-column RHS makes both produced matrices empty, even for a large
    // shared axis. A zero-row final result can still have a nonempty producer.
    b.ins().brif(columns, choose, &[], done, &[]);
    b.switch_to_block(choose);
    let one = b.ins().icmp_imm(IntCC::Equal, columns, 1);
    b.ins().brif(one, single, &[], wide, &[]);
    for (block, one_column) in [(single, true), (wide, false)] {
        b.switch_to_block(block);
        chain.rows(b, one_column);
        b.ins().jump(validate, &[]);
    }
    b.switch_to_block(validate);
    pairs_and_tail(b, count, |b, index, vector| {
        let cell = address(b, output, index);
        let value = b.ins().load(lane_type(vector), MemFlags::new(), cell, 0);
        finite(b, value, vector, cancelled);
    });
    b.ins().jump(done, &[]);
}
