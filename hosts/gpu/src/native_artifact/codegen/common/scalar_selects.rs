//! Convert small pure scalar choices, including empty source-edge chains, to
//! SSA selects. Resource debits, memory, calls and checked error edges cannot
//! enter an arm: only explicitly nontrapping integer instructions move.
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::{
    Block, BlockArg, Function, Inst, InstBuilder, InstructionData, Opcode as O, Value, ValueDef,
};

const MAX_BLOCKS: usize = 8;
const MAX_INSTRUCTIONS: usize = 128;
const MAX_SELECTS: usize = 8;

struct Arm {
    blocks: Vec<Block>,
    join: Block,
    arguments: Vec<Value>,
    instructions: usize,
    flag_literals: Vec<Value>,
}

impl Arm {
    fn moved_instructions(&self, other: &Self, forwarded: Option<(Value, Value)>) -> usize {
        let kept_literals = self
            .flag_literals
            .iter()
            .filter(|&&value| {
                forwarded.is_none_or(|(own, _)| own != value)
                    || self
                        .arguments
                        .iter()
                        .zip(&other.arguments)
                        .any(|(&own, &peer)| own == value && forwarded != Some((own, peer)))
            })
            .count();
        self.instructions + kept_literals
    }
}

fn flag_literal(function: &Function, value: Value) -> Option<bool> {
    let ValueDef::Result(inst, _) = function.dfg.value_def(function.dfg.resolve_aliases(value))
    else {
        return None;
    };
    match function.dfg.insts[inst] {
        InstructionData::UnaryImm {
            opcode: O::Iconst,
            imm,
        } => match imm.bits() {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        },
        _ => None,
    }
}

fn normalized_flag(function: &Function, value: Value) -> bool {
    let ValueDef::Result(inst, _) = function.dfg.value_def(function.dfg.resolve_aliases(value))
    else {
        return false;
    };
    match function.dfg.insts[inst] {
        InstructionData::BinaryImm64 {
            opcode: O::BandImm,
            imm,
            ..
        } => imm.bits() == 1,
        ref data => matches!(data.opcode(), O::Icmp | O::IcmpImm | O::Fcmp),
    }
}

fn pure(function: &Function, inst: Inst) -> bool {
    matches!(
        function.dfg.insts[inst].opcode(),
        O::Iconst
            | O::Iadd
            | O::IaddImm
            | O::Isub
            | O::Imul
            | O::ImulImm
            | O::Band
            | O::BandImm
            | O::Bor
            | O::BorImm
            | O::Bxor
            | O::BxorImm
            | O::Bnot
            | O::Icmp
            | O::IcmpImm
            | O::Ishl
            | O::IshlImm
            | O::Ushr
            | O::UshrImm
            | O::Sshr
            | O::SshrImm
            | O::Select
    ) && function.dfg.inst_results(inst).len() == 1
        && function
            .dfg
            .inst_results(inst)
            .iter()
            .chain(function.dfg.inst_args(inst))
            .all(|&value| {
                let ty = function.dfg.value_type(value);
                ty.is_int() && ty.bits() <= 64
            })
}

fn arm(
    function: &Function,
    root: Block,
    start: Block,
    predecessors: &[usize],
    maximum_instructions: usize,
) -> Option<Arm> {
    let mut blocks = Vec::new();
    let mut current = start;
    let mut instructions = 0;
    let mut flag_literals = Vec::new();
    for _ in 0..MAX_BLOCKS {
        // An arm must be reachable only from this branch and its own chain.
        // Never speculate a shared continuation, loop header or block phi.
        if current == root
            || blocks.contains(&current)
            || predecessors[current.as_u32() as usize] != 1
            || !function.dfg.block_params(current).is_empty()
        {
            return None;
        }
        let end = function.layout.last_inst(current)?;
        let InstructionData::Jump { destination, .. } = function.dfg.insts[end] else {
            return None;
        };
        for inst in function.layout.block_insts(current) {
            if inst != end {
                if !pure(function, inst) {
                    return None;
                }
                let value = function.dfg.first_result(inst);
                if flag_literal(function, value).is_some() {
                    flag_literals.push(value);
                } else {
                    instructions += 1;
                }
                if instructions > maximum_instructions
                    || instructions + flag_literals.len() > MAX_INSTRUCTIONS
                {
                    return None;
                }
            }
        }
        blocks.push(current);
        let join = destination.block(&function.dfg.value_lists);
        if predecessors[join.as_u32() as usize] != 1 {
            let arguments = destination
                .args(&function.dfg.value_lists)
                .map(|arg| arg.as_value().map(|v| function.dfg.resolve_aliases(v)))
                .collect::<Option<Vec<_>>>()?;
            return (join != root && !blocks.contains(&join)).then_some(Arm {
                blocks,
                join,
                arguments,
                instructions,
                flag_literals,
            });
        }
        if destination.len(&function.dfg.value_lists) != 0 {
            return None;
        }
        current = join;
    }
    None
}

