//! Compile the same checked numeric plan under an explicit entry contract.
use super::super::checked_entry::resources::ResourceModule;
use super::super::profile_inputs::SelectedProfiles;
use super::super::{
    arrays::ArrayImports,
    checked_region_discovery, checked_traversals,
    compile_jobs::{Pool, Ticket},
    function_unit::{DefinedFunction, MachineFunction, ReadyFunction},
    phase_bodies::{PhaseBodies, define_body, define_prepared_body, prepare_body},
    phase_layout,
};
use super::*;
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use crate::native_artifact::codegen::route_work::RouteWorkCollector;
use crate::native_artifact::{
    codegen::{common::unsigned_guard_facts, control::CfgCleanup, options::OptimizationPass},
    program::{
        codegen::{numeric_compact, wide_equal},
        prepare::{readonly_numeric::Proof, tail::Region},
    },
};
use cfg_cleanup::composed_reads::{Admission, Capture, DenseTables, Literal, View};
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::{
    Context,
    ir::{self, Signature},
    isa::TargetIsa,
};
use std::sync::mpsc;
#[path = "phase_histogram.rs"]
mod bounded_histogram;
#[path = "gap_proof.rs"]
mod gap_proof;

pub(super) struct Composed {
    pub function: FuncId,
    pub admission: Admission,
    pub summary: serde_json::Value,
}

#[derive(Clone, Copy)]
pub(super) enum Histogram {
    Bytes(cfg_cleanup::bounded_byte_histogram::Admission),
    Packed(cfg_cleanup::grouped_histogram::Admission),
}

pub(super) struct Compiled {
    pub function: FuncId,
    pub complete_columns: Option<crate::native_artifact::program::prepare::numeric_phase::complete_columns::CompleteColumns>,
    pub stencil_seeds: Option<numeric_compact::StencilSeeds>,
    pub copies_seed_group: bool,
    pub heap_independent: bool,
    pub summary: serde_json::Value,
    pub code: Vec<u8>,
    pub inline_body: Option<std::sync::Arc<ir::Function>>,
    pub composed: Option<Composed>,
    pub packed_input: Option<Vec<usize>>,
    pub entry_spans: Vec<cfg_cleanup::admitted_spans::Admission>,
    pub entry_halfwords: Vec<usize>,
    pub guarded_lengths: Vec<(usize, u64)>,
    pub histogram: Option<Histogram>,
    pub seeded: Option<cfg_cleanup::grouped_histogram::seeded::Seeded>,
}
type FinishReport = Box<
    dyn FnOnce(
        &cranelift_codegen::CompiledCode,
        &[(usize, u64, bool)],
    ) -> Result<serde_json::Value, NativeCompileError>,
>;

struct BuiltPhaseIr {
    context: Context,
    report: numeric_compact::Report,
    production: bool,
    production_sites: Option<std::sync::Arc<super::super::checked_entry::provenance::LoopSites>>,
    accesses: Vec<super::super::checked_entry::resources::PhaseAccess>,
    histogram_calls: Vec<super::super::checked_entry::resources::HistogramCall>,
    gap_sort: Option<super::super::checked_entry::resources::GapSortCall>,
}

impl BuiltPhaseIr {
    fn into_ready(mut self, function: FuncId) -> (ReadyFunction, numeric_compact::Report) {
        let packet = if self.production {
            super::super::checked_entry::resources::PhasePacket::capture(&mut self.context)
        } else {
            None
        };
        let ready = ReadyFunction::new(function, self.context)
            .with_loops(std::mem::take(&mut self.report.loop_anchors))
            .with_phase_packet(packet)
            .with_histogram_calls(self.histogram_calls)
            .with_gap_sort(self.gap_sort)
            .with_phase_accesses(self.accesses);
        let vector = self.report.stencil_seeds.is_some_and(|plan| plan.borrowed_vector);
        let ready = if vector || self.report.complete_columns.is_some() || self.report.copies_seed_group {
            ready.with_phase_output(vector)
        } else {
            ready
        };
        (ready, self.report)
    }
}

pub(super) struct Prepared {
    ready: ReadyFunction,
    details: Details,
    #[cfg(test)]
    snapshot_alive: Option<mpsc::Sender<()>>,
}
struct Details {
    complete_columns: Option<crate::native_artifact::program::prepare::numeric_phase::complete_columns::CompleteColumns>,
    stencil_seeds: Option<numeric_compact::StencilSeeds>,
    copies_seed_group: bool,
    entry_bounds: Vec<(usize, u64, bool)>,
    entry_spans: Vec<cfg_cleanup::admitted_spans::Admission>,
    entry_halfwords: Vec<usize>,
    guarded_lengths: Vec<(usize, u64)>,
    histogram: Option<Histogram>,
    seeded: Option<cfg_cleanup::grouped_histogram::seeded::Seeded>,
    finish_report: FinishReport,
    composed: Option<Composed>,
    packed_input: Option<Vec<usize>>,
    vcode_path: Option<std::path::PathBuf>,
}
pub(super) struct Pending {
    ticket: Ticket<MachineFunction>,
    details: Details,
}
pub(super) enum General {
    Ready(Prepared),
    Deferred(DeferredGeneral),
}
pub(super) struct DeferredGeneral {
    function: FuncId,
    built: BuiltPhaseIr,
    controls: CompilationControls,
    private: bool,
    input: SummaryInput,
}
pub(super) struct GeneralPending {
    job: GeneralJob,
    prepared_ir: Option<mpsc::Receiver<PreparedIr>>,
}
struct PreparedIr {
    function: ir::Function,
    #[cfg(test)]
    _alive: Option<mpsc::Sender<()>>,
}
enum GeneralJob {
    Ready(Pending),
    Deferred {
        ticket: Ticket<DeferredMachine>,
        input: SummaryInput,
    },
}
struct DeferredMachine {
    machine: MachineFunction,
    facts: numeric_compact::Report,
    cleanup: PhaseCleanup,
}

pub(super) struct VectorCompilation(VectorJob);

enum VectorJob {
    Equivalent { function: FuncId, details: Details },
    Pending(Pending),
}

impl General {
    pub(super) fn function(&self) -> FuncId {
        match self {
            Self::Ready(ready) => ready.ready.function(),
            Self::Deferred(ready) => ready.function,
        }
    }

    pub(super) fn entry_bounds(&self) -> &[(usize, u64, bool)] {
        match self {
            Self::Ready(ready) => ready.entry_bounds(),
            Self::Deferred(ready) => &ready.input.entry_bounds,
        }
    }

    pub(super) fn define<M: ResourceModule>(
        self,
        module: &mut M,
        bodies: Option<&mut PhaseBodies>,
    ) -> Result<Compiled, NativeCompileError> {
        match self {
            Self::Ready(ready) => ready.define(module, bodies),
            Self::Deferred(ready) => ready.optimize(module.isa())?.define(module, bodies),
        }
    }

    pub(super) fn start(
        self,
        pool: &Pool,
        compare_vector_ir: bool,
    ) -> Result<GeneralPending, NativeCompileError> {
        let (sender, prepared_ir) = if compare_vector_ir {
            let (sender, receiver) = mpsc::channel();
            (Some(sender), Some(receiver))
        } else {
            (None, None)
        };
        let job = match self {
            Self::Ready(ready) => {
                if let Some(sender) = sender
                    && let Some(function) = ready.ready.comparison_ir()
                {
                    let _ = sender.send(PreparedIr {
                        function: function.clone(),
                        #[cfg(test)]
                        _alive: ready.snapshot_alive.clone(),
                    });
                }
                GeneralJob::Ready(ready.start(pool)?)
            }
            Self::Deferred(ready) => {
                let DeferredGeneral {
                    function,
                    mut built,
                    controls,
                    private,
                    input,
                } = ready;
                let symbol = input.symbol.clone();
                let input_words = input.input_words;
                let output_words = input.output_words;
                let checked = pool.checked;
                let ticket = pool.submit_work(move |isa| {
                    let mut cleanup = optimize_phase(
                        &mut built,
                        &controls,
                        isa,
                        &symbol,
                        input_words,
                        output_words,
                        None,
                        private,
                        None,
                        true,
                    )?;
                    prepare_body(controls.inputs(), isa, &mut built.context)?;
                    // Supply the optional comparison before machine lowering.
                    if let Some(sender) = sender {
                        let _ = sender.send(PreparedIr {
                            function: built.context.func.clone(),
                            #[cfg(test)]
                            _alive: None,
                        });
                    }
                    cleanup.append_previous = None;
                    let (ready, facts) = built.into_ready(function);
                    let machine = ready.compile(isa, checked)?;
                    Ok(DeferredMachine {
                        machine,
                        facts,
                        cleanup,
                    })
                })?;
                GeneralJob::Deferred { ticket, input }
            }
        };
        Ok(GeneralPending { job, prepared_ir })
    }
}

impl DeferredGeneral {
    fn optimize(mut self, isa: &dyn TargetIsa) -> Result<Prepared, NativeCompileError> {
        let cleanup = optimize_phase(
            &mut self.built,
            &self.controls,
            isa,
            &self.input.symbol,
            self.input.input_words,
            self.input.output_words,
            None,
            self.private,
            None,
            true,
        )?;
        prepare_body(self.controls.inputs(), isa, &mut self.built.context)?;
        let (ready, facts) = self.built.into_ready(self.function);
        Ok(Prepared {
            ready,
            details: finish_details(
                facts,
                cleanup,
                self.input,
                Vec::new(),
                None,
                None,
                None,
                None,
            ),
            #[cfg(test)]
            snapshot_alive: None,
        })
    }
}

impl GeneralPending {
    pub(super) fn start_vector(
        &mut self,
        vector: Prepared,
        pool: &Pool,
    ) -> Result<VectorCompilation, NativeCompileError> {
        // Compare the whole prepared function under the same ISA and control plane.
        if let Some(vector_ir) = vector.ready.comparison_ir()
            && let Some(receiver) = self.prepared_ir.take()
            && receiver
                .recv()
                .is_ok_and(|general| &general.function == vector_ir)
        {
            let Prepared { ready, details, .. } = vector;
            let function = ready.function();
            drop(ready);
            return Ok(VectorCompilation(VectorJob::Equivalent {
                function,
                details,
            }));
        }
        vector
            .start(pool)
            .map(|pending| VectorCompilation(VectorJob::Pending(pending)))
    }

    pub(super) fn finish<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<(Compiled, DefinedFunction), NativeCompileError> {
        match self.job {
            GeneralJob::Ready(pending) => pending.finish_with_definition(module),
            GeneralJob::Deferred { ticket, input } => {
                let DeferredMachine {
                    machine,
                    facts,
                    cleanup,
                } = ticket.wait()?;
                let details =
                    finish_details(facts, cleanup, input, Vec::new(), None, None, None, None);
                let definition = machine.publish(module)?;
                Ok((
                    details.finish(definition.function(), &definition)?,
                    definition,
                ))
            }
        }
    }
}

impl VectorCompilation {
    pub(super) fn finish<M: ResourceModule>(
        self,
        module: &mut M,
        general: &DefinedFunction,
    ) -> Result<Compiled, NativeCompileError> {
        match self.0 {
            VectorJob::Equivalent { function, details } => {
                // The replayed vector declaration retains its own guards and report.
                // Its identical body will never be selected or defined.
                let compiled = details.finish(function, general)?;
                eprintln!("compact vector code reused: {}", compiled.summary["symbol"]);
                Ok(compiled)
            }
            VectorJob::Pending(pending) => pending.finish(module),
        }
    }
}

impl Prepared {
    pub(super) fn entry_bounds(&self) -> &[(usize, u64, bool)] {
        &self.details.entry_bounds
    }

    pub(super) fn has_dense_composition(&self) -> bool {
        self.details
            .composed
            .as_ref()
            .is_some_and(|body| body.admission.immutable_code_bytes.is_some())
    }

    pub(super) fn into_composition(self) -> Option<Composed> {
        self.details.composed
    }

    pub(super) fn define<M: ResourceModule>(
        self,
        module: &mut M,
        bodies: Option<&mut PhaseBodies>,
    ) -> Result<Compiled, NativeCompileError> {
        let symbol = module
            .declarations()
            .get_function_decl(self.ready.function())
            .name
            .clone()
            .ok_or_else(|| backend("compact numeric phase lacks a symbol"))?;
        let (definition, target) = define_prepared_body(module, self.ready, &symbol, bodies)?;
        let mut compiled = self.details.finish(definition.function(), &definition)?;
        compiled.summary["symbol"] = serde_json::json!(target);
        Ok(compiled)
    }

    pub(super) fn start(self, pool: &Pool) -> Result<Pending, NativeCompileError> {
        Ok(Pending {
            ticket: pool.submit(self.ready)?,
            details: self.details,
        })
    }
}

impl Pending {
    pub(super) fn finish<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<Compiled, NativeCompileError> {
        self.finish_with_definition(module)
            .map(|(compiled, _)| compiled)
    }

    fn finish_with_definition<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<(Compiled, DefinedFunction), NativeCompileError> {
        let definition = self.ticket.wait()?.publish(module)?;
        Ok((
            self.details.finish(definition.function(), &definition)?,
            definition,
        ))
    }
}

impl Details {
    fn finish(
        self,
        function: FuncId,
        definition: &DefinedFunction,
    ) -> Result<Compiled, NativeCompileError> {
        let compiled = definition
            .code()
            .ok_or_else(|| backend("compact numeric phase lacks code"))?;
        if let Some(path) = self.vcode_path {
            let text = compiled
                .vcode
                .as_ref()
                .ok_or_else(|| backend("phase VCode diagnostic was not emitted"))?;
            std::fs::write(path, text).map_err(backend)?;
        }
        let mut summary = (self.finish_report)(compiled, &self.entry_bounds)?;
        if let Some(words) = &self.packed_input {
            summary["input_words"] = serde_json::json!(words.len());
            summary["packed_input_words"] = serde_json::json!(words);
        }
        Ok(Compiled {
            function,
            complete_columns: self.complete_columns,
            stencil_seeds: self.stencil_seeds,
            copies_seed_group: self.copies_seed_group,
            heap_independent: definition.phase_output.heap_independent,
            summary,
            code: compiled.buffer.data().to_vec(),
            inline_body: definition.phase_output.inline_body.clone(),
            composed: self.composed,
            packed_input: self.packed_input,
            entry_spans: self.entry_spans,
            entry_halfwords: self.entry_halfwords,
            guarded_lengths: self.guarded_lengths,
            histogram: self.histogram,
            seeded: self.seeded,
        })
    }
}

pub(super) fn define<M: ResourceModule>(
    module: &mut M,
    compiler_inputs: &CompilationInputs,
    selected_profiles: &SelectedProfiles,
    route_work: Option<&RouteWorkCollector>,
    prepared: &PreparedNativeProgram,
    id: usize,
    observe: bool,
    input_words: usize,
    output_words: usize,
    fixed_count: usize,
    selected_output: Option<&BTreeSet<usize>>,
    pack_input: bool,
    vectors: Option<&VectorContract>,
    private: Option<&PrivatePhase>,
    no_growth: Option<&NoGrowth>,
    literal_views: &BTreeMap<usize, Literal>,
    dense_tables: &mut DenseTables,
    mut bodies: Option<&mut PhaseBodies>,
    suffix: &str,
) -> Result<Compiled, NativeCompileError> {
    prepare(
        module,
        compiler_inputs,
        selected_profiles,
        route_work,
        prepared,
        id,
        observe,
        input_words,
        output_words,
        fixed_count,
        selected_output,
        pack_input,
        vectors,
        private,
        no_growth,
        literal_views,
        dense_tables,
        bodies.as_deref_mut(),
        suffix,
    )?
    .define(module, bodies)
}

pub(super) fn prepare<M: ResourceModule>(
    module: &mut M,
    compiler_inputs: &CompilationInputs,
    selected_profiles: &SelectedProfiles,
    route_work: Option<&RouteWorkCollector>,
    prepared: &PreparedNativeProgram,
    id: usize,
    observe: bool,
    input_words: usize,
    output_words: usize,
    fixed_count: usize,
    selected_output: Option<&BTreeSet<usize>>,
    pack_input: bool,
    vectors: Option<&VectorContract>,
    private: Option<&PrivatePhase>,
    no_growth: Option<&NoGrowth>,
    literal_views: &BTreeMap<usize, Literal>,
    dense_tables: &mut DenseTables,
    bodies: Option<&mut PhaseBodies>,
    suffix: &str,
) -> Result<Prepared, NativeCompileError> {
    match prepare_impl(
        module,
        compiler_inputs,
        selected_profiles,
        route_work,
        prepared,
        id,
        observe,
        input_words,
        output_words,
        fixed_count,
        selected_output,
        pack_input,
        vectors,
        private,
        no_growth,
        literal_views,
        dense_tables,
        bodies,
        suffix,
        false,
    )? {
        General::Ready(ready) => Ok(ready),
        General::Deferred(_) => unreachable!("serial preparation cannot defer cleanup"),
    }
}

pub(super) fn prepare_general<M: ResourceModule>(
    module: &mut M,
    compiler_inputs: &CompilationInputs,
    selected_profiles: &SelectedProfiles,
    route_work: Option<&RouteWorkCollector>,
    prepared: &PreparedNativeProgram,
    id: usize,
    observe: bool,
    input_words: usize,
    output_words: usize,
    fixed_count: usize,
    selected_output: Option<&BTreeSet<usize>>,
    pack_input: bool,
    vectors: Option<&VectorContract>,
    private: Option<&PrivatePhase>,
    no_growth: Option<&NoGrowth>,
    literal_views: &BTreeMap<usize, Literal>,
    dense_tables: &mut DenseTables,
    bodies: Option<&mut PhaseBodies>,
    suffix: &str,
    defer: bool,
) -> Result<General, NativeCompileError> {
    prepare_impl(
        module,
        compiler_inputs,
        selected_profiles,
        route_work,
        prepared,
        id,
        observe,
        input_words,
        output_words,
        fixed_count,
        selected_output,
        pack_input,
        vectors,
        private,
        no_growth,
        literal_views,
        dense_tables,
        bodies,
        suffix,
        defer,
    )
}

