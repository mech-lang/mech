use super::{
    invalid, loop_regions,
    provenance::{HEADER, LATCH, SITE_MASK},
    resources::{FixedLoop, LoopAnchor},
};
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::ir::{Block, BlockArg, Function, InstructionData, Opcode};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub(super) struct Cycle {
    pub id: u32,
    pub header: Block,
    pub latch: Block,
    pub additional_latches: Vec<Block>,
    pub segment: bool,
    pub fixed_visits: Option<FixedLoop>,
    pub parent: Option<u32>,
}
impl Cycle {
    pub fn edge(&self, from: Block, to: Block) -> bool {
        to == self.header && (from == self.latch || self.additional_latches.contains(&from))
    }
}
pub(super) struct Selected {
    pub order: Vec<Block>,
    pub cycles: Vec<Cycle>,
    pub scopes: BTreeMap<Block, u32>,
    pub scope_origins: BTreeMap<u32, u32>,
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
    // Jump forwarding can leave the anchor on a conditional edge or
    // an old forwarding block. Require exactly one matching successor.
    let mut targets = f.block_successors(latch).filter(|&target| {
        follows_identity_jumps(f, anchor, target, anchor)
            || follows_identity_jumps(f, target, anchor, anchor)
    });
    let target = targets.next()?;
    targets.next().is_none().then_some(target)
}

pub(super) fn selected(
    f: &Function,
    entry: Block,
) -> Result<Selected, NativeCompileError> {
    selected_with_anchors(f, entry, &[], false)
}

