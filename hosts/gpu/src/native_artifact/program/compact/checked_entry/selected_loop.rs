use super::{
    invalid, loop_regions,
    provenance::{HEADER, LATCH, SITE_MASK},
    resources::LoopAnchor,
};
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::ir::{Block, BlockArg, Function, InstructionData, Opcode};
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

fn identity_jump(f: &Function, block: Block) -> Option<Block> {
    let mut instructions = f.layout.block_insts(block);
    let jump = instructions.next()?;
    if instructions.next().is_some() {
        return None;
    }
    let InstructionData::Jump { destination, .. } = &f.dfg.insts[jump] else {
        return None;
    };
    destination.args(&f.dfg.value_lists).eq(
        f.dfg.block_params(block).iter().copied().map(BlockArg::Value),
    ).then(|| destination.block(&f.dfg.value_lists))
}

fn follows_identity_jumps(f: &Function, mut from: Block, to: Block, mark: Block) -> bool {
    let mut visited = BTreeSet::new();
    while from != to && visited.insert(from) {
        if from != mark && f.layout.block_insts(from).any(|inst| {
            matches!(f.srcloc(inst).bits() & !SITE_MASK, HEADER | LATCH)
        }) {
            return false;
        }
        let Some(next) = identity_jump(f, from) else {
            return false;
        };
        from = next;
    }
    from == to
}

fn retained_header(f: &Function, anchor: Block, latch: Block) -> Option<Block> {
    let mut targets = f.block_successors(latch);
    let target = targets.next()?;
    if targets.next().is_some() {
        return None;
    }
    // Jump threading can leave the marker on an old forwarding block or
    // add a forwarding block on the retained backedge. Only identity
    // transport can relate either block to the actual natural-loop header.
    (follows_identity_jumps(f, anchor, target, anchor)
        || follows_identity_jumps(f, target, anchor, anchor))
        .then_some(target)
}

pub(super) fn selected(
    f: &Function,
    entry: Block,
) -> Result<Selected, NativeCompileError> {
    selected_with_anchors(f, entry, &[])
}

pub(super) fn selected_with_anchors(
    f: &Function,
    entry: Block,
    outlines: &[LoopAnchor],
) -> Result<Selected, NativeCompileError> {
    if let Some(blocks) = order(f, entry, &BTreeSet::new()) {
        if !outlines.is_empty() || blocks.iter().any(|&block| {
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
    for anchor in outlines {
        let Some(latch) = f.layout.inst_block(anchor.latch)
            .filter(|&latch| all.contains(&latch) && f.layout.last_inst(latch) == Some(anchor.latch))
            .filter(|_| f.dfg.insts[anchor.latch].opcode() == Opcode::Jump)
        else {
            return Err(invalid("selected outlined loop lost its marked backedge"));
        };
        if !all.contains(&anchor.header)
            || headers.insert(anchor.source, anchor.header).is_some()
            || latches.insert(anchor.source, latch).is_some()
        {
            return Err(invalid("selected outlined loop lost its source header"));
        }
    }
    if headers.is_empty() || !headers.keys().eq(latches.keys()) {
        let missing_headers = latches.keys().filter(|id| !headers.contains_key(id));
        let missing_latches = headers.keys().filter(|id| !latches.contains_key(id));
        eprintln!(
            "compact-stage: selected loops have {} headers and {} backedges, missing headers {:?}, missing backedges {:?}",
            headers.len(), latches.len(), missing_headers.collect::<Vec<_>>(),
            missing_latches.collect::<Vec<_>>(),
        );
        return Err(invalid(
            "generated cycle lacks certified header or backedge",
        ));
    }
    let mut pairs = BTreeMap::new();
    let mut cuts = BTreeSet::new();
    for (&id, &anchor) in &headers {
        let latch = latches[&id];
        let Some(header) = retained_header(f, anchor, latch) else {
            eprintln!("compact-stage: selected loop {id} header {anchor} latch {latch} targets {:?}", graph[&latch]);
            for block in std::iter::once(anchor).chain(graph[&latch].iter().copied()) {
                let operations: Vec<_> = f.layout.block_insts(block)
                    .map(|inst| f.dfg.insts[inst].opcode())
                    .collect();
                eprintln!("compact-stage: selected {block} operations {operations:?} targets {:?}", graph[&block]);
            }
            return Err(invalid(
                "generated backedge does not target its certified header",
            ));
        };
        if headers.iter().any(|(&other, &marked)| other != id && marked == header) {
            return Err(invalid("generated loops share the selected header"));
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

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{InstBuilder, SourceLoc, types};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn only_identity_forwarding_can_move_a_selected_loop_header() {
        for replace_argument in [false, true] {
            let mut function = Function::new();
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut function, &mut frontend);
            let entry = b.create_block();
            let anchor = b.create_block();
            let header = b.create_block();
            let latch = b.create_block();
            let exit = b.create_block();
            let forwarded = b.append_block_param(anchor, types::I64);
            let remaining = b.append_block_param(header, types::I64);
            b.switch_to_block(entry);
            let count = b.ins().iconst(types::I64, 2);
            b.ins().jump(anchor, &[count.into()]);
            b.switch_to_block(anchor);
            let argument = if replace_argument { count } else { forwarded };
            let header_jump = b.ins().jump(header, &[argument.into()]);
            b.func.set_srcloc(header_jump, SourceLoc::new(HEADER | 7));
            b.switch_to_block(header);
            b.ins().brif(remaining, latch, &[], exit, &[]);
            b.switch_to_block(latch);
            let next = b.ins().iadd_imm(remaining, -1);
            let latch_jump = b.ins().jump(header, &[next.into()]);
            b.func.set_srcloc(latch_jump, SourceLoc::new(LATCH | 7));
            b.switch_to_block(exit);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let result = selected(&function, entry);
            if replace_argument {
                assert!(result.is_err());
            } else {
                let proved = result.unwrap();
                assert_eq!(proved.cycles.len(), 1);
                assert_eq!(proved.cycles[0].header, header);
                assert_eq!(proved.cycles[0].latch, latch);
                assert!(!proved.scopes.contains_key(&anchor));
            }
            function.set_srcloc(header_jump, SourceLoc::default());
            function.set_srcloc(latch_jump, SourceLoc::default());
            let emitted = [LoopAnchor { source: 7, header: anchor, latch: latch_jump }];
            assert_eq!(selected_with_anchors(&function, entry, &emitted).is_err(), replace_argument);
            let wrong = [LoopAnchor { source: 7, header: anchor, latch: header_jump }];
            assert!(selected_with_anchors(&function, entry, &wrong).is_err());
        }
    }
}