fn select_phase_choices(
    compiler_inputs: &CompilationInputs,
    function: &mut cranelift_codegen::ir::Function,
) -> usize {
    let limits = compiler_inputs
        .var("MECH_COMPACT_PHASE_SELECT_LIMITS")
        .ok()
        .and_then(|value| {
            let (instructions, selects) = value.split_once(':')?;
            Some((
                instructions.parse::<usize>().ok()?,
                selects.parse::<usize>().ok()?,
            ))
        });
    match limits {
        Some((instructions, selects)) => {
            crate::native_artifact::codegen::common::scalar_selects::optimize_with_limits(
                function,
                instructions,
                selects,
            )
        }
        None => crate::native_artifact::codegen::common::scalar_selects::optimize(function),
    }
}

fn phase_selected(compiler_inputs: &CompilationInputs, option: &str, symbol: &str) -> bool {
    compiler_inputs.var(option).is_ok_and(|targets| {
        targets
            .split(';')
            .any(|target| target == "all" || target == symbol)
    })
}

enum ComparedReads<'a> {
    Bytes(&'a [cfg_cleanup::compared_bytes::BoundedRead]),
    Words(&'a [wide_equal::AdmittedWordMismatch], bool),
}

fn reuse_phase_compared_reads(
    compiler_inputs: &CompilationInputs,
    context: &mut Context,
    proof: &Proof,
    region: &Region,
    private: &PrivatePhase,
    input_words: usize,
    source: ComparedReads<'_>,
) -> Result<(usize, usize), NativeCompileError> {
    let Some(loads) = phase_storage::input_word_loads(&context.func, input_words) else {
        return Ok((0, 0));
    };
    // Only current fixed immutable byte views from this sealed caller
    // qualify. Later defaults remain unless a current source read has
    // already proved their exact logical bounds.
    let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
    let views = private
        .immutable_fixed_arrays(proof)
        .into_iter()
        .filter(|&array| proof.arrays[array].width == 1)
        .filter_map(|array| {
            Some((
                array,
                (
                    packet.iter().position(|&word| word == proof.view(array))?,
                    packet
                        .iter()
                        .position(|&word| word == proof.view(array) + 1)?,
                ),
            ))
        })
        .collect::<BTreeMap<_, _>>();
    let pointers = loads
        .iter()
        .filter_map(|(&value, &(_, word))| {
            views
                .values()
                .any(|&(pointer, _)| pointer == word)
                .then_some(value)
        })
        .collect();
    let current_views = views
        .into_iter()
        .filter_map(|(array, (pointer, length))| {
            let word = |at| {
                loads
                    .iter()
                    .find_map(|(&value, &(_, word))| (word == at).then_some(value))
            };
            Some((array, (word(pointer)?, word(length)?)))
        })
        .collect();
    Ok(match source {
        ComparedReads::Bytes(bounded_reads) => (
            cfg_cleanup::compared_bytes::fold(
                compiler_inputs,
                context,
                &pointers,
                bounded_reads,
                &current_views,
            ),
            0,
        ),
        ComparedReads::Words(witnesses, reverse) => cfg_cleanup::compared_bytes::fold_word_order(
            compiler_inputs,
            context,
            witnesses,
            &current_views,
            reverse,
        ),
    })
}

/// These admitted paths advance the original recurrence. A grouped prefix
/// that transfers its advanced cursors into a scalar tail shares the tail's
/// source budget.
fn selected_memory_variant(
    context: &mut Context,
    report: &mut numeric_compact::Report,
    accesses: &mut Vec<super::super::checked_entry::resources::PhaseAccess>,
    source_header: usize,
    header: cranelift_codegen::ir::Block,
    latch: cranelift_codegen::ir::Inst,
    segment: bool,
    instructions: impl IntoIterator<Item = cranelift_codegen::ir::Inst>,
) -> Result<(), NativeCompileError> {
    let site = u32::try_from(source_header).map_err(backend)?;
    let source = report.loop_anchors.iter().find(|anchor| anchor.header == report.machine_header)
        .map(|anchor| anchor.source)
        .ok_or_else(|| backend("selected memory loop lacks its source scope"))?;
    for (lane, instruction) in instructions.into_iter().enumerate() {
        let access = super::super::checked_entry::resources::PhaseAccessAnchor::grouped(
            &context.func, site, Some(source), lane, instruction,
        )?;
        accesses.push(access.observe(context));
    }
    context.observe_pruning(latch);
    report.loop_anchors.push(super::super::checked_entry::resources::LoopAnchor {
        source, header, latch, segment, fixed_visits: None,
    });
    Ok(())
}

fn general_ir_observed(compiler_inputs: &CompilationInputs) -> bool {
    [
        "MECH_COMPACT_PHASE_CONTROLLER_WINDOWS",
        "MECH_INSPECT_PHASE_CLIF",
        "MECH_INSPECT_PHASE_VCODE",
        "MECH_COMPACT_FAILURE_DIR",
    ]
    .iter()
    .any(|name| compiler_inputs.var_os(name).is_some())
}

pub(super) fn refused_general_ssa_unobserved(compiler_inputs: &CompilationInputs) -> bool {
    !general_ir_observed(compiler_inputs)
        && [
            "MECH_TRAVERSAL_FLOOR_DIAGNOSTIC",
            "MECH_COMPACT_SHARE_NUMERIC_ERROR_TAILS",
        ]
        .iter()
        .all(|name| compiler_inputs.var_os(name).is_none())
}

fn phase_signature<M: Module>(module: &M) -> Signature {
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 3];
    signature.returns = vec![AbiParam::new(types::I64); 2];
    signature
}

fn declare_phase<M: Module>(
    module: &mut M,
    symbol: &str,
    signature: &Signature,
) -> Result<FuncId, NativeCompileError> {
    let function = module
        .declare_function(symbol, Linkage::Local, signature)
        .map_err(backend)?;
    eprintln!("compact-stage: numeric phase {symbol}");
    Ok(function)
}

pub(super) fn declare_refused_general<M: Module>(
    compiler_inputs: &CompilationInputs,
    module: &mut M,
    header: usize,
) -> Result<FuncId, NativeCompileError> {
    let signature = phase_signature(module);
    // The retained vector and the root still use the original module IDs.
    // Reserve the same imports and local declaration as phase_ir.
    ArrayImports::declare(compiler_inputs, module, false)?;
    let symbol = format!("mech_compact_numeric_{header}");
    let function = declare_phase(module, &symbol, &signature)?;
    eprintln!("compact-stage: skipped general numeric SSA {symbol}");
    Ok(function)
}

fn entry_bounds(proof: &Proof, bounds: &[(usize, u64)]) -> Vec<(usize, u64, bool)> {
    bounds
        .iter()
        .map(|&(array, minimum)| (array, minimum, proof.arrays[array].appends))
        .collect()
}

pub(super) fn refused_general_bounds(
    code: CodePlan<'_>,
    region: &Region,
    private: &PrivatePhase,
) -> Option<Vec<(usize, u64, bool)>> {
    let proof = region.numeric.as_ref()?;
    let bounds = numeric_compact::private_checked_child_bounds(code, region, private)?;
    Some(entry_bounds(proof, &bounds))
}

