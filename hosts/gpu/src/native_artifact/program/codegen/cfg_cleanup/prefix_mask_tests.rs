use super::*;
use cranelift_codegen::{Context, ir::AbiParam};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

fn module() -> JITModule {
    JITModule::new(
        JITBuilder::with_flags(
            &[("opt_level", "speed"), ("regalloc_checker", "true")],
            default_libcall_names(),
        )
        .unwrap(),
    )
}

fn check_word(
    module: &JITModule,
    log: i64,
    top: i64,
    bits: i64,
    wrap: i64,
    immediate: bool,
) -> Context {
    let mut ctx = module.make_context();
    ctx.func.signature.params = vec![AbiParam::new(types::I64); 2];
    ctx.func.signature.returns = vec![AbiParam::new(types::I64)];
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [words, difference]: [_; 2] = b.block_params(entry).try_into().unwrap();
    let shift = if immediate {
        b.ins().ishl_imm(words, log)
    } else {
        let log = b.ins().iconst(types::I64, log);
        let log = b.ins().band_imm(log, 63);
        b.ins().ishl(words, log)
    };
    let end = b.ins().iconst(types::I64, top);
    let distance = b.ins().isub(end, shift);
    let normalized = b.ins().band_imm(distance, wrap);
    let ones = b.ins().iconst(types::I64, bits);
    let mask = b.ins().ushr(ones, normalized);
    let masked = b.ins().band(difference, mask);
    // Keep a second use of the original distance alive.
    let result = b.ins().bxor(masked, distance);
    b.ins().return_(&[result]);
    b.seal_all_blocks();
    b.finalize();
    ctx
}

#[test]
fn complementary_masks_cover_wrapped_widths_and_preserve_shared_values() {
    type Run = unsafe extern "C" fn(u64, u64) -> u64;
    for log in 0..6 {
        for immediate in [false, true] {
            let mut module = module();
            let top = 64 - (1i64 << log);
            let mut ctx = check_word(&module, log, top, -1, 63, immediate);
            assert_eq!(fold(&mut ctx.func), 1);
            assert_eq!(fold(&mut ctx.func), 0);
            ctx.verify(module.isa()).unwrap();
            let id = module
                .declare_function("mask", Linkage::Local, &ctx.func.signature)
                .unwrap();
            module.define_function(id, &mut ctx).unwrap();
            module.finalize_definitions().unwrap();
            // SAFETY: the compiled function uses two I64 parameters and an
            // I64 return and the module remains live for this entire loop.
            let run = unsafe {
                core::mem::transmute::<*const u8, Run>(module.get_finalized_function(id))
            };
            for width in (0..128u64).chain([u64::MAX, u64::MAX - 1, 1 << 63]) {
                for difference in [0, 1, u64::MAX, 0x8102_4008_1020_4080] {
                    let shift = (top as u64).wrapping_sub(width << log);
                    let mask = u64::MAX.wrapping_shr(shift as u32);
                    assert_eq!(
                        unsafe { run(width, difference) },
                        (mask & difference) ^ shift
                    );
                }
            }
        }
    }
}

#[test]
fn changed_distance_masks_and_partial_fill_words_keep_the_original_shift() {
    let module = module();
    for (log, top, ones, wrap) in [
        (2, 56, -1, 63),
        (3, 55, -1, 63),
        (3, 56, -2, 63),
        (3, 56, -1, 31),
        (6, 0, -1, 63),
    ] {
        let mut ctx = check_word(&module, log, top, ones, wrap, false);
        let before = ctx.func.display().to_string();
        assert_eq!(fold(&mut ctx.func), 0);
        assert_eq!(before, ctx.func.display().to_string());
    }
}
