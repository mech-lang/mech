//! Cranelift compilation context and main entry point.
//!
//! When compiling many small functions, it is important to avoid repeatedly allocating and
//! deallocating the data structures needed for compilation. The `Context` struct is used to hold
//! on to memory allocations between function compilations.
//!
//! The context does not hold a `TargetIsa` instance which has to be provided as an argument
//! instead. This is because an ISA instance is immutable and can be used by multiple compilation
//! contexts concurrently. Typically, you would have one context per compilation thread and only a
//! single ISA instance.

use crate::alias_analysis::AliasAnalysis;
use crate::dominator_tree::DominatorTree;
use crate::egraph::{EgraphPass, ObservedUses, OperandObservers};
use crate::flowgraph::ControlFlowGraph;
use crate::inline::{Inline, do_inlining};
use crate::ir::{Function, Inst, InstructionData, Value};
use crate::isa::TargetIsa;
use crate::legalizer::simple_legalize;
use crate::loop_analysis::LoopAnalysis;
use crate::machinst::{CompiledCode, CompiledCodeStencil};
use crate::nan_canonicalization::do_nan_canonicalization;
use crate::remove_constant_phis::do_remove_constant_phis;
use crate::result::{CodegenResult, CompileResult};
use crate::settings::{FlagsOrIsa, OptLevel};
use crate::trace;
use crate::unreachable_code::eliminate_unreachable_code;
use crate::verifier::{
    VerifierErrors, VerifierResult, verify_context, verify_context_dominators,
    verify_context_graphs, verify_function_and_flowgraph, verify_ir_with_dominators,
};
use crate::{CompileError, timing};
#[cfg(feature = "souper-harvest")]
use alloc::string::String;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use cranelift_control::ControlPlane;
use target_lexicon::Architecture;

#[cfg(feature = "souper-harvest")]
use crate::souper_harvest::do_souper_harvest;

/// Proofs available at the entry to unreachable-block pruning.
#[derive(Clone, Copy, PartialEq, Eq)]
enum CleanupInput {
    CachedGraphs,
    FreshGraphs,
    VerifiedIrAndGraphs,
}

/// Persistent data structures and compilation pipeline.
pub struct Context {
    /// The function we're compiling.
    pub func: Function,

    /// The control flow graph of `func`.
    pub cfg: ControlFlowGraph,

    /// Dominator tree for `func`.
    pub domtree: DominatorTree,

    /// Loop analysis of `func`.
    pub loop_analysis: LoopAnalysis,

    /// Result of MachBackend compilation, if computed.
    pub(crate) compiled_code: Option<CompiledCode>,

    /// Flag: do we want a disassembly with the CompiledCode?
    pub want_disasm: bool,

    // Read-only observations used by clients that validate the retained IR.
    observed_values: Vec<Value>,
    observed_uses: ObservedUses,
    observed_pruning: BTreeMap<Inst, bool>,
    observed_forwarding: BTreeMap<Inst, bool>,
    observed_scopes: BTreeMap<Inst, Vec<usize>>,
    observed_load_origins: BTreeMap<Inst, Inst>,
    observed_load_addresses: BTreeMap<Inst, Value>,
}

impl Context {
    /// Allocate a new compilation context.
    ///
    /// The returned instance should be reused for compiling multiple functions in order to avoid
    /// needless allocator thrashing.
    pub fn new() -> Self {
        Self::for_function(Function::new())
    }

    /// Allocate a new compilation context with an existing Function.
    ///
    /// The returned instance should be reused for compiling multiple functions in order to avoid
    /// needless allocator thrashing.
    pub fn for_function(func: Function) -> Self {
        Self {
            func,
            cfg: ControlFlowGraph::new(),
            domtree: DominatorTree::new(),
            loop_analysis: LoopAnalysis::new(),
            compiled_code: None,
            want_disasm: false,
            observed_values: Vec::new(),
            observed_uses: ObservedUses::default(),
            observed_pruning: BTreeMap::new(),
            observed_forwarding: BTreeMap::new(),
            observed_scopes: BTreeMap::new(),
            observed_load_origins: BTreeMap::new(),
            observed_load_addresses: BTreeMap::new(),
        }
    }

