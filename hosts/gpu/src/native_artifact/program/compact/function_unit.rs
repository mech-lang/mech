//! Bound compact units compile to machine information before publication.
use super::checked_entry::{production_reads::{ObservedPackRead, ObservedRead}, production_retirement::{OwnerObservation, Retirement}, production_spans::{ObservedSpan, SpanOwners}, production_values::Publication, resources::{self, ContinuationArguments, FunctionFacts, LoopAnchor, ResourceModule, SelectedBindings}};
use super::{
    checked_entry::{
        production_scalar_stores::{ScalarStores, StoreObservations}, production_spans::{ObservedWritable, OwnerObservations, WritableSpan},
    },
    owner_counts::FoldedAdoption,
    release_stubs::FrameRelays,
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::{CompiledCode, Context, control::ControlPlane, ir, isa::TargetIsa};
use cranelift_module::{FuncId, ModuleError, ModuleReloc};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct ReadyFunction {
    function: FuncId,
    context: Context,
    loops: Vec<LoopAnchor>,
    marked_latches: Option<resources::MarkedLatches>,
    spans: Vec<ObservedSpan>,
    retirements: Vec<Retirement<OwnerObservation>>,
    owner_accesses: Vec<super::checked_entry::production_owner_access::OwnerAccess<usize>>,
    scalar_owners: Vec<SpanOwners<OwnerObservations>>,
    scalar_stores: Vec<ScalarStores<StoreObservations>>,
    writables: Vec<WritableSpan<ObservedWritable>>,
    continuation_arguments: ContinuationArguments,
    prepared_matches: Vec<super::prepared_matches::ObservedAccess>,
    moved_effects: BTreeSet<ir::Inst>,
    reads: Vec<ObservedRead>,
    packed_reads: Vec<ObservedPackRead>,
    allocation_counts: BTreeMap<ir::Inst, resources::AllocationCount>,
    publication: Option<Publication>,
    folded_adoptions: BTreeMap<ir::Inst, FoldedAdoption>,
    dot_calls: Vec<super::widening_reduction::BoundDotCall>,
    frame_relays: Option<FrameRelays>,
    phase_packet: Option<resources::PhasePacket>,
    histogram_calls: Vec<resources::HistogramCall>,
    gap_sort: Option<resources::GapSortCall>,
    phase_accesses: Vec<resources::PhaseAccess>,
    phase_output: Option<bool>,
    // Field drop order releases the context before disconnecting the witness.
    #[cfg(test)]
    ir_alive: Option<std::sync::mpsc::Sender<()>>,
}

#[derive(Default)]
pub(super) struct PhaseOutput {
    pub heap_independent: bool,
    pub inline_body: Option<std::sync::Arc<ir::Function>>,
}

pub(super) struct MachineFunction {
    phase_output: PhaseOutput,
    function: FuncId,
    summary: Option<Result<FunctionFacts, NativeCompileError>>,
    signature: ir::Signature,
    code: CompiledCode,
    relocs: Vec<ModuleReloc>,
}

pub(super) struct DefinedFunction {
    pub phase_output: PhaseOutput,
    function: FuncId,
    code: Option<CompiledCode>,
}

impl ReadyFunction {
    pub(super) fn new(function: FuncId, context: Context) -> Self {
        Self {
            function,
            context,
            loops: Vec::new(),
            marked_latches: None,
            spans: Vec::new(),
            retirements: Vec::new(),
            owner_accesses: Vec::new(),
            scalar_owners: Vec::new(),
            scalar_stores: Vec::new(),
            writables: Vec::new(),
            continuation_arguments: BTreeMap::new(),
            prepared_matches: Vec::new(),
            moved_effects: BTreeSet::new(),
            reads: Vec::new(),
            packed_reads: Vec::new(),
            allocation_counts: BTreeMap::new(),
            publication: None,
            folded_adoptions: BTreeMap::new(),
            dot_calls: Vec::new(),
            frame_relays: None,
            phase_packet: None,
            histogram_calls: Vec::new(),
            gap_sort: None,
            phase_accesses: Vec::new(),
            phase_output: None,
            #[cfg(test)]
            ir_alive: None,
        }
    }

    pub(super) fn function(&self) -> FuncId {
        self.function
    }

    pub(super) fn with_loops(mut self, loops: Vec<LoopAnchor>) -> Self {
        self.loops = loops;
        self
    }

    pub(super) fn with_marked_latches(mut self, latches: Option<resources::MarkedLatches>) -> Self {
        self.marked_latches = latches;
        self
    }

    pub(super) fn with_spans(mut self, spans: Vec<ObservedSpan>) -> Self {
        self.spans = spans;
        self
    }

    pub(super) fn with_retirements(mut self, retirements: Vec<Retirement<OwnerObservation>>) -> Self {
        self.retirements = retirements;
        self
    }

    pub(super) fn with_scalar_owners(mut self, owners: Vec<SpanOwners<OwnerObservations>>) -> Self {
        self.scalar_owners = owners;
        self
    }

    pub(super) fn with_scalar_stores(mut self, stores: Vec<ScalarStores<StoreObservations>>) -> Self {
        self.scalar_stores = stores;
        self
    }

    pub(super) fn with_owner_accesses(
        mut self,
        owners: Vec<super::checked_entry::production_owner_access::OwnerAccess<usize>>,
    ) -> Self {
        self.owner_accesses = owners;
        self
    }

    pub(super) fn with_writables(mut self, writables: Vec<WritableSpan<ObservedWritable>>) -> Self {
        self.writables = writables;
        self
    }

    pub(super) fn with_continuations(
        mut self,
        arguments: ContinuationArguments,
        moved_effects: BTreeSet<ir::Inst>,
    ) -> Self {
        self.continuation_arguments = arguments;
        self.moved_effects = moved_effects;
        self
    }

    pub(super) fn with_prepared_matches(mut self, accesses: Vec<super::prepared_matches::ObservedAccess>) -> Self {
        self.prepared_matches = accesses;
        self
    }

    pub(super) fn with_reads(mut self, mut reads: Vec<ObservedRead>) -> Self {
        for read in &mut reads {
            read.observe_join_comparisons(&mut self.context);
        }
        self.reads = reads;
        self
    }

    pub(super) fn with_packed_reads(mut self, reads: Vec<ObservedPackRead>) -> Self {
        self.packed_reads = reads;
        self
    }

    pub(super) fn with_allocation_counts(mut self, counts: BTreeMap<ir::Inst, resources::AllocationCount>) -> Self {
        self.allocation_counts = counts;
        self
    }

    fn bindings(&self, loop_variants: bool) -> SelectedBindings<'_> {
        SelectedBindings {
            outlines: &self.loops,
            marked_latches: self.marked_latches.as_ref(),
            spans: &self.spans,
            retirements: &self.retirements,
            owner_accesses: &self.owner_accesses,
            scalar_owners: &self.scalar_owners,
            scalar_stores: &self.scalar_stores,
            writables: &self.writables,
            continuation_arguments: Some(&self.continuation_arguments),
            prepared_matches: &self.prepared_matches,
            moved_effects: Some(&self.moved_effects),
            reads: &self.reads,
            packed_reads: &self.packed_reads,
            allocation_counts: Some(&self.allocation_counts),
            loop_variants,
            publication: self.publication.as_ref(),
            folded_adoptions: Some(&self.folded_adoptions),
            dot_calls: &self.dot_calls,
            frame_relays: self.frame_relays.as_ref(),
            phase_packet: self.phase_packet.as_ref(),
            capacity_packet: None,
            histogram_calls: &self.histogram_calls,
            gap_sort: self.gap_sort.as_ref(),
            phase_accesses: &self.phase_accesses,
        }
    }

    pub(super) fn with_publication(mut self, publication: Option<Publication>) -> Self {
        self.publication = publication;
        self
    }

    pub(super) fn with_dot_calls(mut self, calls: Vec<super::widening_reduction::BoundDotCall>) -> Self {
        self.dot_calls = calls;
        self
    }

    pub(super) fn with_folded_adoptions(
        mut self, adoptions: BTreeMap<ir::Inst, FoldedAdoption>,
    ) -> Self {
        self.folded_adoptions = adoptions;
        self
    }

    pub(super) fn with_frame_relays(mut self, allocations: Option<FrameRelays>) -> Self {
        self.frame_relays = allocations;
        self
    }

    pub(super) fn with_phase_packet(mut self, packet: Option<resources::PhasePacket>) -> Self {
        self.phase_packet = packet;
        self
    }

    pub(super) fn with_histogram_calls(mut self, calls: Vec<resources::HistogramCall>) -> Self {
        self.histogram_calls = calls;
        self
    }

    pub(super) fn with_phase_accesses(mut self, accesses: Vec<resources::PhaseAccess>) -> Self {
        self.phase_accesses = accesses;
        self
    }

    pub(super) fn with_gap_sort(mut self, sort: Option<resources::GapSortCall>) -> Self {
        self.gap_sort = sort;
        self
    }

    pub(super) fn capture_phase_packet(mut self) -> Self {
        if self.phase_packet.is_none() {
            self.phase_packet = resources::PhasePacket::capture(&mut self.context);
        }
        self
    }

    pub(super) fn comparison_ir(&self) -> Option<&ir::Function> {
        (!self.context.want_disasm).then_some(&self.context.func)
    }

    /// Only phases that can use a caller-owned output need this evidence.
    pub(super) fn with_phase_output(mut self, may_inline: bool) -> Self {
        self.phase_output = Some(may_inline);
        self
    }

    fn phase_output(&self) -> PhaseOutput {
        let Some(may_inline) = self.phase_output else { return PhaseOutput::default() };
        let func = &self.context.func;
        let heap_independent = func.layout.entry_block().is_some_and(|entry| {
            let heap = func.dfg.block_params(entry)[0];
            func.layout.blocks().all(|block| {
                func.layout.block_insts(block).all(|inst| {
                    func.dfg.inst_values(inst).all(|value| func.dfg.resolve_aliases(value) != heap)
                })
            })
        });
        let inline = may_inline && self.context.compiled_code()
            .is_some_and(|code| code.code_info().total_size <= 1536);
        PhaseOutput {
            heap_independent,
            inline_body: inline.then(|| std::sync::Arc::new(func.clone())),
        }
    }

    pub(super) fn compile(
        mut self,
        isa: &dyn TargetIsa,
        checked: bool,
    ) -> Result<MachineFunction, NativeCompileError> {
        self.context
            .compile(isa, &mut ControlPlane::default())
            .map_err(ModuleError::from)
            .map_err(backend)?;
        let code = self
            .context
            .compiled_code()
            .ok_or_else(|| backend("compiled job lacks code"))?;
        let relocs = code
            .buffer
            .relocs()
            .iter()
            .map(|reloc| ModuleReloc::from_mach_reloc(reloc, &self.context.func, self.function))
            .collect::<Vec<_>>();
        let summary = checked.then(|| {
            resources::summarize_with_bindings(&self.context, self.function, &relocs, self.bindings(self.phase_packet.is_some()), None)
        });
        let phase_output = self.phase_output();
        let signature = &mut self.context.func.signature;
        let call_conv = signature.call_conv;
        let signature = std::mem::replace(signature, ir::Signature::new(call_conv));
        let machine = MachineFunction {
            phase_output,
            summary,
            function: self.function,
            signature,
            code: self
                .context
                .take_compiled_code()
                .expect("compiled code is present"),
            relocs,
        };
        drop(self);
        Ok(machine)
    }

    pub(super) fn define<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<DefinedFunction, NativeCompileError> {
        self.define_with_countdowns(module, Vec::new())
    }

    pub(super) fn define_with_countdowns<M: ResourceModule>(
        mut self,
        module: &mut M,
        countdowns: Vec<super::checked_entry::selected_countdown::CountdownValues>,
    ) -> Result<DefinedFunction, NativeCompileError> {
        // The module adapter owns the direct-definition path, including any
        // checks, inlining and retention of the defined body's IR.
        module
            .define_function(self.function, &mut self.context)
            .map_err(backend)?;
        for countdown in countdowns {
            countdown.verify(&self.context.func)?;
        }
        if (!self.loops.is_empty() || !self.spans.is_empty() || !self.retirements.is_empty() || !self.reads.is_empty()
            || !self.packed_reads.is_empty() || !self.allocation_counts.is_empty()
            || !self.owner_accesses.is_empty() || !self.scalar_owners.is_empty() || !self.scalar_stores.is_empty()
            || !self.writables.is_empty() || self.publication.is_some() || !self.folded_adoptions.is_empty() || self.frame_relays.is_some() || self.phase_packet.is_some() || !self.phase_accesses.is_empty() || !self.prepared_matches.is_empty()) && module.checked_resources()
        {
            let code = self.context.compiled_code()
                .ok_or_else(|| backend("outlined selected function lacks compiled code"))?;
            let relocs = code.buffer.relocs().iter()
                .map(|reloc| ModuleReloc::from_mach_reloc(reloc, &self.context.func, self.function))
                .collect::<Vec<_>>();
            let summary = resources::summarize_with_bindings(
                &self.context, self.function, &relocs, self.bindings(module.tracks_production_scopes()), Some(module.declarations()),
            );
            module.published_summary(self.function, summary);
        }
        Ok(DefinedFunction {
            phase_output: self.phase_output(),
            function: self.function,
            code: self.context.take_compiled_code(),
        })
    }

    #[cfg(test)]
    pub(super) fn observe_ir_drop(&mut self) -> std::sync::mpsc::Receiver<()> {
        let (alive, released) = std::sync::mpsc::channel();
        assert!(self.ir_alive.replace(alive).is_none());
        released
    }
}

