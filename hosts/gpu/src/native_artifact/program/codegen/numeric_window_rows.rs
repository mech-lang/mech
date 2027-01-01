//! Carry overlapping source cells through a private horizontal update. The typed
//! row proof has established the same bank, scalar captures and suffix at each
//! column. Admission covers every coordinate before the first private store.
use super::super::row_runs::RowRun;
use super::super::FiniteChecks;
use super::Window;
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    program::prepare::readonly_numeric::Proof,
};
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Type, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarKind as Kind;
use std::collections::{BTreeMap, BTreeSet};

type Point = [i32; 2];

struct Footprint {
    rows: BTreeSet<i32>,
    points: BTreeSet<Point>,
    // At the next column, the value at each key comes from its right neighbor
    // on this iteration. The just-written center overrides its old value.
    carried: BTreeMap<Point, Point>,
}

impl Footprint {
    fn new(points: impl Iterator<Item = Point>) -> Self {
        let points: BTreeSet<_> = points.collect();
        let rows = points.iter().map(|p| p[0]).chain([0]).collect();
        let carried = points
            .iter()
            .filter_map(|&[y, x]| {
                let right = [y, x.checked_add(1)?];
                (right == [0, 0] || points.contains(&right)).then_some(([y, x], right))
            })
            .collect();
        Self {
            rows,
            points,
            carried,
        }
    }
}

fn load_cell(
    b: &mut FunctionBuilder<'_>,
    origins: &BTreeMap<i32, Value>,
    [y, x]: Point,
    offset: i32,
) -> Value {
    // The window proves the base displacements. Pair admission also checks
    // that the second cell's displacements fit the CLIF load immediate.
    b.ins()
        .load(types::F64, MemFlags::new(), origins[&y], x * 8 + offset)
}

struct RowState {
    origins: BTreeMap<i32, Value>,
    carried: BTreeMap<Point, Value>,
}

impl RowState {
    fn parameters(
        b: &mut FunctionBuilder<'_>, block: Block, shape: &Footprint, kind: Type,
    ) -> Self {
        Self {
            origins: shape
                .rows
                .iter()
                .map(|&y| (y, b.append_block_param(block, types::I64)))
                .collect(),
            carried: shape
                .carried
                .keys()
                .map(|&point| (point, b.append_block_param(block, kind)))
                .collect(),
        }
    }

    fn arguments(&self) -> impl Iterator<Item = BlockArg> + '_ {
        self.origins
            .values()
            .chain(self.carried.values())
            .copied()
            .map(BlockArg::from)
    }
}

impl Window {
    /// Place the lower row behind the upper one. Every cross-row read of an
    /// updated cell then observes the same version as the row-major traversal.
    pub(in crate::native_artifact::program) fn adjacent_row_lag(&self) -> Option<i32> {
        // A staggered lower row could fail before the upper row is complete.
        // Explicitly checked cells must be committed in source order.
        if self.prefix.has_finite_checks()
            || !cfg!(all(target_arch = "aarch64", target_endian = "little"))
        {
            return None;
        }
        let lag = self.reads.values().try_fold(1, |lag, &[row, column]| {
            let distance = match row {
                -1 => column,
                1 => column.checked_neg()?,
                _ => return Some(lag),
            };
            Some(lag.max(distance.checked_add(1)?))
        })?;
        // Short peeled ends bound the extra code around the paired loop.
        (lag <= 3).then_some(lag)
    }

    pub(in crate::native_artifact::program) fn row_run_geometry(&self) -> (usize, [u32; 2], usize) {
        let shape = Footprint::new(self.reads.values().copied());
        (
            self.array,
            [self.axes[0].base, self.axes[1].base],
            shape.points.len() - shape.carried.len(),
        )
    }

