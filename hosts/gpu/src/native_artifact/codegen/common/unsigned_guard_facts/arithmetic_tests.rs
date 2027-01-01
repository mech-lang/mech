use super::*;
use cranelift_codegen::ir::{AbiParam, MemFlags};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{Linkage, Module, default_libcall_names};

#[test]
fn checked_products_use_the_union_of_incoming_coordinate_bounds() {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut entries = Vec::new();
    for bounded_seed in [true, false] {
        let mut context = module.make_context();
        context.func.signature.params = vec![AbiParam::new(types::I64); 2];
        context.func.signature.returns = vec![AbiParam::new(types::I64)];
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
        let entry = b.create_block();
        let check = b.create_block();
        let admitted = b.create_block();
        let join = b.create_block();
        let success = b.create_block();
        let outside = b.create_block();
        let overflow = b.create_block();
        b.append_block_params_for_function_params(entry);
        let coordinate = b.append_block_param(join, types::I64);
        b.switch_to_block(entry);
        let input = b.block_params(entry)[0];
        let choose_check = b.block_params(entry)[1];
        let seed = if bounded_seed {
            b.ins().iconst(types::I64, 2)
        } else {
            input
        };
        b.ins().brif(choose_check, check, &[], join, &[seed.into()]);
        b.switch_to_block(check);
        let in_range = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, input, 258);
        b.ins().brif(in_range, admitted, &[], outside, &[]);
        b.switch_to_block(admitted);
        let next = b.ins().iadd_imm(input, 1);
        b.ins().jump(join, &[next.into()]);
        b.switch_to_block(join);
        let pitch = b.ins().iconst(types::I64, 1 << 55);
        let high = b.ins().umulhi(coordinate, pitch);
        let fits = b.ins().icmp_imm(IntCC::Equal, high, 0);
        b.ins().brif(fits, success, &[], overflow, &[]);
        b.switch_to_block(success);
        let offset = b.ins().imul(coordinate, pitch);
        b.ins().return_(&[offset]);
        for (block, sentinel) in [(outside, -1), (overflow, -2)] {
            b.switch_to_block(block);
            let value = b.ins().iconst(types::I64, sentinel);
            b.ins().return_(&[value]);
        }
        b.seal_all_blocks();
        b.finalize();
        assert_eq!(
            optimize_with_ranges(&mut context, &[], true, true, &[]),
            usize::from(bounded_seed)
        );
        context.verify(module.isa()).unwrap();
        let id = module
            .declare_function(
                &format!("coordinate_join_{bounded_seed}"),
                Linkage::Local,
                &context.func.signature,
            )
            .unwrap();
        module.define_function(id, &mut context).unwrap();
        entries.push((bounded_seed, id));
    }
    module.finalize_definitions().unwrap();
    for (bounded_seed, id) in entries {
        // SAFETY: the test function takes two I64 words and returns one.
        let run: unsafe extern "C" fn(u64, u64) -> u64 =
            unsafe { core::mem::transmute(module.get_finalized_function(id)) };
        for input in [0, 1, 258, 259, 511, 512, u64::MAX] {
            let guarded = if input <= 258 {
                (input + 1) << 55
            } else {
                u64::MAX
            };
            let bypass = if bounded_seed {
                2 << 55
            } else if input < 512 {
                input << 55
            } else {
                u64::MAX - 1
            };
            assert_eq!(unsafe { run(input, 1) }, guarded);
            assert_eq!(unsafe { run(input, 0) }, bypass);
        }
    }
}

