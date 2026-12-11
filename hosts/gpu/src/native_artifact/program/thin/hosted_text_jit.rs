//! Compile the standalone text lowering for a host-captured String.
use super::{
    Step, emit,
    emit::borrowed::{Scan, WordProgram},
    lower, optimize,
};
use crate::native_artifact::program::codegen::cfg_cleanup;
use crate::native_artifact::{
    NativeCompileError, NativeCompileLimits, NativeJitStrategy, NativeProgramLimitMode,
    codegen::backend::{host_control_isa, jit_with_symbols},
    compiler::{backend, compiled_stack_bytes, host_supported, limit},
};
use cranelift_module::{Linkage, Module};
use mech_core::snapshot::{SnapshotValidationContext, ValueDataDraft, ValueDraft};
use mech_core::{FunctionCatalog, MResult, MechError, ProgramRevision, ValueData};
use mech_engine::{
    ProgramArtifact,
    native_artifact::{
        NativeCollectionPrimitive, NativeIterationAction, NativeMatchValue, NativeScalarKind,
        NativeProgramArtifactPlan, lower_native_program_artifact_with_definition_table_limit,
    },
};
use mech_runtime::{
    CanonicalNativeResourceCompletion, CanonicalNativeResourceLimits,
    CanonicalNativeResourceRunError, MechRuntime, NativeResourceBindingError,
};

include!(concat!(env!("OUT_DIR"), "/thin_host/mod.rs"));

#[path = "text_vm.rs"]
mod text_vm;
#[path = "text_vm_module.rs"]
mod text_vm_module;

/// A source-derived text entry using the same Cranelift control
/// lowering and borrowed text helpers as thin AOT.
pub struct HostedTextJit {
    _module: TextCode,
    entry: JitEntry,
    revision: ProgramRevision,
}

type CapturedWordEntry = unsafe extern "C" fn(*const u8, usize) -> host::ByteEntryOutput;

enum JitEntry {
    Line {
        entry: host::TextEntry,
        value_slots: usize,
        text_slots: usize,
    },
    Queued {
        entry: host::QueuedTextEntry,
        workspace: QueuedWorkspace,
    },
    Word {
        fast: CapturedWordEntry,
        retry: Option<CapturedWordEntry>,
    },
}

struct QueuedWorkspace {
    values: usize,
    text: usize,
    lines: usize,
}

impl From<&emit::Emission> for QueuedWorkspace {
    fn from(emission: &emit::Emission) -> Self {
        Self {
            values: emission.value_slots,
            text: emission.text_builders,
            lines: emission.output_lines,
        }
    }
}

impl QueuedWorkspace {
    fn evaluate(
        &self,
        text: &str,
        invoke: impl FnOnce(*mut std::ffi::c_void) -> i32,
    ) -> MResult<host::CapturedText> {
        host::evaluate_queued_text_with(text, self.values, self.text, self.lines, invoke)
            .map_err(error)
    }
}

// Cranelift leaves executable mappings live by default because its API can
// hand their addresses to a caller. This module never exports an address.
struct TextCode(Option<cranelift_jit::JITModule>);

impl Drop for TextCode {
    fn drop(&mut self) {
        if let Some(module) = self.0.take() {
            // SAFETY: an invocation holds a borrow of its owner, no entry
            // escapes it, and no helper calls this module asynchronously.
            unsafe { module.free_memory() };
        }
    }
}

