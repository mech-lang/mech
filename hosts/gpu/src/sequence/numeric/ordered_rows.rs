//! Apply exact integer polynomial coefficients along *independent rows*.
//! The input is broadcast once per column. No horizontal floating-point
//! reduction, reciprocal approximation or contraction is needed.
use super::{integer_ranges, polynomial_samples, quadratic_differences};
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_sequence::{Callable, Constant};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) enum Weight {
    Multiply,
    Divide,
    ReciprocalProduct,
}

impl Weight {
    pub(super) fn from_graph(function: &Callable, polynomial: usize, divide: bool) -> Option<Self> {
        let graph = &function.program;
        let node = |id: usize| graph.nodes.get(id.checked_sub(graph.constants.len())?);
        let converted =
            |id| node(id).is_some_and(|n| n.op == 19 && n.args.as_slice() == [polynomial]);
        if converted(function.output) {
            return Some(if divide { Self::Divide } else { Self::Multiply });
        }
        let output = node(function.output)?;
        if !divide
            && output.op == 21
            && let [lhs, rhs] = output.args.as_slice()
            && matches!(graph.constants.get(*lhs), Some(Constant::Float(bits)) if *bits == 1.0_f64.to_bits())
            && converted(*rhs)
        {
            return Some(Self::ReciprocalProduct);
        }
        None
    }
}

