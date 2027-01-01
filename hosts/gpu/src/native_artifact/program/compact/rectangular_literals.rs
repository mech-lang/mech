//! Exact word fills for proved rectangular literals.
use super::{
    FunctionBuilder, InstBuilder, IntCC, Loop, MemFlags, Plan, Region, Value, one_based_end, types,
};
use crate::native_artifact::program::{
    codegen::numeric_map::fixed_geometry,
    prepare::numeric_maps::dots::{CellProgram, CellValue, FixedCellWindows},
};

#[derive(Clone)]
struct Patch {
    start: [u64; 2],
    count: [u64; 2],
    bits: u64,
}

#[derive(Clone)]
pub(super) struct LiteralPatches {
    columns: u64,
    cells: u64,
    patches: Vec<Patch>,
}

impl LiteralPatches {
    pub(super) fn derive(plan: &Plan, region: &Region) -> Option<Self> {
        let [base] = region.matrices.as_slice() else {
            return None;
        };
        let [total, rows, columns] =
            fixed_geometry(plan.values().get(base.value as usize)?.definition().body())?;
        // The fixed-window proof omits only exact same-cell reads of base.
        // A computed value, extra read, or current integer binding is not
        // a literal fill. Leave it in the checked map emitter.
        let grid = FixedCellWindows::derive(plan, region, [rows, columns], 0)?;
        if !grid.bindings.is_empty() {
            return None;
        }
        let mut cells = 0;
        let mut patches = Vec::new();
        for window in grid.windows {
            let [CellValue::Constant(bits)] = window.path.values.as_slice() else {
                return None;
            };
            if !window.path.reads.is_empty() || window.path.result != 0 {
                return None;
            }
            cells += window.count[0] * window.count[1];
            patches.push(Patch {
                start: window.start,
                count: window.count,
                bits: *bits,
            });
        }
        // The proof bounds the number of patches, independently of volume.
        // Dense fills use their own emitter.
        if cells == 0 || cells >= total {
            return None;
        }
        Some(Self {
            columns,
            cells,
            patches,
        })
    }

    pub(super) fn columns(&self) -> u64 {
        self.columns
    }

    /// The caller checked the exact grid and allocated a complete copy of base.
    pub(super) fn emit(&self, b: &mut FunctionBuilder<'_>, output: Value) -> u64 {
        for patch in &self.patches {
            let [col, row] = patch.start.map(|one_based| one_based - 1);
            let [width, height] = patch.count;
            let last = ((row + height - 1) * self.columns + col + width - 1) * 8;
            // Keep the existing direct-store budget. Larger patches share
            // the bounded uniform-fill loop, including its exact tail.
            if self.cells > 64 || last > i32::MAX as u64 {
                let offset = (row * self.columns + col) * 8;
                let start = b.ins().iadd_imm(output, offset as i64);
                if height == 1 || width == self.columns {
                    UniformRectangle::emit_run(b, start, width * height, patch.bits);
                } else {
                    let body = b.create_block();
                    let done = b.create_block();
                    let current = b.append_block_param(body, types::I64);
                    let remaining = b.append_block_param(body, types::I64);
                    let rows = b.ins().iconst(types::I64, height as i64);
                    b.ins().jump(body, &[start.into(), rows.into()]);
                    b.switch_to_block(body);
                    UniformRectangle::emit_run(b, current, width, patch.bits);
                    let left = b.ins().iadd_imm(remaining, -1);
                    let next = b.ins().iadd_imm(current, (self.columns * 8) as i64);
                    b.ins()
                        .brif(left, body, &[next.into(), left.into()], done, &[]);
                    b.switch_to_block(done);
                }
                continue;
            }
            let word = b.ins().iconst(types::I64, patch.bits as i64);
            let pairs = width / 2;
            let packed = (pairs != 0).then(|| b.ins().splat(types::I64X2, word));
            for y in row..row + height {
                let offset = ((y * self.columns + col) * 8) as i32;
                if let Some(packed) = packed {
                    for pair in 0..pairs {
                        b.ins()
                            .store(MemFlags::new(), packed, output, offset + (16 * pair) as i32);
                    }
                }
                if width % 2 != 0 {
                    b.ins()
                        .store(MemFlags::new(), word, output, offset + (16 * pairs) as i32);
                }
            }
        }
        self.cells
    }
}

