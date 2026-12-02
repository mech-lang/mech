//! Column groups keep each projection live through both private consumers.
use super::numeric_dot_core::{self, Stream};
use super::numeric_product_epilogues::finite;
use super::numeric_transaction::LoopBound;
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Mul, F64Sub};
use std::collections::BTreeSet;

/// All pointers have passed the phase's current-owner, fixed extent and
/// disjointness checks. A and R already contain their inherited cells.
/// The caller owns transactional rollback and all source charges.
pub(super) struct AdmittedProjection {
    pub q: Value,
    pub a: Value,
    pub r: Value,
    pub pivot: Value,
    pub norm: Value,
    pub rows: u64,
    pub columns: u64,
    pub q_is_left_operand: bool,
}

impl AdmittedProjection {
    fn advance(b: &mut FunctionBuilder<'_>, pointer: Value, at: Value) -> Value {
        let offset = b.ins().imul_imm(at, 8);
        b.ins().iadd(pointer, offset)
    }

    fn group(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        r_row: Value,
        pair: bool,
        rollback: Block,
        loops: &mut Vec<LoopBound>,
    ) {
        let a_column = Self::advance(b, self.a, column);
        let ty = if pair { types::F64X2 } else { types::F64 };
        let width = (self.columns * 8) as i64;
        let matrix = Stream {
            pointer: a_column,
            step: b.ins().iconst(types::I64, width),
            vector: pair,
        };
        let normalized = Stream {
            pointer: self.q,
            step: b.ins().iconst(types::I64, 8),
            vector: false,
        };
        let (lhs, rhs) = if self.q_is_left_operand {
            (normalized, matrix)
        } else {
            (matrix, normalized)
        };
        let terms = b.ins().iconst(types::I64, self.rows as i64);
        let (sum, dot_loops) =
            numeric_dot_core::emit_recorded(b, &[lhs], rhs, terms, pair, self.rows);
        loops.extend(dot_loops);
        let coefficient = sum[0];
        finite(b, coefficient, pair, rollback);
        let upper = Self::advance(b, r_row, column);
        b.ins().store(MemFlags::new(), coefficient, upper, 0);

        let first = b.ins().iconst(types::I64, 0);
        let head = b.create_block();
        let body = b.create_block();
        let done = b.create_block();
        for _ in 0..3 {
            b.append_block_param(head, types::I64);
        }
        b.ins()
            .jump(head, &[first.into(), a_column.into(), self.q.into()]);
        b.switch_to_block(head);
        let [row, cell, unit] = <[Value; 3]>::try_from(b.block_params(head)).unwrap();
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, row, self.rows as i64);
        b.ins().brif(more, body, &[], done, &[]);
        b.switch_to_block(body);
        let old = b.ins().load(ty, MemFlags::new(), cell, 0);
        let factor = b.ins().load(types::F64, MemFlags::new(), unit, 0);
        let factor = if pair {
            b.ins().splat(ty, factor)
        } else {
            factor
        };
        let product = f64_arithmetic(b, F64Mul, factor, coefficient);
        let updated = f64_arithmetic(b, F64Sub, old, product);
        finite(b, updated, pair, rollback);
        b.ins().store(MemFlags::new(), updated, cell, 0);
        let next = b.ins().iadd_imm(row, 1);
        let next_cell = b.ins().iadd_imm(cell, width);
        let next_unit = b.ins().iadd_imm(unit, 8);
        let latch = b.current_block().unwrap();
        b.ins()
            .jump(head, &[next.into(), next_cell.into(), next_unit.into()]);
        b.switch_to_block(done);
        loops.push(LoopBound {
            header: head,
            latches: BTreeSet::from([latch]),
            maximum: self.rows,
        });
    }

    pub(super) fn emit(&self, b: &mut FunctionBuilder<'_>, rollback: Block) -> Vec<LoopBound> {
        // The one-based pivot was checked against both output axes. The
        // first changed A column has zero-based index pivot.
        let diagonal = b.ins().iadd_imm(self.pivot, -1);
        let r_offset = b.ins().imul_imm(diagonal, self.columns as i64);
        let r_row = Self::advance(b, self.r, r_offset);
        let r_diagonal = Self::advance(b, r_row, diagonal);
        // Match the original cell DAG's final finite admission. An abort
        // restores the source phase and lets it diagnose the original action.
        finite(b, self.norm, false, rollback);
        b.ins().store(MemFlags::new(), self.norm, r_diagonal, 0);

        let mut loops = Vec::new();
        let head = b.create_block();
        let body = b.create_block();
        let remainder = b.create_block();
        let tail = b.create_block();
        let done = b.create_block();
        b.append_block_param(head, types::I64);
        b.ins().jump(head, &[self.pivot.into()]);
        b.switch_to_block(head);
        let column = b.block_params(head)[0];
        let pair = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, column, (self.columns - 1) as i64);
        b.ins().brif(pair, body, &[], remainder, &[]);
        b.switch_to_block(body);
        self.group(b, column, r_row, true, rollback, &mut loops);
        let next = b.ins().iadd_imm(column, 2);
        let latch = b.current_block().unwrap();
        b.ins().jump(head, &[next.into()]);
        b.switch_to_block(remainder);
        let odd = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, column, self.columns as i64);
        b.ins().brif(odd, tail, &[], done, &[]);
        b.switch_to_block(tail);
        self.group(b, column, r_row, false, rollback, &mut loops);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        loops.push(LoopBound {
            header: head,
            latches: BTreeSet::from([latch]),
            maximum: self.columns / 2,
        });
        loops
    }
}