fn prepare_impl<M: ResourceModule>(
    module: &mut M,
    compiler_inputs: &CompilationInputs,
    selected_profiles: &SelectedProfiles,
    route_work: Option<&RouteWorkCollector>,
    prepared: &PreparedNativeProgram,
    id: usize,
    observe: bool,
    input_words: usize,
    output_words: usize,
    fixed_count: usize,
    selected_output: Option<&BTreeSet<usize>>,
    pack_input: bool,
    vectors: Option<&VectorContract>,
    private: Option<&PrivatePhase>,
    no_growth: Option<&NoGrowth>,
    literal_views: &BTreeMap<usize, Literal>,
    dense_tables: &mut DenseTables,
    mut bodies: Option<&mut PhaseBodies>,
    suffix: &str,
    defer_general: bool,
) -> Result<General, NativeCompileError> {
    let code = CodePlan::Program(prepared);
    let closed = &prepared.metadata().closed_tails;
    let region = &closed.regions[id];
    let header = region.tail.header() as usize;
    let proof = region
        .numeric
        .as_ref()
        .ok_or_else(|| backend("phase lacks checked numeric proof"))?;
    let symbol = format!("mech_compact_numeric_{header}{suffix}");
    let controls =
        CompilationControls::with_inputs(OptimizationOptions::default(), compiler_inputs)
            .with_route_recorder(route_work.map(|work| work.register(&symbol)));
    let signature = phase_signature(module);
    let error_origin_base = bodies.is_some().then_some(header);
    let mut built = phase_ir(
        module,
        code,
        region,
        &signature,
        &controls,
        observe,
        vectors,
        private,
        no_growth,
        selected_output,
        false,
        error_origin_base,
    )?;
    phase_layout::apply_comparison_options(compiler_inputs, &mut built.context, &symbol);
    let function = declare_phase(module, &symbol, &signature)?;
    if let Err(error) = built.context.verify(module.isa()) {
        if let Some(path) = compiler_inputs.var_os("MECH_COMPACT_FAILURE_DIR") {
            let root = std::path::PathBuf::from(path);
            std::fs::create_dir_all(&root).map_err(backend)?;
            std::fs::write(
                root.join(format!("{symbol}.clif")),
                built.context.func.display().to_string(),
            )
            .map_err(backend)?;
            std::fs::write(root.join(format!("{symbol}.proof")), format!("{proof:#?}"))
                .map_err(backend)?;
        }
        return Err(backend(format!("{symbol}: {error:?}")));
    }
    let possible_histogram = compiler_inputs
        .var_os("MECH_GROUP_PACKED_HISTOGRAM")
        .is_some()
        && !observe
        && proof.phase.is_none()
        && proof.exits.is_empty()
        && proof.prepaid_sites.is_empty()
        && proof.arrays.iter().all(|array| !array.appends)
        && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little;
    let bounded_tree = !observe
        && private.is_none()
        && proof.phase.is_none()
        && proof.exits.is_empty()
        && proof.prepaid_sites.is_empty()
        && proof.result.direct_array() == Some(0)
        && matches!(proof.arrays.as_slice(), [view] if view.writable && view.width == 4 && !view.appends)
        && input_words == 10
        && output_words == 11
        && fixed_count == 1
        && module.isa().name() == "aarch64"
        && compiler_inputs
            .var_os("MECH_COMPACT_BOUNDED_U32_TREE")
            .is_some();
    let byte_scatter = !observe
        && vectors.is_some()
        && private.is_none()
        && proof.phase.is_none()
        && proof.exits.is_empty()
        && proof.prepaid_sites.is_empty()
        && proof.arrays.len() == 2
        && proof
            .arrays
            .iter()
            .all(|view| view.width == 1 && !view.appends)
        && proof.arrays.iter().filter(|view| view.writable).count() == 1
        && module.isa().name() == "aarch64"
        && compiler_inputs
            .var_os("MECH_COMPACT_CHECKED_BYTE_SCATTER")
            .is_some();
    let nonzero_pack = !observe
        && private.is_none()
        && proof.phase.is_none()
        && proof.exits.is_empty()
        && proof.prepaid_sites.is_empty()
        && matches!(proof.arrays.as_slice(), [input, output] if input.width == 4 && !input.writable && !input.appends
            && output.width == 4 && output.writable && !output.appends)
        && input_words == 14
        && output_words == 12
        && fixed_count == 1
        && module.isa().name() == "aarch64"
        && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
        && compiler_inputs
            .var_os("MECH_COMPACT_NONZERO_U32_PACK")
            .is_some();
    let bounded_price = !observe
        && private.is_none()
        && proof.phase.is_none()
        && proof.exits.is_empty()
        && proof.prepaid_sites.is_empty()
        && proof.result.direct_array() == Some(0)
        && matches!(proof.arrays.as_slice(), [price, entries] if price.writable && price.width == 4
            && !price.appends && !entries.writable && entries.width == 2)
        && input_words == 14
        && output_words == 11
        && fixed_count == 1
        && module.isa().name() == "aarch64"
        && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
        && compiler_inputs
            .var_os("MECH_COMPACT_BOUNDED_PRICE_BLEND")
            .is_some();
    let code_prices = !observe
        && private.is_none()
        && proof.phase.is_none()
        && proof.exits.is_empty()
        && proof.prepaid_sites.is_empty()
        && proof.result.direct_array() == Some(0)
        && matches!(proof.arrays.as_slice(), [price, codes, entries] if price.writable && price.width == 4
            && !price.appends && !codes.writable && codes.width == 4 && !entries.writable && entries.width == 2)
        && input_words == 15
        && output_words == 11
        && fixed_count == 1
        && module.isa().name() == "aarch64"
        && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
        && compiler_inputs
            .var_os("MECH_COMPACT_GROUP_CODE_PRICES")
            .is_some();
    if defer_general
        && !bounded_tree
        && !nonzero_pack
        && !bounded_price
        && !code_prices
        && !pack_input
        && bodies.is_none()
        && !general_ir_observed(compiler_inputs)
        && vectors.is_none()
        && no_growth.is_none()
        && literal_views.is_empty()
        && !possible_histogram
    {
        let input = SummaryInput {
            entry_bounds: entry_bounds(proof, &built.report.phase_entry_bounds),
            header,
            exit: region.tail.exit(),
            symbol,
            input_words,
            output_words,
            fixed_count,
            actual_unit_append_growth: true,
            checked_regions: None,
            selected_output_words: selected_output.map(BTreeSet::len),
            packed_input: None,
            unsigned_guards: 0,
            packed_halfword_stores: 0,
            admitted_index_guards: 0,
            entry_spans: Vec::new(),
            entry_halfwords: Vec::new(),
            guarded_lengths: Vec::new(),
            seeded: None,
        };
        return Ok(General::Deferred(DeferredGeneral {
            function,
            built,
            controls,
            private: private.is_some(),
            input,
        }));
    }
    let phase_cleanup = optimize_phase(
        &mut built,
        &controls,
        module.isa(),
        &symbol,
        input_words,
        output_words,
        vectors,
        private.is_some(),
        no_growth,
        true,
    )?;
    let BuiltPhaseIr { context, report, accesses, production, production_sites, histogram_calls, gap_sort } = &mut built;
    let cleanup = &phase_cleanup.cleanup;
    let pack_halfwords = cfg!(target_arch = "aarch64")
        && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
        && compiler_inputs
            .var_os("MECH_PACK_PRIVATE_HALFWORD_READS")
            .is_some();
    let reuse_lengths = compiler_inputs
        .var_os("MECH_REUSE_ADMITTED_VIEW_LENGTHS")
        .is_some();
    let bitwise_indices = compiler_inputs
        .var_os("MECH_REUSE_ADMITTED_BITWISE_INDEX_RANGES")
        .is_some();
    let pack_halfword_stores = compiler_inputs.var_os("MECH_PACK_PRIVATE_HALFWORD_STORES");
    let pack_zero_stores = pack_halfword_stores
        .as_deref()
        .and_then(|mode| mode.to_str())
        .and_then(|mode| mode.strip_prefix("zero:"))
        .is_some_and(|target| target == "all" || target == symbol.as_str());
    let mut paired_halfword_stores = None;
    let mut zero_store_floors = None;
    let mut admitted_index_guards = 0;
    let mut guarded_lengths = Vec::new();
    let private_views = private.is_some_and(|contract| contract.permits(proof));
    let mut entry_spans = Vec::new();
    if !observe
        && cleanup.enabled
        && no_growth.is_none()
        && vectors.is_some_and(|contract| contract.extend_bounds)
        && private.is_some_and(|contract| contract.permits(proof))
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let mut lengths = BTreeMap::new();
        for (array, view) in proof.arrays.iter().enumerate() {
            if !view.writable || view.appends || view.width != 4 {
                continue;
            }
            let Ok(at) = packet.binary_search(&(proof.view(array) + 1)) else {
                continue;
            };
            let mut values = loads.iter().filter(|(_, pair)| pair.1 == at);
            if let Some((&value, _)) = values.next()
                && values.next().is_none()
            {
                lengths.insert(value, array);
            }
        }
        let required = cfg_cleanup::admitted_lengths::required_index_floors(
            &context.func,
            &lengths.keys().copied().collect(),
            bitwise_indices,
        );
        for (length, minimum) in required {
            let array = lengths[&length];
            if let Some((_, floor)) = report
                .phase_entry_bounds
                .iter_mut()
                .find(|(old, _)| *old == array)
            {
                *floor = (*floor).max(minimum);
            } else {
                report.phase_entry_bounds.push((array, minimum));
            }
        }
        report.phase_entry_bounds.sort_unstable();
    }
    if (pack_halfwords || reuse_lengths)
        && !observe
        && cleanup.enabled
        && let Some(vectors) = vectors
        && ((private_views && (!vectors.admitted_lengths.is_empty() || vectors.extend_bounds))
            || (reuse_lengths && !vectors.index_limits.is_empty()))
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let input_word = |word| {
            let at = packet.binary_search(&word).ok()?;
            let mut values = loads.iter().filter(|(_, pair)| pair.1 == at);
            let (&value, _) = values.next()?;
            values.next().is_none().then_some(value)
        };
        if pack_halfwords && private_views {
            let mut floors = BTreeMap::new();
            for &(array, minimum) in &vectors.admitted_lengths {
                let view = &proof.arrays[array];
                if view.width != 2 || !view.writable {
                    continue;
                }
                if let (Some(pointer), Some(bytes)) =
                    (input_word(proof.view(array)), minimum.checked_mul(2))
                {
                    floors.insert(pointer, bytes);
                }
            }
            if !floors.is_empty() {
                context.flowgraph();
                let mut fusions = Vec::new();
                let (packed, stores) = cfg_cleanup::packed_halfword_reads::fold(
                    &mut context.func,
                    &context.cfg,
                    &context.domtree,
                    &floors,
                    |fusion| fusions.push(fusion),
                );
                for fusion in fusions {
                    super::super::checked_entry::resources::PhaseAccess::fuse_halfwords(context, accesses, fusion)?;
                }
                paired_halfword_stores = Some(stores);
                if packed != 0 {
                    context.verify(module.isa()).map_err(backend)?;
                    if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                        eprintln!("{symbol} packed private halfword loads: {packed}");
                    }
                }
            }
        }
        if pack_halfwords && pack_zero_stores && private_views {
            let admitted = if vectors.extend_bounds {
                &report.phase_entry_bounds
            } else {
                &vectors.admitted_lengths
            };
            let floors: BTreeMap<_, _> = admitted
                .iter()
                .filter_map(|&(array, minimum)| {
                    let view = &proof.arrays[array];
                    if view.width != 2 || !view.writable {
                        return None;
                    }
                    Some((input_word(proof.view(array))?, minimum.checked_mul(2)?))
                })
                .collect();
            zero_store_floors = Some(floors);
        }
        if reuse_lengths {
            let admitted_lengths = if vectors.extend_bounds {
                &report.phase_entry_bounds
            } else {
                &vectors.admitted_lengths
            };
            let mut floors: BTreeMap<_, _> = admitted_lengths
                .iter()
                .filter(|_| private_views)
                .filter_map(|&(array, minimum)| {
                    input_word(proof.view(array) + 1).map(|length| (length, minimum))
                })
                .collect();
            // Only exact, uniquely loaded words in this call's immutable
            // input packet are eligible. The declared sizes merely cap the
            // proposed checks. Derive each floor from the actual SSA indices.
            if !vectors.index_limits.is_empty() && no_growth.is_none() {
                let lengths: BTreeMap<_, _> = vectors.index_limits.iter()
                    .filter_map(|(&array, &limit)| {
                        Some((input_word(proof.view(array) + 1)?, (array, limit)))
                    })
                    .collect();
                let limits = lengths.iter().map(|(&word, &(_, limit))| (word, limit)).collect();
                let required = cfg_cleanup::admitted_lengths::index_floors_within(
                    &context.func, &limits, bitwise_indices,
                );
                for (word, minimum) in required {
                    let (array, _) = lengths[&word];
                    guarded_lengths.push((array, minimum));
                    floors.insert(word, minimum);
                }
                if !guarded_lengths.is_empty() {
                    eprintln!("compact-stage: {symbol} guarded lengths {guarded_lengths:?}");
                }
            }
            if !floors.is_empty() {
                // Keep the later dense scorer composition's default-read structure.
                let (folded, ranged) = if no_growth.is_none()
                    && compiler_inputs
                        .var_os("MECH_REUSE_ADMITTED_INDEX_RANGES")
                        .is_some()
                {
                    cfg_cleanup::admitted_lengths::fold_index_ranges(
                        &mut context.func,
                        &floors,
                        bitwise_indices,
                    )
                } else {
                    (
                        cfg_cleanup::admitted_lengths::fold(&mut context.func, &floors),
                        0,
                    )
                };
                admitted_index_guards += ranged;
                if folded + ranged != 0 {
                    context.flowgraph();
                    if ranged != 0 {
                        // Removing a read/default edge can orphan a block that
                        // still refers to words defined on the old entry path.
                        context
                            .eliminate_unreachable_code(module.isa())
                            .map_err(backend)?;
                        context.flowgraph();
                    }
                    context.verify(module.isa()).map_err(backend)?;
                    if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                        eprintln!(
                            "{symbol} reused admitted view lengths: {folded} literal, {ranged} indexed"
                        );
                    }
                }
            }
        }
    }
    if !observe
        && cleanup.enabled
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_SHARE_CLAMP_DECISIONS")
            .is_some()
    {
        context.flowgraph();
        let reused =
            cfg_cleanup::shared_clamp::fold(&mut context.func, &context.cfg, &context.domtree);
        if reused != 0 {
            context.flowgraph();
            context.verify(module.isa()).map_err(backend)?;
            if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                eprintln!("{symbol} shared clamp decisions: {reused}");
            }
        }
    }
    if cfg!(target_arch = "aarch64")
        && !observe
        && cleanup.enabled
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_SHORT_CIRCUIT_COMPARISON_BRANCHES")
            .is_some()
    {
        context.flowgraph();
        let changed = cfg_cleanup::selected_continuations::comparison_chain::fold(
            &mut context.func,
            &context.cfg,
            &context.domtree,
        );
        if changed != 0 {
            context.flowgraph();
            context.verify(module.isa()).map_err(backend)?;
            if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                eprintln!("{symbol} short-circuited comparison branches: {changed}");
            }
        }
    }
    let mut future_write_hints = Vec::new();
    if !observe
        && cleanup.enabled
        && module.isa().name() == "aarch64"
        && !report.fixed_view_writes.is_empty()
        && let Some(vectors) = vectors
    {
        context.flowgraph();
        if compiler_inputs
            .var_os("MECH_PREFETCH_PRIVATE_WRITES")
            .is_some()
        {
            future_write_hints = cfg_cleanup::future_store::insert(
                &mut context.func,
                &context.cfg,
                &context.domtree,
                &report.fixed_view_writes,
                &vectors.admitted_lengths,
                compiler_inputs
                    .var_os("MECH_PREFETCH_SECOND_PRIVATE_WRITE")
                    .is_some(),
            );
        }
        if !future_write_hints.is_empty() {
            context.verify(module.isa()).map_err(backend)?;
        }
    }
    if !observe
        && cleanup.enabled
        && private.is_some()
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_NARROW_PRIVATE_ARITHMETIC")
            .is_some_and(|mode| mode == "after-prefetch")
    {
        // Admit future-write hints against the original address recurrence
        // before changing the width of its masked shifts.
        let shifts = crate::native_artifact::program::codegen::low_word::narrow_masked_shifts(
            &mut context.func,
        );
        context.verify(module.isa()).map_err(backend)?;
        eprintln!("{symbol} after-prefetch low-word shifts: {shifts}");
    }
    if !observe
        && cleanup.enabled
        && pack_halfwords
        && compiler_inputs
            .var_os("MECH_SCHEDULE_INDEPENDENT_PRIVATE_READS")
            .is_some()
        && let Some(vectors) = vectors
        && private.is_some_and(|contract| contract.permits(proof))
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let mut views = Vec::new();
        let mut bases = BTreeMap::new();
        for (array, definition) in proof.arrays.iter().enumerate() {
            if !definition.writable || definition.appends {
                continue;
            }
            let Some(at) = packet.binary_search(&proof.view(array)).ok() else {
                continue;
            };
            let mut matches = loads.iter().filter(|(_, pair)| pair.1 == at);
            let Some((&base, _)) = matches.next() else {
                continue;
            };
            if matches.next().is_some() {
                continue;
            }
            let width = definition.width;
            let minimum_bytes = vectors
                .admitted_lengths
                .iter()
                .find_map(|&(at, length)| {
                    (at == array)
                        .then(|| length.checked_mul(u64::from(width)))
                        .flatten()
                })
                .unwrap_or(0);
            bases.insert(array, base);
            views.push(cfg_cleanup::independent_private_read::View {
                base,
                element_bytes: width,
                minimum_bytes,
            });
        }
        let writes = report
            .fixed_view_writes
            .iter()
            .filter_map(|write| bases.get(&write.array).map(|&base| (write.store, base)))
            .collect();
        context.flowgraph();
        let mut scheduled = None;
        if cfg_cleanup::independent_private_read::schedule(
            &mut context.func,
            &context.cfg,
            &context.domtree,
            &views,
            &writes,
            |effects| scheduled = Some(effects),
        ) {
            if let Some(scheduled) = scheduled {
                super::super::checked_entry::resources::PhaseAccess::repair_scheduled_halfwords(context, accesses, scheduled)?;
            }
            context.verify(module.isa()).map_err(backend)?;
            if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                eprintln!("{symbol} scheduled independent private read");
            }
        }
    }
    let bounded_histogram = if compiler_inputs
        .var_os("MECH_BOUNDED_BYTE_HISTOGRAM")
        .is_some()
        && !observe
        && vectors.is_some()
        && no_growth.is_none()
        && proof.phase.is_none()
        && proof.exits.is_empty()
        && proof.prepaid_sites.is_empty()
        && proof.arrays.iter().all(|array| !array.appends)
        && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
    {
        bounded_histogram::prepare(
            compiler_inputs,
            module,
            context,
            proof,
            region,
            report.machine_header,
            input_words,
            &symbol,
            &signature,
            bodies.as_deref_mut(),
            production.then(|| bounded_histogram::SelectedPhase {
                header,
                loops: &mut report.loop_anchors,
                accesses,
                calls: histogram_calls,
            }),
        )?
    } else {
        None
    };
    let word_loops = &*report;
    let mut histogram = None;
    let mut seeded = None;
    if compiler_inputs
        .var_os("MECH_GROUP_PACKED_HISTOGRAM")
        .is_some()
        && !observe
        && no_growth.is_none()
        && proof.phase.is_none()
        && proof.exits.is_empty()
        && proof.prepaid_sites.is_empty()
        && proof.arrays.iter().all(|array| !array.appends)
        && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let word_at = |word| packet.iter().position(|&at| at == word);
        let mut nodes = Vec::new();
        let mut bins = Vec::new();
        let mut lookups = Vec::new();
        for (array, definition) in proof.arrays.iter().enumerate() {
            let destination = match (definition.width, definition.writable) {
                (8, false) => &mut nodes,
                (4, true) => &mut bins,
                (1, false) => &mut lookups,
                _ => continue,
            };
            if let (Some(pointer_word), Some(length_word)) =
                (word_at(proof.view(array)), word_at(proof.view(array) + 1))
            {
                destination.push(View {
                    array,
                    pointer_word,
                    length_word,
                    width: definition.width,
                    literal: None,
                });
            }
        }
        if !nodes.is_empty() && !bins.is_empty() {
            if compiler_inputs
                .var_os("MECH_COMPACT_SEEDED_HISTOGRAM")
                .is_some()
                && module.isa().name() == "aarch64"
                && selected_output.is_some_and(BTreeSet::is_empty)
                && private.is_none()
                && vectors.is_none()
                && !pack_input
            {
                seeded = cfg_cleanup::grouped_histogram::seeded::prepare(
                    context,
                    word_loops.machine_header,
                    &loads,
                    &nodes,
                    &bins,
                    &lookups,
                );
            }
            let mut grouped = if *production {
                context.clone_for_recompile()
            } else {
                let mut grouped = module.make_context();
                grouped.func = context.func.clone();
                grouped
            };
            let mut grouped_variant = None;
            if let Some(admission) = cfg_cleanup::grouped_histogram::optimize(
                compiler_inputs,
                &mut grouped,
                word_loops.machine_header,
                &loads,
                &nodes,
                &bins,
                cfg_cleanup::grouped_histogram::Options {
                    visits: compiler_inputs
                        .var("MECH_GROUP_PACKED_HISTOGRAM_VISITS")
                        .ok()
                        .and_then(|value| value.parse().ok())
                        .unwrap_or(4),
                    wide_keys: compiler_inputs
                        .var_os("MECH_GROUP_PACKED_HISTOGRAM_WIDE_KEYS")
                        .is_some(),
                    progressive: compiler_inputs
                        .var_os("MECH_GROUP_PACKED_HISTOGRAM_PROGRESSIVE")
                        .is_some(),
                    vector_chunks: module.isa().name() == "aarch64"
                        && compiler_inputs
                            .var_os("MECH_GROUP_PACKED_HISTOGRAM_VECTOR_CHUNKS")
                            .is_some(),
                    stream_chunks: compiler_inputs
                        .var_os("MECH_GROUP_PACKED_HISTOGRAM_STREAM_CHUNKS")
                        .is_some(),
                    byte_keys: compiler_inputs
                        .var_os("MECH_GROUP_PACKED_HISTOGRAM_BYTE_KEYS")
                        .is_some(),
                    pair_vector_chunks: compiler_inputs
                        .var_os("MECH_GROUP_PACKED_HISTOGRAM_PAIR_VECTOR_CHUNKS")
                        .is_some(),
                },
                |variant| grouped_variant = Some(variant),
            ) {
                let selection = if *production {
                    let source = report.loop_anchors.iter().find(|anchor| anchor.header == word_loops.machine_header)
                        .ok_or_else(|| backend("packed tally lacks its certified source loop"))?.source;
                    let site = u32::try_from(header).map_err(|_| backend("packed tally source identity overflows"))?;
                    Some((source, site))
                } else {
                    None
                };
                let name = format!("{symbol}_grouped");
                let field_mode = compiler_inputs
                    .var("MECH_GROUP_PACKED_HISTOGRAM_FOLD_FIELDS")
                    .ok();
                if let Some(mode) = &field_mode {
                    let (masks, borrows) =
                        cfg_cleanup::grouped_histogram::fold_fields(&mut grouped, mode);
                    eprintln!("{name} proved tally fields: {masks} masks, {borrows} borrows");
                }
                phase_layout::apply_register_weights(
                    compiler_inputs,
                    selected_profiles,
                    &mut grouped,
                    &name,
                )
                .map_err(backend)?;
                let grouped_id = module
                    .declare_function(&name, Linkage::Local, &signature)
                    .map_err(backend)?;
                grouped.verify(module.isa()).map_err(backend)?;
                let inspection = compiler_inputs
                    .var_os("MECH_INSPECT_PHASE_CLIF")
                    .or_else(|| compiler_inputs.var_os("MECH_INSPECT_PHASE_REGISTER_PROFILE"))
                    .map(std::path::PathBuf::from)
                    .filter(|path| path.file_stem().is_some_and(|stem| stem == name.as_str()));
                if let Some(path) = &inspection {
                    let clif = if path
                        .extension()
                        .is_some_and(|extension| extension == "vcode")
                    {
                        path.with_extension("clif")
                    } else {
                        path.clone()
                    };
                    std::fs::write(clif, grouped.func.display().to_string()).map_err(backend)?;
                    grouped.set_disasm(true);
                }
                let (definition, target) = if let Some((source, site)) = selection {
                    super::super::phase_bodies::prepare_definition_context(
                        compiler_inputs, module, &name, &mut grouped,
                    )?;
                    let variant = grouped_variant.ok_or_else(|| backend("packed tally omitted its selected effects"))?;
                    let unit = bounded_histogram::packed_variant(
                        grouped_id, grouped, source, site, 0, &report.loop_anchors, accesses, variant,
                    )?;
                    define_prepared_body(module, unit, &name, bodies.as_deref_mut())?
                } else {
                    define_body(compiler_inputs, module, grouped_id, &name, grouped, bodies.as_deref_mut())?
                };
                let grouped_target = definition.function();
                let machine = definition
                    .code()
                    .ok_or_else(|| backend("grouped phase lacks code"))?;
                if let Some(path) = inspection {
                    let vcode = machine
                        .vcode
                        .as_ref()
                        .ok_or_else(|| backend("grouped phase VCode was not emitted"))?;
                    std::fs::write(path.with_extension("vcode"), vcode).map_err(backend)?;
                }
                histogram = Some((
                    admission,
                    serde_json::json!({
                        "symbol": target,
                        "admission": admission,
                        "code_bytes": machine.code_info().total_size,
                        "stack_bytes": compiled_stack_bytes(&machine.buffer)?,
                    }),
                ));
                let fast = module.declare_func_in_func(definition.function(), &mut context.func);
                let single = if module.isa().name() == "aarch64"
                    && compiler_inputs
                        .var_os("MECH_GROUP_PACKED_HISTOGRAM_MIXED_DISPATCH")
                        .is_some()
                {
                    let mut scalar = if *production {
                        context.clone_for_recompile()
                    } else {
                        let mut scalar = module.make_context();
                        scalar.func = context.func.clone();
                        scalar
                    };
                    let mut scalar_variant = None;
                    if let Some(sample) = cfg_cleanup::grouped_histogram::specialize_single_literals(
                        compiler_inputs,
                        &mut scalar,
                        word_loops.machine_header,
                        &loads,
                        &nodes,
                        &bins,
                        |variant| scalar_variant = Some(variant),
                    ) {
                        let name = format!("{symbol}_single_literals");
                        scalar.func.aarch64_reuse_branch_bit_fields =
                            compiler_inputs.aarch64_options().extract_masked_fields;
                        if let Some(mode) = &field_mode {
                            let (masks, borrows) =
                                cfg_cleanup::grouped_histogram::fold_fields(&mut scalar, mode);
                            eprintln!(
                                "{name} proved tally fields: {masks} masks, {borrows} borrows"
                            );
                        }
                        phase_layout::apply_register_weights(
                            compiler_inputs,
                            selected_profiles,
                            &mut scalar,
                            &name,
                        )
                        .map_err(backend)?;
                        scalar.verify(module.isa()).map_err(backend)?;
                        let id = module
                            .declare_function(&name, Linkage::Local, &signature)
                            .map_err(backend)?;
                        let (definition, _) = if let Some((source, site)) = selection {
                            super::super::phase_bodies::prepare_definition_context(
                                compiler_inputs, module, &name, &mut scalar,
                            )?;
                            let variant = scalar_variant.ok_or_else(|| backend("scalar tally omitted its selected effects"))?;
                            let unit = bounded_histogram::packed_variant(
                                id, scalar, source, site, 96, &report.loop_anchors, accesses, variant,
                            )?;
                            define_prepared_body(module, unit, &name, bodies.as_deref_mut())?
                        } else {
                            define_body(compiler_inputs, module, id, &name, scalar, bodies.as_deref_mut())?
                        };
                        let single =
                            module.declare_func_in_func(definition.function(), &mut context.func);
                        eprintln!("{symbol} admitted separate literal tally");
                        Some((single, sample, definition.function()))
                    } else {
                        None
                    }
                } else {
                    None
                };
                let single_target = single.as_ref().map(|(_, _, function)| *function);
                let dispatch = cfg_cleanup::grouped_histogram::guard_entry(
                    compiler_inputs,
                    context,
                    admission,
                    fast,
                    single.map(|(function, sample, _)| (function, sample)),
                );
                if let Some((source, site)) = selection {
                    use super::super::checked_entry::resources::{HistogramCall, PhaseAccessAnchor};
                    let grouped = HistogramCall::observe(
                        context, dispatch.grouped, grouped_target, site, source, dispatch.guard, None,
                    ).with_variant(1);
                    histogram_calls.push(grouped);
                    if let Some(sample) = dispatch.sample {
                        let parent = production_sites.as_ref().and_then(|sites| sites.production_parent(source))
                            .ok_or_else(|| backend("packed tally sample lacks its certified source parent"))?;
                        for (lane, &instruction) in (160..).zip(&sample.reads) {
                            let access = PhaseAccessAnchor::grouped(&context.func, site, parent, lane, instruction)?;
                            accesses.push(access.observe(context));
                        }
                        let target = single_target.ok_or_else(|| backend("packed tally sample lacks its scalar body"))?;
                        let scalar = HistogramCall::observe(
                            context, sample.call, target, site, source, dispatch.guard, None,
                        ).with_variant(2).with_sample(context, sample.guard, sample.reads);
                        histogram_calls.push(scalar);
                    }
                }
                context.verify(module.isa()).map_err(backend)?;
            }
        }
    }
    let mut composed = None;
    if let Some(contract) = no_growth
        && !literal_views.is_empty()
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let word_at = |word| packet.iter().position(|&at| at == word);
        let views = proof
            .arrays
            .iter()
            .enumerate()
            .filter_map(|(array, definition)| {
                if definition.writable || definition.appends {
                    return None;
                }
                let pointer_word = word_at(proof.view(array))?;
                let length_word = word_at(proof.view(array) + 1)?;
                Some(View {
                    array,
                    pointer_word,
                    length_word,
                    width: definition.width,
                    literal: literal_views.get(&array).cloned(),
                })
            })
            .collect::<Vec<_>>();
        if let Some(countdown_word) = word_at(contract.countdown)
            && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
        {
            let mut candidate = if *production {
                context.clone_for_recompile()
            } else {
                let mut candidate = module.make_context();
                candidate.func = context.func.clone();
                candidate
            };
            let mut selected_loops = report.loop_anchors.clone();
            let mut selected_accesses = accesses.clone();
            let site = u32::try_from(header).map_err(|_| backend("composed lookup source identity overflows"))?;
            let mut composed_previous = phase_cleanup.append_previous.clone();
            let capture = Capture {
                packet_loads: &loads,
                views: &views,
                header: word_loops.machine_header,
                countdown_word,
            };
            if let Some((admission, routes)) = cfg_cleanup::compose_readonly_lookups(
                &controls,
                &mut candidate,
                module,
                dense_tables,
                &capture,
                |context, selected| {
                    if *production {
                        super::super::checked_entry::resources::PhaseAccess::dense_lookup(
                            context, &mut selected_accesses, site, selected,
                        )?;
                    }
                    Ok(())
                },
            )? {
                if *production {
                    rebind_forwarded_entry(&mut candidate, &mut selected_loops, &routes);
                }
                let mut composed_header = capture.header;
                // Select the countdown only for this independently admitted
                // immutable lookup variant. Re-emit from the same numeric
                // proof and verify its own composition before substitution.
                if admission.immutable_code_bytes.is_some()
                    && !word_loops.reduction_completions.is_empty()
                    && compiler_inputs.var_os("MECH_REDUCTION_COUNTDOWN").is_some()
                {
                    let mut fast = phase_ir(
                        module,
                        code,
                        region,
                        &signature,
                        &controls,
                        observe,
                        vectors,
                        private,
                        no_growth,
                        selected_output,
                        true,
                        error_origin_base,
                    )?;
                    let fast_cleanup = optimize_phase(
                        &mut fast,
                        &controls,
                        module.isa(),
                        &symbol,
                        input_words,
                        output_words,
                        vectors,
                        private.is_some(),
                        no_growth,
                        false,
                    )?;
                    let BuiltPhaseIr {
                        context: mut fast,
                        report: mut fast_report,
                        accesses: mut fast_accesses,
                        ..
                    } = fast;
                    if let Some(loads) = phase_storage::input_word_loads(&fast.func, input_words) {
                        let fast_capture = Capture {
                            packet_loads: &loads,
                            header: fast_report.machine_header,
                            ..capture
                        };
                        if let Some((fast_admission, fast_routes)) = cfg_cleanup::compose_readonly_lookups(
                            &controls,
                            &mut fast,
                            module,
                            dense_tables,
                            &fast_capture,
                            |context, selected| {
                                if *production {
                                    super::super::checked_entry::resources::PhaseAccess::dense_lookup(
                                        context, &mut fast_accesses, site, selected,
                                    )?;
                                }
                                Ok(())
                            },
                        )? && fast_admission == admission
                        {
                            composed_header = fast_capture.header;
                            candidate = fast;
                            if *production {
                                rebind_forwarded_entry(&mut candidate, &mut fast_report.loop_anchors, &fast_routes);
                            }
                            selected_loops = fast_report.loop_anchors;
                            selected_accesses = fast_accesses;
                            composed_previous = fast_cleanup.append_previous;
                        }
                    }
                }
                let name = format!("{symbol}_composed");
                if admission.immutable_code_bytes.is_some()
                    && compiler_inputs
                        .var_os("MECH_FORWARD_ZERO_TRIP_REDUCTIONS")
                        .is_some()
                {
                    candidate.flowgraph();
                    if cfg_cleanup::identity_routes::zero_trip::fold(
                        &mut candidate.func,
                        &candidate.cfg,
                        &candidate.domtree,
                    ) {
                        candidate.flowgraph();
                        candidate.verify(module.isa()).map_err(backend)?;
                        if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                            eprintln!("{name} forwarded zero-trip reduction");
                        }
                    }
                }
                if admission.immutable_code_bytes.is_some()
                    && module.isa().name() == "aarch64"
                    && module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
                    && compiler_inputs
                        .var_os("MECH_NORMALIZE_DEFAULTED_READ_SETUP")
                        .is_some()
                    && proof.arrays[contract.array].width == 8
                    && let Some(output_base) = word_at(proof.view(contract.array))
                    && let Some(loads) =
                        phase_storage::input_word_loads(&candidate.func, input_words)
                {
                    candidate.flowgraph();
                    let capture = Capture {
                        packet_loads: &loads,
                        header: composed_header,
                        ..capture
                    };
                    let changes = cfg_cleanup::defaulted_read_setup::optimize(
                        &mut candidate.func,
                        &candidate.cfg,
                        &candidate.domtree,
                        &capture,
                        admission.cursor_word,
                        output_base,
                    );
                    if *production {
                        super::super::checked_entry::resources::PhaseAccess::narrow_composed_reads(
                            &mut candidate, &mut selected_accesses, site, &changes.narrowed_reads,
                        )?;
                    }
                    candidate.flowgraph();
                    candidate.verify(module.isa()).map_err(backend)?;
                    if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                        eprintln!("{name} defaulted read setup: {changes:?}");
                    }
                }
                if admission.immutable_code_bytes.is_some()
                    && compiler_inputs
                        .var_os("MECH_CARRY_REDUCTION_BOUND")
                        .is_some()
                {
                    candidate.flowgraph();
                    if cfg_cleanup::reduction_bound::carry(
                        &mut candidate.func,
                        &candidate.cfg,
                        &candidate.domtree,
                    ) {
                        candidate.verify(module.isa()).map_err(backend)?;
                        if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                            eprintln!("{name} carries an adjusted reduction bound");
                        }
                    }
                }
                if admission.immutable_code_bytes.is_some()
                    && compiler_inputs
                        .var_os("MECH_CARRY_REDUCTION_BOUND")
                        .is_some()
                {
                    candidate.flowgraph();
                    if cfg_cleanup::reduction_rotation::rotate(
                        compiler_inputs,
                        &mut candidate.func,
                        &candidate.cfg,
                        &candidate.domtree,
                    ) {
                        candidate.flowgraph();
                        candidate.verify(module.isa()).map_err(backend)?;
                        if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                            eprintln!("{name} rotated nested reduction");
                        }
                    }
                }
                if admission.immutable_code_bytes.is_some()
                    && module.isa().name() == "aarch64"
                    && compiler_inputs
                        .var_os("MECH_COMPOSE_SPLIT_COST_LENGTH")
                        .is_some()
                    && let Some(loads) =
                        phase_storage::input_word_loads(&candidate.func, input_words)
                {
                    candidate.flowgraph();
                    let capture = Capture {
                        packet_loads: &loads,
                        header: composed_header,
                        ..capture
                    };
                    let split = cfg_cleanup::defaulted_read_setup::split_admitted_cost_checks(
                        &mut candidate.func,
                        &candidate.cfg,
                        &capture,
                        admission,
                    );
                    if split != 0 {
                        candidate.flowgraph();
                        candidate.verify(module.isa()).map_err(backend)?;
                        eprintln!("{name} split admitted cost checks: {split}");
                    }
                }
                if module.isa().endianness() == cranelift_codegen::ir::Endianness::Little
                    && let Some(previous) = &composed_previous
                    && let Some(output_word) = word_at(proof.view(contract.array))
                    && let Some(length_word) = word_at(proof.view(contract.array) + 1)
                    && let Some(loads) =
                        phase_storage::input_word_loads(&candidate.func, input_words)
                {
                    candidate.flowgraph();
                    let forwarded = previous.apply(
                        compiler_inputs,
                        &mut candidate,
                        &loads,
                        output_word,
                        length_word,
                    );
                    if *production
                        && let Ok((_, Some(seed))) = forwarded
                    {
                        super::super::checked_entry::resources::PhaseAccess::seeded_previous(
                            &mut candidate, &mut selected_accesses, site, seed,
                        )?;
                    }
                    if forwarded.is_ok()
                        && compiler_inputs
                            .var_os("MECH_FORWARD_PREVIOUS_CLEANUP")
                            .is_some()
                    {
                        cfg_cleanup::coalesce_equal_join_arguments(
                            &controls,
                            &mut candidate,
                            module.isa(),
                        )?;
                        cfg_cleanup::coalesce_parallel_join_arguments(
                            &controls,
                            &mut candidate,
                            module.isa(),
                        )?;
                        cfg_cleanup::optimize_final_ordered(
                            &controls,
                            &mut candidate,
                            module.isa(),
                        )?;
                    }
                    candidate.verify(module.isa()).map_err(backend)?;
                    if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some()
                        || compiler_inputs
                            .var_os("MECH_APPEND_FORWARD_REPORT")
                            .is_some()
                    {
                        eprintln!("{name} late previous append forwarding: {forwarded:?}");
                    }
                }
                if admission.immutable_code_bytes.is_some()
                    && let Some(mode) = compiler_inputs.var_os("MECH_FOLD_NARROW_PACKED_WORDS")
                {
                    // A low-word cost must not retain an independently packed
                    // high field. Full item/store uses keep the original word.
                    cfg_cleanup::narrow_bits::fold(&mut candidate.func, mode == "immediates");
                    if mode == "phis" {
                        cfg_cleanup::narrow_bits::fold_parallel(&mut candidate.func);
                    }
                    candidate.verify(module.isa()).map_err(backend)?;
                }
                if admission.immutable_code_bytes.is_some()
                    && compiler_inputs
                        .var_os("MECH_COMPOSE_FOLD_ADMITTED_COST_MINIMUM")
                        .is_some()
                    && let Some(loads) =
                        phase_storage::input_word_loads(&candidate.func, input_words)
                {
                    candidate.flowgraph();
                    let capture = Capture {
                        packet_loads: &loads,
                        header: composed_header,
                        ..capture
                    };
                    let folded = cfg_cleanup::defaulted_read_setup::fold_admitted_cost_minimum(
                        &mut candidate.func,
                        &candidate.cfg,
                        &capture,
                        admission,
                    );
                    candidate.verify(module.isa()).map_err(backend)?;
                    eprintln!("{name} folded admitted cost minimum checks: {folded}");
                }
                if !observe
                    && cleanup.enabled
                    && let Ok(mode) =
                        compiler_inputs.var("MECH_COMPACT_NORMALIZE_COMPOSED_ADDRESSES")
                    && matches!(mode.as_str(), "local" | "hoisted")
                {
                    // This independently emitted body does not reach the
                    // private-vector address cleanup below.
                    let changed = cfg_cleanup::indexed_addresses::normalize(
                        &mut candidate.func,
                        mode == "hoisted",
                    );
                    candidate.verify(module.isa()).map_err(backend)?;
                    eprintln!("{name} indexed addresses normalized: {changed}");
                }
                if !observe
                    && cleanup.enabled
                    && admission.immutable_code_bytes.is_some()
                    && module.isa().name() == "aarch64"
                    && phase_selected(
                        compiler_inputs,
                        "MECH_COMPACT_REBASE_BOUNDED_COMPOSED_INDICES",
                        &name,
                    )
                {
                    let changed = cfg_cleanup::indexed_addresses::rebase_bounded_comparisons(
                        &mut candidate.func,
                    );
                    candidate.verify(module.isa()).map_err(backend)?;
                    eprintln!("{name} rebased bounded comparisons: {changed}");
                }
                let id = module
                    .declare_function(&name, Linkage::Local, &signature)
                    .map_err(backend)?;
                if !observe && module.isa().name() == "aarch64" {
                    candidate.func.aarch64_branch_on_zero =
                        admission.immutable_code_bytes.is_some()
                            && compiler_inputs
                                .var_os("MECH_COMPACT_DENSE_BRANCH_ON_ZERO")
                                .is_some();
                    candidate.func.aarch64_hoist_indexed_load_bases = compiler_inputs
                        .var_os("MECH_COMPACT_HOIST_INDEXED_LOAD_BASES")
                        .is_some_and(|target| target == "all" || target == name.as_str());
                    // Numeric phases start with their own Function. The
                    // enclosing checked entry's register preference does not
                    // reach this independently admitted immutable-cost body.
                    if admission.immutable_code_bytes.is_some()
                        && compiler_inputs
                            .var_os("MECH_ORDERED_PREFER_PRESERVED_REGS")
                            .is_some()
                    {
                        candidate.func.aarch64_prefer_preserved_regs = true;
                    }
                    phase_layout::apply(compiler_inputs, selected_profiles, &mut candidate, &name)
                        .map_err(backend)?;
                }
                phase_layout::apply_register_weights(
                    compiler_inputs,
                    selected_profiles,
                    &mut candidate,
                    &name,
                )
                .map_err(backend)?;
                let inspect_path = compiler_inputs
                    .var_os("MECH_INSPECT_PHASE_CLIF")
                    .or_else(|| compiler_inputs.var_os("MECH_INSPECT_PHASE_REGISTER_PROFILE"))
                    .map(std::path::PathBuf::from)
                    .filter(|path| path.file_stem().is_some_and(|stem| stem == name.as_str()));
                if let Some(path) = &inspect_path {
                    let clif = if path
                        .extension()
                        .is_some_and(|extension| extension == "vcode")
                    {
                        path.with_extension("clif")
                    } else {
                        path.clone()
                    };
                    std::fs::write(clif, candidate.func.display().to_string()).map_err(backend)?;
                    candidate.set_disasm(true);
                }
                if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                    let file = std::path::PathBuf::from(dir).join(format!("{name}.clif"));
                    let _ = std::fs::write(file, candidate.func.to_string());
                }
                let (definition, target) = if *production {
                    super::super::phase_bodies::prepare_definition_context(
                        compiler_inputs, module, &name, &mut candidate,
                    )?;
                    let ready = ReadyFunction::new(id, candidate)
                        .with_loops(selected_loops)
                        .with_phase_accesses(selected_accesses);
                    define_prepared_body(module, ready, &name, bodies.as_deref_mut())?
                } else {
                    define_body(compiler_inputs, module, id, &name, candidate, bodies.as_deref_mut())?
                };
                let machine = definition
                    .code()
                    .ok_or_else(|| backend("composed phase lacks code"))?;
                if let Some(path) = inspect_path {
                    let vcode = machine
                        .vcode
                        .as_ref()
                        .ok_or_else(|| backend("composed VCode was not emitted"))?;
                    std::fs::write(path.with_extension("vcode"), vcode).map_err(backend)?;
                }
                composed = Some(Composed {
                    function: definition.function(),
                    admission,
                    summary: serde_json::json!({"symbol":target,"admission":admission,
                        "code_bytes":machine.code_info().total_size,
                        "stack_bytes":compiled_stack_bytes(&machine.buffer)?,
                        "scratch_bytes":if admission.immutable_code_bytes.is_some() { 0 } else { admission.cells_per_bank * 8 }}),
                });
            }
        }
    }
    let mut packed_halfword_stores = if pack_halfword_stores.is_some()
        && let Some(stores) = paired_halfword_stores
    {
        context.compute_cfg();
        let mut fusions = Vec::new();
        let packed = stores.fold(&mut context.func, &context.cfg, |fusion| fusions.push(fusion));
        for fusion in fusions {
            super::super::checked_entry::resources::PhaseAccess::fuse_halfwords(context, accesses, fusion)?;
        }
        if packed != 0 {
            context.verify(module.isa()).map_err(backend)?;
        }
        packed
    } else {
        0
    };
    let extrema = compiler_inputs
        .var_os("MECH_PRIVATE_VECTOR_PROVE_UNSIGNED_EXTREMA")
        .is_some();
    let unsigned_guards = if !observe
        && cleanup.enabled
        && private.is_some()
        && vectors.is_some()
        && controls.enabled(OptimizationPass::UnsignedGuardFacts)
        && (extrema
            || compiler_inputs
                .var_os("MECH_PRIVATE_VECTOR_UNSIGNED_GUARDS")
                .is_some())
    {
        let removed = unsigned_guard_facts::optimize_with_ranges(
            context,
            &[],
            controls.enabled(OptimizationPass::ModularUnsignedRanges),
            extrema,
            &[],
        );
        if removed != 0 {
            let isa = module.isa();
            context
                .prune_unreachable_and_remove_constant_phis(isa)
                .map_err(backend)?;
            context.verify(isa).map_err(backend)?;
        }
        removed
    } else {
        0
    };
    if !observe
        && vectors.is_some()
        && prepared.metadata().parallel.regions.is_empty()
        && compiler_inputs
            .var_os("MECH_REUSE_COMPARED_BYTES")
            .is_some()
        && let Some(private) = private.filter(|contract| contract.permits(proof))
    {
        let (reused, _) = reuse_phase_compared_reads(
            compiler_inputs,
            context,
            proof,
            region,
            private,
            input_words,
            ComparedReads::Bytes(&report.bounded_byte_reads),
        )?;
        if reused != 0 {
            context.verify(module.isa()).map_err(backend)?;
            eprintln!("{symbol} reused compared byte pairs: {reused}");
        }
    }
    if !observe
        && let Some(private) = private.filter(|contract| contract.permits(proof))
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COMPACT_IMMUTABLE_DEFAULTED_READS")
            .is_some_and(|target| target == "all" || target == symbol.as_str())
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let views = private
            .immutable_fixed_arrays(proof)
            .into_iter()
            .filter_map(|array| {
                let pointer_word = packet.iter().position(|&word| word == proof.view(array))?;
                let length_word = packet
                    .iter()
                    .position(|&word| word == proof.view(array) + 1)?;
                Some(View {
                    array,
                    pointer_word,
                    length_word,
                    width: proof.arrays[array].width,
                    literal: None,
                })
            })
            .collect::<Vec<_>>();
        let rematerialize = compiler_inputs
            .var_os("MECH_COMPACT_REMATERIALIZE_IMMUTABLE_READS")
            .is_some();
        let mut replacements = Vec::new();
        let (folded, immutable) = cfg_cleanup::defaulted_loads::fold_immutable(
            module,
            context,
            &loads,
            &views,
            rematerialize,
            &mut replacements,
        )?;
        if let Some(sites) = production_sites {
            super::super::checked_entry::resources::PhaseAccess::defaulted_reads(
                context, accesses, sites, &replacements,
            )?;
        }
        eprintln!("{symbol} defaulted loads folded: {folded}, immutable: {immutable}");
    } else if !observe
        && private.is_some()
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COMPACT_SELECT_PHASE_DEFAULTED_LOADS")
            .is_some_and(|target| target == "all" || target == symbol.as_str())
    {
        let folded = cfg_cleanup::defaulted_loads::fold(module, context)?;
        eprintln!("{symbol} defaulted loads folded: {folded}");
    }
    if !observe
        && vectors.is_some()
        && controls.enabled(OptimizationPass::ScalarSelects)
        && compiler_inputs
            .var_os("MECH_COMPACT_PHASE_SELECTS")
            .is_some_and(|target| target == "all" || target == symbol.as_str())
    {
        let selected = select_phase_choices(compiler_inputs, &mut context.func);
        if selected != 0 {
            context.flowgraph();
            context.verify(module.isa()).map_err(backend)?;
        }
        eprintln!("{symbol} scalar choices folded: {selected}");
    }
    // Preserve default-read recognition and its readonly load flags before
    // folding the now-admitted address predicates.
    if !observe
        && cleanup.enabled
        && no_growth.is_none()
        && vectors.is_some_and(|contract| contract.extend_spans)
        && private.is_some_and(|contract| contract.permits(proof))
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let lengths = proof
            .arrays
            .iter()
            .enumerate()
            .filter_map(|(array, view)| {
                (!view.writable && !view.appends && view.width == 1)
                    .then(|| packet.binary_search(&(proof.view(array) + 1)).ok())
                    .flatten()
            })
            .collect();
        entry_spans = cfg_cleanup::admitted_spans::fold(
            context,
            &loads,
            &lengths,
            compiler_inputs
                .var_os("MECH_REUSE_ADMITTED_INPUT_WINDOWS")
                .is_some(),
        );
        if compiler_inputs
            .var_os("MECH_REUSE_ADMITTED_INPUT_WORD_LENGTHS")
            .is_some()
        {
            cfg_cleanup::admitted_spans::admit_word_length(
                &mut context.func,
                &loads,
                &mut entry_spans,
            );
        }
        if !entry_spans.is_empty() {
            if entry_spans
                .iter()
                .any(|span| span.window_checks_removed != 0)
            {
                context
                    .compute_flowgraph_and_cleanup(module.isa())
                    .map_err(backend)?;
            } else {
                context.flowgraph();
            }
            context.verify(module.isa()).map_err(backend)?;
        }
    }
    if !observe
        && let Some(private) = private.filter(|contract| contract.permits(proof))
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COMPACT_SCHEDULE_IMMUTABLE_WORDS")
            .is_some_and(|scope| scope == "all" || scope == symbol.as_str())
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let views = private
            .immutable_fixed_arrays(proof)
            .into_iter()
            .filter_map(|array| {
                Some(View {
                    array,
                    pointer_word: packet.iter().position(|&word| word == proof.view(array))?,
                    length_word: packet
                        .iter()
                        .position(|&word| word == proof.view(array) + 1)?,
                    width: proof.arrays[array].width,
                    literal: None,
                })
            })
            .collect::<Vec<_>>();
        let moved = if compiler_inputs
            .var_os("MECH_COMPACT_DELAY_IMMUTABLE_WORDS")
            .is_some()
        {
            cfg_cleanup::immutable_word_reads::schedule_delayed(module, context, &loads, &views)?
        } else {
            cfg_cleanup::immutable_word_reads::schedule(module, context, &loads, &views)?
        };
        if moved != 0
            && compiler_inputs
                .var_os("MECH_COMPACT_REFINE_IMMUTABLE_WORDS")
                .is_some()
            && !entry_spans.is_empty()
        {
            let windows =
                cfg_cleanup::admitted_spans::refine_windows(context, &loads, &mut entry_spans);
            let lengths = if compiler_inputs
                .var_os("MECH_REUSE_ADMITTED_INPUT_WORD_LENGTHS")
                .is_some()
            {
                cfg_cleanup::admitted_spans::admit_word_length(
                    &mut context.func,
                    &loads,
                    &mut entry_spans,
                )
            } else {
                0
            };
            if windows != 0 || lengths != 0 {
                context
                    .compute_flowgraph_and_cleanup(module.isa())
                    .map_err(backend)?;
            }
            eprintln!(
                "{symbol} immutable word guards refined: windows={windows}, lengths={lengths}"
            );
        }
        if moved != 0 {
            context.verify(module.isa()).map_err(backend)?;
        }
        eprintln!("{symbol} immutable words scheduled: {moved}");
    }
    let diagnostic_routes = |context: &Context, stage: &str, anchors: &[super::super::checked_entry::resources::LoopAnchor]| {
        if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE")
            && !anchors.is_empty()
        {
            let dir = std::path::PathBuf::from(dir);
            let checkpoint = anchors.iter().map(|anchor| {
                (anchor.source, anchor.header, anchor.latch, context.func.layout.inst_block(anchor.latch))
            }).collect::<Vec<_>>();
            let _ = std::fs::write(dir.join(format!("{stage}-{symbol}.clif")), context.func.to_string());
            eprintln!("{symbol} {stage}: {checkpoint:?}");
        }
    };
    diagnostic_routes(context, "before-jumps", &report.loop_anchors);
    if !observe
        && private.is_some()
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COMPACT_SKIP_EMPTY_JUMPS")
            .is_some_and(|scope| scope == "vector" || scope == "all")
    {
        let count = forward_phase_jumps(context, module.isa(), &mut report.loop_anchors, |f, record| {
            cfg_cleanup::empty_jumps::forward_with(f, record)
        })?;
        eprintln!("{symbol} forwarded empty jumps: {count}");
        diagnostic_routes(context, "after-empty-jumps", &report.loop_anchors);
    }
    if !observe
        && private.is_some()
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COMPACT_FORWARD_ARGUMENT_JUMPS")
            .is_some_and(|scope| scope == "vector" || scope == "all")
    {
        let count = forward_phase_jumps(context, module.isa(), &mut report.loop_anchors, |f, record| {
            cfg_cleanup::argument_jumps::forward_with(f, record)
        })?;
        eprintln!("{symbol} forwarded argument jumps: {count}");
        diagnostic_routes(context, "after-argument-jumps", &report.loop_anchors);
    }
    if !observe
        && private.is_some()
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COMPACT_COALESCE_IDENTICAL_ARGUMENTS")
            .is_some_and(|scope| scope == "vector" || scope == "all")
    {
        let removed =
            cfg_cleanup::coalesce_identical_join_arguments(&controls, context, module.isa())?;
        eprintln!("{symbol} coalesced identical arguments: {removed}");
        if removed != 0
            && let Ok(mode) = compiler_inputs.var("MECH_COMPACT_REFINE_COALESCED_ARGUMENTS")
        {
            let mut jumps = 0;
            if matches!(mode.as_str(), "transport" | "all") {
                jumps = forward_phase_jumps(context, module.isa(), &mut report.loop_anchors, |f, record| {
                    cfg_cleanup::argument_jumps::forward_with(f, record)
                })?;
            }
            let predicates = if matches!(mode.as_str(), "predicates" | "all") {
                cfg_cleanup::refine_current_predicates(&controls, context, module.isa())?
                    .removed_branches
            } else {
                0
            };
            let widths = if matches!(mode.as_str(), "widths" | "all") {
                cfg_cleanup::fold_proved_widths(&controls, context, module.isa())?
            } else {
                0
            };
            eprintln!(
                "{symbol} after coalescing: {jumps} jumps, {predicates} predicates, {widths} widths"
            );
        }
        if removed != 0
            && controls.enabled(OptimizationPass::ScalarSelects)
            && compiler_inputs
                .var_os("MECH_COMPACT_LATE_PHASE_SELECTS")
                .is_some_and(|target| target == "all" || target == symbol.as_str())
        {
            let selected = select_phase_choices(compiler_inputs, &mut context.func);
            if selected != 0 {
                context.flowgraph();
                context
                    .eliminate_unreachable_code(module.isa())
                    .map_err(backend)?;
                context.verify(module.isa()).map_err(backend)?;
            }
            eprintln!("{symbol} late scalar choices folded: {selected}");
            if selected != 0
                && compiler_inputs
                    .var_os("MECH_COMPACT_REFINE_SELECTED_VALUES")
                    .is_some_and(|target| target == "all" || target == symbol.as_str())
            {
                let ranges =
                    cfg_cleanup::fold_selected_value_ranges(&controls, context, module.isa())?;
                eprintln!("{symbol} selected value guards folded: {ranges}");
            }
        }
    }
    if !observe
        && cleanup.enabled
        && private.is_some()
        && vectors.is_some()
        && let Ok(mode) = compiler_inputs.var("MECH_COMPACT_NORMALIZE_INDEXED_ADDRESSES")
        && matches!(mode.as_str(), "local" | "hoisted")
    {
        let changed =
            cfg_cleanup::indexed_addresses::normalize(&mut context.func, mode == "hoisted");
        context.verify(module.isa()).map_err(backend)?;
        eprintln!("{symbol} indexed addresses normalized: {changed}");
    }
    if !observe && cleanup.enabled && private.is_some() && vectors.is_some() {
        // Packet and scalar-choice rewrites can leave an incoming edge with
        // enough information to bypass a later pure branch in this phase.
        if phase_selected(
            compiler_inputs,
            "MECH_COMPACT_FORWARD_PHASE_ROUTES",
            &symbol,
        ) {
            diagnostic_routes(context, "before-late-routes", &report.loop_anchors);
            let isa = module.isa();
            let ((loops, routes), forward) = with_forwarded_phase_loops(
                context,
                &mut report.loop_anchors,
                |context| {
                    let mut sequence = cfg_cleanup::RouteSequence::new(
                        &controls, context, isa, cfg_cleanup::RouteCleanup::Ordered,
                    );
                    let loops = sequence.thread_loops()?;
                    let routes = sequence.forward_identity(cfg_cleanup::IdentityRouteOptions::default())?;
                    let forward = loops.rewrites.into_iter().chain(routes.rewrites).collect();
                    Ok(((loops.threaded_edges, routes.threaded_edges), forward))
                },
            )?;
            report_forwarded_phase_loops(context, &symbol, "late-routes", forward);
            if compiler_inputs
                .var_os("MECH_INSPECT_OPTIMIZED_PHASE_CLIF")
                .is_some()
            {
                eprintln!(
                    "{symbol} forwarded late routes: {} loop edges, {} acyclic edges",
                    loops, routes
                );
            }
        }
        if module.isa().name() == "aarch64"
            && compiler_inputs
                .var_os("MECH_COMPACT_PHASE_BRANCH_ON_ZERO")
                .is_some_and(|target| target == "all" || target == symbol.as_str())
        {
            context.func.aarch64_branch_on_zero = true;
        }
        if module.isa().name() == "aarch64"
            && compiler_inputs
                .var_os("MECH_COMPACT_FOLD_SINGLE_USE_CSET")
                .is_some_and(|target| target == "all" || target == symbol.as_str())
        {
            context.func.aarch64_fold_single_use_cset = true;
        }
        if module.isa().name() == "aarch64"
            && compiler_inputs
                .var_os("MECH_COMPACT_CCMP_LITERAL_CONSTANTS")
                .is_some_and(|target| target == "all" || target == symbol.as_str())
        {
            context.func.aarch64_ccmp_literal_constants = true;
        }
        if compiler_inputs
            .var_os("MECH_COMPACT_REFINE_PHASE_PREDICATES")
            .is_some_and(|target| target == "all" || target == symbol.as_str())
        {
            let report = cfg_cleanup::refine_current_predicates(&controls, context, module.isa())?;
            if compiler_inputs
                .var_os("MECH_INSPECT_OPTIMIZED_PHASE_CLIF")
                .is_some()
            {
                eprintln!(
                    "{symbol} refined late predicates: {}",
                    report.removed_branches
                );
            }
        }
        if module.isa().name() == "aarch64"
            && let Ok(selection) = compiler_inputs.var("MECH_COMPACT_CARRY_BRANCH_OUTCOMES")
        {
            let (target, thread) = selection
                .strip_prefix("thread:")
                .map_or((selection.as_str(), false), |target| (target, true));
            if target == "all" || target == symbol.as_str() {
                let isa = module.isa();
                let joins = cfg_cleanup::carry_branch_outcomes(context, isa, thread)?;
                context.func.aarch64_branch_on_negated_disjunction = true;
                let routes = if thread && joins != 0 {
                    cfg_cleanup::forward_identity_routes(&controls, context, isa)?.threaded_edges
                } else {
                    0
                };
                if compiler_inputs
                    .var_os("MECH_INSPECT_OPTIMIZED_PHASE_CLIF")
                    .is_some()
                {
                    eprintln!(
                        "{symbol} carried branch outcomes to {joins} joins and forwarded {routes} routes"
                    );
                }
            }
        }
    }
    if !observe
        && cleanup.enabled
        && private.is_some()
        && vectors.is_some()
        && module.isa().name() == "aarch64"
        && compiler_inputs
            .var("MECH_COMPACT_HOIST_PREFETCH_BASES")
            .as_deref()
            == Ok("1")
    {
        context.func.aarch64_hoist_prefetch_bases = true;
    }
    if !observe
        && cleanup.enabled
        && vectors.is_some()
        && prepared.metadata().parallel.regions.is_empty()
        && phase_selected(
            compiler_inputs,
            "MECH_COMPACT_REUSE_WORD_MISMATCH_ORDER",
            &symbol,
        )
        && !phase_cleanup.equality.word_mismatches.is_empty()
        && let Some(private) = private.filter(|contract| contract.permits(proof))
    {
        let (forwarded, reversed) = reuse_phase_compared_reads(
            compiler_inputs,
            context,
            proof,
            region,
            private,
            input_words,
            ComparedReads::Words(
                &phase_cleanup.equality.word_mismatches,
                compiler_inputs
                    .var_os("MECH_COMPACT_WORD_MISMATCH_EXTRACT")
                    .is_none(),
            ),
        )?;
        if forwarded != 0 {
            context.verify(module.isa()).map_err(backend)?;
        }
        eprintln!("{symbol} forwarded word mismatches: {forwarded}, reversed: {reversed}");
    }
    if let Some(floors) = zero_store_floors {
        context.flowgraph();
        let mut fusions = Vec::new();
        let zeroes = cfg_cleanup::packed_halfword_reads::fold_zero_stores(
            &mut context.func,
            &context.cfg,
            &context.domtree,
            &floors,
            |fusion| fusions.push(fusion),
        );
        for fusion in fusions {
            super::super::checked_entry::resources::PhaseAccess::fuse_halfwords(context, accesses, fusion)?;
        }
        if zeroes != 0 {
            packed_halfword_stores += zeroes;
            context.verify(module.isa()).map_err(backend)?;
        }
        if compiler_inputs
            .var_os("MECH_INSPECT_OPTIMIZED_PHASE_CLIF")
            .is_some()
        {
            eprintln!("{symbol} admitted zero-store byte bounds: {floors:?}");
            eprintln!("{symbol} packed private zero stores: {zeroes}");
        }
    }
    if !observe
        && cleanup.enabled
        && no_growth.is_none()
        && vectors.is_some()
        && private.is_some_and(|contract| contract.permits(proof))
        && compiler_inputs
            .var_os("MECH_COMPACT_ADMIT_DECREASING_INDICES")
            .is_some_and(|target| target == "all" || target == symbol.as_str())
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let lengths = proof
            .arrays
            .iter()
            .enumerate()
            .filter_map(|(array, view)| {
                (view.writable
                    && !view.appends
                    && view.width == 4
                    && proof.capacity(array).is_none())
                .then(|| packet.binary_search(&(proof.view(array) + 1)).ok())
                .flatten()
            })
            .collect();
        if let Some(span) =
            cfg_cleanup::admitted_spans::fold_decreasing_indices(context, &loads, &lengths)
        {
            context
                .compute_flowgraph_cleanup_and_verify(module.isa())
                .map_err(backend)?;
            eprintln!(
                "{symbol} admitted decreasing indices: {} checks",
                span.checks_removed
            );
            entry_spans.push(span);
        }
    }
    let mut entry_halfwords = Vec::new();
    if !observe
        && cleanup.enabled
        && no_growth.is_none()
        && vectors.is_some()
        && entry_spans.iter().any(|span| span.begin_word.is_some())
        && private.is_some_and(|contract| contract.permits(proof))
        && compiler_inputs
            .var_os("MECH_COMPACT_ADMIT_CARRIED_HALFWORDS")
            .is_some_and(|target| target == "all" || target == symbol.as_str())
        && let Some(loads) = phase_storage::input_word_loads(&context.func, input_words)
    {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let captures = loads
            .into_iter()
            .filter_map(|(value, (_, at))| {
                (packet.get(at).copied()? < proof.scalar_words).then_some((value, at))
            })
            .collect();
        context.compute_cfg();
        entry_halfwords = cfg_cleanup::admit_loop_masks(&mut context.func, &context.cfg, &captures);
    }
    if !observe
        && cleanup.enabled
        && vectors.is_some()
        && !entry_spans.is_empty()
        && private.is_some_and(|contract| contract.permits(proof))
        && phase_selected(
            compiler_inputs,
            "MECH_COMPACT_SPECIALIZE_TAGGED_STORE_TAILS",
            &symbol,
        )
    {
        // Only the already-admitted tail is eligible for specialization.
        let isa = module.isa();
        let mut copies = Vec::new();
        let tails = cfg_cleanup::specialize_tagged_store_tails(context, isa, |source, selected| {
            copies.push((source, selected));
        })?;
        if *production {
            super::super::checked_entry::resources::PhaseAccess::tagged_store_copies(context, accesses, &copies)?;
        }
        let routes = if tails != 0
            && phase_selected(
                compiler_inputs,
                "MECH_COMPACT_FORWARD_PHASE_ROUTES",
                &symbol,
            ) {
            cfg_cleanup::forward_identity_routes_from(&controls, context, isa, None, true)?
                .threaded_edges
        } else {
            0
        };
        if compiler_inputs
            .var_os("MECH_INSPECT_OPTIMIZED_PHASE_CLIF")
            .is_some()
        {
            eprintln!(
                "{symbol} specialized tagged store tails: {tails}, forwarded routes: {routes}"
            );
        }
    }
    let packed_input = if pack_input {
        phase_storage::pack_used_input_words(&mut context.func, input_words)
    } else {
        None
    };
    if let Some(path) = compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF") {
        let path = std::path::PathBuf::from(path);
        if path.file_stem().is_some_and(|name| name == symbol.as_str()) {
            std::fs::write(&path, context.func.display().to_string()).map_err(backend)?;
            std::fs::write(path.with_extension("proof.txt"), format!("{proof:#?}"))
                .map_err(backend)?;
        }
    }
    let vcode_path = compiler_inputs
        .var_os("MECH_INSPECT_PHASE_VCODE")
        // Keep register-profile capture on the normal refused-general and
        // preparation route. The older VCode probe observes the general IR.
        .or_else(|| compiler_inputs.var_os("MECH_INSPECT_PHASE_REGISTER_PROFILE"))
        .map(std::path::PathBuf::from)
        .filter(|path| path.file_stem().is_some_and(|name| name == symbol.as_str()));
    if vcode_path.is_some() {
        context.set_disasm(true);
    }
    let checked_regions = if !observe
        && let Ok(manifest) = compiler_inputs.var("MECH_COMPACT_PHASE_CONTROLLER_WINDOWS")
        && let Some(windows) = manifest
            .strip_prefix(&symbol)
            .and_then(|prefix| prefix.strip_prefix('@'))
    {
        let (base, windows) = windows
            .split_once('@')
            .ok_or_else(|| backend("expected phase region identifier base"))?;
        let families = checked_region_discovery::phase_candidates(
            &context.func,
            windows,
            base.parse().map_err(backend)?,
        )?;
        let checked = checked_traversals::share_phase_regions(
            compiler_inputs,
            module,
            &mut context.func,
            families,
            checked_traversals::CaptureBindings::capture(compiler_inputs),
        )?;
        if checked.is_some() {
            context.flowgraph();
            context.verify(module.isa()).map_err(backend)?;
        }
        checked
    } else {
        None
    };
    context.func.forward_spill_reloads = !observe
        && private.is_some()
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COMPACT_FORWARD_PHASE_SPILLS")
            .is_some_and(|phase| phase == symbol.as_str());
    if !observe
        && vectors.is_some()
        && private.is_some_and(|phase| phase.permits(proof) && phase.handoffs.is_empty())
        && proof.result.direct_array() == Some(0)
        && matches!(proof.arrays.as_slice(), [view] if view.writable && view.width == 4 && !view.appends)
        && input_words == 8
        && output_words == 11
        && fixed_count == 1
        && module.isa().name() == "aarch64"
        && entry_spans
            .iter()
            .any(|span| span.begin_word.is_none() && span.end_word == 0 && span.length_word == 3)
        && compiler_inputs
            .var_os("MECH_COMPACT_NATIVE_GAP_SORT")
            .is_some()
        && let Some(sort) = gap_proof::prove(&context.func)
    {
        let scratch = compiler_inputs
            .var_os("MECH_COMPACT_SORT_SNAPSHOT_SCRATCH")
            .is_some();
        let mut signature = module.make_signature();
        signature
            .params
            .extend(vec![AbiParam::new(types::I64); if scratch { 4 } else { 3 }]);
        signature.returns.push(AbiParam::new(types::I64));
        let name = if scratch {
            "mech_compact_sort_gapped_u32_with_scratch"
        } else {
            "mech_compact_sort_gapped_u32"
        };
        let kernel = module
            .declare_function(name, Linkage::Import, &signature)
            .map_err(backend)?;
        let target = module.declare_func_in_func(kernel, &mut context.func);
        let mut arguments = Vec::with_capacity(4);
        if scratch {
            let entry = context
                .func
                .layout
                .entry_block()
                .expect("numeric phase entry");
            arguments.push(context.func.dfg.block_params(entry)[0]);
        }
        arguments.extend([sort.data, sort.length, sort.gaps]);
        let mut cursor = FuncCursor::new(&mut context.func).at_inst(sort.entry);
        let call = cursor.ins().call(target, &arguments);
        let sorted = cursor.func.dfg.first_result(call);
        let lists = &cursor.func.dfg.value_lists;
        let original = sort.original.block(lists);
        let args = sort.original.args(lists).collect::<Vec<_>>();
        cursor
            .func
            .dfg
            .replace(sort.entry)
            .brif(sorted, sort.success, &[], original, &args);
        if *production && !scratch {
            let source = report.loop_anchors.iter().find(|anchor| anchor.header == sort.header)
                .ok_or_else(|| backend("gap sort lacks its certified source loop"))?.source;
            let site = u32::try_from(header).map_err(|_| backend("gap sort source identity overflows"))?;
            *gap_sort = Some(super::super::checked_entry::resources::GapSortCall::new(
                call, kernel, sort.entry, source, site,
            ));
        }
        context.flowgraph();
        context.verify(module.isa()).map_err(backend)?;
        eprintln!("{symbol} verified native gapped sort");
    }
    if byte_scatter {
        let packet = numeric_minimal::input_words(proof, region.tail.carrier().get())?;
        let physical_word = |word| {
            let original = packet.iter().position(|&candidate| candidate == word)?;
            packed_input
                .as_ref()
                .map_or(Some(original), |kept| kept.binary_search(&original).ok())
        };
        let input_extent = packed_input.as_ref().map_or(input_words, Vec::len);
        let view_word = |writable| {
            let array = proof
                .arrays
                .iter()
                .position(|view| view.writable == writable)?;
            let view = proof.view(array);
            let ptr = physical_word(view)?;
            (physical_word(view + 1)? == ptr + 1).then_some(ptr)
        };
        if let (Some(src), Some(dst)) = (view_word(false), view_word(true))
            && let Some(scatter) =
                gap_proof::byte_scatter::prove(&context.func, input_extent, src, dst)
        {
            let scope = report.loop_anchors.iter().find(|anchor| anchor.header == scatter.header(&context.func))
                .map(|anchor| anchor.source);
            let certified = scope.is_some_and(|scope| scatter.source_effects.into_iter().enumerate().all(|(lane, instruction)| {
                accesses.iter().any(|effect| effect.is_byte_effect(scope, instruction, lane == 1))
            }));
            if !*production || certified {
                let group = gap_proof::byte_scatter::lower(&mut context.func, scatter);
                if *production {
                    let source = scope.expect("proved grouped byte access scope");
                    let site = u32::try_from(header).map_err(|_| backend("grouped byte scatter source overflows"))?;
                    for (lane, instruction) in group.effects.into_iter().enumerate() {
                        let access = super::super::checked_entry::resources::PhaseAccessAnchor::grouped(
                            &context.func, site, Some(source), lane, instruction,
                        )?;
                        accesses.push(access.observe(context));
                    }
                    context.observe_pruning(group.latch);
                    report.loop_anchors.push(super::super::checked_entry::resources::LoopAnchor {
                        source, header: group.header, latch: group.latch, segment: true, fixed_visits: None,
                    });
                }
                context.flowgraph();
                context.verify(module.isa()).map_err(backend)?;
                eprintln!("{symbol} verified checked byte scatter");
            }
        }
    }
    if nonzero_pack && let Some(pack) = gap_proof::nonzero_pack::prove(&context.func) {
        let selection = gap_proof::nonzero_pack_emit::lower(&mut context.func, pack);
        if *production {
            selected_memory_variant(context, report, accesses, header, selection.header, selection.latch, true, selection.accesses)?;
        }
        context.flowgraph();
        context.verify(module.isa()).map_err(backend)?;
        eprintln!("{symbol} verified stable nonzero U32 pack");
    }
    if bounded_tree && let Some(tree) = gap_proof::tree::prove(&context.func) {
        let selection = gap_proof::tree_emit::lower(&mut context.func, tree);
        if *production {
            selected_memory_variant(context, report, accesses, header, selection.header, selection.latch, false, selection.accesses)?;
        }
        context.flowgraph();
        context.verify(module.isa()).map_err(backend)?;
        eprintln!("{symbol} verified bounded U32 tree");
    }
    if bounded_price && let Some(blend) = gap_proof::price::prove(&context.func) {
        let selection = gap_proof::price_emit::lower(&mut context.func, blend);
        if *production {
            let site = u32::try_from(header).map_err(backend)?;
            let source = report.loop_anchors.iter().find(|anchor| anchor.header == report.machine_header)
                .map(|anchor| anchor.source).ok_or_else(|| backend("grouped pricing lacks its original source loop"))?;
            for (lane, instruction) in selection.accesses.into_iter().enumerate() {
                let access = super::super::checked_entry::resources::PhaseAccessAnchor::grouped(
                    &context.func, site, Some(source), lane, instruction,
                )?;
                accesses.push(access.observe(context));
            }
            for (header, latch, visits) in selection.backedges {
                context.observe_pruning(latch);
                report.loop_anchors.push(super::super::checked_entry::resources::LoopAnchor {
                    source, header, latch, segment: false,
                    fixed_visits: Some(super::super::checked_entry::resources::FixedLoop::Variant(visits)),
                });
            }
        }
        context.flowgraph();
        context.verify(module.isa()).map_err(backend)?;
        eprintln!("{symbol} verified bounded packed price blend");
    }
    if code_prices && let Some(codes) = gap_proof::price::code_prices(&context.func) {
        let selection = gap_proof::price_emit::lower_codes(&mut context.func, codes);
        if *production {
            selected_memory_variant(context, report, accesses, header, selection.header, selection.latch, false, selection.accesses)?;
        }
        context.flowgraph();
        context.verify(module.isa()).map_err(backend)?;
        eprintln!("{symbol} verified grouped code prices");
    }
    if !observe && vectors.is_some() && module.isa().name() == "aarch64" {
        if *production && cleanup.enabled && module.isa().endianness() == ir::Endianness::Little {
            let masks = cfg_cleanup::prefix_masks::fold(&mut context.func);
            if masks != 0 {
                context.verify(module.isa()).map_err(backend)?;
                eprintln!("{symbol} complemented prefix masks: {masks}");
            }
            let groups = cfg_cleanup::sliding_products::fold(context);
            if groups != 0 {
                context.verify(module.isa()).map_err(backend)?;
                eprintln!("{symbol} grouped sliding products: {groups}");
            }
        }
        if private.is_some() {
            phase_layout::apply_fp_spill_cache(compiler_inputs, context, &symbol)
                .map_err(backend)?;
        }
        phase_layout::apply(compiler_inputs, selected_profiles, context, &symbol)
            .map_err(backend)?;
    }
    if !observe
        && cleanup.enabled
        && phase_selected(
            compiler_inputs,
            "MECH_COMPACT_FOLD_PHASE_CHECKED_ARITHMETIC",
            &symbol,
        )
    {
        context.compute_cfg();
        let carries =
            cfg_cleanup::checked_adds::fold_lowered_carries(&mut context.func, &context.cfg);
        let products =
            cfg_cleanup::checked_adds::fold_zero_high_products(&mut context.func, &context.cfg);
        if carries != 0 || products != 0 {
            context.verify(module.isa()).map_err(backend)?;
        }
        if compiler_inputs
            .var_os("MECH_INSPECT_OPTIMIZED_PHASE_CLIF")
            .is_some()
        {
            eprintln!(
                "{symbol} proved checked arithmetic: {carries} carry tests, {products} high products"
            );
        }
    }
    prepare_body(compiler_inputs, module.isa(), context)?;
    if !observe && vectors.is_some() {
        phase_layout::apply_register_weights(compiler_inputs, selected_profiles, context, &symbol)
            .map_err(backend)?;
    }
    // Inspect the actual prepared body without requesting the general observed
    // pipeline or changing disassembly, compilation sharing, or admission.
    if let Some(path) = compiler_inputs
        .var_os("MECH_INSPECT_OPTIMIZED_PHASE_CLIF")
        .map(std::path::PathBuf::from)
        .filter(|path| path.file_stem().is_some_and(|name| name == symbol.as_str()))
    {
        std::fs::write(path, context.func.display().to_string()).map_err(backend)?;
    }
    let entry_bounds = entry_bounds(proof, &report.phase_entry_bounds);
    let (ready, facts) = built.into_ready(function);
    let details = finish_details(
        facts,
        phase_cleanup,
        SummaryInput {
            entry_bounds,
            header,
            exit: region.tail.exit(),
            symbol,
            input_words,
            output_words,
            fixed_count,
            actual_unit_append_growth: no_growth.is_none(),
            checked_regions,
            selected_output_words: selected_output.map(BTreeSet::len),
            packed_input,
            unsigned_guards,
            packed_halfword_stores,
            admitted_index_guards,
            entry_spans,
            entry_halfwords,
            guarded_lengths,
            seeded,
        },
        future_write_hints,
        histogram,
        bounded_histogram,
        composed,
        vcode_path,
    );
    Ok(General::Ready(Prepared {
        ready,
        details,
        #[cfg(test)]
        snapshot_alive: None,
    }))
}