/// The selected CFG yields one literal over the entire fixed grid. The
/// caller retains its original allocation, range and publication checks.
#[derive(Clone)]
pub(super) struct UniformRectangle {
    columns: u64,
    cells: u64,
    bits: u64,
}

impl UniformRectangle {
    fn derive(plan: &Plan, region: &Region) -> Option<Self> {
        let [1, _, rows] = region.rectangle.as_ref()?.fixed()? else {
            return None;
        };
        if !region.matrices.is_empty() {
            return None;
        }
        let Loop::Collection(generator) = plan.iterations().get(region.iteration as usize)? else {
            return None;
        };
        let last = one_based_end(plan, generator)?;
        let columns =
            plan.constants()
                .iter()
                .find_map(|constant| match constant.constant().data() {
                    mech_core::ValueData::U64(value) if constant.value().get() == last => {
                        Some(*value)
                    }
                    _ => None,
                })?;
        let cells = rows.checked_mul(columns)?;
        if cells == 0 || cells > (isize::MAX as u64 / 8) {
            return None;
        }
        let program = CellProgram::derive(plan, region)?;
        let [path] = program.paths.as_slice() else {
            return None;
        };
        let [CellValue::Constant(bits)] = path.values.as_slice() else {
            return None;
        };
        if !path.reads.is_empty() || !path.predicates.is_empty() || path.result != 0 {
            return None;
        }
        Some(Self {
            columns,
            cells,
            bits: *bits,
        })
    }

    fn emit(&self, b: &mut FunctionBuilder<'_>, output: Value) -> u64 {
        Self::emit_run(b, output, self.cells, self.bits);
        self.cells
    }

    fn emit_run(b: &mut FunctionBuilder<'_>, output: Value, cells: u64, bits: u64) {
        // Eight stores cover a 128-byte block and share one backedge. The
        // exact fixed remainder uses direct stores after the block loop.
        const LANES_PER_BLOCK: u64 = 16;
        let word = b.ins().iconst(types::I64, bits as i64);
        let packed = (cells >= 2).then(|| b.ins().splat(types::I64X2, word));
        let mut tail = output;
        let mut remaining = cells;
        if cells >= 2 * LANES_PER_BLOCK {
            let count = cells / LANES_PER_BLOCK * LANES_PER_BLOCK;
            let end = b.ins().iadd_imm(output, (count * 8) as i64);
            let body = b.create_block();
            let done = b.create_block();
            let ptr = b.append_block_param(body, types::I64);
            b.ins().jump(body, &[output.into()]);
            b.switch_to_block(body);
            let vector = packed.expect("packed uniform block");
            for at in 0..LANES_PER_BLOCK / 2 {
                b.ins()
                    .store(MemFlags::new(), vector, ptr, (at * 16) as i32);
            }
            let next = b.ins().iadd_imm(ptr, (LANES_PER_BLOCK * 8) as i64);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
            b.ins().brif(more, body, &[next.into()], done, &[]);
            b.switch_to_block(done);
            tail = end;
            remaining -= count;
        }
        if let Some(packed) = packed {
            for at in 0..remaining / 2 {
                b.ins()
                    .store(MemFlags::new(), packed, tail, (at * 16) as i32);
            }
        }
        if remaining % 2 != 0 {
            b.ins()
                .store(MemFlags::new(), word, tail, ((remaining - 1) * 8) as i32);
        }
    }
}

#[derive(Clone)]
pub(super) enum RectangularLiteral {
    Uniform(UniformRectangle),
    Complement(LiteralPatches),
}

impl RectangularLiteral {
    pub(super) fn derive(plan: &Plan, region: &Region) -> Option<Self> {
        UniformRectangle::derive(plan, region)
            .map(Self::Uniform)
            .or_else(|| LiteralPatches::derive(plan, region).map(Self::Complement))
    }

    pub(super) fn columns(&self) -> u64 {
        match self {
            Self::Uniform(grid) => grid.columns,
            Self::Complement(grid) => grid.columns(),
        }
    }

    pub(super) fn emit(&self, b: &mut FunctionBuilder<'_>, output: Value) -> u64 {
        match self {
            Self::Uniform(grid) => grid.emit(b, output),
            Self::Complement(grid) => grid.emit(b, output),
        }
    }
}
