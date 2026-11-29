use super::*;
type PairKernel = unsafe extern "C" fn(*const f64, *const f64, *mut u64, u64, i64, i64, u64) -> u64;
fn pair_function(rows: usize, directions: [bool; 2]) -> Function {
    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 7];
    f.signature.returns = vec![AbiParam::new(types::I64)];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let a = b.block_params(entry).to_vec();
        let left = (0..rows)
            .map(|row| {
                let offset = b.ins().imul_imm(a[6], row as i64);
                Stream {
                    pointer: b.ins().iadd(a[0], offset),
                    step: a[4],
                    vector: false,
                    reverse: directions[0],
                }
            })
            .collect::<Vec<_>>();
        let right = Stream {
            pointer: a[1],
            step: a[5],
            vector: false,
            reverse: directions[1],
        };
        let pairs = b.declare_var(types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.def_var(pairs, zero);
        let sums = emit_impl(&mut b, &left, right, a[3], false, Some(pairs));
        for (row, sum) in sums.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), sum, a[2], (row * 8) as i32);
        }
        let pairs = b.use_var(pairs);
        b.ins().return_(&[pairs]);
        b.seal_all_blocks();
        b.finalize();
    }
    f
}
fn bank(cells: usize, pattern: &[u64]) -> Vec<u8> {
    let mut bank = vec![0xa5; cells * 8 + 2];
    for i in 0..cells {
        bank[1 + i * 8..1 + (i + 1) * 8].copy_from_slice(&pattern[i % pattern.len()].to_ne_bytes());
    }
    bank
}
#[test]
fn ordered_dot_pairs_execute_both_directions_exact_scalar_ieee_bits_unaligned_canaries_and_fallbacks()
 {
    let finite = [
        1e16f64.to_bits(),
        1.0f64.to_bits(),
        (-1e16f64).to_bits(),
        (-0.0f64).to_bits(),
        0,
        1,
        2.5f64.to_bits(),
        (-3.25f64).to_bits(),
    ];
    let ieee = [
        0x7ff8_0000_0000_1234,
        0xfff8_0000_0000_5678,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        (-0.0f64).to_bits(),
        1,
        0x8000_0000_0000_0001,
        0x7ff0_0000_0000_1234,
    ];
    let sentinel = 0xbad0_bad0_bad0_bad0;
    for rows in [1, 2, 4] {
        for directions in [[false, false], [false, true], [true, false], [true, true]] {
            let (_module, kernel, assembly) = compile(pair_function(rows, directions));
            // SAFETY: this wrapper's seven-word signature returns its test-only
            // pair counter; compile retains the exact function/module lifetime.
            let kernel: PairKernel = unsafe { core::mem::transmute(kernel) };
            assert!(
                !assembly.contains("fmadd") && !assembly.contains("fmla"),
                "{assembly}"
            );
            assert!(
                assembly.contains("fmul") && assembly.contains(".2d"),
                "{assembly}"
            );
            for left_step in [0i64, 8, -8, 24, -24] {
                for right_step in [0i64, 8, -8, 24, -24] {
                    // Opposite actual signs force the original scalar term loop.
                    let (_oracle_module, oracle, _) =
                        compile(pair_function(rows, [left_step >= 0, right_step >= 0]));
                    let oracle: PairKernel = unsafe { core::mem::transmute(oracle) };
                    for pattern in [&finite[..], &ieee[..]] {
                        let left = bank(rows * 64, pattern);
                        let right = bank(
                            64,
                            &[
                                1.0f64.to_bits(),
                                (-1.0f64).to_bits(),
                                0,
                                0x7ff8_0000_0000_abcd,
                            ],
                        );
                        let before_left = left.clone();
                        let before_right = right.clone();
                        for count in [0u64, 1, 2, 3, 7, 9, 16] {
                            let start = |step: i64| {
                                if step < 0 {
                                    count.saturating_sub(1) as usize * (-step as usize)
                                } else {
                                    0
                                }
                            };
                            let lp = if count == 0 {
                                core::ptr::null()
                            } else {
                                unsafe { left.as_ptr().add(1 + start(left_step)).cast() }
                            };
                            let rp = if count == 0 {
                                core::ptr::null()
                            } else {
                                unsafe { right.as_ptr().add(1 + start(right_step)).cast() }
                            };
                            let mut out = vec![sentinel; rows + 2];
                            let mut expected = out.clone();
                            // SAFETY: all reached strided cells are in guarded
                            // immutable banks; null is used only for zero terms.
                            // Deliberately unaligned pointers grant no alignment.
                            let actual_pairs = unsafe {
                                kernel(
                                    lp,
                                    rp,
                                    out.as_mut_ptr().add(1),
                                    count,
                                    left_step,
                                    right_step,
                                    64 * 8,
                                )
                            };
                            let oracle_pairs = unsafe {
                                oracle(
                                    lp,
                                    rp,
                                    expected.as_mut_ptr().add(1),
                                    count,
                                    left_step,
                                    right_step,
                                    64 * 8,
                                )
                            };
                            assert_eq!(oracle_pairs, 0);
                            let packed = left_step == if directions[0] { -8 } else { 8 }
                                && right_step == if directions[1] { -8 } else { 8 };
                            assert_eq!(
                                actual_pairs,
                                if packed { count / 2 } else { 0 },
                                "rows{rows} directions{directions:?} steps{left_step},{right_step} count{count}"
                            );
                            assert_eq!(
                                out, expected,
                                "bitwise ordered scalar oracle,rows{rows} directions{directions:?} steps{left_step},{right_step} count{count}"
                            );
                            assert_eq!(out[0], sentinel);
                            assert_eq!(out[rows + 1], sentinel);
                        }
                        assert_eq!(left, before_left);
                        assert_eq!(right, before_right);
                    }
                }
            }
        }
    }
}
#[test]
fn ordered_dot_pairs_ssa_products_are_simd_but_every_accumulator_adds_lane_zero_then_one() {
    use cranelift_codegen::ir::{InstructionData, ValueDef};
    let f = pair_function(4, [true, false]);
    let mut checked = 0;
    for block in f.layout.blocks() {
        let products = f
            .layout
            .block_insts(block)
            .filter(|&i| {
                f.dfg.insts[i].opcode() == Opcode::Fmul
                    && f.dfg.value_type(f.dfg.inst_results(i)[0]) == types::F64.by(2).unwrap()
            })
            .collect::<Vec<_>>();
        if products.is_empty() {
            continue;
        }
        assert_eq!(products.len(), 4);
        let adds = f
            .layout
            .block_insts(block)
            .filter(|&i| f.dfg.insts[i].opcode() == Opcode::Fadd)
            .collect::<Vec<_>>();
        assert_eq!(adds.len(), 8);
        for (product, adds) in products.into_iter().zip(adds.chunks_exact(2)) {
            let terms = f.dfg.inst_results(product)[0];
            assert_eq!(f.dfg.inst_args(adds[1])[0], f.dfg.inst_results(adds[0])[0]);
            for (lane, &add) in adds.iter().enumerate() {
                let ValueDef::Result(extract, _) = f.dfg.value_def(f.dfg.inst_args(add)[1]) else {
                    panic!("missing lane extract")
                };
                let InstructionData::BinaryImm8 {
                    opcode: Opcode::Extractlane,
                    imm: actual,
                    ..
                } = f.dfg.insts[extract]
                else {
                    panic!("missing lane extract")
                };
                assert_eq!(actual, lane as u8);
                assert_eq!(f.dfg.inst_args(extract)[0], terms);
                assert_eq!(f.dfg.value_type(f.dfg.inst_results(add)[0]), types::F64);
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 4);
}