#[test]
fn extrema_only_refine_unsigned_selected_operands() {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut entries = Vec::new();
    for mode in 0..6 {
        let mut context = module.make_context();
        context.func.signature.params = vec![AbiParam::new(types::I64); 2];
        context.func.signature.returns = vec![AbiParam::new(types::I64)];
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
        let entry = b.create_block();
        let admitted = b.create_block();
        let refused = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let &[value, other] = b.block_params(entry) else {
            unreachable!("two tested words")
        };
        let limit = b.ins().iconst(types::I64, 31);
        let below = b.ins().icmp_imm(IntCC::UnsignedLessThan, value, 31);
        let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, limit, value);
        let signed = b.ins().icmp_imm(IntCC::SignedLessThan, value, 31);
        let chosen = match mode {
            0 => b.ins().umin(value, limit),
            1 => b.ins().umax(value, limit),
            2 => b.ins().select(below, value, limit),
            3 => b.ins().select(after, limit, value),
            4 => b.ins().select(below, other, limit),
            5 => b.ins().select(signed, value, limit),
            _ => unreachable!(),
        };
        let condition = if mode == 1 {
            IntCC::UnsignedGreaterThanOrEqual
        } else {
            IntCC::UnsignedLessThanOrEqual
        };
        let valid = b.ins().icmp_imm(condition, chosen, 31);
        b.ins().brif(valid, admitted, &[], refused, &[]);
        b.switch_to_block(admitted);
        b.ins().return_(&[chosen]);
        b.switch_to_block(refused);
        let sentinel = b.ins().iconst(types::I64, -2);
        b.ins().return_(&[sentinel]);
        b.seal_all_blocks();
        b.finalize();
        assert_eq!(
            optimize_with_ranges(&mut context, &[], true, true, &[]),
            usize::from(mode < 4)
        );
        context.verify(module.isa()).unwrap();
        let id = module
            .declare_function(
                &format!("extreme_{mode}"),
                Linkage::Local,
                &context.func.signature,
            )
            .unwrap();
        module.define_function(id, &mut context).unwrap();
        entries.push((mode, id));
    }
    module.finalize_definitions().unwrap();
    for (mode, id) in entries {
        // SAFETY: both inputs and the result use the single-word native ABI.
        let run: unsafe extern "C" fn(u64, u64) -> u64 =
            unsafe { core::mem::transmute(module.get_finalized_function(id)) };
        for x in [0u64, 1, 30, 31, 32, 1 << 63, u64::MAX] {
            for y in [0, 30, 31, 32, u64::MAX] {
                let chosen = match mode {
                    0 | 2 | 3 => x.min(31),
                    1 => x.max(31),
                    4 => {
                        if x < 31 {
                            y
                        } else {
                            31
                        }
                    }
                    5 => {
                        if (x as i64) < 31 {
                            x
                        } else {
                            31
                        }
                    }
                    _ => unreachable!(),
                };
                let expected = if mode == 1 || chosen <= 31 {
                    chosen
                } else {
                    u64::MAX - 1
                };
                assert_eq!(unsafe { run(x, y) }, expected);
            }
        }
    }
}

