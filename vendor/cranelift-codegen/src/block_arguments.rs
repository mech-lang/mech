//! Bypass jump-only argument transport without evaluating or cloning code.
use crate::flowgraph::ControlFlowGraph;
use crate::ir::{Block, BlockArg, BlockCall, Function, Inst, InstructionData, Value, ValueDef};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

struct Forward {
    target: Block,
    args: Vec<Value>,
}

fn arguments(function: &Function, call: BlockCall) -> Option<Vec<Value>> {
    call.args(&function.dfg.value_lists)
        .map(|arg| {
            let value = function.dfg.resolve_aliases(arg.as_value()?);
            (!matches!(function.dfg.value_def(value), ValueDef::Union(..))).then_some(value)
        })
        .collect()
}

fn typed(function: &Function, block: Block, args: &[Value]) -> bool {
    let params = function.dfg.block_params(block);
    params.len() == args.len()
        && params
            .iter()
            .zip(args)
            .all(|(&param, &arg)| function.dfg.value_type(param) == function.dfg.value_type(arg))
}

fn compose(
    function: &Function,
    via: Block,
    incoming: &[Value],
    forward: &Forward,
) -> Option<Vec<Value>> {
    if !typed(function, via, incoming) {
        return None;
    }
    let args = forward
        .args
        .iter()
        .map(|&value| match function.dfg.value_def(value) {
            ValueDef::Param(block, index) if block == via => incoming[index],
            _ => value,
        })
        .collect::<Vec<_>>();
    typed(function, forward.target, &args).then_some(args)
}

/// Redirect edges through jump-only blocks when all of their arguments can be composed.
pub fn forward(function: &mut Function) -> usize {
    forward_with(function, |_, _, _, _| {})
}

/// Report the original and bypassed terminators and the old and new
/// destination of each edge at the point of successful substitution.
pub fn forward_with(
    function: &mut Function,
    redirected_edge: impl FnMut(Inst, Inst, Block, Block),
) -> usize {
    if function.preferred_fallthrough.is_some()
        || function.dfg.values_labels.is_some()
        || !function.debug_tags.is_empty()
    {
        return 0;
    }
    let blocks = function.layout.blocks().collect::<Vec<_>>();
    let entry = function.layout.entry_block();
    let jumps = blocks
        .iter()
        .filter_map(|&block| {
            let inst = function.layout.first_inst(block)?;
            (Some(block) != entry
                && function.layout.last_inst(block) == Some(inst)
                && matches!(function.dfg.insts[inst], InstructionData::Jump { .. }))
            .then_some((block, inst))
        })
        .collect::<BTreeMap<_, _>>();
    // A parameter can be used directly in a later dominated block. Removing
    // its defining block would invalidate such uses even after edge arguments
    // were composed. Include branch arguments, aliases and exception contexts.
    let mut escaping = BTreeSet::new();
    for &block in &blocks {
        for inst in function.layout.block_insts(block) {
            for value in function.dfg.inst_values(inst) {
                let value = function.dfg.resolve_aliases(value);
                // Egraph unions can hide uses of transport parameters until
                // extraction. This pass only handles ordinary attached SSA.
                if matches!(function.dfg.value_def(value), ValueDef::Union(..)) {
                    return 0;
                }
                if let ValueDef::Param(owner, _) = function.dfg.value_def(value)
                    && jumps.get(&owner).is_some_and(|&jump| jump != inst)
                {
                    escaping.insert(owner);
                }
            }
        }
    }
    let mut later = BTreeSet::new();
    let mut forwards = BTreeMap::<Block, Forward>::new();
    for &block in blocks.iter().rev() {
        if !escaping.contains(&block)
            && let Some(&jump) = jumps.get(&block)
            && let InstructionData::Jump { destination, .. } = function.dfg.insts[jump]
        {
            let target = destination.block(&function.dfg.value_lists);
            if later.contains(&target)
                && function.layout.is_cold(block) == function.layout.is_cold(target)
                && let Some(args) = arguments(function, destination)
                && typed(function, target, &args)
            {
                let next = forwards.get(&target).and_then(|next| {
                    compose(function, target, &args, next).map(|args| Forward {
                        target: next.target,
                        args,
                    })
                });
                forwards.insert(block, next.unwrap_or(Forward { target, args }));
            }
        }
        later.insert(block);
    }
    redirect(function, &blocks, &forwards, redirected_edge)
}

