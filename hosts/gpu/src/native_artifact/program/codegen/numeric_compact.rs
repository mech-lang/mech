//! Native numeric specialization for the compact execution contract.
//! The current canonical proof feeds shared scalar, typed-array and vector
//! instruction emission directly. No managed runtime adapter participates.
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::codegen::common::{aggregates, terminators, word_access::SsaWords};
use crate::native_artifact::codegen::control::plan::CodePlan;
use crate::native_artifact::codegen::options::{CompilationControls, OptimizationPass};
use crate::native_artifact::compiler::{backend, offset, primitive};
use crate::native_artifact::program::compact::PrivatePhase;
use crate::native_artifact::program::compact::checked_entry::{
    provenance::LoopSites, resources::{LoopAnchor, PhaseAccessAnchor},
};
use crate::native_artifact::program::prepare::{
    numeric_maps::dots::CellValue,
    numeric_phase::complete_columns::CompleteColumns,
    readonly_numeric::{Operation, Proof},
    tail::{OVERHEAD, Region},
};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, ValueDef, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeBufferFrameLane, NativeIterationAction as Action, NativeMatchAction as Scalar,
    NativeScalarKind, NativeScalarOp as Op,
};
use std::collections::{BTreeMap, BTreeSet};
#[path = "numeric_phase_paired_cells.rs"]
mod paired_cells;
pub(in crate::native_artifact) use paired_cells::solve::CompleteSolve;

pub(in crate::native_artifact) use super::numeric_map_dots::ReflectedPrefix;
pub(in crate::native_artifact) use super::numeric_phase_maps::StencilSeeds;
pub(in crate::native_artifact) use super::numeric_phase_reductions::row_dots::fixed_row_fold_spans;