    /// Clear all data structures in this context.
    pub fn clear(&mut self) {
        self.func.clear();
        self.cfg.clear();
        self.domtree.clear();
        self.loop_analysis.clear();
        self.compiled_code = None;
        self.want_disasm = false;
        self.observed_values.clear();
        self.observed_uses.clear();
        self.observed_pruning.clear();
        self.observed_forwarding.clear();
        self.observed_scopes.clear();
        self.observed_load_origins.clear();
        self.observed_load_addresses.clear();
    }

    /// Returns the compilation result for this function, available after any `compile` function
    /// has been called.
    pub fn compiled_code(&self) -> Option<&CompiledCode> {
        self.compiled_code.as_ref()
    }

    /// Returns the compilation result for this function, available after any `compile` function
    /// has been called.
    pub fn take_compiled_code(&mut self) -> Option<CompiledCode> {
        self.compiled_code.take()
    }

    /// Set the flag to request a disassembly when compiling with a
    /// `MachBackend` backend.
    pub fn set_disasm(&mut self, val: bool) {
        self.want_disasm = val;
    }

    /// Observe a value's identity through optimization without keeping it live.
    /// Register observations after any caller-controlled SSA renumbering.
    pub fn observe_value(&mut self, value: Value) -> usize {
        let index = self.observed_values.len();
        self.observed_values.push(value);
        index
    }

    /// Observe an independently known value at one side-effecting instruction's operand.
    /// The egraph follows its scoped rewrites at that use without keeping any value live.
    pub fn observe_operand(&mut self, inst: Inst, operand: usize, expected: Value) -> usize {
        let index = self.observe_scoped_value(inst, expected);
        self.observed_uses.entry(inst).or_default().push((operand, index));
        index
    }

    /// Get the final alias target for a previously registered observation.
    pub fn observed_value(&self, index: usize) -> Option<Value> {
        self.func.dfg.try_resolve_aliases(*self.observed_values.get(index)?)
    }

    /// Observe a current SSA word at an effect without adding a physical use.
    /// Scoped control rewrites can replace the word at this effect only.
    pub fn observe_scoped_value(&mut self, inst: Inst, value: Value) -> usize {
        let index = self.observe_value(value);
        self.observed_scopes.entry(inst).or_default().push(index);
        index
    }