fn redirect(
    function: &mut Function,
    blocks: &[Block],
    forwards: &BTreeMap<Block, Forward>,
    mut redirected_edge: impl FnMut(Inst, Inst, Block, Block),
) -> usize {
    let mut redirected = 0;
    for &block in blocks {
        let Some(inst) = function.layout.last_inst(block) else {
            continue;
        };
        let mut data = function.dfg.insts[inst];
        let calls = match &mut data {
            InstructionData::Jump { destination, .. } => std::slice::from_mut(destination),
            InstructionData::Brif { blocks, .. } => blocks.as_mut_slice(),
            _ => continue,
        };
        for call in calls {
            let old = call.block(&function.dfg.value_lists);
            if let Some(next) = forwards.get(&old)
                && let Some(incoming) = arguments(function, *call)
                && let Some(args) = compose(function, old, &incoming, next)
            {
                *call = BlockCall::new(
                    next.target,
                    args.into_iter().map(BlockArg::Value),
                    &mut function.dfg.value_lists,
                );
                let jump = function.layout.last_inst(old).expect("forwarded block terminator");
                redirected_edge(inst, jump, old, next.target);
                redirected += 1;
            }
        }
        function.dfg.insts[inst] = data;
    }
    redirected
}

/// Bypass an entire jump-only chain even when a parameter is used by a
/// later jump in that chain. Every skipped use must be composed into the
/// final edge, including edges that return to an earlier loop header. The
/// supplied CFG must describe the function on entry.
pub fn forward_chains(function: &mut Function, cfg: &ControlFlowGraph) -> usize {
    if function.preferred_fallthrough.is_some()
        || function.dfg.values_labels.is_some()
        || !function.debug_tags.is_empty()
    {
        return 0;
    }
    let blocks = function.layout.blocks().collect::<Vec<_>>();
    let entry = function.layout.entry_block();
    let jumps = blocks
        .iter()
        .filter_map(|&block| {
            let inst = function.layout.first_inst(block)?;
            if Some(block) == entry || function.layout.last_inst(block) != Some(inst) {
                return None;
            }
            let InstructionData::Jump { destination, .. } = function.dfg.insts[inst] else {
                return None;
            };
            let target = destination.block(&function.dfg.value_lists);
            if function.layout.is_cold(block) != function.layout.is_cold(target) {
                return None;
            }
            let args = arguments(function, destination)?;
            typed(function, target, &args).then_some((block, Forward { target, args }))
        })
        .collect::<BTreeMap<_, _>>();

    let mut uses = BTreeMap::<Block, BTreeSet<Block>>::new();
    for &block in &blocks {
        for inst in function.layout.block_insts(block) {
            for value in function.dfg.inst_values(inst) {
                match function.dfg.value_def(function.dfg.resolve_aliases(value)) {
                    ValueDef::Param(owner, _) if jumps.contains_key(&owner) => {
                        uses.entry(owner).or_default().insert(block);
                    }
                    ValueDef::Union(..) => return 0,
                    _ => {}
                }
            }
        }
    }

    let mut forwards = BTreeMap::new();
    for &start in jumps.keys() {
        if let Some(route) = compose_chain(function, cfg, start, &jumps, &uses) {
            forwards.insert(start, route);
        }
    }
    redirect(function, &blocks, &forwards, |_, _, _, _| {})
}

fn compose_chain(
    function: &Function,
    cfg: &ControlFlowGraph,
    start: Block,
    jumps: &BTreeMap<Block, Forward>,
    uses: &BTreeMap<Block, BTreeSet<Block>>,
) -> Option<Forward> {
    // Bound work on large CFGs independently of the program's execution.
    const MAX_JUMPS: usize = 64;
    let mut block = start;
    let mut seen = BTreeSet::new();
    let mut unresolved = BTreeSet::new();
    let mut values = BTreeMap::new();
    let mut best = None;
    for _ in 0..MAX_JUMPS {
        let Some(edge) = jumps.get(&block) else { break };
        seen.insert(block);
        if seen.contains(&edge.target) {
            return None;
        }
        // While a skipped parameter has later users, their incoming path
        // must still run through the skipped definition. A join may lead back
        // to one of those users without running the definition again.
        if !unresolved.is_empty() && cfg.pred_iter(block).count() != 1 {
            break;
        }
        unresolved.remove(&block);
        if let Some(users) = uses.get(&block) {
            // A user visited before its definition may read the previous
            // loop iteration's parameter. Keep that definition on the route.
            unresolved.extend(users.iter().copied().filter(|&user| user != block));
        }
        let args = edge
            .args
            .iter()
            .map(|&word| values.get(&word).copied().unwrap_or(word))
            .collect::<Vec<_>>();
        if unresolved.is_empty() {
            best = Some(Forward {
                target: edge.target,
                args: args.clone(),
            });
        }
        values.extend(
            function
                .dfg
                .block_params(edge.target)
                .iter()
                .copied()
                .zip(args),
        );
        block = edge.target;
    }
    best
}