fn product_function(mode: usize) -> Context {
    let mut c = Context::new();
    c.func.signature.params = vec![AbiParam::new(types::I64); 4];
    c.func.signature.returns = vec![AbiParam::new(types::I64)];
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut c.func, &mut fc);
        let entry = b.create_block();
        let range = b.create_block();
        let body = b.create_block();
        let success = b.create_block();
        let outside = b.create_block();
        let overflow = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        b.ins().store(MemFlags::new(), args[0], args[3], 0);
        let a = b.ins().band_imm(args[0], 255);
        let y = b.ins().band_imm(args[1], 255);
        // Compute the pure wrapping difference before the optional shared
        // entry. Only a dominating successful unsigned test can bound it.
        let three = b.ins().iconst(types::I64, 3);
        let difference = b.ins().isub(a, three);
        if mode == 3 {
            b.ins().brif(args[2], body, &[], range, &[]);
        } else {
            b.ins().jump(range, &[]);
        }
        b.switch_to_block(range);
        if matches!(mode, 1..=3) {
            let cc = if mode == 2 {
                IntCC::SignedGreaterThanOrEqual
            } else {
                IntCC::UnsignedGreaterThanOrEqual
            };
            let admitted = b.ins().icmp(cc, a, three);
            b.ins().brif(admitted, body, &[], outside, &[]);
        } else {
            b.ins().jump(body, &[]);
        }
        b.switch_to_block(body);
        b.ins().store(MemFlags::new(), args[1], args[3], 8);
        let product = match mode {
            0 => b.ins().imul(a, y),
            1..=3 => b.ins().imul(difference, y),
            4 => {
                let a = b.ins().band_imm(args[0], i64::from(u32::MAX));
                let y = b.ins().band_imm(args[1], i64::from(u32::MAX));
                b.ins().imul(a, y)
            }
            5 => {
                let high = b.ins().umulhi(a, y);
                let valid = b.ins().icmp_imm(IntCC::Equal, high, 0);
                let low = b.ins().imul(a, y);
                b.ins().brif(valid, success, &[], overflow, &[]);
                b.switch_to_block(success);
                b.ins().store(MemFlags::new(), low, args[3], 16);
                b.ins().return_(&[low]);
                b.switch_to_block(outside);
                let error = b.ins().iconst(types::I64, -1);
                b.ins().return_(&[error]);
                b.switch_to_block(overflow);
                let error = b.ins().iconst(types::I64, -2);
                b.ins().return_(&[error]);
                b.seal_all_blocks();
                b.finalize();
                return c;
            }
            6 => {
                let a = b.ins().band_imm(args[0], 65535);
                let y = b.ins().band_imm(args[1], 65535);
                let a = b.ins().ireduce(types::I32, a);
                let y = b.ins().ireduce(types::I32, y);
                let product = b.ins().imul(a, y);
                let divided = b.ins().udiv_imm(product, 6);
                let wide = b.ins().uextend(types::I64, divided);
                b.ins().iadd_imm(wide, 255)
            }
            7 => {
                let a = b.ins().ireduce(types::I8, args[0]);
                let y = b.ins().ireduce(types::I8, args[1]);
                let product = b.ins().imul(a, y);
                b.ins().uextend(types::I64, product)
            }
            _ => unreachable!(),
        };
        let valid = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, product, i64::from(u32::MAX));
        b.ins().brif(valid, success, &[], overflow, &[]);
        b.switch_to_block(success);
        b.ins().store(MemFlags::new(), product, args[3], 16);
        b.ins().return_(&[product]);
        for (block, word) in [(outside, -1), (overflow, -2)] {
            b.switch_to_block(block);
            let error = b.ins().iconst(types::I64, word);
            b.ins().return_(&[error]);
        }
        b.seal_all_blocks();
        b.finalize();
    }
    c
}

