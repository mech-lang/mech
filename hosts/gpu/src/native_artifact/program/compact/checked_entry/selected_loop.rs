use super::{
    invalid, loop_regions,
    provenance::{HEADER, LATCH, SITE_MASK},
};
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::ir::{Block, Function, Opcode};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub(super) struct Cycle {
    pub id: u32,
    pub header: Block,
    pub latch: Block,
    pub parent: Option<u32>,
}
impl Cycle {
    pub fn edge(self, from: Block, to: Block) -> bool {
        from == self.latch && to == self.header
    }
}
pub(super) struct Selected {
    pub order: Vec<Block>,
    pub cycles: Vec<Cycle>,
    pub scopes: BTreeMap<Block, u32>,
}
fn order(f: &Function, entry: Block, cut: &BTreeSet<(Block, Block)>) -> Option<Vec<Block>> {
    let mut path = BTreeSet::new();
    let mut done = BTreeSet::new();
    let mut result = Vec::new();
    let mut stack = vec![(entry, false)];
    while let Some((b, exit)) = stack.pop() {
        if done.contains(&b) {
            continue;
        }
        if exit {
            path.remove(&b);
            done.insert(b);
            result.push(b)
        } else {
            if !path.insert(b) {
                return None;
            }
            stack.push((b, true));
            stack.extend(
                f.block_successors(b)
                    .filter(|&next| !cut.contains(&(b, next)))
                    .map(|n| (n, false)),
            );
        }
    }
    Some(result)
}
pub(super) fn selected(
    f: &Function,
    entry: Block,
) -> Result<Selected, NativeCompileError> {
    if let Some(blocks) = order(f, entry, &BTreeSet::new()) {
        if blocks.iter().any(|&block| {
            f.layout
                .block_insts(block)
                .any(|inst| matches!(f.srcloc(inst).bits() & !SITE_MASK, HEADER | LATCH))
        }) {
            return Err(invalid(
                "unexpected loop marker in an acyclic generated function",
            ));
        }
        return Ok(Selected { order: blocks, cycles: Vec::new(), scopes: BTreeMap::new() });
    }
    let mut headers = BTreeMap::new();
    let mut latches = BTreeMap::new();
    let mut graph = BTreeMap::new();
    let mut all = BTreeSet::new();
    let mut todo = vec![entry];
    while let Some(b) = todo.pop() {
        if !all.insert(b) {
            continue;
        }
        let edges: Vec<_> = f.block_successors(b).collect();
        todo.extend(edges.iter().copied());
        graph.insert(b, edges);
        let terminator = f
            .layout
            .last_inst(b)
            .ok_or_else(|| invalid("empty generated control block"))?;
        for inst in f.layout.block_insts(b) {
            let bits = f.srcloc(inst).bits();
            let slot = match bits & !SITE_MASK {
                HEADER if inst == terminator => &mut headers,
                LATCH if inst == terminator && f.dfg.insts[inst].opcode() == Opcode::Jump => {
                    &mut latches
                }
                HEADER | LATCH => {
                    return Err(invalid(
                        "generated loop provenance moved off its control edge",
                    ));
                }
                _ => continue,
            };
            if slot.insert(bits & SITE_MASK, b).is_some() {
                return Err(invalid("duplicated generated loop marker"));
            }
        }
    }
    if headers.is_empty() || !headers.keys().eq(latches.keys()) {
        return Err(invalid(
            "generated cycle lacks certified header or backedge",
        ));
    }
    let mut pairs = BTreeMap::new();
    let mut cuts = BTreeSet::new();
    for (&id, &header) in &headers {
        let latch = latches[&id];
        if !f.block_successors(latch).eq([header]) {
            return Err(invalid(
                "generated backedge does not target its certified header",
            ));
        }
        pairs.insert(id, (header, latch));
        cuts.insert((latch, header));
    }
    let regions = loop_regions::verify(entry, &graph, &pairs).map_err(invalid)?;
    let cycles = pairs
        .into_iter()
        .map(|(id, (header, latch))| {
            debug_assert!(regions.blocks[&id].contains(&header));
            Cycle {
                id,
                header,
                latch,
                parent: regions.parents[&id],
            }
        })
        .collect();
    let blocks = order(f, entry, &cuts).ok_or_else(|| invalid("additional generated CFG cycle"))?;
    let mut scopes = BTreeMap::new();
    let mut by_depth = regions.blocks.iter().collect::<Vec<_>>();
    by_depth.sort_by_key(|(_, body)| std::cmp::Reverse(body.len()));
    for (&id, region) in by_depth {
        scopes.extend(region.iter().map(|&block| (block, id)));
    }
    Ok(Selected { order: blocks, cycles, scopes })
}