struct SummaryInput {
    entry_bounds: Vec<(usize, u64, bool)>,
    header: usize,
    exit: u32,
    symbol: String,
    input_words: usize,
    output_words: usize,
    fixed_count: usize,
    actual_unit_append_growth: bool,
    checked_regions: Option<serde_json::Value>,
    selected_output_words: Option<usize>,
    packed_input: Option<Vec<usize>>,
    unsigned_guards: usize,
    packed_halfword_stores: usize,
    admitted_index_guards: usize,
    entry_spans: Vec<cfg_cleanup::admitted_spans::Admission>,
    entry_halfwords: Vec<usize>,
    guarded_lengths: Vec<(usize, u64)>,
    seeded: Option<cfg_cleanup::grouped_histogram::seeded::Seeded>,
}

fn finish_details(
    facts: numeric_compact::Report,
    phase_cleanup: PhaseCleanup,
    input: SummaryInput,
    future_write_hints: Vec<cfg_cleanup::future_store::Hint>,
    histogram: Option<(cfg_cleanup::grouped_histogram::Admission, serde_json::Value)>,
    bounded_histogram: Option<(
        Option<cfg_cleanup::bounded_byte_histogram::Admission>,
        serde_json::Value,
    )>,
    composed: Option<Composed>,
    vcode_path: Option<std::path::PathBuf>,
) -> Details {
    let SummaryInput {
        entry_bounds,
        header,
        exit,
        symbol,
        input_words,
        output_words,
        fixed_count,
        actual_unit_append_growth,
        checked_regions,
        selected_output_words,
        packed_input,
        unsigned_guards,
        packed_halfword_stores,
        admitted_index_guards,
        entry_spans,
        entry_halfwords,
        guarded_lengths,
        seeded,
    } = input;
    let PhaseCleanup {
        bit_counts,
        cleanup,
        equality,
        threaded,
        vector_predicates,
        width_guards,
        window_bounds,
        append_previous: _,
    } = phase_cleanup;
    let report = facts;
    let ordered_folds = report.ordered_folds;
    let direct_private_maps = report.direct_private_maps;
    let rectangular_finite_budget = report.rectangular_finite_budget;
    let persistent_bank_count = report.persistent_bank_count;
    let contiguous_row_folds = report.contiguous_row_folds;
    let paired_row_updates = report.paired_row_updates;
    let paired_row_solves = report.paired_row_solves;
    let opposing_vector_folds = report.opposing_vector_folds;
    let cell_windows = report.cell_windows;
    let row_runs = report.row_runs;
    let conditional_folds = report.conditional_folds;
    let reflected_maps = report.reflected_maps;
    let pack_sites = report.read_pack_sites;
    let read_guards = report.proven_scalar_read_guards;
    let write_guards = report.proven_scalar_write_guards;
    let reused_reads = report.reused_scalar_reads;
    let reused_operands = report.reused_scalar_operands;
    let changed_writes = report.proven_changed_writes;
    let private_writes = report.private_write_sites;
    let span_summary = (!entry_spans.is_empty()).then(|| serde_json::json!(entry_spans));
    let halfword_summary =
        (!entry_halfwords.is_empty()).then(|| serde_json::json!(entry_halfwords));
    let histogram_shape = histogram
        .as_ref()
        .map(|(admission, _)| Histogram::Packed(*admission))
        .or_else(|| {
            bounded_histogram
                .as_ref()
                .and_then(|(admission, _)| admission.map(Histogram::Bytes))
        });
    let finish_report: FinishReport = Box::new(move |compiled, entry_bounds| {
        let mut summary = serde_json::json!({"read_pack_sites":pack_sites,"wider_equal_loops":equality.wider,"private_write_sites":private_writes,"proven_changed_writes":changed_writes,"phase_entry_bounds":entry_bounds,"header":header,"exit":exit,"symbol":symbol,
        "code_bytes":compiled.code_info().total_size,"stack_bytes":compiled_stack_bytes(&compiled.buffer)?,
        "input_words":input_words,"output_words":output_words,
        "fixed_writable_capacities":fixed_count,"fixed_length_entry_gate":fixed_count != 0,
        "actual_unit_append_growth":actual_unit_append_growth,"unique_writable_owner_gate":true,"cleanup":cleanup});
        if !reflected_maps.is_empty() {
            summary["reflected_maps"] = serde_json::json!(reflected_maps.iter().map(|&(site, header, elements)| {
                serde_json::json!({"site":site,"source_header":header,"bank_elements":elements,"publication":"load old partner pair before either write"})
            }).collect::<Vec<_>>());
        }
        if !conditional_folds.is_empty() {
            summary["ordered_conditional_folds"] = serde_json::json!(conditional_folds);
        }
        if !row_runs.is_empty() {
            summary["row_runs"] = serde_json::json!(row_runs);
        }
        if !cell_windows.is_empty() {
            summary["cell_windows"] = serde_json::json!(cell_windows);
        }
        if !contiguous_row_folds.is_empty() {
            summary["contiguous_row_folds"] = serde_json::json!(contiguous_row_folds);
        }
        if let Some(sites) = paired_row_updates {
            summary["paired_row_updates"] = serde_json::json!(sites);
        }
        if let Some(sites) = paired_row_solves {
            summary["paired_row_solves"] = serde_json::json!(sites);
        }
        if !opposing_vector_folds.is_empty() {
            summary["opposing_vector_folds"] = serde_json::json!(opposing_vector_folds);
        }
        if let Some(steps) = rectangular_finite_budget {
            summary["rectangular_finite_budget"] = serde_json::json!(steps);
        }
        if persistent_bank_count > 0 {
            summary["finite_banks_checked_at_publication"] = serde_json::json!(persistent_bank_count);
        }
        if !direct_private_maps.is_empty() {
            summary["direct_private_maps"] = serde_json::json!(direct_private_maps.iter().map(
                |&(site, bank, cells, placement)| serde_json::json!({
                    "site": site, "bank": bank, "cells": cells, "placement": placement,
                })
            ).collect::<Vec<_>>());
        }
        if !ordered_folds.is_empty() {
            summary["ordered_folds"] = serde_json::json!(ordered_folds.iter().map(|&(site, header, maximum)| {
                serde_json::json!({"site":site,"source_header":header,"maximum_terms":maximum})
            }).collect::<Vec<_>>());
        }
        if admitted_index_guards != 0 {
            summary["admitted_masked_index_guards"] = serde_json::json!(admitted_index_guards);
        }
        if let Some(checked_regions) = checked_regions {
            summary["checked_regions"] = checked_regions;
        }
        if let Some(words) = selected_output_words {
            summary["selected_success_words"] = serde_json::json!(words);
        }
        if unsigned_guards != 0 {
            summary["unsigned_guards"] = serde_json::json!(unsigned_guards);
        }
        if packed_halfword_stores != 0 {
            summary["packed_halfword_stores"] = serde_json::json!(packed_halfword_stores);
        }
        summary["bit_counts"] = serde_json::json!(bit_counts);
        if let Some(hint) = future_write_hints.first() {
            summary["future_write_hint"] = serde_json::json!(hint);
        }
        if let Some(hint) = future_write_hints.get(1) {
            summary["second_future_write_hint"] = serde_json::json!(hint);
        }
        if let Some(report) = vector_predicates {
            summary["private_vector_predicates"] = serde_json::json!(report);
        }
        if width_guards != 0 {
            summary["proved_width_guards"] = serde_json::json!(width_guards);
        }
        if window_bounds != 0 {
            summary["shared_window_bounds"] = serde_json::json!(window_bounds);
        }
        if !equality.mismatch_forwarded.is_empty() {
            summary["forwarded_vector_mismatches"] = serde_json::json!(equality.mismatch_forwarded);
        }
        if !equality.word_probed.is_empty() {
            summary["first_word_equality_probes"] = serde_json::json!(equality.word_probed);
        }
        if !equality.word_reused.is_empty() {
            summary["word_reuse_loops"] = serde_json::json!(equality.word_reused);
        }
        if !equality.reused.is_empty() {
            summary["reused_shifted_equality_loops"] = serde_json::json!(equality.reused);
        }
        if !equality.prefixes.is_empty() {
            summary["forwarded_equality_ends"] = serde_json::json!(equality.prefixes);
        }
        if let Some(threaded) = threaded {
            summary["threaded_after_growth_isolation"] = serde_json::json!(threaded);
        }
        if !read_guards.is_empty() {
            summary["proven_scalar_read_guards"] = serde_json::json!(read_guards);
        }
        if !write_guards.is_empty() {
            summary["proven_scalar_write_guards"] = serde_json::json!(write_guards);
        }
        if !reused_reads.is_empty() {
            summary["reused_scalar_reads"] = serde_json::json!(reused_reads);
        }
        if !reused_operands.is_empty() {
            summary["reused_scalar_operands"] = serde_json::json!(reused_operands);
        }
        if let Some((_, histogram)) = histogram {
            summary["grouped_histogram"] = histogram;
        }
        if let Some((_, histogram)) = bounded_histogram {
            summary["bounded_byte_histogram"] = histogram;
        }
        if let Some(spans) = span_summary {
            summary["admitted_input_spans"] = spans;
        }
        if let Some(words) = halfword_summary {
            summary["admitted_input_halfwords"] = words;
        }

        Ok(summary)
    });
    Details {
        complete_columns: report.complete_columns,
        stencil_seeds: report.stencil_seeds,
        copies_seed_group: report.copies_seed_group,
        entry_bounds,
        entry_spans,
        entry_halfwords,
        guarded_lengths,
        histogram: histogram_shape,
        seeded,
        finish_report,
        composed,
        packed_input,
        vcode_path,
    }
}

