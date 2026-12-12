//! A numeric leaf borrows the checked inputs and writes the caller's private result.
use super::{Axis, Flow, Kernel, Recipe, backend};
use crate::native_artifact::program::codegen::numeric_product::{
    PRODUCT_TILE_ROWS, emit_complete_column_bands,
};
use crate::native_artifact::{NativeCompileError, compiler::compiled_stack_bytes};
use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::NativeProgramArtifactPlan;
use std::collections::BTreeSet;

pub(in crate::native_artifact::program::compact) const SYMBOL: &str = "mech_compact_column_product";

pub(in crate::native_artifact::program::compact) fn sites(
    plan: &NativeProgramArtifactPlan,
    flow: &Flow,
    actions: &[Recipe],
) -> BTreeSet<usize> {
    let tile = PRODUCT_TILE_ROWS as u64;
    actions
        .iter()
        .enumerate()
        .filter_map(|(site, action)| {
            let Recipe::Numeric {
                operation,
                operands,
                ..
            } = action
            else {
                return None;
            };
            let [Axis::Fixed(rows), Axis::Fixed(1)] = operation.shape else {
                return None;
            };
            let [left, right] = operands.as_ref() else {
                return None;
            };
            if !flow.reachable[site]
                || flow.skip_action[site]
                || operation.kernel != Kernel::Product
                || rows % tile != 0
            {
                return None;
            }
            let [left_rows, inner] = super::super::layout::fixed_input_shape(plan, left.get())?;
            let right_shape = super::super::layout::fixed_input_shape(plan, right.get())?;
            // Sixteen full four-row pair iterations amortize the native call.
            // The declared result shape is still checked at each call site.
            let paired_steps = (rows / tile).saturating_mul(inner / 2);
            (left_rows == rows && right_shape == [inner, 1] && paired_steps >= 16).then_some(site)
        })
        .collect()
}

fn signature<M: Module>(module: &M, biased: bool) -> Signature {
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 5 + usize::from(biased)];
    signature
}

pub(in crate::native_artifact::program::compact) fn declare<M: Module>(
    module: &mut M,
    symbol: &str,
    biased: bool,
) -> Result<FuncId, NativeCompileError> {
    module
        .declare_function(symbol, Linkage::Local, &signature(module, biased))
        .map_err(backend)
}

