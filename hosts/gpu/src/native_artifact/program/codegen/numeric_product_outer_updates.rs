//! One pass over an exact matrix and a sequence of single-term products.
use super::super::numeric_binary::{address, flat_cells};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;

pub(in crate::native_artifact::program) struct Update {
    pub left: Value,
    pub right: Value,
    pub operation: NativeScalarOp,
    pub product_first: bool,
}

impl Update {
    pub(super) fn apply(
        &self,
        b: &mut FunctionBuilder<'_>,
        current: Value,
        left: Value,
        right: Value,
        zero: Option<Value>,
    ) -> Value {
        let term = b.ins().fmul(left, right);
        let product = zero.map_or(term, |seed| b.ins().fadd(seed, term));
        let (left, right) = if self.product_first {
            (product, current)
        } else {
            (current, product)
        };
        f64_arithmetic(b, self.operation, left, right)
    }
}

/// Bound the unrolled body by the number of arithmetic and memory operations
/// issued across two packs. The ordinary row loop handles larger widths.
pub(in crate::native_artifact::program) fn fits_unrolled_row(
    columns: usize,
    updates: usize,
) -> bool {
    columns > 0 && columns.div_ceil(4) <= 192 / (updates * 7 + 2)
}

pub(in crate::native_artifact::program) fn emit_fixed_rows(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    updates: &[Update],
    output: Value,
    rows: Value,
    columns: usize,
    done: Block,
) {
    let row = b.create_block();
    for _ in 0..3 {
        b.append_block_param(row, types::I64);
    }
    let first_row = b.ins().iconst(types::I64, 0);
    let zero = b.ins().f64const(0.0);
    let zero_pair = b.ins().splat(types::F64X2, zero);
    b.ins().brif(
        rows,
        row,
        &[input, output, first_row].map(Into::into),
        done,
        &[],
    );
    b.switch_to_block(row);
    let [base, destination, index] = <[Value; 3]>::try_from(b.block_params(row)).unwrap();
    let flags = MemFlags::new();
    let factors: Vec<_> = updates
        .iter()
        .map(|update| {
            let at = address(b, update.left, index);
            let factor = b.ins().load(types::F64, flags, at, 0);
            let pair = b.ins().splat(types::F64X2, factor);
            (factor, pair)
        })
        .collect();

    let paired = columns / 4;
    for group in 0..paired {
        let offset = (group * 32) as i32;
        let (first, second) = b.ins().load_f64x2_pair(types::F64X2, flags, base, offset);
        let mut values = [first, second];
        for (update, &(_, left)) in updates.iter().zip(&factors) {
            let (first, second) =
                b.ins()
                    .load_f64x2_pair(types::F64X2, flags, update.right, offset);
            values[0] = update.apply(b, values[0], left, first, Some(zero_pair));
            values[1] = update.apply(b, values[1], left, second, Some(zero_pair));
        }
        b.ins()
            .store_f64x2_pair(flags, values[0], values[1], destination, offset);
    }
    let mut column = paired * 4;
    for (width, kind, initial) in [(2, types::F64X2, zero_pair), (1, types::F64, zero)] {
        if columns - column >= width {
            let offset = (column * 8) as i32;
            let mut value = b.ins().load(kind, flags, base, offset);
            for (update, &(scalar, pair)) in updates.iter().zip(&factors) {
                let left = if width == 2 { pair } else { scalar };
                let right = b.ins().load(kind, flags, update.right, offset);
                value = update.apply(b, value, left, right, Some(initial));
            }
            b.ins().store(flags, value, destination, offset);
            column += width;
        }
    }
    let next = b.ins().iadd_imm(index, 1);
    let pitch = (columns * 8) as i64;
    let base = b.ins().iadd_imm(base, pitch);
    let destination = b.ins().iadd_imm(destination, pitch);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, rows);
    b.ins().brif(
        more,
        row,
        &[base, destination, next].map(Into::into),
        done,
        &[],
    );
}

pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    updates: &[Update],
    output: Value,
    [rows, columns]: [Value; 2],
    done: Block,
) {
    let row = b.create_block();
    let next = b.create_block();
    for _ in 0..3 {
        b.append_block_param(row, types::I64);
    }
    let zero_row = b.ins().iconst(types::I64, 0);
    let zero = b.ins().f64const(0.0);
    let zero_pair = b.ins().splat(types::F64X2, zero);
    let pitch = b.ins().ishl_imm(columns, 3);
    let has_rows = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
    let has_columns = b.ins().icmp_imm(IntCC::NotEqual, columns, 0);
    let nonempty = b.ins().band(has_rows, has_columns);
    b.ins().brif(
        nonempty,
        row,
        &[input, output, zero_row].map(Into::into),
        done,
        &[],
    );
    b.switch_to_block(row);
    let [base, destination, index] = <[Value; 3]>::try_from(b.block_params(row)).unwrap();
    let factors: Vec<_> = updates
        .iter()
        .map(|update| {
            let at = address(b, update.left, index);
            let factor = b.ins().load(types::F64, MemFlags::new(), at, 0);
            let pair = b.ins().splat(types::F64X2, factor);
            (factor, pair)
        })
        .collect();
    flat_cells(b, destination, columns, next, |b, column, vector| {
        let (kind, initial) = if vector {
            (types::F64X2, zero_pair)
        } else {
            (types::F64, zero)
        };
        let at = address(b, base, column);
        let initial_matrix = b.ins().load(kind, MemFlags::new(), at, 0);
        updates
            .iter()
            .zip(&factors)
            .fold(initial_matrix, |current, (update, &(scalar, pair))| {
                let left = if vector { pair } else { scalar };
                let at = address(b, update.right, column);
                let right = b.ins().load(kind, MemFlags::new(), at, 0);
                update.apply(b, current, left, right, Some(initial))
            })
    });
    b.switch_to_block(next);
    let advanced = b.ins().iadd_imm(index, 1);
    let base = b.ins().iadd(base, pitch);
    let destination = b.ins().iadd(destination, pitch);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, advanced, rows);
    b.ins().brif(
        more,
        row,
        &[base, destination, advanced].map(Into::into),
        done,
        &[],
    );
}
