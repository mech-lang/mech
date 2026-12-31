//! Transposed ordered contraction of a matrix as its rank updates are stored.
use super::super::numeric_product_epilogues::{CompactProductCell, require_finite_mask};
use super::{address, outer_updates::Update};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    Block, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};

#[path = "numeric_product_panel_fold.rs"]
mod panel_fold;

#[derive(Clone, Copy)]
struct Band {
    first: Value,
    end: Value,
    resume: Value,
    more: Value,
}

fn panel_packs(updates: usize) -> usize {
    let streams = updates + 1;
    if !cfg!(target_arch = "aarch64") {
        return (12 / streams).max(1);
    }
    // AArch64 exposes 32 vector registers. Leave v8..v15 for long-lived
    // values and the surrounding function. A pair of loads and one product
    // are in flight while each row coefficient and the contraction weight
    // remain live. Each column pack needs all its factors plus one sum.
    // Round down to paired loads and stores when they fit.
    let available = (32usize - 8 - 2 - 1).saturating_sub(streams);
    ((available / streams) & !1).max(1)
}

pub(in crate::native_artifact::program) fn panel_columns(updates: usize) -> u64 {
    (2 * panel_packs(updates)) as u64
}

pub(in crate::native_artifact::program) fn band_height(
    shape: [usize; 2],
    updates: usize,
) -> Option<usize> {
    super::super::numeric_schedule::contraction_band(shape, updates, panel_packs(updates))
}

struct UpdatedColumn<'a> {
    input: Value,
    updated: Value,
    right: Value,
    output: Value,
    rows: usize,
    pitch: i64,
    updates: &'a [Update],
    nonnegative_factors: bool,
    band: Option<Band>,
    stream: bool,
}