    pub(in crate::native_artifact::program) fn emit_row(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        run: &RowRun,
        slow: Block,
        after_write: Block,
    ) {
        let shape = Footprint::new(self.reads.values().copied());
        let view = shadow + proof.view(self.array);
        let base = words.read(b, view);
        let rows = words.read(b, view + 2);
        let columns = words.read(b, view + 3);
        let row = words.read(b, self.axes[0].base as usize);
        let column = words.read(b, run.column as usize);
        let stop = words.read(b, run.stop as usize);

        let nonempty = b.ins().icmp(IntCC::UnsignedLessThan, column, stop);
        let endpoints = b.create_block();
        b.ins().brif(nonempty, endpoints, &[], slow, &[]);
        b.switch_to_block(endpoints);
        let last = b.ins().iadd_imm(stop, -1);
        let row_ok = self.axes[0].admit(b, row, rows);
        let first_ok = self.axes[1].admit(b, column, columns);
        let last_ok = self.axes[1].admit(b, last, columns);
        let col_ok = b.ins().band(first_ok, last_ok);
        let admitted = b.ins().band(row_ok, col_ok);
        let start = b.create_block();
        b.ins().brif(admitted, start, &[], slow, &[]);
        b.switch_to_block(start);

        let row0 = b.ins().iadd_imm(row, -1);
        let col0 = b.ins().iadd_imm(column, -1);
        let row_base = b.ins().imul(row0, columns);
        let index = b.ins().iadd(row_base, col0);
        let offset = b.ins().ishl_imm(index, 3);
        let center = b.ins().iadd(base, offset);
        let stride = b.ins().ishl_imm(columns, 3);
        let origins: BTreeMap<_, _> = shape
            .rows
            .iter()
            .map(|&y| {
                let delta = b.ins().imul_imm(stride, i64::from(y));
                (y, b.ins().iadd(center, delta))
            })
            .collect();

        let captured: BTreeMap<_, _> = self
            .prefix
            .inputs
            .iter()
            .filter(|(_, k)| **k == Kind::F64)
            .map(|(&id, _)| {
                let word = words.read(b, id as usize);
                (id, b.ins().bitcast(types::F64, MemFlags::new(), word))
            })
            .collect();

        let count = b.ins().isub(stop, column);
        if let Some(pair) = &run.pair {
            let second = b.ins().iadd_imm(row, 1);
            let row_limit = words.read(b, pair.stop as usize);
            let restart = words.read(b, pair.restart as usize);
            let below_limit = b.ins().icmp(IntCC::UnsignedLessThan, second, row_limit);
            let valid_row = self.axes[0].admit(b, second, rows);
            let full_row = b.ins().icmp(IntCC::Equal, column, restart);
            let wide_enough = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, count, i64::from(pair.lag));
            let valid = b.ins().band(below_limit, valid_row);
            let full = b.ins().band(full_row, wide_enough);
            let pair_ready = b.ins().band(valid, full);
            let paired = b.create_block();
            let single = b.create_block();
            b.ins().brif(pair_ready, paired, &[], single, &[]);
            b.switch_to_block(paired);
            let result = self.emit_adjacent_rows(
                b, &shape, &captured, &origins, stride, count, pair.lag,
            );
            let bits = b.ins().bitcast(types::I64, MemFlags::new(), result);
            words.write(b, self.prefix.exports[0] as usize, bits);
            words.write(b, run.column as usize, last);
            words.write(b, pair.row as usize, second);
            b.ins().jump(after_write, &[]);
            b.switch_to_block(single);
        }

