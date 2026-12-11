use super::*;
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

fn products(module: &JITModule, narrow: bool, last_mask: u64, split: bool) -> Context {
    let mut ctx = module.make_context();
    ctx.func.signature.params = vec![AbiParam::new(types::I64); 2];
    ctx.func.signature.returns = vec![AbiParam::new(types::I64)];
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [source, out]: [_; 2] = b.block_params(entry).try_into().unwrap();
    let factor = b.ins().iconst(types::I64, 0xf123_4567);
    let mut full = None;
    let join = b.create_block();
    if split {
        let first = b.create_block();
        b.ins().brif(source, first, &[], join, &[]);
        b.switch_to_block(first);
    }
    for i in 0..4 {
        if split && i == 1 {
            b.ins().jump(join, &[]);
            b.switch_to_block(join);
        }
        let mut key = source;
        if i != 0 {
            let bits = b.ins().iconst(types::I64, i64::from(8 * i));
            let bits = b.ins().band_imm(bits, 63);
            key = b.ins().ushr(source, bits);
        }
        if narrow {
            key = b.ins().band_imm(key, 0x00ff_ffff);
            key = b.ins().band_imm(key, 0xffff_ffff);
        }
        let mul = b.ins().imul(key, factor);
        full = Some(mul);
        let mask = if i == 3 {
            last_mask
        } else if narrow {
            0xffff_ffff
        } else {
            0xffff
        };
        let part = if narrow {
            let low = b.ins().band_imm(mul, mask as i64);
            let width = b.ins().iconst(types::I64, 32);
            let keep = b.ins().iconst(types::I64, 15);
            let amount = b.ins().isub(width, keep);
            let shift = b.ins().band_imm(amount, 63);
            b.ins().ushr(low, shift)
        } else {
            let bits = b.ins().ushr_imm(mul, 16);
            b.ins().band_imm(bits, mask as i64)
        };
        b.ins().store(MemFlags::new(), part, out, i * 8);
    }
    b.ins().return_(&[full.unwrap()]);
    b.seal_all_blocks();
    b.finalize();
    ctx
}

fn module() -> JITModule {
    JITModule::new(
        JITBuilder::with_flags(
            &[("opt_level", "speed"), ("regalloc_checker", "true")],
            default_libcall_names(),
        )
        .unwrap(),
    )
}

#[test]
fn sliding_windows_preserve_low_products_and_live_full_width_uses() {
    type Run = unsafe extern "C" fn(u64, *mut u64) -> u64;
    for (narrow, mask) in [(true, 0xffff_ffff), (false, 0xffff)] {
        let mut module = module();
        let mut context = products(&module, narrow, mask, false);
        assert_eq!(fold(&mut context), 1);
        context.verify(module.isa()).unwrap();
        let id = module
            .declare_function("products", Linkage::Local, &context.func.signature)
            .unwrap();
        module.define_function(id, &mut context).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: the compiled signature above uses one word, a writable pointer
        // and one word result. The module outlives every call.
        let run =
            unsafe { core::mem::transmute::<*const u8, Run>(module.get_finalized_function(id)) };
        for input in [
            0u64,
            1,
            u64::MAX,
            0x8000_0000_0000_0000,
            0xfedc_ba98_7654_3210,
        ]
        .into_iter()
        .chain((0..64).map(|i| 1u64 << i))
        {
            let mut outputs = [u64::MAX; 4];
            let last = unsafe { run(input, outputs.as_mut_ptr()) };
            for (i, result) in outputs.into_iter().enumerate() {
                let word = input >> (8 * i);
                let key = if narrow { word & 0xff_ffff } else { word };
                let mul = key.wrapping_mul(0xf123_4567);
                assert_eq!(
                    result,
                    (mul & u64::from(u32::MAX)) >> if narrow { 17 } else { 16 }
                );
                if i == 3 {
                    assert_eq!(last, mul);
                }
            }
        }
    }
}

#[test]
fn wider_results_and_sibling_paths_keep_their_scalar_definitions() {
    let module = module();
    for (narrow, mask, split) in [
        (true, 0x1_ffff_ffff, false),
        (false, 0x1_ffff, false),
        (false, 0xffff, true),
    ] {
        let mut context = products(&module, narrow, mask, split);
        context.flowgraph();
        context.verify(module.isa()).unwrap();
        let before = context.func.display().to_string();
        assert_eq!(fold(&mut context), 0);
        assert_eq!(before, context.func.display().to_string());
    }
}
