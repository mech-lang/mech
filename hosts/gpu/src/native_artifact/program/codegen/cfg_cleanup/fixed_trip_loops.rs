//! Specialize short, checked inner loops with a proved constant cursor.
//! Keep the final iteration in the original blocks so its live-outs continue
//! to dominate the normal exit. Earlier copies preserve each checked exit.
use super::window_bounds::comparison;
use super::word_ranges::{constant_offset, literal};
use cranelift_codegen::Context;
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::{
    Block, BlockArg, BlockCall, Function, Inst, InstBuilder, InstructionData, Opcode, Value,
    condcodes::{CondCode, IntCC},
    types,
};
use cranelift_codegen::loop_analysis::Loop;
use std::collections::{BTreeMap, BTreeSet};

const MAX_TRIPS: u64 = 12;
const MAX_EXTRA_INSTRUCTIONS: usize = 768;

#[derive(Clone, Copy)]
struct Edge {
    inst: Inst,
    ordinal: usize,
}

impl Edge {
    fn call(self, f: &Function) -> BlockCall {
        f.dfg.insts[self.inst].branch_destination(&f.dfg.jump_tables, &f.dfg.exception_tables)
            [self.ordinal]
    }

    fn jump(self, f: &mut Function) {
        let call = self.call(f);
        let target = call.block(&f.dfg.value_lists);
        let args = call.args(&f.dfg.value_lists).collect::<Vec<_>>();
        f.dfg.replace(self.inst).jump(target, &args);
    }

    fn redirect(self, f: &mut Function, to: Block, index: Option<(usize, Value)>) {
        let mut args = self.call(f).args(&f.dfg.value_lists).collect::<Vec<_>>();
        if let Some((field, value)) = index {
            args[field] = BlockArg::Value(value);
        }
        let dfg = &mut f.dfg;
        dfg.insts[self.inst]
            .branch_destination_mut(&mut dfg.jump_tables, &mut dfg.exception_tables)
            [self.ordinal] = BlockCall::new(to, args, &mut dfg.value_lists);
    }
}

struct Candidate {
    header: Block,
    blocks: Vec<Block>,
    enter: Edge,
    backedge: Edge,
    finish: Edge,
    field: usize,
    seed: u64,
    step: u64,
    trips: u64,
    cost: usize,
}

fn edges(f: &Function, inst: Inst) -> impl Iterator<Item = (Edge, Block)> + '_ {
    f.dfg.insts[inst]
        .branch_destination(&f.dfg.jump_tables, &f.dfg.exception_tables)
        .iter()
        .enumerate()
        .map(move |(ordinal, call)| (Edge { inst, ordinal }, call.block(&f.dfg.value_lists)))
}

fn known_bound(f: &Function, finish: Edge) -> Option<(Value, u64)> {
    let InstructionData::Brif { arg, .. } = f.dfg.insts[finish.inst] else {
        return None;
    };
    let (mut condition, value, bound) = match f.dfg.insts[comparison(f, arg)?] {
        InstructionData::IntCompare {
            cond,
            args: [left, right],
            ..
        } => {
            if let Some(bound) = literal(f, right) {
                (cond, left, bound)
            } else {
                (cond.swap_args(), right, literal(f, left)?)
            }
        }
        InstructionData::IntCompareImm { cond, arg, imm, .. } => (cond, arg, imm.bits() as u64),
        _ => return None,
    };
    if finish.ordinal == 0 {
        condition = condition.complement();
    }
    if f.dfg.value_type(value) != types::I64 {
        return None;
    }
    let stop = match condition {
        IntCC::UnsignedLessThan => bound,
        IntCC::UnsignedLessThanOrEqual => bound.checked_add(1)?,
        _ => return None,
    };
    Some((f.dfg.resolve_aliases(value), stop))
}

