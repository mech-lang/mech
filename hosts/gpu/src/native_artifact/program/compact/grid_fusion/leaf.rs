//! Outline an infallible inner loop after the caller has proved bounds,
//! field layouts and ownership. Arguments are grid pointers or the exact
//! bits of a scalar. Record the compiled stack separately for every leaf.
use super::*;
use crate::native_artifact::compiler::{backend, compiled_stack_bytes};
use cranelift_codegen::ir::{AbiParam, StackSlot};
use cranelift_frontend::FunctionBuilderContext;

pub(super) struct Leaf {
    pub code: u32,
    pub stack: usize,
    pub result: Option<Value>,
}

pub(super) fn outline<M: cranelift_module::Module>(
    module: &mut M,
    parent: &mut FunctionBuilder<'_>,
    graph: &Graph,
    inputs: &BTreeMap<usize, Value>,
    mut args: Vec<Value>,
    directory: Option<StackSlot>,
    returns_bound: bool,
    team: Option<(Value, u8, Value)>,
    emit: impl FnOnce(
        &mut FunctionBuilder<'_>,
        &[Value],
        &BTreeMap<usize, Value>,
        Option<team::Range>,
    ) -> Option<Value>,
) -> Result<Leaf, NativeCompileError> {
    let prefix = args.len();
    if let Some((heap, workers, units)) = team {
        args.extend(inputs.values().copied());
        if let Some(slot) = directory {
            args.push(parent.ins().stack_addr(types::I64, slot, 0));
        }
        return team::join(
            module,
            parent,
            heap,
            workers,
            units,
            &args,
            |_, b, params, range| {
                let loaded = inputs
                    .keys()
                    .copied()
                    .zip(params[prefix..].iter().copied())
                    .collect();
                let bound = emit(b, params, &loaded, Some(range));
                assert_eq!(bound.is_some(), returns_bound);
                Ok(bound)
            },
        );
    }
    for (&i, &v) in inputs {
        args.push(if matches!(graph.nodes[i], Node::Grid(_)) {
            v
        } else {
            let word = parent.ins().extractlane(v, 0);
            parent.ins().bitcast(types::I64, MemFlags::new(), word)
        });
    }
    if let Some(slot) = directory {
        args.push(parent.ins().stack_addr(types::I64, slot, 0));
    }
    let mut sig = module.make_signature();
    sig.params = vec![AbiParam::new(types::I64); args.len()];
    if returns_bound {
        sig.returns.push(AbiParam::new(types::I64));
    }
    let id = module.declare_anonymous_function(&sig).map_err(backend)?;
    let mut ctx = module.make_context();
    ctx.func.signature = sig;
    let mut frontend = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(&mut ctx.func, &mut frontend);
    let b = &mut builder;
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let params = b.block_params(entry).to_vec();
    let mut loaded = BTreeMap::new();
    for (&i, &v) in inputs.keys().zip(&params[prefix..]) {
        let word = if matches!(graph.nodes[i], Node::Grid(_)) {
            v
        } else {
            let c = b.ins().bitcast(types::F64, MemFlags::new(), v);
            b.ins().splat(types::F64X2, c)
        };
        loaded.insert(i, word);
    }
    let bound = emit(b, &params, &loaded, None);
    assert_eq!(bound.is_some(), returns_bound);
    b.ins().return_(bound.as_slice());
    b.seal_all_blocks();
    builder.finalize();
    module.define_function(id, &mut ctx).map_err(backend)?;
    let code = ctx
        .compiled_code()
        .ok_or_else(|| backend("periodic leaf has no code"))?;
    let stack = compiled_stack_bytes(&code.buffer)? as usize;
    let call = module.declare_func_in_func(id, parent.func);
    let v = parent.ins().call(call, &args);
    let result = returns_bound.then(|| parent.inst_results(v)[0]);
    Ok(Leaf {
        code: code.code_info().total_size,
        stack,
        result,
    })
}
