use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, Type, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

type Multiply = unsafe extern "C" fn(u64, *const u64, *mut u64) -> u64;

fn compile(module: &mut JITModule, ty: Type, vector: Type, lane: u8, packed: bool) -> Multiply {
    let mut context = module.make_context();
    for _ in 0..3 {
        context.func.signature.params.push(AbiParam::new(types::I64));
    }
    context.func.signature.returns.push(AbiParam::new(types::I64));
    let mut arena = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut arena);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [x, factors, copy] = <[_; 3]>::try_from(b.block_params(entry)).unwrap();
    let flags = MemFlags::new();
    let word = if ty == types::F32 { types::I32 } else { types::I64 };
    let x = if word == types::I32 { b.ins().ireduce(word, x) } else { x };
    let lhs = b.ins().bitcast(ty, flags, x);
    let rhs = if packed {
        let values = b.ins().load(vector, flags, factors, 0);
        b.ins().store(flags, values, copy, 0);
        b.ins().extractlane(values, lane)
    } else {
        b.ins().load(ty, flags, factors, i32::from(lane) * ty.bytes() as i32)
    };
    let product = b.ins().fmul(lhs, rhs);
    let result = b.ins().bitcast(word, flags, product);
    let result = if word == types::I32 { b.ins().uextend(types::I64, result) } else { result };
    b.ins().return_(&[result]);
    b.seal_all_blocks();
    b.finalize();

    let name = format!("multiply_{}_{}_{}", ty, lane, packed);
    let function = module.declare_function(&name, Linkage::Local, &context.func.signature).unwrap();
    module.define_function(function, &mut context).unwrap();
    let bits = if ty == types::F32 { 0x5f809000 } else { 0x5fc09000 };
    let code = context.compiled_code().unwrap().code_buffer();
    let instructions = code.chunks_exact(4).filter(|bytes| {
        u32::from_le_bytes((*bytes).try_into().unwrap()) & 0xffc0f400 == bits
    }).count();
    assert_eq!(instructions, usize::from(packed), "{name}");
    module.finalize_definitions().unwrap();
    // The compiled signature above validates the three word arguments and result.
    unsafe { std::mem::transmute(module.get_finalized_function(function)) }
}

fn main() {
    let values64 = [0, 1 << 63, 1, 0x3ff8000000000000, 0xc010000000000000,
                    0x7ff0000000000000, 0xfff0000000000000, 0x7ff80000000003a1,
                    0x7ff80000000007b4, 0xfff00000000005a2];
    let values32 = [0, 1 << 31, 1, 0x3fc00000, 0xc0800000,
                    0x7f800000, 0xff800000, 0x7fc000a1, 0x7fc000b4, 0xff8000a2];
    let mut module = JITModule::new(JITBuilder::with_flags(
        &[("opt_level", "speed")], default_libcall_names()).unwrap());
    let mut checks = 0;
    for (ty, vector, lanes, values) in [
        (types::F64, types::F64X2, 2, values64),
        (types::F32, types::F32X4, 4, values32),
    ] {
        for lane in 0..lanes {
            let ordinary = compile(&mut module, ty, vector, lane, false);
            let packed = compile(&mut module, ty, vector, lane, true);
            for x in values {
                for selected in values {
                    let mut input = [0x4014000040a00000, 0xc0200000c0400000];
                    let word = usize::from(lane);
                    if ty == types::F64 {
                        input[word] = selected;
                    } else {
                        let shift = (word % 2) * 32;
                        input[word / 2] = (input[word / 2] & !(0xffffffff << shift))
                            | (selected << shift);
                    }
                    let mut output = [0; 2];
                    // Both functions read a complete factor register, and the vector
                    // copy has separate initialized writable backing storage.
                    let want = unsafe { ordinary(x, input.as_ptr(), output.as_mut_ptr()) };
                    let got = unsafe { packed(x, input.as_ptr(), output.as_mut_ptr()) };
                    assert_eq!(got, want, "{} lane {} x {x:x} right {selected:x}", ty, lane);
                    assert_eq!(output, input);
                    checks += 1;
                }
            }
        }
    }
    println!("Verified {checks} exact multiplies across F64 and F32 lanes, including nonfinite operands.");
}
