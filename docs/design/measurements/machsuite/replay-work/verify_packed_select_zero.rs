use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, default_libcall_names};

fn main() {
    let jit = JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(jit);
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 3];
    let mut functions = Vec::new();
    for cmp in [IntCC::SignedLessThan, IntCC::UnsignedGreaterThanOrEqual] {
        for (yes, no) in [(8, 0), (0, 8), (9, 0), (1, -1)] {
            let id = module.declare_anonymous_function(&signature).unwrap();
            let mut context = module.make_context();
            context.func.signature = signature.clone();
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let [lhs, rhs, out] = b.block_params(entry).try_into().unwrap();
            let yes_word = b.ins().iconst(types::I64, yes);
            let no_word = b.ins().iconst(types::I64, no);
            let first = b.ins().iconcat(lhs, yes_word);
            let second = b.ins().iconcat(rhs, no_word);
            let test = b.ins().icmp(cmp, lhs, rhs);
            let choice = b.ins().select(test, first, second);
            let (lo, hi) = b.ins().isplit(choice);
            b.ins().store(MemFlags::new(), lo, out, 0);
            b.ins().store(MemFlags::new(), hi, out, 8);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            module.define_function(id, &mut context).unwrap();
            let code = context.compiled_code().unwrap().code_buffer();
            let zero_sources = code.chunks_exact(4).filter(|word| {
                let bits = u32::from_le_bytes((*word).try_into().unwrap());
                bits & 0xffe00c00 == 0x9a800000 &&
                    ((bits >> 16) & 31 == 31 || (bits >> 5) & 31 == 31)
            }).count();
            assert_eq!(zero_sources, usize::from(yes == 0 || no == 0), "{cmp} {yes} {no}");
            functions.push((id, cmp, yes, no));
        }
    }
    module.finalize_definitions().unwrap();
    let inputs = [0, 1, -1, i64::MIN, i64::MAX, 491, -519];
    let mut checks = 0;
    for (id, cmp, yes, no) in functions {
        let apply: unsafe extern "C" fn(i64, i64, *mut i64) =
            unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        for a in inputs {
            for b in inputs {
                let test = match cmp {
                    IntCC::SignedLessThan => a < b,
                    IntCC::UnsignedGreaterThanOrEqual => (a as u64) >= (b as u64),
                    _ => unreachable!(),
                };
                let mut out = [0; 2];
                unsafe { apply(a, b, out.as_mut_ptr()) };
                assert_eq!(out, if test { [a, yes] } else { [b, no] });
                checks += 1;
            }
        }
    }
    println!("{checks} exact packed-select outcomes, zero-register arms and ordinary constants");
}