impl UpdatedColumn<'_> {
    fn tile(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        packs: usize,
        vector: bool,
        epilogue: &CompactProductCell<'_>,
    ) {
        let flags = MemFlags::new();
        let kind = if vector { types::F64X2 } else { types::F64 };
        let broadcast = |b: &mut FunctionBuilder<'_>, scalar| {
            if vector {
                b.ins().splat(kind, scalar)
            } else {
                scalar
            }
        };
        let zero = b.ins().f64const(0.0);
        let zero = broadcast(b, zero);
        let factors: Vec<Vec<_>> = self
            .updates
            .iter()
            .map(|update| {
                let start = address(b, update.right, column);
                (0..packs)
                    .map(|pack| b.ins().load(kind, flags, start, (pack * 16) as i32))
                    .collect()
            })
            .collect();
        let input = address(b, self.input, column);
        let stored_pitch = if self.stream {
            packs as i64 * if vector { 16 } else { 8 }
        } else {
            self.pitch
        };
        let updated = if self.stream {
            self.updated
        } else {
            address(b, self.updated, column)
        };
        let row = b.create_block();
        let done = b.create_block();
        for _ in 0..3 {
            b.append_block_param(row, types::I64);
        }
        for _ in 0..packs {
            b.append_block_param(row, kind);
            b.append_block_param(done, kind);
        }
        // Never load the output before its first store. Completed partial
        // sums are binary64 values and resume in the original term order.
        let first = if let Some(band) = self.band {
            let resume = b.create_block();
            let start = b.create_block();
            b.ins().brif(band.resume, resume, &[], start, &[]);
            b.switch_to_block(resume);
            let ptr = address(b, self.output, column);
            let mut state: Vec<_> = [input, updated, band.first].map(Into::into).to_vec();
            for pack in 0..packs {
                let sum = b.ins().load(kind, flags, ptr, (pack * 16) as i32);
                state.push(sum.into());
            }
            b.ins().jump(row, &state);
            b.switch_to_block(start);
            band.first
        } else {
            b.ins().iconst(types::I64, 0)
        };
        let state: Vec<_> = [input, updated, first]
            .into_iter()
            .chain(std::iter::repeat_n(zero, packs))
            .map(Into::into)
            .collect();
        b.ins().jump(row, &state);
        b.switch_to_block(row);
        let state = b.block_params(row).to_vec();
        let [input, updated, k] = <[Value; 3]>::try_from(&state[..3]).unwrap();
        let sums = &state[3..];
        let scaled_index = b.ins().ishl_imm(k, 3);
        let indexed = vector && self.nonnegative_factors && cfg!(target_arch = "aarch64");
        if indexed {
            b.func.aarch64_indexed_product_loads = true;
        }
        // The admitted even extent makes both row coefficients readable.
        // Keep their two lanes together, then feed the existing ordered
        // accumulator with the earlier row followed by the later row.
        let rows_per_iteration = if indexed && self.rows.is_multiple_of(2) {
            2
        } else {
            1
        };
        let coefficient_kind = if rows_per_iteration == 2 {
            types::F64X2
        } else {
            types::F64
        };
        let left: Vec<_> = self
            .updates
            .iter()
            .map(|update| {
                let cell = b.ins().iadd(update.left, scaled_index);
                let factor = b.ins().load(coefficient_kind, flags, cell, 0);
                if indexed {
                    b.func.preserve_value_placement(factor);
                }
                factor
            })
            .collect();
        let right = b.ins().iadd(self.right, scaled_index);
        let right = b.ins().load(coefficient_kind, flags, right, 0);
        if indexed {
            b.func.preserve_value_placement(right);
        }
        let row_factor = |b: &mut FunctionBuilder<'_>, value, lane| {
            let scalar = if rows_per_iteration == 2 {
                b.ins().extractlane(value, lane as u8)
            } else {
                value
            };
            broadcast(b, scalar)
        };
        let seed = (!self.nonnegative_factors).then_some(zero);
        let mut next_sums = sums.to_vec();
        for lane in 0..rows_per_iteration {
            let left: Vec<_> = left
                .iter()
                .map(|&value| row_factor(b, value, lane))
                .collect();
            let right = row_factor(b, right, lane);
            let offset = (lane * self.pitch as usize) as i32;
            let store_start = (lane * stored_pitch as usize) as i32;
            let sums = &next_sums;
            let transform = |b: &mut FunctionBuilder<'_>, mut value, pack| {
                for (update, (left, factors)) in self.updates.iter().zip(left.iter().zip(&factors))
                {
                    // The factor guard excludes NaNs and negative signs. The
                    // multiply can place the scalar on the indexed right operand
                    // while the update retains its original operand order.
                    let (left, right) = if indexed {
                        (factors[pack], *left)
                    } else {
                        (*left, factors[pack])
                    };
                    value = update.apply(b, value, left, right, seed);
                }
                value
            };
            let accumulate = |b: &mut FunctionBuilder<'_>, value, sum| {
                let term = f64_arithmetic(b, F64Mul, value, right);
                let next = f64_arithmetic(b, F64Add, sum, term);
                b.func.preserve_value_placement(next);
                next
            };
            let mut completed = Vec::with_capacity(packs);
            let paired = if vector { packs / 2 } else { 0 };
            for group in 0..paired {
                let offset = offset + (group * 32) as i32;
                let (first, second) = b.ins().load_f64x2_pair(kind, flags, input, offset);
                let first = transform(b, first, group * 2);
                let second = transform(b, second, group * 2 + 1);
                b.ins().store_f64x2_pair(
                    flags,
                    first,
                    second,
                    updated,
                    store_start + (group * 32) as i32,
                );
                completed.push(accumulate(b, first, sums[group * 2]));
                completed.push(accumulate(b, second, sums[group * 2 + 1]));
            }
            for (pack, &sum) in sums.iter().enumerate().skip(paired * 2) {
                let offset = offset + (pack * 16) as i32;
                let base = b.ins().load(kind, flags, input, offset);
                let value = transform(b, base, pack);
                b.ins()
                    .store(flags, value, updated, store_start + (pack * 16) as i32);
                completed.push(accumulate(b, value, sum));
            }
            next_sums = completed;
        }
        let rows_per_iteration = rows_per_iteration as i64;
        let k = b.ins().iadd_imm(k, rows_per_iteration);
        let input = b.ins().iadd_imm(input, self.pitch * rows_per_iteration);
        let updated = b.ins().iadd_imm(updated, stored_pitch * rows_per_iteration);
        let more = if let Some(band) = self.band {
            b.ins().icmp(IntCC::UnsignedLessThan, k, band.end)
        } else {
            b.ins()
                .icmp_imm(IntCC::UnsignedLessThan, k, self.rows as i64)
        };
        let next: Vec<_> = [input, updated, k]
            .into_iter()
            .chain(next_sums.iter().copied())
            .map(Into::into)
            .collect();
        let sums: Vec<_> = next_sums.into_iter().map(Into::into).collect();
        b.ins().brif(more, row, &next, done, &sums);
        b.switch_to_block(done);

        let sums = b.block_params(done).to_vec();
        if self.stream {
            debug_assert!(self.band.is_none());
            let weights: Vec<_> = sums
                .into_iter()
                .enumerate()
                .map(|(pack, sum)| {
                    let index = b.ins().iadd_imm(column, (pack * 2) as i64);
                    epilogue.apply_products(b, &[sum], index, vector)
                })
                .collect();
            panel_fold::accumulate(b, self.updated, self.output, self.rows, &weights, vector);
            return;
        }
        let destination = address(b, self.output, column);
        let join = self.band.map(|band| {
            let save = b.create_block();
            let finish = b.create_block();
            let join = b.create_block();
            b.ins().brif(band.more, save, &[], finish, &[]);
            b.switch_to_block(save);
            for (pack, &sum) in sums.iter().enumerate() {
                b.ins().store(flags, sum, destination, (pack * 16) as i32);
            }
            b.ins().jump(join, &[]);
            b.switch_to_block(finish);
            join
        });
        for (pack, sum) in sums.into_iter().enumerate() {
            let index = b.ins().iadd_imm(column, (pack * 2) as i64);
            let value = epilogue.apply_products(b, &[sum], index, vector);
            b.ins().store(flags, value, destination, (pack * 16) as i32);
        }
        if let Some(join) = join {
            b.ins().jump(join, &[]);
            b.switch_to_block(join);
        }
    }
}

