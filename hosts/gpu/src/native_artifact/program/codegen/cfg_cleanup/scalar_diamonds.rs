//! Fold small branches whose arms only compute non-trapping scalar values.
use cranelift_codegen::{
    cursor::{Cursor, FuncCursor},
    ir::{Block, Function, Inst, InstBuilder, InstructionData, Opcode, Value},
};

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
    let entry = function.layout.entry_block();
    let blocks = function.layout.blocks().collect::<Vec<_>>();
    let mut folded = 0;
    for block in blocks {
        let Some(branch) = function.layout.last_inst(block) else {
            continue;
        };
        let InstructionData::Brif {
            arg: condition,
            blocks: arms,
            ..
        } = function.dfg.insts[branch]
        else {
            continue;
        };
        let [yes, no] = arms.map(|arm| arm.block(&function.dfg.value_lists));
        if yes == no
            || [yes, no].into_iter().any(|arm| {
                arm == block
                    || Some(arm) == entry
                    || incoming[arm.as_u32() as usize] != 1
                    || function.layout.is_cold(arm) != function.layout.is_cold(block)
                    || !function.dfg.block_params(arm).is_empty()
            })
        {
            continue;
        }
        let Some((left, join, left_args)) = arm(function, yes) else {
            continue;
        };
        let Some((right, target, right_args)) = arm(function, no) else {
            continue;
        };
        if left.len() + right.len() > 6
            || join != target
            || [block, yes, no].contains(&join)
            || left_args.len() != right_args.len()
            || left_args
                .iter()
                .zip(&right_args)
                .filter(|(left, right)| left != right)
                .count()
                > 2
        {
            continue;
        }
        for inst in left.into_iter().chain(right) {
            function.layout.remove_inst(inst);
            function.layout.insert_inst(inst, branch);
        }
        for arm in [yes, no] {
            let jump = function.layout.last_inst(arm).expect("checked arm jump");
            function.layout.remove_inst(jump);
            function.layout.remove_block(arm);
        }
        let mut cursor = FuncCursor::new(function).at_inst(branch);
        let args = left_args
            .into_iter()
            .zip(right_args)
            .map(|(left, right)| {
                if left == right {
                    left.into()
                } else {
                    cursor.ins().select(condition, left, right).into()
                }
            })
            .collect::<Vec<_>>();
        cursor.ins().jump(join, &args);
        cursor.remove_inst();
        folded += 1;
    }
    folded
}

fn arm(function: &Function, block: Block) -> Option<(Vec<Inst>, Block, Vec<Value>)> {
    let jump = function.layout.last_inst(block)?;
    let InstructionData::Jump { destination, .. } = function.dfg.insts[jump] else {
        return None;
    };
    let join = destination.block(&function.dfg.value_lists);
    let mut body = Vec::new();
    for inst in function
        .layout
        .block_insts(block)
        .take_while(|&inst| inst != jump)
    {
        if body.len() >= 4
            || !matches!(
                function.dfg.insts[inst].opcode(),
                Opcode::Iconst
                    | Opcode::Iadd
                    | Opcode::Isub
                    | Opcode::Icmp
                    | Opcode::IcmpImm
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
    let args = destination
        .args(&function.dfg.value_lists)
        .map(|arg| arg.as_value().map(|arg| function.dfg.resolve_aliases(arg)))
        .collect::<Option<Vec<_>>>()?;
    Some((body, join, args))
}
