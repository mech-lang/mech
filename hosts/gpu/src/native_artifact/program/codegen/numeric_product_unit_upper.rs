//! Ordered products of a source-proved unit upper triangle.
use super::super::numeric_product_epilogues::{nonfinite_mask, require_finite_mask};
use super::{MAX_PAIRED_COLUMNS, Stream, address, numeric_dot_core};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};

/// Skipping +0 coefficients requires finite right values. This scan precedes
/// allocation and uses only the proved current span.
pub(in crate::native_artifact::program) fn guard_right(
    b: &mut FunctionBuilder<'_>,
    right: Value,
    count: Value,
    ordinary: Block,
) {
    let zero = b.ins().iconst(types::I64, 0);
    let clear = b.ins().splat(types::I64X2, zero);
    let limit = b.ins().band_imm(count, -8);
    let vectors = b.create_block();
    let tail = b.create_block();
    let remainder = b.create_block();
    let done = b.create_block();
    for block in [vectors, tail] {
        b.append_block_param(block, types::I64);
        b.append_block_param(block, types::I64X2);
    }
    b.append_block_param(remainder, types::I64);
    b.ins().brif(
        limit,
        vectors,
        &[zero.into(), clear.into()],
        tail,
        &[zero.into(), clear.into()],
    );
    b.switch_to_block(vectors);
    let [index, mut invalid] = <[Value; 2]>::try_from(b.block_params(vectors)).unwrap();
    let from = address(b, right, index);
    let flags = MemFlags::new();
    for offset in [0, 32] {
        let (low, high) = b.ins().load_f64x2_pair(types::F64X2, flags, from, offset);
        for value in [low, high] {
            let mask = nonfinite_mask(b, value, true);
            invalid = b.ins().bor(invalid, mask);
        }
    }
    let next = b.ins().iadd_imm(index, 8);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, limit);
    let carried = [next.into(), invalid.into()];
    b.ins().brif(more, vectors, &carried, tail, &carried);

    b.switch_to_block(tail);
    let [index, invalid] = <[Value; 2]>::try_from(b.block_params(tail)).unwrap();
    require_finite_mask(b, invalid, true, ordinary);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, count);
    b.ins().brif(more, remainder, &[index.into()], done, &[]);
    b.switch_to_block(remainder);
    let at = b.block_params(remainder)[0];
    let from = address(b, right, at);
    let value = b.ins().load(types::F64, flags, from, 0);
    let invalid = nonfinite_mask(b, value, false);
    require_finite_mask(b, invalid, false, ordinary);
    let next = b.ins().iadd_imm(at, 1);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, count);
    b.ins().brif(more, remainder, &[next.into()], done, &[]);
    b.switch_to_block(done);
}

struct PairedRow {
    second_diagonal: Value,
    second_output: Value,
    first_off_diagonal: Value,
    coefficient_pitch: Value,
}

struct Row {
    pair: Option<PairedRow>,
    coefficients: Stream,
    diagonal: Value,
    lower_right: Value,
    right_pitch: Value,
    output: Value,
    terms: Value,
    scale: Value,
    packed_scale: Value,
    scalar_first: bool,
    cancelled: Option<Block>,
}