#[cfg(all(test, target_arch = "aarch64"))]
#[path = "phase_layout_tests.rs"]
mod phase_layout_tests;

fn phase_ir<M: ResourceModule>(
    module: &mut M,
    code: CodePlan<'_>,
    region: &crate::native_artifact::program::prepare::tail::Region,
    signature: &Signature,
    controls: &CompilationControls,
    observe: bool,
    vectors: Option<&VectorContract>,
    private: Option<&PrivatePhase>,
    no_growth: Option<&NoGrowth>,
    selected_output: Option<&BTreeSet<usize>>,
    countdown: bool,
    error_origin_base: Option<usize>,
) -> Result<BuiltPhaseIr, NativeCompileError> {
    let report;
    let sites = module.production_sites().cloned();
    let mut context = module.make_context();
    context.func.signature = signature.clone();
    let mut fb = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut context.func, &mut fb);
        let begin = b.create_block();
        b.append_block_params_for_function_params(begin);
        b.switch_to_block(begin);
        let args = b.block_params(begin).to_vec();
        let zero = b.ins().iconst(types::I64, 0);
        let error = b.create_block();
        b.append_block_param(error, types::I64);
        b.set_cold_block(error);
        let done = b.create_block();
        let storage = Arrays::new(controls.inputs(), module, &mut b, args[0], observe)?;
        let native = numeric_minimal::Boundary::new(
            &mut b,
            args[1],
            args[2],
            code,
            region,
            Some(&storage),
            private,
            no_growth,
        )?
        .with_selected_output(selected_output);
        let native = if let Some(base) = error_origin_base {
            native.with_error_origin_base(base)
        } else {
            native
        };
        report = numeric_compact::emit(
            controls, &mut b, code, region, &native, vectors, private, no_growth, done, error,
            countdown, module.tracks_production_scopes(), sites.as_deref(),
        )?;
        b.switch_to_block(done);
        b.ins().return_(&[zero, zero]);
        b.switch_to_block(error);
        let status = b.block_params(error)[0];
        let at = b.ins().load(types::I64, MemFlags::new(), args[2], 0);
        b.ins().return_(&[status, at]);
        b.seal_all_blocks();
        b.finalize();
    }
    if !report.loop_anchors.is_empty() && let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
        let path = std::path::PathBuf::from(dir).join(format!("numeric-raw-{}-{}-{}.clif", report.header, u8::from(vectors.is_some()), u8::from(no_growth.is_some())));
        let _ = std::fs::write(path, context.func.to_string());
    }
    for anchor in &report.loop_anchors {
        context.observe_pruning(anchor.latch);
    }
    let accesses = report.production_accesses.iter().map(|anchor| anchor.observe(&mut context)).collect();
    Ok(BuiltPhaseIr {
        context, report, accesses, production: module.tracks_production_scopes(),
        production_sites: sites, histogram_calls: Vec::new(), gap_sort: None,
    })
}

