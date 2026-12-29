from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program")

def edit(path, pairs):
    path = root / path
    source = path.read_text()
    for old, new in pairs:
        assert source.count(old) == 1, (path, old)
        source = source.replace(old, new)
    path.write_text(source)

edit("codegen/numeric_map_dots/paired_terms.rs", [
    ('''    four_rows(b, moving, shared, count, shared_is_left, |_, moving, row| {
        (moving, row as i32 * pitch)
    })''',
     '''    let sums = four_rows(b, moving, shared, count, shared_is_left, |_, moving, row| {
        (moving, row as i32 * pitch)
    });
    scalar_rows(b, sums)'''),
    (''') -> [Value; 4] {
    let zero = b.ins().iconst(types::I64, 0);
    four_rows(b, zero, shared, count, false, |b, offset, row| {''',
     ''') -> [Value; 4] {
    let sums = emit_four_contiguous_packs(b, rows, shared, count);
    scalar_rows(b, sums)
}

/// Keep the four ordered results in adjacent row pairs for packed consumers.
pub(in crate::native_artifact::program::codegen) fn emit_four_contiguous_packs(
    b: &mut FunctionBuilder<'_>,
    rows: [Value; 4],
    shared: Value,
    count: Value,
) -> [Value; 2] {
    let zero = b.ins().iconst(types::I64, 0);
    four_rows(b, zero, shared, count, false, |b, offset, row| {'''),
    ('''    address: impl Fn(&mut FunctionBuilder<'_>, Value, usize) -> (Value, i32),
) -> [Value; 4] {''',
     '''    address: impl Fn(&mut FunctionBuilder<'_>, Value, usize) -> (Value, i32),
) -> [Value; 2] {'''),
    ('''    let [sum01, sum23] = <[Value; 2]>::try_from(b.block_params(done)).unwrap();
    [''',
     '''    <[Value; 2]>::try_from(b.block_params(done)).unwrap()
}

fn scalar_rows(b: &mut FunctionBuilder<'_>, [sum01, sum23]: [Value; 2]) -> [Value; 4] {
    ['''),
])

edit("codegen/numeric_product_rows.rs", [
    ('''/// Contract one admitted column, then finish each output in its current''',
     '''/// The separately compiled leaf receives only admitted full four-row bands.
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) fn emit_complete_column_bands(
    b: &mut FunctionBuilder<'_>,
    [left, right, output]: [Value; 3],
    [rows, inner]: [Value; 2],
    done: Block,
) {
    let band = b.create_block();
    for _ in 0..3 {
        b.append_block_param(band, types::I64);
    }
    let pitch = b.ins().ishl_imm(inner, 3);
    let groups = b.ins().ushr_imm(rows, 2);
    b.ins().jump(band, &[left, output, groups].map(Into::into));
    b.switch_to_block(band);
    let [left, output, groups] = <[Value; 3]>::try_from(b.block_params(band)).unwrap();
    let row1 = b.ins().iadd(left, pitch);
    let row2 = b.ins().iadd(row1, pitch);
    let row3 = b.ins().iadd(row2, pitch);
    let [first, second] = paired_terms::emit_four_contiguous_packs(
        b, [left, row1, row2, row3], right, inner,
    );
    b.ins().store_f64x2_pair(MemFlags::new(), first, second, output, 0);
    let left = b.ins().iadd(row3, pitch);
    let output = b.ins().iadd_imm(output, (PRODUCT_TILE_ROWS * 8) as i64);
    let groups = b.ins().iadd_imm(groups, -1);
    b.ins().brif(groups, band, &[left, output, groups].map(Into::into), done, &[]);
}

/// Contract one admitted column, then finish each output in its current'''),
])

edit("codegen/numeric_product.rs", [
    ('''pub(in crate::native_artifact::program) use rows::{
    MAX_PAIRED_COLUMNS''',
     '''#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact::program) use rows::emit_complete_column_bands;

pub(in crate::native_artifact::program) use rows::{
    MAX_PAIRED_COLUMNS'''),
])

