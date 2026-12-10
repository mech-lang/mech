//! Immutable use inventory and stopped reachability for one route discovery.
//! All selected rewrites are applied only after this inventory is retired.
mod reach;

use cranelift_codegen::dominator_tree::DominatorTree;
use cranelift_codegen::flowgraph::ControlFlowGraph;
use cranelift_codegen::ir::{Block, Function, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub(super) struct Uses {
    values: Vec<Vec<Block>>,
    reach: reach::Reachability,
}

impl Uses {
    pub fn new(f: &Function) -> Self {
        let mut values = vec![Vec::new(); f.dfg.num_values()];
        let blocks = f
            .layout
            .blocks()
            .map(|b| b.as_u32() as usize + 1)
            .max()
            .unwrap_or(0);
        let mut successors = vec![Vec::new(); blocks];
        for block in f.layout.blocks() {
            if let Some(last) = f.layout.last_inst(block) {
                successors[block.as_u32() as usize].extend(
                    f.dfg.insts[last]
                        .branch_destination(&f.dfg.jump_tables, &f.dfg.exception_tables)
                        .iter()
                        .map(|call| call.block(&f.dfg.value_lists).as_u32() as usize),
                );
            }
            for inst in f.layout.block_insts(block) {
                for value in f.dfg.inst_values(inst) {
                    let value = f.dfg.resolve_aliases(value);
                    let list = &mut values[value.as_u32() as usize];
                    if list.last() != Some(&block) {
                        list.push(block)
                    }
                }
            }
        }
        Self {
            values,
            reach: reach::Reachability::new(successors),
        }
    }

    pub fn live_outs(&self, target: Block) -> LiveOuts<'_> {
        LiveOuts {
            uses: self,
            target,
            reach: BTreeMap::new(),
        }
    }

    pub fn used_outside(&self, value: Value, blocks: &BTreeSet<Block>) -> bool {
        self.values[value.as_u32() as usize]
            .iter()
            .any(|block| !blocks.contains(block))
    }
}

// One target owns the per-definition-block rows. A fresh query cannot reuse
// another route's target, and the shared graph belongs to the same snapshot.
pub(super) struct LiveOuts<'a> {
    uses: &'a Uses,
    target: Block,
    reach: BTreeMap<Block, Arc<Vec<bool>>>,
}

impl LiveOuts<'_> {
    // Adding a transport phi introduces a new use on each original incoming
    // edge. A return to a predecessor outside the target's dominance region
    // must reach the original definition before it can supply that argument.
    pub fn available_on_incoming(
        &mut self,
        cfg: &ControlFlowGraph,
        dom: &DominatorTree,
        owner: Block,
    ) -> bool {
        cfg.pred_iter(self.target)
            .filter(|pred| pred.block != owner && !dom.block_dominates(self.target, pred.block))
            .all(|pred| {
                let reachable = self.reach.entry(owner).or_insert_with(|| {
                    self.uses
                        .reach
                        .reachable(self.target.as_u32() as usize, owner.as_u32() as usize)
                });
                !reachable[pred.block.as_u32() as usize]
            })
    }

    pub fn required(&mut self, dom: &DominatorTree, value: Value, owner: Block) -> Option<bool> {
        if owner == self.target {
            return Some(false);
        }
        let owner_dominates_target = dom.block_dominates(owner, self.target);
        let mut used = false;
        for &block in &self.uses.values[value.as_u32() as usize] {
            if block == owner || !dom.is_reachable(block) {
                continue;
            }
            if owner_dominates_target && dom.block_dominates(self.target, block) {
                // A simple entry-to-use path visits owner before target and
                // cannot visit owner again. Its suffix proves this use live.
                used = true;
                continue;
            }
            if !owner_dominates_target && dom.block_dominates(owner, block) {
                // A target-to-use path avoiding owner would contradict owner
                // dominance by joining an entry-to-target path avoiding it.
                continue;
            }
            let reachable = self.reach.entry(owner).or_insert_with(|| {
                self.uses
                    .reach
                    .reachable(self.target.as_u32() as usize, owner.as_u32() as usize)
            });
            if reachable[block.as_u32() as usize] {
                return None;
            }
        }
        Some(used)
    }
}
