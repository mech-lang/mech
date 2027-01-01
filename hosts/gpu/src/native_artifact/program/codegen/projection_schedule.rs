//! Keep each ordered column reduction live through its private consumers.
use super::numeric_dot_core::{self, Stream};
use super::numeric_product_epilogues::{finite, nonfinite_mask, require_finite_mask};
use super::numeric_transaction::LoopBound;
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::program::prepare::numeric_phase::pointwise::Pointwise;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};
use std::collections::BTreeSet;

/// The enclosing adapter validates the one-based row and the optional
/// scalar store at the column immediately preceding the active interval.
pub(super) struct RowDestination {
    pub base: Value,
    pub row: Value,
    pub diagonal: Option<Value>,
}

/// All pointers have passed the phase's current-owner, fixed extent and
/// disjointness checks. Destinations retain all cells outside their masks.
/// The caller owns transactional rollback and all source charges.
pub(super) struct AdmittedProjection<'a> {
    pub update: Option<&'a Pointwise<3>>,
    pub q: Value,
    pub a: Value,
    /// Separate private destination when the compact caller defers publication.
    pub a_output: Option<Value>,
    pub stores: Vec<RowDestination>,
    /// Zero-based start of the reduced columns. Zero selects the full width.
    pub pivot: Value,
    pub rows: u64,
    pub columns: u64,
    pub q_is_left_operand: bool,
}

/// Check a staged result bank before its owner can be published. The caller
/// has proved that all cells are initialized and that any deferred exceptional
/// cell persists until this boundary.
pub(super) fn require_finite_bank(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    elements: u64,
    miss: Block,
) {
    let pairs = elements / 2;
    if pairs != 0 {
        let body = b.create_block();
        let done = b.create_block();
        b.append_block_param(body, types::I64);
        b.append_block_param(body, types::I64);
        let count = b.ins().iconst(types::I64, pairs as i64);
        b.ins().jump(body, &[base.into(), count.into()]);
        b.switch_to_block(body);
        let [pointer, remaining] = <[Value; 2]>::try_from(b.block_params(body)).unwrap();
        let cells = b.ins().load(types::F64X2, MemFlags::new(), pointer, 0);
        finite(b, cells, true, miss);
        let next = b.ins().iadd_imm(pointer, 16);
        let fewer = b.ins().iadd_imm(remaining, -1);
        b.ins()
            .brif(fewer, body, &[next.into(), fewer.into()], done, &[]);
        b.switch_to_block(done);
    }
    if elements % 2 != 0 {
        let last = b.ins().iadd_imm(base, (pairs * 16) as i64);
        let cell = b.ins().load(types::F64, MemFlags::new(), last, 0);
        finite(b, cell, false, miss);
    }
}

#[derive(Clone, Copy)]
struct Journal {
    bits: Value,
    /// Exclusive end of the completed columns. This value is live only on
    /// failure edges and needs no generated mutable state on the hot path.
    through: Variable,
}

pub(super) struct FixedFactors {
    lanes: Vec<Value>,
    packed: bool,
}

impl FixedFactors {
    pub(super) fn packed(lanes: Vec<Value>) -> Self {
        Self {
            lanes,
            packed: true,
        }
    }

    fn load(b: &mut FunctionBuilder<'_>, pointer: Value, rows: u64, packed: bool) -> Self {
        let flags = MemFlags::new();
        let lanes = if packed {
            let mut pairs: Vec<_> = (0..rows / 2)
                .map(|pair| {
                    b.ins()
                        .load(types::F64X2, flags, pointer, (pair * 16) as i32)
                })
                .collect();
            if rows % 2 != 0 {
                let last = b
                    .ins()
                    .load(types::F64, flags, pointer, ((rows - 1) * 8) as i32);
                pairs.push(b.ins().splat(types::F64X2, last));
            }
            pairs
        } else {
            (0..rows)
                .map(|row| {
                    let value = b.ins().load(types::F64, flags, pointer, (row * 8) as i32);
                    b.ins().splat(types::F64X2, value)
                })
                .collect()
        };
        Self { lanes, packed }
    }

    fn row(&self, b: &mut FunctionBuilder<'_>, row: usize, vector: bool) -> Value {
        if !self.packed {
            return if vector {
                self.lanes[row]
            } else {
                b.ins().extractlane(self.lanes[row], 0)
            };
        }
        let factor = b.ins().extractlane(self.lanes[row / 2], (row % 2) as u8);
        if vector {
            b.ins().splat(types::F64X2, factor)
        } else {
            factor
        }
    }
}