pub(super) struct PhaseCleanup {
    bit_counts: usize,
    cleanup: CfgCleanup,
    equality: wide_equal::Outcome,
    threaded: Option<serde_json::Value>,
    vector_predicates: Option<serde_json::Value>,
    width_guards: usize,
    window_bounds: usize,
    append_previous: Option<crate::native_artifact::program::codegen::append_run::Previous>,
}

fn with_forwarded_phase_loops<T>(
    context: &mut Context,
    anchors: &mut Vec<super::super::checked_entry::resources::LoopAnchor>,
    optimize: impl FnOnce(&mut Context) -> Result<(T, Vec<cfg_cleanup::ForwardedRoute>), NativeCompileError>,
) -> Result<(T, Vec<(u32, ir::Inst)>), NativeCompileError> {
    let original = anchors.iter().filter_map(|anchor| {
        Some((*anchor, context.func.layout.inst_block(anchor.latch)?))
    }).collect::<Vec<_>>();
    let (report, routes) = optimize(context)?;
    let f = &context.func;
    let mut retained = Vec::new();
    for (original, latch) in original {
        let mut header_route = std::collections::BTreeSet::new();
        let mut at = original.header;
        while header_route.insert(at) {
            let Some(jump) = f.layout.first_inst(at) else { break };
            if f.layout.last_inst(at) != Some(jump) {
                break;
            }
            let ir::InstructionData::Jump { destination, .. } = f.dfg.insts[jump] else { break };
            at = destination.block(&f.dfg.value_lists);
        }
        for route in &routes {
            if !route.bypassed.contains(&latch)
                || !header_route.contains(&route.destination)
            {
                if route.bypassed.contains(&latch) && std::env::var_os("MECH_DIAGNOSTIC_ROUTE").is_some() {
                    eprintln!("compact-stage: source loop {} forwarded to {} from {} via {:?}", original.source, route.destination, original.header, route.bypassed);
                }
                continue;
            }
            let Some(from) = f.layout.inst_block(route.instruction) else { continue };
            if f.layout.last_inst(from) != Some(route.instruction)
                || !f.block_successors(from).any(|target| target == route.destination)
                || anchors.iter().any(|anchor| {
                    anchor.source == original.source && anchor.latch == route.instruction
                })
            {
                continue;
            }
            anchors.push(super::super::checked_entry::resources::LoopAnchor {
                source: original.source, header: route.destination, latch: route.instruction, segment: original.segment, fixed_visits: original.fixed_visits,
            });
            retained.push((original.source, route.instruction));
        }
    }
    for anchor in anchors {
        context.observe_pruning(anchor.latch);
    }
    Ok((report, retained))
}

