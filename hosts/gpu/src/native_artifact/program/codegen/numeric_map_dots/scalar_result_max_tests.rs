//! Execute the production collector against the IEEE exponent-bit oracle.
//! Its private NaN payload is unobservable; source words and canaries are exact.
use super::*;
use cranelift_codegen::ir::{AbiParam, Function, Opcode};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};

type Kernel = unsafe extern "C" fn(*const u8, *mut u8, u64, u64) -> u64;

fn compile() -> (cranelift_jit::JITModule, Kernel) {
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut function = Function::new();
    function.signature.params = vec![AbiParam::new(types::I64); 4];
    function.signature.returns = vec![AbiParam::new(types::I64)];
    function.signature.call_conv = module.make_signature().call_conv;
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut function, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let masks = ResultMasks::new(&mut b);
        let index = b.declare_var(types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.def_var(index, zero);
        let scalar_head = b.create_block();
        let scalar_body = b.create_block();
        let packed_start = b.create_block();
        let packed_head = b.create_block();
        let packed_body = b.create_block();
        let check = b.create_block();
        let slow = b.create_block();
        b.ins().jump(scalar_head, &[]);
        b.switch_to_block(scalar_head);
        let at = b.use_var(index);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, at, args[2]);
        b.ins().brif(more, scalar_body, &[], packed_start, &[]);
        b.switch_to_block(scalar_body);
        let bytes = b.ins().imul_imm(at, 8);
        let input = b.ins().iadd(args[0], bytes);
        let output = b.ins().iadd(args[1], bytes);
        let result = b.ins().load(types::F64, MemFlags::new(), input, 0);
        masks.push(&mut b, result, false);
        b.ins().store(MemFlags::new(), result, output, 0);
        let next = b.ins().iadd_imm(at, 1);
        b.def_var(index, next);
        b.ins().jump(scalar_head, &[]);
        b.switch_to_block(packed_start);
        b.def_var(index, zero);
        b.ins().jump(packed_head, &[]);
        b.switch_to_block(packed_head);
        let at = b.use_var(index);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, at, args[3]);
        b.ins().brif(more, packed_body, &[], check, &[]);
        b.switch_to_block(packed_body);
        let twice = b.ins().imul_imm(at, 2);
        let cell = b.ins().iadd(args[2], twice);
        let bytes = b.ins().imul_imm(cell, 8);
        let input = b.ins().iadd(args[0], bytes);
        let output = b.ins().iadd(args[1], bytes);
        let result = b
            .ins()
            .load(types::F64.by(2).unwrap(), MemFlags::new(), input, 0);
        masks.push(&mut b, result, true);
        b.ins().store(MemFlags::new(), result, output, 0);
        let next = b.ins().iadd_imm(at, 1);
        b.def_var(index, next);
        b.ins().jump(packed_head, &[]);
        b.switch_to_block(check);
        masks.validate(&mut b, slow);
        b.ins().return_(&[zero]);
        b.switch_to_block(slow);
        let one = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[one]);
        b.seal_all_blocks();
        b.finalize();
    }
    let opcodes = function
        .layout
        .blocks()
        .flat_map(|block| function.layout.block_insts(block))
        .map(|inst| function.dfg.insts[inst].opcode())
        .collect::<Vec<_>>();
    assert_eq!(opcodes.iter().filter(|&&op| op == Opcode::Fmax).count(), 1);
    assert_eq!(opcodes.iter().filter(|&&op| op == Opcode::Fabs).count(), 1);
    assert_eq!(
        opcodes.iter().filter(|&&op| op == Opcode::VanyTrue).count(),
        1
    );
    let mut context = module.make_context();
    context.func = function;
    context.set_disasm(true);
    let id = module
        .declare_function(
            "scalar_result_max_oracle",
            Linkage::Local,
            &context.func.signature,
        )
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    #[cfg(target_arch = "aarch64")]
    {
        let assembly = context.compiled_code().unwrap().vcode.as_ref().unwrap();
        assert!(assembly.contains("fmax"), "{assembly}");
        assert!(assembly.contains("fabs"), "{assembly}");
    }
    module.finalize_definitions().unwrap();
    // SAFETY: the generated four-word ABI matches Kernel; the caller retains
    // the executable module and supplies the admitted live input/output spans.
    let kernel =
        unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
    (module, kernel)
}