pub(super) fn selected_with_anchors(
    f: &Function,
    entry: Block,
    outlines: &[LoopAnchor],
    allow_variants: bool,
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
        return Ok(Selected {
            order: blocks,
            cycles: Vec::new(),
            scopes: BTreeMap::new(),
            scope_origins: BTreeMap::new(),
        });
    }
    let mut headers = BTreeMap::<u32, Vec<Block>>::new();
    let mut latches = BTreeMap::<u32, Vec<Block>>::new();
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
            let variants = slot.entry(bits & SITE_MASK).or_default();
            if (!allow_variants && !variants.is_empty()) || variants.contains(&b) {
                return Err(invalid("duplicated generated loop marker"));
            }
            variants.push(b);
        }
    }
    let mut outlined_latches = BTreeMap::<(u32, Block), Vec<Block>>::new();
    let mut segments = BTreeSet::new();
    let mut fixed = BTreeMap::new();
    for anchor in outlines {
        let Some(latch) = f.layout.inst_block(anchor.latch)
            .filter(|&latch| all.contains(&latch) && f.layout.last_inst(latch) == Some(anchor.latch))
            .filter(|_| matches!(f.dfg.insts[anchor.latch].opcode(), Opcode::Jump | Opcode::Brif))
        else {
            eprintln!(
                "compact-stage: outlined scope {} header {} has latch {} in {:?}: {}",
                anchor.source, anchor.header, anchor.latch, f.layout.inst_block(anchor.latch),
                f.dfg.display_inst(anchor.latch),
            );
            return Err(invalid("selected outlined loop lost its marked backedge"));
        };
        let key = (anchor.source, anchor.header);
        let new_header = !outlined_latches.contains_key(&key);
        let first = !headers.contains_key(&anchor.source);
        let already_outlined = outlined_latches.range((anchor.source, Block::from_u32(0))..)
            .next().is_some_and(|(&(source, _), _)| source == anchor.source);
        if !all.contains(&anchor.header)
            || new_header && !first && (!allow_variants || !already_outlined)
            || first && latches.contains_key(&anchor.source)
        {
            eprintln!(
                "compact-stage: outlined source scope {} header {} present={}, retained latch {} targets {:?}, markers {:?}/{:?}",
                anchor.source, anchor.header, all.contains(&anchor.header), latch, graph.get(&latch),
                headers.get(&anchor.source), latches.get(&anchor.source),
            );
            return Err(invalid("selected outlined loop lost its source header"));
        }
        let edges = outlined_latches.entry(key).or_default();
        if anchor.segment {
            segments.insert(key);
        }
        if let Some(visits) = anchor.fixed_visits {
            if visits.visits() == 0 || anchor.segment
                || fixed.insert(key, visits).is_some_and(|old| old != visits)
            {
                return Err(invalid("selected fixed loop changed its visit proof"));
            }
        }
        if new_header {
            headers.entry(anchor.source).or_default().push(anchor.header);
            latches.entry(anchor.source).or_default().push(latch);
        } else if edges.contains(&latch)
            || headers[&anchor.source].iter().zip(&latches[&anchor.source])
                .any(|(&header, &primary)| header == anchor.header && primary == latch)
        {
            return Err(invalid("outlined backedge was recorded twice"));
        } else {
            edges.push(latch);
        }
    }
    if headers.is_empty()
        || !headers.keys().eq(latches.keys())
        || headers.iter().any(|(id, variants)| variants.len() != latches[id].len())
    {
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
    let mut scope_origins = BTreeMap::new();
    let mut selected_segments = BTreeSet::new();
    let mut selected_fixed = BTreeMap::new();
    let mut last_scope = *headers.last_key_value().expect("selected source loops").0;
    let mut used_headers = BTreeSet::new();
    for (&source, source_headers) in &headers {
        let mut unused: BTreeSet<_> = source_headers.iter().copied().collect();
        for (variant, &latch) in latches[&source].iter().enumerate() {
            let mut targets = unused.iter().filter_map(|&anchor| {
                retained_header(f, anchor, latch).map(|header| (anchor, header))
            });
            let Some((anchor, header)) = targets.next() else {
                eprintln!("compact-stage: selected loop {source} latch {latch} targets {:?}", graph[&latch]);
                return Err(invalid("generated backedge does not target its certified header"));
            };
            if targets.next().is_some() || !used_headers.insert(header) {
                return Err(invalid("generated loops share the selected header"));
            }
            unused.remove(&anchor);
            let id = if variant == 0 {
                source
            } else {
                last_scope = last_scope.checked_add(1)
                    .ok_or_else(|| invalid("selected loop variants exceed their identities"))?;
                scope_origins.insert(last_scope, source);
                last_scope
            };
            let mut edges = vec![latch];
            for &extra in outlined_latches.get(&(source, anchor)).into_iter().flatten() {
                if retained_header(f, anchor, extra) != Some(header) {
                    return Err(invalid("forwarded backedges do not share the certified header"));
                }
                edges.push(extra);
            }
            if segments.contains(&(source, anchor)) {
                selected_segments.insert(id);
            } else if let Some(&visits) = fixed.get(&(source, anchor)) {
                selected_fixed.insert(id, visits);
            } else if edges.contains(&header) && !(allow_variants && outlined_latches.contains_key(&(source, anchor))) {
                return Err(invalid("ordinary selected loop uses its header as a backedge"));
            }
            cuts.extend(edges.iter().map(|&edge| (edge, header)));
            pairs.insert(id, (header, edges));
        }
    }
    let regions = loop_regions::verify_latches(entry, &graph, &pairs).map_err(invalid)?;
    let cycles = pairs
        .into_iter()
        .map(|(id, (header, latches))| {
            debug_assert!(regions.blocks[&id].contains(&header));
            let mut backedges = latches.into_iter();
            Cycle {
                id,
                header,
                latch: backedges.next().expect("validated primary backedge"),
                additional_latches: backedges.collect(),
                segment: selected_segments.contains(&id),
                fixed_visits: selected_fixed.get(&id).copied(),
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
    Ok(Selected { order: blocks, cycles, scopes, scope_origins })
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
            let emitted = [LoopAnchor { source: 7, header: anchor, latch: latch_jump, segment: false, fixed_visits: None }];
            assert_eq!(selected_with_anchors(&function, entry, &emitted, false).is_err(), replace_argument);
            let wrong = [LoopAnchor { source: 7, header: anchor, latch: header_jump, segment: false, fixed_visits: None }];
            assert!(selected_with_anchors(&function, entry, &wrong, false).is_err());
        }
    }
}
