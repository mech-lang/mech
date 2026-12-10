//! Retain one definition for identical local direct-call numeric bodies.
use super::checked_entry::resources::ResourceModule;
use super::{
    body_relocations::matching_relocations,
    function_unit::{DefinedFunction, ReadyFunction},
};
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use crate::native_artifact::codegen::compilation_policy::PhaseBodySharing;
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::{Context, ir::Signature};
use cranelift_module::{FuncId, ModuleReloc};
use std::collections::BTreeMap;

struct PhaseBody {
    signature: Signature,
    code: Box<[u8]>,
    relocs: Vec<ModuleReloc>,
    function: FuncId,
    symbol: String,
}

pub(super) struct PhaseBodies {
    by_size: BTreeMap<(u32, usize), Vec<PhaseBody>>,
    share_relocations: bool,
}

impl PhaseBodies {
    pub(super) fn new(sharing: PhaseBodySharing) -> Option<Self> {
        (sharing != PhaseBodySharing::Disabled).then(|| Self {
            by_size: BTreeMap::new(),
            share_relocations: sharing == PhaseBodySharing::IdenticalBodiesWithRelocations,
        })
    }
}

pub(super) fn define_body<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    function: FuncId,
    symbol: &str,
    mut context: Context,
    bodies: Option<&mut PhaseBodies>,
) -> Result<(DefinedFunction, String), NativeCompileError> {
    prepare_definition_context(compiler_inputs, module, symbol, &mut context)?;
    define_prepared_body(
        module,
        ReadyFunction::new(function, context),
        symbol,
        bodies,
    )
}

pub(super) fn prepare_definition_context<M: ResourceModule>(
    compiler_inputs: &CompilationInputs,
    module: &M,
    symbol: &str,
    context: &mut Context,
) -> Result<(), NativeCompileError> {
    super::phase_layout::apply_comparison_options(compiler_inputs, context, symbol);
    prepare_body(compiler_inputs, module.isa(), context)?;
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    if module.tracks_production_scopes()
        && !context.func.aarch64_block_layout.is_empty()
        && context.func.regalloc_block_frequencies.is_some()
    {
        context.func.aarch64_block_layout_retry_auth_return =
            std::arch::is_aarch64_feature_detected!("paca");
    }
    Ok(())
}

pub(super) fn prepare_body(
    compiler_inputs: &CompilationInputs,
    isa: &dyn cranelift_codegen::isa::TargetIsa,
    context: &mut Context,
) -> Result<(), NativeCompileError> {
    if super::word_pairs::available(isa)
        && compiler_inputs
            .var_os("MECH_COMPACT_PAIR_WORDS")
            .is_some_and(|scope| scope == "helpers" || scope == "all")
    {
        let paired = super::word_pairs::fold(&mut context.func, None, false);
        if paired != 0 {
            context.verify(isa).map_err(backend)?;
        }
    }
    Ok(())
}

pub(super) fn define_prepared_body<M: ResourceModule>(
    module: &mut M,
    ready: ReadyFunction,
    symbol: &str,
    bodies: Option<&mut PhaseBodies>,
) -> Result<(DefinedFunction, String), NativeCompileError> {
    let ready = if module.tracks_production_scopes() {
        ready.capture_phase_packet()
    } else {
        ready
    };
    let Some(bodies) = bodies else {
        return Ok((ready.define(module)?, symbol.into()));
    };

    let machine = ready.compile(module.isa(), module.checked_resources())?;
    let function = machine.function();
    let buffer = &machine.code().buffer;
    let bytes = buffer.data();
    let relocs = machine.relocations();
    let candidates = (relocs.is_empty() || bodies.share_relocations).then(|| {
        bodies
            .by_size
            .entry((buffer.alignment, bytes.len()))
            .or_default()
    });
    // Phase addresses are used only as direct call targets. Relative branch
    // targets within each body can be compared by offset. External targets
    // must refer to exactly the same function or data.
    if let Some(retained) = candidates.as_ref().and_then(|candidates| {
        candidates.iter().find(|candidate| {
            &candidate.signature == machine.signature()
                && candidate.code.as_ref() == bytes
                && matching_relocations(candidate.function, &candidate.relocs, function, relocs)
        })
    }) {
        return Ok((machine.reuse(retained.function), retained.symbol.clone()));
    }

    let (defined, signature, relocs) = machine.publish_with_body_identity(module)?;
    if let Some(candidates) = candidates {
        candidates.push(PhaseBody {
            signature,
            code: defined
                .code()
                .expect("published machine code")
                .buffer
                .data()
                .into(),
            relocs,
            function,
            symbol: symbol.into(),
        });
    }
    Ok((defined, symbol.into()))
}

#[cfg(test)]
#[path = "phase_bodies_tests.rs"]
mod tests;
