//! Share the packed loop at repeated matrix / scalar sites. A finished
//! denominator crosses the call boundary once, so computing it (for example
//! with sqrt) cannot be rematerialized in the loop.
use super::{
    Flow, Layout, LayoutKind, NativeCompileError, NativeScalarOp, Recipe, backend, numeric_binary,
};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    AbiParam, InstBuilder, MemFlags, Signature, Value, condcodes::IntCC, types,
};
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

// The caller has admitted the full byte spans, either disjoint or exactly
// in place. Complete wide groups share address generation and a single
// backedge. Keep only four independent divisions live at a time, then
// consume narrower groups and the usual flat tail with the same divisor.
fn divide_prefix(
    b: &mut FunctionBuilder<'_>,
    data: Value,
    divisor: Value,
    output: Value,
    count: Value,
    group_cells: i64,
) -> (Value, Value, Value) {
    let rest = b.create_block();
    let body = b.create_block();
    let at = b.append_block_param(body, types::I64);
    let cells = b.ins().band_imm(count, -group_cells);
    let limit = b.ins().ishl_imm(cells, 3);
    let zero = b.ins().iconst(types::I64, 0);
    let full = b.ins().icmp_imm(IntCC::NotEqual, cells, 0);
    let flags = MemFlags::new();
    b.ins().brif(full, body, &[zero.into()], rest, &[]);
    b.switch_to_block(body);
    let src = b.ins().iadd(data, at);
    let dst = b.ins().iadd(output, at);
    for tile in (0..group_cells * 8).step_by(64) {
        let groups = [tile as i32, tile as i32 + 32].map(|offset| {
            let (a, c) = b.ins().load_f64x2_pair(types::F64X2, flags, src, offset);
            let values = [a, c].map(|v| f64_arithmetic(b, NativeScalarOp::F64Div, v, divisor));
            (offset, values)
        });
        for (offset, [a, c]) in groups {
            b.ins().store_f64x2_pair(flags, a, c, dst, offset);
        }
    }
    let next = b.ins().iadd_imm(at, group_cells * 8);
    let more = b.ins().icmp(IntCC::NotEqual, next, limit);
    b.ins().brif(more, body, &[next.into()], rest, &[]);
    b.switch_to_block(rest);
    let data = b.ins().iadd(data, limit);
    let output = b.ins().iadd(output, limit);
    let remainder = b.ins().band_imm(count, group_cells - 1);
    (data, output, remainder)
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
    let (data, output, count) = if cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && module.isa().name() == "aarch64"
    {
        let scalar = b.ins().bitcast(types::F64, MemFlags::new(), bits);
        let divisor = b.ins().splat(types::F64X2, scalar);
        b.func.preserve_value_placement(divisor);
        let (data, output, count) = divide_prefix(&mut b, data, divisor, output, count, 64);
        divide_prefix(&mut b, data, divisor, output, count, 8)
    } else {
        (data, output, count)
    };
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

#[test]
fn packed_division_respects_each_tail_and_in_place_result() {
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let id = declare(&mut module).unwrap();
    define(&mut module, id).unwrap();
    module.finalize_definitions().unwrap();
    type Divide = unsafe extern "C" fn(*const f64, u64, *mut f64, u64);
    // SAFETY: the four native words match the private leaf signature.
    let call: Divide = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
    let samples = [
        -0.0,
        0.0,
        3.5,
        -1.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_0147),
    ];
    for count in 0..=143 {
        for &denominator in &samples {
            for reuse in [false, true] {
                let mut src = (0..count + 2)
                    .map(|i| samples[i % samples.len()])
                    .collect::<Vec<_>>();
                let original = src.clone();
                let mut dst = vec![17.5; count + 2];
                // Leave one guard cell on each side. No vector alignment
                // stronger than that of an individual f64 is required.
                let input = src[1..].as_ptr();
                let result = if reuse { &mut src } else { &mut dst };
                let guards = [result[0], result[count + 1]].map(f64::to_bits);
                let output = result[1..].as_mut_ptr();
                // SAFETY: both spans cover exactly count initialized cells
                // followed by the guard. They are equal or disjoint.
                unsafe {
                    call(
                        if reuse { output.cast_const() } else { input },
                        denominator.to_bits(),
                        output,
                        count as u64,
                    )
                };
                assert_eq!([result[0], result[count + 1]].map(f64::to_bits), guards);
                for i in 1..=count {
                    let expected = original[i] / denominator;
                    assert!(
                        result[i].to_bits() == expected.to_bits()
                            || (result[i].is_nan() && expected.is_nan()),
                        "count={count} cell={i} divisor={denominator}"
                    );
                }
                if !reuse {
                    assert!(
                        src.iter()
                            .zip(original)
                            .all(|(x, y)| x.to_bits() == y.to_bits())
                    );
                }
            }
        }
    }
}