impl Row {
    fn tile(&self, b: &mut FunctionBuilder<'_>, column: Value, packs: usize, vector: bool) {
        let flags = MemFlags::new();
        let kind = if vector { types::F64X2 } else { types::F64 };
        let one = b.ins().f64const(1.0);
        let zero = b.ins().f64const(0.0);
        let (one, zero, scale) = if vector {
            (
                b.ins().splat(kind, one),
                b.ins().splat(kind, zero),
                self.packed_scale,
            )
        } else {
            (one, zero, self.scale)
        };
        let diagonal = address(b, self.diagonal, column);
        let shared = self.pair.as_ref().map(|pair| {
            let mut coefficient = b.ins().load(types::F64, flags, pair.first_off_diagonal, 0);
            if vector {
                coefficient = b.ins().splat(kind, coefficient);
            }
            let next_diagonal = address(b, pair.second_diagonal, column);
            (coefficient, next_diagonal)
        });
        let height = 1 + usize::from(shared.is_some());
        let mut seed = Vec::with_capacity(height * packs);
        for pack in 0..packs {
            let offset = (16 * pack) as i32;
            let rhs = b.ins().load(kind, flags, diagonal, offset);
            // The source +0 identity survives its preceding zero terms.
            let term = f64_arithmetic(b, F64Mul, one, rhs);
            let first = f64_arithmetic(b, F64Add, zero, term);
            if let Some((coefficient, next_diagonal)) = shared {
                let rhs = b.ins().load(kind, flags, next_diagonal, offset);
                let first_term = f64_arithmetic(b, F64Mul, coefficient, rhs);
                let second_term = f64_arithmetic(b, F64Mul, one, rhs);
                seed.push(f64_arithmetic(b, F64Add, first, first_term));
                seed.push(f64_arithmetic(b, F64Add, zero, second_term));
            } else {
                seed.push(first);
            }
        }
        let right = Stream {
            pointer: address(b, self.lower_right, column),
            step: self.right_pitch,
            vector,
        };
        let pitch = self
            .pair
            .as_ref()
            .map_or(self.coefficients.step, |pair| pair.coefficient_pitch);
        let sums = numeric_dot_core::emit_register_tile_from(
            b,
            self.coefficients,
            pitch,
            height,
            right,
            self.terms,
            &seed,
        );
        if let Some(cancelled) = self.cancelled {
            let mut invalid = nonfinite_mask(b, sums[0], vector);
            for &sum in &sums[1..] {
                let bad = nonfinite_mask(b, sum, vector);
                invalid = b.ins().bor(invalid, bad);
            }
            require_finite_mask(b, invalid, vector, cancelled);
        }
        let first = address(b, self.output, column);
        let second = self
            .pair
            .as_ref()
            .map_or(first, |pair| address(b, pair.second_output, column));
        for (pack, group) in sums.chunks_exact(height).enumerate() {
            for (&sum, output) in group.iter().zip([first, second]) {
                let (lhs, rhs) = if self.scalar_first {
                    (scale, sum)
                } else {
                    (sum, scale)
                };
                let value = f64_arithmetic(b, F64Mul, lhs, rhs);
                b.ins().store(flags, value, output, (16 * pack) as i32);
            }
        }
    }

    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        columns: Value,
        fixed_columns: Option<usize>,
        zero: Value,
    ) {
        if let Some(columns) = fixed_columns {
            let pairs = columns / 2;
            let tile = if self.pair.is_some() && columns > MAX_PAIRED_COLUMNS as usize {
                pairs.div_ceil(2)
            } else {
                pairs
            };
            for first in (0..pairs).step_by(tile) {
                let column = b.ins().iconst(types::I64, first as i64 * 2);
                self.tile(b, column, tile.min(pairs - first), true);
            }
            if columns % 2 != 0 {
                let last = b.ins().iconst(types::I64, columns as i64 - 1);
                self.tile(b, last, 1, false);
            }
        } else {
            self.dynamic(b, columns, zero);
        }
    }

    fn dynamic(&self, b: &mut FunctionBuilder<'_>, columns: Value, zero: Value) {
        let columns_head = b.create_block();
        let columns_more = b.create_block();
        let next_row = b.create_block();
        let col = b.append_block_param(columns_head, types::I64);
        b.ins().jump(columns_head, &[zero.into()]);
        b.switch_to_block(columns_head);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, col, columns);
        b.ins().brif(more, columns_more, &[], next_row, &[]);
        b.switch_to_block(columns_more);
        let left = b.ins().isub(columns, col);
        for width in [8, 4, 2] {
            let tile = b.create_block();
            let tail = b.create_block();
            let fits = b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, left, width);
            b.ins().brif(fits, tile, &[], tail, &[]);
            b.switch_to_block(tile);
            self.tile(b, col, (width / 2) as usize, true);
            let next = b.ins().iadd_imm(col, width);
            b.ins().jump(columns_head, &[next.into()]);
            b.switch_to_block(tail);
        }
        self.tile(b, col, 1, false);
        let next = b.ins().iadd_imm(col, 1);
        b.ins().jump(columns_head, &[next.into()]);
        b.switch_to_block(next_row);
    }
}

