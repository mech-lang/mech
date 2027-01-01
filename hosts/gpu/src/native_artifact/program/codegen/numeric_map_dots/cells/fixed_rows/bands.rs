//! Interchange a closed sequence of private map passes with a row-band loop.
//! The source sites still perform admission, scalar control and logical debits.
//! Delay only arithmetic whose inputs are stable until the last writer.
use super::*;
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::{
    codegen::{numeric_phase_maps::fixed_grid, numeric_phase_reductions::BankViews},
    prepare::{
        numeric_maps::dots::FixedCellWindows,
        readonly_numeric::{Operation, Proof},
    },
};
use mech_engine::native_artifact::{NativeBufferFrames, NativeTailLoop};

struct Stage {
    roots: Vec<usize>,
    target: usize,
    grid: FixedCellWindows,
    geometry: Vec<[u64; 3]>,
    interior: usize,
}

impl Stage {
    fn window(&self) -> Option<Window<'_>> {
        let w = self.grid.windows.get(self.interior)?;
        let mut budget = NODE_BUDGET;
        Window::derive(
            w.start,
            w.count,
            &w.path,
            [w.pitch, w.repetitions],
            &self.geometry,
            &self.grid.bindings,
            &mut budget,
        )
    }

    fn root(&self) -> usize {
        self.roots[self.target]
    }
}

pub(in crate::native_artifact::program::codegen) struct RowBands {
    pub sites: Vec<usize>,
    stages: Vec<Stage>,
    bases: BTreeMap<usize, Value>,
    height: i64,
    depth: i64,
}

impl RowBands {
    /// Requires the persistent-results proof: distinct initialized private
    /// banks, one fixed writer each, no external observations or alternate
    /// writes, and replay from intact inputs on any unsuccessful exit.
    pub fn derive(
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        plan: &Plan,
        frames: &NativeBufferFrames,
        tail: &NativeTailLoop,
        proof: &Proof,
        terminal: usize,
        banks: &BankViews,
    ) -> Option<Self> {
        if !cfg!(all(target_arch = "aarch64", target_os = "macos")) {
            return None;
        }
        let sites = stencil_pair::writer_order(plan, frames, tail, proof, terminal)?;
        let mut stages = Vec::new();
        let mut writers = BTreeMap::new();
        let mut bytes = 0u64;
        let mut height = 0u64;
        for (i, &site) in sites.iter().enumerate() {
            let Operation::Map { replacement } = proof.action(site)? else {
                return None;
            };
            let (target, grid) = fixed_grid(plan, replacement)?;
            let roots = &replacement.arrays;
            let geometry = roots
                .iter()
                .zip(&replacement.source.region.matrices)
                .map(|(&root, child)| {
                    banks.proved_geometry(plan, proof, root, child).or_else(|| {
                        AdmittedView::capture_geometry(plan, &proof.arrays[root], child, true)
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            let mut interior = None;
            for (index, tile) in grid.windows.iter().enumerate() {
                // Keep immutable boundary reads at their original site.
                // No earlier stage may need an old value from this bank
                // if any such boundary can be overwritten ahead of it.
                match tile.path.values.as_slice() {
                    [CellValue::Constant(_)] => continue,
                    [CellValue::Read(read)]
                        if proof.arrays[roots[tile.path.reads[*read].matrix]]
                            .immutable_capture() =>
                    {
                        continue;
                    }
                    _ => {}
                }
                if interior.replace(index).is_some()
                    || tile.repetitions != 1
                    || tile
                        .path
                        .values
                        .iter()
                        .any(|v| matches!(v, CellValue::Capture(_)))
                {
                    return None;
                }
            }
            let interior = interior?;
            let tile = &grid.windows[interior];
            let stride = grid.columns.checked_mul(8)?;
            bytes = bytes.checked_add(stride)?;
            height = height.max(tile.count[1]);
            if writers
                .insert(roots[target], (i, tile.start[1] - 1, stride))
                .is_some()
            {
                return None;
            }
            stages.push(Stage {
                roots: roots.clone(),
                target,
                grid,
                geometry,
                interior,
            });
        }
        let depth = crate::native_artifact::program::codegen::numeric_schedule::SHARED_PANEL_BYTES
            .checked_div(bytes)?;
        if depth == 0 || depth >= height {
            return None;
        }
        let mut shared = false;
        for (i, stage) in stages.iter().enumerate() {
            let window = stage.window()?;
            window.stream_pairs?;
            for read in &window.reads {
                let root = stage.roots[read.matrix];
                let &(j, start, stride) = writers.get(&root)?;
                if read.row[1] != i64::try_from(stride).ok()? {
                    return None;
                }
                // At reader ordinal t, the writer ordinal is t + delta,
                // with delta constant over every row. New values must be
                // produced by this band or earlier, old values overwritten
                // by this band or later. Within a band preserve site order.
                let first = u64::try_from(read.row[0]).ok()? / stride;
                if j < i {
                    if first > start {
                        return None;
                    }
                } else if j > i {
                    if first < start || stages[j].grid.windows.len() != 1 {
                        return None;
                    }
                } else if first != start
                    || read.column[1] != 8
                    || u64::try_from(read.column[0]).ok()? != (window.start[0] - 1) * 8
                {
                    return None;
                }
                shared |= j != i;
            }
        }
        if !shared {
            return None;
        }
        let bases = writers
            .keys()
            .map(|&root| (root, words.read(b, shadow + proof.view(root))))
            .collect();
        Some(Self {
            sites,
            stages,
            bases,
            height: height as i64,
            depth: depth as i64,
        })
    }

    pub fn last(&self, site: usize) -> bool {
        self.sites.last() == Some(&site)
    }

    /// Check the current views even across carrier moves. A mismatch
    /// discards all partial private work, as for a failed selector guard.
    pub fn guard(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        site: usize,
        miss: Block,
    ) -> Result<usize, NativeCompileError> {
        let i = self
            .sites
            .iter()
            .position(|&s| s == site)
            .ok_or_else(|| backend("banded phase lost a writer"))?;
        let stage = &self.stages[i];
        for &root in &stage.roots {
            if let Some(&base) = self.bases.get(&root) {
                let current = words.read(b, shadow + proof.view(root));
                let same = b.ins().icmp(IntCC::Equal, current, base);
                require(b, same, miss);
            }
        }
        Ok(stage.interior)
    }

    pub fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        miss: Block,
    ) -> Result<(), NativeCompileError> {
        let captures = BTreeMap::new();
        let context = Context {
            plan,
            captures: &captures,
            slow: miss,
            arithmetic: miss,
            maximum: None,
            loops: std::cell::RefCell::new(Vec::new()),
        };
        let head = b.create_block();
        let done = b.create_block();
        let first = b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(head, &[zero.into()]);
        b.switch_to_block(head);
        let limit = b.ins().iadd_imm(first, self.depth);
        for stage in &self.stages {
            let window = stage
                .window()
                .ok_or_else(|| backend("banded phase lost a row span"))?;
            window.stream(
                b,
                &context,
                None,
                |index| self.bases[&stage.roots[index]],
                stage.grid.columns,
                self.bases[&stage.root()],
                stage.target,
                None,
                Some((first, limit)),
            )?;
        }
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, limit, self.height);
        b.ins().brif(more, head, &[limit.into()], done, &[]);
        b.switch_to_block(done);
        Ok(())
    }
}