#[derive(serde::Serialize)]
pub(in crate::native_artifact) struct Report {
    pub header: usize,
    #[serde(skip)]
    pub machine_header: Block,
    #[serde(skip)]
    pub loop_anchors: Vec<LoopAnchor>,
    #[serde(skip)]
    pub(in crate::native_artifact::program) production_accesses: Vec<PhaseAccessAnchor>,
    #[serde(skip)]
    pub reduction_completions: Vec<Block>,
    pub parent: Option<u32>,
    pub source_sites: Vec<usize>,
    pub typed_loads: Vec<(usize, u8)>,
    #[serde(skip)]
    pub bounded_byte_reads: Vec<super::cfg_cleanup::compared_bytes::BoundedRead>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reused_scalar_reads: Vec<(usize, usize, usize)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reused_scalar_operands: Vec<(usize, usize, usize, usize)>,
    pub read_pack_sites: Vec<(usize, usize, u8)>,
    pub source_guarded_read_packs: Vec<usize>,
    pub fully_lowered_read_packs: Vec<usize>,
    pub hoisted_pack_addresses: Vec<(usize, usize, usize, usize)>,
    pub proven_projection_guards: Vec<(usize, u32, usize, u32)>,
    pub proven_boolean_successors: Vec<(usize, u32)>,
    pub proven_scalar_read_guards: Vec<(usize, usize, u32)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub proven_scalar_write_guards: Vec<(usize, usize, u32)>,
    pub proven_scalar_arithmetic: Vec<usize>,
    pub proven_changed_writes: Vec<(usize, usize, u32, u32, u8)>,
    pub private_write_sites: Vec<(usize, usize, u8)>,
    #[serde(skip)]
    pub fixed_view_writes: Vec<super::cfg_cleanup::future_store::Write>,
    pub guarded_loop_windows: Vec<super::numeric_loop_windows::Report>,
    #[serde(skip)]
    pub compact_word_loops: Vec<super::wide_equal::Certificate>,
    pub phase_entry_bounds: Vec<(usize, u64)>,
    pub version_entry_gates: Vec<(usize, usize, Option<usize>)>,
    proven_child_entry_checks: Vec<(usize, super::traversal_facts::Check)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ordered_folds: Vec<(usize, u32, u64)>,
    pub contiguous_row_folds: Vec<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_row_updates: Option<(usize, usize)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paired_row_solves: Option<(usize, usize)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub opposing_vector_folds: Vec<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cell_windows: Vec<(usize, usize)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub row_runs: Vec<(usize, usize, usize, usize)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conditional_folds: Vec<(usize, u32)>,
    /// Exact callback instructions for source-work Objects only. These are
    /// counted separately from arithmetic and storage-service calls.
    #[serde(skip)]
    store_observers: BTreeSet<cranelift_codegen::ir::Inst>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reflected_maps: Vec<(usize, u32, u64)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub direct_private_maps: Vec<(usize, usize, u64, &'static str)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rectangular_finite_budget: Option<u64>,
    #[serde(skip)]
    pub persistent_bank_count: usize,
    #[serde(skip)]
    pub copies_seed_group: bool,
    #[serde(skip)]
    pub complete_columns: Option<CompleteColumns>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stencil_seeds: Option<StencilSeeds>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_projection_residual: Option<(usize, u64)>,
    pub typed_stores: Vec<(usize, u8)>,
    pub first_change_boundaries: Vec<usize>,
    pub cold_exits: Vec<(usize, usize)>,
    pub length_sites: Vec<usize>,
    pub append_sites: Vec<(usize, u8)>,
    pub bulk_append_sites: Vec<usize>,
    pub capacity_guards: Vec<(usize, usize)>,
    pub scalar_operations: usize,
    pub register_words: usize,
    pub fresh_traversal_words: usize,
    pub bounds_error_spill_words: Vec<(usize, usize)>,
    pub boundary_spill_words: Vec<(&'static str, usize, usize)>,
    pub successful_backedge_helpers: usize,
    pub maximum_source_instructions: usize,
    pub fixed_template_instructions: usize,
}

impl Report {
    fn summary_instructions(
        &mut self,
        instructions: usize,
        proof: &Proof,
        sites: &[usize],
    ) -> Result<(), NativeCompileError> {
        let envelope = sites
            .iter()
            .try_fold(OVERHEAD + self.register_words as u64 * 2, |bound, &site| {
                bound.checked_add(proof.action(site)?.summary_budget()?.native_step)
            })
            .ok_or_else(|| backend("private map phase lacks a finite summary envelope"))?;
        crate::native_artifact::compiler::limit(
            "private numeric summary instructions",
            instructions as u64,
            envelope,
        )?;
        self.maximum_source_instructions = self.maximum_source_instructions.max(instructions);
        Ok(())
    }
    fn source_instructions(&mut self, instructions: usize) -> Result<(), NativeCompileError> {
        self.maximum_source_instructions = self.maximum_source_instructions.max(instructions);
        // Cold synchronization is covered by the fixed boundary envelope.
        if instructions > OVERHEAD as usize + self.register_words * 2 {
            return Err(backend("numeric leaf exceeds finite source envelope"));
        }
        Ok(())
    }
}

pub(in crate::native_artifact) fn private_checked_child_bounds(
    code: CodePlan<'_>,
    region: &Region,
    private: &PrivatePhase,
) -> Option<Vec<(usize, u64)>> {
    let CodePlan::Program(prepared) = code else {
        return None;
    };
    let compiler_inputs = prepared.compiler_inputs();
    let proof = region.numeric.as_ref()?;
    let shadow = region.shadow?;
    if !private.permits(proof) {
        return None;
    }
    super::numeric_phase_bounds::checked_child_bounds(
        code,
        proof,
        terminal_fallbacks(compiler_inputs, proof, shadow, Some(private)),
    )
}

fn terminal_fallbacks(
    compiler_inputs: &crate::native_artifact::codegen::compilation_inputs::CompilationInputs,
    proof: &Proof,
    shadow: usize,
    private: Option<&PrivatePhase>,
) -> bool {
    private.is_some_and(|contract| {
        if compiler_inputs
            .var_os("MECH_PHASE_ASSERTION_FLOORS")
            .is_none()
            || !contract.permits(proof)
        {
            return false;
        }
        let handoffs = contract.exports(shadow);
        proof
            .actions
            .iter()
            .all(|(at, op)| !matches!(op, Operation::Fallback) || handoffs.contains_key(at))
    })
}

pub(in crate::native_artifact::program) fn emit(
    controls: &CompilationControls,
    b: &mut FunctionBuilder<'_>,
    code: CodePlan<'_>,
    region: &Region,
    native: &super::numeric_minimal::Boundary<'_>,
    vectors: Option<&crate::native_artifact::program::compact::VectorContract>,
    private: Option<&crate::native_artifact::program::compact::PrivatePhase>,
    no_growth: Option<&crate::native_artifact::program::compact::NoGrowth>,
    done: Block,
    error: Block,
    countdown: bool,
    track_production_scopes: bool,
    production: Option<&LoopSites>,
) -> Result<Report, NativeCompileError> {
    let proof = region
        .numeric
        .as_ref()
        .ok_or_else(|| backend("compact numeric proof missing"))?;
    let CodePlan::Program(program) = code else {
        return Err(backend("compact native code requires canonical Program"));
    };
    let compiler_inputs = controls.inputs();
    let site = region.tail.header() as usize;
    let carry_item = no_growth.is_some()
        && compiler_inputs
            .var_os("MECH_DIRECT_ITEM_NO_GROWTH")
            .is_some();
    let setup_start = b.func.dfg.num_insts();
    let shadow = region
        .shadow
        .ok_or_else(|| backend("numeric region lacks scratch home"))?;
    let slots = super::readonly_numeric::slots(code, proof, region.words, shadow)?;
    let register_words = slots.len();
    let fresh = super::readonly_numeric::fresh_words(code, proof, shadow, &slots)?;
    let mut f64_slots = BTreeSet::new();
    if private.is_some_and(|contract| contract.permits(proof) && contract.reflected.is_some()) {
        let metadata = program.metadata();
        let frames = &metadata.buffer_frames;
        for frame in &proof.frames {
            let Some(fields) = frames.fields_at(frame.value as usize) else {
                continue;
            };
            for (path, word) in &frame.scalar_paths {
                let Some((&leaf, parents)) = path.split_last() else {
                    continue;
                };
                let fields = parents
                    .iter()
                    .try_fold(fields, |fields, &at| frames.children(*fields.get(at)?));
                if let Some(field) = fields.and_then(|fields| fields.get(leaf))
                    && matches!(
                        field.lane(),
                        NativeBufferFrameLane::Scalar {
                            kind: NativeScalarKind::F64,
                            ..
                        }
                    )
                {
                    f64_slots.insert(shadow + *word);
                }
            }
        }
        f64_slots.extend(slots.iter().copied().filter(|&word| {
            metadata
                .plan
                .values()
                .get(word)
                .is_some_and(|value| value.scalar_kind() == Some(NativeScalarKind::F64))
        }));
        f64_slots.retain(|word| slots.contains(word));
    }
    let words = native.words(b, code, proof, site, slots.clone(), &f64_slots)?;
    let shadow_phase = private.and_then(|phase| phase.shadow.as_ref());
    let row_prefixes = if shadow_phase.is_some_and(|phase| phase.projection.is_none())
        && cfg!(target_arch = "aarch64")
        && controls.enabled(OptimizationPass::OrderedMapDots)
        && controls.enabled(OptimizationPass::MaskedMatrixMaps)
        && controls.enabled(OptimizationPass::CompoundMatrixMasks)
        && controls.enabled(OptimizationPass::TransactionalBankViews)
    {
        proof.actions.iter().filter_map(|(site, operation)| {
            let Operation::Map { replacement } = operation else { return None };
            let row = crate::native_artifact::program::prepare::numeric_maps::dots::RowPrefix::derive(
                &program.metadata().plan, proof, replacement,
            )?;
            Some((*site, row))
        }).collect::<BTreeMap<_, _>>()
    } else {
        BTreeMap::new()
    };

    let private_bank_views = shadow_phase
        .filter(|_| controls.enabled(OptimizationPass::TransactionalBankViews))
        .map(|_| super::numeric_phase_reductions::BankViews::derive(proof, None));
    use super::numeric_phase_maps::StencilPlan;
    let stencil_plan = shadow_phase
        .filter(|phase| {
            controls.enabled(OptimizationPass::AffineMapCells)
                && compiler_inputs.var_os("MECH_COMPACT_SOURCE_WORK").is_none()
                && phase.projection.is_none()
                && phase.local_bytes == 0
                && phase.banks.len() == 2
                && row_prefixes.is_empty()
        })
        .and_then(|phase| {
            StencilPlan::derive(
                &program.metadata().plan,
                &program.metadata().buffer_frames,
                &region.tail,
                proof,
                phase.direct_result?,
                phase.terminal,
                private_bank_views.as_ref()?,
            )
        });
    // The initialized-bank case needs a replay on every selector miss.
    // Direct-only maps already guarantee that no generic writer can run.
    let stencil_seeds = match stencil_plan {
        Some(StencilPlan::Border(seeds)) => Some(seeds),
        _ => None,
    };
    let initialized_scan = match stencil_plan {
        Some(StencilPlan::Initialized { returned, elements })
            if shadow_phase.is_some_and(|p| p.direct_only) =>
        {
            Some((returned, elements))
        }
        _ => None,
    };
    let vector_stencil = shadow_phase
        .filter(|phase| {
            controls.enabled(OptimizationPass::AffineMapCells)
                && compiler_inputs.var_os("MECH_COMPACT_SOURCE_WORK").is_none()
                && phase.projection.is_none()
                && phase.local_bytes == 0
                && phase.banks.len() == 2
                && row_prefixes.is_empty()
        })
        .and_then(|phase| {
            super::numeric_phase_maps::BorrowedVectorStencil::derive(
                &program.metadata().plan,
                &program.metadata().buffer_frames,
                &region.tail,
                proof,
                phase.direct_result?,
                phase.terminal,
                private_bank_views.as_ref()?,
            )
        });
    let stencil_inputs = stencil_seeds
        .map(|seed| {
            let at = native.entry.len() + native.capture_count();
            let returned = b
                .ins()
                .load(types::I64, MemFlags::new(), native.input, offset(at)?);
            let temporary =
                b.ins()
                    .load(types::I64, MemFlags::new(), native.input, offset(at + 1)?);
            let current = b.declare_var(types::I64);
            b.def_var(current, returned);
            let owned = words.read(b, shadow + proof.view(seed.returned));
            Ok::<_, NativeCompileError>((returned, temporary, current, owned))
        })
        .transpose()?;
    let mut alternating = None;
    if let Some(phase) = shadow_phase {
        use cranelift_codegen::ir::{StackSlotData, StackSlotKind};
        let locals = (phase.local_bytes != 0).then(|| {
            b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                phase.local_bytes,
                3,
            ))
        });
        for bank in &phase.banks {
            let view = shadow + proof.view(bank.array);
            let pointer = if let Some(offset) = bank.local_offset {
                b.ins()
                    .stack_addr(types::I64, locals.expect("local map bank"), offset as i32)
            } else {
                words.read(b, view)
            };
            words.write(b, view, pointer);
            for (at, count) in [bank.elements, bank.shape[0], bank.shape[1]]
                .into_iter()
                .enumerate()
            {
                let value = b.ins().iconst(types::I64, count as i64);
                words.write(b, view + at + 1, value);
            }
            let result = phase.direct_result == Some(bank.array);
            let same_cell = controls.enabled(OptimizationPass::AffineMapCells)
                && controls.enabled(OptimizationPass::TransactionalBankViews);
            let retain = result
                && controls.enabled(OptimizationPass::MaskedMatrixMaps)
                && proof
                    .actions
                    .iter()
                    .filter_map(|(_, action)| match action {
                        Operation::Map { replacement } if replacement.target == bank.array => {
                            Some(replacement.as_ref())
                        }
                        _ => None,
                    })
                    .all(|replacement| {
                        super::numeric_phase_maps::retains_current_bank(
                            &program.metadata().plan,
                            proof,
                            replacement,
                            controls.enabled(OptimizationPass::CompoundMatrixMasks),
                            same_cell,
                        )
                    });
            let retain = retain
                || phase.direct_only
                || stencil_seeds.is_some()
                || vector_stencil.is_some()
                || row_prefixes.values().any(|row| row.array == bank.array);
            let destination = if result && !retain {
                let bytes = u32::try_from(bank.elements * 8)
                    .map_err(|_| backend("alternating map exceeds its bank"))?;
                let spare = b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    bytes,
                    3,
                ));
                alternating = Some((bank.array, pointer, bytes));
                b.ins().stack_addr(types::I64, spare, 0)
            } else {
                pointer
            };
            words.write(
                b,
                shadow + proof.map_bank(bank.array).expect("proved fixed map bank"),
                destination,
            );
            let private = b.ins().iconst(types::I64, 1);
            words.write(b, shadow + proof.private_flag(bank.array), private);
        }
    }
    let deferred_projection = shadow_phase
        .and_then(|phase| phase.deferred_projection)
        .map(|bank| {
            let updated = b.declare_var(types::I8);
            let zero = b.ins().iconst(types::I8, 0);
            b.def_var(updated, zero);
            (bank, updated)
        });
    let magnitude_phase = shadow_phase.filter(|phase| {
        phase.projection.is_none()
            && phase.local_bytes == 0
            && phase.banks.iter().all(|bank| bank.local_offset.is_none())
            && private_bank_views.is_some()
            && controls.enabled(OptimizationPass::AffineMapCells)
    });
    let bounded_fixed_maps = magnitude_phase
        .filter(|phase| {
            // Closed vector maps preserve the magnitude bound for arbitrarily
            // many steps. The scan is counted, independent of unrolling or SSA
            // placement. Keep its final scalar displacement representable.
            vector_stencil.is_none()
                && phase
                    .banks
                    .iter()
                    .all(|bank| bank.elements <= i32::MAX as u64 / 8)
        })
        .and_then(|phase| {
            let staged = phase.banks.iter().map(|bank| bank.array).collect();
            super::numeric_phase_magnitude::closed_maps(&program.metadata().plan, proof, &staged)
                .then(|| {
                    let banks = phase
                        .banks
                        .iter()
                        .map(|bank| {
                            (
                                words.read(b, shadow + proof.view(bank.array)),
                                bank.elements,
                            )
                        })
                        .collect::<Vec<_>>();
                    super::numeric_phase_magnitude::admit(b, &banks)
                })
        });
    use super::numeric_phase_maps::VectorWindows;
    let vector_windows = match (
        shadow_phase,
        bounded_fixed_maps,
        private_bank_views.as_ref(),
    ) {
        (Some(phase), Some(bounded), Some(banks)) if let Some(returned) = phase.direct_result => {
            let pair_scope = compiler_inputs
                .var_os("MECH_COMPACT_SOURCE_WORK")
                .is_none()
                .then_some((&program.metadata().buffer_frames, phase.terminal));
            super::numeric_phase_maps::vector_windows(
                b,
                &words,
                shadow,
                proof,
                &program.metadata().plan,
                &region.tail,
                banks,
                returned,
                bounded,
                pair_scope,
            )?
        }
        _ => None,
    };
    let register_bank = match &vector_windows {
        Some(VectorWindows::Register(bank)) => Some(bank),
        _ => None,
    };
    let validate_stencil_at_exit =
        initialized_scan.is_some() || stencil_seeds.is_some_and(|seed| seed.validate_at_exit);
    // Only the initialized, direct-only maps have all banks available
    // for a renewed precision proof. Borrowed interiors can be unwritten.
    let exact_scales = initialized_scan.and_then(|_| {
        let phase = magnitude_phase?;
        super::numeric_phase_magnitude::ExactScales::start(
            b,
            &program.metadata().plan,
            proof,
            |b| {
                phase
                    .banks
                    .iter()
                    .map(|bank| {
                        (
                            words.read(b, shadow + proof.view(bank.array)),
                            bank.elements,
                        )
                    })
                    .collect()
            },
        )
    });
    let rectangular_plan = magnitude_phase
        .filter(|_| {
            vector_stencil.is_none()
                && !validate_stencil_at_exit
                && compiler_inputs.var_os("MECH_COMPACT_SOURCE_WORK").is_none()
        })
        .and_then(|phase| {
            let staged = phase.banks.iter().map(|bank| bank.array).collect();
            let plan = super::numeric_phase_maps::FiniteRowPlan::derive(
                &program.metadata().plan,
                proof,
                private_bank_views.as_ref()?,
                &staged,
                phase.direct_only,
            )?;
            Some((phase, plan))
        });
    // ShadowPhase requires one terminal and a closed permutation of
    // every carrier for a composite result. The scan covers the entire
    // group before any private owner is handed to its continuation.
    let persistent_group = rectangular_plan.as_ref().and_then(|(phase, plan)| {
        (phase.direct_result.is_none() && plan.persistent_results).then_some(*phase)
    });
    let row_bands = persistent_group
        .filter(|_| row_prefixes.is_empty())
        .and_then(|phase| {
            super::numeric_map_dots::cells::RowBands::derive(
                b,
                &words,
                shadow,
                &program.metadata().plan,
                &program.metadata().buffer_frames,
                &region.tail,
                proof,
                phase.terminal,
                private_bank_views.as_ref()?,
            )
        });
    let copies_seed_group = cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && stencil_seeds.is_none()
        && rectangular_plan.as_ref().is_some_and(|(phase, _)| {
            phase.direct_result.is_none()
                && phase.banks.len() == 3
                && phase.banks.iter().all(|bank| bank.elements >= 32)
        });
    let seed_copies = if copies_seed_group {
        let at = native.entry.len() + native.capture_count();
        let mut source = |at| {
            Ok::<_, NativeCompileError>(b.ins().load(
                types::I64,
                MemFlags::new(),
                native.input,
                offset(at)?,
            ))
        };
        let sources = [source(at)?, source(at + 1)?, source(at + 2)?];
        let replay = b.create_block();
        b.set_cold_block(replay);
        Some((sources, replay))
    } else {
        None
    };
    let rectangular_finite = rectangular_plan.map(|(phase, plan)| {
        let banks = phase
            .banks
            .iter()
            .map(|bank| {
                let source = match (stencil_seeds, stencil_inputs) {
                    (Some(seed), Some((returned, temporary, _, _))) => {
                        if bank.array == seed.returned {
                            returned
                        } else {
                            temporary
                        }
                    }
                    _ => words.read(b, shadow + proof.view(bank.array)),
                };
                (source, bank.elements)
            })
            .collect();
        let spare = alternating.map(|(array, _, bytes)| {
            let home = proof.map_bank(array).expect("alternating private bank");
            (words.read(b, shadow + home), u64::from(bytes / 8))
        });
        plan.at_entry(b, &words, shadow, proof, banks, spare, seed_copies)
    });
    let exit = b.create_block();
    let bailout = seed_copies.map_or_else(|| b.create_block(), |(_, replay)| replay);
    let vector_stencil = vector_stencil
        .map(|stencil| {
            b.set_cold_block(bailout);
            let at = native.entry.len() + native.capture_count();
            let returned = b
                .ins()
                .load(types::I64, MemFlags::new(), native.input, offset(at)?);
            let temporary =
                b.ins()
                    .load(types::I64, MemFlags::new(), native.input, offset(at + 1)?);
            let destination = words.read(b, shadow + proof.view(stencil.pair.returned));
            let bases = [returned, temporary];
            let state = stencil.bind(b, &words, bases, destination, bailout);
            Ok::<_, NativeCompileError>((stencil, bases, destination, state))
        })
        .transpose()?;
    let setup_work = b.func.dfg.num_insts() - setup_start;
    let failed = b.create_block();
    b.append_block_param(failed, types::I64);
    let failure_scope = compiler_inputs
        .var("MECH_COMPACT_SHARE_NUMERIC_ERROR_TAILS")
        .ok();
    let shared_failure = match failure_scope.as_deref() {
        Some("1" | "all") => true,
        Some(scope) => {
            vectors.is_none()
                && no_growth.is_none()
                && scope
                    .strip_prefix("general:")
                    .and_then(|site| site.parse().ok())
                    == Some(site)
        }
        None => false,
    };
    if shared_failure {
        b.append_block_param(failed, types::I64);
    }
    b.set_cold_block(failed);
    let mut boundaries = BTreeSet::from([exit, bailout, failed]);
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
    let source_latches: BTreeMap<_, _> = if track_production_scopes {
        program.plan().iterations().iter().enumerate().filter_map(|(source, scope)| {
            let mech_engine::native_artifact::NativeControlLoop::Tail(scope) = scope else { return None };
            blocks.contains_key(&scope.header()).then_some(())?;
            blocks.contains_key(&scope.latch())
                .then_some((scope.latch() as usize, (source as u32, scope.header())))
        }).collect()
    } else {
        BTreeMap::new()
    };
    let (read_packs, boolean_successors, cell_windows) = {
        let facts = program.metadata().plan.facts();
        (
            super::numeric_read_packs::derive(&facts, proof),
            super::numeric_branches::derive(&facts, proof),
            if proof
                .actions
                .iter()
                .filter(|(_, op)| matches!(op, Operation::CellRead { .. }))
                .nth(1)
                .is_some()
            {
                super::numeric_cell_prefix::derive(&facts, proof)
                    .into_iter()
                    .filter_map(|prefix| {
                        super::numeric_cell_prefix::windows::Window::derive(&facts, prefix)
                    })
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            },
        )
    };
    let facts = program.metadata().plan.facts();
    let conditional_folds = super::numeric_cell_prefix::row_runs::conditional_folds::Fold::derive(
        &facts,
        &program.metadata().buffer_frames,
        proof,
        &region.tail,
    );
    let row_runs = cell_windows
        .iter()
        .filter_map(|window| {
            let mut run = super::numeric_cell_prefix::row_runs::RowRun::derive(
                &facts,
                &program.metadata().buffer_frames,
                proof,
                &region.tail,
                window,
            )?;
            if compiler_inputs.var_os("MECH_COMPACT_SOURCE_WORK").is_some() {
                run.pair = None;
            }
            Some((window.prefix.first, run))
        })
        .collect::<BTreeMap<_, _>>();
    let paired_solve = if controls.enabled(OptimizationPass::OrderedMapDots)
        && shadow_phase.is_none()
        && row_runs.is_empty()
        && compiler_inputs.var_os("MECH_COMPACT_SOURCE_WORK").is_none()
    {
        private
            .filter(|phase| phase.permits(proof))
            .and_then(|private| {
                paired_cells::solve::Solve::derive(
                    &facts,
                    &program.metadata().buffer_frames,
                    proof,
                    &region.tail,
                    private,
                )
            })
    } else {
        None
    };
    let solve_views = paired_solve
        .as_ref()
        .map(|solve| solve.bind(b, &words, shadow, proof));
    // Packing can bypass every original scalar definition in these regions.
    // Source confinement does not account for uses introduced by read/operand
    // reuse. Do not publish fallback-only CLIF values into the snapshot cache:
    // they would not dominate a later use reached through the packed arm.
    // The ordinary source read/check remains when no safe snapshot is cached.
    // A row run also bypasses the writer and defines its column/result for the
    // last successful point. A snapshot taken on the original path cannot
    // substitute the first column for that last column in the source suffix.
    let row_run_words: BTreeSet<_> = cell_windows
        .iter()
        .filter_map(|window| {
            let run = row_runs.get(&window.prefix.first)?;
            Some([run.column as usize, window.prefix.exports[0] as usize])
        })
        .flatten()
        .chain(
            row_runs
                .values()
                .filter_map(|run| run.pair.as_ref().map(|pair| pair.row as usize)),
        )
        .chain(
            conditional_folds
                .iter()
                .flat_map(|f| [f.next_k as usize, f.selected as usize]),
        )
        .chain(
            paired_solve
                .iter()
                .flat_map(|solve| [solve.row as usize, solve.incoming as usize]),
        )
        .collect();
    let pack_snapshot_sites = read_packs
        .iter()
        .flat_map(|pack| pack.sites())
        .chain(
            cell_windows
                .iter()
                .flat_map(|window| window.prefix.sites.iter().copied()),
        )
        .chain(row_runs.values().map(|run| run.write))
        .chain(
            conditional_folds
                .iter()
                .flat_map(|f| f.portable_steps.iter().copied()),
        )
        .chain(paired_solve.iter().flat_map(|solve| solve.reads))
        .collect::<BTreeSet<_>>();
    let paired_cells = if controls.enabled(OptimizationPass::OrderedMapDots)
        && (shadow_phase.is_none() || cfg!(target_arch = "aarch64") && private_bank_views.is_some())
        && row_runs.is_empty()
        && compiler_inputs.var_os("MECH_COMPACT_SOURCE_WORK").is_none()
    {
        private
            .filter(|phase| phase.permits(proof))
            .and_then(|private| {
                paired_cells::Run::derive(
                    &facts,
                    &program.metadata().buffer_frames,
                    proof,
                    &region.tail,
                    private,
                )
            })
    } else {
        None
    };
    let versions = super::numeric_loop_windows::derive(
        code,
        proof,
        shadow,
        b,
        &read_packs,
        false && controls.enabled(OptimizationPass::ChildFunding),
    );
    let paired_projection = shadow_phase
        .and_then(|phase| phase.projection.as_ref())
        .and_then(|group| group.paired(proof));
    let projection_column = shadow_phase
        .filter(|_| {
            versions.is_empty()
                && deferred_projection.is_some()
                && private_bank_views.is_some()
                && controls.enabled(OptimizationPass::AffineMapCells)
                && controls.enabled(OptimizationPass::MaskedMatrixMaps)
        })
        .and(paired_projection.as_ref())
        .and_then(|group| {
            super::numeric_phase_maps::projection_column::ProjectionColumn::derive(
                &program.metadata().plan,
                proof,
                group,
                region.tail.header() as usize,
            )
        });
    let complete_columns = (|| {
        let (column, phase) = projection_column.as_ref().zip(shadow_phase)?;
        let group = paired_projection.as_ref()?;
        let banks = private_bank_views.as_ref()?;
        let plan = &program.metadata().plan;
        // The selected phase reads A through its current view. Its only fold
        // on A must use that view, and every other read of A must belong to
        // the exact projection writer being fused.
        if !controls.enabled(OptimizationPass::OrderedMapDots) {
            return None;
        }
        let mut residual_folds = Vec::new();
        for (site, action) in &proof.actions {
            match action {
                Operation::Reduce { fold } if fold.arrays.contains(&group.data) => {
                    let square =
                        super::numeric_phase_reductions::column_fold::ColumnSquare::derive(
                            plan, proof, fold, banks,
                        )?;
                    if !square.reads_column(group.data, group.pivot) {
                        return None;
                    }
                    residual_folds.push(*site);
                }
                Operation::Map { replacement } if replacement.arrays.contains(&group.data) => {
                    if ![column.divide, group.producer, group.column_update].contains(site) {
                        return None;
                    }
                }
                _ => {}
            }
        }
        let residual_fold = match residual_folds.as_slice() {
            [site] => Some(*site),
            _ => None,
        };
        CompleteColumns::derive(
            &facts,
            &program.metadata().buffer_frames,
            &program.metadata().scalar_aggregates,
            &region.tail,
            proof,
            group,
            column.copy,
            column.output,
            phase.terminal,
            residual_fold,
        )
    })();
    if let Some(coverage) = complete_columns {
        let at = native.entry.len() + native.capture_count();
        let initial_residual = b
            .ins()
            .load(types::I64, MemFlags::new(), native.input, offset(at)?);
        words.write(b, shadow + proof.view(coverage.residual), initial_residual);
    }
    let column_inputs = complete_columns
        .and_then(|coverage| coverage.normalization_fold)
        .zip(paired_projection.as_ref())
        .map(|(fold, projection)| {
            let inputs = (0..projection.rows)
                .map(|_| b.declare_var(types::F64))
                .collect::<Vec<_>>();
            (fold, inputs)
        });
    let checks = versions
        .iter()
        .map(|v| (v.initialize, v.queries(proof)))
        .collect();
    let initial = super::numeric_traversal::derive(code, proof, shadow, &checks, &[], true);
    let phase_entry_bounds = super::numeric_phase_bounds::derive(
        code,
        proof,
        &versions,
        &initial,
        terminal_fallbacks(compiler_inputs, proof, shadow, private),
    );
    let collect_fixed_writes = vectors.is_some()
        && private.is_some_and(|contract| contract.permits(proof))
        && (compiler_inputs
            .var_os("MECH_PREFETCH_PRIVATE_WRITES")
            .is_some()
            || compiler_inputs
                .var_os("MECH_SCHEDULE_INDEPENDENT_PRIVATE_READS")
                .is_some());
    let mut phase_indices = super::numeric_phase_bounds::Indices::new(code);
    let mut traversal = if phase_entry_bounds.is_empty() {
        initial
    } else {
        super::numeric_traversal::derive(code, proof, shadow, &checks, &phase_entry_bounds, true)
    };
    traversal
        .flat_arrays
        .extend(phase_entry_bounds.iter().map(|&(array, _)| array));
    let reflected = private
        .filter(|contract| contract.permits(proof))
        .and_then(|contract| contract.reflected.as_ref());
    let continuation = reflected.and_then(|map| map.continuation.as_ref());
    let carry_setup_start = b.func.dfg.num_insts();
    let reflected_carry = reflected
        .filter(|_| cfg!(target_arch = "aarch64") && shadow_phase.is_none())
        .and_then(|map| {
            let prefix = map.prefix.as_ref()?;
            prefix.can_forward(&map.post, map.recipe.cutoff).then(|| {
                let carries_prefix = continuation.is_some_and(|facts| facts.carries_prefix);
                (
                    prefix,
                    super::numeric_map_dots::ReflectedDotCarry::new(b, carries_prefix),
                )
            })
        });
    let setup_work = setup_work + b.func.dfg.num_insts() - carry_setup_start;
    let vector_contract = vectors;
    if let Some(contract) = vector_contract {
        // The same source plan executes only after the private caller's actual
        // current-view vector guard. Indexed writes preserve geometry; append
        // entry requires row1 and refreshes backing through the existing path.
        traversal.flat_arrays.extend(contract.arrays());
    }
    b.ins().jump(target(region.tail.header()), &[]);
    let mut report = Report {
        header: site,
        machine_header: target(region.tail.header()),
        loop_anchors: Vec::new(),
        production_accesses: Vec::new(),
        reduction_completions: Vec::new(),
        parent: region.tail.parent(),
        source_sites: proof.sites.clone(),
        typed_loads: Vec::new(),
        bounded_byte_reads: Vec::new(),
        reused_scalar_reads: Vec::new(),
        reused_scalar_operands: Vec::new(),
        read_pack_sites: Vec::new(),
        source_guarded_read_packs: Vec::new(),
        fully_lowered_read_packs: Vec::new(),
        hoisted_pack_addresses: Vec::new(),
        proven_boolean_successors: boolean_successors
            .iter()
            .chain(
                continuation
                    .into_iter()
                    .flat_map(|proof| proof.successors.iter()),
            )
            .map(|(&site, &next)| (site, next))
            .collect(),
        proven_projection_guards: Vec::new(),
        proven_scalar_read_guards: Vec::new(),
        proven_scalar_write_guards: Vec::new(),
        proven_scalar_arithmetic: Vec::new(),
        proven_changed_writes: Vec::new(),
        private_write_sites: Vec::new(),
        fixed_view_writes: Vec::new(),
        guarded_loop_windows: versions.iter().map(|v| v.report(proof)).collect(),
        compact_word_loops: {
            versions
                .iter()
                .filter_map(|v| {
                    let cert = super::wide_equal::certify(v, proof, &read_packs)?;
                    Some(
                        if compiler_inputs
                            .var_os("MECH_REUSE_SHIFTED_EQUALITY")
                            .is_some()
                        {
                            cert.with_reuse_scope(code, proof, v, &blocks)
                        } else {
                            cert
                        },
                    )
                })
                .collect()
        },
        phase_entry_bounds,
        version_entry_gates: Vec::new(),
        proven_child_entry_checks: Vec::new(),
        ordered_folds: Vec::new(),
        contiguous_row_folds: Vec::new(),
        paired_row_updates: paired_cells.as_ref().map(|run| (run.site, run.write)),
        paired_row_solves: paired_solve.as_ref().map(|solve| (solve.site, solve.write)),
        opposing_vector_folds: Vec::new(),
        cell_windows: Vec::new(),
        row_runs: Vec::new(),
        conditional_folds: Vec::new(),
        store_observers: BTreeSet::new(),
        reflected_maps: Vec::new(),
        direct_private_maps: Vec::new(),
        rectangular_finite_budget: rectangular_finite.map(|budget| budget.steps),
        persistent_bank_count: persistent_group.map_or(0, |phase| phase.banks.len()),
        copies_seed_group,
        complete_columns,
        stencil_seeds: stencil_seeds
            .or_else(|| vector_stencil.as_ref().map(|(stencil, ..)| stencil.seeds())),
        deferred_projection_residual: deferred_projection
            .map(|(bank, _)| (bank.array, bank.elements)),
        typed_stores: Vec::new(),
        first_change_boundaries: Vec::new(),
        cold_exits: proof
            .exits
            .iter()
            .map(|exit| (exit.from, exit.to))
            .collect(),
        length_sites: Vec::new(),
        append_sites: Vec::new(),
        bulk_append_sites: Vec::new(),
        capacity_guards: Vec::new(),
        scalar_operations: 0,
        register_words,
        fresh_traversal_words: fresh.len(),
        bounds_error_spill_words: Vec::new(),
        boundary_spill_words: Vec::new(),
        successful_backedge_helpers: 0,
        maximum_source_instructions: 0,
        fixed_template_instructions: 0,
    };
    // Both bodies share the same admitted SSA homes and loan. A guard is
    // evaluated afresh only at the canonical initialize edge. Each version's
    // latch returns to its own header; exits rejoin the existing parent.
    let emitted_sites = proof.sites.iter().map(|&site| (None, site)).chain(
        versions
            .iter()
            .flat_map(|version| version.sites.iter().map(move |&site| (Some(version), site))),
    );
    // Keep inspection separate from source locations and IR construction so
    // the normal admission and optimization route remains measurable.
    let source_map_path = compiler_inputs
        .var_os("MECH_INSPECT_NUMERIC_SITE_BLOCKS")
        .map(std::path::PathBuf::from)
        .filter(|path| {
            let kind = if vectors.is_some() {
                "vector"
            } else if no_growth.is_some() {
                "no-growth"
            } else {
                "general"
            };
            path.file_stem()
                .is_some_and(|name| name == format!("{site}-{kind}").as_str())
        });
    let mut source_map_records = source_map_path.as_ref().map(|_| Vec::new());
    let mut read_snapshots = BTreeMap::new();
    let mut publication_work = 0;
    for (version, site) in emitted_sites {
        let complete_pack = |pack: &super::numeric_read_packs::Pack| {
            let flat_at_entry = vector_contract.is_some_and(|contract| {
                let view = &proof.arrays[pack.array];
                !view.writable
                    && !view.appends
                    && contract.arrays().any(|array| array == pack.array)
            });
            // The caller checked this immutable view before choosing the
            // vector body. The reached source guard still proves readability.
            pack.source_window
                && version.is_none_or(|v| pack.confined_to(&v.blocks))
                && (flat_at_entry
                    || version.is_some_and(|v| v.facts.flat_arrays.contains(&pack.array)))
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
            if let Some(block) = version.and_then(|v| v.blocks.get(&site)) {
                *block
            } else if site == region.tail.exit() {
                exit
            } else {
                blocks[&site]
            }
        };
        let traversal = version.map_or(&traversal, |v| &v.facts);
        b.switch_to_block(target(site as u32));
        if let Some(records) = &mut source_map_records {
            records.push(serde_json::json!({
                "source_site": site,
                "ir_block": target(site as u32).as_u32(),
                "version_initialize": version.map(|v| v.initialize),
                "operation": format!("{:?}", proof.action(site)),
                "action": format!("{:?}", code.blocks()[site].action()),
                "terminator": format!("{:?}", code.blocks()[site].terminator()),
            }));
        }
        if matches!(proof.action(site), Some(Operation::Fallback)) {
            boundaries.insert(target(site as u32));
            if let (Some(phase), Some(budget)) = (persistent_group, rectangular_finite) {
                if phase.terminal != site {
                    return Err(backend(
                        "private map group acquired a second publication site",
                    ));
                }
                let before = b.func.dfg.num_insts();
                let check = b.create_block();
                let publish = b.create_block();
                let expired = budget.needs_final_check(b);
                b.ins().brif(expired, check, &[], publish, &[]);
                b.switch_to_block(check);
                let banks = phase
                    .banks
                    .iter()
                    .map(|bank| {
                        let base = words.read(b, shadow + proof.view(bank.array));
                        (base, bank.elements)
                    })
                    .collect::<Vec<_>>();
                let finite = super::numeric_phase_magnitude::admit_finite_group(b, &banks);
                b.ins().brif(finite, publish, &[], bailout, &[]);
                b.switch_to_block(publish);
                publication_work += b.func.dfg.num_insts() - before;
            }
            if let Some((bank, updated)) = deferred_projection
                && shadow_phase.is_some_and(|phase| phase.terminal == site)
            {
                let before = b.func.dfg.num_insts();
                let check = b.create_block();
                let publish = b.create_block();
                let updated = b.use_var(updated);
                let needs_validation =
                    if complete_columns.is_some_and(|proof| proof.validates_residual) {
                        // The caller admits the first pivot and the complete limit
                        // before setting this immutable packet word. Any failed
                        // column check has already left this unpublished phase.
                        let at = native.entry.len() + native.capture_count() + 1;
                        let complete =
                            b.ins()
                                .load(types::I64, MemFlags::new(), native.input, offset(at)?);
                        let partial = b.ins().icmp_imm(IntCC::Equal, complete, 0);
                        b.ins().band(updated, partial)
                    } else {
                        updated
                    };
                b.ins().brif(needs_validation, check, &[], publish, &[]);
                b.switch_to_block(check);
                let home = proof.map_bank(bank.array).expect("staged residual bank");
                let base = words.read(b, shadow + home);
                super::projection_schedule::require_finite_bank(b, base, bank.elements, bailout);
                b.ins().jump(publish, &[]);
                b.switch_to_block(publish);
                publication_work += b.func.dfg.num_insts() - before;
            }
            if let Some(count) = native.handoff(b, &words, site)? {
                report
                    .boundary_spill_words
                    .push(("private-cold", site, count));
                continue;
            }
            return Err(backend("compact phase contains an unexported continuation"));
        }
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

        if let Some(fold) = conditional_folds
            .iter()
            .find(|f| f.first == site && version.is_none())
        {
            let original = b.create_block();
            b.set_cold_block(original);
            fold.emit(b, &words, proof, shadow, original, target(fold.pack));
            report.conditional_folds.push((fold.first, fold.pack));
            b.switch_to_block(original);
        }
        if let Some(window) = cell_windows
            .iter()
            .find(|w| w.prefix.first == site && version.is_none())
        {
            if let Some(run) = row_runs.get(&site) {
                let ordinary_window = b.create_block();
                b.set_cold_block(ordinary_window);
                window.emit_row(
                    b,
                    &words,
                    shadow,
                    proof,
                    run,
                    ordinary_window,
                    target(run.after_write),
                );
                report
                    .row_runs
                    .push((site, run.write, window.prefix.read_sites.len(), run.fresh));
                b.switch_to_block(ordinary_window);
            }
            let slow = b.create_block();
            b.set_cold_block(slow);
            window.emit(b, &words, shadow, proof, slow, target(window.prefix.next));
            report
                .cell_windows
                .push((site, window.prefix.read_sites.len()));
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
            let (complete, load) = super::numeric_read_packs::emit(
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
            if let Some(sites) = production {
                let mut scope = None;
                let mut members = 0;
                for member in pack.sites().filter(|&site| matches!(proof.action(site), Some(Operation::Read { .. }))) {
                    let (_, current) = PhaseAccessAnchor::certified_source(
                        sites, member, code.blocks()[member].action(), 1, false,
                    )?.ok_or_else(|| backend(format!("packed numeric read {member} lacks a certified source byte")))?;
                    if scope.is_some_and(|previous| previous != current) {
                        return Err(backend("packed numeric reads cross certified source scopes"));
                    }
                    scope = Some(current);
                    members += 1;
                }
                if members != usize::from(pack.width) {
                    return Err(backend("packed numeric effect changed its source byte count"));
                }
                let site = u32::try_from(pack.first).map_err(backend)?;
                report.production_accesses.push(PhaseAccessAnchor::grouped(
                    b.func, site, scope.flatten(), 0, load,
                )?);
            }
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
        // Snapshot only an operand already read by its original scalar action.
        // Keep each copied version separate; no value crosses a source latch.
        if !matches!(proof.action(site), Some(Operation::Read { .. })) {
            for snapshot in traversal.snapshots_at(site).into_iter().filter(|snapshot| {
                !pack_snapshot_sites.contains(&snapshot.site)
                    && !row_run_words.contains(&snapshot.word)
            }) {
                let value = traversal
                    .reused_operand(site, snapshot.word)
                    .and_then(|from| read_snapshots.get(&(version.map(|v| v.header), from)))
                    .copied()
                    .unwrap_or_else(|| words.read(b, snapshot.word));
                read_snapshots.insert((version.map(|v| v.header), snapshot), value);
            }
        }
        match proof.action(site) {
            Some(Operation::Fallback) => unreachable!("cold edge emitted above"),
            Some(Operation::Reduce { fold }) => {
                let Some(private) = private.filter(|p| p.permits(proof)) else {
                    return Err(backend("compact fold lacks a private checked handoff"));
                };
                if let Some(solve) = paired_solve.as_ref().filter(|solve| solve.site == site) {
                    let ordinary = b.create_block();
                    solve.emit(
                        b,
                        &words,
                        solve_views.as_ref().expect("admitted solve views"),
                        ordinary,
                        target(solve.after_write),
                    );
                    b.switch_to_block(ordinary);
                }
                if let Some(run) = paired_cells.as_ref().filter(|run| run.site == site) {
                    let ordinary = b.create_block();
                    run.emit(b, &words, shadow, proof, ordinary, target(run.after_write));
                    b.switch_to_block(ordinary);
                }
                let miss = if shadow_phase.is_some() {
                    bailout
                } else {
                    let miss = b.create_block();
                    b.set_cold_block(miss);
                    boundaries.insert(miss);
                    miss
                };
                let admitted_ordinal = if let Some(bounds) =
                    continuation.filter(|bounds| bounds.prefix_site == site)
                {
                    let prefix = reflected
                        .and_then(|map| map.prefix.as_ref())
                        .ok_or_else(|| backend("bounded reflected continuation lost its prefix"))?;
                    // The failed extent enters the original fold before any
                    // other operation in this recurrence step.
                    Some(prefix.require_cutoff(b, &words, bounds.max_terms, miss))
                } else {
                    None
                };
                let fixed_column = private_bank_views
                    .as_ref()
                    .filter(|_| controls.enabled(OptimizationPass::OrderedMapDots))
                    .and_then(|banks| {
                        super::numeric_phase_reductions::column_fold::ColumnSquare::derive(
                            &program.metadata().plan,
                            proof,
                            fold,
                            banks,
                        )
                    });
                if let Some(column) = fixed_column {
                    let inputs = column_inputs
                        .as_ref()
                        .and_then(|(at, values)| (*at == site).then_some(values.as_slice()));
                    column.emit(b, &words, shadow, proof, fold, inputs, miss);
                } else if let Some(rows) = controls
                    .enabled(OptimizationPass::OrderedMapDots)
                    .then(|| {
                        super::numeric_phase_reductions::row_dots::Rows::derive(
                            &program.metadata().plan,
                            fold,
                        )
                    })
                    .flatten()
                {
                    rows.emit(b, &words, shadow, proof, fold, private, miss);
                    report.contiguous_row_folds.push(site);
                } else if controls.enabled(OptimizationPass::OrderedMapDots)
                    && let Some(banks) = private_bank_views.as_ref()
                    && let Some((output, value)) = super::numeric_map_dots::emit_private_mixed_fold(
                        b,
                        &words,
                        shadow,
                        &program.metadata().plan,
                        proof,
                        fold,
                        banks,
                        miss,
                    )?
                {
                    words.write(b, output, value);
                } else {
                    let paired = controls
                        .enabled(OptimizationPass::OrderedMapDots)
                        .then(|| {
                            super::numeric_map_dots::OpposingDot::derive(
                                &program.metadata().plan,
                                proof,
                                fold,
                            )
                        })
                        .flatten();
                    let complete = if let Some(dot) = paired {
                        // A rejected paired dot keeps the same checked fold
                        // and recovery inside the private phase.
                        let ordinary = b.create_block();
                        b.set_cold_block(ordinary);
                        let complete = b.create_block();
                        let carried = reflected_carry.as_ref().map(|(_, carry)| carry);
                        dot.emit(
                            b,
                            &words,
                            shadow,
                            &program.metadata().plan,
                            proof,
                            fold,
                            private,
                            admitted_ordinal,
                            carried,
                            ordinary,
                        )?;
                        b.ins().jump(complete, &[]);
                        b.switch_to_block(ordinary);
                        report.opposing_vector_folds.push(site);
                        Some(complete)
                    } else {
                        None
                    };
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
                        None,
                        miss,
                    )?;
                    if let Some(complete) = complete {
                        b.ins().jump(complete, &[]);
                        b.switch_to_block(complete);
                    }
                }
                b.ins().jump(target(fold.source.after), &[]);
                if shadow_phase.is_none() {
                    b.switch_to_block(miss);
                    let exported = native
                        .handoff(b, &words, site)?
                        .ok_or_else(|| backend("compact fold lost its source continuation"))?;
                    report
                        .boundary_spill_words
                        .push(("ordered-fold-miss", site, exported));
                }
                report
                    .ordered_folds
                    .push((site, fold.source.region.header, fold.source.maximum));
                let instructions = b.func.dfg.num_insts() - before;
                if shadow_phase.is_some() {
                    report.summary_instructions(instructions, proof, &[site])?;
                } else {
                    report.source_instructions(instructions)?;
                }
                continue;
            }
            Some(Operation::Map { replacement }) => {
                if let Some((stencil, bases, destination, state)) = &vector_stencil {
                    let pair = &stencil.pair;
                    if site == pair.consumer {
                        stencil.update(b, *bases, *destination, state)?;
                    }
                    b.ins().jump(target(replacement.source.after), &[]);
                    let sites = [pair.producer, pair.consumer];
                    let sites = if site == pair.consumer {
                        &sites[..]
                    } else {
                        &sites[..1]
                    };
                    report.summary_instructions(b.func.dfg.num_insts() - before, proof, sites)?;
                    report.direct_private_maps.push((
                        site,
                        replacement.target,
                        replacement.source.elements,
                        if pair.tiled {
                            "tiled-vector-pair"
                        } else {
                            "borrowed-vector-stencil"
                        },
                    ));
                    continue;
                }
                if let Some(phase) = shadow_phase {
                    super::numeric_phase_maps::guard_map_shape(
                        b,
                        &words,
                        &replacement.source,
                        bailout,
                    );
                    let magnitude = if validate_stencil_at_exit {
                        Some(b.ins().iconst(types::I8, 1))
                    } else {
                        rectangular_finite
                            .map(|budget| {
                                let current = budget.visit(b);
                                if persistent_group.is_some() {
                                    budget.admitted
                                } else {
                                    current
                                }
                            })
                            .or(bounded_fixed_maps)
                    };
                    if let Some(row) = row_prefixes.get(&site) {
                        let base = words.read(b, shadow + proof.view(row.array));
                        let pivot = words.read(b, row.pivot as usize);
                        super::numeric_phase_row_prefix::emit(b, row, base, pivot, bailout);
                        words.write(b, shadow + proof.view(row.array), base);
                        let initialized = b.ins().iconst(types::I64, 1);
                        words.write(b, shadow + proof.private_flag(row.array), initialized);
                        report.direct_private_maps.push((
                            site,
                            row.array,
                            replacement.source.elements,
                            "ordered-prefix-row",
                        ));
                        b.ins().jump(target(replacement.source.after), &[]);
                        report.summary_instructions(
                            b.func.dfg.num_insts() - before,
                            proof,
                            &[site],
                        )?;
                        continue;
                    }
                    let before = if let Some(VectorWindows::Stream {
                        pair,
                        returned,
                        split,
                    }) = &vector_windows
                        && (site == pair.producer || site == pair.consumer)
                    {
                        let selected = b.create_block();
                        let ordinary = b.create_block();
                        b.ins()
                            .brif(returned.admitted, selected, &[], ordinary, &[]);
                        b.switch_to_block(selected);
                        let kind = if site == pair.consumer {
                            let result = words.read(b, shadow + proof.view(pair.returned));
                            let temporary = words.read(b, shadow + proof.view(pair.temporary));
                            pair.emit(b, [result, temporary], returned, split.as_ref(), None)?;
                            if pair.split_lanes() {
                                "streamed-split-vector-pair"
                            } else {
                                "streamed-vector-pair"
                            }
                        } else {
                            "deferred-vector-map"
                        };
                        b.ins().jump(target(replacement.source.after), &[]);
                        let sites = [pair.producer, pair.consumer];
                        let sites = if site == pair.consumer {
                            &sites[..]
                        } else {
                            &sites[..1]
                        };
                        report.summary_instructions(
                            b.func.dfg.num_insts() - before,
                            proof,
                            sites,
                        )?;
                        report.direct_private_maps.push((
                            site,
                            replacement.target,
                            replacement.source.elements,
                            kind,
                        ));
                        b.switch_to_block(ordinary);
                        b.func.dfg.num_insts()
                    } else {
                        before
                    };
                    let forwarded_column = projection_column
                        .as_ref()
                        .filter(|column| site == column.divide || site == column.copy);
                    let projection = phase
                        .projection
                        .as_ref()
                        .filter(|group| group.sites.contains(&site) || forwarded_column.is_some());
                    let stencil_source =
                        stencil_seeds
                            .zip(stencil_inputs)
                            .map(|(seed, (_, _, current, owned))| {
                                let source = b.use_var(current);
                                if site == seed.consumer {
                                    b.def_var(current, owned);
                                }
                                (seed.returned, source)
                            });
                    let fixed = if phase.projection.is_none()
                        && controls.enabled(OptimizationPass::AffineMapCells)
                        && let Some(banks) = &private_bank_views
                    {
                        super::numeric_phase_maps::emit_fixed_windows(
                            b,
                            &words,
                            shadow,
                            proof,
                            replacement,
                            &program.metadata().plan,
                            banks,
                            magnitude,
                            exact_scales.as_ref(),
                            register_bank,
                            stencil_source,
                            row_bands.as_ref().map(|bands| (bands, site)),
                            phase.direct_only,
                            target(replacement.source.after),
                            bailout,
                        )?
                    } else {
                        None
                    };
                    if stencil_source.is_some() && fixed.is_none() {
                        return Err(backend("first-write stencil lost its fixed windows"));
                    }
                    if (persistent_group.is_some() || exact_scales.is_some())
                        && !matches!(
                            fixed,
                            Some(super::numeric_phase_maps::FixedWindowEmission::Exact)
                        )
                    {
                        return Err(backend("deferred group lost its fixed write partition"));
                    }
                    if let Some(fixed) = fixed {
                        use super::numeric_phase_maps::FixedWindowEmission;
                        let name = match fixed {
                            FixedWindowEmission::Guarded => "guarded-fixed-windows",
                            FixedWindowEmission::Exact if let Some(bands) = &row_bands => {
                                if bands.last(site) {
                                    "banded-fixed-windows"
                                } else {
                                    "deferred-fixed-windows"
                                }
                            }
                            FixedWindowEmission::Exact => "fixed-windows",
                        };
                        report.direct_private_maps.push((
                            site,
                            replacement.target,
                            replacement.source.elements,
                            name,
                        ));
                        if matches!(fixed, FixedWindowEmission::Exact) {
                            let current = [site];
                            let sites = row_bands
                                .as_ref()
                                .filter(|bands| bands.last(site))
                                .map_or(&current[..], |bands| &bands.sites[..]);
                            report.summary_instructions(
                                b.func.dfg.num_insts() - before,
                                proof,
                                sites,
                            )?;
                            continue;
                        }
                    }
                    if let Some(group) = projection {
                        if site == group.last {
                            if let Some((_, updated)) = deferred_projection {
                                let group =
                                    paired_projection.as_ref().expect("deferred pair proof");
                                let pivot = words.read(b, group.pivot as usize);
                                let active = b.ins().icmp_imm(
                                    IntCC::UnsignedLessThan,
                                    pivot,
                                    group.columns as i64,
                                );
                                let earlier = b.use_var(updated);
                                let any = b.ins().bor(earlier, active);
                                b.def_var(updated, any);
                            }
                            if let Some(column) = &projection_column {
                                column.emit(
                                    b,
                                    &words,
                                    shadow,
                                    proof,
                                    bailout,
                                    complete_columns.is_some(),
                                    column_inputs.as_ref().map(|(_, values)| values.as_slice()),
                                );
                            } else {
                                super::numeric_phase_maps::emit_projection_consumers(
                                    b,
                                    &words,
                                    shadow,
                                    proof,
                                    group,
                                    None,
                                    deferred_projection.is_some(),
                                    bailout,
                                )?;
                            }
                        } else if let Some(column) = forwarded_column {
                            let placement = if site == column.divide {
                                "register-column-division"
                            } else {
                                "register-column-copy"
                            };
                            report.direct_private_maps.push((
                                site,
                                replacement.target,
                                replacement.source.elements,
                                placement,
                            ));
                        }
                    } else if alternating.is_some_and(|(array, _, _)| array == replacement.target) {
                        super::numeric_phase_maps::emit_alternating(
                            b,
                            &words,
                            shadow,
                            proof,
                            replacement,
                            &program.metadata().plan,
                            [
                                controls.enabled(OptimizationPass::TypedMapFolds),
                                controls.enabled(OptimizationPass::OrderedMapDots),
                                controls.enabled(OptimizationPass::AffineMapCells),
                            ],
                            private_bank_views.as_ref(),
                            bailout,
                        )?;
                        report.direct_private_maps.push((
                            site,
                            replacement.target,
                            replacement.source.elements,
                            "alternating",
                        ));
                    } else if let Some(banks) = &private_bank_views
                        && let Some(placement) = super::numeric_phase_maps::emit_private_bank(
                            b,
                            &words,
                            shadow,
                            proof,
                            replacement,
                            &program.metadata().plan,
                            controls.enabled(OptimizationPass::MaskedMatrixMaps),
                            controls.enabled(OptimizationPass::CompoundMatrixMasks),
                            controls.enabled(OptimizationPass::TypedMapFolds),
                            controls.enabled(OptimizationPass::OrderedMapDots),
                            controls.enabled(OptimizationPass::AffineMapCells),
                            banks,
                            bailout,
                        )?
                    {
                        report.direct_private_maps.push((
                            site,
                            replacement.target,
                            replacement.source.elements,
                            placement.name(),
                        ));
                    } else if phase.direct_only {
                        // Never allocate an unbudgeted spare if a direct writer was lost.
                        b.ins().jump(bailout, &[]);
                        continue;
                    } else {
                        super::numeric_phase_maps::emit(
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
                            false,
                            None,
                            bailout,
                            None,
                            |b, selected, partial, width, bytes| {
                                if let Some(storage) = native.storage {
                                    let calls = storage.masked_publication(
                                        b, site, selected, partial, width, bytes,
                                    );
                                    report.store_observers.extend(calls.into_iter().flatten());
                                }
                            },
                        )?;
                    }
                    b.ins().jump(target(replacement.source.after), &[]);
                    let group_sites = projection.filter(|group| group.last == site).map(|group| {
                        let mut sites = group.sites.clone();
                        if let Some(column) = &projection_column {
                            sites.extend([column.divide, column.copy]);
                        }
                        sites
                    });
                    report.summary_instructions(
                        b.func.dfg.num_insts() - before,
                        proof,
                        group_sites.as_deref().unwrap_or(&[site]),
                    )?;
                    continue;
                }
                let map = reflected
                    .filter(|m| m.post.map_site == site && m.post.array == replacement.target)
                    .ok_or_else(|| backend("compact source map lacks a paired exclusive bank"))?;
                let base = words.read(b, shadow + proof.view(replacement.target));
                let miss = b.create_block();
                b.set_cold_block(miss);
                boundaries.insert(miss);
                let next_dot = reflected_carry
                    .as_ref()
                    .map(|(prefix, carry)| prefix.update(b, &words, shadow, proof, carry));
                super::numeric_paired_maps::emit_private(
                    b,
                    &words,
                    &map.recipe,
                    base,
                    map.post.elements,
                    continuation.is_some_and(|bounds| bounds.map_bounded),
                    miss,
                    next_dot,
                    |b, cells| {
                        if let Some(call) = native
                            .storage
                            .and_then(|storage| storage.map_stores(b, site, cells))
                        {
                            report.store_observers.insert(call);
                        }
                    },
                )?;
                b.ins().jump(target(replacement.source.after), &[]);
                b.switch_to_block(miss);
                let exported = native
                    .handoff(b, &words, site)?
                    .ok_or_else(|| backend("compact paired map lost its source continuation"))?;
                report
                    .boundary_spill_words
                    .push(("reflected-map-miss", site, exported));
                report.reflected_maps.push((
                    site,
                    replacement.source.region.header,
                    map.post.elements,
                ));
                report.source_instructions(b.func.dfg.num_insts() - before)?;
                continue;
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
                let length = words.read(b, shadow + proof.view(*array) + 1);
                words.write(b, *output as usize, length);
                report.length_sites.push(site);
            }
            Some(Operation::Append { array, incoming }) => {
                let view = shadow + proof.view(*array);
                let length = words.read(b, view + 1);
                let incoming = words.read(b, *incoming as usize);
                let store = b.create_block();
                let materialize = b.create_block();
                let done = b.create_block();
                b.set_cold_block(materialize);
                boundaries.insert(materialize);

                native.capacity(b, &words, proof, *array, 1, fail, &mut boundaries)?;
                b.ins().jump(store, &[]);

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
                let store = b.ins().store(MemFlags::new(), value, address, 0);
                // Bind the scalar path immediately after the capacity check.
                // The optional grouped writer has its own selected stores.
                if let Some(sites) = production
                    && let Some(access) = PhaseAccessAnchor::record(
                        sites, site, code.blocks()[site].action(), store, width, address, Some(value), None,
                    )?
                {
                    report.production_accesses.push(access);
                }
                let length = b.ins().iadd_imm(length, 1);
                words.write(b, view + 1, length);
                words.write(b, view + 3, length);
                b.ins().jump(done, &[]);
                b.switch_to_block(done);
                report.typed_stores.push((site, width));
                report.append_sites.push((site, width));
                report.first_change_boundaries.push(site);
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
                native.reject(b, super::numeric_minimal::BOUNDS, fail);
                let spilled = 0;
                report.bounds_error_spill_words.push((site, spilled));
                b.switch_to_block(checked);
                // A zero-count append is the existing same-schema identity.
                // It neither confines an owner nor initializes spare cells.
                b.ins().brif(count, changed, &[], done, &[]);
                b.switch_to_block(changed);
                let incoming = words.read(b, *incoming as usize);

                native.capacity(b, &words, proof, *array, 8, fail, &mut boundaries)?;
                b.ins().jump(store, &[]);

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
                let (address, ty) = super::numeric_words::cell_address(
                    b, row, column, rows, columns, width, base, bad,
                )?;
                match operation {
                    Operation::CellRead { output, .. } => {
                        let value = super::numeric_words::load_unsigned_word(
                            b,
                            ty,
                            MemFlags::new(),
                            address,
                            0,
                        );
                        words.write(b, *output as usize, value);
                        report.typed_loads.push((site, width));
                    }
                    Operation::CellWrite { incoming, .. } => {
                        let incoming = words.read(b, *incoming as usize);
                        super::numeric_words::guard_scalar_store(b, code, site, incoming, fail)?;
                        let value = if width < 8 {
                            b.ins().ireduce(ty, incoming)
                        } else {
                            incoming
                        };
                        // This private compact contract already owns the view;
                        // it grants neither a linear index nor speculative CSE.
                        b.ins().store(MemFlags::new(), value, address, 0);
                        report.typed_stores.push((site, width));
                        report.private_write_sites.push((site, *array, width));
                        report.first_change_boundaries.push(site);
                    }
                    _ => unreachable!("selected cell access"),
                }
                b.ins().jump(after, &[]);
                b.switch_to_block(bad);
                native.reject(b, super::numeric_minimal::BOUNDS, fail);
                report.bounds_error_spill_words.push((site, 0));
                b.switch_to_block(after);
            }
            Some(
                operation @ (Operation::Read { array, index, .. }
                | Operation::Write { array, index, .. }),
            ) => {
                let view = shadow + proof.view(*array);
                let index = words.read(b, *index as usize);
                let length = words.read(b, view + 1);
                let ordinal = b.ins().iadd_imm(index, -1);
                if let Operation::Read { array, index, .. } = operation
                    && (continuation.is_some_and(|bounds| bounds.bounded_reads.contains(&site))
                        || traversal.read(site, *array, *index)
                        || (compiler_inputs
                            .var_os("MECH_PHASE_ASSERTION_FLOORS")
                            .is_some()
                            && report.phase_entry_bounds.iter().any(|&(at, minimum)| {
                                at == *array && phase_indices.proves(*index, minimum)
                            })))
                {
                    report
                        .proven_scalar_read_guards
                        .push((site, *array, *index));
                } else if let Operation::Write { array, index, .. } = operation
                    && compiler_inputs
                        .var_os("MECH_TRAVERSAL_WRITE_BOUNDS")
                        .is_some()
                    && (traversal.write(site, *array, *index)
                        || (compiler_inputs
                            .var_os("MECH_PHASE_ASSERTION_FLOORS")
                            .is_some()
                            && report.phase_entry_bounds.iter().any(|&(at, minimum)| {
                                at == *array && phase_indices.proves(*index, minimum)
                            })))
                {
                    report
                        .proven_scalar_write_guards
                        .push((site, *array, *index));
                } else {
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, ordinal, length);
                    let good = b.create_block();
                    let bad = b.create_block();
                    b.set_cold_block(bad);
                    boundaries.insert(bad);
                    b.ins().brif(valid, good, &[], bad, &[]);
                    b.switch_to_block(bad);
                    // Preserve the exact original source-failure path whenever
                    // no current selected-view proof justifies this read.
                    native.reject(b, super::numeric_minimal::BOUNDS, fail);
                    let spilled = 0;
                    report.bounds_error_spill_words.push((site, spilled));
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
                let vector_entry = vectors
                    .is_some_and(|contract| contract.arrays().any(|candidate| candidate == *array));
                let (physical, division) = if vector_entry {
                    // The opaque contract is constructed only by the caller
                    // that guards this exact current view. It holds throughout
                    // child reductions; append guards require one row and the
                    // existing capacity path refreshes every backing pointer.
                    (ordinal, None)
                } else {
                    super::numeric_words::linear_ordinal_with_division(
                        b, ordinal, rows, columns, template.inputs()[0].body(),
                    )
                };
                let (address, ty) = super::numeric_words::element_address(b, physical, width, |b| {
                    words.read(b, view)
                })?;
                match operation {
                    Operation::Read { output, .. } => {
                        // The original current-view bounds check and address
                        // validation above remain before any value substitution.
                        let reused = traversal.reused_read(site).and_then(|snapshot| {
                            read_snapshots
                                .get(&(version.map(|v| v.header), snapshot))
                                .copied()
                                .map(|value| (snapshot, value))
                        });
                        let value = if let Some((snapshot, value)) = reused {
                            report
                                .reused_scalar_reads
                                .push((site, snapshot.site, snapshot.word));
                            value
                        } else {
                            let value = super::numeric_words::load_unsigned_word(
                                b,
                                ty,
                                MemFlags::new(),
                                address,
                                0,
                            );
                            if width == 1
                                && vector_entry
                                && compiler_inputs
                                    .var_os("MECH_REUSE_COMPARED_BYTES")
                                    .is_some_and(|mode| mode == "proved")
                                && let Some(read) =
                                    super::cfg_cleanup::compared_bytes::BoundedRead::new(
                                        b.func, value, *array,
                                    )
                            {
                                // The original current logical bounds or its
                                // existing window proof precedes this load.
                                report.bounded_byte_reads.push(read);
                            }
                            if let Some(sites) = production
                                && let ValueDef::Result(load, 0) = b.func.dfg.value_def(value)
                                && let Some(access) = PhaseAccessAnchor::record(sites, site, code.blocks()[site].action(), load, width, address, None, division)?
                            {
                                report.production_accesses.push(access);
                            }
                            report.typed_loads.push((site, width));
                            value
                        };
                        words.write(b, *output as usize, value);

                        for snapshot in
                            traversal.snapshots_at(site).into_iter().filter(|snapshot| {
                                !pack_snapshot_sites.contains(&snapshot.site)
                                    && !row_run_words.contains(&snapshot.word)
                            })
                        {
                            read_snapshots.insert((version.map(|v| v.header), snapshot), value);
                        }
                    }
                    Operation::Write {
                        array,
                        index: selector,
                        incoming,
                    } => {
                        let always_changed =
                            traversal.changes(site, *array, *selector, *incoming, width);
                        if always_changed {
                            report
                                .proven_changed_writes
                                .push((site, *array, *selector, *incoming, width));
                        }
                        let incoming = words.read(b, *incoming as usize);
                        super::numeric_words::guard_scalar_store(b, code, site, incoming, fail)?;
                        let done = b.create_block();
                        let store = b.create_block();

                        // The existing compact/private entry admits writable
                        // cells. Equality has no ownership or publication
                        // consequence once this exact view is exclusive.
                        b.ins().jump(store, &[]);

                        b.switch_to_block(store);
                        let narrowed = if width < 8 {
                            b.ins().ireduce(ty, incoming)
                        } else {
                            incoming
                        };
                        let store = b.ins().store(MemFlags::new(), narrowed, address, 0);
                        if let Some(sites) = production
                            && let Some(access) = PhaseAccessAnchor::record(sites, site, code.blocks()[site].action(), store, width, address, Some(narrowed), division)?
                        {
                            report.production_accesses.push(access);
                        }
                        if collect_fixed_writes && !proof.arrays[*array].appends {
                            report.fixed_view_writes.push(
                                super::cfg_cleanup::future_store::Write {
                                    store,
                                    array: *array,
                                    site,
                                    width,
                                },
                            );
                        }
                        b.ins().jump(done, &[]);
                        b.switch_to_block(done);
                        report.private_write_sites.push((site, *array, width));
                        report.typed_stores.push((site, width));
                        report.first_change_boundaries.push(site);
                    }
                    _ => unreachable!("selected numeric access"),
                }
            }
            None => match code.blocks()[site].action() {
                Action::Scalar(Scalar::None) => {}
                Action::Scalar(Scalar::Copy { source, output }) => {
                    let word = source.get() as usize;
                    let reused = traversal.reused_operand(site, word).and_then(|from| {
                        read_snapshots
                            .get(&(version.map(|v| v.header), from))
                            .copied()
                            .map(|value| (from, value))
                    });
                    let value = if let Some((from, value)) = reused {
                        report
                            .reused_scalar_operands
                            .push((site, word, from.site, from.word));
                        value
                    } else {
                        words.read(b, word)
                    };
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
                        .map(|v| {
                            let word = v.get() as usize;
                            let reused = traversal.reused_operand(site, word).and_then(|from| {
                                read_snapshots
                                    .get(&(version.map(|v| v.header), from))
                                    .copied()
                                    .map(|value| (from, value))
                            });
                            if let Some((from, value)) = reused {
                                report
                                    .reused_scalar_operands
                                    .push((site, word, from.site, from.word));
                                value
                            } else {
                                words.read(b, word)
                            }
                        })
                        .collect::<Vec<_>>();
                    let value = if let Some(&known) = traversal.predicates.get(&site) {
                        b.ins().iconst(types::I64, i64::from(known))
                    } else if continuation
                        .is_some_and(|bounds| bounds.bounded_increments.contains(&site))
                        || (version.is_some_and(|v| !v.captures.is_empty())
                            && traversal.arithmetic(site, *op, operands))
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
                    if *op == Op::F64Div && reflected.is_some_and(|map| {
                        map.recipe.active.values.iter().chain(&map.recipe.endpoint.values)
                            .any(|cell| matches!(cell, CellValue::Capture(id) if *id == output.get()))
                    }) {
                        super::readonly_numeric::preserve_captured_division(b, value);
                    }
                    words.write(b, output.get() as usize, value);
                    report.scalar_operations += 1;
                }
                _ => return Err(backend("numeric proof contains unsupported action")),
            },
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
            let mut selected = Ok(());
            if let Some(completed) = window.gate(
                controls.inputs(),
                b,
                &words,
                shadow,
                proof,
                traversal,
                region.words,
                target(window.header as u32),
                false,
                carry_item,
                countdown,
                |function, first, tail_loop| {
                    if let Some(sites) = production {
                        selected = record_ordered_reduction(
                            function, sites, window.header, first, tail_loop, &mut report,
                        );
                    }
                },
            ) {
                report.reduction_completions.push(completed);
            }
            selected?;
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
                    .or_else(|| continuation.and_then(|proof| proof.successors.get(&site)))
                    .map_or(code.blocks()[site].terminator(), |&next| {
                        mech_engine::native_artifact::NativeIterationTerminator::Scalar(
                            mech_engine::native_artifact::NativeMatchTerminator::Jump(next),
                        )
                    }),
                fail,
                target,
            );
            if let Some(&(source, header)) = source_latches.get(&site) {
                let latch = b.current_block().and_then(|block| b.func.layout.last_inst(block))
                    .ok_or_else(|| backend("outlined source latch has no selected control edge"))?;
                report.loop_anchors.push(LoopAnchor { source, header: target(header), latch, segment: false, fixed_visits: None });
            }
        }
        b.switch_to_block(fail);
        let status = b.block_params(fail)[0];
        if shared_failure {
            // Only the cold failure edge carries the site. The existing
            // terminal block publishes the same origin after this branch.
            let origin = native.failure_origin(b, site);
            b.ins().jump(failed, &[status.into(), origin.into()]);
        } else {
            native.origin(b, site)?;
            b.ins().jump(failed, &[status.into()]);
        }
        report.source_instructions(b.func.dfg.num_insts() - before)?;
    }
    if let (Some(path), Some(records)) = (source_map_path, source_map_records) {
        let source_blocks = blocks
            .iter()
            .map(|(&source_site, &block)| (source_site, block.as_u32()))
            .collect::<Vec<_>>();
        let map = serde_json::json!({
            "header": site,
            "source_sites": &proof.sites,
            "source_blocks": source_blocks,
            "emitted_sites": records,
            "scope": "Pre-optimization source sites and CLIF blocks. Packed, removed and merged sites are not independent machine observations.",
        });
        std::fs::write(path, serde_json::to_vec_pretty(&map).map_err(backend)?).map_err(backend)?;
    }
    let boundary = b.func.dfg.num_insts();
    b.switch_to_block(bailout);

    native.origin(b, site)?;
    native.reject(b, super::numeric_minimal::UNSUPPORTED, error);

    b.switch_to_block(exit);

    if let Some(shadow) = shadow_phase {
        if shadow.direct_result.is_some() {
            if let Some((stencil, [seed, _], destination, state)) = &vector_stencil {
                stencil.publish(b, *seed, *destination, state)?;
            }
            if let Some(VectorWindows::Stream { returned, .. }) = vector_windows.as_ref() {
                returned.publish(b);
            }
            if let Some((array, owned, bytes)) = alternating {
                let current = words.read(b, native.shadow + proof.view(array));
                super::numeric_phase_maps::settle_alternating(b, current, owned, bytes)?;
            }
            if let Some((seed, (_, _, current, owned))) = stencil_seeds.zip(stencil_inputs) {
                let current = b.use_var(current);
                let elements = proof
                    .map_banks
                    .iter()
                    .find(|bank| bank.array == seed.returned)
                    .expect("admitted stencil result")
                    .elements;
                // With no written sweep, the original seed is still the
                // current value. Complete its owned image before publishing.
                super::numeric_phase_maps::settle_alternating(
                    b,
                    current,
                    owned,
                    (elements * 8) as u32,
                )?;
                if seed.validate_at_exit {
                    let finite =
                        super::numeric_phase_magnitude::admit_finite_result(b, owned, elements);
                    let ready = b.create_block();
                    b.ins().brif(finite, ready, &[], bailout, &[]);
                    b.switch_to_block(ready);
                }
            }
            if let Some((returned, elements)) = initialized_scan {
                let owned = words.read(b, native.shadow + proof.view(returned));
                let finite =
                    super::numeric_phase_magnitude::admit_finite_result(b, owned, elements);
                let ready = b.create_block();
                b.ins().brif(finite, ready, &[], bailout, &[]);
                b.switch_to_block(ready);
            }
            native
                .handoff(b, &words, shadow.terminal)?
                .ok_or_else(|| backend("staged array result lacks a terminal export"))?;
        } else {
            b.ins().jump(bailout, &[]);
        }
    } else {
        native.finish(b, &words, proof)?;
        b.ins().jump(done, &[]);
    }
    b.switch_to_block(failed);
    let status = b.block_params(failed)[0];
    if shared_failure {
        let origin = b.block_params(failed)[1];
        native.store_failure_origin(b, origin);
    }
    // The common error arm settles/finalizes and terminates; it cannot resume
    // ordinary source code. Preserve exactly its existing abort consumers.
    let count = 0;
    report
        .boundary_spill_words
        .push(("failure", region.tail.header() as usize, count));
    if persistent_group.is_some() {
        // A later scalar failure must not hide an earlier failed map.
        // Discard the group and recover the first failure in source order.
        b.ins().jump(bailout, &[]);
    } else {
        b.ins().jump(error, &[status.into()]);
    }
    report.fixed_template_instructions =
        setup_work + publication_work + b.func.dfg.num_insts() - boundary;
    // Inspect the actual emitted graph, stopping at the admitted cold/exit
    // boundaries. This is a structural check, not a fabricated runtime counter.
    let cfg = cranelift_codegen::flowgraph::ControlFlowGraph::with_function(b.func);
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
            .filter(|inst| {
                b.func.dfg.insts[*inst].opcode().is_call() && !report.store_observers.contains(inst)
            })
            .count();
        pending.extend(cfg.succ_iter(block));
    }
    if report.successful_backedge_helpers != 0 {
        return Err(backend("numeric funded body contains a general call"));
    }
    Ok(report)
}