pub(super) fn emit<M: Module>(
    module: &mut M,
    name: &str,
    function: &Callable,
    id: usize,
    varying: usize,
    weight: Weight,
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
    let group = b.create_block();
    let columns = b.create_block();
    let tail = (unroll > 1).then(|| b.create_block());
    let store = b.create_block();
    let remainder = b.create_block();
    let done = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.append_block_param(group, ptr);
    b.append_block_param(remainder, ptr);
    b.append_block_param(columns, ptr);
    for block in std::iter::once(columns).chain(tail) {
        if block != columns {
            b.append_block_param(block, ptr);
        }
        for _ in 0..pairs {
            // Sum, current coefficient, and either the next coefficient
            // or the first difference for an independent recurrence.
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
    let count = b.ins().isub(end, begin);
    let fits = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, rows as i64);
    let fast = b.ins().band(long, exact);
    let fast = b.ins().band(fast, fits);
    b.ins()
        .brif(fast, group, &[begin.into()], remainder, &[begin.into()]);
    b.switch_to_block(group);
    // A final short group can overlap the preceding group inside this
    // worker's exclusive slice. These pure rows have identical inputs and
    // accumulation order. The range check covers both evaluations.
    let cursor = b.block_params(group)[0];
    let last = b.ins().iadd_imm(end, -(rows as i64));
    let start = b.ins().umin(cursor, last);
    let zero = b.ins().f64const(0.0);
    let init = b.ins().splat(ty, zero);
    let mut args = vec![input.into()];
    let bytes = b.ins().ishl_imm(len, 3);
    let limit = b.ins().iadd(input, bytes);
    let grouped = b.ins().band_imm(len, -(unroll as i64));
    let grouped_bytes = b.ins().ishl_imm(grouped, 3);
    let group_limit = b.ins().iadd(input, grouped_bytes);
    let differences = quadratic_differences(function, id, varying);
    let shift = differences
        .and_then(|facts| facts.pair_shift)
        .filter(|_| pairs > 1 && unroll >= 2)
        .map(|delta| {
            let delta = b.ins().f64const(delta as f64);
            b.ins().splat(ty, delta)
        });
    let fixed_second = differences.map(|facts| {
        let delta = b.ins().f64const(facts.second as f64);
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
        // When a shift is proved, carry two consecutive coefficients
        // per pair. The last pair supplies the boundary by advancing its
        // ordinary first difference.
        let carry = if shift.is_some() && i + 1 < pairs {
            y
        } else {
            first
        };
        args.extend([init, x, carry].map(cranelift_codegen::ir::BlockArg::from));
    }
    b.ins().jump(columns, &args);
    b.switch_to_block(columns);
    let params = b.block_params(columns).to_vec();
    // Unroll columns while keeping each row's additions in source order.
    // Every row has its own accumulator; no horizontal reassociation occurs.
    let mut next = params;
    for _ in 0..unroll {
        next = column(&mut b, &next, &second, weight, shift);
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
        let last = column(&mut b, &remaining, &second, weight, shift);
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
    b.ins().brif(more, group, &[row.into()], done, &[]);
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
    weight: Weight,
    shift: Option<cranelift_codegen::ir::Value>,
) -> Vec<cranelift_codegen::ir::Value> {
    let ty = types::F64X2;
    let val = b.ins().load(types::F64, MemFlags::new(), params[0], 0);
    let val = b.ins().splat(ty, val);
    let at = b.ins().iadd_imm(params[0], 8);
    let mut next = vec![at];
    let mut states = params[1..].chunks_exact(3).peekable();
    for &delta in second {
        let state = states.next().expect("one state per output pair");
        let term = match weight {
            Weight::Divide => b.ins().fdiv(val, state[1]),
            Weight::Multiply => b.ins().fmul(val, state[1]),
            Weight::ReciprocalProduct => {
                // x * (1 / d) rounds twice. Never contract it into x / d.
                let one = b.ins().f64const(1.0);
                let one = b.ins().splat(ty, one);
                let coefficient = b.ins().fdiv(one, state[1]);
                b.ins().fmul(val, coefficient)
            }
        };
        let sum = b.ins().fadd(state[0], term);
        if let (Some(shift), Some(below)) = (shift, states.peek()) {
            // The next pair holds P(j,r+2). Its shifted value is P(j+2,r)
            // exactly whenever that column contributes to the result.
            let next_coefficient = b.ins().fadd(below[1], shift);
            next.extend([sum, state[2], next_coefficient]);
            continue;
        }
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
                for (mode, prefix) in [
                    ("divide", ""),
                    ("multiply", ""),
                    ("multiply", "1.0 / "),
                    ("multiply", "2.0 / "),
                ] {
                    let source = format!(
                        "w(i<u64>, j<u64>) => <f64> := {prefix}number/to-f64({expr})\n\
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
                                    "{prefix}{expr}, {op}, {mode}, {rows} rows, {cols}, {begin}..{end}"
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
    fn pair_shifts_require_an_exact_polynomial_with_matching_differences() {
        for (expr, shift) in [
            ("(i + j + 2) * (i + j + 3) / 2 + 7 * i + 5", Some(-14)),
            ("(2 * i + 2 * j + 3) * (i + j) + 3 * j + 9", Some(6)),
            ("5 * i + 2 * j + 7", Some(-6)),
            ("4000 - (i + j) * (i + j)", Some(0)),
            ("i * i + j * j + 3", None),
            ("17 + i * j + j", None),
            ("(i + 1) * j * j + 3", None),
            ("(i + j + 3) * (i + j + 5) / 2 + 1", None),
        ] {
            let source = format!(
                "w(i<u64>, j<u64>) => <f64> := number/to-f64({expr})\n\
                 x := matrix/apply(sequence/fill(17, 1.0), 31, w, \"multiply\")\n\
                 io/write(text/join(number/format(x, 1), \",\"))\n"
            );
            let graph = mech_engine::native_sequence::compile(
                &source,
                256,
                mech_stdlib::native_sequence_catalog(),
            )
            .unwrap();
            let node = graph.nodes.iter().find(|node| node.op == 35).unwrap();
            let Constant::Function(f) = &graph.constants[node.args[2]] else {
                panic!("expected a coefficient function");
            };
            let id = f.program.nodes[f.output - f.program.constants.len()].args[0];
            for (varying, expected) in [(1, shift), (0, shift.map(|n| -n))] {
                assert_eq!(
                    quadratic_differences(f, id, varying).and_then(|d| d.pair_shift),
                    expected,
                    "{expr}, varying argument {varying}"
                );
            }
        }
    }

    #[test]
    fn unrolled_columns_preserve_order_and_partial_groups() {
        for expression in [
            "(i + j + 3) * (i + j + 4) / 2 + 7",
            "(i + j + 2) * (i + j + 3) / 2 + 7 * i + 5",
            "(2 * i + 2 * j + 3) * (i + j) + 3 * j + 9",
            "i * i + j * j + 3",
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
                                if divide {
                                    Weight::Divide
                                } else {
                                    Weight::Multiply
                                },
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
                                for (begin, end) in
                                    [(0, 0), (0, 3), (0, 16), (3, 18), (5, 22), (1, 29), (16, 51)]
                                {
                                    let run = |id| {
                                        let mut output = vec![-1.0f64; end - begin + 2];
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
                                                output[1..].as_mut_ptr(),
                                            )
                                        };
                                        assert_eq!(output[0], -1.0);
                                        assert_eq!(output[end - begin + 1], -1.0);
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
