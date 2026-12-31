//! Emit scalar self calls as direct Cranelift calls with bounded stack frames.
use crate::native_artifact::{
    NativeCompileLimits,
    abi::{STATUS_ABI, STATUS_ADMISSION, STATUS_INTEGRITY, STATUS_OK},
    compiler::{backend, limit, primitive},
    control_compiler::literal_equal,
    program::footprint::{Activation, MachineBodies},
};
use cranelift_codegen::ir::{
    AbiParam, InstBuilder, MemFlags, StackSlotData, StackSlotKind, condcodes::IntCC, types::I64,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeIterationAction, NativeMatchAction, NativeMatchTerminator, NativeProgramArtifactPlan,
    NativeScalarRecursion,
};

type Result<T> = super::Result<T>;

pub(in crate::native_artifact::program::thin) fn compile<M: Module>(
    module: &mut M,
    plan: &NativeProgramArtifactPlan,
    limits: NativeCompileLimits,
    bodies: &mut MachineBodies,
) -> Result<Vec<Option<FuncId>>> {
    let mut blocks = plan.blocks().len() as u64;
    for block in plan.blocks() {
        if let NativeIterationAction::RecursiveScalar { function, .. } = block.action() {
            blocks = blocks
                .checked_add(function.blocks().len() as u64)
                .ok_or_else(|| backend("recursive scalar block count overflows"))?;
            limit(
                "native control and recursive blocks",
                blocks,
                limits.max_nodes,
            )?;
        }
    }
    plan.blocks()
        .iter()
        .enumerate()
        .map(|(site, block)| match block.action() {
            NativeIterationAction::RecursiveScalar { function, .. } => {
                definition(module, site, function, bodies).map(Some)
            }
            _ => Ok(None),
        })
        .collect()
}

fn is_tail_site(function: &NativeScalarRecursion, first: usize) -> bool {
    let mut value = function.call(first).expect("recursive call site").result;
    let mut site = first;
    for _ in function.blocks() {
        let NativeMatchTerminator::Jump(next) = function.blocks()[site].terminator() else {
            return function.blocks()[site].terminator() == NativeMatchTerminator::Complete
                && value == function.result();
        };
        site = next as usize;
        if function.call(site).is_some() {
            return false;
        }
        match function.blocks()[site].action() {
            NativeMatchAction::None => {}
            NativeMatchAction::Copy { source, output } if *source == value => value = *output,
            _ => return false,
        }
    }
    false
}

fn reachable_blocks(function: &NativeScalarRecursion, tail: &[bool]) -> Vec<bool> {
    let mut reachable = vec![false; function.blocks().len()];
    let mut pending = vec![function.entry()];
    while let Some(site) = pending.pop() {
        let index = site as usize;
        if std::mem::replace(&mut reachable[index], true) || tail[index] {
            continue;
        }
        use NativeMatchTerminator as Term;
        match function.blocks()[index].terminator() {
            Term::Jump(next) => pending.push(next),
            Term::Branch { yes, no, .. } | Term::LiteralBranch { yes, no, .. } => {
                pending.extend([yes, no]);
            }
            Term::Complete | Term::Reject | Term::IntegrityFailure => {}
        }
    }
    reachable
}

