use cranelift_codegen::ir::{types, AbiParam, InstBuilder, MemFlags};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{default_libcall_names, Module};

fn check(allocator: &str, offset: i32, repeat_first: bool) {
    let mut jit = JITModule::new(
        JITBuilder::with_flags(
            &[("opt_level", "speed"), ("regalloc_algorithm", allocator)],
            default_libcall_names(),
        )
        .unwrap(),
    );
    let mut context = jit.make_context();
    context.func.signature.params = vec![AbiParam::new(types::I64); 2];
    context.func.signature.returns = vec![AbiParam::new(types::I64)];
    let mut builder_context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
    let entry = builder.create_block();
    builder.append_block_params_for_function_params(entry);
    builder.switch_to_block(entry);
    let out = builder.block_params(entry)[0];
    let source = builder.block_params(entry)[1];
    let first = builder.ins().load(types::I32X4, MemFlags::trusted(), source, 0);
    let second = if repeat_first {
        first
    } else {
        builder.ins().load(types::I32X4, MemFlags::trusted(), source, 16)
    };
    builder.ins().store_widened_i32x4_pair(MemFlags::new(), first, second, out, offset);
    // Both the original address and source vector stay live across the store.
    let first_lane = builder.ins().extractlane(first, 0);
    let signed = builder.ins().sextend(types::I64, first_lane);
    let witness = builder.ins().iadd(out, signed);
    builder.ins().return_(&[witness]);
    builder.seal_all_blocks();
    builder.finalize();
    let code = jit.declare_anonymous_function(&context.func.signature).unwrap();
    jit.define_function(code, &mut context).unwrap();
    jit.finalize_definitions().unwrap();
    let entry: unsafe extern "C" fn(*mut i64, *const i32) -> usize =
        unsafe { std::mem::transmute(jit.get_finalized_function(code)) };

    let values = [i32::MIN, -80, -1, i32::MAX, 7, 0, -555, 111];
    let canary = 0x2ab6503417ce9312_i64;
    for alignment in 0..2 {
        let mut output = [canary; 16];
        let base_index = 3 + alignment;
        let base = unsafe { output.as_mut_ptr().add(base_index) };
        let received = unsafe { entry(base, values.as_ptr()) };
        assert_eq!(received, (base as usize).wrapping_add_signed(values[0] as isize));
        let start = (base_index as isize + (offset / 8) as isize) as usize;
        for (index, actual) in output.into_iter().enumerate() {
            let value = if (start..start + 8).contains(&index) {
                let lane = index - start;
                i64::from(values[if repeat_first { lane % 4 } else { lane }])
            } else {
                canary
            };
            assert_eq!(actual, value, "{allocator} offset {offset} lane {index}");
        }
    }
}

fn main() {
    for allocator in ["backtracking", "single_pass"] {
        for offset in [-16, 0, 16] {
            for repeat_first in [false, true] {
                check(allocator, offset, repeat_first);
            }
        }
    }
    println!("24 linked signed stores passed, including offsets, aliases and live inputs");
}