impl HostedTextJit {
    pub fn compile_if_supported(
        artifact: &ProgramArtifact,
        catalog: &FunctionCatalog,
        strategy: NativeJitStrategy,
    ) -> Result<Option<Self>, NativeCompileError> {
        let limits = NativeProgramLimitMode::NoLimits.compilation();
        let Some(TextPlan { plan, input, result, histogram }) =
            select_text_plan(artifact, catalog, limits)
        else {
            return Ok(None);
        };

        host_supported()?;
        let mut flags = super::super::compiler::PROGRAM_CODEGEN_FLAGS.to_vec();
        let low_latency = strategy == NativeJitStrategy::LowLatency;
        if low_latency {
            // The text-specific control passes below reduce the amount of
            // value transport the single-pass allocator must handle.
            flags.extend([("opt_level", "none"), ("regalloc_algorithm", "single_pass")]);
        }
        let mut code_owner = TextCode(Some(jit_with_symbols(&flags, host::register_symbols)?));
        let module = code_owner.0.as_mut().expect("new text code owner");
        super::super::compiler::preflight(&plan, module, limits)?;
        if histogram.is_none()
            && WordProgram::supports_abi(module)
            && let Some(steps) = captured_word_steps(&plan)
            && let Some(word) = WordProgram::derive(&steps)
        {
            if let Ok(entry) = compile_captured_word(module, &word, limits) {
                return Ok(Some(Self {
                    _module: code_owner,
                    entry,
                    revision: plan.program_revision(),
                }));
            }
            // An optional specialization can fail on a particular target.
            // Restart with a clean module for the general control lowering.
            code_owner = TextCode(Some(jit_with_symbols(&flags, host::register_symbols)?));
        }
        let module = code_owner.0.as_mut().expect("text code owner");
        let mut context = module.make_context();
        let (emission, child_stack, child_bytes) = if let Some(steps) = histogram {
            (define_histogram(module, &mut context, &steps)?, 0, 0)
        } else {
            let children = emit::recursive_scalar::compile(module, &plan, limits)?;
            let Ok(emission) = emit::define(
                module,
                &mut context,
                emit::Program::Control {
                    plan: &plan,
                    input,
                    result,
                    max_stack_bytes: limits.max_stack_bytes,
                    recursive_entries: &children.entries,
                },
                None,
            ) else {
                return Ok(None);
            };
            (emission, children.stack_bytes, children.code_bytes)
        };
        simplify_text_control(&mut context, module.isa(), false)?;
        if low_latency {
            cfg_cleanup::coalesce_text_loop_arguments(&mut context);
            if cfg_cleanup::scalar_diamonds::fold(&mut context.func) != 0 {
                cfg_cleanup::linear_blocks::merge_forward(&mut context.func);
                context.cfg.clear();
                context.domtree.clear();
            }
            if cfg_cleanup::guarded_diamonds::fold(&mut context.func) != 0 {
                cfg_cleanup::linear_blocks::merge_forward(&mut context.func);
                context.cfg.clear();
                context.domtree.clear();
            }
        }
        module
            .define_function(emission.entry, &mut context)
            .map_err(backend)?;
        let code = context
            .compiled_code()
            .ok_or_else(|| backend("text entry has no machine code"))?;
        let stack = compiled_stack_bytes(&code.buffer)?
            .checked_add(child_stack)
            .ok_or_else(|| backend("text entry stack bound overflows"))?;
        let bytes = u64::from(code.code_info().total_size)
            .checked_add(child_bytes)
            .ok_or_else(|| backend("text entry code size overflows"))?;
        limit(
            "compiled text entry stack bytes",
            stack,
            limits.max_stack_bytes,
        )?;
        limit(
            "compiled text entry code bytes",
            bytes,
            limits.max_code_bytes,
        )?;
        // Resolve private imports against the same table used by the
        // linker. A helper without a hosted implementation can fall back.
        if module.declarations().get_functions().any(|(_, function)| {
            function.linkage == Linkage::Import
                && function.name.as_deref().is_some_and(|name| {
                    name.starts_with("mech_thin_") && !host::has_jit_symbol(name)
                })
        }) {
            return Ok(None);
        }
        module.finalize_definitions().map_err(backend)?;
        let address = module.get_finalized_function(emission.entry);
        let entry = if emission.direct_line {
            JitEntry::Line {
                // SAFETY: a direct emission returns its checked line descriptor.
                entry: unsafe { std::mem::transmute::<*const u8, host::TextEntry>(address) },
                value_slots: emission.value_slots,
                text_slots: emission.text_builders,
            }
        } else {
            JitEntry::Queued {
                // SAFETY: the linear emission queues its line effects in the host context.
                entry: unsafe { std::mem::transmute::<*const u8, host::QueuedTextEntry>(address) },
                workspace: QueuedWorkspace::from(&emission),
            }
        };
        Ok(Some(Self {
            _module: code_owner,
            entry,
            revision: plan.program_revision(),
        }))
    }