impl MachineFunction {
    pub(super) fn function(&self) -> FuncId {
        self.function
    }

    pub(super) fn signature(&self) -> &ir::Signature {
        &self.signature
    }

    pub(super) fn code(&self) -> &CompiledCode {
        &self.code
    }

    pub(super) fn relocations(&self) -> &[ModuleReloc] {
        &self.relocs
    }

    pub(super) fn publish<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<DefinedFunction, NativeCompileError> {
        self.publish_with_body_identity(module)
            .map(|(defined, _, _)| defined)
    }

    pub(super) fn publish_with_body_identity<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<(DefinedFunction, ir::Signature, Vec<ModuleReloc>), NativeCompileError> {
        let Self {
            phase_output,
            function,
            signature,
            code,
            relocs,
            summary,
        } = self;
        module
            .define_function_bytes(
                function,
                code.buffer.alignment.into(),
                code.buffer.data(),
                &relocs,
            )
            .map_err(backend)?;
        module.published_frame(function, crate::native_artifact::compiler::compiled_stack_bytes(&code.buffer));
        if let Some(s) = summary {
            module.published_summary(function, s);
        }
        Ok((
            DefinedFunction {
                phase_output,
                function,
                code: Some(code),
            },
            signature,
            relocs,
        ))
    }

    /// Use the retained target after the body comparison has proved equality.
    pub(super) fn reuse(self, function: FuncId) -> DefinedFunction {
        DefinedFunction {
            phase_output: self.phase_output,
            function,
            code: Some(self.code),
        }
    }
}

impl DefinedFunction {
    pub(super) fn function(&self) -> FuncId {
        self.function
    }

    pub(super) fn code(&self) -> Option<&CompiledCode> {
        self.code.as_ref()
    }
}
