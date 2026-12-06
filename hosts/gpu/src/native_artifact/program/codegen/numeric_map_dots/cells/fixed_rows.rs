//! Straight-line rows for exact, short rectangular map windows.
use super::*;
use crate::native_artifact::program::codegen::numeric_phase_reductions::AdmittedView;
use cranelift_codegen::ir::BlockArg;

// Limit expanded source nodes, stores and result checking across all rows
// emitted once per map. The outer loop still traverses the selected height.
pub(super) const NODE_BUDGET: u64 = 256;

type Selector = Option<(u32, u64)>;

pub(super) fn span(
    index: &Index,
    axis: usize,
    [start, count]: [u64; 2],
    extent: u64,
    binding: Selector,
) -> Option<[u64; 2]> {
    if index.dependencies[1 - axis] {
        return None;
    }
    let position = |at| {
        let mut coords = [0; 2];
        coords[axis] = start.checked_add(at)?;
        let ordinal = fixed_line::index_value(index, coords, binding)?.checked_sub(1)?;
        (ordinal < extent).then_some(ordinal)
    };
    let first = position(0)?;
    let step = if count > 1 {
        position(1)?.checked_sub(first)?
    } else {
        0
    };
    if step > 1 {
        return None;
    }
    for at in 2..count {
        if position(at)? != first + step * at {
            return None;
        }
    }
    Some([first, step])
}

struct Read {
    matrix: usize,
    row: [i64; 2],
    column: [i32; 2],
}

impl Read {
    fn derive(
        operand: &Operand,
        start: [u64; 2],
        count: [u64; 2],
        geometries: &[[u64; 3]],
        binding: Selector,
    ) -> Option<Self> {
        let [row, column] = operand.indices.as_slice() else {
            return None;
        };
        let &[_, rows, columns] = geometries.get(operand.matrix)?;
        let [y, dy] = span(row, 1, [start[1], count[1]], rows, binding)?;
        let [x, dx] = span(column, 0, [start[0], count[0]], columns, binding)?;
        let pitch = columns.checked_mul(8)?;
        let row = [
            i64::try_from(y.checked_mul(pitch)?).ok()?,
            i64::try_from(dy * pitch).ok()?,
        ];
        let column = [i32::try_from(x.checked_mul(8)?).ok()?, (dx * 8) as i32];
        i32::try_from((x + dx * (count[0] - 1)).checked_mul(8)?).ok()?;
        Some(Self {
            matrix: operand.matrix,
            row,
            column,
        })
    }
}

pub(super) struct Window<'a> {
    start: [u64; 2],
    count: [u64; 2],
    path: &'a CellPath,
    reads: Vec<Read>,
}

impl<'a> Window<'a> {
    pub(super) fn derive(
        start: [u64; 2],
        count: [u64; 2],
        path: &'a CellPath,
        geometries: &[[u64; 3]],
        binding: Selector,
        budget: &mut u64,
    ) -> Option<Self> {
        let [width, height] = count;
        if width < 2 || height < 2 {
            return None;
        }
        let cost = width.div_ceil(2) * (path.values.len() as u64 + 4);
        if cost > *budget {
            return None;
        }
        let reads = path
            .reads
            .iter()
            .map(|operand| Read::derive(operand, start, count, geometries, binding))
            .collect::<Option<Vec<_>>>()?;
        *budget -= cost;
        Some(Self {
            start,
            count,
            path,
            reads,
        })
    }

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        context: &Context<'_>,
        masks: Option<ResultMasks>,
        views: &[AdmittedView],
        columns: u64,
        destination: Value,
    ) -> Result<(), NativeCompileError> {
        let rows = b.create_block();
        let finished = b.create_block();
        let remaining = b.append_block_param(rows, types::I64);
        let pitch = columns as i64 * 8;
        let first_row = (self.start[1] as i64 - 1) * pitch;
        let first_col = (self.start[0] as i64 - 1) * 8;
        let count = b.ins().iconst(types::I64, self.count[1] as i64);
        let output_start = b.ins().iadd_imm(destination, first_row + first_col);
        let output = b.append_block_param(rows, types::I64);
        let mut initial = vec![count.into(), output_start.into()];
        let mut advances = vec![(output, pitch)];

        // A row base is an induction value. Keep its fixed displacement out
        // of every cell address and share it among identical input streams.
        let mut origins = BTreeMap::new();
        let bases = self
            .reads
            .iter()
            .map(|read| {
                *origins.entry((read.matrix, read.row)).or_insert_with(|| {
                    let [first, step] = read.row;
                    let source = views[read.matrix].words().0;
                    let origin = b.ins().iadd_imm(source, first);
                    if step == 0 {
                        origin
                    } else {
                        let current = b.append_block_param(rows, types::I64);
                        initial.push(origin.into());
                        advances.push((current, step));
                        current
                    }
                })
            })
            .collect::<Vec<_>>();
        b.ins().jump(rows, &initial);
        b.switch_to_block(rows);

        // The fixed-window proof permits aliasing the destination at only
        // the current cell. All reads of a pair occur before its store.
        let mut loaded = BTreeMap::new();
        for at in (0..self.count[0]).step_by(2) {
            let vector = at + 1 < self.count[0];
            let value = evaluate(b, context.captures, self.path, vector, |b, index| {
                let read = &self.reads[index];
                let [first, step] = read.column;
                let offset = first + step * at as i32;
                let packed = vector && step == 8;
                let base = bases[index];
                let value = *loaded.entry((base, offset, packed)).or_insert_with(|| {
                    let kind = if packed { types::F64X2 } else { types::F64 };
                    b.ins().load(kind, MemFlags::new(), base, offset)
                });
                if vector && !packed {
                    b.ins().splat(types::F64X2, value)
                } else {
                    value
                }
            })?;
            if let Some(masks) = masks {
                masks.push(b, value, vector);
            }
            b.ins()
                .store(MemFlags::new(), value, output, (at * 8) as i32);
        }

        let remaining = b.ins().iadd_imm(remaining, -1);
        let mut next = vec![remaining.into()];
        next.extend(advances.into_iter().map(|(base, step)| {
            let address = b.ins().iadd_imm(base, step);
            BlockArg::from(address)
        }));
        b.ins().brif(remaining, rows, &next, finished, &[]);
        b.switch_to_block(finished);
        Ok(())
    }
}