#[test]
fn arithmetic_intervals_preserve_checked_products_effects_and_shared_or_signed_entries() {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut entries = Vec::new();
    for mode in 0..8 {
        for enabled in [false, true] {
            let mut c = product_function(mode);
            if enabled {
                assert_eq!(
                    optimize(&mut c),
                    usize::from(matches!(mode, 0 | 1 | 5 | 6 | 7)),
                    "mode={mode}"
                );
            }
            c.verify(module.isa()).unwrap();
            let id = module
                .declare_function(
                    &format!("product_{mode}_{enabled}"),
                    Linkage::Local,
                    &c.func.signature,
                )
                .unwrap();
            module.define_function(id, &mut c).unwrap();
            entries.push((mode, id));
        }
    }
    module.finalize_definitions().unwrap();
    let mut values = vec![
        0,
        1,
        2,
        3,
        4,
        127,
        128,
        254,
        255,
        256,
        65535,
        65536,
        u32::MAX as u64,
        1u64 << 63,
        u64::MAX,
    ];
    let mut seed = 0x243f6a8885a308d3u64;
    for _ in 0..32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        values.push(seed);
    }
    for (mode, id) in entries {
        // SAFETY: module owns the live entry with exactly these four words;
        // stores are bounded to the three live synchronous output words.
        let run: unsafe extern "C" fn(u64, u64, u64, u64) -> u64 =
            unsafe { core::mem::transmute(module.get_finalized_function(id)) };
        for &x in &values {
            for &y in &values {
                for bypass in [0, 1, u64::MAX] {
                    let a = x & 255;
                    let admitted = !matches!(mode, 1..=3) || (mode == 3 && bypass != 0) || a >= 3;
                    let product = match mode {
                        0 | 5 => a * (y & 255),
                        1..=3 => a.wrapping_sub(3).wrapping_mul(y & 255),
                        4 => (x & u32::MAX as u64) * (y & u32::MAX as u64),
                        6 => ((x & 65535) * (y & 65535)) / 6 + 255,
                        7 => (x as u8).wrapping_mul(y as u8) as u64,
                        _ => unreachable!(),
                    };
                    let valid = product <= u32::MAX as u64;
                    let expected = if !admitted {
                        u64::MAX
                    } else if !valid {
                        u64::MAX - 1
                    } else {
                        product
                    };
                    let mut effects = [0xfeedu64; 3];
                    assert_eq!(
                        unsafe { run(x, y, bypass, effects.as_mut_ptr() as u64) },
                        expected,
                        "mode={mode} x={x} y={y} bypass={bypass}"
                    );
                    assert_eq!(
                        effects,
                        [
                            x,
                            if admitted { y } else { 0xfeed },
                            if admitted && valid { product } else { 0xfeed }
                        ]
                    );
                }
            }
        }
    }
}

#[test]
fn narrow_wrapping_arithmetic_does_not_supply_a_false_nonzero_proof() {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut entries = Vec::new();
    for bits in [8, 16, 32, 64] {
        for multiply in [false, true] {
            let mut c = Context::new();
            c.func.signature.params = vec![AbiParam::new(types::I64)];
            c.func.signature.returns = vec![AbiParam::new(types::I64)];
            let mut fc = FunctionBuilderContext::new();
            {
                let mut b = FunctionBuilder::new(&mut c.func, &mut fc);
                let entry = b.create_block();
                let success = b.create_block();
                let zero = b.create_block();
                b.append_block_params_for_function_params(entry);
                b.switch_to_block(entry);
                let input = b.block_params(entry)[0];
                let ty = match bits {
                    8 => types::I8,
                    16 => types::I16,
                    32 => types::I32,
                    _ => types::I64,
                };
                let input = if bits == 64 {
                    input
                } else {
                    b.ins().ireduce(ty, input)
                };
                let value = if multiply {
                    b.ins().imul_imm(input, 2)
                } else {
                    b.ins().iadd_imm(input, 1)
                };
                let wide = if bits == 64 {
                    value
                } else {
                    b.ins().uextend(types::I64, value)
                };
                let valid = b.ins().icmp_imm(IntCC::NotEqual, wide, 0);
                b.ins().brif(valid, success, &[], zero, &[]);
                b.switch_to_block(success);
                b.ins().return_(&[wide]);
                b.switch_to_block(zero);
                let error = b.ins().iconst(types::I64, -1);
                b.ins().return_(&[error]);
                b.seal_all_blocks();
                b.finalize();
            }
            assert_eq!(optimize(&mut c), 0);
            c.verify(module.isa()).unwrap();
            let id = module
                .declare_function(
                    &format!("wrapping_{bits}_{multiply}"),
                    Linkage::Local,
                    &c.func.signature,
                )
                .unwrap();
            module.define_function(id, &mut c).unwrap();
            entries.push((bits, multiply, id));
        }
    }
    module.finalize_definitions().unwrap();
    for (bits, multiply, id) in entries {
        let mask = if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        };
        // SAFETY: exact one-word ABI owned by the live module.
        let run: unsafe extern "C" fn(u64) -> u64 =
            unsafe { core::mem::transmute(module.get_finalized_function(id)) };
        for x in [
            0,
            1,
            127,
            128,
            255,
            256,
            65535,
            65536,
            u32::MAX as u64,
            1u64 << 63,
            u64::MAX,
        ] {
            let word = if multiply {
                x.wrapping_mul(2)
            } else {
                x.wrapping_add(1)
            } & mask;
            assert_eq!(unsafe { run(x) }, if word == 0 { u64::MAX } else { word });
        }
    }
}