/// Each admitted column accumulates the freshly updated cells in row order.
/// The same rounded cells remain available to the following forward product.
pub(in crate::native_artifact::program) fn emit(
    b: &mut FunctionBuilder<'_>,
    [input, updated, right, output]: [Value; 4],
    [rows, columns]: [usize; 2],
    updates: &[Update],
    nonnegative_factors: bool,
    epilogue: &CompactProductCell<'_>,
    consumer: Option<&CompactProductCell<'_>>,
) {
    // A long column scan can evict the adjacent source and destination
    // lines before the next panel consumes them. Traverse one band across
    // the matrix at a time, reusing the already private contraction output.
    let pitch = (columns * 8) as i64;
    let height = if consumer.is_some() {
        panel_fold::finish_rows(b, output, rows, None);
        None
    } else {
        band_height([rows, columns], updates.len())
    };
    let band = height.map(|height| {
        let header = b.create_block();
        let first = b.append_block_param(header, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        let extent = b.ins().iconst(types::I64, rows as i64);
        b.ins().jump(header, &[zero.into()]);
        b.switch_to_block(header);
        let next = b.ins().iadd_imm(first, height as i64);
        let end = b.ins().umin(next, extent);
        let resume = b.ins().icmp_imm(IntCC::NotEqual, first, 0);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, end, extent);
        (
            header,
            Band {
                first,
                end,
                resume,
                more,
            },
        )
    });
    let (input, updated) = if let Some((_, band)) = band {
        let skip = b.ins().imul_imm(band.first, pitch);
        (b.ins().iadd(input, skip), b.ins().iadd(updated, skip))
    } else {
        (input, updated)
    };
    let kernel = UpdatedColumn {
        input,
        updated,
        right,
        output,
        rows,
        pitch,
        updates,
        nonnegative_factors,
        band: band.map(|(_, span)| span),
        stream: consumer.is_some(),
    };
    let packs_per_tile = panel_packs(updates.len());
    let pairs = columns / 2;
    let full = pairs / packs_per_tile;
    if full > 0 {
        let head = b.create_block();
        let done = b.create_block();
        let column = b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(head, &[zero.into()]);
        b.switch_to_block(head);
        kernel.tile(b, column, packs_per_tile, true, epilogue);
        let next = b.ins().iadd_imm(column, (packs_per_tile * 2) as i64);
        let more = b.ins().icmp_imm(
            IntCC::UnsignedLessThan,
            next,
            (full * packs_per_tile * 2) as i64,
        );
        b.ins().brif(more, head, &[next.into()], done, &[]);
        b.switch_to_block(done);
    }
    let last = pairs % packs_per_tile;
    if last != 0 {
        let column = b
            .ins()
            .iconst(types::I64, (full * packs_per_tile * 2) as i64);
        kernel.tile(b, column, last, true, epilogue);
    }
    if columns % 2 != 0 {
        let column = b.ins().iconst(types::I64, (columns - 1) as i64);
        kernel.tile(b, column, 1, false, epilogue);
    }
    if let Some((header, band)) = band {
        let done = b.create_block();
        b.ins()
            .brif(band.more, header, &[band.end.into()], done, &[]);
        b.switch_to_block(done);
    }
    if let Some(consumer) = consumer {
        panel_fold::finish_rows(b, output, rows, Some(consumer));
    }
}