fn check(kernel: Kernel, words: &[u64], scalars: usize) {
    assert!(scalars <= words.len() && (words.len() - scalars).is_multiple_of(2));
    let mut input = vec![0xabu8; words.len() * 8 + 3];
    let mut output = vec![0xcdu8; input.len()];
    for (bytes, word) in input[1..1 + words.len() * 8].chunks_exact_mut(8).zip(words) {
        bytes.copy_from_slice(&word.to_ne_bytes());
    }
    let original = input.clone();
    // SAFETY: exact disjoint live byte spans, intentionally unaligned. No
    // alignment flag is granted to the production collector's loads/stores.
    let status = unsafe {
        kernel(
            input.as_ptr().add(1),
            output.as_mut_ptr().add(1),
            scalars as u64,
            ((words.len() - scalars) / 2) as u64,
        )
    };
    let nonfinite = words
        .iter()
        .any(|word| word & 0x7ff0_0000_0000_0000 == 0x7ff0_0000_0000_0000);
    assert_eq!(status, u64::from(nonfinite), "{words:x?}/{scalars}");
    assert_eq!(input, original);
    assert_eq!(
        &output[1..1 + words.len() * 8],
        &input[1..1 + words.len() * 8]
    );
    assert_eq!(output[0], 0xcd);
    assert_eq!(&output[1 + words.len() * 8..], &[0xcd, 0xcd]);
}

#[test]
fn scalar_result_max_ieee_exponents_signs_payloads_and_random_words_preserve_original_bits() {
    let (_module, kernel) = compile();
    for exponent in 0..=0x7ffu64 {
        for sign in [0, 1u64 << 63] {
            for fraction in [
                0,
                1,
                0x0007_ffff_ffff_ffff,
                0x0008_0000_0000_0000,
                0x000f_ffff_ffff_ffff,
            ] {
                check(kernel, &[sign | (exponent << 52) | fraction], 1);
            }
        }
    }
    let mut random = 0xa81f_792c_65ed_03b7u64;
    let mut finite = Vec::new();
    for _ in 0..8192 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        check(kernel, &[random], 1);
        if random & 0x7ff0_0000_0000_0000 != 0x7ff0_0000_0000_0000 {
            finite.push(random);
        }
    }
    for words in finite.chunks(32) {
        for scalars in 0..=words.len() {
            if (words.len() - scalars).is_multiple_of(2) {
                check(kernel, words, scalars);
            }
        }
    }
}

#[test]
fn scalar_result_max_early_nonfinite_survives_later_finite_and_packed_windows() {
    let (_module, kernel) = compile();
    for count in [1usize, 2, 3, 7, 16, 31, 32] {
        for scalars in 0..=count {
            if !(count - scalars).is_multiple_of(2) {
                continue;
            }
            let finite = (0..count)
                .map(|at| match at % 5 {
                    0 => 0,
                    1 => 1 << 63,
                    2 => 1,
                    3 => f64::MAX.to_bits(),
                    _ => (-1.25f64).to_bits(),
                })
                .collect::<Vec<_>>();
            check(kernel, &finite, scalars);
            for at in 0..count {
                for bad in [
                    f64::INFINITY.to_bits(),
                    f64::NEG_INFINITY.to_bits(),
                    0x7ff0_0000_0000_0001,
                    0xfff0_0000_0000_0123,
                    0x7ff8_0000_0000_0000,
                    0xfff8_1234_5678_9abc,
                ] {
                    let mut words = finite.clone();
                    words[at] = bad;
                    check(kernel, &words, scalars);
                }
            }
        }
    }
    check(kernel, &[], 0);
    // SAFETY: both loops are empty, so null inputs and outputs are never read.
    assert_eq!(
        unsafe { kernel(core::ptr::null(), core::ptr::null_mut(), 0, 0) },
        0
    );
}
