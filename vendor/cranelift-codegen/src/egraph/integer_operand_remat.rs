//! Bounded, use-local rematerialization of pure integer operand DAGs.
//!
//! Called only for opted-in functions during egraph elaboration. This pass
//! never moves effects or infers that distinct egraph union members coincide.
use crate::FxHashMap;
use crate::dominator_tree::DominatorTree;
use crate::ir::{Block, Function, Inst, InstructionData, Opcode, Value, ValueDef, types};
use alloc::vec::Vec;

const MAX_DEPTH: usize = 2;
const MAX_NODES: usize = 6;
const MAX_COST: usize = 8;
const MAX_ADDITIONAL: usize = 2048;

type Cache = FxHashMap<(Block, Value), Value>;

fn small(value: i64) -> bool {
    (-65536..=65535).contains(&value)
}

fn constant(func: &Function, value: Value) -> Option<i64> {
    let value = func.dfg.resolve_aliases(value);
    if func.dfg.value_type(value) != types::I64 {
        return None;
    }
    let ValueDef::Result(inst, _) = func.dfg.value_def(value) else {
        return None;
    };
    match func.dfg.insts[inst] {
        InstructionData::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
        } if small(imm.bits()) => Some(imm.bits()),
        _ => None,
    }
}

// Return a fixed conservative weighted cost, and whether this is an admitted
// selected root. Values not in this allowlist remain existing dominating leaves.
fn eligible(func: &Function, value: Value) -> Option<(usize, bool)> {
    let ValueDef::Result(inst, _) = func.dfg.value_def(value) else {
        return None;
    };
    if func.dfg.inst_results(inst).len() != 1 {
        return None;
    }
    let ty = func.dfg.value_type(value);
    let args = func.dfg.inst_args(inst);
    let data = func.dfg.insts[inst];
    let op = data.opcode();
    if matches!(op, Opcode::Icmp | Opcode::IcmpImm) {
        let immediate_ok = match data {
            InstructionData::IntCompareImm { imm, .. } => small(imm.bits()),
            _ => true,
        };
        return (immediate_ok
            && ty == types::I8
            && args.iter().all(|&v| func.dfg.value_type(v) == types::I64))
        .then_some((1, true));
    }
    if ty != types::I64 {
        return None;
    }
    match data {
        InstructionData::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
        } if small(imm.bits()) => Some((1, true)),
        InstructionData::Binary {
            opcode: Opcode::Iadd | Opcode::Isub,
            ..
        } => Some((1, false)),
        InstructionData::BinaryImm64 {
            opcode: Opcode::IaddImm | Opcode::IrsubImm,
            imm,
            ..
        } if small(imm.bits()) => Some((1, false)),
        InstructionData::Binary {
            opcode: Opcode::Imul,
            args: [a, b],
        } if constant(func, a).is_some() || constant(func, b).is_some() => Some((2, true)),
        InstructionData::BinaryImm64 {
            opcode: Opcode::ImulImm,
            imm,
            ..
        } if small(imm.bits()) => Some((2, true)),
        InstructionData::Binary {
            opcode: Opcode::Ishl | Opcode::Ushr | Opcode::Sshr,
            args: [_, count],
        } if constant(func, count).is_some_and(|n| (0..=63).contains(&n)) => Some((1, true)),
        InstructionData::BinaryImm64 {
            opcode: Opcode::IshlImm | Opcode::UshrImm | Opcode::SshrImm,
            imm,
            ..
        } if (0..=63).contains(&imm.bits()) => Some((1, true)),
        _ => None,
    }
}

fn dominates(func: &Function, domtree: &DominatorTree, value: Value, before: Inst) -> bool {
    match func.dfg.value_def(value) {
        ValueDef::Param(block, _) => domtree.dominates(block, before, &func.layout),
        ValueDef::Result(inst, _) => {
            func.layout.inst_block(inst).is_some()
                && inst != before
                && domtree.dominates(inst, before, &func.layout)
        }
        ValueDef::Union(_, _) => false,
    }
}

