use super::*;
use cranelift_codegen::ir::{AbiParam, Function};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};

type Kernel = unsafe extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64;
fn compile() -> (cranelift_jit::JITModule, Kernel) {
    let mut function = Function::new();
    function.signature.params = vec![AbiParam::new(types::I64); 6];
    function.signature.returns = vec![AbiParam::new(types::I64)];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut function, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let a = b.block_params(entry).to_vec();
        let done = b.create_block();
        let cancelled = b.create_block();
        body(
            &mut b, a[0], a[1], a[2], a[3], a[4], a[5], None, cancelled, done,
        );
        for (block, status) in [(done, 1), (cancelled, 0)] {
            b.switch_to_block(block);
            let result = b.ins().iconst(types::I64, status);
            b.ins().return_(&[result]);
        }
        b.seal_all_blocks();
        b.finalize();
    }
    let mut module = cranelift_jit::JITModule::new(
        cranelift_jit::JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
            .unwrap(),
    );
    let mut context = module.make_context();
    context.func = function;
    context.func.signature.call_conv = module.make_signature().call_conv;
    context.set_disasm(true);
    let id = module
        .declare_function(
            "ordered_symmetric_gram_test",
            Linkage::Local,
            &context.func.signature,
        )
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    let assembly = context.compiled_code().unwrap().vcode.as_ref().unwrap();
    assert!(
        !assembly.contains("fmadd") && !assembly.contains("fmla"),
        "{assembly}"
    );
    module.finalize_definitions().unwrap();
    // SAFETY: exact six-word function signature and retained code owner.
    let kernel =
        unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
    (module, kernel)
}
#[test]
fn numeric_gram_runtime_tiles_ordered_bits_diagonal_odd_empty_axes_and_canaries() {
    let (_module, kernel) = compile();
    let sentinel = 0xabcd_0123_9876_4567u64;
    let pattern = [
        1e16,
        1.0,
        -1e16,
        0.0,
        -0.0,
        f64::from_bits(1),
        -f64::MIN_POSITIVE,
        2.5,
        -3.25,
    ];
    for n in [0, 1, 2, 3, 4, 5, 6, 7, 9] {
        for k in [0, 1, 2, 3, 5, 7, 9, 17] {
            let input = (0..k * n)
                .map(|i| pattern[(i as usize * 3 + i as usize / 7) % pattern.len()])
                .collect::<Vec<_>>();
            let before = input.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            let mut output = vec![sentinel; (n * n) as usize + 2];
            let pointer = if input.is_empty() {
                0
            } else {
                input.as_ptr() as u64
            };
            assert_eq!(
                unsafe {
                    kernel(
                        pointer,
                        pointer,
                        output.as_mut_ptr().add(1) as u64,
                        n * n,
                        n,
                        k,
                    )
                },
                1
            );
            for row in 0..n {
                for column in 0..n {
                    let mut expected = 0.0f64;
                    for at in 0..k {
                        let term = std::hint::black_box(
                            input[(at * n + row) as usize] * input[(at * n + column) as usize],
                        );
                        expected = std::hint::black_box(expected + term);
                    }
                    assert_eq!(
                        output[(row * n + column) as usize + 1],
                        expected.to_bits(),
                        "{k}x{n} cell{row}/{column}"
                    );
                }
            }
            assert_eq!(output[0], sentinel);
            assert_eq!(output[output.len() - 1], sentinel);
            assert_eq!(
                input.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                before
            );
        }
    }
}
#[test]
fn numeric_gram_runtime_sanity_refusal_and_late_nonfinite_private_stores_stay_bounded() {
    let (_module, kernel) = compile();
    let sentinel = 0x8765_abcd_0123_4567u64;
    let input = [1.0f64; 20];
    let other = input;
    for (left, right, count, columns) in [
        (input.as_ptr() as u64, other.as_ptr() as u64, 16, 4),
        (0, 0, 15, 4),
        (0, 0, 0, 2),
        (0, 0, 1, u64::MAX),
    ] {
        let mut output = [sentinel; 18];
        assert_eq!(
            unsafe {
                kernel(
                    left,
                    right,
                    output.as_mut_ptr().add(1) as u64,
                    count,
                    columns,
                    5,
                )
            },
            0
        );
        assert_eq!(output, [sentinel; 18]);
    }
    // Only the last column overflows: earlier finite private results may exist,
    // but caller cancellation must discard them. Canaries remain untouched.
    let input = [1.0, 2.0, 3.0, 4.0, f64::MAX];
    let mut output = [sentinel; 27];
    assert_eq!(
        unsafe {
            kernel(
                input.as_ptr() as u64,
                input.as_ptr() as u64,
                output.as_mut_ptr().add(1) as u64,
                25,
                5,
                1,
            )
        },
        0
    );
    assert_eq!(output[0], sentinel);
    assert_eq!(output[26], sentinel);
    assert!(output[1..26].iter().any(|&x| x != sentinel));
}
