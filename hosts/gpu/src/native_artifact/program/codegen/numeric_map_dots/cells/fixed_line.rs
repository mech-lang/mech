//! Unroll small, source-proved vector windows with exact input displacements.
use super::*;
use crate::native_artifact::program::{
    codegen::numeric_phase_reductions::AdmittedView, prepare::numeric_maps::dots::FixedCellWindows,
};
use NativeScalarOp::{U64Add, U64Mul, U64Sub};
use cranelift_codegen::ir::{ConstantData, Endianness};
use cranelift_frontend::Variable;
use std::collections::BTreeSet;

// Each pair emits the cell DAG, a finite mask and a store. Limit the
// estimated code size for the entire map before expanding any of it.
const NODE_BUDGET: u64 = 192;

struct Read {
    matrix: usize,
    first: i32,
    step: i32,
}

/// A private vector range stays in SSA through its producer and readers.
pub(in crate::native_artifact::program::codegen) struct RegisterBank {
    pub array: usize,
    pub admitted: Value,
    base: Value,
    first: i32,
    pairs: Vec<Variable>,
    split: bool,
}

impl RegisterBank {
    pub(in crate::native_artifact::program::codegen) fn bind(
        b: &mut FunctionBuilder<'_>,
        array: usize,
        admitted: Value,
        base: Value,
        first: i32,
        count: usize,
        split: bool,
    ) -> Self {
        Self::bind_from(b, array, admitted, [base, base], first, count, split)
    }

    pub(in crate::native_artifact::program::codegen) fn bind_from(
        b: &mut FunctionBuilder<'_>,
        array: usize,
        admitted: Value,
        [source, destination]: [Value; 2],
        first: i32,
        count: usize,
        split: bool,
    ) -> Self {
        let values = Self::load_seed_pairs(b, source, first, count);
        Self::bind_pairs(b, array, admitted, destination, first, values, split)
    }

    pub(in crate::native_artifact::program::codegen) fn load_seed_pairs(
        b: &mut FunctionBuilder<'_>,
        source: Value,
        first: i32,
        count: usize,
    ) -> Vec<Value> {
        // A phase can reach a consumer before the first replacement.
        // Begin with the actual unpublished bank contents.
        (0..count / 2).map(|pair| {
            b.ins().load(
                types::F64X2,
                MemFlags::new(),
                source,
                first + pair as i32 * 16,
            )
        }).collect()
    }

    pub(in crate::native_artifact::program::codegen) fn bind_pairs(
        b: &mut FunctionBuilder<'_>,
        array: usize,
        admitted: Value,
        destination: Value,
        first: i32,
        mut values: Vec<Value>,
        split: bool,
    ) -> Self {
        if split {
            values = transpose_pairs(b, &values, true);
        }
        let pairs = values.into_iter()
            .map(|value| {
                let slot = b.declare_var(types::F64X2);
                b.def_var(slot, value);
                slot
            })
            .collect();
        Self {
            array,
            admitted,
            base: destination,
            first,
            pairs,
            split,
        }
    }

    pub(super) fn get_pair(&self, b: &mut FunctionBuilder<'_>, pair: i32) -> Value {
        b.use_var(self.pairs[pair as usize])
    }

    pub(super) fn set_pair(&self, b: &mut FunctionBuilder<'_>, pair: i32, value: Value) {
        b.def_var(self.pairs[pair as usize], value);
    }

