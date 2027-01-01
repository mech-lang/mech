//! A rectangular admission for all reads in a source-closed compact expression.
//! The slow edge precedes every load and scalar export, so the ordinary source
//! still reports the first invalid arithmetic operation or cell coordinate.
#[path = "numeric_window_rows.rs"]
mod rows;

use super::{Prefix, Step};
use crate::native_artifact::{
    codegen::common::ssa_words::Words, compiler::primitive,
    program::prepare::readonly_numeric::Proof,
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeProgramFacts, NativeProgramProducerRole, NativeScalarKind as Kind, NativeScalarOp as Op,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Coordinate {
    base: u32,
    delta: i32,
}

struct Axis {
    base: u32,
    low: i32,
    high: i32,
}

impl Axis {
    fn includes(&self, c: Coordinate) -> bool {
        c.base == self.base && (self.low..=self.high).contains(&c.delta)
    }

    // All source coordinates are one-based. Test the original word before
    // subtraction and test remaining capacity before adding the largest offset.
    fn admit(&self, b: &mut FunctionBuilder<'_>, index: Value, bound: Value) -> Value {
        let low = b.ins().icmp_imm(
            IntCC::UnsignedGreaterThanOrEqual,
            index,
            1 - i64::from(self.low),
        );
        let inside = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, index, bound);
        let mut good = b.ins().band(low, inside);
        if self.high != 0 {
            let available = b.ins().isub(bound, index);
            let high = b.ins().icmp_imm(
                IntCC::UnsignedGreaterThanOrEqual,
                available,
                i64::from(self.high),
            );
            good = b.ins().band(good, high);
        }
        good
    }
}

pub(in crate::native_artifact::program) struct Window {
    pub prefix: Prefix,
    array: usize,
    axes: [Axis; 2],
    reads: BTreeMap<u32, [i32; 2]>,
}

impl Window {
    pub(in crate::native_artifact::program) fn derive(
        facts: &NativeProgramFacts<'_>,
        prefix: Prefix,
    ) -> Option<Self> {
        if prefix.exports.iter().any(|v| prefix.kinds[v] != Kind::F64) {
            return None;
        }
        let mut coords = BTreeMap::new();
        let mut reads = BTreeMap::new();
        let mut footprint: Option<(usize, [Axis; 2])> = None;
        let literal = |id: u32| {
            let [def] = facts.definition_sites(id).ok()? else {
                return None;
            };
            if def.role() != NativeProgramProducerRole::Constant {
                return None;
            }
            let constant = facts
                .plan()
                .constants()
                .iter()
                .find(|c| c.value().get() == id)?;
            let mech_core::ValueData::U64(n) = constant.constant().data() else {
                return None;
            };
            i32::try_from(*n).ok()
        };
        let coord = |id: u32, known: &BTreeMap<u32, Coordinate>| {
            known
                .get(&id)
                .copied()
                .unwrap_or(Coordinate { base: id, delta: 0 })
        };
        for &(id, ref step) in &prefix.steps {
            if prefix.kinds[&id] == Kind::U64 {
                let c = match step {
                    Step::Copy(v) => coord(*v, &coords),
                    Step::Primitive(op, args) => {
                        let [x, k] = *args.as_slice() else {
                            return None;
                        };
                        let c = coord(x, &coords);
                        let amount = literal(k)?;
                        let delta = match op {
                            Op::U64Add => c.delta.checked_add(amount)?,
                            Op::U64Sub => c.delta.checked_sub(amount)?,
                            _ => return None,
                        };
                        Coordinate {
                            base: c.base,
                            delta,
                        }
                    }
                    _ => return None,
                };
                coords.insert(id, c);
            } else if let Step::Read { array, row, column } = *step {
                let point = [coord(row, &coords), coord(column, &coords)];
                let (owner, axes) = footprint.get_or_insert_with(|| {
                    (
                        array,
                        point.map(|c| Axis {
                            base: c.base,
                            low: 0,
                            high: 0,
                        }),
                    )
                });
                if *owner != array {
                    return None;
                }
                for (axis, c) in axes.iter_mut().zip(point) {
                    if axis.base != c.base {
                        return None;
                    }
                    axis.low = axis.low.min(c.delta);
                    axis.high = axis.high.max(c.delta);
                }
                reads.insert(id, point.map(|c| c.delta));
            }
        }
        let (array, axes) = footprint?;
        // Include every intermediate checked integer, including unused ones.
        // A cancelled offset may have overflowed before reaching an in-range cell.
        if !coords
            .values()
            .all(|&c| axes.iter().any(|axis| axis.includes(c)))
        {
            return None;
        }
        // Repeated reads at just one offset need no window. Each column displacement
        // used in a native load must fit its signed byte immediate.
        if axes.iter().all(|axis| axis.low == axis.high)
            || reads.values().any(|d| d[1].checked_mul(8).is_none())
        {
            return None;
        }
        Some(Self {
            prefix,
            array,
            axes,
            reads,
        })
    }

    pub(in crate::native_artifact::program) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        slow: Block,
        next: Block,
    ) {
        let view = shadow + proof.view(self.array);
        let data = words.read(b, view);
        let rows = words.read(b, view + 2);
        let columns = words.read(b, view + 3);
        let row = words.read(b, self.axes[0].base as usize);
        let col = words.read(b, self.axes[1].base as usize);
        let r = self.axes[0].admit(b, row, rows);
        let c = self.axes[1].admit(b, col, columns);
        let good = b.ins().band(r, c);
        let ready = b.create_block();
        b.ins().brif(good, ready, &[], slow, &[]);
        b.switch_to_block(ready);
        let r0 = b.ins().iadd_imm(row, -1);
        let c0 = b.ins().iadd_imm(col, -1);
        let first = b.ins().imul(r0, columns);
        let center = b.ins().iadd(first, c0);
        let off = b.ins().ishl_imm(center, 3);
        let origin = b.ins().iadd(data, off);
        let stride = b.ins().ishl_imm(columns, 3);
        let mut row_origins = BTreeMap::new();
        let mut values: BTreeMap<_, _> = self
            .prefix
            .inputs
            .iter()
            .filter(|(_, kind)| **kind == Kind::F64)
            .map(|(&id, _)| (id, words.read(b, id as usize)))
            .collect();
        for (id, step) in &self.prefix.steps {
            if self.prefix.kinds[id] != Kind::F64 {
                continue;
            }
            let value = match step {
                Step::Read { .. } => {
                    let [dy, dx] = self.reads[id];
                    let ptr = *row_origins.entry(dy).or_insert_with(|| {
                        let shift = b.ins().imul_imm(stride, i64::from(dy));
                        b.ins().iadd(origin, shift)
                    });
                    b.ins().load(types::I64, MemFlags::new(), ptr, dx * 8)
                }
                Step::Copy(v) => values[v],
                Step::Primitive(op, args) => {
                    let args = args.iter().map(|v| values[v]).collect::<Vec<_>>();
                    primitive(b, *op, &args, slow)
                }
            };
            values.insert(*id, value);
        }
        for id in &self.prefix.exports {
            words.write(b, *id as usize, values[id]);
        }
        b.ins().jump(next, &[]);
    }
}