pub(in crate::native_artifact) fn optimize(function: &mut Function) -> usize {
    optimize_with_limits(function, MAX_INSTRUCTIONS, MAX_SELECTS)
}

/// Keep the same effect/trap proof while bounding speculation and the number
/// of simultaneously live selected values. Limits are compile-time policy;
/// they introduce no runtime checks or dispatch.
pub(in crate::native_artifact) fn optimize_with_limits(
    function: &mut Function,
    maximum_instructions: usize,
    maximum_selects: usize,
) -> usize {
    let maximum_instructions = maximum_instructions.min(MAX_INSTRUCTIONS);
    let maximum_selects = maximum_selects.min(MAX_SELECTS);
    let mut changed = 0;
    for _ in 0..4 {
        let mut predecessors = vec![0usize; function.dfg.num_blocks()];
        for block in function.layout.blocks() {
            if let Some(inst) = function.layout.last_inst(block) {
                for call in function.dfg.insts[inst]
                    .branch_destination(&function.dfg.jump_tables, &function.dfg.exception_tables)
                {
                    predecessors[call.block(&function.dfg.value_lists).as_u32() as usize] += 1;
                }
            }
        }
        let mut round = 0;
        let candidates = function.layout.blocks().collect::<Vec<_>>();
        for root in candidates {
            if !function.layout.is_block_inserted(root) {
                continue;
            }
            let Some(branch) = function.layout.last_inst(root) else {
                continue;
            };
            let InstructionData::Brif { arg, blocks, .. } = function.dfg.insts[branch] else {
                continue;
            };
            if blocks
                .iter()
                .any(|call| call.len(&function.dfg.value_lists) != 0)
            {
                continue;
            }
            let Some(yes) = arm(
                function,
                root,
                blocks[0].block(&function.dfg.value_lists),
                &predecessors,
                maximum_instructions,
            ) else {
                continue;
            };
            let Some(no) = arm(
                function,
                root,
                blocks[1].block(&function.dfg.value_lists),
                &predecessors,
                maximum_instructions,
            ) else {
                continue;
            };
            if yes.join != no.join
                || yes.blocks.iter().any(|b| no.blocks.contains(b))
                || yes.arguments.len() != no.arguments.len()
                || yes.arguments.len() != function.dfg.block_params(yes.join).len()
            {
                continue;
            }
            let pairs = yes
                .arguments
                .iter()
                .copied()
                .zip(no.arguments.iter().copied());
            let mut distinct = Vec::new();
            for (a, b) in pairs {
                if a != b && !distinct.contains(&(a, b)) {
                    distinct.push((a, b));
                }
            }
            let forwarded = normalized_flag(function, arg)
                .then(|| {
                    distinct.iter().copied().find(|&(a, b)| {
                        function.dfg.value_type(a) == function.dfg.value_type(arg)
                            && function.dfg.value_type(b) == function.dfg.value_type(arg)
                            && flag_literal(function, a) == Some(true)
                            && flag_literal(function, b) == Some(false)
                    })
                })
                .flatten();
            if distinct.is_empty()
                || distinct.len() - usize::from(forwarded.is_some()) > maximum_selects
                || yes.moved_instructions(&no, forwarded) > maximum_instructions
                || no.moved_instructions(&yes, forwarded.map(|(a, b)| (b, a)))
                    > maximum_instructions
                || distinct.iter().any(|&(a, b)| {
                    let ty = function.dfg.value_type(a);
                    ty != function.dfg.value_type(b) || !ty.is_int() || ty.bits() > 64
                })
            {
                continue;
            }
            // Move instructions in their original arm order, before the
            // branch. The explicit whitelist excludes effects and traps.
            // Original SSA and the sole-predecessor proof give dominance.
            for block in yes.blocks.iter().chain(&no.blocks) {
                let end = function.layout.last_inst(*block).unwrap();
                for inst in function.layout.block_insts(*block).collect::<Vec<_>>() {
                    function.layout.remove_inst(inst);
                    if inst != end {
                        function.layout.insert_inst(inst, branch);
                    }
                }
                function.layout.remove_block(*block);
            }
            let mut selections = Vec::new();
            {
                let mut cursor = FuncCursor::new(function).at_inst(branch);
                for &(a, b) in &distinct {
                    // A true/false join can reuse the condition itself when it
                    // already has the canonical zero-or-one representation.
                    let selected = if Some((a, b)) == forwarded {
                        arg
                    } else {
                        cursor.ins().select(arg, a, b)
                    };
                    selections.push(((a, b), selected));
                }
            }
            let arguments = yes
                .arguments
                .iter()
                .copied()
                .zip(no.arguments.iter().copied())
                .map(|(a, b)| {
                    BlockArg::Value(if a == b {
                        a
                    } else {
                        selections
                            .iter()
                            .find(|(pair, _)| *pair == (a, b))
                            .unwrap()
                            .1
                    })
                })
                .collect::<Vec<_>>();
            function.dfg.replace(branch).jump(yes.join, &arguments);
            round += 1;
        }
        changed += round;
        if round == 0 {
            break;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, MemFlags, types};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_module::{Linkage, Module, default_libcall_names};

    #[test]
    fn scalar_select_reuses_a_normalized_flag_beside_a_selected_value() {
        for normalized in [true, false] {
            let mut function = Function::new();
            function.signature.params = vec![
                AbiParam::new(types::I8),
                AbiParam::new(types::I64),
                AbiParam::new(types::I64),
            ];
            function.signature.returns = vec![AbiParam::new(types::I8), AbiParam::new(types::I64)];
            let (entry, condition) = {
                let mut fc = FunctionBuilderContext::new();
                let mut b = FunctionBuilder::new(&mut function, &mut fc);
                let entry = b.create_block();
                let yes = b.create_block();
                let no = b.create_block();
                let join = b.create_block();
                b.append_block_params_for_function_params(entry);
                b.append_block_param(join, types::I8);
                b.append_block_param(join, types::I64);
                b.switch_to_block(entry);
                let [truth, left, right] = <[Value; 3]>::try_from(b.block_params(entry)).unwrap();
                let condition = if normalized {
                    b.ins().band_imm(truth, 1)
                } else {
                    truth
                };
                b.ins().brif(condition, yes, &[], no, &[]);
                b.switch_to_block(yes);
                let one = b.ins().iconst(types::I8, 1);
                b.ins().jump(join, &[one.into(), left.into()]);
                b.switch_to_block(no);
                let zero = b.ins().iconst(types::I8, 0);
                b.ins().jump(join, &[zero.into(), right.into()]);
                b.switch_to_block(join);
                let results = b.block_params(join).to_vec();
                b.ins().return_(&results);
                b.seal_all_blocks();
                b.finalize();
                (entry, condition)
            };
            assert_eq!(
                optimize_with_limits(&mut function, 0, 1),
                usize::from(normalized)
            );
            if normalized {
                let branch = function.layout.last_inst(entry).unwrap();
                let InstructionData::Jump { destination, .. } = function.dfg.insts[branch] else {
                    panic!("the canonical flag and selected value should reach the common join");
                };
                let args = destination
                    .args(&function.dfg.value_lists)
                    .collect::<Vec<_>>();
                assert_eq!(args[0], BlockArg::Value(condition));
                assert_eq!(
                    function
                        .layout
                        .block_insts(entry)
                        .filter(|&inst| function.dfg.insts[inst].opcode() == O::Select)
                        .count(),
                    1
                );
            }
        }
    }

    #[test]
    fn scalar_select_empty_chains_keep_full_width_values_and_nonzero_truth() {
        let mut module = cranelift_jit::JITModule::new(
            cranelift_jit::JITBuilder::with_flags(
                &[("opt_level", "speed")],
                default_libcall_names(),
            )
            .unwrap(),
        );
        let mut context = module.make_context();
        context.func.signature.params = vec![AbiParam::new(types::I64); 3];
        context.func.signature.returns = vec![AbiParam::new(types::I64)];
        let id = module
            .declare_function("select_chains", Linkage::Local, &context.func.signature)
            .unwrap();
        let mut fc = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut fc);
            let entry = b.create_block();
            let yes = b.create_block();
            let next = b.create_block();
            let no = b.create_block();
            let join = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.append_block_param(join, types::I64);
            b.switch_to_block(entry);
            let condition = b.block_params(entry)[0];
            let a = b.block_params(entry)[1];
            let c = b.block_params(entry)[2];
            b.ins().brif(condition, yes, &[], no, &[]);
            b.switch_to_block(yes);
            let left = b.ins().iadd_imm(a, 1);
            b.ins().jump(next, &[]);
            b.switch_to_block(next);
            b.ins().jump(join, &[left.into()]);
            b.switch_to_block(no);
            let right = b.ins().iadd_imm(c, 2);
            b.ins().jump(join, &[right.into()]);
            b.switch_to_block(join);
            let selected = b.block_params(join)[0];
            b.ins().return_(&[selected]);
            b.seal_all_blocks();
            b.finalize();
        }
        let before = context.func.display().to_string();
        for (instructions, selects) in [(0, 1), (1, 0)] {
            let mut limited = context.func.clone();
            assert_eq!(optimize_with_limits(&mut limited, instructions, selects), 0);
            assert_eq!(limited.display().to_string(), before);
        }
        let mut original_policy = context.func.clone();
        assert_eq!(optimize(&mut original_policy), 1);
        assert_eq!(optimize_with_limits(&mut context.func, 1, 1), 1);
        assert_eq!(
            context.func.display().to_string(),
            original_policy.display().to_string()
        );
        context.compute_cfg();
        context.compute_domtree();
        context.verify(module.isa()).unwrap();
        assert_eq!(context.func.layout.blocks().count(), 2);
        module.define_function(id, &mut context).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: this matching JIT function is owned by `module`, remains
        // live during all calls and takes/returns exactly the declared words.
        let entry: unsafe extern "C" fn(u64, u64, u64) -> u64 =
            unsafe { core::mem::transmute(module.get_finalized_function(id)) };
        for condition in [0, 1, 2, u64::MAX] {
            for (a, b) in [(0, 1), (u64::MAX, 7), (1 << 63, u64::MAX)] {
                assert_eq!(
                    unsafe { entry(condition, a, b) },
                    if condition == 0 {
                        b.wrapping_add(2)
                    } else {
                        a.wrapping_add(1)
                    }
                );
            }
        }
    }

    #[test]
    fn scalar_select_rejects_memory_traps_and_shared_arms() {
        for variant in 0..4 {
            let mut function = Function::new();
            function.signature.params = vec![AbiParam::new(types::I64); 3];
            function.signature.returns = vec![AbiParam::new(types::I64)];
            let mut fc = FunctionBuilderContext::new();
            {
                let mut b = FunctionBuilder::new(&mut function, &mut fc);
                let entry = b.create_block();
                let yes = b.create_block();
                let no = b.create_block();
                let join = b.create_block();
                b.append_block_params_for_function_params(entry);
                b.append_block_param(join, types::I64);
                b.switch_to_block(entry);
                let condition = b.block_params(entry)[0];
                let a = b.block_params(entry)[1];
                let c = b.block_params(entry)[2];
                b.ins().brif(condition, yes, &[], no, &[]);
                b.switch_to_block(yes);
                let value = match variant {
                    0 => b.ins().load(types::I64, MemFlags::new(), a, 0),
                    1 => {
                        b.ins().store(MemFlags::new(), c, a, 0);
                        c
                    }
                    2 => b.ins().udiv(a, c),
                    _ => a,
                };
                b.ins().jump(join, &[value.into()]);
                b.switch_to_block(no);
                if variant == 3 {
                    b.ins().jump(yes, &[]);
                } else {
                    b.ins().jump(join, &[c.into()]);
                }
                b.switch_to_block(join);
                let selected = b.block_params(join)[0];
                b.ins().return_(&[selected]);
                b.seal_all_blocks();
                b.finalize();
            }
            assert_eq!(optimize(&mut function), 0, "variant {variant}");
        }
    }
}
