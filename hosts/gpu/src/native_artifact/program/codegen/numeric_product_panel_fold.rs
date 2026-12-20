//! Consume a private row-major strip before the next strip overwrites it.
//! Two lanes hold independent rows. Terms still enter each sum from left
//! to right, including the additions to the initial positive zeros.
use super::super::PRODUCT_TILE_ROWS;
use super::{CompactProductCell, address};
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::program::codegen::numeric_product_epilogues::shared_matvec::split_product_lanes;
use cranelift_codegen::ir::{Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};

/// Emit only reached pair groups. An odd row, if present, stays scalar.
fn groups(
    b: &mut FunctionBuilder<'_>,
    rows: usize,
    mut visit: impl FnMut(&mut FunctionBuilder<'_>, Value, usize),
) {
    let full = rows / PRODUCT_TILE_ROWS * PRODUCT_TILE_ROWS;
    if full != 0 {
        let head = b.create_block();
        let done = b.create_block();
        let row = b.append_block_param(head, types::I64);
        let first = b.ins().iconst(types::I64, 0);
        b.ins().jump(head, &[first.into()]);
        b.switch_to_block(head);
        visit(b, row, PRODUCT_TILE_ROWS);
        let next = b.ins().iadd_imm(row, PRODUCT_TILE_ROWS as i64);
        let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, full as i64);
        b.ins().brif(more, head, &[next.into()], done, &[]);
        b.switch_to_block(done);
    }
    for row in (full..rows).step_by(2) {
        let at = b.ins().iconst(types::I64, row as i64);
        visit(b, at, (rows - row).min(2));
    }
}

/// The output is private for the entire chain. Initialize it before the
/// first strip and apply the consumer expression once after the final one.
pub(super) fn finish_rows(
    b: &mut FunctionBuilder<'_>,
    output: Value,
    rows: usize,
    epilogue: Option<&CompactProductCell<'_>>,
) {
    let flags = MemFlags::new();
    groups(b, rows, |b, row, count| {
        let vector = count > 1;
        let kind = if vector { types::F64X2 } else { types::F64 };
        for offset in (0..count).step_by(2) {
            let index = b.ins().iadd_imm(row, offset as i64);
            let ptr = address(b, output, index);
            let value = if let Some(cell) = epilogue {
                let sum = b.ins().load(kind, flags, ptr, 0);
                cell.apply_products(b, &[sum], index, vector)
            } else {
                let zero = b.ins().f64const(0.0);
                if vector {
                    b.ins().splat(kind, zero)
                } else {
                    zero
                }
            };
            b.ins().store(flags, value, ptr, 0);
        }
    });
}

pub(super) fn accumulate(
    b: &mut FunctionBuilder<'_>,
    matrix: Value,
    output: Value,
    rows: usize,
    weights: &[Value],
    vector: bool,
) {
    let flags = MemFlags::new();
    let little = flags.with_endianness(Endianness::Little);
    let masks = split_product_lanes(b);
    let pitch = weights.len() * if vector { 16 } else { 8 };
    groups(b, rows, |b, row, count| {
        let destination = address(b, output, row);
        let offset = b.ins().imul_imm(row, pitch as i64);
        let base = b.ins().iadd(matrix, offset);
        // The row base feeds every pack. Keep the entire displacement on
        // the load instead of rematerializing a base for each row and lane.
        b.func.preserve_value_placement(base);
        let paired = count > 1;
        let kind = if paired { types::F64X2 } else { types::F64 };
        let mut sums: Vec<_> = (0..count)
            .step_by(2)
            .map(|lane| b.ins().load(kind, flags, destination, (8 * lane) as i32))
            .collect();
        // Two adjacent column packs of a private row can share one load
        // instruction. Consume them in order before advancing to the next
        // pair of rows. A short final pack never reads beyond the strip.
        for (group, weights) in weights.chunks(2).enumerate() {
            for (pair, sum) in sums.iter_mut().enumerate() {
                let offset = (pair * 2 * pitch + group * 32) as i32;
                if vector {
                    let load = |b: &mut FunctionBuilder<'_>, at| {
                        if weights.len() == 2 {
                            let (a, c) = b.ins().load_f64x2_pair(types::F64X2, flags, base, at);
                            [Some(a), Some(c)]
                        } else {
                            [Some(b.ins().load(types::F64X2, flags, base, at)), None]
                        }
                    };
                    let first = load(b, offset);
                    let second = paired.then(|| load(b, offset + pitch as i32));
                    for (i, &weight) in weights.iter().enumerate() {
                        let left = f64_arithmetic(b, F64Mul, first[i].unwrap(), weight);
                        if let Some(second) = second {
                            let right = f64_arithmetic(b, F64Mul, second[i].unwrap(), weight);
                            let a = b.ins().bitcast(types::I8X16, little, left);
                            let c = b.ins().bitcast(types::I8X16, little, right);
                            for mask in masks {
                                let lanes = b.ins().shuffle(a, c, mask);
                                let term = b.ins().bitcast(types::F64X2, little, lanes);
                                *sum = f64_arithmetic(b, F64Add, *sum, term);
                            }
                            b.func.preserve_value_placement(*sum);
                        } else {
                            for lane in 0..2 {
                                let term = b.ins().extractlane(left, lane);
                                *sum = f64_arithmetic(b, F64Add, *sum, term);
                            }
                        }
                    }
                } else {
                    // The single terminal column is contiguous across rows.
                    debug_assert_eq!(weights.len(), 1);
                    let weight = weights[0];
                    let cell = b.ins().load(kind, flags, base, offset);
                    let w = if paired {
                        b.ins().splat(kind, weight)
                    } else {
                        weight
                    };
                    let term = f64_arithmetic(b, F64Mul, cell, w);
                    *sum = f64_arithmetic(b, F64Add, *sum, term);
                }
            }
        }
        for (pair, sum) in sums.into_iter().enumerate() {
            b.ins().store(flags, sum, destination, (pair * 16) as i32);
        }
    });
}