    /// Instructions carrying one or more scoped observations.
    pub fn scoped_observation_sites(&self) -> impl Iterator<Item = Inst> + '_ {
        self.observed_scopes.keys().copied()
    }

    /// Apply independently verified SSA replacements at their original effects.
    pub fn repair_scoped_observations(&mut self, repairs: &BTreeMap<Inst, BTreeMap<Value, Value>>) {
        for (inst, words) in repairs {
            let Some(indices) = self.observed_scopes.get(inst) else { continue };
            for &index in indices {
                if let Some(value) = self.func.dfg.try_resolve_aliases(self.observed_values[index])
                    && let Some(&replacement) = words.get(&value)
                {
                    self.observed_values[index] = replacement;
                }
            }
        }
    }

    /// Observe whether a particular instruction is pruned by CFG reachability.
    /// Register after caller-controlled instruction numbering is complete.
    pub fn observe_pruning(&mut self, inst: Inst) {
        self.observed_pruning.entry(inst).or_insert(false);
    }

    /// Whether a tracked instruction was in a block proved unreachable before
    /// the normal CFG pass removed it from the function.
    pub fn was_pruned_unreachable(&self, inst: Inst) -> bool {
        self.observed_pruning.get(&inst) == Some(&true) && self.func.layout.inst_block(inst).is_none()
    }

    /// Observe whether ordinary alias analysis removes this load by forwarding
    /// the value from an equal, dominating memory location.
    pub fn observe_load_forwarding(&mut self, inst: Inst) {
        self.observed_forwarding.entry(inst).or_insert(false);
    }

    /// Query a registered load after optimization. A removed instruction
    /// without a forwarding witness does not satisfy this observation.
    pub fn was_load_forwarded(&self, inst: Inst) -> bool {
        self.observed_forwarding.get(&inst) == Some(&true) && self.func.layout.inst_block(inst).is_none()
    }

    /// Follow this load when the egraph materializes or duplicates it.
    /// Observing a load does not keep it live or change its placement.
    pub fn observe_movable_load(&mut self, inst: Inst) {
        if let InstructionData::Load { arg, .. } = self.func.dfg.insts[inst] {
            self.observed_load_origins.insert(inst, inst);
            self.observed_load_addresses.insert(inst, arg);
        }
    }

    /// Return the retained instances of an observed load and the exact
    /// address each instance used after the egraph's operand rewrites.
    pub fn observed_load_instances(&self, source: Inst) -> impl Iterator<Item = (Inst, Value)> + '_ {
        self.observed_load_origins.iter().filter_map(move |(&inst, &origin)| {
            (source == origin && self.func.layout.inst_block(inst).is_some())
                .then(|| (inst, *self.observed_load_addresses.get(&inst).expect("observed selected load")))
        })
    }

    fn record_unreachable(&mut self) {
        for (&inst, pruned) in &mut self.observed_pruning {
            if let Some(block) = self.func.layout.inst_block(inst) {
                *pruned |= !self.domtree.is_reachable(block);
            }
        }
    }

    /// Rewrite all SSA aliases while preserving the observed value identities.
    pub fn resolve_all_aliases(&mut self) {
        self.func.dfg.resolve_aliases_with_observers(&mut self.observed_values);
    }

    /// Fork the function and its observations, with fresh analysis and code storage.
    pub fn clone_for_recompile(&self) -> Self {
        let mut context = Self::for_function(self.func.clone());
        context.observed_values.clone_from(&self.observed_values);
        context.observed_uses.clone_from(&self.observed_uses);
        context.observed_pruning.clone_from(&self.observed_pruning);
        context.observed_forwarding.clone_from(&self.observed_forwarding);
        context.observed_scopes.clone_from(&self.observed_scopes);
        context.observed_load_origins.clone_from(&self.observed_load_origins);
        context.observed_load_addresses.clone_from(&self.observed_load_addresses);
        context
    }

    /// Move the function and its observations into a fresh compilation context.
    pub fn into_recompile(self) -> Self {
        let mut context = Self::for_function(self.func);
        context.observed_values = self.observed_values;
        context.observed_uses = self.observed_uses;
        context.observed_pruning = self.observed_pruning;
        context.observed_forwarding = self.observed_forwarding;
        context.observed_scopes = self.observed_scopes;
        context.observed_load_origins = self.observed_load_origins;
        context.observed_load_addresses = self.observed_load_addresses;
        context
    }

    /// Compile the function, and emit machine code into a `Vec<u8>`.
    #[deprecated = "use Context::compile"]
    pub fn compile_and_emit(
        &mut self,
        isa: &dyn TargetIsa,
        mem: &mut Vec<u8>,
        ctrl_plane: &mut ControlPlane,
    ) -> CompileResult<'_, &CompiledCode> {
        let compiled_code = self.compile(isa, ctrl_plane)?;
        mem.extend_from_slice(compiled_code.code_buffer());
        Ok(compiled_code)
    }

    /// Internally compiles the function into a stencil.
    ///
    /// Public only for testing and fuzzing purposes.
    pub fn compile_stencil(
        &mut self,
        isa: &dyn TargetIsa,
        ctrl_plane: &mut ControlPlane,
    ) -> CodegenResult<CompiledCodeStencil> {
        let result;
        trace!("****** START compiling {}", self.func.display_spec());
        {
            let _tt = timing::compile();

            self.verify_if(isa)?;
            self.optimize(isa, ctrl_plane)?;
            result = isa.compile_function(&self.func, &self.domtree, self.want_disasm, ctrl_plane);
        }
        trace!("****** DONE compiling {}\n", self.func.display_spec());
        result
    }

    /// Optimize the function, performing all compilation steps up to
    /// but not including machine-code lowering and register
    /// allocation.
    ///
    /// Public only for testing purposes.
    pub fn optimize(
        &mut self,
        isa: &dyn TargetIsa,
        ctrl_plane: &mut ControlPlane,
    ) -> CodegenResult<()> {
        log::debug!(
            "Number of CLIF instructions to optimize: {}",
            self.func.dfg.num_insts()
        );
        log::debug!(
            "Number of CLIF blocks to optimize: {}",
            self.func.dfg.num_blocks()
        );

        let opt_level = isa.flags().opt_level();
        crate::trace!(
            "Optimizing (opt level {:?}):\n{}",
            opt_level,
            self.func.display()
        );

        if isa.flags().enable_nan_canonicalization() {
            self.canonicalize_nans(isa)?;
        }

        self.legalize_ir(isa);
        let input = if isa.flags().enable_verifier() {
            // The verifier builds both graphs from the legalized function.
            // Keep those graphs for the next pass instead of rebuilding them.
            (self.cfg, self.domtree) = verify_function_and_flowgraph(&self.func, isa)?;
            CleanupInput::VerifiedIrAndGraphs
        } else {
            self.flowgraph();
            CleanupInput::FreshGraphs
        };
        self.prune_and_remove_constant_phis(isa, input)?;

        self.resolve_all_aliases();

        if opt_level != OptLevel::None {
            self.egraph_pass(isa, ctrl_plane)?;
        }

        if self.func.forward_jump_arguments
            && crate::block_arguments::forward_chains(&mut self.func, &self.cfg) != 0
        {
            self.compute_flowgraph_and_cleanup(isa)?;
            self.func.dfg.resolve_all_aliases();
        }

        let prefetches = self.func.aarch64_hoist_prefetch_bases;
        let indexed_loads = self.func.aarch64_hoist_indexed_load_bases;
        let wide_loads = self.func.aarch64_hoist_wide_load_bases;
        if (prefetches || indexed_loads || wide_loads) && isa.name() == "aarch64" {
            let reuse_dominating_bases = cfg!(feature = "std")
                && isa
                    .aarch64_compilation_options()
                    .is_some_and(|options| options.reuse_prefetch_bases);
            if prefetches || indexed_loads {
                crate::prefetch_bases::hoist(
                    &mut self.func,
                    reuse_dominating_bases,
                    prefetches,
                    indexed_loads,
                );
            }
            if wide_loads {
                crate::prefetch_bases::hoist_wide(&mut self.func);
            }
            self.resolve_all_aliases();
            self.verify_if(isa)?;
        }

        Ok(())
    }

    /// Perform function call inlining.
    ///
    /// Returns `true` if any function call was inlined, `false` otherwise.
    pub fn inline(&mut self, inliner: impl Inline) -> CodegenResult<bool> {
        do_inlining(&mut self.func, inliner)
    }

    /// Compile the function,
    ///
    /// Run the function through all the passes necessary to generate
    /// code for the target ISA represented by `isa`. The generated
    /// machine code is not relocated. Instead, any relocations can be
    /// obtained from `compiled_code.buffer.relocs()`.
    ///
    /// Performs any optimizations that are enabled, unless
    /// `optimize()` was already invoked.
    ///
    /// Returns the generated machine code as well as information about
    /// the function's code and read-only data.
    pub fn compile(
        &mut self,
        isa: &dyn TargetIsa,
        ctrl_plane: &mut ControlPlane,
    ) -> CompileResult<'_, &CompiledCode> {
        let stencil = self
            .compile_stencil(isa, ctrl_plane)
            .map_err(|error| CompileError {
                inner: error,
                func: &self.func,
            })?;
        Ok(self
            .compiled_code
            .insert(stencil.apply_params(&self.func.params)))
    }

    /// If available, return information about the code layout in the
    /// final machine code: the offsets (in bytes) of each basic-block
    /// start, and all basic-block edges.
    #[deprecated = "use CompiledCode::get_code_bb_layout"]
    pub fn get_code_bb_layout(&self) -> Option<(Vec<usize>, Vec<(usize, usize)>)> {
        self.compiled_code().map(CompiledCode::get_code_bb_layout)
    }

    /// Creates unwind information for the function.
    ///
    /// Returns `None` if the function has no unwind information.
    #[cfg(feature = "unwind")]
    #[deprecated = "use CompiledCode::create_unwind_info"]
    pub fn create_unwind_info(
        &self,
        isa: &dyn TargetIsa,
    ) -> CodegenResult<Option<crate::isa::unwind::UnwindInfo>> {
        self.compiled_code().unwrap().create_unwind_info(isa)
    }

    /// Run the verifier on the function.
    ///
    /// Also check that the dominator tree and control flow graph are consistent with the function.
    ///
    /// TODO: rename to "CLIF validate" or similar.
    pub fn verify<'a, FOI: Into<FlagsOrIsa<'a>>>(&self, fisa: FOI) -> VerifierResult<()> {
        let mut errors = VerifierErrors::default();
        let _ = verify_context(&self.func, &self.cfg, &self.domtree, fisa, &mut errors);

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }

    /// Run the verifier only if the `enable_verifier` setting is true.
    pub fn verify_if<'a, FOI: Into<FlagsOrIsa<'a>>>(&self, fisa: FOI) -> CodegenResult<()> {
        let fisa = fisa.into();
        if fisa.flags.enable_verifier() {
            self.verify(fisa)?;
        }
        Ok(())
    }

    /// Perform constant-phi removal on the function.
    pub fn remove_constant_phis<'a, FOI: Into<FlagsOrIsa<'a>>>(
        &mut self,
        fisa: FOI,
    ) -> CodegenResult<()> {
        do_remove_constant_phis(&mut self.func, &self.domtree);
        self.verify_if(fisa)?;
        Ok(())
    }

    /// Perform NaN canonicalizing rewrites on the function.
    pub fn canonicalize_nans(&mut self, isa: &dyn TargetIsa) -> CodegenResult<()> {
        // Currently only RiscV64 is the only arch that may not have vector support.
        let has_vector_support = match isa.triple().architecture {
            Architecture::Riscv64(_) => match isa.isa_flags().iter().find(|f| f.name == "has_v") {
                Some(value) => value.as_bool().unwrap_or(false),
                None => false,
            },
            _ => true,
        };
        do_nan_canonicalization(&mut self.func, has_vector_support);
        self.verify_if(isa)
    }

    /// Run the legalizer for `isa` on the function.
    pub fn legalize(&mut self, isa: &dyn TargetIsa) -> CodegenResult<()> {
        self.legalize_ir(isa);
        self.verify_if(isa)
    }

    fn legalize_ir(&mut self, isa: &dyn TargetIsa) {
        // Legalization invalidates the domtree and loop_analysis by mutating the CFG.
        // TODO: Avoid doing this when legalization doesn't actually mutate the CFG.
        self.domtree.clear();
        self.loop_analysis.clear();
        self.cfg.clear();

        // Run some specific legalizations only.
        simple_legalize(&mut self.func, isa);
    }

    /// Compute the control flow graph.
    pub fn compute_cfg(&mut self) {
        self.cfg.compute(&self.func)
    }

    /// Compute dominator tree.
    pub fn compute_domtree(&mut self) {
        self.domtree.compute(&self.func, &self.cfg);
    }

    /// Compute the loop analysis.
    pub fn compute_loop_analysis(&mut self) {
        self.loop_analysis
            .compute(&self.func, &self.cfg, &self.domtree)
    }

    /// Compute the control flow graph and dominator tree.
    pub fn flowgraph(&mut self) {
        self.compute_cfg();
        self.compute_domtree()
    }

    /// Perform unreachable code elimination.
    pub fn eliminate_unreachable_code<'a, FOI>(&mut self, fisa: FOI) -> CodegenResult<()>
    where
        FOI: Into<FlagsOrIsa<'a>>,
    {
        self.record_unreachable();
        eliminate_unreachable_code(&mut self.func, &mut self.cfg, &self.domtree);
        self.verify_if(fisa)
    }

    /// Prune unreachable blocks and then remove constant phis.
    ///
    /// Verification of the pruned function also covers the final state when
    /// the phi pass leaves the function intact. The standalone pass still
    /// verifies its result, since its caller may pass an unverified function.
    pub fn prune_unreachable_and_remove_constant_phis(
        &mut self,
        isa: &dyn TargetIsa,
    ) -> CodegenResult<()> {
        self.prune_and_remove_constant_phis(isa, CleanupInput::CachedGraphs)
    }

    /// Build the flowgraph, prune unreachable blocks, and remove constant phis.
    pub fn compute_flowgraph_and_cleanup(&mut self, isa: &dyn TargetIsa) -> CodegenResult<()> {
        self.flowgraph();
        self.prune_and_remove_constant_phis(isa, CleanupInput::FreshGraphs)
    }

    /// Clean the function and unconditionally validate its IR and cached graphs.
    ///
    /// Cleanup already validates IR before and after phi edits when enabled.
    /// With no intervening edit, only the independent graph-integrity checks
    /// remain. Disabled cleanup verification retains the full verifier below.
    pub fn compute_flowgraph_cleanup_and_verify(
        &mut self,
        isa: &dyn TargetIsa,
    ) -> CodegenResult<()> {
        self.compute_flowgraph_and_cleanup(isa)?;
        if isa.flags().enable_verifier() {
            let _tt = timing::verifier();
            let mut errors = VerifierErrors::default();
            let _ = verify_context_graphs(
                &self.func,
                &self.cfg,
                &self.domtree,
                FlagsOrIsa::from(isa),
                &mut errors,
            );
            if !errors.is_empty() {
                return Err(errors.into());
            }
        } else {
            self.verify(isa)?;
        }
        Ok(())
    }

    fn prune_and_remove_constant_phis(
        &mut self,
        isa: &dyn TargetIsa,
        input: CleanupInput,
    ) -> CodegenResult<()> {
        self.record_unreachable();
        let changes = eliminate_unreachable_code(&mut self.func, &mut self.cfg, &self.domtree);
        let fisa = FlagsOrIsa::from(isa);
        if !fisa.flags.enable_verifier() {
            do_remove_constant_phis(&mut self.func, &self.domtree);
            return Ok(());
        }

        let verified;
        let dominators = if input != CleanupInput::CachedGraphs && !changes.blocks_removed {
            // Clearing an unused table preserves the freshly computed graphs.
            // A verifier run that preceded pruning also covers the current IR
            // precisely when pruning left both blocks and tables untouched.
            if input != CleanupInput::VerifiedIrAndGraphs || changes.tables_cleared {
                verify_ir_with_dominators(&self.func, &self.domtree, fisa)?;
            }
            &self.domtree
        } else {
            let mut errors = VerifierErrors::default();
            let result =
                verify_context_dominators(&self.func, &self.cfg, &self.domtree, fisa, &mut errors);
            if !errors.is_empty() {
                return Err(errors.into());
            }
            verified = result.expect("verification failed without errors");
            &verified
        };

        if do_remove_constant_phis(&mut self.func, &self.domtree) {
            // The edit changes formals, aliases, and actual arguments. Both
            // graphs still apply because the pass preserves block and
            // instruction layout and the order and destinations of all edges.
            verify_ir_with_dominators(&self.func, dominators, fisa)?;
        }
        Ok(())
    }

    /// Replace all redundant loads with the known values in
    /// memory. These are loads whose values were already loaded by
    /// other loads earlier, as well as loads whose values were stored
    /// by a store instruction to the same instruction (so-called
    /// "store-to-load forwarding").
    pub fn replace_redundant_loads(&mut self) -> CodegenResult<()> {
        let mut analysis = AliasAnalysis::new(&self.func, &self.domtree);
        analysis.compute_and_update_aliases(&mut self.func);
        Ok(())
    }

    /// Harvest candidate left-hand sides for superoptimization with Souper.
    #[cfg(feature = "souper-harvest")]
    pub fn souper_harvest(
        &mut self,
        out: &mut std::sync::mpsc::Sender<String>,
    ) -> CodegenResult<()> {
        do_souper_harvest(&self.func, out);
        Ok(())
    }

    /// Run optimizations via the egraph infrastructure.
    pub fn egraph_pass<'a, FOI>(
        &mut self,
        fisa: FOI,
        ctrl_plane: &mut ControlPlane,
    ) -> CodegenResult<()>
    where
        FOI: Into<FlagsOrIsa<'a>>,
    {
        let _tt = timing::egraph();

        trace!(
            "About to optimize with egraph phase:\n{}",
            self.func.display()
        );
        let fisa = fisa.into();
        self.compute_loop_analysis();
        let mut alias_analysis = AliasAnalysis::new(&self.func, &self.domtree);
        let mut pass = EgraphPass::new(
            &mut self.func,
            &self.domtree,
            &self.loop_analysis,
            &mut alias_analysis,
            ctrl_plane,
        );
        pass.run(&mut OperandObservers {
            uses: &self.observed_uses,
            values: &mut self.observed_values,
            forwarded_loads: &mut self.observed_forwarding,
            load_origins: &mut self.observed_load_origins,
        });
        log::debug!("egraph stats: {:?}", pass.stats);
        for &inst in self.observed_load_origins.keys() {
            if let InstructionData::Load { arg, .. } = self.func.dfg.insts[inst] {
                self.observed_load_addresses.insert(inst, arg);
            }
        }
        trace!("After egraph optimization:\n{}", self.func.display());

        self.verify_if(fisa)
    }
}
