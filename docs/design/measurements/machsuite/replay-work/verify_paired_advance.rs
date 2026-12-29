use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
struct Advancement {
    src: u64,
    dst: u64,
}

fn main() {
    let mut jit = JITModule::new(
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
    );
    let mut functions = Vec::new();
    let mut signature = jit.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 2];
    signature.returns = signature.params.clone();

    for step in [-2049i32, -1024, -16, 0, 7, 32, 1008, 1024, 4097] {
        let mut context = jit.make_context();
        context.func.signature = signature.clone();
        let mut ir = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut ir);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [src, dst] = b.block_params(entry)[..] else { unreachable!() };
        let flags = MemFlags::new();
        let (lo, hi, advanced_src) = b.ins().load_f64x2_pair_advance(types::F64X2, flags, src, step);
        let advanced_dst = b.ins().store_f64x2_pair_advance(flags, lo, hi, dst, step);
        // Keep each original pointer live past its own writeback. The next
        // cursors are only returned and may be outside the arrays.
        let src_result = b.ins().bxor(src, advanced_src);
        let dst_result = b.ins().bxor(dst, advanced_dst);
        b.ins().return_(&[src_result, dst_result]);
        b.seal_all_blocks();
        b.finalize();
        let id = jit.declare_function(&format!("advance_{step}"), Linkage::Local, &signature).unwrap();
        jit.define_function(id, &mut context).unwrap();
        functions.push((step, id));
    }

    jit.finalize_definitions().unwrap();
    let guards = 0x0123_4567_89ab_cdef;
    let values = [0x8000_0000_0000_0000, 0xfff0_0000_0000_0000, 0x7ff8_0000_0000_0001, u64::MAX];
    for (step, id) in functions {
        let mut dst = [guards; 6];
        let mut src = [guards; 6];
        src[1..5].copy_from_slice(&values);
        let read = src[1..].as_ptr() as u64;
        let write = dst[1..].as_mut_ptr() as u64;
        // Each input permits two consecutive vectors at its original pointer.
        let function: unsafe extern "C" fn(u64, u64) -> Advancement =
            unsafe { core::mem::transmute(jit.get_finalized_function(id)) };
        let expected = Advancement {
            src: read ^ read.wrapping_add_signed(step.into()),
            dst: write ^ write.wrapping_add_signed(step.into()),
        };
        assert_eq!(unsafe { function(read, write) }, expected);
        assert_eq!(dst, [guards, values[0], values[1], values[2], values[3], guards]);
        assert_eq!(src, dst);
        println!("step {step} verified");
    }
}
