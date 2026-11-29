use super::*;
use cranelift_codegen::ir::{AbiParam, types};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};
type Copy = unsafe extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64;

#[test]
fn bulk_map_publication_native_spans_keep_all_widths_holes_unaligned_canaries_and_empty_nulls() {
    for width in [1u8, 2, 4, 8] {
        let mut module = cranelift_jit::JITModule::new(
            cranelift_jit::JITBuilder::with_flags(
                &[("opt_level", "speed")],
                default_libcall_names(),
            )
            .unwrap(),
        );
        let mut context = module.make_context();
        context.func.signature.params = vec![AbiParam::new(types::I64); 6];
        context.func.signature.returns = vec![AbiParam::new(types::I64)];
        let mut fb = FunctionBuilderContext::new();
        let copies;
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut fb);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let a = b.block_params(entry).to_vec();
            copies = emit(
                &mut b,
                module.target_config(),
                a[0],
                a[1],
                width,
                &[(a[2], a[3]), (a[4], a[5])],
                32 * u32::from(width),
            );
            let one = b.ins().iconst(types::I64, 1);
            b.ins().return_(&[one]);
            b.seal_all_blocks();
            b.finalize();
        }
        assert_eq!(copies.len(), 2);
        assert!(
            copies
                .iter()
                .all(|copy| copy.matches(&context.func, copy.inst))
        );
        assert!(!copies[0].matches(&context.func, copies[1].inst));
        let mut wrong_function = context.func.clone();
        wrong_function.dfg.ext_funcs[copies[0].function].name =
            cranelift_codegen::ir::ExternalName::LibCall(cranelift_codegen::ir::LibCall::Memmove);
        assert!(!copies[0].matches(&wrong_function, copies[0].inst));
        let mut wrong_arguments = context.func.clone();
        let other = wrong_arguments.dfg.inst_args(copies[0].inst)[1];
        wrong_arguments.dfg.inst_args_mut(copies[0].inst)[0] = other;
        assert!(!copies[0].matches(&wrong_arguments, copies[0].inst));
        let mut wrong_signature = context.func.clone();
        let signature = wrong_signature.dfg.ext_funcs[copies[0].function].signature;
        wrong_signature.dfg.signatures[signature].returns[0].value_type = types::I32;
        assert!(!copies[0].matches(&wrong_signature, copies[0].inst));
        assert_eq!(
            context
                .func
                .dfg
                .ext_funcs
                .values()
                .filter(|f| matches!(
                    f.name,
                    cranelift_codegen::ir::ExternalName::LibCall(
                        cranelift_codegen::ir::LibCall::Memcpy
                    )
                ))
                .count(),
            2
        );
        let id = module
            .declare_function(
                "selected_bulk_copy",
                Linkage::Local,
                &context.func.signature,
            )
            .unwrap();
        module.define_function(id, &mut context).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: this owned Cranelift function has six word arguments. Every
        // nonempty test interval is inside disjoint live banks; zero spans
        // deliberately exercise the branch that must not form/read a pointer.
        let copy =
            unsafe { core::mem::transmute::<*const u8, Copy>(module.get_finalized_function(id)) };
        assert_eq!(unsafe { copy(0, 0, u64::MAX, 0, u64::MAX, 0) }, 1);
        for intervals in [
            [(0, 0), (0, 0)],
            [(0, 1), (0, 0)],
            [(1, 3), (9, 5)],
            [(0, 7), (11, 13)],
            [(0, 31), (0, 0)],
        ] {
            let source = (0..32usize * width as usize + 32)
                .map(|n| ((n * 73 + 19) % 256) as u8)
                .collect::<Vec<_>>();
            let mut destination = vec![0xe7; source.len() + 8];
            let mut expected = destination.clone();
            for (first, count) in intervals {
                let start = first * width as usize;
                let end = (first + count) * width as usize;
                expected[3 + start..3 + end].copy_from_slice(&source[1 + start..1 + end]);
            }
            let before = source.clone();
            assert_eq!(
                unsafe {
                    copy(
                        source.as_ptr().add(1) as u64,
                        destination.as_mut_ptr().add(3) as u64,
                        intervals[0].0 as u64,
                        intervals[0].1 as u64,
                        intervals[1].0 as u64,
                        intervals[1].1 as u64,
                    )
                },
                1
            );
            assert_eq!(destination, expected, "width{width} {intervals:?}");
            assert_eq!(source, before);
        }
    }
}
