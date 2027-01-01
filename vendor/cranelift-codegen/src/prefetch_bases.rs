//! Keep pure biased bases for prefetches and indexed loads after rematerialization.
use crate::cursor::{Cursor, FuncCursor};
use crate::dominator_tree::DominatorTree;
use crate::flowgraph::ControlFlowGraph;
use crate::ir::{
    Block, Function, Inst, InstBuilder, InstructionData as Data, Opcode, Value, ValueDef, types,
};
use crate::loop_analysis::{Loop, LoopAnalysis};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

const MAX_BASE_CANDIDATES: usize = 64;

fn constant(f: &Function, value: Value) -> Option<i64> {
    let value = f.dfg.resolve_aliases(value);
    let inst = f.dfg.value_def(value).inst()?;
    match f.dfg.insts[inst] {
        Data::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
        } => Some(imm.bits()),
        _ => None,
    }
}

fn biased_base(f: &Function, inst: Inst) -> Option<(Value, i64)> {
    let (base, bias) = match f.dfg.insts[inst] {
        Data::BinaryImm64 {
            opcode: Opcode::IaddImm,
            arg,
            imm,
        } => (arg, imm.bits()),
        Data::Binary {
            opcode: Opcode::Iadd,
            args: [a, b],
        } => {
            if let Some(n) = constant(f, b) {
                (a, n)
            } else {
                (b, constant(f, a)?)
            }
        }
        _ => return None,
    };
    (f.dfg.value_type(base) == types::I64).then(|| (f.dfg.resolve_aliases(base), bias))
}

fn replace_base(f: &mut Function, inst: Inst, replacement: Value) {
    let result = f.dfg.first_result(inst);
    f.dfg.detach_inst_results(inst);
    f.dfg.change_to_alias(result, replacement);
    f.layout.remove_inst(inst);
}

pub(crate) fn hoist(
    f: &mut Function,
    reuse_dominating_bases: bool,
    prefetches: bool,
    indexed_loads: bool,
) -> usize {
    let mut available = BTreeMap::<_, Vec<Inst>>::new();
    let mut candidates = BTreeSet::new();
    for block in f.layout.blocks() {
        for inst in f.layout.block_insts(block) {
            if let Some(key) = biased_base(f, inst) {
                let group = available.entry(key).or_default();
                if group.len() < MAX_BASE_CANDIDATES {
                    group.push(inst);
                }
            }
            let arg = match f.dfg.insts[inst] {
                Data::Unary {
                    opcode: Opcode::PrefetchWrite,
                    arg,
                } if prefetches => arg,
                Data::Load {
                    opcode: Opcode::Uload8 | Opcode::Uload32,
                    arg,
                    ..
                } if indexed_loads => arg,
                Data::Load {
                    opcode: Opcode::Load,
                    arg,
                    ..
                } if indexed_loads && f.dfg.value_type(f.dfg.first_result(inst)) == types::I32 => {
                    arg
                }
                _ => continue,
            };
            let pointer = f.dfg.resolve_aliases(arg);
            if f.dfg.value_type(pointer) != types::I64 {
                continue;
            }
            let Some(pointer_inst) = f.dfg.value_def(pointer).inst() else {
                continue;
            };
            let Data::Binary {
                opcode: Opcode::Iadd,
                args,
            } = f.dfg.insts[pointer_inst]
            else {
                continue;
            };
            for value in args {
                if let Some(base) = f.dfg.value_def(f.dfg.resolve_aliases(value)).inst()
                    && biased_base(f, base).is_some()
                {
                    candidates.insert(base);
                }
            }
        }
    }
    if candidates.is_empty() {
        return 0;
    }
    let cfg = ControlFlowGraph::with_function(f);
    let dom = DominatorTree::with_function(f, &cfg);
    let mut changed = 0;
    for inst in candidates {
        let Some(block) = f.layout.inst_block(inst) else {
            continue;
        };
        if !dom.is_reachable(block) {
            continue;
        }
        let Some(key @ (base, bias)) = biased_base(f, inst) else {
            continue;
        };
        let prior = available
            .get(&key)
            .into_iter()
            .flatten()
            .find(|&&prior| {
                prior != inst
                    && f.layout.inst_block(prior).is_some()
                    && dom.dominates(prior, inst, &f.layout)
            })
            .copied();
        let replacement = if let Some(prior) = prior {
            f.dfg.first_result(prior)
        } else {
            let (owner, anchor) = match f.dfg.value_def(base) {
                ValueDef::Param(owner, _) if dom.dominates(owner, inst, &f.layout) => {
                    (owner, f.layout.first_inst(owner))
                }
                ValueDef::Result(def, _) if dom.dominates(def, inst, &f.layout) => {
                    let Some(owner) = f.layout.inst_block(def) else {
                        continue;
                    };
                    (owner, f.layout.next_inst(def))
                }
                _ => continue,
            };
            // A value defined in this same block gains nothing from hoisting.
            // In particular, this keeps a second application stable.
            if owner == block {
                continue;
            }
            let Some(anchor) = anchor else {
                continue;
            };
            let mut cursor = FuncCursor::new(f);
            cursor.goto_inst(anchor);
            // Legalization has already run. Emit the legal binary form, not
            // iadd_imm, and do not depend on a late constant's dominance.
            let n = cursor.ins().iconst(types::I64, bias);
            let value = cursor.ins().iadd(base, n);
            let definition = cursor.func.dfg.value_def(value).inst().unwrap();
            let group = available.entry(key).or_default();
            if group.len() == MAX_BASE_CANDIDATES {
                group.pop();
            }
            group.insert(0, definition);
            value
        };
        // Only wrapping I64 addition moves. It cannot trap or access memory.
        // The base remains at its original definition; every existing shared
        // use is dominated. Hints, guards, offsets and effects do not move.
        replace_base(f, inst, replacement);
        changed += 1;
        if reuse_dominating_bases {
            let definition = f.dfg.value_def(replacement).inst().unwrap();
            for &duplicate in &available[&key] {
                // Equal wrapping additions can share the selected base when
                // that definition dominates the duplicate.
                // Consumers and their memory ordering stay in place.
                if duplicate != definition
                    && f.layout.inst_block(duplicate).is_some()
                    && dom.dominates(definition, duplicate, &f.layout)
                {
                    replace_base(f, duplicate, replacement);
                    changed += 1;
                }
            }
        }
    }
    changed
}