fn discover(context: &Context, lp: Loop, budget: usize) -> Option<Candidate> {
    let f = &context.func;
    let loops = &context.loop_analysis;
    // A nested loop amortizes the copied code over the enclosing traversal.
    loops.loop_parent(lp)?;
    let header = loops.loop_header(lp);
    let mut blocks = vec![header];
    let mut cold = BTreeSet::new();
    let mut finish = None;
    let mut backedge = None;
    for block in f.layout.blocks().filter(|&b| loops.is_in_loop(b, lp)) {
        if loops.innermost_loop(block) != Some(lp) {
            return None;
        }
        if block != header {
            if context
                .cfg
                .pred_iter(block)
                .any(|p| !loops.is_in_loop(p.block, lp))
            {
                return None;
            }
            blocks.push(block);
        }
        let last = f.layout.last_inst(block)?;
        if !matches!(
            f.dfg.insts[last],
            InstructionData::Jump { .. } | InstructionData::Brif { .. }
        ) {
            return None;
        }
        for (edge, dest) in edges(f, last) {
            if dest == header {
                if backedge.replace(edge).is_some() {
                    return None;
                }
            } else if !loops.is_in_loop(dest, lp) {
                if f.layout.is_cold(dest)
                    && f.dfg.insts[f.layout.last_inst(dest)?].opcode().is_return()
                {
                    cold.insert(dest);
                } else if finish.replace(edge).is_some() {
                    return None;
                }
            }
        }
    }
    let finish = finish?;
    let backedge = backedge?;
    let (cursor, stop) = known_bound(f, finish)?;
    let gate = f.layout.inst_block(finish.inst)?;
    if !context
        .domtree
        .block_dominates(gate, f.layout.inst_block(backedge.inst)?)
    {
        return None;
    }
    // The other branch must visit this loop again.
    let continuing = Edge {
        inst: finish.inst,
        ordinal: 1 - finish.ordinal,
    };
    if !loops.is_in_loop(continuing.call(f).block(&f.dfg.value_lists), lp) {
        return None;
    }

    let mut entries = context
        .cfg
        .pred_iter(header)
        .filter(|p| !loops.is_in_loop(p.block, lp))
        .flat_map(|p| edges(f, p.inst).filter(move |&(_, to)| to == header));
    let (enter, _) = entries.next()?;
    if entries.next().is_some()
        || !matches!(
            f.dfg.insts[enter.inst],
            InstructionData::Jump { .. } | InstructionData::Brif { .. }
        )
    {
        return None;
    }
    let (argument, step) = constant_offset(f, cursor);
    let field = f
        .dfg
        .block_params(header)
        .iter()
        .position(|&param| param == argument)?;
    if step == 0
        || backedge
            .call(f)
            .args(&f.dfg.value_lists)
            .nth(field)?
            .as_value()?
            != cursor
    {
        return None;
    }
    let seed = literal(
        f,
        enter
            .call(f)
            .args(&f.dfg.value_lists)
            .nth(field)?
            .as_value()?,
    )?;
    let trips = stop.saturating_sub(seed).div_ceil(step).max(1);
    if !(2..=MAX_TRIPS).contains(&trips) {
        return None;
    }
    seed.checked_add(step.checked_mul(trips)?)?;

    // Copy only loops with concrete arithmetic to fold at each cursor value.
    // A division or remainder by a literal can collapse entirely.
    let cheapens = blocks
        .iter()
        .flat_map(|&block| f.layout.block_insts(block))
        .any(|inst| {
            let InstructionData::Binary {
                opcode: Opcode::Udiv | Opcode::Urem,
                args: [left, right],
            } = f.dfg.insts[inst]
            else {
                return false;
            };
            constant_offset(f, left).0 == argument
                && literal(f, right).is_some_and(|divisor| divisor > 1)
        });
    if !cheapens {
        return None;
    }
    blocks.extend(cold);
    let body = || blocks.iter().flat_map(|&block| f.layout.block_insts(block));
    if body().any(|inst| {
        let op = f.dfg.insts[inst].opcode();
        op.is_call() || op.can_store()
    }) {
        return None;
    }
    let cost = body()
        .filter(|&i| !matches!(f.dfg.insts[i], InstructionData::Jump { .. }))
        .count()
        .checked_mul(trips as usize - 1)?;
    (cost <= budget).then_some(Candidate {
        header,
        blocks,
        enter,
        backedge,
        finish,
        field,
        seed,
        step,
        trips,
        cost,
    })
}

fn clone_iteration(f: &mut Function, plan: &Candidate, next: Block, next_cursor: u64) -> Block {
    let mut blocks = BTreeMap::new();
    let mut values = BTreeMap::new();
    let mut instructions = BTreeMap::new();
    for &original in &plan.blocks {
        let copy = f.dfg.make_block();
        f.layout.insert_block(copy, next);
        if f.layout.is_cold(original) {
            f.layout.set_cold(copy);
        }
        blocks.insert(original, copy);
        for param in f.dfg.block_params(original).to_vec() {
            let ty = f.dfg.value_type(param);
            let value = f.dfg.append_block_param(copy, ty);
            values.insert(param, value);
        }
        for inst in f.layout.block_insts(original).collect::<Vec<_>>() {
            let duplicate = f.dfg.clone_inst(inst);
            f.layout.append_inst(duplicate, copy);
            f.set_srcloc(duplicate, f.srcloc(inst));
            instructions.insert(inst, duplicate);
            let results = f.dfg.inst_results(duplicate).to_vec();
            for (old, new) in f.dfg.inst_results(inst).to_vec().into_iter().zip(results) {
                if f.source_placed_insts.contains(&inst) {
                    f.preserve_value_placement(new);
                }
                values.insert(old, new);
            }
        }
    }
    for (&original, &copy) in &instructions {
        f.dfg
            .map_inst_values(copy, |value| values.get(&value).copied().unwrap_or(value));
        if original == plan.finish.inst {
            Edge {
                inst: copy,
                ordinal: 1 - plan.finish.ordinal,
            }
            .jump(f);
        }
        for (edge, to) in edges(f, copy).collect::<Vec<_>>() {
            if to == plan.header {
                debug_assert_eq!(original, plan.backedge.inst);
                let mut cursor = FuncCursor::new(f).at_inst(copy);
                cursor.use_srcloc(original);
                let index = cursor.ins().iconst(types::I64, next_cursor as i64);
                edge.redirect(f, next, Some((plan.field, index)));
            } else {
                edge.redirect(f, blocks[&to], None);
            }
        }
    }
    blocks[&plan.header]
}

