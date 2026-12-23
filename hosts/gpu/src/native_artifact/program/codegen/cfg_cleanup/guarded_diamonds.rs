//! Share the continuation of two checked, non-trapping scalar paths.
use cranelift_codegen::{
    cursor::{Cursor, FuncCursor},
    ir::{Block, BlockArg, BlockCall, Function, Inst, InstBuilder, InstructionData, Opcode, Value},
};

struct Arm {
    entry: Block,
    success: Block,
    body: Vec<Inst>,
    ok: Value,
    target: Block,
    results: Vec<Value>,
    failure: Block,
    errors: Vec<Value>,
}

pub(in crate::native_artifact) fn fold(function: &mut Function) -> usize {
    if function.preferred_fallthrough.is_some()
        || function.dfg.values_labels.is_some()
        || !function.debug_tags.is_empty()
    {
        return 0;
    }
    let mut incoming = vec![0u8; function.dfg.num_blocks()];
    for block in function.layout.blocks() {
        for target in function.block_successors(block) {
            let count = &mut incoming[target.as_u32() as usize];
            *count = count.saturating_add(1);
        }
    }
    let blocks = function.layout.blocks().collect::<Vec<_>>();
    let mut folded = 0;
    for block in blocks {
        let Some(branch) = function.layout.last_inst(block) else {
            continue;
        };
        let InstructionData::Brif {
            arg: condition,
            blocks: edges,
            ..
        } = function.dfg.insts[branch]
        else {
            continue;
        };
        let [yes, no] = edges.map(|edge| edge.block(&function.dfg.value_lists));
        let Some(yes) = arm(function, block, yes, &incoming) else {
            continue;
        };
        let Some(no) = arm(function, block, no, &incoming) else {
            continue;
        };
        let removed = [yes.entry, yes.success, no.entry, no.success];
        if removed
            .iter()
            .enumerate()
            .any(|(i, item)| removed[..i].contains(item))
            || yes.target != no.target
            || yes.failure != no.failure
            || yes.target == yes.failure
            || removed.contains(&yes.target)
            || removed.contains(&yes.failure)
            || yes.body.len() + no.body.len() > 14
            || yes.results.len() != no.results.len()
            || yes.errors.len() != no.errors.len()
            || function.dfg.value_type(yes.ok) != function.dfg.value_type(no.ok)
        {
            continue;
        }
        for inst in yes.body.into_iter().chain(no.body) {
            function.layout.remove_inst(inst);
            function.layout.insert_inst(inst, branch);
        }
        for arm in removed {
            let terminator = function.layout.last_inst(arm).expect("checked guarded arm");
            function.layout.remove_inst(terminator);
            function.layout.remove_block(arm);
        }
        let mut cursor = FuncCursor::new(function).at_inst(branch);
        let ok = cursor.ins().select(condition, yes.ok, no.ok);
        let results = select(&mut cursor, condition, yes.results, no.results);
        let errors = select(&mut cursor, condition, yes.errors, no.errors);
        cursor
            .ins()
            .brif(ok, yes.target, &results, yes.failure, &errors);
        cursor.remove_inst();
        folded += 1;
    }
    folded
}

fn single_predecessor(function: &Function, origin: Block, block: Block, incoming: &[u8]) -> bool {
    origin != block
        && Some(block) != function.layout.entry_block()
        && incoming[block.as_u32() as usize] == 1
        && function.layout.is_cold(origin) == function.layout.is_cold(block)
        && function.dfg.block_params(block).is_empty()
}

fn arm(function: &Function, origin: Block, entry: Block, incoming: &[u8]) -> Option<Arm> {
    if !single_predecessor(function, origin, entry, incoming) {
        return None;
    }
    let guard = function.layout.last_inst(entry)?;
    let InstructionData::Brif {
        arg: ok,
        blocks: [success_edge, fail_edge],
        ..
    } = function.dfg.insts[guard]
    else {
        return None;
    };
    let success = success_edge.block(&function.dfg.value_lists);
    if success == origin || !single_predecessor(function, entry, success, incoming) {
        return None;
    }
    let jump = function.layout.last_inst(success)?;
    let InstructionData::Jump { destination, .. } = function.dfg.insts[jump] else {
        return None;
    };
    let target = destination.block(&function.dfg.value_lists);
    if target == origin || target == entry || target == success {
        return None;
    }
    let mut body = Vec::new();
    for (block, terminator) in [(entry, guard), (success, jump)] {
        for inst in function
            .layout
            .block_insts(block)
            .take_while(|&inst| inst != terminator)
        {
            if body.len() >= 9
                || !matches!(
                    function.dfg.insts[inst].opcode(),
                    Opcode::Iconst
                        | Opcode::Iadd
                        | Opcode::IaddImm
                        | Opcode::Isub
                        | Opcode::Imul
                        | Opcode::Ishl
                        | Opcode::Icmp
                        | Opcode::IcmpImm
                        | Opcode::UaddOverflow
                        | Opcode::UsubOverflow
                        | Opcode::Uextend
                        | Opcode::Sextend
                        | Opcode::Ireduce
                        | Opcode::Band
                        | Opcode::Bor
                        | Opcode::Bxor
                        | Opcode::Bnot
                )
            {
                return None;
            }
            body.push(inst);
        }
    }
    Some(Arm {
        entry,
        success,
        body,
        ok,
        target,
        results: args(function, destination)?,
        failure: fail_edge.block(&function.dfg.value_lists),
        errors: args(function, fail_edge)?,
    })
}

fn args(function: &Function, edge: BlockCall) -> Option<Vec<Value>> {
    edge.args(&function.dfg.value_lists)
        .map(|arg| arg.as_value().map(|v| function.dfg.resolve_aliases(v)))
        .collect()
}

fn select(
    cursor: &mut FuncCursor<'_>,
    condition: Value,
    yes: Vec<Value>,
    no: Vec<Value>,
) -> Vec<BlockArg> {
    yes.into_iter()
        .zip(no)
        .map(|(yes, no)| {
            if yes == no {
                yes.into()
            } else {
                cursor.ins().select(condition, yes, no).into()
            }
        })
        .collect()
}
