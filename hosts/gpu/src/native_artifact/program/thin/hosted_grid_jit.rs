//! Fused native entry for exact grid-count resource programs. The host
//! supplies scratch and participates in the ordinary resource transaction.
use super::{define_grid, fused_grid_marker, has_grid_candidate};
use crate::native_artifact::program::grid_kernel::{Entry, PackedGridKernel};
use crate::native_artifact::{
    NativeCompileError, NativeJitStrategy, NativeProgramLimitMode,
    codegen::backend::jit,
    compiler::{backend, host_supported},
};
use cranelift_module::Module;
use mech_core::{
    FunctionCatalog, MResult, ManagedMemoryBudget, MechError, ProgramRevision, ValueData,
    snapshot::{SnapshotValidationContext, ValueDataDraft, ValueDraft},
};
use mech_engine::{
    ProgramArtifact, native_artifact::lower_native_program_artifact_with_definition_table_limit,
};
use mech_runtime::{
    CanonicalNativeResourceCompletion, CanonicalNativeResourceLimits,
    CanonicalNativeResourceRunError, MechRuntime, NativeResourceBindingError, RuntimeLimits,
};

pub struct HostedGridJit {
    _module: cranelift_jit::JITModule,
    kernel: PackedGridKernel,
    revision: ProgramRevision,
}

impl HostedGridJit {
    /// Until the fused region reports finite work counters it is selected
    /// solely for explicitly unrestricted invocations. Other configurations
    /// continue through the managed JIT.
    pub fn supports_limits(limits: &RuntimeLimits) -> bool {
        [
            limits.max_compute_work.unwrap_or(0),
            limits.max_comparison_work.unwrap_or(0),
            limits.max_output_elements.unwrap_or(0),
            limits.max_retained_nodes.unwrap_or(0),
            limits.max_output_bytes.unwrap_or(0),
            limits.max_cloned_bytes.unwrap_or(0),
            limits.max_temporary_bytes.unwrap_or(0),
            limits.max_steps_per_turn.unwrap_or(u64::MAX),
            limits.max_turn_duration_ms.unwrap_or(u64::MAX),
            limits.max_memory_bytes.unwrap_or(u64::MAX),
        ]
        .into_iter()
        .all(|limit| limit == u64::MAX)
    }

    pub fn compile_if_supported(
        artifact: &ProgramArtifact,
        catalog: &FunctionCatalog,
        mode: NativeProgramLimitMode,
        strategy: NativeJitStrategy,
    ) -> Result<Option<Self>, NativeCompileError> {
        // A cheap screen avoids general lowering twice for ordinary programs.
        if !has_grid_candidate(artifact) {
            return Ok(None);
        }
        let limits = mode.compilation();
        let Ok(plan) = lower_native_program_artifact_with_definition_table_limit(
            artifact,
            catalog,
            limits.max_definition_table_bytes,
        ) else {
            return Ok(None);
        };
        let Some(grid) = fused_grid_marker(&plan) else {
            return Ok(None);
        };
        host_supported()?;
        let mut flags = super::super::compiler::PROGRAM_CODEGEN_FLAGS.to_vec();
        if strategy == NativeJitStrategy::LowLatency {
            flags.extend([("opt_level", "none"), ("regalloc_algorithm", "single_pass")]);
        }
        let mut module = jit(&flags)?;
        super::super::compiler::preflight(&plan, &module, limits)?;
        let (function, _, _) = define_grid(&mut module, limits, grid.is_rotated())?;
        module.finalize_definitions().map_err(backend)?;
        // SAFETY: the private emitter uses exactly Entry's signature, and the
        // owning module keeps this function valid for each synchronous call.
        let entry = unsafe {
            std::mem::transmute::<*const u8, Entry>(module.get_finalized_function(function))
        };
        Ok(Some(Self {
            _module: module,
            kernel: PackedGridKernel::new(entry, grid),
            revision: plan.program_revision(),
        }))
    }

    pub fn run(
        &self,
        runtime: &mut MechRuntime,
        artifact: &ProgramArtifact,
        limits: CanonicalNativeResourceLimits,
        memory: &ManagedMemoryBudget,
    ) -> Result<(), CanonicalNativeResourceRunError> {
        let unrestricted = Self::supports_limits(&runtime.config().limits);
        let schemas = std::sync::Arc::new(artifact.schemas().clone());
        runtime.with_canonical_native_resources_phased(
            artifact,
            limits,
            |admission| {
                if !unrestricted || admission.program_revision() != self.revision {
                    return Err(error(
                        "grid JIT requires its original artifact and unrestricted execution",
                    ));
                }
                Ok(admission.invocation())
            },
            |invocation, turn| {
                let [input] = turn.observations() else {
                    return Err(error("grid JIT requires one authorized input"));
                };
                let [effect] = turn.plan().effects() else {
                    return Err(error("grid JIT requires one authorized output"));
                };
                let ValueData::String(text) = input.data() else {
                    return Err(error("grid JIT requires String input"));
                };
                if turn.invocation() != invocation {
                    return Err(error("grid JIT turn changed during input capture"));
                }
                let (answer, _) = self
                    .kernel
                    .evaluate(text, memory)
                    .map_err(|error| MechError::new(error, None))?;
                let payload = ValueDraft {
                    schema: effect.schema(),
                    shape_values: Box::new([]),
                    data: ValueDataDraft::String(answer.to_string()),
                }
                .finalize(&SnapshotValidationContext::with_shared_schemas(&schemas))
                .map_err(|e| error(format!("invalid grid count output {e:?}")))?;
                Ok(CanonicalNativeResourceCompletion {
                    result: (),
                    effects: Box::new([payload]),
                })
            },
        )
    }
}

fn error(reason: impl Into<String>) -> MechError {
    MechError::new(
        NativeResourceBindingError {
            reason: reason.into(),
        },
        None,
    )
}

#[cfg(all(
    test,
    target_pointer_width = "64",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod tests {
    use super::*;
    use crate::native_artifact::program::compiled_module::PackedGridSpec;

    #[test]
    fn aligned_grid_kernel_counts_across_packed_word_boundaries() {
        let mode = NativeProgramLimitMode::NoLimits;
        let mut module = jit(super::super::super::compiler::PROGRAM_CODEGEN_FLAGS).unwrap();
        let (function, _, _) = define_grid(&mut module, mode.compilation(), false).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: define_grid emits Entry's ABI. The module owns the function
        // through every synchronous call below.
        let entry = unsafe {
            std::mem::transmute::<*const u8, Entry>(module.get_finalized_function(function))
        };
        let kernel = PackedGridKernel::new(entry, PackedGridSpec::Aligned(b'#'));
        let memory = mode.memory_budget();
        assert_eq!(kernel.evaluate("", &memory).unwrap(), (0, 0));
        assert_eq!(
            kernel
                .evaluate("..#..\n.....\n#...#\n.....\n..#..\n", &memory)
                .unwrap(),
            (0, 10)
        );
        for (left, side) in [(0, 1), (63, 1), (63, 2), (127, 2), (0, 65), (65, 130)] {
            let width = left + side + 1;
            let row = format!("{}#{}#\n", ".".repeat(left), ".".repeat(side - 1));
            let blank = format!("{}\n", ".".repeat(width));
            let grid = format!("{row}{}{row}", blank.repeat(side - 1));
            assert_eq!(kernel.evaluate(&grid, &memory).unwrap().0, 1);
        }
    }
}
