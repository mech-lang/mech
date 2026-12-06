//! Unroll small, source-proved vector windows with exact input displacements.
use super::*;
use crate::native_artifact::program::{
    codegen::numeric_phase_reductions::AdmittedView, prepare::numeric_maps::dots::FixedCellWindows,
};
use NativeScalarOp::{U64Add, U64Mul, U64Sub};

// Each pair emits the cell DAG, a finite mask and a store. Limit the
// estimated code size for the entire map before expanding any of it.
const NODE_BUDGET: u64 = 192;

struct Read {
    matrix: usize,
    first: i32,
    step: i32,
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

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        masks: Option<ResultMasks>,
        views: &[AdmittedView],
        destination: Value,
    ) -> Result<(), NativeCompileError> {
        let mut loaded = BTreeMap::new();
        for at in (0..self.count).step_by(2) {
            let vector = at + 1 < self.count;
            let result = evaluate(b, context, self.path, vector, |b, index| {
                let read = &self.reads[index];
                let offset = read.first + read.step * at as i32;
                let packed = vector && read.step != 0;
                let value = *loaded
                    .entry((read.matrix, offset, packed))
                    .or_insert_with(|| {
                        let source = views[read.matrix].words().0;
                        let ty = if packed { types::F64X2 } else { types::F64 };
                        b.ins().load(ty, MemFlags::new(), source, offset)
                    });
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
            b.ins().store(MemFlags::new(), result, destination, offset);
        }
        Ok(())
    }
}
