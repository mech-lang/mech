//! Apply exact integer polynomial coefficients along *independent rows*.
//! The input is broadcast once per column. No horizontal floating-point
//! reduction, reciprocal approximation or contraction is needed.
use super::{constant_second_difference, integer_ranges, polynomial_samples};
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_sequence::Callable;
use std::collections::BTreeMap;

pub(super) fn emit<M: Module>(
    module: &mut M,
    name: &str,
    function: &Callable,
    id: usize,
    varying: usize,
    divide: bool,
    rows: usize,
    scalar: FuncId,
    unroll: usize,
) -> Result<FuncId, String> {
    let mut ctx = module.make_context();
    let ptr = types::I64;
    let ty = types::F64X2;
    let pairs = rows / 2;
    ctx.func.signature.params = vec![AbiParam::new(ptr); 5];
    ctx.func.signature.returns.push(AbiParam::new(types::I32));
    let kernel = module
        .declare_function(name, Linkage::Local, &ctx.func.signature)
        .map_err(|e| e.to_string())?;
    let scalar = module.declare_func_in_func(scalar, &mut ctx.func);
    let mut fbctx = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fbctx);
    let entry = b.create_block();
    let check = b.create_block();
    let group = b.create_block();
    let columns = b.create_block();
    let tail = (unroll > 1).then(|| b.create_block());
    let store = b.create_block();
    let remainder = b.create_block();
    let done = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.append_block_param(check, ptr);
    b.append_block_param(remainder, ptr);
    b.append_block_param(columns, ptr);
    for block in std::iter::once(columns).chain(tail) {
        if block != columns {
            b.append_block_param(block, ptr);
        }
        for _ in 0..pairs {
            // sum, value of the coefficient, first difference
            for _ in 0..3 {
                b.append_block_param(block, ty);
            }
        }
    }
    for _ in 0..pairs {
        b.append_block_param(store, ty);
    }
    b.switch_to_block(entry);
    let p = b.block_params(entry).to_vec();
    let [input, len, begin, end, out] = p[..] else {
        unreachable!()
    };
    let long = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, len, unroll.max(3) as i64);
    let mut maxima = [b.ins().iadd_imm(end, -1), b.ins().iadd_imm(len, -1)];
    if varying == 0 {
        maxima.swap(0, 1);
    }
    let exact = integer_ranges(&mut b, function, maxima, Some(id));
    let fast = b.ins().band(long, exact);
    b.ins()
        .brif(fast, check, &[begin.into()], remainder, &[begin.into()]);
    b.switch_to_block(check);
    let start = b.block_params(check)[0];
    let left = b.ins().isub(end, start);
    let fits = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, left, rows as i64);
    b.ins().brif(fits, group, &[], remainder, &[start.into()]);
    b.switch_to_block(group);
    let zero = b.ins().f64const(0.0);
    let init = b.ins().splat(ty, zero);
    let mut args = vec![input.into()];
    let bytes = b.ins().ishl_imm(len, 3);
    let limit = b.ins().iadd(input, bytes);
    let grouped = b.ins().band_imm(len, -(unroll as i64));
    let grouped_bytes = b.ins().ishl_imm(grouped, 3);
    let group_limit = b.ins().iadd(input, grouped_bytes);
    let fixed_second = constant_second_difference(function, id, varying).map(|delta| {
        let delta = b.ins().f64const(delta as f64);
        b.ins().splat(ty, delta)
    });
    let mut second = Vec::new();
    for i in 0..pairs {
        let samples = [0, 1].map(|lane| {
            let row = b.ins().iadd_imm(start, (2 * i + lane) as i64);
            polynomial_samples(
                &mut b,
                &function.program,
                id,
                varying,
                row,
                &mut BTreeMap::new(),
            )
        });
        // All three columns lie in the checked rectangle. The difference
        // bounds from integer_ranges keep every necessary addition exact.
        let [x, y, z] = [0, 1, 2].map(|k| {
            let lo = b.ins().fcvt_from_uint(types::F64, samples[0][k]);
            let hi = b.ins().fcvt_from_uint(types::F64, samples[1][k]);
            let pair = b.ins().splat(ty, lo);
            b.ins().insertlane(pair, hi, 1)
        });
        let first = b.ins().fsub(y, x);
        let next = b.ins().fsub(z, y);
        second.push(fixed_second.unwrap_or_else(|| b.ins().fsub(next, first)));
        args.extend([init, x, first].map(cranelift_codegen::ir::BlockArg::from));
    }
    b.ins().jump(columns, &args);
    b.switch_to_block(columns);
    let params = b.block_params(columns).to_vec();
    // Unroll columns while keeping each row's additions in source order.
    // Every row has its own accumulator; no horizontal reassociation occurs.
    let mut next = params;
    for _ in 0..unroll {
        next = column(&mut b, &next, &second, divide);
    }
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next[0], group_limit);
    let after_columns = tail.unwrap_or(store);
    let to_end = if tail.is_some() {
        next.clone()
    } else {
        next[1..].chunks_exact(3).map(|v| v[0]).collect()
    };
    b.ins().brif(
        more,
        columns,
        &next.iter().copied().map(Into::into).collect::<Vec<_>>(),
        after_columns,
        &to_end.into_iter().map(Into::into).collect::<Vec<_>>(),
    );
    if let Some(tail) = tail {
        b.switch_to_block(tail);
        let remaining = b.block_params(tail).to_vec();
        let body = b.create_block();
        let have = b.ins().icmp(IntCC::UnsignedLessThan, remaining[0], limit);
        let sums = remaining[1..]
            .chunks_exact(3)
            .map(|v| v[0].into())
            .collect::<Vec<_>>();
        b.ins().brif(have, body, &[], store, &sums);
        b.switch_to_block(body);
        let last = column(&mut b, &remaining, &second, divide);
        b.ins()
            .jump(tail, &last.into_iter().map(Into::into).collect::<Vec<_>>());
    }
    b.switch_to_block(store);
    let offset = b.ins().isub(start, begin);
    let offset = b.ins().ishl_imm(offset, 3);
    let dest = b.ins().iadd(out, offset);
    for (index, sum) in b.block_params(store).to_vec().into_iter().enumerate() {
        b.ins()
            .store(MemFlags::new(), sum, dest, (16 * index) as i32);
    }
    let row = b.ins().iadd_imm(start, rows as i64);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, row, end);
    b.ins().brif(more, check, &[row.into()], done, &[]);
    b.switch_to_block(remainder);
    let row = b.block_params(remainder)[0];
    let offset = b.ins().isub(row, begin);
    let offset = b.ins().ishl_imm(offset, 3);
    let dest = b.ins().iadd(out, offset);
    let call = b.ins().call(scalar, &[input, len, row, end, dest]);
    let status = b.inst_results(call)[0];
    b.ins().return_(&[status]);
    b.switch_to_block(done);
    let ok = b.ins().iconst(types::I32, 0);
    b.ins().return_(&[ok]);
    b.seal_all_blocks();
    b.finalize();
    module
        .define_function(kernel, &mut ctx)
        .map_err(|e| e.to_string())?;
    Ok(kernel)
}

