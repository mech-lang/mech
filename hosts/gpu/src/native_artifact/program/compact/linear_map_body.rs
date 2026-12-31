//! Closed numeric maps use synchronous compiled leaves. The caller owns the
//! immutable bindings and the private result, including all replay and cleanup.
use super::*;
use crate::native_artifact::compiler::{compiled_stack_bytes, offset};
use crate::native_artifact::program::codegen::RangeRuns;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;
use mech_engine::native_artifact::NativeScalarOp;

const MATRIX_WORDS: usize = 4;

pub(super) fn has_runs(plan: &Plan, region: &Region) -> bool {
    RangeRuns::derive(plan, region).is_some()
}

pub(super) fn binding_words(region: &Region) -> usize {
    region.matrices.len() * MATRIX_WORDS + region.captures.len()
}

pub(in crate::native_artifact::program::compact) fn define<M: Module>(
    module: &mut M,
    range_runs: &mut Vec<serde_json::Value>,
    plan: &Plan,
    region: &Region,
    combine: Option<(NativeScalarOp, bool)>,
    reusable: bool,
    repeated: Option<usize>,
    windowed: bool,
    fold_squares: bool,
) -> Result<cranelift_module::FuncId, NativeCompileError> {
    let mut signature = module.make_signature();
    // Optional trailing words name a pointwise peer, a directory and the
    // y/z bounds of a complete-row window, in that order.
    signature.params = vec![
        AbiParam::new(types::I64);
        4 + 4 * usize::from(windowed)
            + usize::from(combine.is_some())
            + usize::from(repeated.is_some())
    ];
    signature.returns.push(AbiParam::new(types::I64));
    if fold_squares {
        // Only complete rectangular producers can also publish an ordered square sum.
        if windowed || reusable || combine.is_some() || repeated.is_some() {
            return Err(backend("square fold needs a complete private rectangle"));
        }
        signature.params.push(AbiParam::new(types::I64)); // initialized output capacity
        signature.returns.extend([AbiParam::new(types::I8), AbiParam::new(types::F64)]);
    }
    let function = module
        .declare_anonymous_function(&signature)
        .map_err(backend)?;
    let mut context = module.make_context();
    context.func.signature = signature;
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    let miss = b.create_block();
    b.set_cold_block(miss);
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [source, count, packet, output] = b.block_params(entry)[..4] else {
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
    let captures = region
        .captures
        .iter()
        .map(|&id| Ok((id, load(&mut b)?)))
        .collect::<Result<BTreeMap<_, _>, NativeCompileError>>()?;
    let squares = fold_squares.then(|| MapSquares::declare(&mut b).check_sum_at_exit());
    let report = if !fold_squares && let Some(runs) = RangeRuns::derive(plan, region) {
        let peer = combine.map(|(op, first)| (b.block_params(entry)[4], op, first));
        let directory = repeated.map(|index| {
            (
                index,
                b.block_params(entry)[4 + usize::from(combine.is_some())],
            )
        });
        let (periodic, expanded) = if windowed {
            let args = b.block_params(entry);
            let window = args[args.len() - 4..].try_into().unwrap();
            (
                Some(runs.emit_window(
                    &mut b, source, count, output, &matrices, &captures, peer, directory, window,
                    miss,
                )),
                false,
            )
        } else {
            runs.emit(
                &mut b, source, count, output, &matrices, &captures, peer, reusable, directory,
                miss,
            )?
        };
        Some(serde_json::json!({
            "header": region.header,
            "steps": region.steps.len(),
            "reads": region.reads.len(),
            "lanes": 2,
            "periodic_dimensions": periodic.map(|p| p.dimensions),
            "shared_expressions": periodic.map_or(0, |p| p.expressions),
            "saved_vector_ops": periodic.map_or(0, |p| p.saved_ops),
            "rolling_scratch_bytes": periodic.map_or(0, |p| p.scratch_bytes),
            "pointwise": combine.is_some(),
            "paired_expansion": expanded,
            "overlapping_reads": !windowed && runs.has_overlapping_reads(),
            "reuse": reusable,
            "repeated_input": repeated,
        }))
    } else {
        if combine.is_some() {
            return Err(backend("pointwise consumer lost its checked range"));
        }
        let input = if region.range {
            CompactMapInput::Range {
                first: source,
                count,
            }
        } else {
            CompactMapInput::Values {
                data: source,
                count,
            }
        };
        let bytes = capacity.unwrap_or_else(|| b.ins().imul_imm(count, 8));
        emit_compact_map(
            &mut b,
            region,
            plan,
            input,
            &matrices,
            &captures,
            Some(CompactMapOutput {
                data: output,
                bytes,
                write_back: None,
                deferred: false,
                current_rectangle: None,
                squares,
            }),
            None,
            miss,
        )?;
        None
    };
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
    module
        .define_function(function, &mut context)
        .map_err(backend)?;
    if let Some(mut map) = report {
        if windowed {
            map["windowed"] = true.into();
        }
        let compiled = context
            .compiled_code()
            .ok_or_else(|| backend("range map lacks native code"))?;
        map["code_bytes"] = compiled.code_info().total_size.into();
        map["stack_bytes"] = compiled_stack_bytes(&compiled.buffer)?.into();
        range_runs.push(map);
    }
    Ok(function)
}

pub(super) fn call<M: Module>(
    module: &mut M,
    range_runs: &mut Vec<serde_json::Value>,
    b: &mut FunctionBuilder<'_>,
    plan: &Plan,
    region: &Region,
    slot: StackSlot,
    input: CompactMapInput,
    matrices: &[[Value; MATRIX_WORDS]],
    captures: &BTreeMap<u32, Value>,
    result: Value,
    combine: Option<(Value, NativeScalarOp, bool)>,
    reusable: bool,
    directory: Option<(u32, StackSlot)>,
    squares: Option<(Value, MapSquares)>,
    miss: Block,
) -> Result<(), NativeCompileError> {
    let repeated = directory.and_then(|(id, slot)| {
        let (port, index) = RangeRuns::derive(plan, region)?.repeated_input()?;
        (port == id).then_some((index, slot))
    });
    let body = define(
        module,
        range_runs,
        plan,
        region,
        combine.map(|(_, op, first)| (op, first)),
        reusable,
        repeated.map(|r| r.0),
        false,
        squares.is_some(),
    )?;
    let body = module.declare_func_in_func(body, b.func);
    let capture_words = region.captures.iter().map(|id| captures[id]);
    for (word, value) in matrices
        .iter()
        .flatten()
        .copied()
        .chain(capture_words)
        .enumerate()
    {
        b.ins().stack_store(value, slot, offset(word)?);
    }
    let packet = b.ins().stack_addr(types::I64, slot, 0);
    let (source, count) = match input {
        CompactMapInput::Range { first, count } => (first, count),
        CompactMapInput::Values { data, count } => (data, count),
    };
    let mut args = vec![source, count, packet, result];
    if let Some((peer, ..)) = combine {
        args.push(peer);
    }
    if let Some((_, slot)) = repeated {
        args.push(b.ins().stack_addr(types::I64, slot, 0));
    }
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