#[test]
fn canonicalized_negative_immediate_keeps_only_dominating_unsigned_product_proofs() {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut entries = Vec::new();
    for mode in [1, 2, 3] {
        for enabled in [false, true] {
            let mut c = product_function(mode);
            let mut replacements = Vec::new();
            for block in c.func.layout.blocks() {
                for inst in c.func.layout.block_insts(block) {
                    if let D::Binary {
                        opcode: O::Isub,
                        args,
                    } = c.func.dfg.insts[inst]
                    {
                        if constant(&c.func, args[1]) == Some(3) {
                            replacements.push((inst, args[0]));
                        }
                    }
                }
            }
            for (inst, arg) in replacements {
                c.func.dfg.replace(inst).iadd_imm(arg, -3);
            }
            assert_eq!(
                optimize_with_options(&mut c, &[], enabled),
                usize::from(mode == 1 && enabled)
            );
            c.verify(module.isa()).unwrap();
            let id = module
                .declare_function(
                    &format!("negative_imm_{mode}_{enabled}"),
                    Linkage::Local,
                    &c.func.signature,
                )
                .unwrap();
            module.define_function(id, &mut c).unwrap();
            entries.push((mode, enabled, id));
        }
    }
    module.finalize_definitions().unwrap();
    for (mode, enabled, id) in entries {
        let run: unsafe extern "C" fn(u64, u64, u64, u64) -> u64 =
            unsafe { core::mem::transmute(module.get_finalized_function(id)) };
        for x in [0, 1, 2, 3, 4, 127, 255, 256, u64::MAX] {
            for y in [0, 1, 7, 255, u64::MAX] {
                for bypass in [0, 1] {
                    let a = x & 255;
                    let admitted = (mode == 3 && bypass != 0) || a >= 3;
                    let product = a.wrapping_sub(3).wrapping_mul(y & 255);
                    let expected = if !admitted {
                        u64::MAX
                    } else if product > u32::MAX as u64 {
                        u64::MAX - 1
                    } else {
                        product
                    };
                    let mut effects = [0xfeed; 3];
                    let result = unsafe { run(x, y, bypass, effects.as_mut_ptr() as u64) };
                    assert_eq!(
                        result, expected,
                        "mode={mode} enabled={enabled} x={x} y={y} bypass={bypass}"
                    );
                    assert_eq!(
                        effects,
                        [
                            x,
                            if admitted { y } else { 0xfeed },
                            if admitted && product <= u32::MAX as u64 {
                                product
                            } else {
                                0xfeed
                            }
                        ]
                    );
                }
            }
        }
    }
}