impl AdmittedProjection<'_> {
    fn advance(b: &mut FunctionBuilder<'_>, pointer: Value, at: Value) -> Value {
        let offset = b.ins().imul_imm(at, 8);
        b.ins().iadd(pointer, offset)
    }

    fn use_fixed_rows(&self) -> bool {
        Self::fixed_rows_fit(self.rows, self.columns)
    }

    pub(super) fn fixed_rows_fit(rows: u64, columns: u64) -> bool {
        // Hoisted factors must fit alongside the accumulator and temporaries
        // in the target's SIMD register file. Keep larger shapes in the
        // bounded streaming schedule.
        let limit = if cfg!(target_arch = "aarch64") { 24 } else { 8 };
        (1..=limit).contains(&rows)
            && (rows - 1)
                .checked_mul(columns)
                .and_then(|cells| cells.checked_mul(8))
                .is_some_and(|offset| i32::try_from(offset).is_ok())
    }

    fn fixed_group<const GROUPS: usize>(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        destinations: &[Value],
        vector: bool,
        factors: &FixedFactors,
        journal: Option<Journal>,
        check_tile: bool,
        rollback: Block,
    ) {
        let a_column = Self::advance(b, self.a, column);
        let write_column = self
            .a_output
            .map(|dst| Self::advance(b, dst, column))
            .unwrap_or(a_column);
        let access_bytes = if vector { 16 } else { 8 };
        let row_bytes = self.columns * 8;
        let last_offset = (self.rows - 1) * row_bytes + (GROUPS as u64 - 1) * access_bytes;
        let fixed_offsets = cfg!(target_arch = "aarch64")
            && factors.packed
            && row_bytes % access_bytes == 0
            && last_offset < 4096 * access_bytes;
        if GROUPS > 1 || fixed_offsets {
            b.func.preserve_value_placement(a_column);
        }
        if fixed_offsets && self.a_output.is_some() {
            b.func.preserve_value_placement(write_column);
        }
        let old_bits = journal.map(|j| Self::advance(b, j.bits, column));
        let outputs: Vec<_> = destinations
            .iter()
            .map(|&base| Self::advance(b, base, column))
            .collect();
        let kind = if vector { types::F64X2 } else { types::F64 };
        let zero = b.ins().f64const(0.0);
        let zero = if vector {
            b.ins().splat(kind, zero)
        } else {
            zero
        };
        let mut sums = [zero; GROUPS];
        let lanes = if vector { 2 } else { 1 };
        let displacements: [i32; GROUPS] = std::array::from_fn(|group| 8 * group as i32 * lanes);
        // By-element multiplication consumes its factor on the right.
        // Packed factors are used in the private deferred-residual route.
        // Any nonfinite dot or product leaves a nonfinite residual that
        // replays the source with its original operand order.
        let scalar_on_right = factors.packed;
        let factors: Vec<_> = (0..self.rows as usize)
            .map(|row| factors.row(b, row, vector))
            .collect();
        for (row, &q) in factors.iter().enumerate() {
            let offset = (row as u64 * self.columns * 8) as i32;
            for (sum, displacement) in sums.iter_mut().zip(displacements) {
                let old = b
                    .ins()
                    .load(kind, MemFlags::new(), a_column, offset + displacement);
                let (left, right) = if self.q_is_left_operand && !scalar_on_right {
                    (q, old)
                } else {
                    (old, q)
                };
                let term = f64_arithmetic(b, F64Mul, left, right);
                *sum = f64_arithmetic(b, F64Add, *sum, term);
                if GROUPS > 1 {
                    // Consume the two rows' vectors before starting the next
                    // row so the whole tile need not fit in the registers.
                    b.func.preserve_value_placement(*sum);
                }
            }
        }
        for (&sum, displacement) in sums.iter().zip(displacements) {
            if check_tile {
                finite(b, sum, vector, rollback);
            }
            for &base in &outputs {
                b.ins().store(MemFlags::new(), sum, base, displacement);
            }
        }

        let Some(update) = self.update else { return };
        // This tile writes only disjoint, unpublished transaction storage.
        // Preserve each update and remember every exceptional result until
        // the tile completes, before the transaction can expose any pointer.
        let mut bad = check_tile.then(|| {
            if vector {
                let zero = b.ins().iconst(types::I64, 0);
                b.ins().splat(types::I64X2, zero)
            } else {
                b.ins().iconst(types::I8, 0)
            }
        });
        for (row, q) in factors.into_iter().enumerate() {
            let offset = (row as u64 * self.columns * 8) as i32;
            for (sum, displacement) in sums.into_iter().zip(displacements) {
                let offset = offset + displacement;
                let old = b.ins().load(kind, MemFlags::new(), a_column, offset);
                if let Some(log) = old_bits {
                    // Log the exact old word, before the store.
                    b.ins().store(MemFlags::new(), old, log, offset);
                }
                let updated = update.lower([old, q, sum], |op, x, y| {
                    // A packed lane can feed the right operand of a native
                    // multiply directly. Exchange just that pair, never a
                    // subtraction or the order of the expression's terms.
                    // Multiplication preserves the sign of zero either way.
                    // The closed +, -, * slice propagates every nonfinite
                    // result to the check and original-order replay above.
                    if scalar_on_right && op == F64Mul && x == q {
                        f64_arithmetic(b, op, y, x)
                    } else {
                        f64_arithmetic(b, op, x, y)
                    }
                });
                if let Some(mask) = &mut bad {
                    let invalid = nonfinite_mask(b, updated, vector);
                    *mask = b.ins().bor(*mask, invalid);
                }
                b.ins()
                    .store(MemFlags::new(), updated, write_column, offset);
            }
        }
        if let Some(journal) = journal {
            // No checked operation can branch out halfway through these stores.
            let end = b.ins().iadd_imm(column, (lanes as usize * GROUPS) as i64);
            b.def_var(journal.through, end);
        }
        if let Some(bad) = bad {
            require_finite_mask(b, bad, vector, rollback);
        }
    }

    fn group(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        destinations: &[Value],
        pair: bool,
        packs: usize,
        check_tile: bool,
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
        let terms = b.ins().iconst(types::I64, self.rows as i64);
        let (sums, dot_loops) = if packs == 1 {
            let (lhs, rhs) = if self.q_is_left_operand {
                (normalized, matrix)
            } else {
                (matrix, normalized)
            };
            numeric_dot_core::emit_recorded(b, &[lhs], rhs, terms, pair, self.rows)
        } else {
            debug_assert!(pair && packs <= 4);
            let streams = (0..packs)
                .map(|i| Stream {
                    pointer: b.ins().iadd_imm(a_column, i as i64 * 16),
                    ..matrix
                })
                .collect::<Vec<_>>();
            numeric_dot_core::emit_columns_recorded(
                b,
                &streams,
                normalized,
                terms,
                self.rows,
                self.q_is_left_operand,
            )
        };
        loops.extend(dot_loops);
        for (i, &coefficient) in sums.iter().enumerate() {
            if check_tile {
                finite(b, coefficient, pair, rollback);
            }
            for &base in destinations {
                let out = Self::advance(b, base, column);
                b.ins()
                    .store(MemFlags::new(), coefficient, out, i as i32 * 16);
            }
        }
        let Some(update) = self.update else { return };

        let displacement = self.a_output.map(|dst| b.ins().isub(dst, self.a));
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
        let factor = b.ins().load(types::F64, MemFlags::new(), unit, 0);
        let factor = if pair {
            b.ins().splat(ty, factor)
        } else {
            factor
        };
        let target = displacement.map(|d| b.ins().iadd(cell, d)).unwrap_or(cell);
        for (i, &coefficient) in sums.iter().enumerate() {
            let offset = i as i32 * 16;
            let old = b.ins().load(ty, MemFlags::new(), cell, offset);
            let updated = update.lower([old, factor, coefficient], |op, x, y| {
                f64_arithmetic(b, op, x, y)
            });
            if check_tile {
                finite(b, updated, pair, rollback);
            }
            b.ins().store(MemFlags::new(), updated, target, offset);
        }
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
        self.emit_with_journal(b, rollback, None, true, None, |_, _, _| {})
    }

    /// Only the whole private phase can defer a tile's finite checks.
    /// A nonfinite coefficient makes every reached residual in its column
    /// nonfinite. That value persists until the terminal scans the same
    /// bank, or the private recurrence has already replayed.
    pub(super) fn emit_deferred_residual(
        &self,
        b: &mut FunctionBuilder<'_>,
        rollback: Block,
        factors: Option<&FixedFactors>,
    ) -> Vec<LoopBound> {
        debug_assert!(self.rows > 0);
        debug_assert!(factors.is_none() || self.use_fixed_rows());
        self.emit_with_journal(b, rollback, None, false, factors, |_, _, _| {})
    }

    /// Fixed-row updates have one check before any cell of a tile changes and
    /// one after its last store. Streamed rows retain their staged destination.
    pub(super) fn emit_exclusive(
        mut self,
        b: &mut FunctionBuilder<'_>,
        fallback: Block,
        record: impl FnMut(&mut FunctionBuilder<'_>, Value, bool),
    ) -> bool {
        if !self.use_fixed_rows() {
            self.emit(b, fallback);
            return false;
        }
        let bits = self
            .a_output
            .take()
            .expect("exclusive update has backup storage");
        let through = b.declare_var(types::I64);
        b.def_var(through, self.pivot);
        self.emit_with_journal(
            b,
            fallback,
            Some(Journal { bits, through }),
            true,
            None,
            record,
        );
        true
    }

    fn emit_with_journal(
        &self,
        b: &mut FunctionBuilder<'_>,
        fallback: Block,
        journal: Option<Journal>,
        check_tile: bool,
        forwarded: Option<&FixedFactors>,
        mut record: impl FnMut(&mut FunctionBuilder<'_>, Value, bool),
    ) -> Vec<LoopBound> {
        let rollback = journal.map_or(fallback, |_| b.create_block());
        let mut destinations = Vec::with_capacity(self.stores.len());
        for store in &self.stores {
            let row = b.ins().iadd_imm(store.row, -1);
            let offset = b.ins().imul_imm(row, self.columns as i64);
            let base = Self::advance(b, store.base, offset);
            if let Some(value) = store.diagonal {
                let col = if store.row == self.pivot {
                    row
                } else {
                    b.ins().iadd_imm(self.pivot, -1)
                };
                let cell = Self::advance(b, base, col);
                finite(b, value, false, rollback);
                b.ins().store(MemFlags::new(), value, cell, 0);
            }
            destinations.push(base);
        }
        let mut loops = Vec::new();
        let head = b.create_block();
        let body = b.create_block();
        let done = b.create_block();
        let loaded_factors;
        let factors = if self.use_fixed_rows() {
            // The pivot equal to the last column has no trailing consumers.
            // Enter the shared factor preheader only if a tile will read it.
            let preheader = b.create_block();
            let active = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, self.pivot, self.columns as i64);
            b.ins().brif(active, preheader, &[], done, &[]);
            b.switch_to_block(preheader);
            if let Some(factors) = forwarded {
                Some(factors)
            } else {
                let packed = cfg!(target_arch = "aarch64") && !check_tile;
                loaded_factors = FixedFactors::load(b, self.q, self.rows, packed);
                Some(&loaded_factors)
            }
        } else {
            None
        };
        // Process an odd leading column separately on even-stride banks.
        // The remaining pairs start on even columns, so aligned bank
        // bases give aligned vector accesses throughout the rectangle.
        let aligned = factors.filter(|factors| {
            cfg!(target_arch = "aarch64")
                && factors.packed
                && !check_tile
                && journal.is_none()
                && self.columns > 4
                && self.columns % 2 == 0
        });
        let start = if let Some(factors) = aligned {
            let scalar = b.create_block();
            let aligned_start = b.create_block();
            b.append_block_param(aligned_start, types::I64);
            let odd = b.ins().band_imm(self.pivot, 1);
            b.ins()
                .brif(odd, scalar, &[], aligned_start, &[self.pivot.into()]);
            b.switch_to_block(scalar);
            self.fixed_group::<1>(
                b,
                self.pivot,
                &destinations,
                false,
                factors,
                None,
                false,
                rollback,
            );
            let next = b.ins().iadd_imm(self.pivot, 1);
            b.ins().jump(aligned_start, &[next.into()]);
            b.switch_to_block(aligned_start);
            b.block_params(aligned_start)[0]
        } else {
            self.pivot
        };
        b.append_block_param(head, types::I64);
        // The enclosing private phase can replay every reached column together.
        // Two SIMD sums share the packed factors, with the two-column
        // displacement covered by the same fixed-row envelope.
        if let Some(factors) = factors.filter(|factors| {
            factors.packed
                && !check_tile
                && journal.is_none()
                && self.columns > 4
                && (self.rows - 1) * self.columns * 8 <= i32::MAX as u64 - 16
        }) {
            let wide_body = b.create_block();
            b.append_block_param(wide_body, types::I64);
            let last_start = (self.columns - 3) as i64;
            let fits = b.ins().icmp_imm(IntCC::UnsignedLessThan, start, last_start);
            b.ins()
                .brif(fits, wide_body, &[start.into()], head, &[start.into()]);
            b.switch_to_block(wide_body);
            let column = b.block_params(wide_body)[0];
            self.fixed_group::<2>(
                b,
                column,
                &destinations,
                true,
                factors,
                None,
                false,
                rollback,
            );
            let next = b.ins().iadd_imm(column, 4);
            let latch = b.current_block().unwrap();
            let fits = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, last_start);
            b.ins()
                .brif(fits, wide_body, &[next.into()], head, &[next.into()]);
            loops.push(LoopBound {
                header: wide_body,
                latches: BTreeSet::from([latch]),
                maximum: self.columns / 4,
            });
        } else if factors.is_none()
            && journal.is_none()
            && let Some(tile) = super::numeric_schedule::streaming(
                self.rows,
                self.columns,
                destinations.len(),
                self.update.is_some(),
            )
            .into_iter()
            .min_by_key(|est| est.score)
            && tile.outputs > 2
            && tile.outputs <= self.columns
        {
            // Independent columns, with each factor loaded once per tile.
            // The original pair/scalar lowering owns every remainder.
            let wide_body = b.create_block();
            let column = b.append_block_param(wide_body, types::I64);
            let last = (self.columns - tile.outputs) as i64;
            let fits = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, start, last);
            b.ins()
                .brif(fits, wide_body, &[start.into()], head, &[start.into()]);
            b.switch_to_block(wide_body);
            self.group(
                b,
                column,
                &destinations,
                true,
                (tile.outputs / 2) as usize,
                check_tile,
                rollback,
                &mut loops,
            );
            let next = b.ins().iadd_imm(column, tile.outputs as i64);
            let latch = b.current_block().unwrap();
            let fits = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, next, last);
            b.ins()
                .brif(fits, wide_body, &[next.into()], head, &[next.into()]);
            loops.push(LoopBound {
                header: wide_body,
                latches: BTreeSet::from([latch]),
                maximum: self.columns / tile.outputs,
            });
        } else {
            b.ins().jump(head, &[start.into()]);
        }
        b.switch_to_block(head);
        let column = b.block_params(head)[0];
        let pair = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, column, (self.columns - 1) as i64);
        let remainder = if aligned.is_some() {
            done
        } else {
            b.create_block()
        };
        b.ins().brif(pair, body, &[], remainder, &[]);
        b.switch_to_block(body);
        if let Some(factors) = factors {
            self.fixed_group::<1>(
                b,
                column,
                &destinations,
                true,
                factors,
                journal,
                check_tile,
                rollback,
            );
        } else {
            self.group(
                b,
                column,
                &destinations,
                true,
                1,
                check_tile,
                rollback,
                &mut loops,
            );
        }
        let next = b.ins().iadd_imm(column, 2);
        let latch = b.current_block().unwrap();
        b.ins().jump(head, &[next.into()]);
        if aligned.is_none() {
            let tail = b.create_block();
            b.switch_to_block(remainder);
            let odd = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, column, self.columns as i64);
            b.ins().brif(odd, tail, &[], done, &[]);
            b.switch_to_block(tail);
            if let Some(factors) = factors {
                self.fixed_group::<1>(
                    b,
                    column,
                    &destinations,
                    false,
                    factors,
                    journal,
                    check_tile,
                    rollback,
                );
            } else {
                self.group(
                    b,
                    column,
                    &destinations,
                    false,
                    1,
                    check_tile,
                    rollback,
                    &mut loops,
                );
            }
            b.ins().jump(done, &[]);
        }
        b.switch_to_block(done);
        loops.push(LoopBound {
            header: head,
            latches: BTreeSet::from([latch]),
            maximum: self.columns / 2,
        });
        if let Some(journal) = journal {
            let success = b.create_block();
            b.ins().jump(success, &[]);
            b.switch_to_block(rollback);
            // A dot miss precedes the current tile's writes. A residual miss
            // follows all of them, including the last scalar tile when present.
            let end = b.use_var(journal.through);
            let written_columns = b.ins().isub(end, self.pivot);
            let zero = b.ins().iconst(types::I64, 0);
            let rows = b.ins().iconst(types::I64, self.rows as i64);
            super::numeric_phase_maps::copy_rectangles(
                b,
                journal.bits,
                self.a,
                self.columns,
                [([self.pivot, zero], [written_columns, rows])],
            );
            record(b, end, true);
            b.ins().jump(fallback, &[]);
            b.switch_to_block(success);
            let end = b.ins().iconst(types::I64, self.columns as i64);
            record(b, end, false);
        }
        loops
    }
}

#[cfg(test)]
#[path = "projection_schedule_tests.rs"]
mod tests;
