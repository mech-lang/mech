//! Share proved literal call setup without cloning the checked allocation policy.
use super::checked_entry::resources::ResourceModule;
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{
    AbiParam, Function, InstBuilder, InstructionData, Opcode, Value, ValueDef, types,
};
use cranelift_codegen::{Context, binemit::Reloc};
use cranelift_module::{Linkage, Module, ModuleReloc, ModuleRelocTarget};
use std::collections::BTreeMap;

pub(super) fn constant(f: &Function, value: Value) -> Option<u64> {
    let value = f.dfg.resolve_aliases(value);
    let ValueDef::Result(inst, 0) = f.dfg.value_def(value) else {
        return None;
    };
    match f.dfg.insts[inst] {
        InstructionData::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
        } if f.dfg.value_type(value) == types::I64 => Some(imm.bits() as u64),
        _ => None,
    }
}

fn constant_capacity(f: &Function, value: Value, depth: u8) -> Option<u64> {
    if depth == 0 || f.dfg.value_type(value) != types::I64 {
        return None;
    }
    if let Some(literal) = constant(f, value) {
        return Some(literal);
    }
    let ValueDef::Result(inst, 0) = f.dfg.value_def(f.dfg.resolve_aliases(value)) else {
        return None;
    };
    // Fixed rectangle lengths are still expressed by the source's checked
    // arithmetic when this pass runs. Read the value result of those same
    // operations. The status and all original guards stay in the function.
    let InstructionData::Binary {
        opcode,
        args: [lhs, rhs],
    } = f.dfg.insts[inst]
    else {
        return None;
    };
    let lhs = constant_capacity(f, lhs, depth - 1)?;
    let rhs = constant_capacity(f, rhs, depth - 1)?;
    match opcode {
        Opcode::Iadd | Opcode::UaddOverflow => Some(lhs.wrapping_add(rhs)),
        Opcode::Isub | Opcode::UsubOverflow => Some(lhs.wrapping_sub(rhs)),
        Opcode::Imul | Opcode::UmulOverflow => Some(lhs.wrapping_mul(rhs)),
        _ => None,
    }
}

/// Enable larger reusable backing when a reachable tail carries fixed-size
/// matrix state whose storage exceeds the ordinary scratch classes.
pub(super) fn carries_large_matrix(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    flow: &super::flow::Flow,
) -> bool {
    use mech_core::{DimensionExpr, FloatWidth, SchemaBody};
    use mech_engine::native_artifact::NativeControlLoop;

    fn has_large_matrix(body: &SchemaBody) -> bool {
        match body {
            SchemaBody::Matrix {
                element,
                dimensions,
            } if matches!(element.as_ref(), SchemaBody::FloatingPoint(FloatWidth::W64)) => {
                dimensions
                    .iter()
                    .try_fold(8_u64, |bytes, axis| {
                        let DimensionExpr::Constant(cells) = axis else {
                            return None;
                        };
                        bytes.checked_mul(*cells)
                    })
                    .and_then(|bytes| usize::try_from(bytes).ok())
                    .is_some_and(
                        crate::native_artifact::compact_runtime::loop_payload_exceeds_scratch,
                    )
            }
            SchemaBody::Tuple(fields) => fields.iter().any(has_large_matrix),
            SchemaBody::Record(fields) => {
                fields.iter().any(|field| has_large_matrix(&field.schema))
            }
            SchemaBody::Enum { variants, .. } => variants
                .iter()
                .filter_map(|variant| variant.payload.as_ref())
                .any(has_large_matrix),
            SchemaBody::Option(payload) => has_large_matrix(payload),
            _ => false,
        }
    }

    plan.iterations().iter().any(|control| {
        let NativeControlLoop::Tail(tail) = control else {
            return false;
        };
        flow.reachable[tail.latch() as usize]
            && has_large_matrix(
                plan.values()[tail.carrier().get() as usize]
                    .definition()
                    .body(),
            )
    })
}