column_product = """//! A numeric leaf borrows the checked inputs and writes the caller's private result.
use super::{Axis, Flow, Kernel, Recipe, backend};
use crate::native_artifact::{NativeCompileError, compiler::compiled_stack_bytes};
use crate::native_artifact::program::codegen::numeric_product::{
    PRODUCT_TILE_ROWS, emit_complete_column_bands,
};
use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::NativeProgramArtifactPlan;
use std::collections::BTreeSet;

const SYMBOL: &str = "mech_compact_column_product";

pub(super) fn sites(
    plan: &NativeProgramArtifactPlan,
    flow: &Flow,
    actions: &[Recipe],
) -> BTreeSet<usize> {
    let tile = PRODUCT_TILE_ROWS as u64;
    actions.iter().enumerate().filter_map(|(site, action)| {
        let Recipe::Numeric { operation, operands, .. } = action else {
            return None;
        };
        let [Axis::Fixed(rows), Axis::Fixed(1)] = operation.shape else {
            return None;
        };
        let [left, right] = operands.as_ref() else {
            return None;
        };
        if !flow.reachable[site] || flow.skip_action[site] || operation.kernel != Kernel::Product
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
    }).collect()
}

fn signature<M: Module>(module: &M) -> Signature {
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 5];
    signature
}

pub(super) fn declare<M: Module>(module: &mut M) -> Result<FuncId, NativeCompileError> {
    module.declare_function(SYMBOL, Linkage::Local, &signature(module)).map_err(backend)
}

pub(super) fn define<M: Module>(
    module: &mut M,
    function: FuncId,
    sites: &BTreeSet<usize>,
) -> Result<serde_json::Value, NativeCompileError> {
    let mut context = module.make_context();
    context.func.signature = signature(module);
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    let done = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [left, right, output, rows, inner] = b.block_params(entry)[..] else {
        unreachable!("column product signature")
    };
    emit_complete_column_bands(&mut b, [left, right, output], [rows, inner], done);
    b.switch_to_block(done);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    context.verify(module.isa()).map_err(backend)?;
    module.define_function(function, &mut context).map_err(backend)?;
    let code = context.compiled_code().ok_or_else(|| backend("missing column product code"))?;
    Ok(serde_json::json!({
        "symbol": SYMBOL, "eligible_sites": sites, "code_bytes": code.code_info().total_size,
        "stack_bytes": compiled_stack_bytes(&code.buffer)?,
    }))
}
"""
path = root / "compact/column_product.rs"
assert not path.exists()
path.write_text(column_product)

edit("compact/numeric_matrices.rs", [
    ('''#[path = "inverse_transposes.rs"]''',
     '''#[path = "column_product.rs"]
pub(super) mod column_product;

#[path = "inverse_transposes.rs"]'''),
    ('''    scalar_division: Option<FuncRef>,
    error: Block,''',
     '''    scalar_division: Option<FuncRef>,
    column_product: Option<FuncRef>,
    error: Block,'''),
    ('''            } else {
                numeric_product::emit(
                    b, left.data, right.data, result[0], count, columns, left.columns,''',
     '''            } else if let Some(function) = column_product.filter(|_| view.is_none()) {
                // The declared output is one column of full quartets. The
                // source owners and the private result stay live in this entry.
                b.ins().call(function, &[left.data, right.data, result[0], rows, left.columns]);
                b.ins().jump(done, &[]);
            } else {
                numeric_product::emit(
                    b, left.data, right.data, result[0], count, columns, left.columns,'''),
])

edit("compact/emit.rs", [
    ('''    numeric_matrices::scalar_division,''',
     '''    numeric_matrices::{column_product, scalar_division},'''),
    ('''    let mut square_folds = if numeric_leaves_allowed {''',
     '''    let column_sites = if numeric_leaves_allowed
        && cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && module.isa().name() == "aarch64"
    {
        column_product::sites(plan, &flow, actions)
    } else {
        BTreeSet::new()
    };
    let column_function = (!column_sites.is_empty())
        .then(|| column_product::declare(module))
        .transpose()?;
    let mut square_folds = if numeric_leaves_allowed {'''),
    ('''            let scalar_math: BTreeMap<_, _> = shared''',
     '''            let column_product = column_function.map(|id| module.declare_func_in_func(id, b.func));
            let scalar_math: BTreeMap<_, _> = shared'''),
    ('''                            scalar_division,
                            error,
                        )?;''',
     '''                            scalar_division,
                            column_product.filter(|_| column_sites.contains(&site)),
                            error,
                        )?;'''),
    ('''    if let Some(proofs) = seed_proofs {
        report["seeded_histogram_proofs"]''',
     '''    if let Some(function) = column_function {
        report["column_product_leaf"] = column_product::define(module, function, &column_sites)?;
    }
    if let Some(proofs) = seed_proofs {
        report["seeded_histogram_proofs"]'''),
])
