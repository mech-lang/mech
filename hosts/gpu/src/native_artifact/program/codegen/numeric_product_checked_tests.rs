//! Reached ordered output guards cover every row/column tail without a scan.
use super::*;
use cranelift_codegen::ir::{AbiParam, Function, Opcode};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_module::{Linkage, Module, default_libcall_names};
type Kernel = unsafe extern "C" fn(u64, u64, u64, u64, u64, u64) -> u64;
fn function(pairs: bool, quartets: bool, short_reductions: bool) -> Function {
    let mut function = Function::new();
    function.signature.params = vec![AbiParam::new(types::I64); 6];
    function.signature.returns = vec![AbiParam::new(types::I64)];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut function, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let done = b.create_block();
        let cancelled = b.create_block();
        super::emit_nan_checked(
            &mut b,
            args[0],
            args[1],
            args[2],
            args[3],
            args[4],
            args[5],
            pairs,
            quartets,
            short_reductions,
            cancelled,
            done,
        );
        b.switch_to_block(done);
        let one = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[one]);
        b.switch_to_block(cancelled);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[zero]);
        b.seal_all_blocks();
        b.finalize();
    }
    function
}
fn oracle(a: &[f64], b: &[f64], m: usize, k: usize, n: usize) -> Vec<u64> {
    (0..m * n)
        .map(|at| {
            let mut sum = 0.0f64;
            for term in 0..k {
                let product = std::hint::black_box(a[at / n * k + term] * b[term * n + at % n]);
                sum = std::hint::black_box(sum + product);
            }
            sum.to_bits()
        })
        .collect()
}
fn check(kernel: Kernel, a: &[f64], b: &[f64], m: usize, k: usize, n: usize) {
    let guard = 0x7ff8_5a5a_cafe_abcd;
    let left = [
        vec![f64::from_bits(guard)],
        a.to_vec(),
        vec![f64::from_bits(guard)],
    ]
    .concat();
    let right = [
        vec![f64::from_bits(guard)],
        b.to_vec(),
        vec![f64::from_bits(guard)],
    ]
    .concat();
    let before_left = left.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    let before_right = right.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    let expected = oracle(a, b, m, k, n);
    let bad = expected.iter().any(|&v| f64::from_bits(v).is_nan());
    let mut output = vec![guard; m * n + 2];
    // SAFETY: retained Cranelift kernel; six-word ABI and all exact spans live.
    let status = unsafe {
        kernel(
            left.as_ptr().add(1) as u64,
            right.as_ptr().add(1) as u64,
            output.as_mut_ptr().add(1) as u64,
            (m * n) as u64,
            n as u64,
            k as u64,
        )
    };
    assert_eq!(status, u64::from(!bad), "{m}/{k}/{n}: {expected:x?}");
    if !bad {
        assert_eq!(output[1..m * n + 1], expected);
    } else {
        for (at, &value) in expected.iter().enumerate() {
            if f64::from_bits(value).is_nan() {
                assert_eq!(
                    output[at + 1],
                    guard,
                    "NaN must cancel before its private store"
                );
            }
        }
    }
    assert_eq!(output[0], guard);
    assert_eq!(output[m * n + 1], guard);
    assert_eq!(
        left.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        before_left
    );
    assert_eq!(
        right.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        before_right
    );
}
#[test]
fn numeric_product_input_coverage_checked_native_rows_columns_nan_guards_and_exact_bits() {
    for (pairs, quartets, short_reductions) in [
        (false, false, false),
        (true, false, false),
        (true, true, false),
        (true, true, true),
    ] {
        let f = function(pairs, quartets, short_reductions);
        assert!(f.layout.blocks().any(|block| {
            f.layout
                .block_insts(block)
                .any(|i| f.dfg.insts[i].opcode() == Opcode::Fcmp)
        }));
        let mut module = cranelift_jit::JITModule::new(
            cranelift_jit::JITBuilder::with_flags(
                &[("opt_level", "speed")],
                default_libcall_names(),
            )
            .unwrap(),
        );
        let mut context = module.make_context();
        context.func = f;
        context.func.signature.call_conv = module.make_signature().call_conv;
        context.set_disasm(true);
        let id = module
            .declare_function(
                "nan_checked_product",
                Linkage::Local,
                &context.func.signature,
            )
            .unwrap();
        module.define_function(id, &mut context).unwrap();
        let assembly = context
            .compiled_code()
            .unwrap()
            .vcode
            .as_ref()
            .unwrap()
            .to_ascii_lowercase();
        for forbidden in ["fmadd", "fmsub", "fnmadd", "fnmsub", "fmla", "fmls"] {
            assert!(!assembly.contains(forbidden), "{assembly}");
        }
        module.finalize_definitions().unwrap();
        // SAFETY: module retains the validated function for every invocation.
        let kernel =
            unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
        for m in 0..=9 {
            for k in 0..=5 {
                for n in 0..=5 {
                    let words = [1e16, 1.0, -1e16, -0.0, f64::from_bits(1), -3.25];
                    let a = (0..m * k)
                        .map(|i| words[i % words.len()])
                        .collect::<Vec<_>>();
                    let b = (0..k * n)
                        .map(|i| if i % 2 == 0 { 1.0 } else { -1.0 })
                        .collect::<Vec<_>>();
                    check(kernel, &a, &b, m, k, n);
                }
            }
        }
        for bad in [0x7ff8_0000_0000_cafe, 0xfff0_0000_0000_0001] {
            for at in 0..15 {
                let mut a = vec![1.0; 15];
                a[at] = f64::from_bits(bad);
                check(kernel, &a, &[1.0; 9], 5, 3, 3);
            }
            for at in 0..9 {
                let mut b = vec![1.0; 9];
                b[at] = f64::from_bits(bad);
                check(kernel, &[1.0; 15], &b, 5, 3, 3);
            }
            // Four columns execute both bands; the fifth is the scalar tail.
            for at in 0..15 {
                let mut b = vec![1.0; 15];
                b[at] = f64::from_bits(bad);
                check(kernel, &[1.0; 15], &b, 5, 3, 5);
            }
        }
        check(kernel, &[f64::INFINITY; 15], &[1.0; 9], 5, 3, 3);
        check(kernel, &[f64::INFINITY; 15], &[0.0; 9], 5, 3, 3);
        check(kernel, &[f64::MAX; 15], &[2.0; 9], 5, 3, 3);
        for (columns, inner) in [(0, 0), (0, u64::MAX), (u64::MAX, 0)] {
            // SAFETY: zero output count must not divide, loop axes or access.
            assert_eq!(unsafe { kernel(0, 0, 0, 0, columns, inner) }, 1);
        }
    }
}
