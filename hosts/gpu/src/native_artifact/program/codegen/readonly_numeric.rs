//! Register-backed numeric leaf. The funded successful body contains only
//! native words, typed loads/stores, arithmetic and source branches. Boundary and
//! original bounds-error calls are cold and reconcile the existing account.
use crate::native_artifact::codegen::common::{
    aggregates, ssa_words::Words, terminators, word_access::SsaWords,
};
use crate::native_artifact::codegen::control::{CodegenReport, plan::CodePlan};
use crate::native_artifact::codegen::options::{CompilationControls, OptimizationPass};
use crate::native_artifact::compiler::{backend, offset, primitive, set_origin};
use crate::native_artifact::program::codegen::{hooks::Hooks, tail};
use crate::native_artifact::program::prepare::{
    readonly_numeric::{Operation, Proof},
    tail::{Layout, OVERHEAD},
};
use crate::native_artifact::{NativeCompileError, abi::STATUS_ABI};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeScalarOp as Op,
};
use std::collections::{BTreeMap, BTreeSet};
#[path = "numeric_boundary.rs"]
mod boundary;
#[path = "numeric_child_fuel.rs"]
mod child_fuel;
#[path = "numeric_region_outlined.rs"]
pub(in crate::native_artifact) mod outlined;
#[path = "numeric_post_write_bank.rs"]
mod post_write_bank;
#[path = "numeric_post_write_calls.rs"]
pub(super) mod post_write_calls;
#[path = "numeric_snapshots.rs"]
pub(super) mod snapshots;

/// The shared scalar emitter returns an i64 transport word. Mark only the
/// floating division that produced those bits, at its original source point.
pub(super) fn preserve_captured_division(b: &mut FunctionBuilder<'_>, word: Value) {
    use cranelift_codegen::ir::Opcode;
    let dfg = &b.func.dfg;
    if let Some(cast) = dfg.value_def(word).inst()
        && dfg.insts[cast].opcode() == Opcode::Bitcast
        && let [scalar] = dfg.inst_args(cast)
        && dfg.value_type(*scalar) == types::F64
        && let Some(producer) = dfg.value_def(*scalar).inst()
        && dfg.insts[producer].opcode() == Opcode::Fdiv
    {
        b.func.preserve_value_placement(*scalar);
    }
}

#[cfg(test)]
#[path = "numeric_division_placement_tests.rs"]
mod division_placement_tests;

// A cold handoff is emitted by the original source continuation. Its helper
// is the existing ClosedTailEnd call emitted by tail::leave_at, not a new loan.
struct TransactionCold {
    entry: Block,
    ordinary: Block,
    site: usize,
    function: Value,
    context: Value,
    result: Value,
    blocks: BTreeSet<Block>,
}

fn transaction_cold_work(
    function: &cranelift_codegen::ir::Function,
    cfg: &cranelift_codegen::flowgraph::ControlFlowGraph,
    cold: &TransactionCold,
    error: Block,
) -> Result<u64, &'static str> {
    use cranelift_codegen::ir::{InstructionData, Opcode, ValueDef};
    let literal = |value: Value| {
        let value = function.dfg.resolve_aliases(value);
        let ValueDef::Result(inst, 0) = function.dfg.value_def(value) else {
            return None;
        };
        match function.dfg.insts[inst] {
            InstructionData::UnaryImm {
                opcode: Opcode::Iconst,
                imm,
                ..
            } => Some(imm.bits() as u64),
            _ => None,
        }
    };
    if !cold.blocks.contains(&cold.entry) {
        return Err("cold boundary entry is absent");
    }
    let mut reachable = BTreeSet::new();
    let mut pending = vec![cold.entry];
    while let Some(block) = pending.pop() {
        if !reachable.insert(block) {
            continue;
        }
        for next in cfg.succ_iter(block) {
            if cold.blocks.contains(&next) {
                pending.push(next);
            } else if next != cold.ordinary && next != error {
                return Err("cold boundary reaches an unknown exit");
            }
        }
    }
    if reachable != cold.blocks {
        return Err("cold boundary has unreachable emitted blocks");
    }
    let mut indegree = BTreeMap::<Block, usize>::new();
    let mut work = 0u64;
    let mut calls = 0usize;
    for &block in &reachable {
        let mut degree = 0usize;
        for pred in cfg.pred_iter(block) {
            if reachable.contains(&pred.block) {
                degree += 1;
            } else if block != cold.entry {
                return Err("cold boundary has an unknown internal entry");
            }
        }
        indegree.insert(block, degree);
        for inst in function.layout.block_insts(block) {
            let opcode = function.dfg.insts[inst].opcode();
            if opcode.is_call() {
                // Verify the sealed hook identity and exact source continuation,
                // helper and mode, rather than relying on call count alone.
                if opcode != Opcode::CallIndirect {
                    return Err("cold boundary has an unknown call");
                }
                let args = function.dfg.inst_args(inst);
                if args.len() != 8
                    || function.dfg.resolve_aliases(args[0])
                        != function.dfg.resolve_aliases(cold.function)
                    || function.dfg.resolve_aliases(args[1])
                        != function.dfg.resolve_aliases(cold.context)
                    || literal(args[2]) != Some(cold.site as u64)
                    || literal(args[3])
                        != Some(
                            crate::native_artifact::program::protocol::GlobalHelper::ClosedTailEnd
                                .raw(),
                        )
                    || literal(args[6]) != Some(6)
                    || function.dfg.resolve_aliases(args[7])
                        != function.dfg.resolve_aliases(cold.result)
                {
                    return Err("cold boundary call is not its sealed source settlement");
                }
                calls += 1;
            }
            if opcode.is_return()
                || opcode == Opcode::Debugtrap
                || function.dfg.insts[inst].trap_code().is_some()
            {
                return Err("cold boundary has an unsupported trap or return");
            }
            work = work.checked_add(1).ok_or("cold boundary work overflows")?;
        }
    }
    if calls != 1 {
        return Err("cold boundary does not contain its single existing settlement call");
    }
    let mut ready = indegree
        .iter()
        .filter_map(|(&block, &n)| (n == 0).then_some(block))
        .collect::<Vec<_>>();
    let mut visited = 0usize;
    while let Some(block) = ready.pop() {
        visited += 1;
        for next in cfg.succ_iter(block).filter(|next| reachable.contains(next)) {
            let n = indegree.get_mut(&next).ok_or("cold successor is absent")?;
            *n = n.checked_sub(1).ok_or("cold boundary edge count differs")?;
            if *n == 0 {
                ready.push(next);
            }
        }
    }
    if visited != reachable.len() {
        return Err("cold boundary contains a cycle");
    }
    Ok(work)
}

#[derive(serde::Serialize)]
pub(in crate::native_artifact) struct TransactionPartReport {
    pub name: String,
    pub static_instructions: u64,
    pub speculative_compute: u64,
    pub baseline_compute: u64,
    pub auxiliary_compute: u64,
    pub combined_compute: u64,
    pub static_limit: u64,
    pub compute_limit: u64,
    pub comparison_work: u64,
    pub comparison_limit: u64,
}