    /// Execute a single unrestricted invocation on borrowed, validated text.
    /// A program with multiple line effects returns their text separated by newlines.
    pub fn evaluate(&self, text: &str) -> MResult<String> {
        self.evaluate_captured(text).map(join_captured_lines)
    }

    fn evaluate_captured(&self, text: &str) -> MResult<host::CapturedText> {
        match &self.entry {
            JitEntry::Line {
                entry,
                value_slots,
                text_slots,
            } => host::evaluate_text(*entry, text, *value_slots, *text_slots)
                .map(host::CapturedText::Line)
                .map_err(error),
            JitEntry::Queued { entry, workspace } => workspace.evaluate(text, |context| {
                // SAFETY: the context belongs to this invocation, using the emitted queue ABI.
                unsafe { entry(context) }
            }),
            JitEntry::Word { fast, retry } => {
                // Both functions have the checked read-only byte ABI, and the
                // input String lives until both scans have returned.
                let invoke = |entry: CapturedWordEntry| unsafe { entry(text.as_ptr(), text.len()) };
                let result = invoke(*fast);
                let result = if result.status == 1
                    && let Some(retry) = retry
                {
                    invoke(*retry)
                } else {
                    result
                };
                captured_word_result(result.status, result.word).map(host::CapturedText::Line)
            }
        }
    }

    pub fn run(
        &self,
        runtime: &mut MechRuntime,
        artifact: &ProgramArtifact,
        limits: CanonicalNativeResourceLimits,
    ) -> Result<(), CanonicalNativeResourceRunError> {
        run_text_program(runtime, artifact, limits, self.revision, |text| {
            self.evaluate_captured(text)
        })
    }
}

fn compile_captured_word(
    module: &mut cranelift_jit::JITModule,
    word: &WordProgram<'_>,
    limits: NativeCompileLimits,
) -> Result<JitEntry, NativeCompileError> {
    let (fast, mut stack, mut bytes) = word.define(module, Scan::Fast { read_only: true })?;
    let retry = if word.needs_joined_retry() {
        let (id, retry_stack, retry_bytes) = word.define(module, Scan::JoinedLines)?;
        stack = stack.max(retry_stack);
        bytes = bytes
            .checked_add(retry_bytes)
            .ok_or_else(|| backend("text entry code size overflows"))?;
        Some(id)
    } else {
        None
    };
    limit(
        "compiled text entry stack bytes",
        stack,
        limits.max_stack_bytes,
    )?;
    limit(
        "compiled text entry code bytes",
        bytes,
        limits.max_code_bytes,
    )?;
    module.finalize_definitions().map_err(backend)?;
    let address = |id| {
        // SAFETY: WordProgram verified the projected input and emitted both
        // functions with the checked read-only byte ABI on this target.
        unsafe {
            std::mem::transmute::<*const u8, CapturedWordEntry>(module.get_finalized_function(id))
        }
    };
    Ok(JitEntry::Word {
        fast: address(fast),
        retry: retry.map(address),
    })
}

/// Interprets optimized text control using the same host operations as thin AOT.
pub struct HostedTextInterpreter {
    entry: InterpretedEntry,
    _module: text_vm_module::TextModule,
    revision: ProgramRevision,
}

enum InterpretedEntry {
    Line {
        code: text_vm::Code,
        value_slots: usize,
        text_slots: usize,
    },
    Queued {
        code: text_vm::Code,
        workspace: QueuedWorkspace,
    },
    Word(text_vm::Code),
}