struct Plan {
    nodes: Vec<(Value, Inst)>,
    cost: usize,
}
impl Plan {
    fn visit(
        &mut self,
        func: &Function,
        domtree: &DominatorTree,
        cache: &Cache,
        block: Block,
        before: Inst,
        value: Value,
        depth: usize,
        root: bool,
    ) -> Option<()> {
        let value = func.dfg.resolve_aliases(value);
        if let Some(&copy) = cache.get(&(block, value)) {
            if dominates(func, domtree, copy, before) {
                return Some(());
            }
        }
        let ValueDef::Result(inst, _) = func.dfg.value_def(value) else {
            return (!root && dominates(func, domtree, value, before)).then_some(());
        };
        if func.layout.inst_block(inst) == Some(block) {
            return (!root && dominates(func, domtree, value, before)).then_some(());
        }
        let Some((cost, admitted_root)) = eligible(func, value) else {
            return (!root && dominates(func, domtree, value, before)).then_some(());
        };
        if root && !admitted_root {
            return None;
        }
        if depth > MAX_DEPTH || !dominates(func, domtree, value, before) {
            return None;
        }
        if self.nodes.iter().any(|&(original, _)| original == value) {
            return Some(());
        }
        for arg in func.dfg.inst_values(inst) {
            self.visit(func, domtree, cache, block, before, arg, depth + 1, false)?;
        }
        self.cost = self.cost.checked_add(cost)?;
        self.nodes.push((value, inst));
        (self.nodes.len() <= MAX_NODES && self.cost <= MAX_COST).then_some(())
    }
}

