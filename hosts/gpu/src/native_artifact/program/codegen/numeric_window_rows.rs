//! Carry overlapping source cells through a private horizontal update. The typed
//! row proof has established the same bank, scalar captures and suffix at each
//! column. Admission covers every coordinate before the first private store.
use super::super::row_runs::RowRun;
use super::{Step, Window};
use crate::native_artifact::{
    codegen::common::ssa_words::Words,
    compiler::{f64_arithmetic, f64_unary},
    program::prepare::readonly_numeric::Proof,
};
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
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

fn load_cell(b: &mut FunctionBuilder<'_>, origins: &BTreeMap<i32, Value>, [y, x]: Point) -> Value {
    // Window::derive checks that every byte displacement fits an immediate.
    b.ins()
        .load(types::F64, MemFlags::new(), origins[&y], x * 8)
}

impl Window {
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

        let body = b.create_block();
        let done = b.create_block();
        let remaining = b.append_block_param(body, types::I64);
        let count = b.ins().isub(stop, column);
        let mut enter = vec![BlockArg::from(count)];
        let mut loop_origins = BTreeMap::new();
        for (&y, &address) in &origins {
            enter.push(address.into());
            loop_origins.insert(y, b.append_block_param(body, types::I64));
        }
        let mut cells = BTreeMap::new();
        for &point in shape.carried.keys() {
            enter.push(load_cell(b, &origins, point).into());
            cells.insert(point, b.append_block_param(body, types::F64));
        }
        let last_result = b.append_block_param(done, types::F64);
        b.ins().jump(body, &enter);
        b.switch_to_block(body);

        for &point in &shape.points {
            cells
                .entry(point)
                .or_insert_with(|| load_cell(b, &loop_origins, point));
        }
        let mut values = captured;
        for (id, step) in &self.prefix.steps {
            if self.prefix.kinds[id] != Kind::F64 {
                continue;
            }
            let value = match step {
                Step::Read { .. } => cells[&self.reads[id]],
                Step::Copy(source) => values[source],
                Step::Primitive(op, args) => match args.as_slice() {
                    [x] => f64_unary(b, *op, values[x]),
                    [x, y] => f64_arithmetic(b, *op, values[x], values[y]),
                    _ => unreachable!("proved F64 window operation"),
                },
            };
            values.insert(*id, value);
        }
        let result_id = self.prefix.exports[0];
        let result = values[&result_id];
        b.ins().store(MemFlags::new(), result, loop_origins[&0], 0);
        let remaining = b.ins().iadd_imm(remaining, -1);
        let mut next = vec![BlockArg::from(remaining)];
        for &address in loop_origins.values() {
            next.push(b.ins().iadd_imm(address, 8).into());
        }
        for &source in shape.carried.values() {
            let value = if source == [0, 0] {
                result
            } else {
                cells[&source]
            };
            next.push(value.into());
        }
        b.ins().brif(remaining, body, &next, done, &[result.into()]);
        b.switch_to_block(done);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), last_result);
        words.write(b, result_id as usize, bits);
        words.write(b, run.column as usize, last);
        b.ins().jump(after_write, &[]);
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
