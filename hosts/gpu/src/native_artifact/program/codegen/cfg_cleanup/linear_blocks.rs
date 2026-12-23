//! Join blocks along an unconditional edge with one predecessor.
use cranelift_codegen::ir::{Function, InstructionData};

pub(in crate::native_artifact) fn merge(function: &mut Function) -> usize {
    merge_with_layout(function, false)
}

/// Move a later sole successor next to its predecessor before joining them.
pub(in crate::native_artifact) fn merge_forward(function: &mut Function) -> usize {
    merge_with_layout(function, true)
}

fn merge_with_layout(function: &mut Function, follow_forward_edges: bool) -> usize {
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
    let order = follow_forward_edges.then(|| {
        let mut order = vec![0; function.dfg.num_blocks()];
        for (i, block) in function.layout.blocks().enumerate() {
            order[block.as_u32() as usize] = i;
        }
        order
    });
    let mut merged = 0;
    let mut head = function.layout.entry_block();
    while let Some(block) = head {
        let Some(next) = function.layout.next_block(block) else {
            break;
        };
        head = Some(next);
        let Some(jump) = function.layout.last_inst(block) else {
            continue;
        };
        let InstructionData::Jump { destination, .. } = function.dfg.insts[jump] else {
            continue;
        };
        let target = destination.block(&function.dfg.value_lists);
        if incoming[target.as_u32() as usize] != 1
            || (target != next
                && order.as_ref().is_none_or(|order| {
                    order[target.as_u32() as usize] <= order[block.as_u32() as usize]
                }))
            || function.layout.is_cold(block) != function.layout.is_cold(target)
        {
            continue;
        }
        let params = function.dfg.block_params(target);
        let args = destination.args(&function.dfg.value_lists);
        if params.len() != args.len() {
            continue;
        }
        let Some(aliases) = params
            .iter()
            .zip(args)
            .map(|(&param, arg)| {
                let arg = function.dfg.resolve_aliases(arg.as_value()?);
                (param != arg && function.dfg.value_type(param) == function.dfg.value_type(arg))
                    .then_some((param, arg))
            })
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        // The only predecessor supplies all parameters. Move the successor's
        // instructions here and keep the uses of its parameters through aliases.
        function
            .dfg
            .detach_block_params(target)
            .clear(&mut function.dfg.value_lists);
        for (param, arg) in aliases {
            function.dfg.change_to_alias(param, arg);
        }
        function.layout.remove_inst(jump);
        while let Some(inst) = function.layout.first_inst(target) {
            function.layout.remove_inst(inst);
            function.layout.append_inst(inst, block);
        }
        function.layout.remove_block(target);
        merged += 1;
        head = Some(block);
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{
        ir::{AbiParam, InstBuilder, types},
        settings, verify_function,
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn merges_the_successor_and_aliases_its_parameter() {
        let mut function = Function::new();
        function.signature.params.push(AbiParam::new(types::I64));
        function.signature.returns.push(AbiParam::new(types::I64));
        let mut context = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut function, &mut context);
        let entry = builder.create_block();
        let next = builder.create_block();
        builder.append_block_params_for_function_params(entry);
        let value = builder.block_params(entry)[0];
        let parameter = builder.append_block_param(next, types::I64);
        builder.switch_to_block(entry);
        builder.ins().jump(next, &[value.into()]);
        builder.switch_to_block(next);
        let result = builder.ins().iadd_imm(parameter, 7);
        builder.ins().return_(&[result]);
        builder.seal_all_blocks();
        builder.finalize();

        assert_eq!(merge(&mut function), 1);
        assert_eq!(function.layout.blocks().count(), 1);
        assert_eq!(function.dfg.resolve_aliases(parameter), value);
        verify_function(&function, &settings::Flags::new(settings::builder())).unwrap();
    }

    #[test]
    fn keeps_successors_reached_from_two_predecessors() {
        let mut function = Function::new();
        function.signature.params.push(AbiParam::new(types::I8));
        let mut context = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut function, &mut context);
        let entry = builder.create_block();
        let left = builder.create_block();
        let right = builder.create_block();
        let joined = builder.create_block();
        builder.append_block_params_for_function_params(entry);
        builder.switch_to_block(entry);
        let condition = builder.block_params(entry)[0];
        builder.ins().brif(condition, left, &[], right, &[]);
        for block in [left, right] {
            builder.switch_to_block(block);
            builder.ins().jump(joined, &[]);
        }
        builder.switch_to_block(joined);
        builder.ins().return_(&[]);
        builder.seal_all_blocks();
        builder.finalize();

        assert_eq!(merge(&mut function), 0);
        verify_function(&function, &settings::Flags::new(settings::builder())).unwrap();
    }
}
