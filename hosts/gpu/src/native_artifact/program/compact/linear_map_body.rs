//! Closed numeric maps use synchronous compiled leaves. The caller owns the
//! immutable bindings and the private result, including all replay and cleanup.
use super::*;
use crate::native_artifact::compiler::offset;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;

const MATRIX_WORDS: usize = 4;

pub(super) fn binding_words(region: &Region) -> usize {
    region.matrices.len() * MATRIX_WORDS + region.captures.len()
}

fn define<M: Module>(
    module: &mut M,
    plan: &Plan,
    region: &Region,
    fold_squares: bool,
) -> Result<cranelift_module::FuncId, NativeCompileError> {
    let mut signature = module.make_signature();
    // Range start or borrowed stream, cell count, bindings, private result.
    signature.params = vec![AbiParam::new(types::I64); 4];
    signature.returns.push(AbiParam::new(types::I64)); // declined
    if fold_squares {
        signature.params.push(AbiParam::new(types::I64)); // output capacity
        signature.returns.extend([AbiParam::new(types::I8), AbiParam::new(types::F64)]);
    }
    let function = module.declare_anonymous_function(&signature).map_err(backend)?;
    let mut context = module.make_context();
    context.func.signature = signature;
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    let miss = b.create_block();
    b.set_cold_block(miss);
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [source, count, packet, output, ..] = b.block_params(entry)[..] else {
        unreachable!("fixed compact numeric leaf signature")
    };
    let capacity = fold_squares.then(|| b.block_params(entry)[4]);
    let mut word = 0;
    let mut load = |b: &mut FunctionBuilder<'_>| -> Result<Value, NativeCompileError> {
        let at = offset(word)?;
        word += 1;
        Ok(b.ins().load(types::I64, MemFlags::new(), packet, at))
    };
    let matrices = (0..region.matrices.len())
        .map(|_| Ok([load(&mut b)?, load(&mut b)?, load(&mut b)?, load(&mut b)?]))
        .collect::<Result<Vec<_>, NativeCompileError>>()?;
    let captures = region.captures.iter().map(|&id| Ok((id, load(&mut b)?)))
        .collect::<Result<BTreeMap<_, _>, NativeCompileError>>()?;
    let input = if region.range {
        CompactMapInput::Range { first: source, count }
    } else {
        CompactMapInput::Values { data: source, count }
    };
    let bytes = capacity.unwrap_or_else(|| b.ins().imul_imm(count, 8));
    // The outlined producer owns a fresh +0 sum and visits the complete
    // rectangular result before it can publish either value.
    let squares = fold_squares.then(|| {
        MapSquares::declare(&mut b).check_sum_at_exit()
    });
    emit_compact_map(
        &mut b, region, plan, input, &matrices, &captures,
        Some(CompactMapOutput {
            data: output,
            bytes,
            write_back: None,
            deferred: false,
            current_rectangle: None,
            squares,
        }),
        None, miss,
    )?;
    let complete = b.ins().iconst(types::I64, 0);
    if let Some(squares) = squares {
        let valid = b.use_var(squares.valid);
        let sum = b.use_var(squares.sum);
        b.ins().return_(&[complete, valid, sum]);
    } else {
        b.ins().return_(&[complete]);
    }
    b.switch_to_block(miss);
    let declined = b.ins().iconst(types::I64, 1);
    if fold_squares {
        let invalid = b.ins().iconst(types::I8, 0);
        let sum = b.ins().f64const(0.0);
        b.ins().return_(&[declined, invalid, sum]);
    } else {
        b.ins().return_(&[declined]);
    }
    b.seal_all_blocks();
    b.finalize();
    module.define_function(function, &mut context).map_err(backend)?;
    Ok(function)
}

pub(super) fn call<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    plan: &Plan,
    region: &Region,
    slot: StackSlot,
    input: CompactMapInput,
    matrices: &[[Value; MATRIX_WORDS]],
    captures: &BTreeMap<u32, Value>,
    result: Value,
    squares: Option<(Value, MapSquares)>,
    miss: Block,
) -> Result<(), NativeCompileError> {
    let body = define(module, plan, region, squares.is_some())?;
    let body = module.declare_func_in_func(body, b.func);
    let capture_words = region.captures.iter().map(|id| captures[id]);
    for (word, value) in matrices.iter().flatten().copied().chain(capture_words).enumerate() {
        b.ins().stack_store(value, slot, offset(word)?);
    }
    let packet = b.ins().stack_addr(types::I64, slot, 0);
    let (source, count) = match input {
        CompactMapInput::Range { first, count } => (first, count),
        CompactMapInput::Values { data, count } => (data, count),
    };
    let mut args = vec![source, count, packet, result];
    args.extend(squares.map(|(bytes, _)| bytes));
    let call = b.ins().call(body, &args);
    let status = b.inst_results(call)[0];
    let done = b.create_block();
    b.ins().brif(status, miss, &[], done, &[]);
    b.switch_to_block(done);
    if let Some((_, state)) = squares {
        let [_, valid, sum] = b.inst_results(call)[..] else {
            unreachable!("ordered square map returns validity and sum")
        };
        b.def_var(state.valid, valid);
        b.def_var(state.sum, sum);
    }
    Ok(())
}
