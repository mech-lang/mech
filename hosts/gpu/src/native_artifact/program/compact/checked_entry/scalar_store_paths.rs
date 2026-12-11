//! Validate all selected paths through the guarded scalar append region.

use super::{Operand, ScalarStores, StoreObservations, bits::CountBits, current_word, offset_word, scalar_word, verify_store};
use crate::native_artifact::program::codegen::cfg_cleanup::{exact_integer_with, masked_integer_comparison};
use cranelift_codegen::{
    Context,
    ir::{Block, BlockArg, BlockCall, Function, Inst, InstructionData, Opcode, Value, ValueDef, condcodes::{CondCode, IntCC}, types},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn bind(
    stores: &ScalarStores<StoreObservations>,
    context: &Context,
    begin: Block,
    guard: Inst,
    count: Value,
    maximum: Option<u8>,
    fixed: Option<u8>,
) -> Option<Vec<u32>> {
    let f = &context.func;
    if !context.domtree.is_reachable(begin) {
        return None;
    }
    let count = f.dfg.try_resolve_aliases(count)?;
    let current = |value| f.dfg.try_resolve_aliases(value) == Some(count);
    if f.dfg.value_type(count) != types::I64 {
        return None;
    }
    if fixed.is_none() && let Some((test, blocks)) = branch(f, guard) {
        let (condition, limit) = match predicate(f, test)? {
            InstructionData::IntCompare { opcode: Opcode::Icmp, cond, args: [left, right] } => {
                if current(left) {
                    (cond, literal(f, right)?)
                } else if current(right) {
                    (cond.swap_args(), literal(f, left)?)
                } else {
                    return None;
                }
            }
            InstructionData::IntCompareImm { opcode: Opcode::IcmpImm, cond, arg, imm, .. }
                if current(arg) => (cond, imm.bits() as u64),
            _ => return None,
        };
        let bounded = match (condition, limit) {
            (IntCC::UnsignedLessThanOrEqual, 8) | (IntCC::UnsignedLessThan, 9) => 0,
            (IntCC::UnsignedGreaterThan, 8) | (IntCC::UnsignedGreaterThanOrEqual, 9) => 1,
            _ => return None,
        };
        // The same current count must take the bounded edge before entering any
        // write. A check against another row's argument cannot supply this bound.
        let good = blocks[bounded].block(&f.dfg.value_lists);
        let mut predecessors = context.cfg.pred_iter(good);
        if good == blocks[1 - bounded].block(&f.dfg.value_lists)
            || !predecessors.next().is_some_and(|edge| edge.inst == guard)
            || predecessors.next().is_some()
            || !context.domtree.dominates(good, begin, &f.layout)
        {
            return None;
        }
    } else if fixed.is_none() && maximum.is_none() {
        return None;
    }

    let expected = stores.stores.iter().zip(&stores.words.words)
        .filter(|&(&(_, store), _)| !context.was_pruned_unreachable(store))
        .map(|(&(lane, store), words)| Some((store, (
            crate::native_artifact::program::compact::checked_entry::production_marks::scalar_store(stores.site, lane)?,
            words.map(|word| context.observed_value(word)),
        ))))
        .collect::<Option<BTreeMap<_, _>>>()?;
    let mut observed = BTreeSet::new();
    let maximum = fixed.or(maximum);
    for n in i64::from(fixed.unwrap_or(0))..=i64::from(maximum.unwrap_or(8)) {
        let Some(bits) = CountBits::from_count(f, count, n as u64) else {
            if fixed.is_some() {
                return None;
            }
            continue;
        };
        let mut roots = BTreeMap::from([(count, Operand::Constant(n))]);
        for (_, words) in expected.values() {
            if let [Some(data), Some(prefix), Some(word)] = *words {
                current_word(f, &context.cfg, data, &mut roots)?;
                offset_word(f, &context.cfg, prefix, &mut roots, 8)?;
                scalar_word(f, &context.cfg, word, &mut roots, 8)?;
            }
        }
        let mut seen = BTreeSet::new();
        let mut block = begin;
        let mut footprint = 0_u16;
        while block != stores.finish {
            if !seen.insert(block) {
                return None;
            }
            for inst in f.layout.block_insts(block) {
                let data = &f.dfg.insts[inst];
                if data.opcode().can_store() {
                    let (marker, words) = expected.get(&inst)?;
                    let [Some(data), Some(prefix), Some(word)] = words else { return None };
                    if f.srcloc(inst) != *marker {
                        return None;
                    }
                    let Some((at, width)) = stores.words.exact_footprint(context, inst)
                        .or_else(|| verify_store(f, &context.cfg, inst, [*data, *prefix, *word], &roots)) else {
                        if context.want_disasm {
                            let describe = |word: Value| {
                                let word = f.dfg.resolve_aliases(word);
                                match f.dfg.value_def(word) {
                                    ValueDef::Result(at, _) => format!("{word}: {}", f.dfg.display_inst(at)),
                                    _ => word.to_string(),
                                }
                            };
                            eprintln!(
                                "compact-stage: scalar store {} path count {n} rejected {} in {block}, expected {:?}",
                                stores.site, f.dfg.display_inst(inst), [*data, *prefix, *word].map(describe),
                            );
                        }
                        return None;
                    };
                    if i64::from(at.checked_add(width)?) > n {
                        return None;
                    }
                    // The ends form can intentionally cover the same
                    // byte with two stores. Both must write its exact value.
                    footprint |= ((1_u16 << width) - 1) << at;
                    observed.insert(marker.bits());
                } else if data.opcode().can_load() || data.opcode().is_call() || data.opcode().can_trap() {
                    return None;
                }
            }
            let end = f.layout.last_inst(block)?;
            let jump = match f.dfg.insts[end] {
                InstructionData::Jump { destination, .. } => destination,
                InstructionData::Brif { arg, blocks, .. } => {
                    let condition = truth(f, &context.cfg, arg, &roots, &bits).or_else(|| {
                        if context.want_disasm {
                            eprintln!("compact-stage: scalar store {} path count {n} has an unknown branch {}", stores.site, f.dfg.display_inst(end));
                        }
                        None
                    })?;
                    blocks[usize::from(!condition)]
                }
                _ => return None,
            };
            block = jump.block(&f.dfg.value_lists);
            let arguments = jump.args(&f.dfg.value_lists).map(|argument| {
                let BlockArg::Value(word) = argument else { return None };
                Operand::selected_in(f, &context.cfg, word, &roots)
            }).collect::<Vec<_>>();
            for (&parameter, value) in f.dfg.block_params(block).iter().zip(arguments) {
                if let Some(value) = value {
                    roots.insert(parameter, value);
                }
            }
        }
        if footprint != (1_u16 << n) - 1 {
            if context.want_disasm {
                eprintln!("compact-stage: scalar store {} path count {n} has footprint {footprint:#x}", stores.site);
            }
            return None;
        }
    }
    if observed.len() == expected.len() {
        return Some(observed.into_iter().collect());
    }

    // A late width proof can exclude an arm still present in the selected
    // body. Any route into that arm must start at this store sequence.
    // The ledger can conservatively charge its retained machine instruction.
    maximum?;
    for (&at, (marker, words)) in &expected {
        if observed.contains(&marker.bits()) {
            continue;
        }
        let block = f.layout.inst_block(at)?;
        let [Some(data), Some(prefix), Some(word)] = *words else { return None };
        if f.srcloc(at) != *marker
            || !controlled_by(context, block, begin, stores.finish)
            || stores.words.exact_footprint(context, at)
                .or_else(|| verify_store(f, &context.cfg, at, [data, prefix, word], &BTreeMap::new()))
                .is_none()
        {
            return None;
        }
        observed.insert(marker.bits());
    }
    Some(observed.into_iter().collect())
}

fn controlled_by(context: &Context, block: Block, begin: Block, finish: Block) -> bool {
    let f = &context.func;
    if !context.domtree.dominates(begin, block, &f.layout) {
        return false;
    }
    let mut pending = vec![block];
    let mut seen = BTreeSet::new();
    while let Some(current) = pending.pop() {
        if current == begin || !seen.insert(current) {
            continue;
        }
        if current == finish || seen.len() > 128 {
            return false;
        }
        let predecessors = context.cfg.pred_iter(current)
            .filter(|edge| context.domtree.is_reachable(edge.block))
            .map(|edge| edge.block);
        pending.extend(predecessors);
    }
    true
}

fn branch(f: &Function, inst: Inst) -> Option<(Value, [BlockCall; 2])> {
    f.layout.inst_block(inst)?;
    let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[inst] else { return None };
    Some((arg, blocks))
}

fn predicate(f: &Function, value: Value) -> Option<InstructionData> {
    let ValueDef::Result(inst, 0) = f.dfg.value_def(f.dfg.try_resolve_aliases(value)?) else { return None };
    let data = f.dfg.insts[inst];
    if let Some(word) = masked_integer_comparison(f, &data, |word| f.dfg.try_resolve_aliases(word)) {
        let ValueDef::Result(inner, 0) = f.dfg.value_def(word) else { return None };
        return Some(f.dfg.insts[inner]);
    }
    Some(data)
}

fn literal(f: &Function, value: Value) -> Option<u64> {
    super::exact_integer(f, value)
}

fn truth(
    f: &Function, cfg: &cranelift_codegen::flowgraph::ControlFlowGraph, test: Value, roots: &BTreeMap<Value, Operand>, bits: &CountBits,
) -> Option<bool> {
    if let Some(value) = exact_integer_with(f, test, |value| {
        match roots.get(&value) {
            Some(Operand::Constant(value)) => Some(*value as u64),
            _ => bits.integer(f, value),
        }
    }) {
        return Some(value != 0);
    }
    let word = |value| match Operand::selected_in(f, cfg, value, roots)? {
        Operand::Constant(value) => Some(value as u64),
        _ => None,
    };
    let (cond, left, right) = match predicate(f, test) {
        Some(InstructionData::IntCompare { opcode: Opcode::Icmp, cond, args: [left, right] })
            if f.dfg.value_type(left) == types::I64 && f.dfg.value_type(right) == types::I64 =>
        {
            (cond, word(left)?, word(right)?)
        }
        Some(InstructionData::IntCompareImm { opcode: Opcode::IcmpImm, cond, arg, imm })
            if f.dfg.value_type(arg) == types::I64 =>
        {
            (cond, word(arg)?, imm.bits() as u64)
        }
        _ if f.dfg.value_type(test) == types::I64 => return word(test).map(|value| value != 0),
        _ => return literal(f, test).map(|value| value != 0),
    };
    Some(match cond {
        IntCC::Equal => left == right,
        IntCC::NotEqual => left != right,
        IntCC::UnsignedLessThan => left < right,
        IntCC::UnsignedLessThanOrEqual => left <= right,
        IntCC::UnsignedGreaterThan => left > right,
        IntCC::UnsignedGreaterThanOrEqual => left >= right,
        _ => return None,
    })
}
