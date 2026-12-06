//! Straight-line rows for exact, short rectangular map windows.
use super::*;
use crate::native_artifact::program::codegen::numeric_phase_reductions::AdmittedView;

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
        views: &[AdmittedView],
        binding: Selector,
    ) -> Option<Self> {
        let [row, column] = operand.indices.as_slice() else {
            return None;
        };
        let [_, rows, columns] = views.get(operand.matrix)?.geometry;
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
        views: &[AdmittedView],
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
            .map(|operand| Read::derive(operand, start, count, views, binding))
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
        masks: ResultMasks,
        views: &[AdmittedView],
        columns: u64,
        destination: Value,
    ) -> Result<(), NativeCompileError> {
        let rows = b.create_block();
        let finished = b.create_block();
        let row = b.append_block_param(rows, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(rows, &[zero.into()]);
        b.switch_to_block(rows);

        let pitch = columns as i64 * 8;
        let first_row = (self.start[1] as i64 - 1) * pitch;
        let first_col = (self.start[0] as i64 - 1) * 8;
        let output = b.ins().iadd_imm(destination, first_row + first_col);
        let displacement = b.ins().imul_imm(row, pitch);
        let output = b.ins().iadd(output, displacement);

        let mut origins = BTreeMap::new();
        let bases = self
            .reads
            .iter()
            .map(|read| {
                *origins.entry((read.matrix, read.row)).or_insert_with(|| {
                    let [first, step] = read.row;
                    let source = views[read.matrix].words().0;
                    let source = b.ins().iadd_imm(source, first);
                    if step == 0 {
                        source
                    } else {
                        let displacement = b.ins().imul_imm(row, step);
                        b.ins().iadd(source, displacement)
                    }
                })
            })
            .collect::<Vec<_>>();

        // The fixed-window proof permits aliasing the destination at only
        // the current cell. All reads of a pair occur before its store.
        let mut loaded = BTreeMap::new();
        for at in (0..self.count[0]).step_by(2) {
            let vector = at + 1 < self.count[0];
            let value = evaluate(b, context, self.path, vector, |b, index| {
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
            masks.push(b, value, vector);
            b.ins()
                .store(MemFlags::new(), value, output, (at * 8) as i32);
        }

        let next = b.ins().iadd_imm(row, 1);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, self.count[1] as i64);
        b.ins().brif(more, rows, &[next.into()], finished, &[]);
        b.switch_to_block(finished);
        Ok(())
    }
}