/// Try the complete bounded plan before changing the Function or the budget.
pub(super) fn at_use(
    func: &mut Function,
    domtree: &DominatorTree,
    cache: &mut Cache,
    block: Block,
    before: Inst,
    original: Value,
    additional: &mut usize,
) -> Option<Value> {
    let original = func.dfg.resolve_aliases(original);
    if !eligible(func, original).is_some_and(|(_, admitted_root)| admitted_root) {
        return None;
    }
    let mut plan = Plan {
        nodes: Vec::new(),
        cost: 0,
    };
    plan.visit(func, domtree, cache, block, before, original, 0, true)?;
    if additional.checked_add(plan.nodes.len())? > MAX_ADDITIONAL {
        return None;
    }
    for (value, inst) in &plan.nodes {
        let operands = func
            .dfg
            .inst_values(*inst)
            .map(|arg| {
                let arg = func.dfg.resolve_aliases(arg);
                cache
                    .get(&(block, arg))
                    .copied()
                    .filter(|&copy| dominates(func, domtree, copy, before))
                    .unwrap_or(arg)
            })
            .collect::<Vec<_>>();
        let cloned = func.dfg.clone_inst(*inst);
        func.srclocs[cloned] = func.srclocs[*inst];
        func.dfg.overwrite_inst_values(cloned, operands.into_iter());
        func.layout.insert_inst(cloned, before);
        let result = func.dfg.first_result(cloned);
        cache.insert((block, *value), result);
    }
    *additional += plan.nodes.len();
    cache
        .get(&(block, original))
        .copied()
        .filter(|&copy| dominates(func, domtree, copy, before))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cursor::{Cursor, FuncCursor};
    use crate::flowgraph::ControlFlowGraph;
    use crate::ir::{AbiParam, InstBuilder, condcodes::IntCC};

    fn fixture() -> (
        Function,
        DominatorTree,
        Block,
        Inst,
        Value,
        Value,
        Value,
        Value,
    ) {
        let mut func = Function::new();
        func.signature.params = vec![AbiParam::new(types::I64), AbiParam::new(types::I64)];
        let entry = func.dfg.make_block();
        let use_block = func.dfg.make_block();
        let yes = func.dfg.make_block();
        let no = func.dfg.make_block();
        for block in [entry, use_block, yes, no] {
            func.layout.append_block(block);
        }
        let k = func.dfg.append_block_param(entry, types::I64);
        let stride = func.dfg.append_block_param(entry, types::I64);
        func.dfg.append_block_param(yes, types::I64);
        func.dfg.append_block_param(no, types::I64);
        let mut cursor = FuncCursor::new(&mut func);
        cursor.goto_bottom(entry);
        let neg4 = cursor.ins().iconst(types::I64, -4);
        let rest = cursor.ins().iadd(k, neg4);
        let four = cursor.ins().iconst(types::I64, 4);
        let cmp = cursor
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, rest, four);
        let twenty_four = cursor.ins().iconst(types::I64, 24);
        let offset = cursor.ins().imul(stride, twenty_four);
        cursor.ins().jump(use_block, &[]);
        cursor.goto_bottom(use_block);
        cursor
            .ins()
            .brif(cmp, yes, &[rest.into()], no, &[rest.into()]);
        let before = cursor.func.layout.last_inst(use_block).unwrap();
        cursor.goto_bottom(yes);
        cursor.ins().return_(&[]);
        cursor.goto_bottom(no);
        cursor.ins().return_(&[]);
        let mut cfg = ControlFlowGraph::new();
        cfg.compute(&func);
        let mut domtree = DominatorTree::new();
        domtree.compute(&func, &cfg);
        (func, domtree, use_block, before, cmp, rest, offset, k)
    }

    #[test]
    fn integer_operand_remat_nested_guard_and_stride_use_local_cache() {
        let (mut func, dom, block, before, cmp, rest, offset, _) = fixture();
        let mut cache = Cache::default();
        let mut count = 0;
        let local_cmp =
            at_use(&mut func, &dom, &mut cache, block, before, cmp, &mut count).unwrap();
        let local_rest = cache[&(block, rest)];
        let ValueDef::Result(cmp_inst, _) = func.dfg.value_def(local_cmp) else {
            panic!("comparison clone");
        };
        assert_eq!(func.dfg.inst_args(cmp_inst)[0], local_rest);
        assert_ne!(local_rest, rest);
        assert!(dominates(&func, &dom, local_cmp, before));
        let original_args = func.dfg.inst_values(before).collect::<Vec<_>>();
        assert_eq!(original_args, [cmp, rest, rest]);
        func.dfg
            .map_inst_values(before, |v| if v == cmp { local_cmp } else { v });
        let rewritten_args = func.dfg.inst_values(before).collect::<Vec<_>>();
        assert_eq!(rewritten_args, [local_cmp, rest, rest]);
        let used = count;
        assert_eq!(
            at_use(&mut func, &dom, &mut cache, block, before, cmp, &mut count),
            Some(local_cmp)
        );
        assert_eq!(count, used);
        let local_offset = at_use(
            &mut func, &dom, &mut cache, block, before, offset, &mut count,
        )
        .unwrap();
        assert_ne!(local_offset, offset);
        assert!(dominates(&func, &dom, local_offset, before));
    }

    #[test]
    fn integer_operand_remat_fixed_budget_and_declines_without_mutation() {
        assert!(small(-65536) && small(0) && small(65535));
        assert!(!small(-65537) && !small(65536));
        assert_eq!(
            (MAX_DEPTH, MAX_NODES, MAX_COST, MAX_ADDITIONAL),
            (2, 6, 8, 2048)
        );
        let (mut func, dom, block, before, cmp, _, _, k) = fixture();
        let mut cache = Cache::default();
        let mut count = MAX_ADDITIONAL;
        let prior = func.layout.block_insts(block).count();
        assert!(at_use(&mut func, &dom, &mut cache, block, before, cmp, &mut count).is_none());
        assert!(at_use(&mut func, &dom, &mut cache, block, before, k, &mut count).is_none());
        assert_eq!(func.layout.block_insts(block).count(), prior);
        assert!(cache.is_empty());
    }

    #[test]
    fn integer_operand_remat_literal_roots_clone_identity_bounds_and_budget() {
        let (mut func, dom, block, before, _, _, offset, _) = fixture();
        let entry = func.layout.entry_block().unwrap();
        let last = func.layout.last_inst(entry).unwrap();
        let mut cursor = FuncCursor::new(&mut func);
        cursor.goto_inst(last);
        let low = cursor.ins().iconst(types::I64, -65536);
        let high = cursor.ins().iconst(types::I64, 65535);
        let too_low = cursor.ins().iconst(types::I64, -65537);
        let too_high = cursor.ins().iconst(types::I64, 65536);
        let ValueDef::Result(original_inst, _) = cursor.func.dfg.value_def(low) else {
            panic!("literal source");
        };
        let selected_inst = cursor.func.dfg.clone_inst(original_inst);
        cursor.func.layout.insert_inst(selected_inst, last);
        let selected = cursor.func.dfg.first_result(selected_inst);
        assert_ne!(selected, low);
        let mut cache = Cache::default();
        let mut count = 0;
        for (value, bits) in [(selected, -65536), (high, 65535)] {
            let local = at_use(
                &mut func, &dom, &mut cache, block, before, value, &mut count,
            )
            .unwrap();
            assert_ne!(local, value);
            assert_eq!(constant(&func, local), Some(bits));
            assert!(dominates(&func, &dom, local, before));
            let prior = count;
            assert_eq!(
                at_use(
                    &mut func, &dom, &mut cache, block, before, value, &mut count
                ),
                Some(local)
            );
            assert_eq!(count, prior);
        }
        for value in [too_low, too_high] {
            assert!(
                at_use(
                    &mut func, &dom, &mut cache, block, before, value, &mut count
                )
                .is_none()
            );
        }
        let mut isolated = Cache::default();
        let mut almost_full = MAX_ADDITIONAL - 1;
        let prior = func.layout.block_insts(block).count();
        assert!(
            at_use(
                &mut func,
                &dom,
                &mut isolated,
                block,
                before,
                offset,
                &mut almost_full
            )
            .is_none()
        );
        assert_eq!(almost_full, MAX_ADDITIONAL - 1);
        assert!(isolated.is_empty());
        assert_eq!(func.layout.block_insts(block).count(), prior);
        let local = at_use(
            &mut func,
            &dom,
            &mut isolated,
            block,
            before,
            low,
            &mut almost_full,
        )
        .unwrap();
        assert_eq!(constant(&func, local), Some(-65536));
        assert_eq!(almost_full, MAX_ADDITIONAL);
        let prior = func.layout.block_insts(block).count();
        assert!(
            at_use(
                &mut func,
                &dom,
                &mut isolated,
                block,
                before,
                high,
                &mut almost_full
            )
            .is_none()
        );
        assert_eq!(func.layout.block_insts(block).count(), prior);
    }

    #[test]
    fn integer_operand_remat_literal_cache_respects_insertion_order() {
        let (mut func, dom, block, before, _, _, _, k) = fixture();
        let entry = func.layout.entry_block().unwrap();
        let entry_end = func.layout.last_inst(entry).unwrap();
        let mut cursor = FuncCursor::new(&mut func);
        cursor.goto_inst(entry_end);
        let literal = cursor.ins().iconst(types::I64, 16);
        cursor.goto_inst(before);
        let marker = cursor.ins().iadd(k, k);
        let ValueDef::Result(earlier, _) = cursor.func.dfg.value_def(marker) else {
            panic!("marker");
        };
        let mut cache = Cache::default();
        let mut count = 0;
        let later = at_use(
            &mut func, &dom, &mut cache, block, before, literal, &mut count,
        )
        .unwrap();
        assert!(!dominates(&func, &dom, later, earlier));
        let earlier_copy = at_use(
            &mut func, &dom, &mut cache, block, earlier, literal, &mut count,
        )
        .unwrap();
        assert_ne!(later, earlier_copy);
        assert!(dominates(&func, &dom, earlier_copy, earlier));
        assert_eq!(
            at_use(
                &mut func, &dom, &mut cache, block, before, literal, &mut count
            ),
            Some(earlier_copy)
        );
        assert_eq!(count, 2);
    }

    #[test]
    fn integer_operand_remat_cache_does_not_reuse_later_copy() {
        let (mut func, dom, block, before, cmp, _, _, k) = fixture();
        let mut cursor = FuncCursor::new(&mut func);
        cursor.goto_inst(before);
        let earlier_value = cursor.ins().iadd(k, k);
        let ValueDef::Result(earlier, _) = cursor.func.dfg.value_def(earlier_value) else {
            panic!("marker");
        };
        let mut cache = Cache::default();
        let mut count = 0;
        let later_copy =
            at_use(&mut func, &dom, &mut cache, block, before, cmp, &mut count).unwrap();
        assert!(!dominates(&func, &dom, later_copy, earlier));
        let earlier_copy =
            at_use(&mut func, &dom, &mut cache, block, earlier, cmp, &mut count).unwrap();
        assert_ne!(later_copy, earlier_copy);
        assert!(dominates(&func, &dom, earlier_copy, earlier));
        assert_eq!(
            at_use(&mut func, &dom, &mut cache, block, before, cmp, &mut count),
            Some(earlier_copy)
        );
    }

    #[test]
    fn integer_operand_remat_rejects_nondominating_values_and_effectful_roots() {
        let (mut func, dom, block, before, _, _, _, k) = fixture();
        let sibling = func.layout.next_block(block).unwrap();
        let sibling_return = func.layout.last_inst(sibling).unwrap();
        let mut c = FuncCursor::new(&mut func);
        c.goto_inst(sibling_return);
        let constant = c.ins().iconst(types::I64, 24);
        let unavailable = c.ins().imul(k, constant);
        let mut cache = Cache::default();
        let mut count = 0;
        let prior = func.layout.block_insts(block).count();
        assert!(
            at_use(
                &mut func,
                &dom,
                &mut cache,
                block,
                before,
                unavailable,
                &mut count
            )
            .is_none()
        );
        assert_eq!(func.layout.block_insts(block).count(), prior);
        let entry = func.layout.entry_block().unwrap();
        let last = func.layout.last_inst(entry).unwrap();
        let mut c = FuncCursor::new(&mut func);
        c.goto_inst(last);
        let divisor = c.ins().iconst(types::I64, 3);
        let divide = c.ins().udiv(k, divisor);
        let huge_compare = c.ins().icmp_imm(IntCC::UnsignedLessThan, k, 65536);
        let float_a = c.ins().f64const(1.0);
        let float_b = c.ins().f64const(2.0);
        let floating = c.ins().fadd(float_a, float_b);
        for value in [divide, huge_compare, floating] {
            assert!(
                at_use(
                    &mut func, &dom, &mut cache, block, before, value, &mut count
                )
                .is_none()
            );
        }
        assert_eq!(func.layout.block_insts(block).count(), prior);
        assert_eq!(count, 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn integer_operand_remat_depth_limit_rejects_whole_dag() {
        let (mut func, dom, block, before, _, _, _, k) = fixture();
        let entry = func.layout.entry_block().unwrap();
        let last = func.layout.last_inst(entry).unwrap();
        let mut cursor = FuncCursor::new(&mut func);
        cursor.goto_inst(last);
        let c = cursor.ins().iconst(types::I64, 1);
        let a = cursor.ins().iadd(k, c);
        let b = cursor.ins().iadd(a, c);
        let d = cursor.ins().iadd(b, c);
        let cmp = cursor.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, d, c);
        let mut cache = Cache::default();
        let mut count = 0;
        let prior = func.layout.block_insts(block).count();
        assert!(at_use(&mut func, &dom, &mut cache, block, before, cmp, &mut count).is_none());
        assert_eq!(func.layout.block_insts(block).count(), prior);
        assert_eq!(count, 0);
        assert!(cache.is_empty());
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn integer_operand_remat_egraph_hoisted_guard_is_cloned_at_branch() {
        use crate::settings::Configurable;
        use crate::{Context, isa, settings};
        use cranelift_control::ControlPlane;
        fn make(enabled: bool) -> (Function, Block, Block) {
            let mut func = Function::new();
            func.signature.params = vec![AbiParam::new(types::I64)];
            func.signature.returns = vec![AbiParam::new(types::I64), AbiParam::new(types::I64)];
            func.integer_operand_remat = enabled;
            let entry = func.dfg.make_block();
            let head = func.dfg.make_block();
            let body = func.dfg.make_block();
            let step = func.dfg.make_block();
            let exit = func.dfg.make_block();
            for b in [entry, head, body, step, exit] {
                func.layout.append_block(b);
            }
            let k = func.dfg.append_block_param(entry, types::I64);
            let iteration = func.dfg.append_block_param(head, types::I64);
            let output = func.dfg.append_block_param(exit, types::I64);
            let ordinal = func.dfg.append_block_param(exit, types::I64);
            let mut c = FuncCursor::new(&mut func);
            c.goto_bottom(entry);
            let m4 = c.ins().iconst(types::I64, -4);
            let rest = c.ins().iadd(k, m4);
            let four = c.ins().iconst(types::I64, 4);
            let guard = c.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, rest, four);
            let multiplier = c.ins().iconst(types::I64, 24);
            let offset = c.ins().imul(k, multiplier);
            let zero = c.ins().iconst(types::I64, 0);
            let sixteen = c.ins().iconst(types::I64, 16);
            c.ins().jump(head, &[zero.into()]);
            c.goto_bottom(head);
            let more = c.ins().icmp_imm(IntCC::UnsignedLessThan, iteration, 2);
            c.ins()
                .brif(more, body, &[], exit, &[zero.into(), zero.into()]);
            c.goto_bottom(body);
            c.ins()
                .brif(guard, step, &[], exit, &[offset.into(), sixteen.into()]);
            c.goto_bottom(step);
            let next = c.ins().iadd_imm(iteration, 1);
            c.ins().jump(head, &[next.into()]);
            c.goto_bottom(exit);
            c.ins().return_(&[output, ordinal]);
            (func, body, exit)
        }
        let mut flags = settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = isa::lookup("aarch64-apple-darwin".parse().unwrap())
            .unwrap()
            .finish(settings::Flags::new(flags))
            .unwrap();
        let (func, body, exit) = make(true);
        let mut context = Context::for_function(func);
        context
            .optimize(&*isa, &mut ControlPlane::default())
            .unwrap();
        context.verify(&*isa).unwrap();
        let branch = context.func.layout.last_inst(body).unwrap();
        let cond = context.func.dfg.inst_args(branch)[0];
        let ValueDef::Result(cmp_inst, _) = context.func.dfg.value_def(cond) else {
            panic!("branch comparison");
        };
        assert_eq!(context.func.layout.inst_block(cmp_inst), Some(body));
        assert_eq!(context.func.dfg.insts[cmp_inst].opcode(), Opcode::Icmp);
        let rest = context.func.dfg.inst_args(cmp_inst)[0];
        let ValueDef::Result(rest_inst, _) = context.func.dfg.value_def(rest) else {
            panic!("comparison input");
        };
        assert_eq!(context.func.layout.inst_block(rest_inst), Some(body));
        let exit_edge = context.func.dfg.insts[branch]
            .branch_destination(
                &context.func.dfg.jump_tables,
                &context.func.dfg.exception_tables,
            )
            .into_iter()
            .find(|dest| dest.block(&context.func.dfg.value_lists) == exit)
            .unwrap();
        let offset = exit_edge
            .args(&context.func.dfg.value_lists)
            .next()
            .unwrap()
            .as_value()
            .unwrap();
        let ValueDef::Result(offset_inst, _) = context.func.dfg.value_def(offset) else {
            panic!("branch argument product");
        };
        assert_eq!(context.func.dfg.insts[offset_inst].opcode(), Opcode::Imul);
        assert_eq!(context.func.layout.inst_block(offset_inst), Some(body));
        let ordinal = exit_edge
            .args(&context.func.dfg.value_lists)
            .nth(1)
            .unwrap()
            .as_value()
            .unwrap();
        let ValueDef::Result(ordinal_inst, _) = context.func.dfg.value_def(ordinal) else {
            panic!("branch argument literal");
        };
        assert_eq!(constant(&context.func, ordinal), Some(16));
        assert_eq!(context.func.layout.inst_block(ordinal_inst), Some(body));
        let (func, body, _) = make(false);
        let mut plain = Context::for_function(func);
        plain.optimize(&*isa, &mut ControlPlane::default()).unwrap();
        plain.verify(&*isa).unwrap();
        let branch = plain.func.layout.last_inst(body).unwrap();
        let cond = plain.func.dfg.inst_args(branch)[0];
        let ValueDef::Result(cmp_inst, _) = plain.func.dfg.value_def(cond) else {
            panic!("plain comparison");
        };
        assert_ne!(plain.func.layout.inst_block(cmp_inst), Some(body));
    }

    #[test]
    fn integer_operand_remat_flag_default_clear_and_clone() {
        let mut func = Function::new();
        assert!(!func.integer_operand_remat);
        func.integer_operand_remat = true;
        assert!(func.clone().integer_operand_remat);
        func.clear();
        assert!(!func.integer_operand_remat);
    }
}
