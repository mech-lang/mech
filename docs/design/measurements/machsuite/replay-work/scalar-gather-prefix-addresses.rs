use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, default_libcall_names};

fn main() {
    let host = JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(host);
    let mut sig = module.make_signature();
    sig.params
        .extend([AbiParam::new(types::I64), AbiParam::new(types::I64)]);
    let mut cases = Vec::new();
    for displacement in [-2048i32, -520, -512, -7, 0, 16, 504, 512, 1033] {
        let id = module.declare_anonymous_function(&sig).unwrap();
        let mut ctx = module.make_context();
        ctx.func.signature = sig.clone();
        let mut fx = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut fx);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [base, result] = b.block_params(entry).try_into().unwrap();
        let (first, second) =
            b.ins()
                .load_f64_pair(MemFlags::new().with_readonly(), base, displacement);
        let first = b.ins().bitcast(types::I64, MemFlags::new(), first);
        let second = b.ins().bitcast(types::I64, MemFlags::new(), second);
        b.ins().store(MemFlags::new(), first, result, 0);
        b.ins().store(MemFlags::new(), second, result, 8);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(id, &mut ctx).unwrap();
        let code = ctx.compiled_code().unwrap().code_buffer();
        let loads = code
            .chunks_exact(4)
            .map(|word| u32::from_le_bytes(word.try_into().unwrap()))
            .filter(|word| word & 0xffc0_0000 == 0x6d40_0000)
            .collect::<Vec<_>>();
        assert_eq!(
            loads.len(),
            1,
            "expected one scalar FP pair load at {displacement}"
        );
        let encoded = (loads[0] >> 15) & 0x7f;
        let encoded = (((encoded as i32) << 25) >> 25) * 8;
        let direct = (-512..=504).contains(&displacement) && displacement % 8 == 0;
        assert_eq!(encoded, if direct { displacement } else { 0 });
        cases.push((id, displacement));
    }
    module.finalize_definitions().unwrap();

    type Read = unsafe extern "C" fn(*const u8, *mut u64);
    let patterns: [u64; 8] = [
        0,
        1,
        0x8000_0000_0000_0000,
        0x7ff0_0000_0000_0000,
        0x7ff0_0000_0000_0001,
        0x7ff8_0000_0000_00ac,
        0xfff8_0000_0000_ff10,
        0xc095_3280_0000_0000,
    ];
    let mut checks = 0;
    for (id, displacement) in cases {
        let load: Read = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        for first in patterns {
            for second in patterns {
                let mut packed = [0u8; 4096];
                let offset = (2048i32 + displacement) as usize;
                packed[offset..offset + 8].copy_from_slice(&first.to_le_bytes());
                packed[offset + 8..offset + 16].copy_from_slice(&second.to_le_bytes());
                let mut output = [u64::MAX; 2];
                // The base, displacement and destination span are valid for all cases here.
                unsafe { load(packed.as_ptr().add(2048), output.as_mut_ptr()) };
                assert_eq!(output, [first, second], "byte displacement {displacement}");
                checks += 1;
            }
        }
    }
    println!("{checks} exact scalar FP-pair checks across nine address offsets");
}