// A proved first visit can take the body edge directly while the recurring
// visit still evaluates the old header's test. Keep the exact source segment
// on that recurring edge. The selected validator still checks its full region.
fn rebind_forwarded_entry(
    context: &mut Context,
    loops: &mut [super::super::checked_entry::resources::LoopAnchor],
    routes: &[cfg_cleanup::ForwardedRoute],
) {
    if routes.is_empty() || !loops.iter().any(|anchor| anchor.segment) {
        return;
    }
    context.flowgraph();
    let f = &context.func;
    for anchor in loops.iter_mut().filter(|anchor| anchor.segment) {
        let Some(old_latch) = f.layout.inst_block(anchor.latch) else { continue };
        if f.layout.last_inst(old_latch) != Some(anchor.latch)
            || context.domtree.block_dominates(anchor.header, old_latch)
            || !f.block_successors(old_latch).any(|target| target == anchor.header)
        {
            continue;
        }
        let Some(test) = f.layout.last_inst(anchor.header) else { continue };
        let mut targets = routes.iter().filter_map(|route| {
            let from = f.layout.inst_block(route.instruction)?;
            let to = route.destination;
            (route.bypassed.contains(&anchor.header)
                && f.layout.last_inst(from) == Some(route.instruction)
                && f.block_successors(from).any(|target| target == to)
                && f.block_successors(anchor.header).any(|target| target == to)
                && context.domtree.block_dominates(to, old_latch)
                && !context.domtree.block_dominates(to, from))
                .then_some(to)
        });
        if let Some(header) = targets.next()
            && targets.all(|target| target == header)
        {
            anchor.header = header;
            anchor.latch = test;
        } else if std::env::var_os("MECH_DIAGNOSTIC_ROUTE").is_some() {
            eprintln!("compact-stage: forwarded entry for scope {} at {} has no retained route to its latch {}",
                anchor.source, anchor.header, old_latch);
        }
    }
    for anchor in loops {
        context.observe_pruning(anchor.latch);
    }
}

fn report_forwarded_phase_loops(
    context: &Context, symbol: &str, stage: &str, retained: Vec<(u32, ir::Inst)>,
) {
    if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE")
        && symbol.starts_with("mech_compact_numeric_")
    {
        let dir = std::path::PathBuf::from(dir);
        let _ = std::fs::write(dir.join(format!("{stage}-{symbol}.clif")), context.func.to_string());
        eprintln!("{symbol} {stage}: retained source backedges {retained:?}");
    }
}

fn forward_phase_jumps(
    context: &mut Context,
    isa: &dyn TargetIsa,
    anchors: &mut Vec<super::super::checked_entry::resources::LoopAnchor>,
    forward: impl FnOnce(&mut ir::Function, &mut dyn FnMut(ir::Inst, ir::Inst, ir::Block, ir::Block)) -> usize,
) -> Result<usize, NativeCompileError> {
    let mut replacements = std::collections::BTreeMap::<ir::Inst, Vec<(ir::Inst, ir::Block)>>::new();
    let changed = forward(&mut context.func, &mut |edge, through, from, to| {
        for anchor in anchors.iter_mut() {
            if anchor.latch == edge && anchor.header == from {
                anchor.header = to;
            }
        }
        if !anchors.is_empty() {
            replacements.entry(through).or_default().push((edge, to));
        }
    });
    if changed == 0 {
        return Ok(0);
    }
    context.flowgraph();
    context.eliminate_unreachable_code(isa).map_err(backend)?;
    context.verify(isa).map_err(backend)?;

    let f = &context.func;
    let mut moved_edges = Vec::new();
    for anchor in anchors.iter_mut() {
        if f.layout.inst_block(anchor.latch).is_some() {
            continue;
        }
        // When a jump-only latch is bypassed, follow only edges recorded
        // by the actual forwarding pass, including removed intermediates.
        let mut pending = vec![anchor.latch];
        let mut visited = std::collections::BTreeSet::new();
        let mut retained = std::collections::BTreeSet::new();
        while let Some(moved) = pending.pop() {
            if !visited.insert(moved) {
                continue;
            }
            for &(edge, header) in replacements.get(&moved).into_iter().flatten() {
                if let Some(block) = f.layout.inst_block(edge) {
                    if f.layout.last_inst(block) == Some(edge) && f.block_successors(block).any(|to| to == header) {
                        retained.insert((edge, header));
                    }
                } else {
                    pending.push(edge);
                }
            }
        }
        if let Some((latch, header)) = retained.pop_first()
            && retained.iter().all(|&(_, target)| target == header)
        {
            anchor.latch = latch;
            anchor.header = header;
            moved_edges.extend(retained.into_iter().map(|(latch, header)| {
                super::super::checked_entry::resources::LoopAnchor { source: anchor.source, header, latch, segment: anchor.segment, fixed_visits: anchor.fixed_visits }
            }));
        }
    }
    anchors.extend(moved_edges);
    for anchor in anchors {
        context.observe_pruning(anchor.latch);
    }
    Ok(changed)
}