/// A loan is obtained by the caller with its original geometry and a
/// copied seed. Direct writes are legal only if every selected map proves
/// its own read dependencies. All guards precede publication, so a miss
/// can discard every staged owner and restart from the unchanged source.
pub(in crate::native_artifact) fn direct_bank_plan(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    proof: &Proof,
    controls: &CompilationControls,
    projection: Option<&crate::native_artifact::program::prepare::numeric_phase::projection_consumers::ReductionGroup>,
) -> bool {
    use crate::native_artifact::program::prepare::numeric_maps::dots::RowPrefix;
    use OptimizationPass::*;
    if !controls.enabled(TransactionalBankViews) {
        return false;
    }
    let banks = super::numeric_phase_reductions::BankViews::derive(proof, None);
    proof.actions.iter().all(|(site, op)| {
        let Operation::Map { replacement: map } = op else {
            return true;
        };
        // A consumed reduction writes into previously staged carriers. Its
        // source lifetime and all consumers are proved as one unit. The
        // emitted group checks each live span and separation before stores.
        if projection.is_some_and(|group| group.sites.contains(site)) {
            return controls.enabled(OrderedMapDots) && controls.enabled(MaskedMatrixMaps);
        }
        let source = &map.source;
        if map.arrays.len() != source.region.matrices.len()
            || !map
                .arrays
                .iter()
                .zip(&source.region.matrices)
                .all(|(&root, child)| {
                    banks.proved_geometry(plan, proof, root, child).is_some()
                        || (source.region.rectangle.is_some()
                            && super::numeric_phase_reductions::AdmittedView::capture_geometry(
                                plan,
                                &proof.arrays[root],
                                child,
                                true,
                            )
                            .is_some())
                })
        {
            return false;
        }
        let private = || {
            super::numeric_phase_maps::private_write(
                plan,
                proof,
                map,
                controls.enabled(MaskedMatrixMaps),
                controls.enabled(CompoundMatrixMasks),
                controls.enabled(AffineMapCells),
            )
            .is_some()
        };
        // A fused group owns its source sites. Independent maps in the
        // same phase use the general private writer, never a grid schedule.
        if projection.is_some() {
            return private();
        }
        (cfg!(target_arch = "aarch64")
            && controls.enabled(OrderedMapDots)
            && controls.enabled(MaskedMatrixMaps)
            && controls.enabled(CompoundMatrixMasks)
            && RowPrefix::derive(plan, proof, map).is_some())
            || (controls.enabled(AffineMapCells)
                && super::numeric_phase_maps::fixed_grid(plan, map).is_some())
            || private()
    })
}