    /// A returned register bank materializes once at the admitted terminal.
    pub(in crate::native_artifact::program::codegen) fn publish(
        &self,
        b: &mut FunctionBuilder<'_>,
    ) {
        let selected = b.create_block();
        let done = b.create_block();
        b.ins().brif(self.admitted, selected, &[], done, &[]);
        b.switch_to_block(selected);
        let mut values = self.pairs.iter().map(|&slot| b.use_var(slot)).collect::<Vec<_>>();
        if self.split {
            values = transpose_pairs(b, &values, false);
        }
        for (pair, value) in values.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), value, self.base, self.first + pair as i32 * 16);
        }
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
    }

    fn read(&self, b: &mut FunctionBuilder<'_>, offset: i32, packed: bool) -> Value {
        debug_assert!(!self.split);
        let locate = |offset: i32| {
            let relative = offset - self.first;
            if relative < 0 {
                return None;
            }
            self.pairs
                .get(relative as usize / 16)
                .map(|&slot| (slot, (relative % 16 / 8) as u8))
        };
        let left = locate(offset);
        if !packed {
            return if let Some((slot, lane)) = left {
                let values = b.use_var(slot);
                b.ins().extractlane(values, lane)
            } else {
                b.ins().load(types::F64, MemFlags::new(), self.base, offset)
            };
        }
        if let Some((slot, 0)) = left {
            return b.use_var(slot);
        }
        let right = locate(offset + 8);
        match (left, right) {
            (Some((left, 1)), Some((right, 0))) => {
                let left = b.use_var(left);
                let right = b.use_var(right);
                join_neighbors(b, left, right)
            }
            (None, Some((right, 0))) => {
                let left = b.ins().load(types::F64, MemFlags::new(), self.base, offset);
                let right = b.use_var(right);
                let right = b.ins().extractlane(right, 0);
                let joined = b.ins().scalar_to_vector(types::F64X2, left);
                b.ins().insertlane(joined, right, 1)
            }
            (Some((left, 1)), None) => {
                let left = b.use_var(left);
                let left = b.ins().extractlane(left, 1);
                let right = b
                    .ins()
                    .load(types::F64, MemFlags::new(), self.base, offset + 8);
                let joined = b.ins().scalar_to_vector(types::F64X2, left);
                b.ins().insertlane(joined, right, 1)
            }
            (None, None) => b
                .ins()
                .load(types::F64X2, MemFlags::new(), self.base, offset),
            _ => unreachable!("proved vector offsets use adjacent lanes"),
        }
    }
}

/// Convert between adjacent pairs and pairs whose lanes traverse two halves.
fn transpose_pairs(b: &mut FunctionBuilder<'_>, values: &[Value], split: bool) -> Vec<Value> {
    let half = values.len() / 2;
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let masks = [(0u8..8, 16u8..24), (8u8..16, 24u8..32)].map(|(low, high)| {
        b.func.dfg.immediates.push(ConstantData::from(low.chain(high).collect::<Vec<_>>()))
    });
    let mut transposed = values.to_vec();
    for index in 0..half {
        let halves = [index, index + half];
        let adjacent = [2 * index, 2 * index + 1];
        let (input, output) = if split { (halves, adjacent) } else { (adjacent, halves) };
        let [left, right] = input.map(|at| b.ins().bitcast(types::I8X16, flags, values[at]));
        for (at, mask) in output.into_iter().zip(masks) {
            let pair = b.ins().shuffle(left, right, mask);
            transposed[at] = b.ins().bitcast(types::F64X2, flags, pair);
        }
    }
    transposed
}

#[derive(Clone, Copy)]
pub(super) enum RegisterUse<'a> {
    Produce(&'a RegisterBank),
    Read {
        bank: &'a RegisterBank,
        matrix: usize,
    },
}

pub(super) struct Window<'a> {
    start: u64,
    count: u64,
    path: &'a CellPath,
    reads: Vec<Read>,
}

pub(super) fn index_value(
    index: &Index,
    coords: [u64; 2],
    binding: Option<(u32, u64)>,
) -> Option<u64> {
    match &index.expr {
        Expr::Coordinate(axis) => coords.get(*axis as usize).copied(),
        Expr::Constant(value) => Some(*value),
        Expr::Capture(id) => binding
            .filter(|(bound, _)| id == bound)
            .map(|(_, value)| value),
        Expr::Binary { op, left, right } => {
            let left = index_value(left, coords, binding)?;
            let right = index_value(right, coords, binding)?;
            match op {
                U64Add => left.checked_add(right),
                U64Sub => left.checked_sub(right),
                U64Mul => left.checked_mul(right),
                _ => None,
            }
        }
    }
}

impl Read {
    fn derive(
        operand: &Operand,
        [start, count]: [u64; 2],
        views: &[AdmittedView],
        target: usize,
        binding: Option<(u32, u64)>,
    ) -> Option<Self> {
        // Every cached load must come from a disjoint loan.
        if operand.matrix == target {
            return None;
        }
        let [index] = operand.indices.as_slice() else {
            return None;
        };
        if index.dependencies[1] {
            return None;
        }
        let [cells, rows, columns] = views.get(operand.matrix)?.geometry;
        if rows != 1 && columns != 1 {
            return None;
        }
        let offset = |at| {
            let ordinal = index_value(index, [start + at, 0], binding)?.checked_sub(1)?;
            if ordinal >= cells {
                return None;
            }
            i32::try_from(ordinal.checked_mul(8)?).ok()
        };
        let first = offset(0)?;
        let step = if count > 1 {
            offset(1)?.checked_sub(first)?
        } else {
            0
        };
        if !matches!(step, 0 | 8) {
            return None;
        }
        // Evaluate every checked subexpression at each reached cell. This
        // also proves both lanes of every packed load, including the tail.
        for at in 2..count {
            if i64::from(offset(at)?) != i64::from(first) + i64::from(step) * at as i64 {
                return None;
            }
        }
        Some(Self {
            matrix: operand.matrix,
            first,
            step,
        })
    }
}