impl HostedTextInterpreter {
    pub fn compile_if_supported(
        artifact: &ProgramArtifact,
        catalog: &FunctionCatalog,
    ) -> Result<Option<Self>, NativeCompileError> {
        if !cfg!(all(target_pointer_width = "64", target_endian = "little")) {
            return Ok(None);
        }
        let limits = NativeProgramLimitMode::NoLimits.compilation();
        let Some(TextPlan { plan, input, result, histogram }) =
            select_text_plan(artifact, catalog, limits)
        else {
            return Ok(None);
        };
        if plan.blocks().iter().any(|block| {
            matches!(
                block.action(),
                NativeIterationAction::RecursiveScalar { .. }
            )
        }) {
            return Ok(None);
        }
        host_supported()?;
        let flags = super::super::compiler::PROGRAM_CODEGEN_FLAGS;
        let mut brief = flags.to_vec();
        brief.push(("opt_level", "none"));
        let mut module = text_vm_module::TextModule::new(host_control_isa(&brief)?);
        super::super::compiler::preflight(&plan, &module, limits)?;
        let mut context = module.make_context();
        if let Some(steps) = histogram {
            let emission = define_histogram(&mut module, &mut context, &steps)?;
            let Some(code) = prepare_text_bytecode(&mut context, &module)? else {
                return Ok(None);
            };
            return Ok(Some(Self {
                entry: InterpretedEntry::Queued {
                    code,
                    workspace: QueuedWorkspace::from(&emission),
                },
                _module: module,
                revision: plan.program_revision(),
            }));
        }
        if WordProgram::supports_abi(&module)
            && let Some(steps) = captured_word_steps(&plan)
            && let Some(word) = WordProgram::derive(&steps)
        {
            // The joined scan uses scalar instructions and validates all
            // line endings in one pass. The JIT also has a vectorized entry
            // for the common single-line case.
            let scan = if word.needs_joined_retry() {
                Scan::JoinedLines
            } else {
                Scan::Fast { read_only: true }
            };
            if word.emit(&mut module, &mut context, scan).is_ok()
                && let Some(code) = prepare_text_bytecode(&mut context, &module)?
            {
                return Ok(Some(Self {
                    entry: InterpretedEntry::Word(code),
                    _module: module,
                    revision: plan.program_revision(),
                }));
            }
            context = module.make_context();
        }
        let recursive_entries = vec![None; plan.blocks().len()];
        let Ok(emission) = emit::define(
            &mut module,
            &mut context,
            emit::Program::Control {
                plan: &plan,
                input,
                result,
                max_stack_bytes: limits.max_stack_bytes,
                recursive_entries: &recursive_entries,
            },
            None,
        ) else {
            return Ok(None);
        };
        let Some(code) = prepare_text_bytecode(&mut context, &module)? else {
            return Ok(None);
        };
        let entry = if emission.direct_line {
            InterpretedEntry::Line {
                code,
                value_slots: emission.value_slots,
                text_slots: emission.text_builders,
            }
        } else {
            InterpretedEntry::Queued {
                code,
                workspace: QueuedWorkspace::from(&emission),
            }
        };
        Ok(Some(Self {
            entry,
            _module: module,
            revision: plan.program_revision(),
        }))
    }

    pub fn evaluate(&self, text: &str) -> MResult<String> {
        self.evaluate_captured(text).map(join_captured_lines)
    }

    fn evaluate_captured(&self, text: &str) -> MResult<host::CapturedText> {
        match &self.entry {
            InterpretedEntry::Line {
                code,
                value_slots,
                text_slots,
            } => {
                // SAFETY: the host has allocated the entry buffers and the verified
                // control lowering uses the matching invocation layout.
                host::evaluate_text_with(
                    text,
                    *value_slots,
                    *text_slots,
                    |context, result| unsafe {
                        code.invoke([context as u64, result as u64])[0] as i32
                    },
                )
                .map(host::CapturedText::Line)
                .map_err(error)
            }
            InterpretedEntry::Queued { code, workspace } => workspace.evaluate(text, |context| {
                // SAFETY: the invocation owns the buffers for the verified one-argument entry.
                unsafe { code.invoke([context as u64, 0])[0] as i32 }
            }),
            InterpretedEntry::Word(code) => {
                // SAFETY: this verified entry reads the borrowed string and
                // its own constants and writes only to its local stack.
                let [status, word] =
                    unsafe { code.invoke([text.as_ptr() as u64, text.len() as u64]) };
                captured_word_result(status, word).map(host::CapturedText::Line)
            }
        }
    }

    pub fn run(
        &self,
        runtime: &mut MechRuntime,
        artifact: &ProgramArtifact,
        limits: CanonicalNativeResourceLimits,
    ) -> Result<(), CanonicalNativeResourceRunError> {
        run_text_program(runtime, artifact, limits, self.revision, |text| {
            self.evaluate_captured(text)
        })
    }
}