/// Preserve the checked ordered reduction's emitted loop and memory identities.
/// The scalar continuation and its vector prefixes all spend the same
/// certified reduction visits. The ordinary fallback retains its own
/// original latches and memory effects.
fn record_ordered_reduction(
    f: &cranelift_codegen::ir::Function,
    sites: &LoopSites,
    header: usize,
    first: usize,
    tail_loop: Block,
    report: &mut Report,
) -> Result<(), NativeCompileError> {
    let source = sites.production_scope_at(header)
        .ok_or_else(|| backend("ordered reduction lacks its certified source loop"))?;
    let parent = sites.production_parent(source)
        .ok_or_else(|| backend("ordered reduction lacks its source activation"))?;
    let site = u32::try_from(header).map_err(backend)?;
    let issued = |inst: cranelift_codegen::ir::Inst| inst.as_u32() as usize >= first;
    let blocks = f.layout.blocks().filter(|&block| {
        f.layout.last_inst(block).is_some_and(issued)
    }).enumerate().map(|(ordinal, block)| (block, ordinal)).collect::<BTreeMap<_, _>>();
    let has_tail_loop = blocks.contains_key(&tail_loop)
        && f.block_successors(tail_loop).any(|target| target == tail_loop);
    let mut lane = 0;
    for block in f.layout.blocks().filter(|block| blocks.contains_key(block)) {
        if let Some(latch) = f.layout.last_inst(block) {
            for header in f.block_successors(block).filter(|header| {
                blocks.get(header).is_some_and(|&position| position <= blocks[&block])
                    && reduction_reaches(f, &blocks, *header, block)
            }) {
                report.loop_anchors.push(LoopAnchor {
                    source, header, latch, segment: header != tail_loop && has_tail_loop, fixed_visits: None,
                });
            }
        }
        for read in f.layout.block_insts(block).filter(|&inst| {
            issued(inst) && f.dfg.insts[inst].opcode().can_load()
        }) {
            let access = PhaseAccessAnchor::grouped(f, site, Some(source), lane, read)?;
            report.production_accesses.push(access.with_group_parent(parent));
            lane += 1;
        }
    }
    Ok(())
}

/// Backward layout order also occurs at acyclic joins in the freshly emitted
/// reduction. Record only edges with an actual return path in this region.
fn reduction_reaches(
    f: &cranelift_codegen::ir::Function,
    blocks: &BTreeMap<Block, usize>,
    from: Block,
    to: Block,
) -> bool {
    let mut pending = vec![from];
    let mut seen = BTreeSet::new();
    while let Some(block) = pending.pop() {
        if block == to {
            return true;
        }
        if seen.insert(block) {
            pending.extend(f.block_successors(block).filter(|next| blocks.contains_key(next)));
        }
    }
    false
}
