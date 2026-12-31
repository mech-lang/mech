//! Divide a proved fixed column in its unpublished phase bank.
use super::require;
use crate::native_artifact::{
    compiler::f64_arithmetic,
    program::{
        codegen::{
            numeric_phase_reductions::AdmittedView,
            numeric_product_epilogues::{finite, nonfinite_mask, require_finite_mask},
        },
        prepare::{
            numeric_maps::dots::{CellProgram, CellValue, Expr},
            numeric_phase::matrix_maps::MatrixMap,
        },
    },
};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, Value,
    condcodes::{FloatCC, IntCC},
    types,
};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::{NativeProgramArtifactPlan as Plan, NativeScalarOp};
use std::collections::BTreeMap;

pub(super) struct ColumnDivision {
    pub(super) rows: u64,
    pub(super) matrix: usize,
    pub(super) column: u32,
    pub(super) divisor: u32,
}

impl ColumnDivision {
    pub(super) fn derive(plan: &Plan, source: &MatrixMap) -> Option<Self> {
        let [rows, 1] = source.extents else {
            return None;
        };
        // Bound the straight-line expansion and leave larger ranges to the map.
        if !cfg!(target_arch = "aarch64")
            || !(2..=32).contains(&rows)
            || source.count != rows
            || source.region.rectangle.is_some()
            || source.region.transpose.is_none()
        {
            return None;
        }
        let recipe = CellProgram::derive(plan, &source.region)?;
        let [path] = recipe.paths.as_slice() else {
            return None;
        };
        if !path.predicates.is_empty() || path.values.len() != 3 {
            return None;
        }
        let CellValue::Binary(NativeScalarOp::F64Div, [left, right]) =
            path.values.get(path.result)?
        else {
            return None;
        };
        let (CellValue::Read(read), CellValue::Capture(divisor)) =
            (path.values.get(*left)?, path.values.get(*right)?)
        else {
            return None;
        };
        let operand = path.reads.get(*read)?;
        let [row, column] = operand.indices.as_slice() else {
            return None;
        };
        let (Expr::Coordinate(0), Expr::Capture(column)) = (&row.expr, &column.expr) else {
            return None;
        };
        Some(Self {
            rows,
            matrix: operand.matrix,
            column: *column,
            divisor: *divisor,
        })
    }

    /// The caller supplies an admitted full-height span. The publish callback
    /// writes only unpublished storage or retains a value in compiler SSA.
    pub(super) fn emit_rows(
        &self,
        b: &mut FunctionBuilder<'_>,
        input: Value,
        columns: u64,
        column: Value,
        divisor: Value,
        miss: Block,
        retained_inputs: Option<&[Variable]>,
        mut cell: impl FnMut(&mut FunctionBuilder<'_>, u64, Value, bool),
    ) {
        let step = columns * 8;
        let selected = b.ins().iadd_imm(column, -1);
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, selected, columns as i64);
        require(b, fits, miss);
        let offset = b.ins().imul_imm(selected, 8);
        let input = b.ins().iadd(input, offset);
        if cfg!(target_arch = "aarch64") && columns > 1 && (self.rows - 1) * columns < 4096 {
            b.func.preserve_value_placement(input);
        }
        let flags = MemFlags::new();
        let divisor = b.ins().bitcast(types::F64, flags, divisor);
        let packed_divisor = b.ins().splat(types::F64X2, divisor);
        let read_row = |b: &mut FunctionBuilder<'_>, row: u64| match retained_inputs {
            Some(values) => b.use_var(values[row as usize]),
            None => b.ins().load(types::F64, flags, input, (row * step) as i32),
        };
        let mut invalid = if retained_inputs.is_some() {
            // The checked sum of squares admits finite inputs. A norm at
            // least one cannot overflow a quotient. Below one, the inputs
            // have magnitude below one and the smallest nonzero norm is
            // the square root of the least positive subnormal.
            let zero = b.ins().f64const(0.0);
            let nonzero = b.ins().fcmp(FloatCC::NotEqual, divisor, zero);
            require(b, nonzero, miss);
            None
        } else {
            let zero = b.ins().iconst(types::I64, 0);
            Some(b.ins().splat(types::I64X2, zero))
        };
        for pair in 0..self.rows / 2 {
            let row = pair * 2;
            let at = row * step;
            let values = if columns == 1 && retained_inputs.is_none() {
                b.ins().load(types::F64X2, flags, input, at as i32)
            } else {
                let first = read_row(b, row);
                let second = read_row(b, row + 1);
                let values = b.ins().scalar_to_vector(types::F64X2, first);
                b.ins().insertlane(values, second, 1)
            };
            let value = f64_arithmetic(b, NativeScalarOp::F64Div, values, packed_divisor);
            if let Some(invalid) = &mut invalid {
                let mask = nonfinite_mask(b, value, true);
                *invalid = b.ins().bor(*invalid, mask);
            }
            cell(b, row, value, true);
        }
        if let Some(invalid) = invalid {
            require_finite_mask(b, invalid, true, miss);
        }
        if self.rows % 2 != 0 {
            let last = self.rows - 1;
            let input = read_row(b, last);
            let value = f64_arithmetic(b, NativeScalarOp::F64Div, input, divisor);
            if retained_inputs.is_none() {
                finite(b, value, false, miss);
            }
            cell(b, last, value, false);
        }
    }
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    plan: &Plan,
    source: &MatrixMap,
    admitted: &[AdmittedView],
    captures: &BTreeMap<u32, Value>,
    output: Value,
    miss: Block,
) -> Option<()> {
    let division = ColumnDivision::derive(plan, source)?;
    let view = admitted.iter().find(|view| view.index == division.matrix)?;
    let [_, height, columns] = view.geometry;
    if height != division.rows {
        return None;
    }
    let step = columns.checked_mul(8)?;
    i32::try_from((height - 1).checked_mul(step)?).ok()?;
    let column = *captures.get(&division.column)?;
    let divisor = *captures.get(&division.divisor)?;
    let (input, _, _, _) = view.words();
    division.emit_rows(
        b,
        input,
        columns,
        column,
        divisor,
        miss,
        None,
        |b, row, value, _| {
            b.ins()
                .store(MemFlags::new(), value, output, (row * 8) as i32);
        },
    );
    Some(())
}