fn prepare_text_bytecode(
    context: &mut cranelift_codegen::Context,
    module: &text_vm_module::TextModule,
) -> Result<Option<text_vm::Code>, NativeCompileError> {
    simplify_text_control(context, module.isa(), true)?;
    context.verify(module.isa()).map_err(backend)?;
    let mut control = cranelift_codegen::control::ControlPlane::default();
    context
        .optimize(module.isa(), &mut control)
        .map_err(backend)?;
    if let Ok(code) = text_vm::Code::lower(&context.func, module) {
        return Ok(Some(code));
    }
    // Some operations need the optimizer to rewrite them into the
    // interpreter's instruction set.
    let isa = host_control_isa(super::super::compiler::PROGRAM_CODEGEN_FLAGS)?;
    context
        .optimize(isa.as_ref(), &mut control)
        .map_err(backend)?;
    Ok(text_vm::Code::lower(&context.func, module).ok())
}

fn define_histogram(
    module: &mut dyn Module,
    context: &mut cranelift_codegen::Context,
    steps: &[Step],
) -> Result<emit::Emission, NativeCompileError> {
    emit::define(
        module,
        context,
        emit::Program::Linear { steps, inline_histogram: true },
        None,
    )
}

fn captured_histogram_steps(plan: &NativeProgramArtifactPlan) -> Option<Vec<Step>> {
    use NativeCollectionPrimitive as P;

    if !plan.blocks().iter().any(|block| {
        matches!(block.action(), NativeIterationAction::LibraryCall { template, .. }
            if template.primitive() == P::OptionalU64Conversion)
    }) {
        return None;
    }
    // Every ordinary output must be a checked word consumed by an effect's
    // decimal conversion. The entry still evaluates each word in source order.
    if plan.outputs().iter().any(|output| {
        output.ty().scalar_kind() != Some(NativeScalarKind::U64)
            || !plan.effects().iter().any(|effect| {
                decimal_output_input(plan, effect.value()) == Some(output.value())
            })
    }) {
        return None;
    }
    let mut steps = lower::derive(plan).ok()?;
    optimize::linear(&mut steps);
    steps
        .iter()
        .any(|step| matches!(step, Step::DecimalHistogram { .. }))
        .then_some(steps)
}

fn decimal_output_input(
    plan: &NativeProgramArtifactPlan,
    result: NativeMatchValue,
) -> Option<NativeMatchValue> {
    plan.blocks().iter().find_map(|block| match block.action() {
        NativeIterationAction::LibraryCall {
            template,
            operands,
            output,
        } if *output == result
            && template.primitive() == NativeCollectionPrimitive::ScalarTextConversion =>
        {
            let [word] = operands.as_ref() else {
                return None;
            };
            Some(*word)
        }
        _ => None,
    })
}

fn join_captured_lines(output: host::CapturedText) -> String {
    match output {
        host::CapturedText::Line(line) => line,
        host::CapturedText::Lines(lines) => lines.join("\n"),
    }
}

fn captured_word_steps(plan: &NativeProgramArtifactPlan) -> Option<Vec<Step>> {
    use NativeCollectionPrimitive as P;

    let [effect] = plan.effects() else {
        return None;
    };
    let decimal_input = decimal_output_input(plan, effect.value());
    // The word entry checks the value it converts to decimal. Any other
    // ordinary result needs the more general control entry's checks.
    if plan
        .outputs()
        .iter()
        .any(|output| Some(output.value()) != decimal_input)
    {
        return None;
    }
    if !plan.blocks().iter().any(|block| {
        matches!(block.action(), NativeIterationAction::LibraryCall { template, .. }
            if matches!(template.primitive(), P::JoinedFirstPosition | P::TextJoin | P::TextJoinLines))
    }) {
        return None;
    }
    let mut steps = lower::derive(plan).ok()?;
    optimize::linear(&mut steps);
    Some(steps)
}

fn captured_word_result(status: u64, word: u64) -> MResult<String> {
    match status {
        0 => Ok(word.to_string()),
        2 => Err(error("arithmetic overflow")),
        5 => Err(error("joined text is too large")),
        6 => Err(error("map lookup did not find a key")),
        _ => Err(error("thin native entry failed")),
    }
}