// The selected literal traversal uses a descending cursor and a wide load.
pub(crate) fn hoist_wide(f: &mut Function) {
    fold_rebased_differences(f);
    hoist_wide_load_bases(f);
}

fn binary(f: &Function, value: Value, op: Opcode) -> Option<[Value; 2]> {
    let inst = f.dfg.value_def(f.dfg.resolve_aliases(value)).inst()?;
    match f.dfg.insts[inst] {
        Data::Binary { opcode, args } if opcode == op => {
            Some(args.map(|arg| f.dfg.resolve_aliases(arg)))
        }
        _ => None,
    }
}

fn fold_rebased_differences(f: &mut Function) {
    let mut folded = Vec::new();
    for block in f.layout.blocks() {
        for inst in f.layout.block_insts(block) {
            let Data::Binary {
                opcode: Opcode::Isub,
                args: [base, position],
            } = f.dfg.insts[inst]
            else {
                continue;
            };
            if f.dfg.value_type(base) != types::I64 {
                continue;
            }
            let Some([a, b]) = binary(f, position, Opcode::Iadd) else {
                continue;
            };
            for (position, advance) in [(a, b), (b, a)] {
                if let Some([origin, remaining]) = binary(f, position, Opcode::Isub)
                    && origin == f.dfg.resolve_aliases(base)
                {
                    // origin - ((origin - remaining) + advance)
                    folded.push((inst, remaining, advance));
                    break;
                }
            }
        }
    }
    for &(inst, remaining, advance) in &folded {
        f.dfg.replace(inst).isub(remaining, advance);
    }
}

fn hoist_wide_load_bases(f: &mut Function) {
    let cfg = ControlFlowGraph::with_function(f);
    let dom = DominatorTree::with_function(f, &cfg);
    let mut loops = LoopAnalysis::new();
    loops.compute(f, &cfg, &dom);
    let mut candidates = Vec::new();
    for block in f.layout.blocks() {
        let Some(lp) = loops.innermost_loop(block) else {
            continue;
        };
        let header = loops.loop_header(lp);
        let mut incoming = cfg
            .pred_iter(header)
            .filter(|edge| !loops.is_in_loop(edge.block, lp));
        let Some(entry) = incoming.next() else {
            continue;
        };
        if incoming.next().is_some() || !dom.dominates(entry.block, block, &f.layout) {
            continue;
        }
        for inst in f.layout.block_insts(block) {
            let Data::Load {
                opcode: Opcode::Load,
                arg,
                ..
            } = f.dfg.insts[inst]
            else {
                continue;
            };
            if f.dfg.value_type(f.dfg.first_result(inst)) != types::I64 {
                continue;
            }
            let Some([a, b]) = binary(f, arg, Opcode::Iadd) else {
                continue;
            };
            for (base, index) in [(a, b), (b, a)] {
                if binary(f, base, Opcode::Iadd).is_some()
                    && binary(f, index, Opcode::Ishl).is_some()
                {
                    candidates.push((base, entry.inst, lp));
                }
            }
        }
    }
    for (base, before, lp) in candidates {
        let mut order = Vec::new();
        if collect_invariants(f, &dom, &loops, lp, before, base, &mut order, 8).is_none() {
            continue;
        }
        // These are wrapping integer calculations only. Their original use
        // sites and the guards on each memory access stay where they were.
        for inst in order {
            f.layout.remove_inst(inst);
            f.layout.insert_inst(inst, before);
        }
    }
}

fn collect_invariants(
    f: &Function,
    dom: &DominatorTree,
    loops: &LoopAnalysis,
    lp: Loop,
    before: Inst,
    value: Value,
    order: &mut Vec<Inst>,
    depth: usize,
) -> Option<()> {
    let value = f.dfg.resolve_aliases(value);
    if f.dfg.value_type(value) != types::I64 {
        return None;
    }
    match f.dfg.value_def(value) {
        ValueDef::Param(block, _) => dom.dominates(block, before, &f.layout).then_some(()),
        ValueDef::Result(inst, _) if dom.dominates(inst, before, &f.layout) && inst != before => {
            Some(())
        }
        ValueDef::Result(inst, _) => {
            let block: Block = f.layout.inst_block(inst)?;
            if depth == 0
                || !loops.is_in_loop(block, lp)
                || !matches!(
                    f.dfg.insts[inst].opcode(),
                    Opcode::Iconst | Opcode::Iadd | Opcode::IaddImm | Opcode::Isub | Opcode::Ishl
                )
            {
                return None;
            }
            if !order.contains(&inst) {
                for operand in f.dfg.inst_values(inst) {
                    collect_invariants(f, dom, loops, lp, before, operand, order, depth - 1)?;
                }
                order.push(inst);
            }
            Some(())
        }
        ValueDef::Union(..) => None,
    }
}