fn optimize_phase(
    built: &mut BuiltPhaseIr,
    controls: &CompilationControls,
    isa: &dyn TargetIsa,
    symbol: &str,
    input_words: usize,
    output_words: usize,
    vectors: Option<&VectorContract>,
    private: bool,
    no_growth: Option<&NoGrowth>,
    report_diagnostics: bool,
) -> Result<PhaseCleanup, NativeCompileError> {
    let BuiltPhaseIr { context, report, accesses, production_sites, .. } = built;
    let compiler_inputs = controls.inputs();
    let selected = |option| {
        compiler_inputs.var_os(option).is_some_and(|selection| {
            // An exact phase list permits held-feature experiments without changing
            // the existing all-phase option or the input packet's proof contract.
            selection
                .to_str()
                .and_then(|value| value.strip_prefix("only:"))
                .is_none_or(|symbols| symbols.split(',').any(|selected| selected == symbol))
        })
    };
    if selected("MECH_MOVE_PHASE_INPUT_PACKET") {
        super::phase_storage::qualify_movable_input_packet_loads(&mut context.func, input_words);
    } else if selected("MECH_QUALIFY_PHASE_INPUT_PACKET") {
        super::phase_storage::qualify_input_packet_loads(&mut context.func, input_words);
    }
    // Numeric phases have their own sealed SSA; never match through packets.
    let mut bit_counts =
        crate::native_artifact::codegen::common::bit_counts::optimize(&mut context.func);
    let (cleanup, forward) = with_forwarded_phase_loops(context, &mut report.loop_anchors, |context| {
        cfg_cleanup::optimize_with_forwarded_routes(controls, context, isa)
    })?;
    report_forwarded_phase_loops(context, symbol, "early-routes", forward);
    let word_loops = report;
    // Resolve literal admission flags before allocating the already selected
    // capacity-proved reduction. Keep other native routines on the usual pass.
    if no_growth.is_some()
        && !word_loops.reduction_completions.is_empty()
        && cfg_cleanup::fold_bitwise_constants(controls, &mut context.func) != 0
    {
        cfg_cleanup::optimize(controls, context, isa)?;
    }
    let compact_equality = private
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COMPACT_SHORT_EQUALITY_PHASE")
            .is_some_and(|target| target == symbol);
    let equality = wide_equal::optimize(
        compiler_inputs,
        context,
        &word_loops.compact_word_loops,
        private
            && vectors.is_some()
            && compiler_inputs
                .var_os("MECH_REUSE_EQUALITY_PREFIX")
                .is_some(),
        !compact_equality,
        production_sites.is_some(),
    );
    if let Some(sites) = production_sites {
        for group in &equality.groups {
            let source = word_loops.loop_anchors.iter().find(|anchor| anchor.header == group.header)
                .map(|anchor| anchor.source)
                .ok_or_else(|| backend("grouped comparison lost its original source loop"))?;
            let parent = sites.production_parent(source)
                .ok_or_else(|| backend("grouped comparison lost its source activation"))?;
            let site = u32::try_from(group.source_site).map_err(backend)?;
            for (lane, &instruction) in group.reads.iter().enumerate() {
                let read = super::super::checked_entry::resources::PhaseAccessAnchor::grouped(
                    &context.func, site, Some(source), lane, instruction,
                )?;
                accesses.push(read.with_group_parent(parent).observe(context));
            }
            for &(header, latch) in &group.segments {
                context.observe_pruning(latch);
                word_loops.loop_anchors.push(super::super::checked_entry::resources::LoopAnchor {
                    source, header, latch, segment: true, fixed_visits: None,
                });
            }
        }
    }
    // Named experimental condition: growth state is absent from this callee.
    let threaded = if no_growth.is_some()
        && compiler_inputs
            .var_os("MECH_THREAD_AFTER_GROWTH_ISOLATION")
            .is_some()
    {
        Some(cfg_cleanup::thread_loop_edges(controls, context, isa)?)
    } else {
        None
    };
    let mut append_previous = None;
    if no_growth.is_some() && compiler_inputs.var_os("MECH_CHECKED_APPEND_RUN").is_some() {
        let packet = compiler_inputs
            .var_os("MECH_SPLIT_APPEND_DESCRIPTORS")
            .map(|value| (input_words, value == "all"));
        let paired = (report_diagnostics
            || compiler_inputs.var_os("MECH_PAIR_BIASED_APPENDS").is_some())
            && isa.name() == "aarch64"
            && isa.endianness() == cranelift_codegen::ir::Endianness::Little
            && compiler_inputs
                .var_os("MECH_PAIR_CHECKED_APPENDS")
                .is_some();
        let mut selected_run = None;
        let outcome = if compiler_inputs
            .var_os("MECH_FORWARD_PREVIOUS_APPEND")
            .is_some()
            && let Some(contract) = no_growth
        {
            crate::native_artifact::program::codegen::append_run::optimize_with_previous(
                compiler_inputs,
                context,
                word_loops.machine_header,
                packet,
                paired,
                // The private constructor proved this exact append-only phase.
                // The numeric proof below additionally excludes indexed writes.
                // Unsupported recurrences retain the checked implementation.
                contract,
                &mut append_previous,
                |selection| selected_run = Some(selection),
            )
        } else {
            crate::native_artifact::program::codegen::append_run::optimize(
                compiler_inputs,
                context,
                word_loops.machine_header,
                packet,
                paired,
                |selection| selected_run = Some(selection),
            )
        };
        if let (Some(sites), Some(run)) = (production_sites, selected_run) {
            use super::super::checked_entry::resources::{LoopAnchor, PhaseAccessAnchor, PhasePacket};
            let header = word_loops.machine_header;
            let source = word_loops.loop_anchors.iter().find(|anchor| anchor.header == header)
                .ok_or_else(|| backend("append run lacks its certified source loop"))?.source;
            let parent = sites.production_parent(source)
                .ok_or_else(|| backend("append run lacks its certified source parent"))?;
            let site = u32::try_from(sites.production_header(source)
                .ok_or_else(|| backend("append run lacks its source header"))?).map_err(backend)?;
            for (header, latch) in run.loops {
                context.observe_pruning(latch);
                word_loops.loop_anchors.push(LoopAnchor { source, header, latch, segment: true, fixed_visits: None });
            }
            for latch in run.returns {
                context.observe_pruning(latch);
                word_loops.loop_anchors.push(LoopAnchor { source, header, latch, segment: false, fixed_visits: None });
            }
            for (lane, instruction) in (128..).zip(run.accesses) {
                // The current input packet has its own selected lane ledger.
                // An eliminated descriptor reload is not a row effect.
                if PhasePacket::reads_input(&context.func, instruction) {
                    continue;
                }
                let access = PhaseAccessAnchor::grouped(&context.func, site, Some(source), lane, instruction)?;
                accesses.push(access.with_group_parent(parent).observe(context));
            }
        }
        if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} checked append run: {outcome:?}");
        }
    }
    let narrow_fixed = (private && vectors.is_some())
        .then(|| compiler_inputs.var_os("MECH_NARROW_PRIVATE_ARITHMETIC"))
        .flatten();
    if narrow_fixed.is_some()
        || (no_growth.is_some()
            && compiler_inputs
                .var_os("MECH_NARROW_MASKED_ARITHMETIC")
                .is_some())
    {
        let narrowed =
            crate::native_artifact::program::codegen::low_word::narrow(&mut context.func);
        let shifts = if narrow_fixed.is_some_and(|mode| mode == "shifts") {
            crate::native_artifact::program::codegen::low_word::narrow_masked_shifts(
                &mut context.func,
            )
        } else {
            0
        };
        if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} low-word operations: {narrowed} arithmetic, {shifts} shifts");
        }
    }
    // A completed ordered reduction names its own selected continuation.
    // Only those edges enter the existing acyclic forwarding proof.
    if no_growth.is_some() && !word_loops.reduction_completions.is_empty() {
        let report = cfg_cleanup::forward_identity_routes_from(
            controls,
            context,
            isa,
            Some(&word_loops.reduction_completions),
            false,
        )?;
        if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!(
                "{symbol} completed reduction routes: {}",
                serde_json::to_string(&report).unwrap()
            );
        }
    }
    let vector_predicates = if private
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_PRIVATE_VECTOR_PREDICATES")
            .is_some()
    {
        let report = cfg_cleanup::refine_current_predicates(controls, context, isa)?;
        if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some()
            && report.removed_branches != 0
        {
            eprintln!(
                "{symbol} selected-edge predicates: {} branches",
                report.removed_branches
            );
        }
        Some(report)
    } else {
        None
    };
    let width_guards = if private
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_PRIVATE_VECTOR_WIDTHS")
            .is_some()
    {
        let removed = cfg_cleanup::fold_proved_widths(controls, context, isa)?;
        if removed != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} proved-width guards: {removed}");
        }
        removed
    } else {
        0
    };
    let window_bounds = if private && vectors.is_some() {
        cfg_cleanup::combine_window_bounds(controls, context, isa)?
    } else {
        0
    };
    let paired_spans = if private
        && vectors.is_some()
        && !equality.reused.is_empty()
        && compiler_inputs
            .var_os("MECH_ORDERED_CAPTURE_SPANS")
            .is_some()
    {
        cfg_cleanup::fold_ordered_capture_spans(controls, context, isa)?
    } else {
        0
    };
    if paired_spans != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
        eprintln!("{symbol} ordered capture spans: {paired_spans}");
    }
    if private && vectors.is_some() && compiler_inputs.var_os("MECH_ADJACENT_ADDRESSES").is_some() {
        let changed = cfg_cleanup::reuse_adjacent_addresses(controls, context, isa)?;
        if changed != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} adjacent typed accesses: {changed}");
        }
    }
    if compiler_inputs
        .var_os("MECH_SHARE_REPEATED_BOUNDS")
        .is_some()
    {
        let changed = cfg_cleanup::share_repeated_bounds(controls, context, isa)?;
        if changed != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} repeated bounds checks: {changed}");
        }
    }
    if private
        && vectors.is_some()
        && let Some(mode) = compiler_inputs.var_os("MECH_DEFER_EXIT_PACKET_WORDS")
    {
        let changed = super::phase_storage::sink_exit_packet_words(
            &mut context.func,
            input_words,
            output_words,
            mode == "multiple",
        );
        if changed != 0 {
            context.verify(isa).map_err(backend)?;
            if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                eprintln!("{symbol} deferred exit packet words: {changed}");
            }
        }
    }
    // These are comparisons of immutable SSA words, independent of
    // whether the vector's backing is private. A later load has its own
    // SSA identity even when it reads from the same address.
    if vectors.is_some()
        && compiler_inputs
            .var_os("MECH_REUSE_DOMINATING_WINDOW_FACTS")
            .is_some_and(|scope| private || scope == "all")
    {
        let changed = cfg_cleanup::reuse_dominating_window_facts(controls, context, isa)?;
        if changed != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} reused dominating window facts: {changed}");
        }
    }
    if private && vectors.is_some() && compiler_inputs.var_os("MECH_PROVE_SCALAR_SPANS").is_some() {
        let changed = cfg_cleanup::prove_scalar_spans(controls, context, isa)?;
        if changed != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} proved scalar spans: {changed}");
        }
    }
    if private
        && vectors.is_some()
        && let Some(mode) = compiler_inputs.var_os("MECH_PROVE_PACKED_BASE_SPANS")
    {
        let proved = cfg_cleanup::prove_packed_bases(controls, context, isa, mode == "offsets")?;
        if proved != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} proved packed base spans: {proved}");
        }
    }
    if private
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_REUSE_SELECTED_READ_BOUND")
            .is_some()
    {
        let changed = cfg_cleanup::reuse_selected_read_bounds(controls, context, isa)?;
        if changed != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} reused selected readable bounds: {changed}");
        }
    }
    if private
        && vectors.is_some()
        && compiler_inputs
            .var_os("MECH_COALESCE_EQUAL_JOIN_ARGUMENTS")
            .is_some()
    {
        let removed = cfg_cleanup::coalesce_equal_join_arguments(controls, context, isa)?;
        if removed != 0 && compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
            eprintln!("{symbol} merged equal block arguments: {removed}");
        }
    }
    if private
        && vectors.is_some()
        && cleanup.enabled
        && compiler_inputs
            .var_os("MECH_FORWARD_SELECTED_CONTINUATIONS")
            .is_some()
    {
        let (forwarded, forward) = with_forwarded_phase_loops(context, &mut word_loops.loop_anchors, |context| {
            context.compute_cfg();
            context.compute_domtree();
            let mut routes = Vec::new();
            let forwarded = cfg_cleanup::selected_continuations::optimize_with(
                &mut context.func, &context.cfg, &context.domtree, |route| routes.push(route),
            );
            Ok((forwarded, routes))
        })?;
        report_forwarded_phase_loops(context, symbol, "selected-continuations", forward);
        if forwarded != 0 {
            context.compute_cfg();
            context.compute_domtree();
            if cfg!(target_arch = "aarch64")
                && compiler_inputs
                    .var_os("MECH_NORMALIZE_SELECTED_LOOP_TEST")
                    .is_some()
            {
                context.eliminate_unreachable_code(isa).map_err(backend)?;
                context.compute_cfg();
                context.compute_domtree();
                let normalized = cfg_cleanup::selected_continuations::branch_form::optimize(
                    &mut context.func,
                    &context.domtree,
                );
                if normalized != 0 {
                    context.compute_cfg();
                    context.compute_domtree();
                    if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                        eprintln!("{symbol} normalized selected loop tests: {normalized}");
                    }
                }
            }
            context.verify(isa).map_err(backend)?;
            if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                eprintln!("{symbol} forwarded selected continuations: {forwarded}");
            }
        }
    }
    // Late forwarding may expose a complete idiom without crossing a phase.
    bit_counts += crate::native_artifact::codegen::common::bit_counts::optimize(&mut context.func);
    let threaded = threaded
        .filter(|_| report_diagnostics)
        .map(|report| serde_json::json!(report));
    let vector_predicates = vector_predicates
        .filter(|report| report_diagnostics && report.removed_branches != 0)
        .map(|report| serde_json::json!(report));
    Ok(PhaseCleanup {
        bit_counts,
        cleanup,
        equality,
        threaded,
        vector_predicates,
        width_guards,
        window_bounds,
        append_previous,
    })
}

#[cfg(test)]
mod lifecycle_tests {
    use super::super::super::{
        compile_jobs::tests::{body, module},
        object::DirectRuntimeCalls,
    };
    use super::super::PhaseFamily;
    use super::*;
    use crate::native_artifact::codegen::compilation_policy::CompactCompilationPolicy;
    use cranelift_module::DataDescription;

    fn observed_phase<M: Module>(
        module: &mut M,
        name: &'static str,
        linkage: Linkage,
        context: Context,
        bounds: Vec<(usize, u64, bool)>,
    ) -> (Prepared, mpsc::Receiver<()>, mpsc::Receiver<()>) {
        let function = module
            .declare_function(name, linkage, &context.func.signature)
            .unwrap();
        let mut ready = ReadyFunction::new(function, context);
        let ir_released = ready.observe_ir_drop();
        let (snapshot_alive, snapshot_released) = mpsc::channel();
        let details = Details {
            complete_columns: None,
            copies_seed_group: false,
            stencil_seeds: None,
            entry_bounds: bounds,
            entry_spans: Vec::new(),
            entry_halfwords: Vec::new(),
            guarded_lengths: Vec::new(),
            histogram: None,
            seeded: None,
            finish_report: Box::new(move |_, bounds| {
                Ok(serde_json::json!({"symbol": name, "phase_entry_bounds": bounds}))
            }),
            composed: None,
            packed_input: None,
            vcode_path: None,
        };
        (
            Prepared {
                ready,
                details,
                snapshot_alive: Some(snapshot_alive),
            },
            ir_released,
            snapshot_released,
        )
    }

    #[test]
    fn completed_and_failed_families_release_owned_ir_and_snapshot() {
        for (equivalent, reuse, fail_general) in [
            (true, true, false),
            (true, false, false),
            (false, true, false),
            (false, true, true),
        ] {
            let legacy =
                (!reuse).then(|| ("MECH_COMPACT_REUSE_EQUIVALENT_VECTOR_IR".into(), "".into()));
            let inputs =
                CompilationInputs::capture(legacy).with_compact_policy(CompactCompilationPolicy {
                    reuse_equivalent_vector_ir: Some(reuse),
                    ..CompactCompilationPolicy::default()
                });
            let (mut module, isa) = module();
            let pool = Pool::new(isa, 1, DirectRuntimeCalls::default(), false).unwrap();
            let mut context = body(&mut module, false);
            if fail_general {
                // A signature/return mismatch is rejected by the machine verifier.
                context.func.signature.returns.clear();
            }
            let reference = fail_general.then(|| Context::for_function(context.func.clone()));
            let (general, general_released, snapshot_released) = observed_phase(
                &mut module,
                "general",
                Linkage::Local,
                context,
                vec![(0, 16, true)],
            );
            let expected_error = reference.map(|mut context| {
                backend(
                    module
                        .define_function(general.ready.function(), &mut context)
                        .unwrap_err(),
                )
            });
            let mut family = PhaseFamily {
                general: Some(General::Ready(general)),
                capacity_only: None,
            };
            let mut vector_lifetime = None;
            let mut vector_id = None;
            let result = family.finish_parallel(
                &mut module,
                &pool,
                inputs.reuse_equivalent_vector_ir(),
                |recorded| {
                    let mut context = body(recorded, !equivalent);
                    // Leave the general snapshot unread on the failure route.
                    context.set_disasm(fail_general);
                    let (vector, ir_released, _) = observed_phase(
                        recorded,
                        "vector",
                        Linkage::Local,
                        context,
                        vec![(1, 32, false)],
                    );
                    vector_lifetime = Some(ir_released);
                    vector_id = Some(vector.ready.function());
                    Ok(vector)
                },
            );
            assert_eq!(
                snapshot_released.try_recv(),
                Err(mpsc::TryRecvError::Disconnected)
            );
            // An early error discards the later ticket. Pool teardown joins
            // its work and releases the last context before returning.
            drop(pool);
            assert_eq!(
                general_released.try_recv(),
                Err(mpsc::TryRecvError::Disconnected)
            );
            assert_eq!(
                vector_lifetime.unwrap().try_recv(),
                Err(mpsc::TryRecvError::Disconnected),
            );

            if let Some(expected) = expected_error {
                assert_eq!(result.err().unwrap(), expected);
            } else {
                let (general, vector) = result.unwrap();
                assert_eq!(general.code == vector.code, equivalent);
                assert_eq!(vector.summary["symbol"], "vector");
                assert_eq!(
                    vector.summary["phase_entry_bounds"],
                    serde_json::json!([[1, 32, false]])
                );
                assert_eq!(vector.function, vector_id.unwrap());
                let mut context = body(&mut module, !equivalent);
                // Enabled comparison replays an equivalent vector's declaration
                // and leaves its definition absent.
                assert_eq!(
                    module
                        .define_function(vector.function, &mut context)
                        .is_ok(),
                    equivalent && reuse
                );
            }
        }
    }

    #[test]
    fn a_rejected_dense_candidate_discards_its_module_events_and_ir() {
        let (mut module, isa) = module();
        let pool = Pool::new(isa, 1, DirectRuntimeCalls::default(), false).unwrap();
        let mut recorded = pool.record(&module).unwrap();
        let data = recorded.declare_anonymous_data(false, false).unwrap();
        // This description would panic if its rejected event were replayed.
        recorded.define_data(data, &DataDescription::new()).unwrap();
        let context = body(&mut recorded, false);
        let general = recorded
            .declare_anonymous_function(&context.func.signature)
            .unwrap();
        let (candidate, released, _) = observed_phase(
            &mut recorded,
            "dense",
            Linkage::Local,
            context,
            vec![(0, 16, true)],
        );
        let contract = NoGrowth {
            array: 0,
            countdown: 0,
            append_value_forwarding: false,
            append_capacity_words: None,
            append_spans: std::cell::Cell::new(None),
        };
        let mut family = PhaseFamily::default();
        assert!(
            !family
                .admit_dense(&mut module, recorded, (general, contract, candidate))
                .unwrap()
        );
        assert!(family.capacity_only.is_none());
        assert_eq!(released.try_recv(), Err(mpsc::TryRecvError::Disconnected));
        assert_eq!(module.declare_anonymous_data(false, false).unwrap(), data);
    }
}