impl<'a> Window<'a> {
    pub(super) fn derive(
        grid: &'a FixedCellWindows,
        views: &[AdmittedView],
        target: usize,
    ) -> Option<Vec<Self>> {
        let mut cost = 0;
        let binding = grid.binding.map(|id| (id, grid.columns));
        grid.windows
            .iter()
            .map(|tile| {
                let [width, height] = tile.count;
                if height != 1 || width == 0 {
                    return None;
                }
                cost += width.div_ceil(2) * (tile.path.values.len() as u64 + 4);
                if cost > NODE_BUDGET {
                    return None;
                }
                let reads = tile
                    .path
                    .reads
                    .iter()
                    .map(|operand| {
                        Read::derive(operand, [tile.start[0], width], views, target, binding)
                    })
                    .collect::<Option<Vec<_>>>()?;
                Some(Self {
                    start: tile.start[0],
                    count: width,
                    path: &tile.path,
                    reads,
                })
            })
            .collect()
    }

    pub(super) fn covers(&self) -> (i32, usize) {
        (((self.start - 1) * 8) as i32, self.count as usize)
    }

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        masks: Option<ResultMasks>,
        views: &[AdmittedView],
        destination: Value,
        registers: Option<RegisterUse<'_>>,
    ) -> Result<(), NativeCompileError> {
        let mut loaded = BTreeMap::new();
        // Within a disjoint fixed window, two already-required loads in the output packing can supply a shifted
        // pair with one contiguous register extraction.
        let packing = (((self.start - 1) % 2) * 8) as i32;
        let packed_reads: BTreeSet<_> =
            if cfg!(target_arch = "aarch64") && masks.is_none() && registers.is_none() {
                self.reads
                    .iter()
                    .filter(|read| read.step == 8 && read.first % 16 == packing)
                    .flat_map(|read| {
                        (0..self.count / 2).map(|pair| (read.matrix, read.first + 16 * pair as i32))
                    })
                    .collect()
            } else {
                BTreeSet::new()
            };
        for at in (0..self.count).step_by(2) {
            let vector = at + 1 < self.count;
            let result = evaluate(b, context.captures, self.path, vector, |b, index| {
                let read = &self.reads[index];
                let offset = read.first + read.step * at as i32;
                let packed = vector && read.step != 0;
                let source = views[read.matrix].words().0;
                let key = (read.matrix, offset, packed);
                let value = if let Some(&value) = loaded.get(&key) {
                    value
                } else {
                    let value = if let Some(RegisterUse::Read { bank, matrix }) = registers
                        && read.matrix == matrix
                    {
                        bank.read(b, offset, packed)
                    } else if packed
                        && offset % 16 != packing
                        && let Some(next) = offset.checked_add(8)
                        && packed_reads.contains(&(read.matrix, offset - 8))
                        && packed_reads.contains(&(read.matrix, next))
                    {
                        let [left, right] = [offset - 8, next].map(|at| {
                            *loaded.entry((read.matrix, at, true)).or_insert_with(|| {
                                b.ins().load(types::F64X2, MemFlags::new(), source, at)
                            })
                        });
                        join_neighbors(b, left, right)
                    } else {
                        let ty = if packed { types::F64X2 } else { types::F64 };
                        b.ins().load(ty, MemFlags::new(), source, offset)
                    };
                    loaded.insert(key, value);
                    value
                };
                if vector && !packed {
                    b.ins().splat(types::F64X2, value)
                } else {
                    value
                }
            })?;
            if let Some(masks) = masks {
                masks.push(b, result, vector);
            }
            let offset = ((self.start - 1 + at) * 8) as i32;
            if let Some(RegisterUse::Produce(bank)) = registers {
                b.def_var(bank.pairs[at as usize / 2], result);
            } else {
                b.ins().store(MemFlags::new(), result, destination, offset);
            }
        }
        Ok(())
    }
}

/// Concatenate the upper lane of the left pair with the lower lane of the right pair.
pub(super) fn join_neighbors(b: &mut FunctionBuilder<'_>, left: Value, right: Value) -> Value {
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let left = b.ins().bitcast(types::I8X16, flags, left);
    let right = b.ins().bitcast(types::I8X16, flags, right);
    let mask = b
        .func
        .dfg
        .immediates
        .push(ConstantData::from((8u8..24).collect::<Vec<_>>()));
    let joined = b.ins().shuffle(left, right, mask);
    b.ins().bitcast(types::F64X2, flags, joined)
}
