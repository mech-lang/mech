//! Schedule two alternating immutable-input maps one layer apart.
//! The phase owns both destinations and validates its final bank before
//! publication. A layer is one row, or one rectangle at a periodic pitch.
use super::*;
use crate::native_artifact::program::prepare::numeric_maps::dots::FixedCellWindows;

struct Stage {
    grid: FixedCellWindows,
    geometries: Vec<[u64; 3]>,
}

impl Stage {
    fn window(&self) -> Option<Window<'_>> {
        let [tile] = self.grid.windows.as_slice() else { return None; };
        let mut budget = NODE_BUDGET;
        Window::derive(
            tile.start, tile.count, &tile.path, [tile.pitch, tile.repetitions],
            &self.geometries, &self.grid.bindings, &mut budget,
        )
    }
}

pub(in crate::native_artifact::program::codegen) struct LayerPair {
    pub sites: [usize; 2],
    pub arrays: [usize; 2],
    pub selectors: BTreeMap<u32, u64>,
    stages: [Stage; 2],
    layers: u64,
    step: u64,
}

impl LayerPair {
    /// The caller has proved matching update domains, source-bank identity,
    /// alternating visits and propagation of any failed finite check. Prove
    /// both the forward dependence and the lifetime of the old result here.
    pub(in crate::native_artifact::program::codegen) fn derive(
        sites: [usize; 2],
        arrays: [usize; 2],
        selectors: BTreeMap<u32, u64>,
        grids: [(FixedCellWindows, Vec<[u64; 3]>); 2],
    ) -> Option<Self> {
        let stages = grids.map(|(grid, geometries)| Stage { grid, geometries });
        let [tile] = stages[0].grid.windows.as_slice() else { return None; };
        let (layers, step) = if tile.repetitions == 1 {
            (tile.count[1], 1)
        } else {
            if tile.pitch < tile.count[1] { return None; }
            (tile.repetitions, tile.pitch)
        };
        if layers < 2 { return None; }
        for stage in &stages {
            let w = stage.window()?;
            let stride = stage.grid.columns.checked_mul(8)?;
            let first = (w.start[1] - 1).checked_mul(stride)?;
            let distance = step.checked_mul(stride)?;
            // Keep fully expanded rows on their existing schedule.
            w.stream_pairs?;
            if w.path.values.iter().any(|node| matches!(node, CellValue::Capture(_)))
                || w.reads.iter().any(|r| r.row[1] != stride as i64
                    || (r.row[0] as u64).abs_diff(first) > distance)
            {
                return None;
            }
        }
        Some(Self { sites, arrays, selectors, stages, layers, step })
    }

    pub(in crate::native_artifact::program::codegen) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        source: Value,
        scratch: Value,
        output: Value,
        miss: Block,
    ) -> Result<(), NativeCompileError> {
        let captures = BTreeMap::new();
        let context = Context {
            plan, captures: &captures, slow: miss, arithmetic: miss, maximum: None,
            loops: std::cell::RefCell::new(Vec::new()),
        };
        let [a, b_stage] = &self.stages;
        let first = a.window().ok_or_else(|| backend("lost first layer proof"))?;
        let second = b_stage.window().ok_or_else(|| backend("lost second layer proof"))?;
        let head = b.create_block();
        let produce = b.create_block();
        let ready = b.create_block();
        let consume = b.create_block();
        let advance = b.create_block();
        let done = b.create_block();
        let index = b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(head, &[zero.into()]);
        b.switch_to_block(head);
        let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, index, self.layers as i64);
        b.ins().brif(more, produce, &[], ready, &[]);
        b.switch_to_block(produce);
        let at = b.ins().imul_imm(index, self.step as i64);
        first.stream(b, &context, None, |_| source, a.grid.columns, scratch, first.packed_pairs, Some(at))?;
        b.ins().jump(ready, &[]);
        b.switch_to_block(ready);
        // Input layer i-1 has now had its last possible read by stage
        // one. Its replacement needs at most layer i from stage one.
        // The final iteration only drains the consumer.
        b.ins().brif(index, consume, &[], advance, &[]);
        b.switch_to_block(consume);
        let previous = b.ins().iadd_imm(index, -1);
        let at = b.ins().imul_imm(previous, self.step as i64);
        second.stream(b, &context, None, |_| scratch, b_stage.grid.columns, output, second.packed_pairs, Some(at))?;
        b.ins().jump(advance, &[]);
        b.switch_to_block(advance);
        let next = b.ins().iadd_imm(index, 1);
        b.ins().brif(more, head, &[next.into()], done, &[]);
        b.switch_to_block(done);
        Ok(())
    }
}