#[test]
fn compound_edges_must_imply_every_reused_coordinate_bound() {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut entries = Vec::new();
    for (mode, and, truth, bypass) in [
        (0, true, true, false),
        (1, false, false, false),
        (2, true, false, false),
        (3, false, true, false),
        (4, true, true, true),
    ] {
        let mut context = module.make_context();
        context.func.signature.params = vec![AbiParam::new(types::I64); 3];
        context.func.signature.returns = vec![AbiParam::new(types::I64)];
        let mut builder = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
        let entry = b.create_block();
        let validate = b.create_block();
        let reached = b.create_block();
        let product = b.create_block();
        let addition = b.create_block();
        let result = b.create_block();
        let rejected = b.create_block();
        let zero = b.create_block();
        let overflow = b.create_block();
        let carry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let x = b.block_params(entry)[0];
        let y = b.block_params(entry)[1];
        let direct = b.block_params(entry)[2];
        if bypass {
            b.ins().brif(direct, reached, &[], validate, &[]);
        } else {
            b.ins().jump(validate, &[]);
        }
        b.switch_to_block(validate);
        let ordinal = b.ins().iadd_imm(x, -1);
        let test = if and {
            IntCC::UnsignedLessThan
        } else {
            IntCC::UnsignedGreaterThanOrEqual
        };
        let left = b.ins().icmp_imm(test, ordinal, 4);
        let right = b.ins().icmp_imm(test, y, 5);
        let left = b.ins().uextend(types::I64, left);
        let right = b.ins().uextend(types::I64, right);
        let condition = if and {
            b.ins().band(left, right)
        } else {
            b.ins().bor(left, right)
        };
        let (yes, no) = if truth {
            (reached, rejected)
        } else {
            (rejected, reached)
        };
        b.ins().brif(condition, yes, &[], no, &[]);

        b.switch_to_block(reached);
        let positive = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, x, 0);
        b.ins().brif(positive, product, &[], zero, &[]);
        b.switch_to_block(product);
        let one = b.ins().iconst(types::I64, 1);
        let base = b.ins().isub(x, one);
        let scale = b.ins().iconst(types::I64, 1 << 62);
        let high = b.ins().umulhi(base, scale);
        let fits = b.ins().icmp_imm(IntCC::Equal, high, 0);
        b.ins().brif(fits, addition, &[], overflow, &[]);
        b.switch_to_block(addition);
        let delta = b.ins().imul(base, scale);
        let offset = b.ins().iadd(delta, y);
        let safe = b
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, offset, delta);
        b.ins().brif(safe, result, &[], carry, &[]);
        b.switch_to_block(result);
        b.ins().return_(&[offset]);
        for (block, reason) in [(rejected, -1), (zero, -2), (overflow, -3), (carry, -4)] {
            b.switch_to_block(block);
            let status = b.ins().iconst(types::I64, reason);
            b.ins().return_(&[status]);
        }
        b.seal_all_blocks();
        b.finalize();
        assert_eq!(
            optimize_with_ranges(&mut context, &[], true, true, &[]),
            if and == truth && !bypass { 3 } else { 0 },
            "case {mode}"
        );
        context.verify(module.isa()).unwrap();
        let id = module
            .declare_function(
                &format!("compound_guard_{mode}"),
                Linkage::Local,
                &context.func.signature,
            )
            .unwrap();
        module.define_function(id, &mut context).unwrap();
        entries.push((id, and, truth, bypass));
    }
    module.finalize_definitions().unwrap();
    for (id, and, truth, bypass) in entries {
        // SAFETY: these functions accept three I64 values and return one.
        let run: unsafe extern "C" fn(u64, u64, u64) -> u64 =
            unsafe { core::mem::transmute(module.get_finalized_function(id)) };
        for x in [0u64, 1, 2, 3, 4, 5, 1 << 62, u64::MAX] {
            for y in [0, 1, 4, 5, 1 << 62, u64::MAX] {
                for direct in [0, 1] {
                    let inside = x.wrapping_sub(1) < 4 && y < 5;
                    let enters = (bypass && direct != 0) || (inside == (and == truth));
                    let expected = if !enters {
                        u64::MAX
                    } else if x == 0 {
                        u64::MAX - 1
                    } else if let Some(delta) = (x - 1).checked_mul(1 << 62) {
                        delta.checked_add(y).unwrap_or(u64::MAX - 3)
                    } else {
                        u64::MAX - 2
                    };
                    assert_eq!(
                        unsafe { run(x, y, direct) },
                        expected,
                        "{x} {y} {direct} {and} {truth} {bypass}"
                    );
                }
            }
        }
    }
}
