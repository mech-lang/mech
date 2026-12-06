//! Copy a proved same-cell complement and fill the remaining literal cells.
use super::{FunctionBuilder, InstBuilder, MemFlags, Plan, Region, Value, types};
use crate::native_artifact::program::{
    codegen::numeric_map::fixed_geometry,
    prepare::numeric_maps::dots::{CellValue, FixedCellWindows},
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
        if grid.binding.is_some() {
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
        // Bound the straight-line stores. A dense fill has its own emitter.
        if cells == 0 || cells >= total || cells > 64 {
            return None;
        }
        Some(Self { columns, cells, patches })
    }

    pub(super) fn columns(&self) -> u64 {
        self.columns
    }

    /// The caller checked the exact grid and allocated a complete copy of base.
    pub(super) fn emit(&self, b: &mut FunctionBuilder<'_>, output: Value) -> u64 {
        for patch in &self.patches {
            let word = b.ins().iconst(types::I64, patch.bits as i64);
            let width = patch.count[0];
            let pairs = width / 2;
            let packed = (pairs != 0).then(|| b.ins().splat(types::I64X2, word));
            let [col, row] = patch.start.map(|one_based| one_based - 1);
            for y in row..row + patch.count[1] {
                let offset = ((y * self.columns + col) * 8) as i32;
                if let Some(packed) = packed {
                    for pair in 0..pairs {
                        b.ins().store(MemFlags::new(), packed, output, offset + (16 * pair) as i32);
                    }
                }
                if width % 2 != 0 {
                    b.ins().store(MemFlags::new(), word, output, offset + (16 * pairs) as i32);
                }
            }
        }
        self.cells
    }
}