/// Advance one column with the same coefficient and summation order as
/// the scalar source. Values are exact under the invocation's range guard.
fn column(
    b: &mut FunctionBuilder<'_>,
    params: &[cranelift_codegen::ir::Value],
    second: &[cranelift_codegen::ir::Value],
    divide: bool,
) -> Vec<cranelift_codegen::ir::Value> {
    let ty = types::F64X2;
    let val = b.ins().load(types::F64, MemFlags::new(), params[0], 0);
    let val = b.ins().splat(ty, val);
    let at = b.ins().iadd_imm(params[0], 8);
    let mut next = vec![at];
    for (state, delta) in params[1..].chunks_exact(3).zip(second.iter().copied()) {
        let term = if divide {
            b.ins().fdiv(val, state[1])
        } else {
            b.ins().fmul(val, state[1])
        };
        let sum = b.ins().fadd(state[0], term);
        let coefficient = b.ins().fadd(state[1], state[2]);
        let diff = b.ins().fadd(state[2], delta);
        next.extend([sum, coefficient, diff]);
    }
    next
}

#[cfg(test)]
mod tests {
    use super::super::emit_with_rows;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    type Kernel = unsafe extern "C" fn(*const f64, usize, usize, usize, *mut f64) -> i32;

    #[test]
    fn matrix_rows_preserve_order_and_checked_fallbacks_bit_for_bit() {
        for expr in [
            "(i + j + 3) * (i + j + 4) / 2 + 7",
            "11 + i * 3 + j * 5 + i * j",
            "(i + 1) * j * j + 3",
            "9007199254740993 + i * j + j",
            "(i + j + 3) * (i + j + 5) / 2 + 1",
            "(i + j + 3) * (i + j + 5) * (j + 1)",
            "4000 - (i + j) * (i + j)",
            "(i + j) * (i + j) - 8",
            "18446744073709551614 + i * j",
            "(i + 3) * (j + 1) / j",
        ] {
            for op in ["apply", "apply-transpose"] {
                for mode in ["divide", "multiply"] {
                    let source = format!(
                        "w(i<u64>, j<u64>) => <f64> := number/to-f64({expr})\n\
                        x := matrix/{op}(sequence/fill(17, 1.0), 19, w, \"{mode}\")\n\
                        io/write(text/join(number/format(x, 1), \",\"))\n"
                    );
                    let program = mech_engine::native_sequence::compile(
                        &source,
                        256,
                        mech_stdlib::native_sequence_catalog(),
                    )
                    .unwrap();
                    let index = program
                        .nodes
                        .iter()
                        .position(|n| matches!(n.op, 35 | 36))
                        .unwrap();
                    for rows in [2, 4, 8, 12, 16] {
                        let mut module =
                            JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
                        let reference = emit_with_rows(
                            &mut module,
                            &program,
                            index,
                            "plain",
                            false,
                            None,
                            1,
                            true,
                        )
                        .unwrap();
                        let vector = emit_with_rows(
                            &mut module,
                            &program,
                            index,
                            "vector",
                            true,
                            None,
                            rows,
                            false,
                        )
                        .unwrap();
                        module.finalize_definitions().unwrap();
                        let input = [
                            1e24, 2.0, -1e24, 3.0, 1.1, -2.5, 17.9, 2.0, 1e-17, -2.25, 0.0, 0.0,
                            1e15, -1e20, 2.0, 22.3, 1e20,
                        ];
                        for cols in [0, 1, 2, 3, 8, 17] {
                            for (begin, end) in [(0, 0), (0, 3), (0, 16), (3, 18)] {
                                let run = |id| {
                                    let mut output = vec![-1.0f64; end - begin];
                                    // SAFETY: both native functions share the matrix ABI. The
                                    // module owns the executable code for the duration of the call.
                                    let status = unsafe {
                                        let f = std::mem::transmute::<*const u8, Kernel>(
                                            module.get_finalized_function(id),
                                        );
                                        f(input.as_ptr(), cols, begin, end, output.as_mut_ptr())
                                    };
                                    (
                                        status,
                                        (status == 0).then(|| {
                                            output.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
                                        }),
                                    )
                                };
                                assert_eq!(
                                    run(reference),
                                    run(vector),
                                    "{expr}, {op}, {mode}, {rows} rows, {cols}, {begin}..{end}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod unroll_tests {
    use super::super::{emit_with_rows, induction_nodes};
    use super::*;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;
    use mech_engine::native_sequence::Constant;

    type Kernel = unsafe extern "C" fn(*const f64, usize, usize, usize, *mut f64) -> i32;

    #[test]
    fn unrolled_columns_preserve_order_and_partial_groups() {
        for expression in [
            "(i + j + 3) * (i + j + 4) / 2 + 7",
            "11 + i * 3 + j * 5 + i * j",
            "9007199254740993 + i * j + j",
            "4000 - (i + j) * (i + j)",
        ] {
            for mode in ["apply", "apply-transpose"] {
                for divide in [false, true] {
                    let source = format!(
                        "weight(i<u64>, j<u64>) => <f64> := number/to-f64({expression})\n\
                         x := matrix/{mode}(sequence/fill(17, 1.0), 19, weight, \"{}\")\n\
                         io/write(text/join(number/format(x, 1), \",\"))\n",
                        if divide { "divide" } else { "multiply" },
                    );
                    let graph = mech_engine::native_sequence::compile(
                        &source,
                        256,
                        mech_stdlib::native_sequence_catalog(),
                    )
                    .unwrap();
                    let index = graph
                        .nodes
                        .iter()
                        .position(|n| matches!(n.op, 35 | 36))
                        .unwrap();
                    let node = &graph.nodes[index];
                    let Constant::Function(function) = &graph.constants[node.args[2]] else {
                        panic!("callable")
                    };
                    let varying = usize::from(node.op == 35);
                    let ids = induction_nodes(function, varying);
                    let [id] = ids[..] else {
                        panic!("whole polynomial")
                    };
                    for rows in [2, 8, 12, 16] {
                        for unroll in [1, 2, 4, 8] {
                            let mut module =
                                JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
                            let scalar = emit_with_rows(
                                &mut module,
                                &graph,
                                index,
                                "scalar",
                                false,
                                None,
                                1,
                                true,
                            )
                            .unwrap();
                            let vector = emit(
                                &mut module,
                                "vector",
                                function,
                                id,
                                varying,
                                divide,
                                rows,
                                scalar,
                                unroll,
                            )
                            .unwrap();
                            module.finalize_definitions().unwrap();
                            let input = [
                                1e24, 2.0, -1e24, 3.0, 1.1, -2.5, 17.9, 2.0, 1e-17, -2.25, 0.0,
                                0.0, 1e15, -1e20, 2.0, 22.3, 1e20,
                            ];
                            for columns in [0, 1, 2, 3, 4, 5, 7, 8, 9, 17] {
                                for (begin, end) in [(0, 0), (0, 3), (0, 16), (3, 18)] {
                                    let run = |id| {
                                        let mut output = vec![-1.0f64; end - begin];
                                        // SAFETY: both functions share the checked matrix ABI. The
                                        // module and all input/output allocations outlive the call.
                                        let status = unsafe {
                                            let f = std::mem::transmute::<*const u8, Kernel>(
                                                module.get_finalized_function(id),
                                            );
                                            f(
                                                input.as_ptr(),
                                                columns,
                                                begin,
                                                end,
                                                output.as_mut_ptr(),
                                            )
                                        };
                                        (
                                            status,
                                            (status == 0).then(|| {
                                                output
                                                    .into_iter()
                                                    .map(f64::to_bits)
                                                    .collect::<Vec<_>>()
                                            }),
                                        )
                                    };
                                    assert_eq!(
                                        run(scalar),
                                        run(vector),
                                        "{expression} {mode} {divide} {rows} {unroll} {columns} {begin}..{end}"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
