use super::*;
use cranelift_codegen::ir::{AbiParam, Function, Opcode};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};
type Kernel = unsafe extern "C" fn(*const f64, *const f64, *mut u64, u64, i64, i64, u64);
fn function(rows: usize, vector: bool, left_vector: bool, right_vector: bool) -> Function {
    stream_function(rows, vector, left_vector, right_vector, false)
}
fn stream_function(
    rows: usize,
    vector: bool,
    left_vector: bool,
    right_vector: bool,
    pitched: bool,
) -> Function {
    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 7];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let streams = (0..rows)
            .map(|row| {
                let offset = b.ins().imul_imm(args[6], row as i64);
                let pointer = b.ins().iadd(args[0], offset);
                Stream {
                    pointer,
                    step: args[4],
                    vector: left_vector,
                }
            })
            .collect::<Vec<_>>();
        let right = Stream {
            pointer: args[1],
            step: args[5],
            vector: right_vector,
        };
        let sums = if pitched {
            emit_strided_rows(&mut b, streams[0], args[6], rows, right, args[3], vector)
        } else {
            emit(&mut b, &streams, right, args[3], vector)
        };
        for (row, value) in sums.into_iter().enumerate() {
            b.ins().store(
                MemFlags::new(),
                value,
                args[2],
                (row * if vector { 16 } else { 8 }) as i32,
            );
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    f
}
fn compile(f: Function) -> (cranelift_jit::JITModule, Kernel, String) {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut context = module.make_context();
    context.func = f;
    context.func.signature.call_conv = module.make_signature().call_conv;
    context.set_disasm(true);
    let id = module
        .declare_function(
            "shared_ordered_dot_core",
            Linkage::Local,
            &context.func.signature,
        )
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    let assembly = context.compiled_code().unwrap().vcode.clone().unwrap();
    module.finalize_definitions().unwrap();
    // SAFETY: exact seven-word signature; module retained through every call.
    let kernel =
        unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
    (module, kernel, assembly)
}
#[test]
fn ordered_map_dot_core_runtime_strides_reverse_streams_independent_lanes_exact_order_and_canaries()
{
    let sentinel = 0xbad0_bad0_bad0_bad0u64;
    let pattern = [1e16, 1.0, -1e16, -0.0, 0.0, f64::from_bits(1), 2.5, -3.25];
    for rows in [1, 2, 4] {
        for (vector, left_vector, right_vector) in [
            (false, false, false),
            (true, false, true),
            (true, true, false),
            (true, true, true),
            (true, false, false),
        ] {
            let (_module, kernel, assembly) =
                compile(function(rows, vector, left_vector, right_vector));
            assert!(
                !assembly.contains("fmadd") && !assembly.contains("fmla"),
                "{assembly}"
            );
            let left = (0..rows * 64 + 16)
                .map(|i| pattern[i % pattern.len()])
                .collect::<Vec<_>>();
            let right = (0..128)
                .map(|i| if i % 3 == 0 { -1.0f64 } else { 1.0f64 })
                .collect::<Vec<_>>();
            let left_before = left.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
            let right_before = right.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
            let lanes = if vector { 2 } else { 1 };
            for count in [0u64, 1, 2, 3, 7, 9] {
                for left_step in [8i64, -8, 24, -24] {
                    for right_step in [8i64, -8, 24, -24] {
                        let left_start = if left_step < 0 {
                            count.saturating_sub(1) as i64 * (-left_step) / 8
                        } else {
                            0
                        };
                        let right_start = if right_step < 0 {
                            count.saturating_sub(1) as i64 * (-right_step) / 8
                        } else {
                            0
                        };
                        let mut output = vec![sentinel; rows * lanes + 2];
                        let lp = if count == 0 {
                            core::ptr::null()
                        } else {
                            unsafe { left.as_ptr().add(left_start as usize) }
                        };
                        let rp = if count == 0 {
                            core::ptr::null()
                        } else {
                            unsafe { right.as_ptr().add(right_start as usize) }
                        };
                        // SAFETY: every strided/adjacent input cell is inside its immutable
                        // bank; empty dots use null inputs and may never load them.
                        unsafe {
                            kernel(
                                lp,
                                rp,
                                output.as_mut_ptr().add(1),
                                count,
                                left_step,
                                right_step,
                                64 * 8,
                            )
                        };
                        assert_eq!(output[0], sentinel);
                        assert_eq!(output[rows * lanes + 1], sentinel);
                        for row in 0..rows {
                            for lane in 0..lanes {
                                let mut sum = 0.0f64;
                                for k in 0..count {
                                    let li = row * 64
                                        + (left_start + k as i64 * left_step / 8) as usize
                                        + if vector && left_vector { lane } else { 0 };
                                    let ri = (right_start + k as i64 * right_step / 8) as usize
                                        + if vector && right_vector { lane } else { 0 };
                                    let term = std::hint::black_box(left[li] * right[ri]);
                                    sum = std::hint::black_box(sum + term);
                                }
                                assert_eq!(
                                    output[1 + row * lanes + lane],
                                    sum.to_bits(),
                                    "rows{rows} lanes{lanes} k{count} strides{left_step},{right_step} lane{lane}"
                                );
                            }
                        }
                        assert_eq!(
                            left.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                            left_before
                        );
                        assert_eq!(
                            right.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                            right_before
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn ordered_map_dot_core_ssa_shares_right_load_and_preserves_four_independent_ordered_sums() {
    for vector in [false, true] {
        let f = function(4, vector, false, vector);
        let groups = f
            .layout
            .blocks()
            .filter(|&block| {
                let terms = f
                    .layout
                    .block_insts(block)
                    .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Fmul)
                    .collect::<Vec<_>>();
                terms.len() == 4
                    && terms
                        .iter()
                        .all(|&i| f.dfg.inst_args(i)[1] == f.dfg.inst_args(terms[0])[1])
            })
            .count();
        assert_eq!(groups, 1, "{}", f.display());
        let adds = f
            .layout
            .blocks()
            .flat_map(|b| f.layout.block_insts(b))
            .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Fadd)
            .collect::<Vec<_>>();
        assert_eq!(adds.len(), 4);
        assert_eq!(
            adds.iter()
                .map(|&i| f.dfg.inst_args(i)[0])
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            4
        );
        let (_module, _, assembly) = compile(f);
        assert!(
            !assembly.contains("fmadd") && !assembly.contains("fmla"),
            "{assembly}"
        );
    }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[test]
fn ordered_four_row_streams_preserve_rounding_and_nan_operand_order() {
    use super::super::numeric_map_dots::paired_terms;

    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 7];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [left, right, output, count, _, _, pitch] =
            <[Value; 7]>::try_from(b.block_params(entry)).unwrap();
        let rows = std::array::from_fn(|row| {
            let offset = b.ins().imul_imm(pitch, row as i64);
            b.ins().iadd(left, offset)
        });
        let sums = paired_terms::emit_four_contiguous_streams(&mut b, rows, right, count);
        for (row, sum) in sums.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), sum, output, (row * 8) as i32);
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    let (_candidate, after, assembly) = compile(f);
    let (_reference, before, _) = compile(function(4, false, false, false));
    assert!(!assembly.contains("fmadd") && !assembly.contains("fmla"));
    let patterns = [
        1e16f64.to_bits(),
        1.0f64.to_bits(),
        (-1e16f64).to_bits(),
        (-0.0f64).to_bits(),
        0,
        1,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        0x7ff8_0000_0000_0012,
        0xfff8_0000_0000_0057,
        0x7ff0_0000_0000_0031,
    ];
    const PITCH: usize = 23;
    const GUARD: u64 = 0xbad0_bad0_bad0_bad0;
    for pattern in [&patterns[..6], &patterns[..]] {
        for shift in 0..pattern.len() {
            let lhs: Vec<_> = (0..4 * PITCH + 1)
                .map(|i| f64::from_bits(pattern[(i + shift) % pattern.len()]))
                .collect();
            let rhs: Vec<_> = (0..18)
                .map(|i| f64::from_bits(pattern[(3 * i + 2 * shift) % pattern.len()]))
                .collect();
            for count in 0..=17 {
                let mut expected = [GUARD; 6];
                let mut actual = [GUARD; 6];
                for (call, out) in [(before, &mut expected), (after, &mut actual)] {
                    // SAFETY: all four row spans and the shared span are
                    // initialized. The output includes leading and trailing guards.
                    unsafe {
                        let (left, right) = if count == 0 {
                            (std::ptr::null(), std::ptr::null())
                        } else {
                            (lhs.as_ptr().add(1), rhs.as_ptr().add(1))
                        };
                        call(left, right, out.as_mut_ptr().add(1), count, 8, 8, (PITCH * 8) as u64);
                    }
                }
                assert_eq!(actual, expected, "{count} terms, shift {shift}");
                assert_eq!((actual[0], actual[5]), (GUARD, GUARD));
            }
        }
    }
}

#[test]
fn symmetric_dot_carries_addresses_without_changing_bits() {
    let pattern = [
        1e16f64.to_bits(),
        1f64.to_bits(),
        (-1e16f64).to_bits(),
        1,
        (-0.0f64).to_bits(),
        f64::INFINITY.to_bits(),
        0x7ff8000000001267,
        0xfff80000000058a4,
    ];
    let lhs: Vec<_> = (0..240)
        .map(|n| f64::from_bits(pattern[n % pattern.len()]))
        .collect();
    let rhs: Vec<_> = (0..240)
        .map(|n| f64::from_bits(pattern[(3 * n + 2) % pattern.len()]))
        .collect();
    let guard = 0xcafe_0000_0042_5afe;
    for height in [1, 2, 4] {
        for (vector, packed_left, packed_right) in [
            (false, false, false),
            (true, false, true),
            (true, true, false),
        ] {
            let old = stream_function(height, vector, packed_left, packed_right, false);
            let new = stream_function(height, vector, packed_left, packed_right, true);
            let terms = (height, height);
            assert!(new.layout.blocks().any(|block| {
                let count = |opcode| {
                    new.layout
                        .block_insts(block)
                        .filter(|&i| new.dfg.insts[i].opcode() == opcode)
                        .count()
                };
                (count(Opcode::Fmul), count(Opcode::Fadd)) == terms && count(Opcode::Imul) == 0
            }));
            let (_a, before, _) = compile(old);
            let (_b, after, dis) = compile(new);
            assert!(!dis.contains("fmadd") && !dis.contains("fmla"));
            for count in [0, 1, 2, 3, 8, 9, 17] {
                for (lstep, rstep, pitch) in [(8, 8, 24), (-8, 16, 0), (0, -16, -24)] {
                    let mut expected = [guard; 10];
                    let mut actual = [guard; 10];
                    for (call, dst) in [(before, &mut expected), (after, &mut actual)] {
                        // SAFETY: the middle input pointers accommodate all signed steps,
                        // row pitches and vector lanes. The empty call never reads a pointer.
                        unsafe {
                            let a = if count == 0 {
                                std::ptr::null()
                            } else {
                                lhs.as_ptr().add(100)
                            };
                            let b = if count == 0 {
                                std::ptr::null()
                            } else {
                                rhs.as_ptr().add(100)
                            };
                            call(a, b, dst.as_mut_ptr().add(1), count, lstep, rstep, pitch as u64);
                        }
                    }
                    assert_eq!(
                        actual, expected,
                        "{height} rows, {count} terms, {lstep}/{rstep} strides, {pitch} pitch"
                    );
                    assert_eq!((actual[0], actual[9]), (guard, guard));
                }
            }
        }
    }
}