fn simplify_text_control(
    context: &mut cranelift_codegen::Context,
    isa: &dyn cranelift_codegen::isa::TargetIsa,
    merge_forward: bool,
) -> Result<(), NativeCompileError> {
    if cfg_cleanup::empty_jumps::forward(&mut context.func) != 0 {
        context.flowgraph();
        context.eliminate_unreachable_code(isa).map_err(backend)?;
    }
    let merged = if merge_forward {
        cfg_cleanup::linear_blocks::merge_forward(&mut context.func)
    } else {
        cfg_cleanup::linear_blocks::merge(&mut context.func)
    };
    if merged != 0 {
        context.cfg.clear();
        context.domtree.clear();
    }
    Ok(())
}

fn run_text_program(
    runtime: &mut MechRuntime,
    artifact: &ProgramArtifact,
    limits: CanonicalNativeResourceLimits,
    revision: ProgramRevision,
    evaluate: impl FnOnce(&str) -> MResult<host::CapturedText>,
) -> Result<(), CanonicalNativeResourceRunError> {
    let unrestricted = super::HostedGridJit::supports_limits(&runtime.config().limits);
    let schemas = std::sync::Arc::new(artifact.schemas().clone());
    runtime.with_canonical_native_resources_phased(
        artifact,
        limits,
        |admission| {
            if !unrestricted || admission.program_revision() != revision {
                return Err(error(
                    "text entry requires its original artifact and unrestricted execution",
                ));
            }
            Ok(admission.invocation())
        },
        |invocation, turn| {
            let [input] = turn.observations() else {
                return Err(error("text entry requires one authorized input"));
            };
            let ValueData::String(text) = input.data() else {
                return Err(error("text entry requires String input"));
            };
            if turn.invocation() != invocation {
                return Err(error("text entry turn changed during input capture"));
            }
            let effects = turn.plan().effects();
            let validator = SnapshotValidationContext::with_shared_schemas(&schemas);
            let payload = |output: String, schema| {
                ValueDraft {
                    schema,
                    shape_values: Box::new([]),
                    data: ValueDataDraft::String(output.into()),
                }
                .finalize(&validator)
                .map_err(|reason| error(format!("invalid text entry output {reason:?}")))
            };
            let effects: Box<[mech_core::Value]> = match (evaluate(text)?, effects) {
                (host::CapturedText::Line(output), [effect]) => {
                    Box::new([payload(output, effect.schema())?])
                }
                (host::CapturedText::Lines(outputs), effects) if outputs.len() == effects.len() => {
                    outputs
                        .into_vec()
                        .into_iter()
                        .zip(effects)
                        .map(|(output, effect)| payload(output, effect.schema()))
                        .collect::<MResult<_>>()?
                }
                _ => return Err(error("text entry returned a different set of authorized outputs")),
            };
            Ok(CanonicalNativeResourceCompletion { result: (), effects })
        },
    )
}

struct TextPlan {
    plan: NativeProgramArtifactPlan,
    input: NativeMatchValue,
    result: Option<NativeMatchValue>,
    histogram: Option<Vec<Step>>,
}

fn select_text_plan(
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    limits: NativeCompileLimits,
) -> Option<TextPlan> {
    if !matches!(artifact.requirements().len(), 0 | 2) {
        return None;
    }
    // The lowerer validates current-visit proofs after all of its changes.
    let Ok(plan) = lower_native_program_artifact_with_definition_table_limit(
        artifact,
        catalog,
        limits.max_definition_table_bytes,
    ) else {
        return None;
    };
    let (input, result, histogram) = if artifact.requirements().is_empty() {
        let ([input], [output], [], []) = (
            plan.inputs(),
            plan.outputs(),
            plan.observations(),
            plan.effects(),
        ) else {
            return None;
        };
        if [input.ty(), output.ty()].into_iter().any(|ty| {
            ty.definition().body() != &mech_core::SchemaBody::String
                || !ty.definition().dimension_parameters().is_empty()
        }) {
            return None;
        }
        (input.value(), Some(output.value()), None)
    } else {
        let Ok(input) = lower::stdin_observation(&plan) else {
            return None;
        };
        (input, None, captured_histogram_steps(&plan))
    };

    Some(TextPlan { plan, input, result, histogram })
}

fn error(reason: impl Into<String>) -> MechError {
    MechError::new(
        NativeResourceBindingError {
            reason: reason.into(),
        },
        None,
    )
}