pub(in crate::native_artifact::program::compact) fn define<M: Module>(
    module: &mut M,
    function: FuncId,
    sites: &BTreeSet<usize>,
    symbol: &str,
    biased: bool,
) -> Result<serde_json::Value, NativeCompileError> {
    let mut context = module.make_context();
    context.func.signature = signature(module, biased);
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    let done = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [left, right, output, rows, inner, trailing @ ..] = b.block_params(entry) else {
        unreachable!("column product signature")
    };
    let operands = [*left, *right, *output];
    let extents = [*rows, *inner];
    let bias = trailing.first().copied();
    let inner = extents[1];
    // One dispatch covers all bands. Both loops use the same ordered dot.
    let full_pairs = b.create_block();
    let general = b.create_block();
    let odd = b.ins().band_imm(inner, 1);
    let even = b.ins().icmp_imm(IntCC::Equal, odd, 0);
    let nonempty = b.ins().icmp_imm(IntCC::NotEqual, inner, 0);
    let admitted = b.ins().band(even, nonempty);
    b.ins().brif(admitted, full_pairs, &[], general, &[]);
    b.switch_to_block(full_pairs);
    emit_complete_column_bands(&mut b, operands, extents, true, bias, done);
    b.switch_to_block(general);
    emit_complete_column_bands(&mut b, operands, extents, false, bias, done);
    b.switch_to_block(done);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    context.verify(module.isa()).map_err(backend)?;
    module
        .define_function(function, &mut context)
        .map_err(backend)?;
    let code = context
        .compiled_code()
        .ok_or_else(|| backend("missing column product code"))?;
    Ok(serde_json::json!({
        "symbol": symbol, "eligible_sites": sites, "code_bytes": code.code_info().total_size,
        "stack_bytes": compiled_stack_bytes(&code.buffer)?,
    }))
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn outlined_column_dot_leaf_preserves_order_and_exact_bands() {
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;
    use std::hint::black_box;

    let mut module = JITModule::new(
        JITBuilder::with_flags(
            &[
                ("opt_level", "speed"),
                ("preserve_frame_pointers", "true"),
                ("unwind_info", "true"),
            ],
            default_libcall_names(),
        )
        .unwrap(),
    );
    let id = declare(&mut module, SYMBOL, false).unwrap();
    define(&mut module, id, &BTreeSet::new(), SYMBOL, false).unwrap();
    let biased_symbol = "biased_test_column_product";
    let biased = declare(&mut module, biased_symbol, true).unwrap();
    define(&mut module, biased, &BTreeSet::new(), biased_symbol, true).unwrap();
    module.finalize_definitions().unwrap();
    type Product = unsafe extern "C" fn(*const f64, *const f64, *mut u64, u64, u64);
    // SAFETY: this retained function has the private leaf's exact signature.
    let product: Product = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
    type BiasedProduct = unsafe extern "C" fn(*const f64, *const f64, *mut u64, u64, u64, *const f64);
    // SAFETY: the biased leaf adds one trailing pointer to the same ABI.
    let biased: BiasedProduct = unsafe { std::mem::transmute(module.get_finalized_function(biased)) };
    const GUARD: u64 = 0xfedc_ba98_7654_3210;
    let pattern = [
        1e16,
        1.0,
        -1e16,
        -0.0,
        0.0,
        f64::from_bits(1),
        -0.75,
        2.5,
        -3.125,
    ];
    for rows in [4, 8, 12, 28] {
        for inner in [0, 1, 2, 3, 7, 13, 16, 17, 64] {
            let left: Vec<_> = (0..rows * inner + 1)
                .map(|i| pattern[(i * 2 + inner) % pattern.len()])
                .collect();
            let right: Vec<_> = (0..inner + 1)
                .map(|i| pattern[(i * 5 + rows) % pattern.len()])
                .collect();
            let bias: Vec<_> = (0..rows).map(|row| pattern[row % pattern.len()]).collect();
            let mut output = vec![GUARD; rows + 2];
            let mut biased_output = output.clone();
            // SAFETY: every reached input and output lies in its allocation,
            // and an empty contraction may not dereference either null input.
            unsafe {
                let left = if inner == 0 {
                    std::ptr::null()
                } else {
                    left.as_ptr().add(1)
                };
                let right = if inner == 0 {
                    std::ptr::null()
                } else {
                    right.as_ptr().add(1)
                };
                product(
                    left,
                    right,
                    output.as_mut_ptr().add(1),
                    rows as u64,
                    inner as u64,
                );
                biased(
                    left,
                    right,
                    biased_output.as_mut_ptr().add(1),
                    rows as u64,
                    inner as u64,
                    bias.as_ptr(),
                );
            }
            for row in 0..rows {
                let mut sum = 0.0f64;
                for k in 0..inner {
                    let term = black_box(left[1 + row * inner + k] * right[1 + k]);
                    sum = black_box(sum + term);
                }
                assert_eq!(
                    output[row + 1],
                    sum.to_bits(),
                    "{rows} rows, {inner} terms, row {row}"
                );
                assert_eq!(
                    biased_output[row + 1],
                    black_box(sum + bias[row]).to_bits(),
                    "biased: {rows} rows, {inner} terms, row {row}"
                );
            }
            assert_eq!((output[0], output[rows + 1]), (GUARD, GUARD));
            assert_eq!((biased_output[0], biased_output[rows + 1]), (GUARD, GUARD));
        }
    }
}
