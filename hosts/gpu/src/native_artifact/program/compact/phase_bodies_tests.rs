use super::*;
use crate::native_artifact::codegen::compilation_policy::CompactCompilationPolicy;
use cranelift_codegen::ir::{AbiParam, InstBuilder, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

fn define_leaf(module: &mut JITModule, name: &str, result: i64) -> FuncId {
    let mut context = module.make_context();
    context
        .func
        .signature
        .returns
        .push(AbiParam::new(types::I64));
    let id = module
        .declare_function(name, Linkage::Local, &context.func.signature)
        .unwrap();
    let mut builder_context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
    let entry = builder.create_block();
    builder.switch_to_block(entry);
    let value = builder.ins().iconst(types::I64, result);
    builder.ins().return_(&[value]);
    builder.seal_all_blocks();
    builder.finalize();
    module.define_function(id, &mut context).unwrap();
    id
}

fn define_phase(
    module: &mut JITModule,
    bodies: Option<&mut PhaseBodies>,
    name: &str,
    leaf: Option<FuncId>,
) -> (FuncId, Vec<u8>) {
    let mut context = module.make_context();
    context
        .func
        .signature
        .returns
        .push(AbiParam::new(types::I64));
    let id = module
        .declare_function(name, Linkage::Local, &context.func.signature)
        .unwrap();
    let leaf = leaf.map(|id| module.declare_func_in_func(id, &mut context.func));
    let mut builder_context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
    let entry = builder.create_block();
    builder.switch_to_block(entry);
    let value = if let Some(leaf) = leaf {
        let call = builder.ins().call(leaf, &[]);
        builder.inst_results(call)[0]
    } else {
        builder.ins().iconst(types::I64, 17)
    };
    builder.ins().return_(&[value]);
    builder.seal_all_blocks();
    builder.finalize();

    let (defined, _) = define_body(
        &CompilationInputs::capture([]),
        module,
        id,
        name,
        context,
        bodies,
    )
    .unwrap();
    let buffer = &defined.code().unwrap().buffer;
    assert_eq!(buffer.relocs().is_empty(), leaf.is_none());
    (defined.function(), buffer.data().to_vec())
}

#[test]
fn identical_machine_bodies_share_only_with_the_same_direct_target() {
    for sharing in [
        PhaseBodySharing::Disabled,
        PhaseBodySharing::IdenticalBodies,
        PhaseBodySharing::IdenticalBodiesWithRelocations,
    ] {
        let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
        let inputs = CompilationInputs::capture([
            ("MECH_COMPACT_SHARE_PHASE_BODIES".into(), "".into()),
            ("MECH_COMPACT_SHARE_PHASE_RELOCATIONS".into(), "".into()),
        ])
        .with_compact_policy(CompactCompilationPolicy {
            phase_body_sharing: Some(sharing),
            ..CompactCompilationPolicy::default()
        });
        let mut bodies = PhaseBodies::new(inputs.phase_body_sharing());
        let (literal, literal_code) = define_phase(&mut module, bodies.as_mut(), "literal", None);
        let (same_literal, same_literal_code) =
            define_phase(&mut module, bodies.as_mut(), "same_literal", None);
        assert_eq!(literal_code, same_literal_code);
        assert_eq!(
            literal == same_literal,
            sharing != PhaseBodySharing::Disabled
        );
        let a = define_leaf(&mut module, "a", 17);
        let b = define_leaf(&mut module, "b", 29);
        let (first, code) = define_phase(&mut module, bodies.as_mut(), "first", Some(a));
        let (same, same_code) = define_phase(&mut module, bodies.as_mut(), "same", Some(a));
        let (different, different_code) =
            define_phase(&mut module, bodies.as_mut(), "different", Some(b));
        assert_eq!(code, same_code);
        assert_eq!(code, different_code);
        assert_eq!(
            first == same,
            sharing == PhaseBodySharing::IdenticalBodiesWithRelocations
        );
        assert_ne!(first, different);

        module.finalize_definitions().unwrap();
        for (function, expected) in [
            (literal, 17),
            (same_literal, 17),
            (first, 17),
            (same, 17),
            (different, 29),
        ] {
            let run = unsafe {
                std::mem::transmute::<_, extern "C" fn() -> u64>(
                    module.get_finalized_function(function),
                )
            };
            assert_eq!(run(), expected);
        }
    }
}
