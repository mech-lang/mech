//! Validate all selected paths through the guarded scalar append region.

use super::{Operand, ScalarStores, StoreObservations, current_word, offset_word, scalar_word, verify_store};
use crate::native_artifact::program::codegen::cfg_cleanup::masked_integer_comparison;
use cranelift_codegen::{
    Context,
    ir::{Block, BlockArg, BlockCall, Function, Inst, InstructionData, Opcode, Value, ValueDef, condcodes::IntCC, types},
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn bind(
    stores: &ScalarStores<StoreObservations>,
    context: &Context,
    begin: Block,
    guard: Inst,
    count: Value,
) -> Option<Vec<u32>> {
    let f = &context.func;
    if !context.domtree.is_reachable(begin) {
        return None;
    }
    let count = f.dfg.try_resolve_aliases(count)?;
    let (test, blocks) = branch(f, guard)?;
    let current = |value| f.dfg.try_resolve_aliases(value) == Some(count);
    if f.dfg.value_type(count) != types::I64 {
        return None;
    }
    let zero_to_eight = match predicate(f, test)? {
        InstructionData::IntCompare { opcode: Opcode::Icmp, cond, args: [left, right] } => {
            match cond {
                IntCC::UnsignedLessThanOrEqual if current(left) => literal(f, right) == Some(8),
                IntCC::UnsignedLessThan if current(left) => literal(f, right) == Some(9),
                IntCC::UnsignedGreaterThanOrEqual if current(right) => literal(f, left) == Some(8),
                IntCC::UnsignedGreaterThan if current(right) => literal(f, left) == Some(9),
                _ => false,
            }
        }
        InstructionData::IntCompareImm { opcode: Opcode::IcmpImm, cond, arg, imm } => {
            current(arg) && matches!((cond, imm.bits()),
                (IntCC::UnsignedLessThanOrEqual, 8) | (IntCC::UnsignedLessThan, 9))
        }
        _ => false,
    };
    // The same current count must take the bounded edge before entering any
    // write. A check against another row's argument cannot supply this bound.
    let good = blocks[0].block(&f.dfg.value_lists);
    let mut predecessors = context.cfg.pred_iter(good);
    if !zero_to_eight || good == blocks[1].block(&f.dfg.value_lists)
        || !predecessors.next().is_some_and(|edge| edge.inst == guard)
        || predecessors.next().is_some()
        || !context.domtree.dominates(good, begin, &f.layout)
    {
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
    for n in 0..=8 {
        let mut roots = BTreeMap::from([(count, Operand::Constant(n))]);
        for (_, words) in expected.values() {
            let [Some(data), Some(prefix), Some(word)] = *words else { return None };
            current_word(f, data, &mut roots)?;
            offset_word(f, prefix, &mut roots, 8)?;
            scalar_word(f, word, &mut roots, 8)?;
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
                    let (at, width) = verify_store(f, inst, [*data, *prefix, *word], &roots)?;
                    if i64::from(at.checked_add(width)?) > n {
                        return None;
                    }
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
                    let condition = truth(f, arg, &roots)?;
                    blocks[usize::from(!condition)]
                }
                _ => return None,
            };
            block = jump.block(&f.dfg.value_lists);
            let arguments = jump.args(&f.dfg.value_lists).map(|argument| {
                let BlockArg::Value(word) = argument else { return None };
                Operand::selected_with(f, word, &roots)
            }).collect::<Vec<_>>();
            for (&parameter, value) in f.dfg.block_params(block).iter().zip(arguments) {
                if let Some(value) = value {
                    roots.insert(parameter, value);
                }
            }
        }
        if footprint != (1_u16 << n) - 1 {
            return None;
        }
    }
    (observed.len() == expected.len()).then(|| observed.into_iter().collect())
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

fn truth(f: &Function, test: Value, roots: &BTreeMap<Value, Operand>) -> Option<bool> {
    let word = |value| match Operand::selected_with(f, value, roots)? {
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
