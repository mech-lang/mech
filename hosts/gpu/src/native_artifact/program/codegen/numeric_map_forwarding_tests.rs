use super::*;
use crate::native_artifact::program::codegen::numeric_map::selection::Selection;
use crate::native_artifact::program::prepare::numeric_phase::masks::Comparison;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module};

fn module() -> cranelift_jit::JITModule {
    cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(
            &[
                ("opt_level", "speed"),
                ("preserve_frame_pointers", "true"),
                ("unwind_info", "true"),
            ],
            cranelift_module::default_libcall_names(),
        )
        .unwrap(),
    )
}
fn relation(comparison: Comparison, left: u64, right: u64) -> bool {
    match comparison {
        Comparison::Eq => left == right,
        Comparison::Ne => left != right,
        Comparison::Lt => left < right,
        Comparison::Le => left <= right,
        Comparison::Gt => left > right,
        Comparison::Ge => left >= right,
    }
}
#[test]
fn forwarded_maps_native_complements_and_selected_stores_partition_all_widths_and_bounds() {
    let mut module = module();
    let mut definitions = Vec::new();
    let mut ordinal = 0;
    for extent in [0u64, 1, 3, 17, 33] {
        for width in [1u8, 2, 4, 8] {
            for comparison in [
                Comparison::Eq,
                Comparison::Ne,
                Comparison::Lt,
                Comparison::Le,
                Comparison::Gt,
                Comparison::Ge,
            ] {
                let mut signature = module.make_signature();
                signature.params = vec![AbiParam::new(types::I64); 3];
                let function = module
                    .declare_function(&format!("inactive_{ordinal}"), Linkage::Export, &signature)
                    .unwrap();
                ordinal += 1;
                let mut context = module.make_context();
                context.func.signature = signature;
                let mut fb = FunctionBuilderContext::new();
                {
                    let mut b = FunctionBuilder::new(&mut context.func, &mut fb);
                    let entry = b.create_block();
                    b.append_block_params_for_function_params(entry);
                    b.switch_to_block(entry);
                    let args = b.block_params(entry).to_vec();
                    let selection = Selection::test_flat(&mut b, comparison, args[2], extent);
                    for (first, count) in selection.inactive_spans(&mut b).unwrap() {
                        copy_span(&mut b, args[0], args[1], first, count, width).unwrap();
                    }
                    let head = b.create_block();
                    let body = b.create_block();
                    let done = b.create_block();
                    b.append_block_param(head, types::I64);
                    let zero = b.ins().iconst(types::I64, 0);
                    b.ins().jump(head, &[zero.into()]);
                    b.switch_to_block(head);
                    let index = b.block_params(head)[0];
                    let more = b
                        .ins()
                        .icmp(IntCC::UnsignedLessThan, index, selection.count());
                    b.ins().brif(more, body, &[], done, &[]);
                    b.switch_to_block(body);
                    let at = selection.output_index(&mut b, index);
                    let offset = b.ins().imul_imm(at, i64::from(width));
                    let pointer = b.ins().iadd(args[1], offset);
                    let ty = match width {
                        1 => types::I8,
                        2 => types::I16,
                        4 => types::I32,
                        8 => types::I64,
                        _ => unreachable!(),
                    };
                    let raw = match width {
                        1 => 0xa5u8 as i8 as i64,
                        2 => 0xa5a5u16 as i16 as i64,
                        4 => 0xa5a5_a5a5u32 as i32 as i64,
                        8 => 0xa5a5_a5a5_a5a5_a5a5u64 as i64,
                        _ => unreachable!(),
                    };
                    let bits = b.ins().iconst(ty, raw);
                    b.ins().store(MemFlags::new(), bits, pointer, 0);
                    let next = b.ins().iadd_imm(index, 1);
                    b.ins().jump(head, &[next.into()]);
                    b.switch_to_block(done);
                    b.ins().return_(&[]);
                    b.seal_all_blocks();
                    b.finalize();
                }
                module.define_function(function, &mut context).unwrap();
                definitions.push((function, extent, width, comparison));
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
    for (function, extent, width, comparison) in definitions {
        // SAFETY: exact generated pointer,pointer,u64 -> void definition is
        // retained by this module; complete disjoint spans stay live.
        let call: unsafe extern "C" fn(*const u8, *mut u8, u64) =
            unsafe { core::mem::transmute(module.get_finalized_function(function)) };
        for bound in [0, 1, 2, 17, 33, 34, u64::MAX] {
            let bytes = extent as usize * width as usize;
            let mut source = vec![0x73; bytes + 32];
            let mut output = vec![0xe7; bytes + 32];
            for i in 0..extent as usize {
                let word = payloads[i % payloads.len()].to_le_bytes();
                for j in 0..width as usize {
                    source[3 + i * width as usize + j] = word[j];
                }
            }
            let before = source.clone();
            let mut expected = output.clone();
            for i in 0..extent as usize {
                for j in 0..width as usize {
                    expected[5 + i * width as usize + j] =
                        if relation(comparison, i as u64 + 1, bound) {
                            0xa5
                        } else {
                            source[3 + i * width as usize + j]
                        };
                }
            }
            unsafe {
                call(source.as_ptr().add(3), output.as_mut_ptr().add(5), bound);
            }
            assert_eq!(source, before);
            assert_eq!(
                output, expected,
                "extent{extent} width{width} bound{bound} {comparison:?}"
            );
            if extent == 0 {
                unsafe {
                    call(core::ptr::null(), core::ptr::null_mut(), bound);
                }
            }
        }
    }
}

#[test]
fn forwarded_maps_native_guards_decline_overlap_overflow_before_any_copy() {
    let mut module = module();
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 3];
    signature.returns.push(AbiParam::new(types::I64));
    let function = module
        .declare_function("guarded_banks", Linkage::Export, &signature)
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
        let banks = Banks::new(
            &mut b,
            Recipe {
                array: 0,
                bytes: 64,
                width: 8,
                elements: 8,
                source_header: 1,
            },
        );
        let bad = b.create_block();
        let overlap = b.ins().icmp_imm(IntCC::NotEqual, args[2], 0);
        let input = b.ins().select(overlap, banks.pointers[0], args[0]);
        let one = b.ins().iconst(types::I64, 1);
        banks
            .guard_inputs(
                &mut b,
                banks.pointers[0],
                &[[input, args[1], one, args[1]]],
                &[8],
                bad,
            )
            .unwrap();
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[zero]);
        b.switch_to_block(bad);
        let rejected = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[rejected]);
        b.seal_all_blocks();
        b.finalize();
    }
    module.define_function(function, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    // SAFETY: exact checked signature; no input or scratch contents are read
    // by this span-only witness,including every rejecting route.
    let call: unsafe extern "C" fn(u64, u64, u64) -> u64 =
        unsafe { core::mem::transmute(module.get_finalized_function(function)) };
    let data = [0u64; 8];
    let address = data.as_ptr() as u64;
    assert_eq!(unsafe { call(address, 8, 0) }, 0);
    assert_eq!(unsafe { call(address, 8, 1) }, 1);
    assert_eq!(unsafe { call(0, 0, 0) }, 0);
    assert_eq!(unsafe { call(0, 1, 0) }, 1);
    assert_eq!(unsafe { call(address, u64::MAX, 0) }, 1);
    assert_eq!(unsafe { call(u64::MAX - 3, 1, 0) }, 1);
}
