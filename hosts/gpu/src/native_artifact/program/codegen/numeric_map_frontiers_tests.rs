use super::*;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module};

fn active(comparison: Comparison, coordinate: u64, bound: u64) -> bool {
    match comparison {
        Comparison::Lt => coordinate < bound,
        Comparison::Le => coordinate <= bound,
        Comparison::Gt => coordinate > bound,
        Comparison::Ge => coordinate >= bound,
        _ => unreachable!(),
    }
}
#[test]
fn map_frontiers_native_new_identity_difference_handles_arbitrary_bounds_both_axes_and_all_widths()
{
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(
            &[
                ("opt_level", "speed"),
                ("preserve_frame_pointers", "true"),
                ("unwind_info", "true"),
            ],
            cranelift_module::default_libcall_names(),
        )
        .unwrap(),
    );
    let mut definitions = Vec::new();
    for extents in [[1u64, 17], [17, 1], [3, 5]] {
        for axis in [Axis::Row, Axis::Column] {
            for width in [1u8, 2, 4, 8] {
                for comparison in [
                    Comparison::Lt,
                    Comparison::Le,
                    Comparison::Gt,
                    Comparison::Ge,
                ] {
                    let recipe = Recipe {
                        array: 0,
                        bytes: (extents[0] * extents[1] * u64::from(width)) as u32,
                        width,
                        elements: extents[0] * extents[1],
                        extents,
                        source_header: 1,
                        axis,
                        comparison,
                        bound: 1,
                    };
                    let mut signature = module.make_signature();
                    signature.params = vec![AbiParam::new(types::I64); 5];
                    signature.returns.push(AbiParam::new(types::I64));
                    let function = module
                        .declare_function(
                            &format!("frontier_{}", definitions.len()),
                            Linkage::Export,
                            &signature,
                        )
                        .unwrap();
                    let mut context = module.make_context();
                    context.func.signature = signature;
                    let mut fb = FunctionBuilderContext::new();
                    {
                        let mut b = FunctionBuilder::new(&mut context.func, &mut fb);
                        let entry = b.create_block();
                        b.append_block_params_for_function_params(entry);
                        b.switch_to_block(entry);
                        let args = b.block_params(entry).to_vec();
                        let agreed = b.declare_var(types::I64);
                        b.def_var(agreed, args[2]);
                        let home = b.declare_var(types::I64);
                        b.def_var(home, args[0]);
                        let bank = Bank {
                            recipe,
                            scratch: args[1],
                            agreed,
                            home,
                        };
                        let established = b.ins().icmp_imm(IntCC::NotEqual, args[4], 0);
                        let stage = Stage {
                            destination: args[1],
                            current: args[0],
                            home: args[0],
                            established,
                        };
                        let boundary = bank.initialize(&mut b, &stage, args[3]).unwrap();
                        b.ins().return_(&[boundary]);
                        b.seal_all_blocks();
                        b.finalize();
                    }
                    module.define_function(function, &mut context).unwrap();
                    definitions.push((function, recipe));
                }
            }
        }
    }
    module.finalize_definitions().unwrap();
    let payloads = [
        0u64,
        0x8000_0000_0000_0000,
        1,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff0_0000_0000_0042,
        0x7ff8_1234_5678_9abc,
    ];
    for (function, recipe) in definitions {
        // SAFETY: generated pointer,pointer,agreement,bound,established -> u64;
        // both disjoint unaligned byte spans and their redzones stay live.
        let call: unsafe extern "C" fn(*const u8, *mut u8, u64, u64, u64) -> u64 =
            unsafe { core::mem::transmute(module.get_finalized_function(function)) };
        let n = recipe.elements as usize;
        let width = recipe.width as usize;
        let bytes = n * width;
        let mut current = vec![0x73; bytes + 32];
        let mut opposite = vec![0xe7; bytes + 32];
        for i in 0..n {
            current[5 + i * width..5 + (i + 1) * width]
                .copy_from_slice(&payloads[i % payloads.len()].to_le_bytes()[..width]);
        }
        let mut agreed = recipe.empty_agreement();
        let mut established = false;
        // Deliberately jump in both directions,including full/empty/0/MAX.
        for (round, bound) in [1, 17, 2, 0, u64::MAX, 3, 1, 18, 0, 2, 17]
            .into_iter()
            .enumerate()
        {
            let old = current.clone();
            let untouched = opposite.clone();
            let mut expected = old.clone();
            let next = unsafe {
                call(
                    current.as_ptr().add(5),
                    opposite.as_mut_ptr().add(5),
                    agreed,
                    bound,
                    u64::from(established),
                )
            };
            assert!(next <= recipe.extent());
            for i in 0..n {
                let coordinate = if recipe.axis == Axis::Row {
                    i as u64 / recipe.extents[1] + 1
                } else {
                    i as u64 % recipe.extents[1] + 1
                };
                if active(recipe.comparison, coordinate, bound) {
                    for byte in 0..width {
                        expected[5 + i * width + byte] =
                            old[5 + (n - 1 - i) * width + byte] ^ (round as u8 + 1);
                    }
                    opposite[5 + i * width..5 + (i + 1) * width]
                        .copy_from_slice(&expected[5 + i * width..5 + (i + 1) * width]);
                }
            }
            assert_eq!(
                &opposite[5..5 + bytes],
                &expected[5..5 + bytes],
                "{recipe:?} bound{bound} round{round}"
            );
            assert_eq!(&opposite[..5], &untouched[..5]);
            assert_eq!(&opposite[5 + bytes..], &untouched[5 + bytes..]);
            assert_eq!(current, old);
            if established {
                core::mem::swap(&mut current, &mut opposite);
                agreed = next;
            } else {
                current[5..5 + bytes].copy_from_slice(&opposite[5..5 + bytes]);
                agreed = recipe.full_agreement();
                established = true;
            }
        }
    }
}