        let carried = shape.carried.keys()
            .map(|&point| (point, load_cell(b, &origins, point, 0)))
            .collect();
        let state = RowState { origins, carried };
        let done = b.create_block();
        let last_result = b.append_block_param(done, types::F64);
        let retry = self.prefix.has_finite_checks().then(|| {
            let block = b.create_block();
            b.append_block_param(block, types::I64);
            b.set_cold_block(block);
            block
        });
        if shape.carried.len() >= 2
            && shape
                .points
                .iter()
                .all(|&[_, x]| x.checked_mul(8).and_then(|n| n.checked_add(8)).is_some())
        {
            self.emit_pair_loop(b, &shape, &captured, state, count, done, retry);
        } else {
            let body = b.create_block();
            let remaining = b.append_block_param(body, types::I64);
            let current = RowState::parameters(b, body, &shape, types::F64);
            let enter = std::iter::once(count.into())
                .chain(state.arguments())
                .collect::<Vec<_>>();
            b.ins().jump(body, &enter);
            b.switch_to_block(body);
            let (result, carried) = self.emit_cell(
                b,
                &shape,
                &captured,
                &current.origins,
                current.carried,
                0,
                retry,
            );
            let next = Self::advance(b, current.origins, carried, 8);
            let remaining = b.ins().iadd_imm(remaining, -1);
            let args = std::iter::once(remaining.into())
                .chain(next.arguments())
                .collect::<Vec<_>>();
            b.ins().brif(remaining, body, &args, done, &[result.into()]);
        }
        if let Some(retry) = retry {
            // Earlier cells are already in the private bank. Resume at the
            // failing cell, including the second cell of an unrolled pair.
            b.switch_to_block(retry);
            let address = b.block_params(retry)[0];
            let bytes = b.ins().isub(address, center);
            let offset = b.ins().ushr_imm(bytes, 3);
            let cursor = b.ins().iadd(column, offset);
            words.write(b, run.column as usize, cursor);
            b.ins().jump(slow, &[]);
        }
        b.switch_to_block(done);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), last_result);
        words.write(b, self.prefix.exports[0] as usize, bits);
        words.write(b, run.column as usize, last);
        b.ins().jump(after_write, &[]);
    }

    fn emit_pair_loop(
        &self,
        b: &mut FunctionBuilder<'_>,
        shape: &Footprint,
        captured: &BTreeMap<u32, Value>,
        seed: RowState,
        count: Value,
        done: Block,
        retry: Option<Block>,
    ) {
        let body = b.create_block();
        let tail = b.create_block();
        let pairs_left = b.append_block_param(body, types::I64);
        let current = RowState::parameters(b, body, shape, types::F64);
        let last = RowState::parameters(b, tail, shape, types::F64);
        let pairs = b.ins().ushr_imm(count, 1);
        let odd = b.ins().band_imm(count, 1);
        let initial = seed.arguments().collect::<Vec<_>>();
        let enter = std::iter::once(pairs.into())
            .chain(initial.iter().copied())
            .collect::<Vec<_>>();
        b.ins().brif(pairs, body, &enter, tail, &initial);
        b.switch_to_block(body);

        // These cells share the same row origins. The second reads the
        // first's new center wherever the source carries its left neighbor.
        let (_, carried) = self.emit_cell(
            b, shape, captured, &current.origins, current.carried, 0, retry,
        );
        let (result, carried) =
            self.emit_cell(b, shape, captured, &current.origins, carried, 8, retry);
        let next = Self::advance(b, current.origins, carried, 16);
        let pairs_left = b.ins().iadd_imm(pairs_left, -1);
        let args = std::iter::once(pairs_left.into())
            .chain(next.arguments())
            .collect::<Vec<_>>();
        let finish = b.create_block();
        b.ins().brif(pairs_left, body, &args, finish, &[]);
        b.switch_to_block(finish);
        let args = next.arguments().collect::<Vec<_>>();
        b.ins().brif(odd, tail, &args, done, &[result.into()]);

        b.switch_to_block(tail);
        let (result, _) = self.emit_cell(b, shape, captured, &last.origins, last.carried, 0, retry);
        b.ins().jump(done, &[result.into()]);
    }

    /// Peel the leading cells of the upper row and the trailing cells of
    /// the lower row. In the shared interval the lanes are staggered, so
    /// neither lane reads the cell currently being written by the other.
    fn emit_adjacent_rows(
        &self,
        b: &mut FunctionBuilder<'_>,
        shape: &Footprint,
        captured: &BTreeMap<u32, Value>,
        origins: &BTreeMap<i32, Value>,
        stride: Value,
        count: Value,
        lag: i32,
    ) -> Value {
        let pack = |b: &mut FunctionBuilder<'_>, top: Value, bottom: Value| {
            let vector = b.ins().scalar_to_vector(types::F64X2, top);
            b.ins().insertlane(vector, bottom, 1)
        };
        let mut top_carry = shape.carried.keys()
            .map(|&point| (point, load_cell(b, origins, point, 0)))
            .collect();
        for offset in 0..lag {
            (_, top_carry) = self.emit_cell(b, shape, captured, origins, top_carry, offset * 8, None);
        }
        let top_origins = origins.iter().map(|(&row, &address)| {
            (row, b.ins().iadd_imm(address, i64::from(lag) * 8))
        }).collect::<BTreeMap<_, _>>();
        let bottom_origins = origins.iter().map(|(&row, &address)| {
            (row, b.ins().iadd(address, stride))
        }).collect::<BTreeMap<_, _>>();
        let carry = top_carry.into_iter().map(|(point, top)| {
            let bottom = load_cell(b, &bottom_origins, point, 0);
            (point, pack(b, top, bottom))
        }).collect();
        let seed = RowState { origins: top_origins, carried: carry };
        let packed_captures = captured.iter().map(|(&id, &value)| {
            (id, b.ins().splat(types::F64X2, value))
        }).collect();
        let body = b.create_block();
        let tail = b.create_block();
        let left = b.append_block_param(body, types::I64);
        let top = RowState::parameters(b, body, shape, types::F64X2);
        let bottom: BTreeMap<_, _> = shape.rows.iter().map(|&row| {
            (row, b.append_block_param(body, types::I64))
        }).collect();
        let args = |left, top: &RowState, bottom: &BTreeMap<i32, Value>| {
            std::iter::once(BlockArg::from(left)).chain(top.arguments())
                .chain(bottom.values().copied().map(BlockArg::from))
                .collect::<Vec<_>>()
        };
        let count = b.ins().iadd_imm(count, -i64::from(lag));
        b.ins().jump(body, &args(count, &seed, &bottom_origins));
        b.switch_to_block(body);
        let mut cells = top.carried;
        for &point in &shape.points {
            cells.entry(point).or_insert_with(|| {
                let a = load_cell(b, &top.origins, point, 0);
                let z = load_cell(b, &bottom, point, 0);
                pack(b, a, z)
            });
        }
        let (result, checks) = self.evaluate_cells(b, &packed_captures, &cells);
        assert!(checks.0.is_none(), "staggered rows exclude checked intermediates");
        let first = b.ins().extractlane(result, 0);
        let second = b.ins().extractlane(result, 1);
        b.ins().store(MemFlags::new(), first, top.origins[&0], 0);
        b.ins().store(MemFlags::new(), second, bottom[&0], 0);
        let carry = Self::carry_cells(shape, &cells, result);
        let top = Self::advance(b, top.origins, carry, 8);
        let bottom = bottom.into_iter().map(|(row, address)| (row, b.ins().iadd_imm(address, 8)))
            .collect::<BTreeMap<_, _>>();
        let left = b.ins().iadd_imm(left, -1);
        b.ins().brif(left, body, &args(left, &top, &bottom), tail, &[]);

        b.switch_to_block(tail);
        let mut carried = top.carried.into_iter().map(|(point, value)| {
            (point, b.ins().extractlane(value, 1))
        }).collect();
        let mut result = second;
        for offset in 0..lag {
            (result, carried) = self.emit_cell(
                b, shape, captured, &bottom, carried, offset * 8, None,
            );
        }
        result
    }

    fn advance(
        b: &mut FunctionBuilder<'_>,
        origins: BTreeMap<i32, Value>,
        carried: BTreeMap<Point, Value>,
        step: i64,
    ) -> RowState {
        let origins = origins
            .into_iter()
            .map(|(row, address)| (row, b.ins().iadd_imm(address, step)))
            .collect();
        RowState { origins, carried }
    }

    fn emit_cell(
        &self,
        b: &mut FunctionBuilder<'_>,
        shape: &Footprint,
        captured: &BTreeMap<u32, Value>,
        origins: &BTreeMap<i32, Value>,
        mut cells: BTreeMap<Point, Value>,
        offset: i32,
        retry: Option<Block>,
    ) -> (Value, BTreeMap<Point, Value>) {
        for &point in &shape.points {
            cells
                .entry(point)
                .or_insert_with(|| load_cell(b, origins, point, offset));
        }
        let (result, checks) = self.evaluate_cells(b, captured, &cells);
        if let Some(bad) = checks.0 {
            let retry = retry.expect("checked cell has a source retry");
            let address = b.ins().iadd_imm(origins[&0], i64::from(offset));
            let store = b.create_block();
            b.ins().brif(bad, retry, &[address.into()], store, &[]);
            b.switch_to_block(store);
        }
        b.ins().store(MemFlags::new(), result, origins[&0], offset);
        (result, Self::carry_cells(shape, &cells, result))
    }

    fn evaluate_cells(
        &self,
        b: &mut FunctionBuilder<'_>,
        captured: &BTreeMap<u32, Value>,
        cells: &BTreeMap<Point, Value>,
    ) -> (Value, FiniteChecks) {
        let mut values = captured.clone();
        let checks = self.prefix.emit_floats(b, &mut values, |_, id, _, _, _| {
            cells[&self.reads[&id]]
        });
        (values[&self.prefix.exports[0]], checks)
    }

    fn carry_cells(
        shape: &Footprint, cells: &BTreeMap<Point, Value>, result: Value,
    ) -> BTreeMap<Point, Value> {
        shape.carried
            .iter()
            .map(|(&point, &source)| {
                let value = if source == [0, 0] {
                    result
                } else {
                    cells[&source]
                };
                (point, value)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_run_reuses_only_present_neighbors_and_forwards_the_written_center() {
        let points = [[-1, -1], [-1, 0], [-1, 0], [0, -1], [1, 1], [1, 3]];
        let shape = Footprint::new(points.into_iter());
        assert_eq!(shape.points.len(), 5);
        assert_eq!(
            shape.carried,
            BTreeMap::from([([-1, -1], [-1, 0]), ([0, -1], [0, 0])])
        );
        assert_eq!(shape.rows, BTreeSet::from([-1, 0, 1]));
    }
}
