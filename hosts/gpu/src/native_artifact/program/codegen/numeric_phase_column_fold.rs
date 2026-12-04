//! Ordered sum of squares over one small, fixed-height private column.
use super::{BankViews, require};
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    compiler::f64_arithmetic,
    program::prepare::{
        numeric_maps::dots::{Dot, Expr},
        numeric_phase::Fold,
        readonly_numeric::{ArrayStorage, Proof},
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::{NativeProgramArtifactPlan as Plan, NativeScalarOp};

enum Column {
    Literal(u64),
    Capture(u32),
}

pub(in crate::native_artifact::program::codegen) struct ColumnSquare {
    array: usize,
    column: Column,
    rows: u64,
    columns: u64,
}

impl ColumnSquare {
    pub(in crate::native_artifact::program::codegen) fn derive(
        plan: &Plan,
        proof: &Proof,
        fold: &Fold,
        banks: &BankViews,
    ) -> Option<Self> {
        // Bound the code expansion for straight-line ordered folds.
        const MAX_UNROLLED_TERMS: u64 = 32;

        let source = &fold.source;
        if !source.constant_count || !(1..=MAX_UNROLLED_TERMS).contains(&source.maximum) {
            return None;
        }
        let first_is_one = plan.constants().iter().any(|constant| {
            constant.value().get() == source.first
                && matches!(constant.constant().data(), mech_core::ValueData::U64(1))
        });
        let [matrix] = source.region.matrices.as_slice() else {
            return None;
        };
        let &[array] = fold.arrays.as_slice() else {
            return None;
        };
        if !first_is_one
            || !matches!(
                proof.arrays.get(array)?.storage,
                ArrayStorage::TaggedCarrier { .. }
            )
        {
            return None;
        }

        let [left, right] = Dot::derive(plan, &source.region, None)?.operands;
        let [row, column] = left.indices.as_slice() else {
            return None;
        };
        if left != right || left.matrix != 0 || row.expr != Expr::Coordinate(0) {
            return None;
        }
        let column = match column.expr {
            Expr::Constant(value) => Column::Literal(value),
            Expr::Capture(value) => Column::Capture(value),
            _ => return None,
        };

        let [_, rows, columns] = banks.geometry(plan, proof, array, matrix)?;
        if rows != source.maximum
            || i32::try_from((rows - 1).checked_mul(columns)?.checked_mul(8)?).is_err()
        {
            return None;
        }
        Some(Self {
            array,
            column,
            rows,
            columns,
        })
    }

    pub(in crate::native_artifact::program::codegen) fn reads_column(
        &self,
        array: usize,
        pivot: u32,
    ) -> bool {
        self.array == array && matches!(self.column, Column::Capture(value) if value == pivot)
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        fold: &Fold,
        retained_inputs: Option<&[Variable]>,
        miss: Block,
    ) {
        let column = match self.column {
            Column::Literal(value) => b.ins().iconst(types::I64, value as i64),
            Column::Capture(value) => words.read(b, value as usize),
        };
        let column = b.ins().iadd_imm(column, -1);
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, column, self.columns as i64);
        require(b, fits, miss);
        let bank = words.read(b, shadow + proof.view(self.array));
        let offset = b.ins().imul_imm(column, 8);
        let base = b.ins().iadd(bank, offset);
        if cfg!(target_arch = "aarch64")
            && matches!(self.column, Column::Capture(_))
            && self.rows > 1
            && (self.rows - 1) * self.columns < 4096
        {
            b.func.preserve_value_placement(base);
        }
        let flags = MemFlags::new();
        let mut sum = b.ins().f64const(0.0);
        for row in 0..self.rows {
            let cell = b
                .ins()
                .load(types::F64, flags, base, (row * self.columns * 8) as i32);
            if let Some(inputs) = retained_inputs {
                b.def_var(inputs[row as usize], cell);
            }
            let square = f64_arithmetic(b, NativeScalarOp::F64Mul, cell, cell);
            sum = f64_arithmetic(b, NativeScalarOp::F64Add, sum, square);
        }
        // No nonfinite term or partial sum can become finite through addition.
        // The enclosing phase owns replay of the original checked source.
        super::super::numeric_product_epilogues::finite(b, sum, false, miss);
        let bits = b.ins().bitcast(types::I64, flags, sum);
        let result = fold
            .source
            .region
            .reduction
            .as_ref()
            .expect("proved reduction")
            .scalar;
        words.write(b, result as usize, bits);
    }
}