#[derive(serde::Serialize)]
pub(in crate::native_artifact) struct Report {
    pub header: usize,
    pub parent: Option<u32>,
    pub source_sites: Vec<usize>,
    pub typed_loads: Vec<(usize, u8)>,
    pub movable_capture_reads: Vec<(usize, usize)>,
    pub ordinary_capture_reads: Vec<(usize, usize)>,
    #[serde(skip)]
    pub(super) capture_read_candidates: Vec<super::numeric_captured_reads::Candidate>,
    pub cell_expression_prefixes: Vec<(usize, usize, usize, usize)>,
    pub read_pack_sites: Vec<(usize, usize, u8)>,
    pub source_guarded_read_packs: Vec<usize>,
    pub fully_lowered_read_packs: Vec<usize>,
    pub hoisted_pack_addresses: Vec<(usize, usize, usize, usize)>,
    pub proven_projection_guards: Vec<(usize, u32, usize, u32)>,
    pub proven_boolean_successors: Vec<(usize, u32)>,
    pub proven_scalar_read_guards: Vec<(usize, usize, u32)>,
    pub producer_element_read_guards: Vec<(usize, usize, u32)>,
    pub proven_checked_increment_writes: Vec<(usize, usize, usize, u32, u32)>,
    pub proven_independent_view_increment_writes: Vec<(usize, usize, usize)>,
    pub proven_scalar_arithmetic: Vec<usize>,
    pub guarded_loop_windows: Vec<super::numeric_loop_windows::Report>,
    pub version_entry_gates: Vec<(usize, usize, Option<usize>)>,
    proven_child_entry_checks: Vec<(usize, super::traversal_facts::Check)>,
    pub typed_stores: Vec<(usize, u8)>,
    pub first_change_boundaries: Vec<usize>,
    pub owned_handoff_boundaries: Vec<usize>,
    pub cold_exits: Vec<(usize, usize)>,
    pub length_sites: Vec<usize>,
    pub fused_reductions: Vec<(usize, u32, u64)>,
    pub fused_matrix_maps: Vec<(usize, u32, u64)>,
    /// Emitted source mask selectors and axes; diagnostic metadata only.
    pub masked_matrix_maps: Vec<(usize, u32, u8)>,
    /// Guarded full-scratch copies (site, source selector, bytes); not wire proof.
    pub guarded_map_initializations: Vec<(usize, u32, u32)>,
    /// Additional proved Cartesian domains (site, base, axis/bound/relation bits).
    pub compound_matrix_maps: Vec<(usize, usize, Vec<(u8, u32, u8)>)>,
    pub static_array_extents: Vec<(usize, usize, u64)>,
    pub append_sites: Vec<(usize, u8)>,
    pub bulk_append_sites: Vec<usize>,
    pub capacity_guards: Vec<(usize, usize)>,
    pub refined_capacity_guards: Vec<(usize, usize, usize)>,
    pub scalar_operations: usize,
    pub register_words: usize,
    pub fresh_traversal_words: usize,
    pub bounds_error_spill_words: Vec<(usize, usize)>,
    pub boundary_spill_words: Vec<(&'static str, usize, usize)>,
    pub successful_backedge_helpers: usize,
    pub maximum_source_instructions: usize,
    /// True only when the complete optional transaction was certified and enabled.
    pub transactional_phase_certified: bool,
    /// Source debits whose availability the certified transaction entry covers.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub transaction_entry_funded_sites: Vec<usize>,
    /// Source write and reflected map, populated only for a certified paid continuation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactional_post_write_recurrence: Option<(usize, usize)>,
    /// Compiler-only reason the optional route was declined or held closed.
    pub transactional_phase_decline: Option<String>,
    /// Child factory, private root and geometry emitted on a certified path.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub transactional_bank_views: Vec<(u32, usize, [u64; 3])>,
    pub transactional_phase_prices: Vec<TransactionPartReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fused_projection_consumers: Option<(usize, usize, usize)>,
    /// Source site, target, outer count, fixed axes and bank bytes. Diagnostic
    /// only; ephemeral first-use evidence is never descriptor/image authority.
    pub transactional_map_first_use_facts: Vec<(usize, usize, u64, [u64; 2], u32)>,
    pub fixed_template_instructions: usize,
    pub scalar_input_loads: usize,
    pub scalar_output_stores: usize,
    pub entry_shadow_argument_copies: usize,
    pub private_boundary_words: usize,
    pub source_home_words: usize,
    pub terminal_scalar_words_omitted: usize,
    pub runtime_scalar_path_walks: usize,
    pub guarded_scalar_retirement_nodes: Vec<usize>,
    pub scalar_retirement_mask_words: usize,
    pub tree_nodes: Vec<usize>,
    pub projected_child_debit_nodes: usize,
    pub fuel_derived_child_debit_nodes: usize,
    pub direct_child_edges: Vec<(usize, usize, usize)>,
    // Compiler-local SSA facts, regenerated from checked typed-view recipes.
    // They are never serialized or accepted from a descriptor/image caller.
    #[serde(skip)]
    pub native_extent_bounds: Vec<(Value, u64)>,
}

/// A terminal error never resumes a source consumer. Mode3 still reconciles
/// every owner/view, active-path flag and independent debit, but does not export
/// private scalar payload. Derive payload homes from actual typed bindings,
/// rather than treating an arbitrary scratch-word range as discardable.
fn terminal_scalars(
    proof: &Proof,
    tree: Option<&crate::native_artifact::program::prepare::numeric_tree::Proof>,
) -> Result<BTreeSet<usize>, NativeCompileError> {
    let mut words = proof
        .frames
        .iter()
        .flat_map(|frame| frame.scalar_slots())
        .collect::<BTreeSet<_>>();
    words.extend(
        proof
            .scalar_inputs
            .iter()
            .chain(&proof.scalar_outputs)
            .chain(&proof.scalar_captures)
            .map(|binding| binding.word),
    );
    words.extend(
        proof
            .cold_scalars
            .iter()
            .flat_map(|(_, bindings)| bindings.iter().map(|binding| binding.word)),
    );
    if let Some(tree) = tree {
        words.extend(
            tree.nodes
                .iter()
                .flat_map(|node| node.scalar_bindings.iter().map(|binding| binding.word)),
        );
        if words
            .iter()
            .any(|word| (tree.counters..=tree.bank()).contains(word))
        {
            return Err(backend(
                "terminal scalar payload overlaps numeric tree accounting",
            ));
        }
    }
    if words.iter().any(|word| *word >= proof.words) {
        return Err(backend(
            "terminal scalar payload exceeds its checked private bank",
        ));
    }
    Ok(words)
}

impl Report {
    fn source_instructions(&mut self, instructions: usize) -> Result<(), NativeCompileError> {
        self.maximum_source_instructions = self.maximum_source_instructions.max(instructions);
        // Cold synchronization is covered by the fixed boundary envelope.
        if instructions > OVERHEAD as usize + self.register_words * 2 {
            return Err(backend("numeric leaf exceeds finite source envelope"));
        }
        Ok(())
    }
}

pub(super) fn slots(
    code: CodePlan<'_>,
    proof: &Proof,
    state: usize,
    shadow: usize,
) -> Result<BTreeSet<usize>, NativeCompileError> {
    super::numeric_words::source_slots(
        code,
        proof.sites.iter().copied(),
        &proof.actions,
        (state..state + 3).chain(shadow..shadow + proof.words),
    )
}

pub(super) fn fresh_words(
    code: CodePlan<'_>,
    proof: &Proof,
    shadow: usize,
    slots: &BTreeSet<usize>,
) -> Result<BTreeSet<usize>, NativeCompileError> {
    let CodePlan::Program(program) = code else {
        return Err(backend("numeric fresh words lack managed program"));
    };
    let mut fresh = BTreeSet::new();
    for &value in &proof.fresh_values {
        if program.metadata().plan.values()[value as usize]
            .scalar_kind()
            .is_some()
        {
            fresh.insert(value as usize);
        }
        if let Some(fields) = proof.fields(value) {
            fresh.extend(fields.iter().flatten().map(|field| shadow + field));
        }
        if let Some((base, count)) = program.metadata().scalar_aggregates.slot_at(value as usize) {
            fresh.extend(base..base + count);
        }
    }
    fresh.retain(|slot| slots.contains(slot));
    Ok(fresh)
}

pub(in crate::native_artifact) fn emit_entry(
    controls: &CompilationControls,
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    locals: Value,
    user_context: Value,
    outlined_function: Option<cranelift_codegen::ir::FuncRef>,
    outlined_body: bool,
    code: CodePlan<'_>,
    closed: &Layout,
    site: usize,
    hooks: &Hooks,
    ordinary_blocks: &[Option<Block>],
    error: Block,
    outline: super::numeric_outlined::Entry,
    reports: &mut CodegenReport,
) -> Result<bool, NativeCompileError> {
    if !controls.enabled(OptimizationPass::ScalarLoops) {
        return Ok(false);
    }
    let Some(id) = closed.header(site) else {
        return Ok(false);
    };
    let region = &closed.regions[id];
    if region.numeric_subtree() && !controls.enabled(OptimizationPass::NumericTrees) {
        return Ok(false);
    }
    let Some(proof) = &region.numeric else {
        return Ok(false);
    };
    if region.tail.header() as usize != site {
        return Ok(false);
    }
    let CodePlan::Program(program) = code else {
        return Err(backend("numeric leaf lacks managed program"));
    };
    let setup_start = b.func.dfg.num_insts();
    tail::resume_cold(controls.options(), b, locals, region, site, hooks, error)?;
    let ordinary = b.create_block();
    let selected = b.create_block();
    let ready = b.ins().load(
        types::I64,
        tail::flags(controls.options(), region),
        locals,
        offset(region.words)?,
    );
    let ready = b.ins().icmp_imm(IntCC::NotEqual, ready, 0);
    b.ins().brif(ready, selected, &[], ordinary, &[]);
    b.switch_to_block(selected);
    if let super::numeric_outlined::Entry::Call(function) = outline {
        let gate_work = b.func.dfg.num_insts() - setup_start;
        if let Some(packet) = super::numeric_packet::Recipe::derive(code, region)? {
            packet.call(
                b,
                function,
                frame,
                locals,
                hooks,
                ordinary_blocks[region.tail.exit() as usize].unwrap(),
                ordinary,
                error,
                gate_work,
            )?;
        } else {
            super::numeric_outlined::call(
                b,
                function,
                frame,
                locals,
                hooks,
                ordinary_blocks[region.tail.exit() as usize].unwrap(),
                ordinary,
                error,
                gate_work,
            )?;
        }
        return Ok(true);
    }
    if let Some(function) = outlined_function {
        outlined::call(
            b,
            function,
            frame,
            locals,
            user_context,
            region,
            ordinary_blocks,
            ordinary,
            error,
        )?;
        b.switch_to_block(ordinary);
        return Ok(true);
    }
    let shadow = region
        .shadow
        .ok_or_else(|| backend("numeric region lacks scratch home"))?;
    let slots = slots(code, proof, region.words, shadow)?;
    let candidates =
        snapshots::source_words(code, proof, shadow, &proof.boundary_values.candidates)?;
    if region.numeric_tree.is_none()
        && !proof.boundary_values.candidates.is_empty()
        && slots
            .iter()
            .copied()
            .filter(|slot| {
                !(region.words..region.words + 3).contains(slot)
                    && !(shadow..shadow + proof.words).contains(slot)
            })
            .chain(shadow..shadow + proof.scalar_words)
            .any(|slot| !candidates.contains(&slot))
    {
        return Err(backend("numeric exit query omits a registered source word"));
    }
    let register_words = slots.len();
    let mut fresh = BTreeSet::new();
    for &value in &proof.fresh_values {
        if program.metadata().plan.values()[value as usize]
            .scalar_kind()
            .is_some()
        {
            fresh.insert(value as usize);
        }
        if let Some(fields) = proof.fields(value) {
            fresh.extend(fields.iter().flatten().map(|field| shadow + field));
        }
        if let Some((base, count)) = program.metadata().scalar_aggregates.slot_at(value as usize) {
            fresh.extend(base..base + count);
        }
    }
    fresh.retain(|slot| slots.contains(slot));
    if register_words > proof.boundary_words {
        return Err(backend(
            "numeric backend homes exceed independent boundary inventory",
        ));
    }
    let bank = if proof.scalar_inputs.is_empty()
        && proof.scalar_captures.is_empty()
        && region.numeric_tree.is_none()
    {
        b.ins().iconst(types::I64, 0)
    } else {
        b.ins()
            .load(types::I64, MemFlags::new(), hooks.arguments, 16)
    };
    let prefix_inputs = super::numeric_words::prefix_inputs(b, bank, proof, error)?;
    let packet = if matches!(outline, super::numeric_outlined::Entry::PacketBody { .. }) {
        Some(
            super::numeric_packet::Recipe::derive(code, region)?
                .ok_or_else(|| backend("admitted numeric packet recipe differs"))?,
        )
    } else {
        None
    };
    // These facts describe canonical homes, including cold spills and reloads.
    // A packet initializer describes its distinct input storage independently.
    let home_flags = |slot| {
        if (region.words..region.words + 3).contains(&slot)
            || (shadow..shadow + proof.words).contains(&slot)
        {
            tail::flags(controls.options(), region)
        } else {
            crate::native_artifact::codegen::common::memory_regions::program_locals(
                controls.options(),
            )
        }
    };
    let mut entry_zero_words = BTreeSet::new();
    let mut words =
        if let (Some(packet), super::numeric_outlined::Entry::PacketBody { input, .. }) =
            (&packet, outline)
        {
            packet.words(b, locals, input, code, slots.clone(), home_flags)?
        } else {
            Words::new_with_initial_regions(
                b,
                locals,
                code,
                slots.clone(),
                |b, slot| {
                    if !(shadow..shadow + proof.words).contains(&slot) {
                        return Ok(None);
                    }
                    let relative = slot - shadow;
                    if let Some(tree) = &region.numeric_tree {
                        if relative == tree.bank() {
                            return Ok(Some(bank));
                        }
                        if relative == tree.active(0) {
                            return Ok(Some(b.ins().iconst(types::I64, 1)));
                        }
                    }
                    if let Some(&value) = prefix_inputs.get(&relative) {
                        return Ok(Some(value));
                    }
                    if let Some(binding) = proof
                        .scalar_inputs
                        .iter()
                        .chain(&proof.scalar_captures)
                        .find(|binding| binding.word == relative)
                    {
                        let at = binding
                            .physical
                            .checked_mul(2)
                            .ok_or_else(|| backend("numeric scalar import offset overflows"))?;
                        return Ok(Some(b.ins().load(
                            types::I64,
                            MemFlags::new(),
                            bank,
                            offset(at)?,
                        )));
                    }
                    let metadata_input = proof.arrays.iter().enumerate().any(|(array, _)| {
                        (proof.view(array)..proof.view(array) + 4).contains(&relative)
                            || proof.capacity(array) == Some(relative)
                            || proof.map_bank(array) == Some(relative)
                    });
                    if metadata_input {
                        Ok(Some(b.ins().load(
                            types::I64,
                            MemFlags::new(),
                            hooks.arguments,
                            offset(2 + relative)?,
                        )))
                    } else {
                        entry_zero_words.insert(relative);
                        Ok(Some(b.ins().iconst(types::I64, 0)))
                    }
                },
                |slot| {
                    if (region.words..region.words + 3).contains(&slot)
                        || (shadow..shadow + proof.words).contains(&slot)
                    {
                        tail::flags(controls.options(), region)
                    } else {
                        crate::native_artifact::codegen::common::memory_regions::program_locals(
                            controls.options(),
                        )
                    }
                },
            )?
        };
    for (at, array) in proof.arrays.iter().enumerate() {
        if matches!(array.width, 1 | 2 | 4 | 8) {
            // Runtime unsigned_matrix_native_view validates the actual packed
            // slice and retained owner. Rust slices/Vec allocations cannot
            // exceed isize::MAX bytes; appends additionally retain the checked
            // fixed physical capacity. Never infer this for rows/columns:
            // a zero-element matrix can have an arbitrarily large empty axis.
            let upper = i64::MAX as u64 / u64::from(array.width);
            words.bound_native_extent(shadow + proof.view(at) + 1, upper);
            if let Some(capacity) = proof.capacity(at) {
                words.bound_native_extent(shadow + capacity, upper);
            }
        }
    }
    let fuel_debits = region
        .numeric_tree
        .as_ref()
        .filter(|tree| {
            controls.enabled(OptimizationPass::FuelDerivedNumericDebits)
                && controls.enabled(OptimizationPass::ProjectedNumericDebits)
                && tree.projected_child_debits()
        })
        .map(|tree| {
            super::numeric_fuel_debits::Anchors::new(b, &words, region.words, shadow, tree)
        });
    let retirement = region
        .numeric_tree
        .as_ref()
        .filter(|_| controls.enabled(OptimizationPass::ScalarHomeRetirement))
        .map(|tree| {
            super::numeric_retirement::ScalarHomes::new(
                b,
                tree.nodes
                    .iter()
                    .enumerate()
                    .skip(1)
                    .filter(|(_, node)| !node.scalar_bindings.is_empty())
                    .map(|(index, _)| index),
            )
        });
    // Every ordinary scalar operand home is retained conservatively. Private
    // virtual-frame intermediates have no cold consumer: reconciliation reads
    // only current carrier/result leaves and exact view/flag/capacity lanes.
    let source_homes = super::numeric_words::source_slots(
        code,
        proof.sites.iter().copied(),
        &proof.actions,
        core::iter::empty(),
    )?;
    let liveness = controls
        .enabled(OptimizationPass::SourceLiveness)
        .then(|| super::source_liveness::Liveness::derive(program, &source_homes))
        .transpose()
        .map_err(backend)?;
    let mut private_live = BTreeSet::new();
    private_live.extend(proof.scalar_inputs.iter().map(|binding| binding.word));
    private_live.extend(proof.scalar_outputs.iter().map(|binding| binding.word));
    private_live.extend(
        proof
            .cold_scalars
            .iter()
            .flat_map(|(_, bindings)| bindings.iter().map(|binding| binding.word)),
    );
    if let Some(tree) = &region.numeric_tree {
        private_live.extend(
            tree.nodes
                .iter()
                .flat_map(|node| node.scalar_bindings.iter().map(|binding| binding.word)),
        );
    }
    private_live.extend(proof.scalar_words..proof.words);
    let exact_private = if controls.enabled(OptimizationPass::PrivateLiveness) {
        proof
            .sites
            .iter()
            .copied()
            .chain([region.tail.exit() as usize])
            .map(|site| {
                Ok((
                    site,
                    super::private_liveness::at(
                        proof,
                        region.numeric_tree.as_ref(),
                        site,
                        region.tail.exit() as usize,
                        controls.enabled(OptimizationPass::ProjectedNumericDebits),
                    )?,
                ))
            })
            .collect::<Result<BTreeMap<_, _>, NativeCompileError>>()?
    } else {
        BTreeMap::new()
    };
    let live_at = |site| {
        let source = liveness
            .as_ref()
            .map_or(&source_homes, |live| live.at(site));
        let private = exact_private.get(&site).unwrap_or(&private_live);
        source
            .iter()
            .copied()
            .chain(region.words..region.words + 3)
            .chain(private.iter().map(|word| shadow + word))
            .collect::<BTreeSet<_>>()
    };
    let terminal_scalars = if controls.enabled(OptimizationPass::PrivateLiveness) {
        terminal_scalars(proof, region.numeric_tree.as_ref())?
    } else {
        BTreeSet::new()
    };
    let setup_work = b.func.dfg.num_insts() - setup_start;
    let exit = b.create_block();
    let bailouts = if let Some(tree) = &region.numeric_tree {
        tree.nodes
            .iter()
            .map(|node| (node.tail.header() as usize, b.create_block()))
            .collect::<BTreeMap<_, _>>()
    } else {
        BTreeMap::from([(region.tail.header() as usize, b.create_block())])
    };
    let failed = b.create_block();
    b.append_block_param(failed, types::I64);
    b.set_cold_block(failed);
    let mut boundaries = BTreeSet::from([exit, failed]);
    boundaries.extend(bailouts.values().copied());
    let blocks = proof
        .sites
        .iter()
        .map(|&s| (s as u32, b.create_block()))
        .collect::<BTreeMap<_, _>>();
    let target = |site| {
        if site == region.tail.exit() {
            exit
        } else {
            blocks[&site]
        }
    };
    let read_packs = super::numeric_read_packs::derive(&program.metadata().plan.facts(), proof);
    let cell_prefixes = if controls.enabled(OptimizationPass::CellExpressionPrefixes) {
        super::numeric_cell_prefix::derive(&program.metadata().plan.facts(), proof)
    } else {
        Vec::new()
    };

    let movable_captures = if outlined_body
        && controls.enabled(OptimizationPass::GuardedNumericLoads)
        && controls.enabled(OptimizationPass::MovableCaptureReads)
    {
        super::numeric_captured_reads::stable_arrays(code, region, proof)
    } else {
        BTreeSet::new()
    };
    let boolean_successors =
        super::numeric_branches::derive(&program.metadata().plan.facts(), proof);
    let versions = super::numeric_loop_windows::derive(
        code,
        proof,
        shadow,
        b,
        &read_packs,
        controls.enabled(OptimizationPass::ChildFunding),
    );
    let checks = versions
        .iter()
        .map(|v| (v.initialize, v.queries(proof)))
        .collect();
    let traversal = super::numeric_traversal::derive(code, proof, shadow, &checks, &[], false);
    let producer_reads = if controls.enabled(OptimizationPass::ProducerElementRanges) {
        super::numeric_traversal::producer_reads(code, proof, controls)
    } else {
        BTreeSet::new()
    };
    // The optional route starts only after the first ordinary root debit. Its
    // gate remains closed unless all work is certified. The
    // post-debit entry values stay in the existing synchronous loan.
    let mut transaction_decline = None;
    let mut prefix_recipe = None;
    let transaction_recipe = if controls.enabled(OptimizationPass::TransactionalNumericPhases) {
        let admitted = (|| -> Result<_, &'static str> {
            if !controls.enabled(OptimizationPass::AffineMapCells) {
                return Err("maintained affine cells are disabled");
            }
            if !controls.enabled(OptimizationPass::MaskedMatrixMaps) {
                return Err("masked matrix maps are disabled");
            }
            if !controls.enabled(OptimizationPass::SelectiveScratchInitialization) {
                return Err("selective scratch initialization is disabled");
            }
            if matches!(outline, super::numeric_outlined::Entry::PacketBody { .. }) {
                return Err("packet-body stack ownership is unsupported");
            }
            if region.numeric_tree.is_some() || !versions.is_empty() {
                return Err("numeric trees or window versions are unsupported");
            }
            if !proof
                .phase
                .as_ref()
                .is_some_and(|phase| !phase.checked_children && phase.loops.len() == 1)
            {
                return Err("a single unchecked source phase was not proved");
            }
            if proof.arrays.iter().any(|array| array.appends) {
                return Err("append-capable arrays are unsupported");
            }
            let prefix = crate::native_artifact::program::prepare::numeric_phase::post_write::PostWrite::derive(
                &program.metadata().plan.facts(), &program.metadata().buffer_frames,
                &program.metadata().scalar_aggregates, &region.tail, proof,
            );
            let paired = prefix.and_then(|prefix| {
                let Operation::Map { replacement } = proof.action(prefix.map_site)? else { return None; };
                let recipe = crate::native_artifact::program::prepare::numeric_phase::paired_maps::Recipe::derive(
                    &program.metadata().plan, proof, replacement,
                )?;
                (slots.contains(&(shadow + proof.view(prefix.array)))
                    && slots.contains(&(shadow + prefix.tag_word)))
                    .then_some((prefix, recipe))
            });
            if paired.is_none()
                && !proof.actions.iter().all(|(_, action)| {
                    matches!(
                        action,
                        Operation::Frame
                            | Operation::ArrayCopy
                            | Operation::Reduce { .. }
                            | Operation::Map { .. }
                            | Operation::Fallback
                    )
                })
            {
                return Err("the phase contains an unsupported source action");
            }
            let mut targets = BTreeSet::new();
            let mut direct = 0usize;
            for (_, action) in &proof.actions {
                let Operation::Map { replacement } = action else {
                    continue;
                };
                let post_target = paired
                    .as_ref()
                    .is_some_and(|(p, _)| p.array == replacement.target);
                if !targets.insert(replacement.target)
                    || (!post_target && proof.map_bank(replacement.target).is_none())
                {
                    return Err("a map target lacks a unique private bank");
                }
                if super::numeric_phase_maps::transactional_cell(
                    &program.metadata().plan,
                    proof,
                    replacement,
                )
                .is_some()
                {
                    direct += 1;
                }
            }
            if !proof
                .map_banks
                .iter()
                .all(|bank| targets.contains(&bank.array))
            {
                return Err("a private bank has no source map owner");
            }
            if direct == 0 && paired.is_none() {
                return Err("no source-proved same-cell affine map was admitted");
            }
            let root = if let Some((post, _)) = &paired {
                crate::native_artifact::program::prepare::numeric_transaction::derive_root_after_write(
                    &program.metadata().plan.facts(), &program.metadata().buffer_frames,
                    &program.metadata().scalar_aggregates, &region.tail, post,
                )
            } else {
                crate::native_artifact::program::prepare::numeric_transaction::derive_root(
                    &program.metadata().plan.facts(),
                    &program.metadata().buffer_frames,
                    &program.metadata().scalar_aggregates,
                    &region.tail,
                )
            }?;
            if let crate::native_artifact::program::prepare::numeric_transaction::RootLimit::Capture(value) = root.limit {
                if !slots.contains(&(value as usize)) { return Err("immutable root bound has no entry word"); }
            }
            prefix_recipe = paired;
            Ok(root)
        })();
        match admitted {
            Ok(root) => Some(root),
            Err(reason) => {
                transaction_decline = Some(reason);
                None
            }
        }
    } else {
        None
    };
    let mut entry_covers_debits = false;
    let transaction = if let Some(root) = transaction_recipe {
        let phase = proof.phase.as_ref().unwrap();
        let per_compute = phase.loops[0]
            .compute
            .checked_add(phase.replay_credit)
            .and_then(|start| {
                phase
                    .summaries
                    .iter()
                    .try_fold(start, |n, debit| n.checked_add(debit.compute))
            });
        let per_comparison = phase.loops[0]
            .comparison
            .checked_add(phase.replay_comparison)
            .and_then(|start| {
                phase
                    .summaries
                    .iter()
                    .try_fold(start, |n, debit| n.checked_add(debit.comparison))
            });
        if let (Some(per_compute), Some(per_comparison)) = (per_compute, per_comparison) {
            entry_covers_debits = phase.transaction_covers_debits(
                &root,
                region.tail.header() as usize,
                region.compute,
                region.comparison,
            );
            let transaction_blocks = proof
                .sites
                .iter()
                .map(|&at| (at as u32, b.create_block()))
                .collect::<BTreeMap<_, _>>();
            let rollback = b.create_block();
            let entry = b.create_block();
            let baseline_post = b.create_block();
            let candidate_post = b.create_block();
            let dirty = proof
                .map_banks
                .iter()
                .map(|bank| {
                    let var = b.declare_var(types::I64);
                    (bank.array, var)
                })
                .collect::<BTreeMap<_, _>>();
            b.ins().jump(target(region.tail.header()), &[]);
            Some((
                transaction_blocks,
                rollback,
                dirty,
                entry,
                baseline_post,
                candidate_post,
                root,
                per_compute,
                per_comparison,
            ))
        } else {
            transaction_decline = Some("whole-phase funding envelope overflows");
            b.ins().jump(target(region.tail.header()), &[]);
            None
        }
    } else {
        b.ins().jump(target(region.tail.header()), &[]);
        None
    };
    let working_bank = transaction
        .as_ref()
        .and(prefix_recipe.as_ref())
        .map(|(p, _)| post_write_bank::WorkingBank::new(b, *p));
    let transaction_bank_views = (transaction.is_some()
        && controls.enabled(OptimizationPass::TransactionalBankViews))
    .then(|| {
        super::numeric_phase_reductions::BankViews::derive(
            proof,
            prefix_recipe.as_ref().map(|(post, _)| post),
        )
    });
    let projection_group = (transaction_bank_views.is_some()
        && entry_covers_debits
        && controls.enabled(OptimizationPass::PhaseProjectionConsumers))
        .then(|| crate::native_artifact::program::prepare::numeric_phase::projection_consumers::ReductionGroup::derive(
            &program.metadata().plan,
            proof,
        )).flatten().filter(|g| g.paired(proof).is_some());
    let mut bank_controls = BTreeSet::new();
    let mut scalar_failure_entries = BTreeMap::new();
    let mut first_write_debits = None;
    let mut bank_pointers = None;
    let mut transaction_snapshot = None;
    let mut transaction_gate_inst = None;
    let mut transaction_candidate_paid_edge = None;
    let mut report = Report {
        header: site,
        parent: region.tail.parent(),
        source_sites: proof.sites.clone(),
        producer_element_read_guards: Vec::new(),
        native_extent_bounds: Vec::new(),
        typed_loads: Vec::new(),
        movable_capture_reads: Vec::new(),
        ordinary_capture_reads: Vec::new(),
        capture_read_candidates: Vec::new(),
        cell_expression_prefixes: Vec::new(),
        read_pack_sites: Vec::new(),
        source_guarded_read_packs: Vec::new(),
        fully_lowered_read_packs: Vec::new(),
        hoisted_pack_addresses: Vec::new(),
        proven_boolean_successors: boolean_successors
            .iter()
            .map(|(&site, &next)| (site, next))
            .collect(),
        proven_projection_guards: Vec::new(),
        proven_scalar_read_guards: Vec::new(),
        proven_checked_increment_writes: Vec::new(),
        proven_independent_view_increment_writes: Vec::new(),
        proven_scalar_arithmetic: Vec::new(),
        guarded_loop_windows: versions.iter().map(|v| v.report(proof)).collect(),
        version_entry_gates: Vec::new(),
        proven_child_entry_checks: Vec::new(),
        typed_stores: Vec::new(),
        first_change_boundaries: Vec::new(),
        owned_handoff_boundaries: Vec::new(),
        cold_exits: proof
            .exits
            .iter()
            .map(|exit| (exit.from, exit.to))
            .collect(),
        length_sites: Vec::new(),
        fused_reductions: Vec::new(),
        fused_matrix_maps: Vec::new(),
        masked_matrix_maps: Vec::new(),
        guarded_map_initializations: Vec::new(),
        compound_matrix_maps: Vec::new(),
        static_array_extents: Vec::new(),
        append_sites: Vec::new(),
        bulk_append_sites: Vec::new(),
        capacity_guards: Vec::new(),
        refined_capacity_guards: Vec::new(),
        scalar_operations: 0,
        register_words,
        fresh_traversal_words: fresh.len(),
        bounds_error_spill_words: Vec::new(),
        boundary_spill_words: Vec::new(),
        successful_backedge_helpers: 0,
        maximum_source_instructions: 0,
        transactional_phase_certified: false,
        transaction_entry_funded_sites: Vec::new(),
        transactional_post_write_recurrence: None,
        transactional_phase_decline: transaction_decline.map(str::to_owned),
        transactional_phase_prices: Vec::new(),
        fused_projection_consumers: None,
        transactional_bank_views: Vec::new(),
        transactional_map_first_use_facts: Vec::new(),
        fixed_template_instructions: 0,
        scalar_input_loads: proof.scalar_inputs.len() + proof.scalar_captures.len(),
        scalar_output_stores: (proof.scalar_inputs.len() + proof.scalar_outputs.len()) * 2,
        entry_shadow_argument_copies: 0,
        private_boundary_words: exact_private
            .values()
            .map(BTreeSet::len)
            .max()
            .unwrap_or(private_live.len()),
        source_home_words: source_homes.len(),
        terminal_scalar_words_omitted: 0,
        runtime_scalar_path_walks: 0,
        guarded_scalar_retirement_nodes: region.numeric_tree.as_ref().map_or_else(
            Vec::new,
            |tree| {
                if retirement.is_none() {
                    return Vec::new();
                }
                tree.nodes
                    .iter()
                    .skip(1)
                    .filter(|node| !node.scalar_bindings.is_empty())
                    .map(|node| node.tail.header() as usize)
                    .collect()
            },
        ),
        scalar_retirement_mask_words: retirement.as_ref().map_or(0, |r| r.word_count()),
        tree_nodes: region.numeric_tree.as_ref().map_or_else(Vec::new, |tree| {
            tree.nodes
                .iter()
                .map(|n| n.tail.header() as usize)
                .collect()
        }),
        projected_child_debit_nodes: region.numeric_tree.as_ref().map_or(0, |tree| {
            if controls.enabled(OptimizationPass::ProjectedNumericDebits)
                && tree.projected_child_debits()
            {
                tree.nodes.len() - 1
            } else {
                0
            }
        }),
        fuel_derived_child_debit_nodes: region.numeric_tree.as_ref().map_or(0, |tree| {
            if fuel_debits.is_some() {
                tree.nodes.len() - 1
            } else {
                0
            }
        }),
        direct_child_edges: region.numeric_tree.as_ref().map_or_else(Vec::new, |tree| {
            tree.nodes
                .iter()
                .skip(1)
                .map(|n| {
                    (
                        n.tail.initialize() as usize,
                        n.tail.header() as usize,
                        n.tail.exit() as usize,
                    )
                })
                .collect()
        }),
    };
    // Both bodies share the same admitted SSA homes and loan. A guard is
    // evaluated afresh only at the canonical initialize edge. Each version's
    // latch returns to its own header; exits rejoin the existing parent.
    // The optional certificate assigns every actually emitted block to its
    // originating source action and epoch; unknown ownership declines it.
    let mut transaction_site_blocks = BTreeMap::<(bool, usize), BTreeSet<Block>>::new();
    let mut transaction_loops = Vec::new();
    let mut transaction_external = BTreeSet::<Block>::new();
    let mut transaction_cold = Vec::<TransactionCold>::new();
    let transaction_slots = super::numeric_phase_reductions::SlotInventory::default();
    let mut transaction_preflight_done = false;
    let mut transaction_inventory_ok = true;
    let transaction_layout_before = b.func.layout.blocks().collect::<BTreeSet<_>>();
    let emitted_sites = proof
        .sites
        .iter()
        .map(|&site| (None, site, false))
        .chain(versions.iter().flat_map(|version| {
            version
                .sites
                .iter()
                .map(move |&site| (Some(version), site, false))
        }))
        .chain(
            transaction
                .iter()
                .flat_map(|_| proof.sites.iter().map(|&site| (None, site, true))),
        );
    for (version, site, transactional) in emitted_sites {
        if transactional && !transaction_preflight_done {
            transaction_preflight_done = true;
            // The baseline has now emitted every source action. Before emitting
            // any candidate slot, verify its exact source/region subset.
            transaction_inventory_ok = proof.actions.iter().all(|(site, action)| match action {
                Operation::Reduce { fold } => {
                    transaction_slots.preflight(*site, &fold.source.region, false, None)
                }
                Operation::Map { replacement } => {
                    let direct = super::numeric_phase_maps::transactional_cell(
                        &program.metadata().plan,
                        proof,
                        replacement,
                    )
                    .is_some();
                    let scratch = if direct {
                        Some(None)
                    } else {
                        replacement
                            .source
                            .elements
                            .checked_mul(u64::from(proof.arrays[replacement.target].width))
                            .and_then(|bytes| u32::try_from(bytes).ok())
                            .filter(|&bytes| bytes > 0 && bytes <= 65536)
                            .map(Some)
                    };
                    scratch.is_some_and(|scratch| {
                        transaction_slots.preflight(
                            *site,
                            &replacement.source.region,
                            direct,
                            scratch,
                        )
                    })
                }
                _ => true,
            });
            if !transaction_inventory_ok {
                report.transactional_phase_decline =
                    Some("candidate source stack inventory differs from baseline".into());
                let (_, _, _, _, baseline_post, candidate_post, _, _, _) =
                    transaction.as_ref().unwrap();
                if let Some(bank) = &working_bank {
                    b.switch_to_block(bank.entry);
                    b.ins().jump(*baseline_post, &[]);
                }
                b.switch_to_block(*candidate_post);
                b.ins().jump(*baseline_post, &[]);
                break;
            }
            if let (Some(bank), Some((prefix, _))) = (&working_bank, &prefix_recipe) {
                let (_, _, _, _, ordinary, ready, _, _, _) = transaction.as_ref().unwrap();
                let before = b.func.layout.blocks().collect::<BTreeSet<_>>();
                b.switch_to_block(bank.entry);
                let bindings: &Vec<(usize, Value)> = transaction_snapshot
                    .as_ref()
                    .ok_or_else(|| backend("post-write entry lost its paid source words"))?;
                let original = bindings
                    .iter()
                    .find(|(word, _)| *word == shadow + proof.view(prefix.array))
                    .map(|(_, pointer)| *pointer)
                    .ok_or_else(|| backend("post-write source pointer is absent"))?;
                let scratch = transaction_slots
                    .source(prefix.map_site, true)
                    .scratch(b, bank.bytes())?;
                bank.materialize(
                    b,
                    &words,
                    proof,
                    shadow,
                    scratch,
                    original,
                    *ordinary,
                    *ready,
                    &mut transaction_loops,
                )?;
                bank_pointers = Some((scratch, original));
                bank_controls.extend(
                    b.func
                        .layout
                        .blocks()
                        .filter(|block| !before.contains(block)),
                );
            }
        }
        let bank_views = if transactional {
            transaction_bank_views.as_ref()
        } else {
            None
        };
        let source_slots = (transaction.is_some() && version.is_none())
            .then(|| transaction_slots.source(site, transactional));
        let complete_pack = |pack: &super::numeric_read_packs::Pack| {
            pack.source_window
                && version.is_some_and(|v| {
                    v.facts.flat_arrays.contains(&pack.array) && pack.confined_to(&v.blocks)
                })
        };
        // A completed packed read replaces its entire confined expression.
        // Do not manufacture unreachable byte definitions and their SSA joins
        // in the selected loop. Original checked code is emitted separately.
        if read_packs
            .iter()
            .any(|pack| pack.first != site && pack.contains(site) && complete_pack(pack))
        {
            continue;
        }
        let target = |site| {
            if transactional
                && site == region.tail.exit()
                && let Some(bank) = &working_bank
            {
                bank.finish
            } else if transactional && site != region.tail.exit() {
                transaction.as_ref().unwrap().0[&site]
            } else if let Some(block) = version.and_then(|v| v.blocks.get(&site)) {
                *block
            } else if site == region.tail.exit() {
                exit
            } else {
                blocks[&site]
            }
        };
        let traversal = version.map_or(&traversal, |v| &v.facts);
        b.switch_to_block(target(site as u32));
        // A cold action may hand off the loan or publish its private pointer.
        // Rewind to the paid source continuation while the canonical owner is intact.
        if transactional
            && working_bank.is_some()
            && matches!(
                proof.action(site),
                Some(Operation::Write { .. } | Operation::Fallback)
            )
        {
            let here = target(site as u32);
            b.ins().jump(transaction.as_ref().unwrap().1, &[]);
            transaction_site_blocks.insert((true, site), BTreeSet::from([here]));
            continue;
        }
        let reduction_miss = proof
            .action(site)
            .and_then(Operation::summary_after)
            .is_some()
            .then(|| {
                if transactional {
                    transaction.as_ref().unwrap().1
                } else {
                    b.create_block()
                }
            });
        if matches!(proof.action(site), Some(Operation::Fallback))
            || (reduction_miss.is_some() && !transactional)
        {
            let cold = reduction_miss.unwrap_or_else(|| target(site as u32));
            let cold_layout_before = if transaction.is_some() && version.is_none() {
                Some(b.func.layout.blocks().collect::<BTreeSet<_>>())
            } else {
                None
            };
            if transaction.is_some() && version.is_none() {
                transaction_external.insert(cold);
            }
            if reduction_miss.is_some() {
                b.switch_to_block(cold);
            }
            b.set_cold_block(cold);
            boundaries.insert(cold);
            let continuation = proof
                .exits
                .iter()
                .find(|exit| exit.to == site)
                .ok_or_else(|| backend("ordinary numeric snapshot lacks its exact exit"))?;
            let count = snapshots::spill(
                b,
                &words,
                locals,
                code,
                region,
                6,
                Some(site),
                &continuation.values,
                &slots,
            )?;
            report.boundary_spill_words.push(("ordinary", site, count));
            set_origin(b, frame, site as u64);
            let origin = b.ins().iconst(types::I64, site as i64);
            tail::leave_at(
                controls.options(),
                b,
                locals,
                region,
                origin,
                6,
                Some(site),
                hooks,
                error,
            )?;
            let one = b.ins().iconst(types::I64, 1);
            b.ins().store(
                tail::flags(controls.options(), region),
                one,
                locals,
                offset(region.cold_resume().unwrap())?,
            );
            b.ins().jump(
                ordinary_blocks[site]
                    .ok_or_else(|| backend("cold numeric continuation is absent"))?,
                &[],
            );
            if let Some(before) = cold_layout_before {
                let mut emitted = b
                    .func
                    .layout
                    .blocks()
                    .filter(|block| !before.contains(block))
                    .collect::<BTreeSet<_>>();
                emitted.insert(cold);
                let [_, _, function, context, result, _, _] =
                    hooks.numeric_outline_arguments(frame, locals);
                transaction_cold.push(TransactionCold {
                    entry: cold,
                    ordinary: ordinary_blocks[site]
                        .ok_or_else(|| backend("cold numeric continuation is absent"))?,
                    site,
                    function,
                    context,
                    result,
                    blocks: emitted,
                });
            }
            if reduction_miss.is_some() {
                b.switch_to_block(target(site as u32));
            } else {
                continue;
            }
        }
        let layout_before = if transaction.is_some() && version.is_none() {
            Some(b.func.layout.blocks().collect::<BTreeSet<_>>())
        } else {
            None
        };
        let fail = b.create_block();
        b.append_block_param(fail, types::I64);
        b.set_cold_block(fail);
        boundaries.insert(fail);
        let before = b.func.dfg.num_insts();
        if site == region.tail.header() as usize {
            // Canonical liveness proves no source read before redefinition in
            // this new traversal. These private SSA definitions add no source
            // operations or canonical writes and break historical loop-carried
            // dependencies created solely by conservative exit snapshots.
            let zero = b.ins().iconst(types::I64, 0);
            for &slot in &fresh {
                words.write(b, slot, zero);
            }
        }
        if let Some(funding) = version
            .filter(|v| v.header == site)
            .and_then(|v| v.funding.as_ref())
        {
            funding.header(b, &words, region.words, shadow);
        } else if let Some(count) = child_fuel::emit(
            b,
            controls.options(),
            &words,
            code,
            &slots,
            region,
            proof,
            site,
            frame,
            locals,
            hooks,
            ordinary_blocks,
            error,
            &mut boundaries,
        )? {
            report.boundary_spill_words.push(("child", site, count));
        }
        let tree_node = region.numeric_tree.as_ref().and_then(|tree| {
            tree.nodes
                .iter()
                .position(|node| node.tail.header() as usize == site)
        });
        let funded_at_entry = transactional && entry_covers_debits;
        let header_debit =
            (site == region.tail.header() as usize || tree_node.is_some()).then(|| {
                let (compute_cost, comparison_cost) =
                    tree_node.map_or((region.compute, region.comparison), |node| {
                        let n = &region.numeric_tree.as_ref().unwrap().nodes[node];
                        (n.compute, n.comparison)
                    });
                let compute = words.read(b, region.words + 1);
                let comparison = words.read(b, region.words + 2);
                (compute, comparison, compute_cost, comparison_cost)
            });
        if let Some((compute, comparison, compute_cost, comparison_cost)) =
            header_debit.filter(|_| !funded_at_entry)
        {
            let bailout = if transactional {
                transaction.as_ref().unwrap().1
            } else {
                bailouts[&site]
            };
            let (compute_bound, comparison_bound, valid) = if let Some(phase) = &proof.phase {
                let (work, a) = super::numeric_fuel::envelope(
                    b,
                    &words,
                    code,
                    proof,
                    shadow,
                    region.tail.carrier().get(),
                    &phase.compute_bound,
                )?;
                let (compare, c) = super::numeric_fuel::envelope(
                    b,
                    &words,
                    code,
                    proof,
                    shadow,
                    region.tail.carrier().get(),
                    &phase.comparison_bound,
                )?;
                (work, compare, b.ins().band(a, c))
            } else {
                (
                    b.ins().iconst(types::I64, compute_cost as i64),
                    b.ins().iconst(types::I64, comparison_cost as i64),
                    b.ins().iconst(types::I8, 1),
                )
            };
            let a = b
                .ins()
                .icmp(IntCC::UnsignedGreaterThanOrEqual, compute, compute_bound);
            let c = b.ins().icmp(
                IntCC::UnsignedGreaterThanOrEqual,
                comparison,
                comparison_bound,
            );
            let mut enough = b.ins().band(a, c);
            enough = b.ins().band(enough, valid);
            let mut unrefined_enough = enough;
            let mut capacity_refinements = Vec::new();
            // Capacity is checked before ANY source operation in this visit.
            // A tree frontier ends at its next header check and includes any
            // ancestor continuation after a child returns. Leaves retain their
            // original conservative whole-traversal site count.
            for (array, _) in proof.arrays.iter().enumerate().filter(|(_, a)| a.appends) {
                let count = if region.numeric_tree.is_some() {
                    proof
                        .append_limit(site, array)
                        .ok_or_else(|| backend("numeric header lost its append frontier"))?
                } else {
                    proof
                        .actions
                        .iter()
                        .try_fold(0usize, |count, (_, op)| {
                            count.checked_add(op.maximum_append(array))
                        })
                        .ok_or_else(|| backend("numeric append capacity bound overflows"))?
                };
                // Entry lends a real Vec prefix whose length is within its
                // capacity. Every append-capable frontier still checks its
                // complete advance before executing source operations, and a
                // cold first change reloads a newly validated reserved view.
                // A zero frontier cannot advance this prefix before the next
                // header, so it does not need to re-prove the invariant.
                if count == 0 && controls.enabled(OptimizationPass::ZeroAppendFrontiers) {
                    continue;
                }
                let length = words.read(b, shadow + proof.view(array) + 1);
                let capacity = words.read(b, shadow + proof.capacity(array).unwrap());
                let valid = b
                    .ins()
                    .icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
                let spare = b.ins().isub(capacity, length);
                let fits = b
                    .ins()
                    .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, spare, count as i64);
                let fits = b.ins().band(valid, fits);
                if count != 0
                    && controls.enabled(OptimizationPass::RefinedAppendCapacity)
                    && let Some(certificate) = super::numeric_append_guards::certificate(
                        code,
                        proof,
                        shadow,
                        &region.tail,
                        region.numeric_tree.as_ref(),
                        site,
                        array,
                        count,
                    )
                {
                    capacity_refinements.push((certificate, fits, valid, spare));
                    report.refined_capacity_guards.push((site, array, count));
                } else {
                    unrefined_enough = b.ins().band(unrefined_enough, fits);
                }
                enough = b.ins().band(enough, fits);
                report.capacity_guards.push((array, count));
            }
            let funded = b.create_block();
            if capacity_refinements.is_empty() {
                b.ins().brif(enough, funded, &[], bailout, &[]);
            } else {
                // Keep the original single successful header branch. Only its
                // cold capacity failure can enter the optional pure preview;
                // failed funding/other guards go straight to the old fallback.
                let cold = b.create_block();
                let preview = b.create_block();
                b.set_cold_block(cold);
                b.set_cold_block(preview);
                b.ins().brif(enough, funded, &[], cold, &[]);
                b.switch_to_block(cold);
                b.ins().brif(unrefined_enough, preview, &[], bailout, &[]);
                b.switch_to_block(preview);
                let mut refined_enough = b.ins().iconst(types::I8, 1);
                for (certificate, fits, valid, spare) in capacity_refinements {
                    let fits = super::numeric_append_guards::refine(
                        b,
                        &words,
                        code,
                        proof,
                        shadow,
                        &certificate,
                        fits,
                        valid,
                        spare,
                    )?;
                    refined_enough = b.ins().band(refined_enough, fits);
                }
                b.ins().brif(refined_enough, funded, &[], bailout, &[]);
            }
            b.switch_to_block(funded);
        }
        if let Some((compute, comparison, compute_cost, comparison_cost)) = header_debit {
            let cost = b.ins().iconst(types::I64, compute_cost as i64);
            let compute = b.ins().isub(compute, cost);
            let comparison = b.ins().iadd_imm(comparison, -(comparison_cost as i64));
            words.write(b, region.words + 1, compute);
            words.write(b, region.words + 2, comparison);
            if let Some(node) = tree_node {
                super::numeric_tree::debit(
                    b,
                    &words,
                    shadow,
                    region.numeric_tree.as_ref().unwrap(),
                    node,
                    controls.enabled(OptimizationPass::ProjectedNumericDebits),
                    fuel_debits.is_some(),
                );
            }
        }
        if let Some(debit) = proof.phase.as_ref().and_then(|phase| {
            phase.loops.iter().find(|loop_| {
                loop_.header == site
                    && (!phase.checked_children || loop_.header == region.tail.header() as usize)
                    && !version.is_some_and(|v| v.header == site && v.prepaid.is_some())
            })
        }) {
            if site != region.tail.header() as usize {
                let compute = words.read(b, region.words + 1);
                let comparison = words.read(b, region.words + 2);
                let compute = b.ins().iadd_imm(compute, -(debit.compute as i64));
                let comparison = b.ins().iadd_imm(comparison, -(debit.comparison as i64));
                words.write(b, region.words + 1, compute);
                words.write(b, region.words + 2, comparison);
            }
            let count = words.read(b, shadow + debit.counter);
            let count = b.ins().iadd_imm(count, 1);
            words.write(b, shadow + debit.counter, count);
        }
        if site == region.tail.header() as usize {
            if let Some((
                _,
                _,
                dirty,
                entry,
                baseline_post,
                candidate_post,
                root,
                per_compute,
                per_comparison,
            )) = &transaction
            {
                if transactional {
                    // A speculative backedge has already paid this header's
                    // ordinary traversal debit. The first speculative visit
                    // enters candidate_post directly from the gate instead.
                    let paid_from = b
                        .current_block()
                        .ok_or_else(|| backend("transaction lost its paid candidate header"))?;
                    b.ins().jump(*candidate_post, &[]);
                    transaction_candidate_paid_edge = Some((paid_from, *candidate_post));
                    b.switch_to_block(*candidate_post);
                } else if version.is_none() {
                    // The canonical root counter begins at zero and was just
                    // incremented by the unchanged header above. Its first
                    // visit is the sole entry to the transaction gate.
                    let phase = proof.phase.as_ref().unwrap();
                    let count = words.read(b, shadow + phase.loops[0].counter);
                    let first = b.ins().icmp_imm(IntCC::Equal, count, 1);
                    let first = if let Some((prefix, _)) = &prefix_recipe {
                        // The canonical first-write hook settles the initial loan and
                        // restarts its counters at zero. Admit the first paid visit of
                        // that new loan only in the proved recurring source state.
                        let tag = words.read(b, shadow + prefix.tag_word);
                        let recurring =
                            b.ins()
                                .icmp_imm(IntCC::Equal, tag, i64::from(prefix.recurring_tag));
                        b.ins().band(first, recurring)
                    } else {
                        first
                    };
                    b.ins().brif(first, *entry, &[], *baseline_post, &[]);
                    b.switch_to_block(*entry);
                    let snapshot = slots
                        .iter()
                        .map(|&slot| (slot, words.read(b, slot)))
                        .collect::<Vec<_>>();
                    for &var in dirty.values() {
                        let zero = b.ins().iconst(types::I64, 0);
                        b.def_var(var, zero);
                    }
                    let root_word = match root.limit {
                        crate::native_artifact::program::prepare::numeric_transaction::RootLimit::Constant(value) => b.ins().iconst(types::I64, value as i64),
                        crate::native_artifact::program::prepare::numeric_transaction::RootLimit::Capture(value) => words.read(b, value as usize),
                    };
                    let padding = b.ins().iconst(types::I64, root.padding as i64);
                    let (trips, overflow) = b.ins().uadd_overflow(root_word, padding);
                    let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                    let compute = b.ins().iconst(types::I64, *per_compute as i64);
                    let comparison = b.ins().iconst(types::I64, *per_comparison as i64);
                    let (compute, compute_overflow) = b.ins().umul_overflow(trips, compute);
                    let (comparison, comparison_overflow) =
                        b.ins().umul_overflow(trips, comparison);
                    let work_remaining = words.read(b, region.words + 1);
                    let comparisons_remaining = words.read(b, region.words + 2);
                    let enough =
                        b.ins()
                            .icmp(IntCC::UnsignedGreaterThanOrEqual, work_remaining, compute);
                    let enough_comparisons = b.ins().icmp(
                        IntCC::UnsignedGreaterThanOrEqual,
                        comparisons_remaining,
                        comparison,
                    );
                    let enough = b.ins().band(enough, enough_comparisons);
                    let overflow = b.ins().bor(compute_overflow, comparison_overflow);
                    let clear = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                    let valid = b.ins().band(valid, clear);
                    let ready = b.ins().band(valid, enough);
                    let flag = b.ins().iconst(types::I8, 0);
                    transaction_gate_inst = Some(match b.func.dfg.value_def(flag) {
                        cranelift_codegen::ir::ValueDef::Result(inst, _) => inst,
                        _ => unreachable!(),
                    });
                    transaction_snapshot = Some(snapshot);
                    let ready = b.ins().band(ready, flag);
                    b.ins().brif(
                        ready,
                        working_bank
                            .as_ref()
                            .map_or(*candidate_post, |bank| bank.entry),
                        &[],
                        *baseline_post,
                        &[],
                    );
                    b.switch_to_block(*baseline_post);
                }
            }
        }
        if let Some(prefix) = cell_prefixes.iter().find(|prefix| {
            prefix.first == site
                && version.is_none_or(|v| {
                    prefix
                        .sites
                        .iter()
                        .all(|at| v.blocks.contains_key(&(*at as u32)))
                })
        }) {
            let slow = b.create_block();
            b.set_cold_block(slow);
            for &at in &prefix.sites {
                if at != site {
                    b.set_cold_block(target(at as u32));
                }
            }
            super::numeric_cell_prefix::emit(
                b,
                controls.options(),
                &words,
                shadow,
                proof,
                prefix,
                slow,
                target(prefix.next),
            );
            report.cell_expression_prefixes.push((
                site,
                *prefix.sites.last().unwrap(),
                prefix.read_sites.len(),
                prefix.exports.len(),
            ));
            b.switch_to_block(slow);
        }
        if let Some(pack) = read_packs.iter().find(|pack| pack.first == site) {
            let address = version
                .and_then(|v| v.addresses.iter().find(|address| address.site == site))
                .filter(|_| complete_pack(pack))
                .map(|address| {
                    report.hoisted_pack_addresses.push(address.report());
                    address.emit(b, &words)
                });
            let (complete, _) = super::numeric_read_packs::emit(
                b,
                controls.options(),
                &words,
                shadow,
                proof,
                pack,
                complete_pack(pack),
                address,
                target(pack.next),
            );
            if pack.source_window {
                report.source_guarded_read_packs.push(pack.first);
            }
            report
                .read_pack_sites
                .push((pack.first, pack.last, pack.width));
            if complete {
                report.fully_lowered_read_packs.push(pack.first);
                report.source_instructions(b.func.dfg.num_insts() - before)?;
                continue;
            }
        }
        if proof
            .action(site)
            .is_some_and(|action| action.summary_budget().is_some())
        {
            use super::numeric_phase_summary::Funding;
            let miss =
                reduction_miss.ok_or_else(|| backend("phase summary lacks its exact cold edge"))?;
            super::numeric_phase_summary::debit(
                b,
                &words,
                region.words,
                shadow,
                proof,
                code,
                region.tail.carrier().get(),
                site,
                if funded_at_entry {
                    Funding::CoveredAtEntry
                } else {
                    Funding::CheckAtSite(miss)
                },
            )?;
        }
        match proof.action(site) {
            Some(Operation::Fallback) => unreachable!("cold edge emitted above"),
            Some(Operation::Reduce { fold }) => {
                let miss = reduction_miss
                    .ok_or_else(|| backend("phase fold lost its original cold edge"))?;
                if transaction.is_some() && version.is_none() {
                    let loops = super::numeric_phase_reductions::emit_recorded(
                        b,
                        &words,
                        shadow,
                        proof,
                        fold,
                        &program.metadata().plan,
                        controls.enabled(OptimizationPass::TypedMapFolds),
                        controls.enabled(OptimizationPass::OrderedMapDots),
                        controls.enabled(OptimizationPass::AffineMapCells),
                        miss,
                        source_slots.as_ref(),
                        working_bank.as_ref().map(|_| &movable_captures),
                        bank_views,
                    )?;
                    transaction_loops.extend(loops);
                } else {
                    super::numeric_phase_reductions::emit(
                        b,
                        &words,
                        shadow,
                        proof,
                        fold,
                        &program.metadata().plan,
                        controls.enabled(OptimizationPass::TypedMapFolds),
                        controls.enabled(OptimizationPass::OrderedMapDots),
                        controls.enabled(OptimizationPass::AffineMapCells),
                        transaction.is_none().then_some(&movable_captures),
                        miss,
                    )?;
                }
                report.fused_reductions.push((
                    site,
                    fold.source.region.header,
                    fold.source.maximum,
                ));
            }
            Some(Operation::Map { replacement }) => {
                let transactional_cell = transactional
                    .then(|| {
                        super::numeric_phase_maps::transactional_cell(
                            &program.metadata().plan,
                            proof,
                            replacement,
                        )
                    })
                    .flatten();
                let paired = prefix_recipe
                    .as_ref()
                    .filter(|(prefix, _)| transactional && prefix.map_site == site);
                let fused_projection = projection_group
                    .as_ref()
                    .filter(|group| transactional && group.sites.contains(&site));
                let mask = if let Some(group) = fused_projection {
                    if site == group.last {
                        super::numeric_phase_maps::emit_projection_consumers(
                            b,
                            &words,
                            shadow,
                            proof,
                            group,
                            Some(&transaction.as_ref().unwrap().2),
                            false,
                            reduction_miss
                                .ok_or_else(|| backend("shared projection lost rollback"))?,
                        )?
                    } else {
                        // Retain the original source summary debit. The group
                        // keeps the projection in registers at its last site.
                        super::numeric_phase_maps::MapEmission {
                            mask: None,
                            source_selector: replacement.source.region.header,
                            guarded_initialization_bytes: None,
                            compound: None,
                            loop_bounds: Vec::new(),
                        }
                    }
                } else if let Some((_, recipe)) = paired {
                    let (scratch, _) = bank_pointers
                        .ok_or_else(|| backend("post-write map lacks its admitted working bank"))?;
                    let loop_bounds = super::numeric_paired_maps::emit_private(
                        b,
                        &words,
                        recipe,
                        scratch,
                        replacement.source.elements,
                        false,
                        reduction_miss.ok_or_else(|| backend("post-write map lost rollback"))?,
                        None,
                        |_, _| {},
                    )?;
                    super::numeric_phase_maps::MapEmission {
                        mask: None,
                        source_selector: replacement.source.region.header,
                        guarded_initialization_bytes: None,
                        compound: None,
                        loop_bounds,
                    }
                } else if let Some((mask, same_cell)) = transactional_cell.as_ref() {
                    let first_use = controls.enabled(OptimizationPass::TransactionalMapFacts).then(|| {
                        crate::native_artifact::program::prepare::numeric_transaction::derive_map_first_use(
                            &program.metadata().plan.facts(), proof, site, replacement, &entry_zero_words,
                        )
                    }).flatten();
                    if let Some(fact) = &first_use {
                        report.transactional_map_first_use_facts.push((
                            site,
                            fact.target,
                            fact.count,
                            fact.extents,
                            fact.bytes,
                        ));
                    }
                    super::numeric_phase_maps::emit_transactional(
                        b,
                        &words,
                        shadow,
                        proof,
                        replacement,
                        &program.metadata().plan,
                        mask,
                        same_cell,
                        transaction.as_ref().unwrap().2[&replacement.target],
                        first_use.as_ref(),
                        controls.enabled(OptimizationPass::TypedMapFolds),
                        controls.enabled(OptimizationPass::OrderedMapDots),
                        controls.enabled(OptimizationPass::AffineMapCells),
                        bank_views,
                        reduction_miss.ok_or_else(|| backend("transactional map lost rollback"))?,
                        source_slots.as_ref(),
                    )?
                } else {
                    if transactional {
                        super::numeric_phase_maps::mark_transaction_bank(
                            b,
                            &words,
                            shadow,
                            proof,
                            replacement.target,
                            transaction.as_ref().unwrap().2[&replacement.target],
                            reduction_miss
                                .ok_or_else(|| backend("transactional map lost rollback"))?,
                        )?;
                    }
                    let mask = super::numeric_phase_maps::emit(
                        b,
                        &words,
                        shadow,
                        proof,
                        replacement,
                        &program.metadata().plan,
                        controls.enabled(OptimizationPass::MaskedMatrixMaps),
                        controls.enabled(OptimizationPass::SelectiveScratchInitialization),
                        controls.enabled(OptimizationPass::CompoundMatrixMasks),
                        controls.enabled(OptimizationPass::TypedMapFolds),
                        controls.enabled(OptimizationPass::OrderedMapDots),
                        controls.enabled(OptimizationPass::AffineMapCells),
                        transaction.is_some() && version.is_none(),
                        bank_views,
                        reduction_miss
                            .ok_or_else(|| backend("phase map lost its original cold edge"))?,
                        source_slots.as_ref(),
                        |_, _, _, _, _| {},
                    )?;
                    mask
                };
                if transaction.is_some() && version.is_none() {
                    transaction_loops.extend(mask.loop_bounds.iter().cloned());
                }
                // These diagnostics describe the original source mask and
                // scratch-copy optimizations. The transaction's alternative
                // body has its own certificate and must not duplicate those
                // source-site reports or describe its bank copy as scratch.
                if !transactional {
                    if let Some((selector, axis)) = mask.mask {
                        report.masked_matrix_maps.push((site, selector, axis));
                    }
                    if let Some(bytes) = mask.guarded_initialization_bytes {
                        report.guarded_map_initializations.push((
                            site,
                            mask.source_selector,
                            bytes,
                        ));
                    }
                    if let Some((base, constraints)) = mask.compound {
                        report.compound_matrix_maps.push((site, base, constraints));
                    }
                }
                report.fused_matrix_maps.push((
                    site,
                    replacement.source.region.header,
                    replacement.source.count,
                ));
                report
                    .typed_stores
                    .push((site, replacement.source.region.output_width));
            }
            Some(Operation::Aggregate) => {
                let layout = &program.metadata().scalar_aggregates;
                let action = layout
                    .action(site)
                    .ok_or_else(|| backend("numeric aggregate lost its shared action"))?;
                aggregates::emit(
                    b,
                    &mut SsaWords(&words),
                    layout,
                    action,
                    fail,
                    &mut super::numeric_traversal::Guards {
                        site,
                        facts: traversal,
                        emitted: &mut report.proven_projection_guards,
                    },
                )?;
            }
            Some(Operation::Frame) => {
                super::numeric_words::frame_words(
                    b,
                    &words,
                    shadow,
                    code,
                    site,
                    &proof.frames,
                    proof.tagged.as_deref(),
                )?;
            }
            Some(Operation::ArrayCopy) => {}
            Some(Operation::Length { array, output }) => {
                let fixed = controls
                    .enabled(OptimizationPass::StaticNumericExtents)
                    .then(|| super::numeric_words::fixed_length(code, proof, *array))
                    .flatten();
                let length = if let Some(length) = fixed {
                    report.static_array_extents.push((site, *array, length));
                    b.ins().iconst(types::I64, length as i64)
                } else {
                    words.read(b, shadow + proof.view(*array) + 1)
                };
                words.write(b, *output as usize, length);
                report.length_sites.push(site);
            }
            Some(Operation::Append { array, incoming }) => {
                let view = shadow + proof.view(*array);
                let length = words.read(b, view + 1);
                let incoming = words.read(b, *incoming as usize);
                let private = words.read(b, shadow + proof.private_flag(*array));
                let store = b.create_block();
                let materialize = b.create_block();
                let done = b.create_block();
                b.set_cold_block(materialize);
                boundaries.insert(materialize);
                b.ins().brif(private, store, &[], materialize, &[]);
                b.switch_to_block(materialize);
                let index = b.ins().iadd_imm(length, 1);
                boundary::materialize(
                    controls,
                    b,
                    &words,
                    region,
                    proof,
                    *array,
                    site,
                    frame,
                    locals,
                    index,
                    None,
                    incoming,
                    hooks,
                    error,
                    fuel_debits.as_ref(),
                    retirement.as_ref(),
                )?;
                b.ins().jump(done, &[]);
                b.switch_to_block(store);
                let width = proof.arrays[*array].width;
                let base = words.read(b, view);
                let at = b.ins().imul_imm(length, i64::from(width));
                let address = b.ins().iadd(base, at);
                let ty = match width {
                    1 => types::I8,
                    2 => types::I16,
                    4 => types::I32,
                    8 => types::I64,
                    _ => return Err(backend("numeric append width differs")),
                };
                let value = if width < 8 {
                    b.ins().ireduce(ty, incoming)
                } else {
                    incoming
                };
                // The admitted header proves spare cells for this complete
                // traversal. Advance logical length only after initialization.
                b.ins().store(MemFlags::new(), value, address, 0);
                let length = b.ins().iadd_imm(length, 1);
                words.write(b, view + 1, length);
                words.write(b, view + 3, length);
                b.ins().jump(done, &[]);
                b.switch_to_block(done);
                report.typed_stores.push((site, width));
                report.append_sites.push((site, width));
                report.first_change_boundaries.push(site);
                if boundary::tree_owner_handoff(controls, region, proof) {
                    report.owned_handoff_boundaries.push(site);
                }
            }
            Some(Operation::AppendLeBytes {
                array,
                incoming,
                count,
            }) => {
                let count = words.read(b, *count as usize);
                let valid = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, count, 8);
                let checked = b.create_block();
                let bad = b.create_block();
                let changed = b.create_block();
                let store = b.create_block();
                let materialize = b.create_block();
                let done = b.create_block();
                b.set_cold_block(bad);
                b.set_cold_block(materialize);
                boundaries.extend([bad, materialize]);
                b.ins().brif(valid, checked, &[], bad, &[]);
                b.switch_to_block(bad);
                let spilled = boundary::source_failure(
                    b, controls, &words, frame, locals, code, closed, id, site, hooks, error,
                )?;
                report.bounds_error_spill_words.push((site, spilled));
                b.switch_to_block(checked);
                // A zero-count append is the existing same-schema identity.
                // It neither confines an owner nor initializes spare cells.
                b.ins().brif(count, changed, &[], done, &[]);
                b.switch_to_block(changed);
                let incoming = words.read(b, *incoming as usize);
                let private = words.read(b, shadow + proof.private_flag(*array));
                b.ins().brif(private, store, &[], materialize, &[]);
                b.switch_to_block(materialize);
                boundary::materialize(
                    controls,
                    b,
                    &words,
                    region,
                    proof,
                    *array,
                    site,
                    frame,
                    locals,
                    count,
                    None,
                    incoming,
                    hooks,
                    error,
                    fuel_debits.as_ref(),
                    retirement.as_ref(),
                )?;
                b.ins().jump(done, &[]);
                b.switch_to_block(store);
                let view = shadow + proof.view(*array);
                let base = words.read(b, view);
                let length = words.read(b, view + 1);
                let address = b.ins().iadd(base, length);
                // The current traversal admits eight spare U8 cells per site.
                // Match the selected leaf's whole-word store: only count bytes
                // become visible, and the exclusive owner hides spare cells.
                b.ins().store(
                    MemFlags::new().with_endianness(cranelift_codegen::ir::Endianness::Little),
                    incoming,
                    address,
                    0,
                );
                let length = b.ins().iadd(length, count);
                words.write(b, view + 1, length);
                words.write(b, view + 3, length);
                b.ins().jump(done, &[]);
                b.switch_to_block(done);
                report.typed_stores.push((site, 8));
                report.append_sites.push((site, 1));
                report.bulk_append_sites.push(site);
                report.first_change_boundaries.push(site);
                if boundary::tree_owner_handoff(controls, region, proof) {
                    report.owned_handoff_boundaries.push(site);
                }
            }
            Some(
                operation @ (Operation::CellRead {
                    array, row, column, ..
                }
                | Operation::CellWrite {
                    array, row, column, ..
                }),
            ) => {
                let view = shadow + proof.view(*array);
                let row = words.read(b, *row as usize);
                let column = words.read(b, *column as usize);
                let rows = words.read(b, view + 2);
                let columns = words.read(b, view + 3);
                let base = words.read(b, view);
                let width = proof.arrays[*array].width;
                let bad = b.create_block();
                let after = b.create_block();
                b.set_cold_block(bad);
                boundaries.insert(bad);
                // These are independent source axes, never a linear access or
                // a one-coordinate CSE/window certificate.
                let (address, ty) = super::numeric_words::cell_address(
                    b, row, column, rows, columns, width, base, bad,
                )?;
                match operation {
                    Operation::CellRead { output, .. } => {
                        let value = super::numeric_words::load_unsigned_word(
                            b,
                            ty,
                            super::numeric_words::guarded_load_flags(controls.options()),
                            address,
                            0,
                        );
                        words.write(b, *output as usize, value);
                        report.typed_loads.push((site, width));
                    }
                    Operation::CellWrite { incoming, .. } => {
                        let incoming = words.read(b, *incoming as usize);
                        super::numeric_words::guard_scalar_store(b, code, site, incoming, fail)?;
                        let old = super::numeric_words::load_unsigned_word(
                            b,
                            ty,
                            super::numeric_words::guarded_load_flags(controls.options()),
                            address,
                            0,
                        );
                        report.typed_loads.push((site, width));
                        let changed = b.ins().icmp(IntCC::NotEqual, old, incoming);
                        let update = b.create_block();
                        let done = b.create_block();
                        let store = b.create_block();
                        let materialize = b.create_block();
                        b.set_cold_block(materialize);
                        boundaries.insert(materialize);
                        b.ins().brif(changed, update, &[], done, &[]);
                        b.switch_to_block(update);
                        let private = words.read(b, shadow + proof.private_flag(*array));
                        b.ins().brif(private, store, &[], materialize, &[]);
                        b.switch_to_block(materialize);
                        boundary::materialize(
                            controls,
                            b,
                            &words,
                            region,
                            proof,
                            *array,
                            site,
                            frame,
                            locals,
                            row,
                            Some(column),
                            incoming,
                            hooks,
                            error,
                            fuel_debits.as_ref(),
                            retirement.as_ref(),
                        )?;
                        b.ins().jump(done, &[]);
                        b.switch_to_block(store);
                        let value = if width < 8 {
                            b.ins().ireduce(ty, incoming)
                        } else {
                            incoming
                        };
                        b.ins().store(MemFlags::new(), value, address, 0);
                        b.ins().jump(done, &[]);
                        b.switch_to_block(done);
                        report.typed_stores.push((site, width));
                        report.first_change_boundaries.push(site);
                        if boundary::tree_owner_handoff(controls, region, proof) {
                            report.owned_handoff_boundaries.push(site);
                        }
                    }
                    _ => unreachable!("selected cell access"),
                }
                b.ins().jump(after, &[]);
                b.switch_to_block(bad);
                if region.numeric_tree.is_some() || proof.boundary_values.candidates.is_empty() {
                    set_origin(b, frame, site as u64);
                    super::numeric_fuel_debits::spill_live(
                        fuel_debits.as_ref(),
                        b,
                        &words,
                        locals,
                        &live_at(site),
                    )?;
                    // Ordinary source sites retain their deepest independent leaf
                    // proof for a declined outer tree. This generated path owns
                    // the known root loan, so reconcile that exact region instead
                    // of looking up the ordinary site's shadowed leaf region.
                    let source_site = b.ins().iconst(types::I64, site as i64);
                    tail::leave(
                        controls.options(),
                        b,
                        locals,
                        region,
                        source_site,
                        2,
                        hooks,
                        error,
                    )?;
                    let Action::LibraryCall { operands, .. } = code.blocks()[site].action() else {
                        return Err(backend("numeric read lost selected call"));
                    };
                    hooks.library(b, site, operands, locals, |v| code.kind(v).is_some(), error)?;
                    let status = b.ins().iconst(types::I64, STATUS_ABI as i64);
                    b.ins().jump(error, &[status.into()]);
                } else {
                    let spilled = boundary::source_failure(
                        b, controls, &words, frame, locals, code, closed, id, site, hooks, error,
                    )?;
                    report.bounds_error_spill_words.push((site, spilled));
                }

                b.switch_to_block(after);
            }
            Some(
                operation @ (Operation::Read { array, index, .. }
                | Operation::Write { array, index, .. }),
            ) => {
                let checked_increment = match operation {
                    Operation::Write {
                        array,
                        index,
                        incoming,
                    } if controls.enabled(OptimizationPass::CheckedIncrementWrites) => traversal
                        .increment_write(site, *array, *index, *incoming)
                        .filter(|update| {
                            !update.crossed_write
                                || controls.enabled(OptimizationPass::IndependentViewUpdates)
                        })
                        .copied(),
                    _ => None,
                };
                let view = shadow + proof.view(*array);
                let index = words.read(b, *index as usize);
                let fixed = controls
                    .enabled(OptimizationPass::StaticNumericExtents)
                    .then(|| super::numeric_words::fixed_length(code, proof, *array))
                    .flatten();
                let length = if let Some(length) = fixed {
                    report.static_array_extents.push((site, *array, length));
                    b.ins().iconst(types::I64, length as i64)
                } else {
                    words.read(b, view + 1)
                };
                let ordinal = b.ins().iadd_imm(index, -1);
                if let Operation::Read { array, index, .. } = operation
                    && (traversal.read(site, *array, *index)
                        || producer_reads.contains(&(site, *array, *index)))
                {
                    if producer_reads.contains(&(site, *array, *index)) {
                        report
                            .producer_element_read_guards
                            .push((site, *array, *index));
                    }
                    report
                        .proven_scalar_read_guards
                        .push((site, *array, *index));
                } else if let Some(update) = checked_increment {
                    if update.crossed_write {
                        report.proven_independent_view_increment_writes.push((
                            site,
                            update.read_site,
                            update.array,
                        ));
                    }
                    report.proven_checked_increment_writes.push((
                        site,
                        update.read_site,
                        update.array,
                        update.index,
                        update.incoming,
                    ));
                } else {
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, ordinal, length);
                    let good = b.create_block();
                    let bad = b.create_block();
                    b.set_cold_block(bad);
                    boundaries.insert(bad);
                    b.ins().brif(valid, good, &[], bad, &[]);
                    if !transactional && working_bank.is_some() && version.is_none() {
                        scalar_failure_entries.insert(site, bad);
                    }
                    b.switch_to_block(bad);
                    if transactional && working_bank.is_some() {
                        b.ins().jump(transaction.as_ref().unwrap().1, &[]);
                    } else if region.numeric_tree.is_some()
                        || proof.boundary_values.candidates.is_empty()
                    {
                        set_origin(b, frame, site as u64);
                        super::numeric_fuel_debits::spill_live(
                            fuel_debits.as_ref(),
                            b,
                            &words,
                            locals,
                            &live_at(site),
                        )?;
                        // Ordinary source sites retain their deepest independent leaf
                        // proof for a declined outer tree. This generated path owns
                        // the known root loan, so reconcile that exact region instead
                        // of looking up the ordinary site's shadowed leaf region.
                        let source_site = b.ins().iconst(types::I64, site as i64);
                        tail::leave(
                            controls.options(),
                            b,
                            locals,
                            region,
                            source_site,
                            2,
                            hooks,
                            error,
                        )?;
                        let Action::LibraryCall { operands, .. } = code.blocks()[site].action()
                        else {
                            return Err(backend("numeric read lost selected call"));
                        };
                        hooks.library(
                            b,
                            site,
                            operands,
                            locals,
                            |v| code.kind(v).is_some(),
                            error,
                        )?;
                        let status = b.ins().iconst(types::I64, STATUS_ABI as i64);
                        b.ins().jump(error, &[status.into()]);
                    } else {
                        let spilled = boundary::source_failure(
                            b, controls, &words, frame, locals, code, closed, id, site, hooks,
                            error,
                        )?;
                        report.bounds_error_spill_words.push((site, spilled));
                    }
                    b.switch_to_block(good);
                }
                // Canonical storage is row-major; source linear selection is
                // one-based column-major. A valid ordinal proves rows > 0.
                let rows = words.read(b, view + 2);
                let columns = words.read(b, view + 3);
                let width = proof.arrays[*array].width;
                let Action::LibraryCall { template, .. } =
                    code.blocks()[proof.arrays[*array].witness].action()
                else {
                    return Err(backend("numeric address lost its entry witness"));
                };
                let movable =
                    matches!(operation, Operation::Read { .. }) && movable_captures.contains(array);
                let (address, ty, clamp) = if movable {
                    let base = words.read(b, view);
                    let (address, ty, clamp) = super::numeric_captured_reads::address(
                        b,
                        ordinal,
                        length,
                        base,
                        rows,
                        columns,
                        width,
                        template.inputs()[0].body(),
                    )?;
                    (address, ty, Some(clamp))
                } else {
                    let (address, ty) = super::numeric_words::linear_address(
                        b,
                        ordinal,
                        rows,
                        columns,
                        width,
                        template.inputs()[0].body(),
                        |b| words.read(b, view),
                    )?;
                    (address, ty, None)
                };
                let private_first = controls.enabled(
                    crate::native_artifact::codegen::options::OptimizationPass::PrivateWritesFirst,
                );
                let deferred_old = private_first && matches!(operation, Operation::Write { .. });
                let value = if checked_increment.is_some() || deferred_old {
                    None
                } else {
                    let value = super::numeric_words::load_unsigned_word(
                        b,
                        ty,
                        if movable {
                            super::numeric_captured_reads::flags()
                        } else {
                            super::numeric_words::guarded_load_flags(controls.options())
                        },
                        address,
                        0,
                    );
                    if let Some(clamp) = clamp {
                        let cranelift_codegen::ir::ValueDef::Result(load, 0) =
                            b.func.dfg.value_def(value)
                        else {
                            unreachable!("physical capture load lost its instruction");
                        };
                        report.capture_read_candidates.push(
                            super::numeric_captured_reads::Candidate {
                                site,
                                array: *array,
                                load,
                                ordinal,
                                rows,
                                clamp,
                            },
                        );
                    }
                    report.typed_loads.push((site, width));
                    Some(value)
                };
                match operation {
                    Operation::Read { output, .. } => words.write(
                        b,
                        *output as usize,
                        value.expect("read retains its typed load"),
                    ),
                    Operation::Write { incoming, .. } => {
                        let incoming = words.read(b, *incoming as usize);
                        super::numeric_words::guard_scalar_store(b, code, site, incoming, fail)?;
                        let done = b.create_block();
                        let store = b.create_block();
                        let materialize = b.create_block();
                        b.set_cold_block(materialize);
                        boundaries.insert(materialize);
                        if private_first {
                            // A private bank has already changed. Equal writes
                            // need no old-cell read or first-change admission.
                            let private = words.read(b, shadow + proof.private_flag(*array));
                            let shared = b.create_block();
                            b.ins().brif(private, store, &[], shared, &[]);
                            b.switch_to_block(shared);
                            let changed = if checked_increment.is_some() {
                                b.ins().iconst(types::I8, 1)
                            } else {
                                let old = super::numeric_words::load_unsigned_word(
                                    b,
                                    ty,
                                    super::numeric_words::guarded_load_flags(controls.options()),
                                    address,
                                    0,
                                );
                                report.typed_loads.push((site, width));
                                b.ins().icmp(IntCC::NotEqual, old, incoming)
                            };
                            // Unowned zero-to-zero/equal writes retain the old
                            // no-op path and never materialize a private copy.
                            b.ins().brif(changed, materialize, &[], done, &[]);
                        } else {
                            let changed = if checked_increment.is_some() {
                                b.ins().iconst(types::I8, 1)
                            } else {
                                b.ins().icmp(
                                    IntCC::NotEqual,
                                    value.expect("ordinary write retains old cell"),
                                    incoming,
                                )
                            };
                            let update = b.create_block();
                            b.ins().brif(changed, update, &[], done, &[]);
                            b.switch_to_block(update);
                            let private = words.read(b, shadow + proof.private_flag(*array));
                            b.ins().brif(private, store, &[], materialize, &[]);
                        }
                        b.switch_to_block(materialize);
                        let paid_debits = boundary::materialize(
                            controls,
                            b,
                            &words,
                            region,
                            proof,
                            *array,
                            site,
                            frame,
                            locals,
                            index,
                            None,
                            incoming,
                            hooks,
                            error,
                            fuel_debits.as_ref(),
                            retirement.as_ref(),
                        )?;
                        if !transactional
                            && version.is_none()
                            && prefix_recipe
                                .as_ref()
                                .is_some_and(|(prefix, _)| prefix.write_site == site)
                        {
                            first_write_debits = Some(paid_debits);
                        }
                        b.ins().jump(done, &[]);
                        b.switch_to_block(store);
                        let narrowed = if width < 8 {
                            b.ins().ireduce(ty, incoming)
                        } else {
                            incoming
                        };
                        b.ins().store(MemFlags::new(), narrowed, address, 0);
                        b.ins().jump(done, &[]);
                        b.switch_to_block(done);
                        report.typed_stores.push((site, width));
                        report.first_change_boundaries.push(site);
                        if boundary::tree_owner_handoff(controls, region, proof) {
                            report.owned_handoff_boundaries.push(site);
                        }
                    }
                    _ => unreachable!("selected numeric access"),
                }
            }
            None => match code.blocks()[site].action() {
                Action::Scalar(Scalar::None) => {}
                Action::Scalar(Scalar::Copy { source, output }) => {
                    let value = words.read(b, source.get() as usize);
                    words.write(b, output.get() as usize, value);
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                    ..
                }) => {
                    let args = operands
                        .iter()
                        .map(|v| words.read(b, v.get() as usize))
                        .collect::<Vec<_>>();
                    let value = if let Some(&known) = traversal.predicates.get(&site) {
                        b.ins().iconst(types::I64, i64::from(known))
                    } else if version.is_some_and(|v| !v.captures.is_empty())
                        && traversal.arithmetic(site, *op, operands)
                    {
                        report.proven_scalar_arithmetic.push(site);
                        primitive(
                            b,
                            match op {
                                Op::U64Add => Op::U64WrappingAdd,
                                Op::U64Sub => Op::U64WrappingSub,
                                _ => return Err(backend("proved numeric arithmetic differs")),
                            },
                            &args,
                            fail,
                        )
                    } else {
                        primitive(b, *op, &args, fail)
                    };
                    if *op == Op::F64Div
                        && proof.actions.iter().any(|(_, action)| matches!(action,
                            Operation::Map { replacement } if replacement.source.region.captures.contains(&output.get())))
                    {
                        preserve_captured_division(b, value);
                    }
                    words.write(b, output.get() as usize, value);
                    report.scalar_operations += 1;
                }
                _ => return Err(backend("numeric proof contains unsupported action")),
            },
        }
        if let Some(tree) = &region.numeric_tree {
            super::numeric_tree::control(b, &words, shadow, tree, site, retirement.as_ref())?;
        }
        if let Some(window) = versions.iter().find(|v| v.initialize == site) {
            // Initialize just copied this child's current source arguments.
            // Current source facts may establish particular predicates. All
            // remaining checks, view admission and funding still happen here;
            // caller facts never become ownership permission for the child.
            report
                .version_entry_gates
                .push((site, window.header, version.map(|v| v.header)));
            report.proven_child_entry_checks.extend(
                window
                    .queries(proof)
                    .into_iter()
                    .filter(|check| traversal.check(site, *check))
                    .map(|check| (site, check)),
            );
            window.gate(
                controls.inputs(),
                b,
                &words,
                shadow,
                proof,
                traversal,
                region.words,
                target(window.header as u32),
                true,
                false,
                false,
                |_, _, _| {},
            );
        } else if let Some(after) = proof.action(site).and_then(Operation::summary_after) {
            b.ins().jump(target(after), &[]);
        } else {
            terminators::emit_source_terminator(
                b,
                &words,
                code,
                site,
                controls.options(),
                traversal
                    .successors
                    .get(&site)
                    .or_else(|| boolean_successors.get(&site))
                    .map_or(code.blocks()[site].terminator(), |&next| {
                        mech_engine::native_artifact::NativeIterationTerminator::Scalar(
                            mech_engine::native_artifact::NativeMatchTerminator::Jump(next),
                        )
                    }),
                fail,
                target,
            );
        }
        b.switch_to_block(fail);
        let status = b.block_params(fail)[0];
        if transactional {
            b.ins().jump(transaction.as_ref().unwrap().1, &[]);
            if let Some(before) = &layout_before {
                let mut blocks = b
                    .func
                    .layout
                    .blocks()
                    .filter(|block| !before.contains(block))
                    .collect::<BTreeSet<_>>();
                blocks.insert(target(site as u32));
                if let Some((_, _, _, entry, _, _, _, _, _)) = &transaction {
                    blocks.remove(entry);
                }
                transaction_site_blocks.insert((true, site), blocks);
            }
            // Optional speculative code is priced by its complete CFG
            // certificate. Failure to certify it must never reject baseline.
            continue;
        }
        set_origin(b, frame, site as u64);
        let mut live = live_at(site);
        let live_before = live.len();
        for word in &terminal_scalars {
            live.remove(&(shadow + word));
        }
        report.terminal_scalar_words_omitted = report
            .terminal_scalar_words_omitted
            .max(live_before - live.len());
        super::numeric_fuel_debits::spill_live(fuel_debits.as_ref(), b, &words, locals, &live)?;
        b.ins().jump(failed, &[status.into()]);
        let instructions = b.func.dfg.num_insts() - before;
        if let Some(budget) = proof.action(site).and_then(Operation::summary_budget) {
            // The summary contains an independently priced native scalar DAG,
            // rather than a single source action's 512-unit template.
            let bound = budget
                .native_step
                .checked_add(OVERHEAD)
                .and_then(|n| n.checked_add(report.register_words as u64 * 2))
                .ok_or_else(|| backend("phase fold instruction bound overflows"))?;
            if instructions as u64 > bound {
                return Err(backend("phase fold exceeds its checked native envelope"));
            }
            report.maximum_source_instructions =
                report.maximum_source_instructions.max(instructions);
        } else {
            report.source_instructions(instructions)?;
        }
        if let Some(before) = &layout_before {
            let mut blocks = b
                .func
                .layout
                .blocks()
                .filter(|block| !before.contains(block))
                .collect::<BTreeSet<_>>();
            blocks.insert(target(site as u32));
            if let Some((_, _, _, entry, _, _, _, _, _)) = &transaction {
                blocks.remove(entry);
            }
            transaction_site_blocks.insert((false, site), blocks);
        }
    }
    let mut transaction_resets = Vec::new();
    if let Some((_, rollback, dirty, _, baseline_post, _, _, _, _)) =
        transaction.as_ref().filter(|_| transaction_inventory_ok)
    {
        let snapshot = transaction_snapshot
            .as_ref()
            .ok_or_else(|| backend("transaction lost its post-debit snapshot"))?;
        b.switch_to_block(*rollback);
        for bank in &proof.map_banks {
            let pointer = words.read(b, shadow + proof.map_bank(bank.array).unwrap());
            let (clear, header, latch, done) = super::numeric_phase_maps::reset_dirty_bank(
                b,
                pointer,
                dirty[&bank.array],
                bank.elements,
                proof.arrays[bank.array].width,
            )?;
            transaction_resets.push((bank.array, bank.elements, clear, header, latch, done));
        }
        for &(slot, value) in snapshot {
            words.write(b, slot, value);
        }
        b.ins().jump(*baseline_post, &[]);
    }
    if let (Some(bank), Some((scratch, original))) = (&working_bank, bank_pointers) {
        let before = b.func.layout.blocks().collect::<BTreeSet<_>>();
        b.switch_to_block(bank.finish);
        bank.commit(
            b,
            &words,
            proof,
            shadow,
            scratch,
            original,
            exit,
            &mut transaction_loops,
        )?;
        bank_controls.extend(
            b.func
                .layout
                .blocks()
                .filter(|block| !before.contains(block)),
        );
    }
    let transaction_body_layout = b
        .func
        .layout
        .blocks()
        .filter(|block| !transaction_layout_before.contains(block))
        .collect::<BTreeSet<_>>();
    let boundary = b.func.dfg.num_insts();
    for (&site, &bailout) in &bailouts {
        b.switch_to_block(bailout);
        if region.numeric_tree.is_none() && !proof.boundary_values.candidates.is_empty() {
            let count = snapshots::spill(
                b,
                &words,
                locals,
                code,
                region,
                1,
                Some(site),
                &proof.boundary_values.header,
                &slots,
            )?;
            report.boundary_spill_words.push(("header", site, count));
        } else {
            super::numeric_fuel_debits::spill_live(
                fuel_debits.as_ref(),
                b,
                &words,
                locals,
                &live_at(site),
            )?;
        }
        let header = b.ins().iconst(types::I64, site as i64);
        tail::leave(
            controls.options(),
            b,
            locals,
            region,
            header,
            1,
            hooks,
            error,
        )?;
        if site == region.tail.header() as usize {
            b.ins().jump(ordinary, &[]);
        } else {
            b.ins().jump(
                ordinary_blocks[site]
                    .ok_or_else(|| backend("numeric tree child header is not emitted"))?,
                &[],
            );
        }
    }
    b.switch_to_block(exit);
    if let (Some(packet), super::numeric_outlined::Entry::PacketBody { output, .. }) =
        (&packet, outline)
    {
        let count = packet.finish(b, &words, output)?;
        report
            .boundary_spill_words
            .push(("exit", region.tail.exit() as usize, count));
    } else if region.numeric_tree.is_none() && !proof.boundary_values.candidates.is_empty() {
        let count = snapshots::spill(
            b,
            &words,
            locals,
            code,
            region,
            0,
            None,
            &proof.boundary_values.exit,
            &slots,
        )?;
        report
            .boundary_spill_words
            .push(("exit", region.tail.exit() as usize, count));
    } else {
        super::numeric_fuel_debits::spill_live(
            fuel_debits.as_ref(),
            b,
            &words,
            locals,
            &live_at(region.tail.exit() as usize),
        )?;
    }
    b.ins()
        .jump(ordinary_blocks[region.tail.exit() as usize].unwrap(), &[]);
    b.switch_to_block(failed);
    let status = b.block_params(failed)[0];
    if region.numeric_tree.is_none() && !proof.boundary_values.candidates.is_empty() {
        let count = snapshots::spill(b, &words, locals, code, region, 3, None, &[], &slots)?;
        report
            .boundary_spill_words
            .push(("failure", region.tail.header() as usize, count));
    }
    // Each source-specific failure already synchronized its exact live homes.
    b.ins().jump(error, &[status.into()]);
    report.fixed_template_instructions =
        setup_work + b.func.dfg.num_insts() - boundary + outline.body_overhead().unwrap_or(0);
    let boundary_limit = proof.phase.as_ref().map_or(proof.boundary_work, |phase| {
        proof.boundary_work.min(phase.boundary_work)
    });
    if report.fixed_template_instructions as u64 > boundary_limit {
        if outline.body_overhead().is_some() {
            b.switch_to_block(ordinary);
            return Ok(false);
        }
        return Err(backend("numeric leaf exceeds finite boundary envelope"));
    }
    // Inspect the actual emitted graph, stopping at the admitted cold/exit
    // boundaries. This is a structural check, not a fabricated runtime counter.
    let cfg = cranelift_codegen::flowgraph::ControlFlowGraph::with_function(b.func);
    // Optional certification never changes a source error into a compiler
    // error. All unknown blocks, edges, loop bounds and price overflows leave
    // the gate at its original false constant.
    if let Some((_, rollback, _, entry, _, candidate_post, _, _, _)) =
        transaction.as_ref().filter(|_| transaction_inventory_ok)
    {
        let gate_inst = transaction_gate_inst;
        let mut unowned_detail = None;
        let certificate =
            (|| -> Result<super::numeric_transaction::CertificateReport, &'static str> {
                use super::numeric_transaction::{Coverage, LoopBound, Part, certify_with_context};
                let phase = proof
                    .phase
                    .as_ref()
                    .ok_or("transaction lost its phase schedule")?;
                let root = phase
                    .loops
                    .first()
                    .ok_or("transaction lost its root debit")?;
                let boundary_limit = proof.boundary_work.min(phase.boundary_work);
                // A successful speculative handoff and a baseline/replay handoff
                // are mutually exclusive. The existing boundary allowance pays for
                // at most one original cold path; do not spend that work twice.
                let mut cold_blocks = BTreeSet::new();
                let mut cold_work = 0u64;
                for cold in &transaction_cold {
                    if !cold_blocks.is_disjoint(&cold.blocks) {
                        return Err("cold boundaries overlap");
                    }
                    cold_work = cold_work.max(transaction_cold_work(b.func, &cfg, cold, error)?);
                    cold_blocks.extend(&cold.blocks);
                }
                let boundary_slack = boundary_limit
                    .checked_sub(report.fixed_template_instructions as u64)
                    .and_then(|remaining| remaining.checked_sub(cold_work))
                    .ok_or("existing cold handoff exhausts the entry allowance")?;
                let root_price = root
                    .compute
                    .checked_sub(phase.boundary_work)
                    .ok_or("root debit does not contain its boundary allowance")?;
                let mut boundary_part = Part {
                    name: "entry and rollback controls".into(),
                    static_limit: boundary_slack,
                    compute_limit: boundary_slack,
                    comparison_limit: 0,
                    ..Part::default()
                };
                boundary_part.auxiliary.insert(*entry);
                boundary_part.auxiliary.insert(*rollback);
                boundary_part.auxiliary.extend(&bank_controls);
                let mut root_part = Part {
                    name: "source root traversal".into(),
                    static_limit: root_price,
                    compute_limit: root_price,
                    comparison_limit: root.comparison,
                    ..Part::default()
                };
                let mut summaries = BTreeMap::<usize, Part>::new();
                for (&(speculative, site), blocks) in &transaction_site_blocks {
                    let part = if let Some(action) = proof
                        .action(site)
                        .filter(|action| action.summary_budget().is_some())
                    {
                        if !summaries.contains_key(&site) {
                            let budget = action
                                .summary_budget()
                                .ok_or("summary lost its original debit")?;
                            let maximum = match action {
                                Operation::Map { replacement } => replacement.source.elements,
                                Operation::Reduce { fold } => fold.source.maximum,
                                _ => return Err("summary has no supported source maximum"),
                            };
                            // Both epochs and any reset must fit within portions of
                            // this SAME already-debited summary's original price.
                            let allowed = maximum
                                .checked_add(1)
                                .and_then(|n| n.checked_mul(budget.native_step))
                                .and_then(|n| n.checked_add(budget.setup))
                                .ok_or("summary physical allowance overflows")?;
                            if allowed > budget.compute {
                                return Err(
                                    "summary physical allowance exceeds its original debit",
                                );
                            }
                            let static_limit = u64::try_from(report.register_words)
                                .ok()
                                .and_then(|words| words.checked_mul(2))
                                .and_then(|words| {
                                    budget
                                        .native_step
                                        .checked_add(OVERHEAD)
                                        .and_then(|n| n.checked_add(words))
                                })
                                .ok_or("summary static envelope overflows")?;
                            summaries.insert(
                                site,
                                Part {
                                    name: format!("source summary {site}"),
                                    static_limit,
                                    compute_limit: allowed,
                                    comparison_limit: budget.comparison,
                                    ..Part::default()
                                },
                            );
                        }
                        summaries.get_mut(&site).ok_or("summary owner is absent")?
                    } else {
                        &mut root_part
                    };
                    if speculative {
                        part.speculative.extend(blocks);
                    } else {
                        part.baseline.extend(blocks);
                    }
                }
                let mut loops = transaction_loops.clone();
                for &(array, maximum, clear, header, latch, done) in &transaction_resets {
                    boundary_part.auxiliary.insert(done);
                    let mut sites =
                        proof
                            .actions
                            .iter()
                            .filter_map(|(site, action)| match action {
                                Operation::Map { replacement } if replacement.target == array => {
                                    Some(*site)
                                }
                                _ => None,
                            });
                    let site = sites.next().ok_or("reset bank has no owning summary")?;
                    if sites.next().is_some() {
                        return Err("reset bank has multiple owning summaries");
                    }
                    let part = summaries.get_mut(&site).ok_or("summary owner is absent")?;
                    part.auxiliary.extend([clear, header, latch]);
                    loops.push(LoopBound {
                        header,
                        latches: BTreeSet::from([latch]),
                        maximum,
                    });
                }
                let mut parts = vec![boundary_part, root_part];
                parts.extend(summaries.into_values());
                let covered = parts
                    .iter()
                    .flat_map(|part| {
                        part.speculative
                            .iter()
                            .chain(&part.baseline)
                            .chain(&part.auxiliary)
                    })
                    .copied()
                    .collect::<BTreeSet<_>>();
                // Inventory from the entire emitted-body layout, independently of
                // source-price attribution. The only omissions allowed here are
                // exact pre-existing source-cold continuations, never a same-loan
                // bridge or an unpriced newly generated block.
                let unowned = transaction_body_layout
                    .iter()
                    .filter(|block| !covered.contains(block) && !cold_blocks.contains(block))
                    .copied()
                    .collect::<Vec<_>>();
                if !unowned.is_empty() {
                    let details = unowned
                        .iter()
                        .take(16)
                        .map(|&block| {
                            let predecessors = cfg
                                .pred_iter(block)
                                .map(|pred| pred.block)
                                .take(16)
                                .collect::<Vec<_>>();
                            let successors = cfg.succ_iter(block).take(16).collect::<Vec<_>>();
                            format!("{block}:pred={predecessors:?}:succ={successors:?}")
                        })
                        .collect::<Vec<_>>();
                    unowned_detail = Some(format!(
                        "unpriced transaction blocks ({} total): {}",
                        unowned.len(),
                        details.join(", ")
                    ));
                    return Err(
                        "an emitted transaction block has no source price or canonical exit",
                    );
                }
                let source_calls = if let Some((prefix, _)) = &prefix_recipe {
                    post_write_calls::SourceCalls::derive(
                        b.func,
                        &cfg,
                        proof,
                        *prefix,
                        code,
                        &transaction_site_blocks,
                        &scalar_failure_entries,
                        hooks.numeric_outline_arguments(frame, locals),
                        first_write_debits.ok_or("canonical first-write debits are absent")?,
                        region.words,
                        error,
                    )
                    .map_err(|reason| {
                        unowned_detail = Some(reason);
                        "canonical scalar hook proof declined"
                    })?
                } else {
                    post_write_calls::SourceCalls::default()
                };
                let mut exits = BTreeSet::new();
                for &block in &covered {
                    for next in cfg.succ_iter(block) {
                        if !covered.contains(&next) {
                            if !transaction_external.contains(&next)
                                && !bailouts.values().any(|&bailout| bailout == next)
                                && next != exit
                                && next != failed
                                && !(next == error && source_calls.exits_to_error(block))
                            {
                                return Err("transaction has an unproved outgoing edge");
                            }
                            exits.insert(next);
                        }
                    }
                }
                // Baseline root backedges originate in the original proved source
                // latch. The first candidate visit enters candidate_post directly,
                // so its natural cycle returns from the already-debited candidate
                // header continuation to candidate_post instead.
                let mut paid_backedges = BTreeSet::new();
                let header = *blocks
                    .get(&region.tail.header())
                    .ok_or("baseline root header is absent")?;
                let latch_blocks = transaction_site_blocks
                    .get(&(false, root.latch))
                    .ok_or("baseline source latch is absent")?;
                for pred in cfg.pred_iter(header) {
                    if latch_blocks.contains(&pred.block) {
                        paid_backedges.insert((pred.block, header));
                    }
                }
                let (paid_from, paid_to) =
                    transaction_candidate_paid_edge.ok_or("candidate paid edge is absent")?;
                let candidate_header_blocks = transaction_site_blocks
                    .get(&(true, region.tail.header() as usize))
                    .ok_or("candidate root header is absent")?;
                if !candidate_header_blocks.contains(&paid_from) || paid_to != *candidate_post {
                    return Err(
                        "candidate paid edge does not match its proved post-debit continuation",
                    );
                }
                paid_backedges.insert((paid_from, paid_to));
                let coverage = Coverage {
                    blocks: covered,
                    entries: BTreeSet::from([*blocks
                        .get(&region.tail.header())
                        .ok_or("certificate entry is absent")?]),
                    exits,
                    paid_backedges,
                };
                certify_with_context(
                    b.func,
                    &coverage,
                    &parts,
                    &loops,
                    &source_calls,
                    &mut unowned_detail,
                )
            })();
        // Only the complete source, two-epoch, boundary and emitted-CFG
        // certificate can enable the paid-entry transaction.
        report.transactional_phase_decline = match certificate {
            Ok(certificate) => {
                report.transactional_phase_prices = certificate
                    .parts
                    .into_iter()
                    .map(|part| TransactionPartReport {
                        name: part.name,
                        static_instructions: part.static_instructions,
                        speculative_compute: part.speculative_compute,
                        baseline_compute: part.baseline_compute,
                        auxiliary_compute: part.auxiliary_compute,
                        combined_compute: part.combined_compute,
                        static_limit: part.static_limit,
                        compute_limit: part.compute_limit,
                        comparison_work: part.comparison_work,
                        comparison_limit: part.comparison_limit,
                    })
                    .collect();
                if let Some(gate) = gate_inst {
                    b.func.dfg.replace(gate).iconst(types::I8, 1);
                    report.transactional_phase_certified = true;
                    if let Some(group) = projection_group
                        .as_ref()
                        .and_then(|group| group.paired(proof))
                    {
                        report.fused_projection_consumers =
                            Some((group.producer, group.row_store, group.column_update));
                    }
                    if let Some(banks) = &transaction_bank_views {
                        report.transactional_bank_views = banks.selected();
                    }
                    if entry_covers_debits {
                        let phase = proof.phase.as_ref().unwrap();
                        report
                            .transaction_entry_funded_sites
                            .push(phase.loops[0].header);
                        report
                            .transaction_entry_funded_sites
                            .extend(phase.summaries.iter().map(|s| s.site));
                    }
                    report.transactional_post_write_recurrence = prefix_recipe
                        .as_ref()
                        .map(|(prefix, _)| (prefix.write_site, prefix.map_site));
                    None
                } else {
                    Some("certified transaction lost its entry gate".to_owned())
                }
            }
            Err(reason) => Some(unowned_detail.unwrap_or_else(|| reason.to_owned())),
        };
    }
    let mut seen = BTreeSet::new();
    let mut pending = vec![target(region.tail.header())];
    while let Some(block) = pending.pop() {
        if boundaries.contains(&block) || !seen.insert(block) {
            continue;
        }
        report.successful_backedge_helpers += b
            .func
            .layout
            .block_insts(block)
            .filter(|inst| b.func.dfg.insts[*inst].opcode().is_call())
            .count();
        pending.extend(cfg.succ_iter(block));
    }
    if report.successful_backedge_helpers != 0 {
        return Err(backend("numeric funded body contains a general call"));
    }
    report.native_extent_bounds = words.native_extent_bounds();
    if proof.writes() {
        reports.numeric_write_loops.push(report);
    } else {
        reports.readonly_numeric_loops.push(report);
    }
    b.switch_to_block(ordinary);
    Ok(true)
}