pub(super) fn specialize(context: &mut Context) -> usize {
    if context.func.dfg.values_labels.is_some() || !context.func.debug_tags.is_empty() {
        return 0;
    }
    context.func.dfg.resolve_all_aliases();
    let mut budget = MAX_EXTRA_INSTRUCTIONS;
    let mut count = 0;
    loop {
        context.flowgraph();
        context.compute_loop_analysis();
        let Some(plan) = context
            .loop_analysis
            .loops()
            .find_map(|lp| discover(context, lp, budget))
        else {
            break;
        };
        let f = &mut context.func;
        let mut next = plan.header;
        for iteration in (1..plan.trips).rev() {
            next = clone_iteration(f, &plan, next, plan.seed + iteration * plan.step);
        }
        plan.enter.redirect(f, next, None);
        plan.finish.jump(f);
        budget -= plan.cost;
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Linkage, Module, default_libcall_names};

    fn example(module: &JITModule, step: u64, stop: u64) -> Context {
        let mut context = module.make_context();
        context
            .func
            .signature
            .params
            .push(AbiParam::new(types::I64));
        context
            .func
            .signature
            .returns
            .push(AbiParam::new(types::I64));
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        let outer = b.create_block();
        let inner = b.create_block();
        let advance = b.create_block();
        let finish = b.create_block();
        let error = b.create_block();
        let done = b.create_block();
        b.append_block_params_for_function_params(entry);
        let fail_at = b.block_params(entry)[0];
        let pass = b.append_block_param(outer, types::I64);
        let initial = b.append_block_param(outer, types::I64);
        let index = b.append_block_param(inner, types::I64);
        let carried = b.append_block_param(inner, types::I64);

        b.switch_to_block(entry);
        let zero = b.ins().iconst(types::I64, 0);
        let divisor = b.ins().iconst(types::I64, 2);
        b.ins().jump(outer, &[zero.into(), zero.into()]);

        b.switch_to_block(outer);
        b.ins().jump(inner, &[zero.into(), initial.into()]);

        b.switch_to_block(inner);
        let part = b.ins().udiv(index, divisor);
        let sum = b.ins().iadd(carried, part);
        let fail = b.ins().icmp(IntCC::Equal, index, fail_at);
        b.ins().brif(fail, error, &[], advance, &[]);

        b.switch_to_block(error);
        b.set_cold_block(error);
        // This return uses definitions from the specific failed visit.
        let failed_sum = b.ins().iadd_imm(sum, -50);
        b.ins().return_(&[failed_sum]);

        b.switch_to_block(advance);
        let next = b.ins().iadd_imm(index, step as i64);
        let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, stop as i64);
        b.ins()
            .brif(more, inner, &[next.into(), sum.into()], finish, &[]);

        b.switch_to_block(finish);
        let next_pass = b.ins().iadd_imm(pass, 1);
        let repeat = b.ins().icmp_imm(IntCC::UnsignedLessThan, next_pass, 3);
        b.ins()
            .brif(repeat, outer, &[next_pass.into(), sum.into()], done, &[]);

        b.switch_to_block(done);
        b.ins().return_(&[sum]);
        b.seal_all_blocks();
        b.finalize();
        context
    }

    #[test]
    fn specializes_exact_visits_and_preserves_cold_use_and_final_result() {
        let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
        let base = example(&module, 1, 5);
        let mut candidate = example(&module, 1, 5);
        assert_eq!(specialize(&mut candidate), 1);
        candidate.verify(module.isa()).unwrap();
        let mut copies = 0;
        for block in candidate.func.layout.blocks() {
            copies += candidate
                .func
                .layout
                .block_insts(block)
                .filter(|&inst| candidate.func.dfg.insts[inst].opcode() == Opcode::Udiv)
                .count();
        }
        assert_eq!(copies, 5);

        let mut ids = Vec::new();
        for (name, mut context) in [("checked_base", base), ("checked_specialized", candidate)] {
            let id = module
                .declare_function(name, Linkage::Local, &context.func.signature)
                .unwrap();
            module.define_function(id, &mut context).unwrap();
            ids.push(id);
        }
        module.finalize_definitions().unwrap();
        let runners = ids
            .iter()
            .map(|&id| unsafe {
                // Both finalized functions use the declared (I64) -> I64 signature.
                std::mem::transmute::<_, unsafe extern "C" fn(i64) -> i64>(
                    module.get_finalized_function(id),
                )
            })
            .collect::<Vec<_>>();
        for (input, expected) in [(0, -50), (1, -50), (2, -49), (3, -48), (4, -46), (9, 12)] {
            assert_eq!(unsafe { runners[0](input) }, expected);
            assert_eq!(unsafe { runners[1](input) }, expected);
        }
    }

    #[test]
    fn declines_a_wrapping_cursor() {
        let module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
        let mut context = example(&module, 1 << 63, u64::MAX);
        assert_eq!(specialize(&mut context), 0);
    }
}
