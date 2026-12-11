//! Share the packed loop at repeated matrix / scalar sites. A finished
//! denominator crosses the call boundary once, so computing it (for example
//! with sqrt) cannot be rematerialized in the loop.
use super::{
    Flow, Layout, LayoutKind, NativeCompileError, NativeScalarOp, Recipe, backend, numeric_binary,
};
use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};

pub(in crate::native_artifact::program::compact) fn repeated(
    flow: &Flow,
    layout: &Layout,
    actions: &[Recipe],
) -> bool {
    actions
        .iter()
        .enumerate()
        .filter(|(site, action)| {
            let Recipe::Numeric {
                operation,
                operands,
                ..
            } = action
            else {
                return false;
            };
            let [matrix, scalar] = operands.as_ref() else {
                return false;
            };
            flow.reachable[*site]
                && !flow.skip_action[*site]
                && operation.is_division()
                && matches!(layout.ty(matrix.get()).kind, LayoutKind::Array { .. })
                && matches!(
                    layout.ty(scalar.get()).kind,
                    LayoutKind::Scalar {
                        bytes: 8,
                        float: true,
                        ..
                    }
                )
        })
        .nth(1)
        .is_some()
}

fn signature<M: Module>(module: &M) -> Signature {
    let mut sig = module.make_signature();
    sig.params = vec![AbiParam::new(types::I64); 4];
    sig
}

pub(in crate::native_artifact::program::compact) fn declare<M: Module>(
    module: &mut M,
) -> Result<FuncId, NativeCompileError> {
    module
        .declare_function(
            "mech_compact_divide_by_scalar",
            Linkage::Local,
            &signature(module),
        )
        .map_err(backend)
}

pub(in crate::native_artifact::program::compact) fn define<M: Module>(
    module: &mut M,
    function: FuncId,
) -> Result<(), NativeCompileError> {
    let mut context = module.make_context();
    context.func.signature = signature(module);
    let mut storage = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut storage);
    let entry = b.create_block();
    let done = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [data, bits, output, count] = b.block_params(entry)[..] else {
        unreachable!("scalar division signature")
    };
    // The caller admitted both spans and keeps the owners live for this
    // synchronous call. In-place reuse reads a pair before storing the pair.
    let zero = b.ins().iconst(types::I64, 0);
    numeric_binary::flat(
        &mut b,
        NativeScalarOp::F64Div,
        data,
        zero,
        zero,
        bits,
        output,
        count,
        false,
        true,
        None,
        done,
    );
    b.switch_to_block(done);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    context.verify(module.isa()).map_err(backend)?;
    module
        .define_function(function, &mut context)
        .map_err(backend)
}