/// Select reusable backing only for calls that are reached inside loops.
/// The provider still validates each allocation and bounded workspace.
pub(super) fn reuse_in_loops<M: Module>(
    module: &mut M,
    context: &mut Context,
    reuse_register_backing: bool,
) -> Result<usize, NativeCompileError> {
    let f = &context.func;
    let word = AbiParam::new(types::I64);
    let mut calls = Vec::new();
    for block in f.layout.blocks() {
        for inst in f.layout.block_insts(block) {
            let InstructionData::Call { func_ref, .. } = f.dfg.insts[inst] else {
                continue;
            };
            let Some(target) = super::inlining::module_callee(f, func_ref) else {
                continue;
            };
            let decl = module.declarations().get_function_decl(target);
            if decl.linkage != Linkage::Import
                || decl.signature.call_conv != module.isa().default_call_conv()
                || f.dfg.signatures[f.dfg.ext_funcs[func_ref].signature] != decl.signature
            {
                continue;
            }
            let args = f.dfg.inst_args(inst);
            let [_, capacity, stride, alignment, zeroed, ..] = args else {
                continue;
            };
            if constant(f, *stride) != Some(8) || constant(f, *alignment) != Some(8) {
                continue;
            }
            let names = (
                decl.name.as_deref(),
                decl.signature.params.as_slice(),
                decl.signature.returns.as_slice(),
            );
            let provider = match names {
                (Some("mech_compact_allocate"), params, returns)
                    if params == [word; 6]
                        && returns == [word]
                        && constant_capacity(f, *capacity, 8)
                            .and_then(|cells| cells.checked_mul(8))
                            .and_then(|bytes| usize::try_from(bytes).ok())
                            .is_some_and(
                                crate::native_artifact::compact_runtime::reusable_payload_size,
                            ) =>
                {
                    ("mech_compact_allocate_reusable", 6, 1)
                }
                (Some("mech_compact_allocate_backing"), params, returns)
                    if reuse_register_backing
                        && params == [word; 5]
                        && returns == [word; 2]
                        && constant(f, *zeroed) == Some(0) =>
                {
                    ("mech_compact_allocate_reusable_backing", 5, 2)
                }
                _ => continue,
            };
            calls.push((block, inst, provider));
        }
    }
    if calls.is_empty() {
        return Ok(0);
    }
    context.compute_cfg();
    context.compute_domtree();
    context.compute_loop_analysis();
    calls.retain(|&(block, _, _)| context.loop_analysis.innermost_loop(block).is_some());
    let mut imports = BTreeMap::new();
    let f = &mut context.func;
    for &(_, inst, (name, params, returns)) in &calls {
        let provider = match imports.get(name) {
            Some(&provider) => provider,
            None => {
                let id = super::arrays::declare_import(module, name, params, returns)?;
                let provider = module.declare_func_in_func(id, f);
                imports.insert(name, provider);
                provider
            }
        };
        let InstructionData::Call { func_ref, .. } = &mut f.dfg.insts[inst] else {
            unreachable!("selected allocation call");
        };
        *func_ref = provider;
    }
    Ok(calls.len())
}

pub(super) fn specialize<M: ResourceModule>(
    module: &mut M,
    f: &mut Function,
) -> Result<usize, NativeCompileError> {
    use cranelift_codegen::isa::CallConv;
    if !cfg!(all(target_arch = "aarch64", target_os = "macos"))
        || module.isa().name() != "aarch64"
        || f.signature.call_conv != CallConv::AppleAarch64
    {
        return Ok(0);
    }
    let word = AbiParam::new(types::I64);
    let mut calls = Vec::new();
    for block in f.layout.blocks() {
        for inst in f.layout.block_insts(block) {
            let InstructionData::Call {
                opcode: Opcode::Call,
                func_ref,
                ..
            } = f.dfg.insts[inst]
            else {
                continue;
            };
            let Some(target) = super::inlining::module_callee(f, func_ref) else {
                continue;
            };
            let decl = module.declarations().get_function_decl(target);
            if decl.linkage != Linkage::Import
                || decl.name.as_deref() != Some("mech_compact_allocate_backing")
                || decl.signature.call_conv != CallConv::AppleAarch64
                || decl.signature.params.as_slice() != [word; 5]
                || decl.signature.returns.as_slice() != [word; 2]
                || f.dfg.signatures[f.dfg.ext_funcs[func_ref].signature] != decl.signature
            {
                continue;
            }
            let args = f.dfg.inst_args(inst);
            let [heap, capacity, stride, alignment, zeroed] = args else {
                continue;
            };
            let Some(stride @ (1 | 2 | 4 | 8)) = constant(f, *stride) else {
                continue;
            };
            if constant(f, *alignment) != Some(stride) {
                continue;
            }
            let Some(zeroed) = constant(f, *zeroed) else {
                continue;
            };
            calls.push((inst, target, *heap, *capacity, stride, zeroed != 0));
        }
    }
    let mut imports = BTreeMap::new();
    for &(_, target, _, _, stride, zeroed) in &calls {
        if imports.contains_key(&(stride, zeroed)) {
            continue;
        }
        let mut signature = module.make_signature();
        signature.call_conv = CallConv::AppleAarch64;
        signature.params.extend([word; 2]);
        signature.returns.extend([word; 2]);
        let stub = module
            .declare_anonymous_function(&signature)
            .map_err(backend)?;
        let mut code = Vec::with_capacity(16);
        // x0 and x1 already carry the original heap and capacity. The private
        // leaf supplies only the three proved literal arguments, then tail
        // branches to the original checked provider without changing LR or SP.
        for (register, value) in [(2u32, stride), (3, stride), (4, u64::from(zeroed))] {
            code.extend((0xd280_0000u32 | ((value as u32) << 5) | register).to_le_bytes());
        }
        let branch_offset = code.len() as u32;
        code.extend(0x1400_0000u32.to_le_bytes());
        module
            .define_function_bytes(
                stub,
                4,
                &code,
                &[ModuleReloc {
                    offset: branch_offset,
                    kind: Reloc::Arm64Call,
                    name: ModuleRelocTarget::user(0, target.as_u32()),
                    addend: 0,
                }],
            )
            .map_err(backend)?;
        // The tail branch keeps the caller’s stack pointer.
        module.published_frame(stub, Ok(0));
        let import = module.declare_func_in_func(stub, f);
        imports.insert((stride, zeroed), import);
    }
    for &(inst, _, heap, capacity, stride, zeroed) in &calls {
        // The original two result Values and all subsequent status/owner checks
        // retain their identities; only three proved literal arguments disappear.
        f.dfg
            .replace(inst)
            .call(imports[&(stride, zeroed)], &[heap, capacity]);
    }
    Ok(calls.len())
}