/// A product of nonnegative finite factors cannot produce negative zero.
/// The high half of each binary64 contains its sign and exponent.
/// Keep an unsigned maximum per 32-bit lane and check the two high
/// halves once against the encoding of positive infinity.
pub(in crate::native_artifact::program) fn guard_nonnegative_factors(
    b: &mut FunctionBuilder<'_>,
    [rows, columns]: [usize; 2],
    updates: &[Update],
    ordinary: Block,
) {
    let flags = MemFlags::new();
    let halves = flags.with_endianness(Endianness::Little);
    let zero = b.ins().iconst(types::I64, 0);
    let empty = b.ins().iconst(types::I32, 0);
    let mut combined = b.ins().splat(types::I32X4, empty);
    for (count, left) in [(rows, true), (columns, false)] {
        let pointers = updates
            .iter()
            .map(|update| if left { update.left } else { update.right });
        let packed = (count / 4 * 4) as i64;
        if packed != 0 {
            let head = b.create_block();
            let done = b.create_block();
            let index = b.append_block_param(head, types::I64);
            let prior = b.append_block_param(head, types::I32X4);
            let result = b.append_block_param(done, types::I32X4);
            b.ins().jump(head, &[zero.into(), combined.into()]);
            b.switch_to_block(head);
            let mut bits = prior;
            for pointer in pointers.clone() {
                let at = address(b, pointer, index);
                let (low, high) = b.ins().load_f64x2_pair(types::F64X2, flags, at, 0);
                let low = b.ins().bitcast(types::I32X4, halves, low);
                let high = b.ins().bitcast(types::I32X4, halves, high);
                let pair = b.ins().umax(low, high);
                bits = b.ins().umax(bits, pair);
            }
            let next = b.ins().iadd_imm(index, 4);
            let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, packed);
            b.ins().brif(
                more,
                head,
                &[next.into(), bits.into()],
                done,
                &[bits.into()],
            );
            b.switch_to_block(done);
            combined = result;
        }
        for at in packed..count as i64 {
            for pointer in pointers.clone() {
                let bits = b.ins().load(types::I64, flags, pointer, (at * 8) as i32);
                let lane = b.ins().scalar_to_vector(types::I64X2, bits);
                let halves = b.ins().bitcast(types::I32X4, halves, lane);
                combined = b.ins().umax(combined, halves);
            }
        }
    }
    let combined = b.ins().bitcast(types::I64X2, halves, combined);
    let high = b.ins().ushr_imm(combined, 32);
    let infinity = b
        .ins()
        .iconst(types::I64, (f64::INFINITY.to_bits() >> 32) as i64);
    let limit = b.ins().splat(types::I64X2, infinity);
    let invalid = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, high, limit);
    require_finite_mask(b, invalid, true, ordinary);
}