fn emit_rows(
    b: &mut FunctionBuilder<'_>,
    [left, right, output, rows, columns, scale_bits]: [Value; 6],
    transposed: bool,
    scalar_first: bool,
    fixed_columns: Option<usize>,
    skip_first: bool,
    done: Block,
) {
    let left_pitch = b.ins().ishl_imm(rows, 3);
    let right_pitch = b.ins().ishl_imm(columns, 3);
    let diagonal_step = b.ins().iadd_imm(left_pitch, 8);
    let stride = if transposed {
        left_pitch
    } else {
        b.ins().iconst(types::I64, 8)
    };
    let zero = b.ins().iconst(types::I64, 0);
    let scale = b.ins().bitcast(types::F64, MemFlags::new(), scale_bits);
    let packed_scale = b.ins().splat(types::F64X2, scale);
    let head = b.create_block();
    for _ in 0..4 {
        b.append_block_param(head, types::I64);
    }
    let [left, right, output, rows] = if skip_first {
        [
            b.ins().iadd(left, diagonal_step),
            b.ins().iadd(right, right_pitch),
            b.ins().iadd(output, right_pitch),
            b.ins().iadd_imm(rows, -1),
        ]
    } else {
        [left, right, output, rows]
    };
    let start = [left, right, output, rows].map(Into::into);
    b.ins().brif(rows, head, &start, done, &[]);
    b.switch_to_block(head);
    let [left, right, output, remaining] = <[Value; 4]>::try_from(b.block_params(head)).unwrap();
    let left_after_diagonal = b.ins().iadd(left, stride);
    let right_after_diagonal = b.ins().iadd(right, right_pitch);
    let paired = b.create_block();
    let single = b.create_block();
    let enough = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    b.ins().brif(enough, paired, &[], single, &[]);

    b.switch_to_block(paired);
    let left_after_pair = b.ins().iadd(left_after_diagonal, stride);
    let right_after_pair = b.ins().iadd(right_after_diagonal, right_pitch);
    let second_output = b.ins().iadd(output, right_pitch);
    let coefficient_pitch = if transposed {
        b.ins().iconst(types::I64, 8)
    } else {
        left_pitch
    };
    let terms = b.ins().iadd_imm(remaining, -2);
    let row = Row {
        pair: Some(PairedRow {
            second_diagonal: right_after_diagonal,
            second_output,
            first_off_diagonal: left_after_diagonal,
            coefficient_pitch,
        }),
        coefficients: Stream {
            pointer: left_after_pair,
            step: stride,
            vector: false,
        },
        diagonal: right,
        lower_right: right_after_pair,
        right_pitch,
        output,
        terms,
        scale,
        packed_scale,
        scalar_first,
        cancelled: None,
    };
    row.emit(b, columns, fixed_columns, zero);
    let two_diagonals = b.ins().ishl_imm(diagonal_step, 1);
    let next_left = b.ins().iadd(left, two_diagonals);
    let next_output = b.ins().iadd(second_output, right_pitch);
    let next = [next_left, right_after_pair, next_output, terms].map(Into::into);
    b.ins().brif(terms, head, &next, done, &[]);

    b.switch_to_block(single);
    let row = Row {
        pair: None,
        coefficients: Stream {
            pointer: left_after_diagonal,
            step: stride,
            vector: false,
        },
        diagonal: right,
        lower_right: right_after_diagonal,
        right_pitch,
        output,
        terms: zero,
        scale,
        packed_scale,
        scalar_first,
        cancelled: None,
    };
    row.emit(b, columns, fixed_columns, zero);
    b.ins().jump(done, &[]);
}

pub(in crate::native_artifact::program) fn fits_full_width(columns: usize) -> bool {
    (2..=numeric_dot_core::MAX_FULL_ROW_PAIRS * 2 + 1).contains(&columns)
}

/// A finite unscaled first row proves the right operand finite. Every right
/// cell participates in exactly one of these ordered dots. A nonfinite
/// operand gives a nonfinite term and subsequent additions cannot make it
/// finite. Store checked results directly into the still-private output.
fn emit_first(
    b: &mut FunctionBuilder<'_>,
    [left, right, output, rows, columns, scale_bits]: [Value; 6],
    transposed: bool,
    scalar_first: bool,
    width: usize,
    cancelled: Block,
) {
    let right_pitch = b.ins().ishl_imm(columns, 3);
    let stride = if transposed {
        b.ins().ishl_imm(rows, 3)
    } else {
        b.ins().iconst(types::I64, 8)
    };
    let coefficients = b.ins().iadd(left, stride);
    let lower_right = b.ins().iadd(right, right_pitch);
    let terms = b.ins().iadd_imm(rows, -1);
    let zero = b.ins().iconst(types::I64, 0);
    let scale = b.ins().bitcast(types::F64, MemFlags::new(), scale_bits);
    let packed_scale = b.ins().splat(types::F64X2, scale);
    let row = Row {
        pair: None,
        coefficients: Stream {
            pointer: coefficients,
            step: stride,
            vector: false,
        },
        diagonal: right,
        lower_right,
        right_pitch,
        output,
        terms,
        scale,
        packed_scale,
        scalar_first,
        cancelled: Some(cancelled),
    };
    row.emit(b, columns, Some(width), zero);
}

pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    mut arguments: [Value; 6],
    transposed: bool,
    scalar_first: bool,
    fixed_columns: Option<usize>,
    done: Block,
    cancelled: Block,
) {
    if let Some(width) = fixed_columns {
        arguments[4] = b.ins().iconst(types::I64, width as i64);
        emit_first(b, arguments, transposed, scalar_first, width, cancelled);
    }
    emit_rows(
        b,
        arguments,
        transposed,
        scalar_first,
        fixed_columns,
        fixed_columns.is_some(),
        done,
    );
}