fn definition<M: Module>(
    module: &mut M,
    site: usize,
    function: &NativeScalarRecursion,
    bodies: &mut MachineBodies,
) -> Result<FuncId> {
    let mut signature = module.make_signature();
    signature
        .params
        .resize(function.arguments().len() + 2, AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let id = module
        .declare_function(
            &format!("mech_recursive_scalar_{site}"),
            Linkage::Local,
            &signature,
        )
        .map_err(backend)?;
    let mut context = module.make_context();
    context.func.signature = signature;
    let self_ref = module.declare_func_in_func(id, &mut context.func);
    let mut builder_context = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut builder_context);
    let entry = b.create_block();
    let arithmetic = b.create_block();
    let return_failure = b.create_block();
    let depth_failure = b.create_block();
    let blocks: Vec<_> = function.blocks().iter().map(|_| b.create_block()).collect();
    let variables: Vec<_> = function
        .kinds()
        .iter()
        .map(|_| b.declare_var(I64))
        .collect();
    b.append_block_param(arithmetic, I64);
    b.append_block_param(return_failure, I64);
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let parameters = b.block_params(entry).to_vec();
    let argument_count = function.arguments().len();
    let depth = parameters[argument_count];
    let destination = parameters[argument_count + 1];
    for (&argument, &parameter) in function.arguments().iter().zip(&parameters) {
        b.def_var(variables[argument.get() as usize], parameter);
    }
    for constant in function.constants() {
        let bits = b.ins().iconst(I64, constant.scalar().to_bits() as i64);
        b.def_var(variables[constant.value().get() as usize], bits);
    }
    let result_slot =
        b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
    let child_destination = b.ins().stack_addr(I64, result_slot, 0);
    let body_entry = blocks[function.entry() as usize];
    b.ins().jump(body_entry, &[]);
    let tail: Vec<_> = (0..function.blocks().len())
        .map(|site| function.call(site).is_some() && is_tail_site(function, site))
        .collect();
    let reachable = reachable_blocks(function, &tail);
    for (site, block) in function.blocks().iter().enumerate() {
        if !reachable[site] {
            continue;
        }
        b.switch_to_block(blocks[site]);
        if let Some(call) = function.call(site) {
            if tail[site] {
                let argument = b.use_var(variables[call.argument.get() as usize]);
                let scrutinee = function.arguments()[function.scrutinee()];
                b.def_var(variables[scrutinee.get() as usize], argument);
                b.ins().jump(body_entry, &[]);
                continue;
            }
            let exhausted = b.ins().icmp_imm(IntCC::Equal, depth, 0);
            let entered = b.create_block();
            b.ins().brif(exhausted, depth_failure, &[], entered, &[]);
            b.switch_to_block(entered);
            let mut args = parameters[..argument_count].to_vec();
            args[function.scrutinee()] = b.use_var(variables[call.argument.get() as usize]);
            args.push(b.ins().iadd_imm(depth, -1));
            args.push(child_destination);
            let invocation = b.ins().call(self_ref, &args);
            let status = b.inst_results(invocation)[0];
            let failed = b.ins().icmp_imm(IntCC::NotEqual, status, 0);
            let resumed = b.create_block();
            b.ins()
                .brif(failed, return_failure, &[status.into()], resumed, &[]);
            b.switch_to_block(resumed);
            let value = b.ins().stack_load(I64, result_slot, 0);
            b.def_var(variables[call.result.get() as usize], value);
        }
        match block.action() {
            NativeMatchAction::None => {}
            NativeMatchAction::Copy { source, output } => {
                let source = b.use_var(variables[source.get() as usize]);
                b.def_var(variables[output.get() as usize], source);
            }
            NativeMatchAction::Primitive {
                op,
                operands,
                output,
            } => {
                let args: Vec<_> = operands
                    .iter()
                    .map(|v| b.use_var(variables[v.get() as usize]))
                    .collect();
                let result = primitive(&mut b, *op, &args, arithmetic);
                b.def_var(variables[output.get() as usize], result);
            }
        }
        match block.terminator() {
            NativeMatchTerminator::Jump(next) => b.ins().jump(blocks[next as usize], &[]),
            NativeMatchTerminator::Branch { condition, yes, no } => {
                let condition = b.use_var(variables[condition.get() as usize]);
                b.ins().brif(
                    condition,
                    blocks[yes as usize],
                    &[],
                    blocks[no as usize],
                    &[],
                )
            }
            NativeMatchTerminator::LiteralBranch {
                left,
                right,
                yes,
                no,
            } => {
                let kind = function.kinds()[left.get() as usize];
                let left = b.use_var(variables[left.get() as usize]);
                let right = b.use_var(variables[right.get() as usize]);
                let equal = literal_equal(&mut b, kind, left, right);
                b.ins()
                    .brif(equal, blocks[yes as usize], &[], blocks[no as usize], &[])
            }
            NativeMatchTerminator::Complete => {
                let value = b.use_var(variables[function.result().get() as usize]);
                b.ins().store(MemFlags::new(), value, destination, 0);
                let ok = b.ins().iconst(I64, STATUS_OK as i64);
                b.ins().return_(&[ok])
            }
            NativeMatchTerminator::Reject => {
                let status = b.ins().iconst(I64, STATUS_ABI as i64);
                b.ins().return_(&[status])
            }
            NativeMatchTerminator::IntegrityFailure => {
                let status = b.ins().iconst(I64, STATUS_INTEGRITY as i64);
                b.ins().return_(&[status])
            }
        };
    }
    b.switch_to_block(depth_failure);
    let status = b.ins().iconst(I64, STATUS_ADMISSION as i64);
    b.ins().return_(&[status]);
    for error in [return_failure, arithmetic] {
        b.switch_to_block(error);
        let status = b.block_params(error)[0];
        b.ins().return_(&[status]);
    }
    b.seal_all_blocks();
    b.finalize();
    let depth = (function.recursion_limit() as u64)
        .checked_add(1)
        .ok_or_else(|| backend("recursive scalar depth overflows"))?;
    bodies.compile(module, id, &mut context, Activation::Recursive(depth))?;
    Ok(id)
}
