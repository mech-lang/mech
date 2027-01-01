//! One speculative tagged recurrence over fresh result banks. Ordinary source
//! state remains live throughout the call and is unchanged on every miss.
use super::*;
use crate::native_artifact::program::prepare::{
    numeric_phase::projection_consumers::ReductionGroup, numeric_plan::ExitKind,
    readonly_numeric::ResultRecipe,
};
use cranelift_codegen::ir::{StackSlotData, StackSlotKind};
use cranelift_frontend::Variable;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeProgramArtifactPlan as Plan,
};

// Limit additional space in the caller independently of the phase frame.
const MAX_CALLER_STACK_BYTES: u64 = 1024;
pub(super) const PHASE_FRAME_BUDGET: u32 = 32 * 1024;

#[derive(Clone, Copy)]
pub(in crate::native_artifact) struct Bank {
    pub array: usize,
    pub elements: u64,
    pub shape: [u64; 2],
    pub local_offset: Option<u32>,
    origin: usize,
}

#[derive(serde::Serialize)]
pub(super) struct ProjectionSeed {
    pub residual: usize,
    pub orthogonal: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper: Option<usize>,
    pub complete: Option<(usize, usize, u64)>,
    pub validates_residual: bool,
}

pub(in crate::native_artifact) struct ShadowPhase {
    pub terminal: usize,
    pub direct_result: Option<usize>,
    pub banks: Vec<Bank>,
    pub local_bytes: u32,
    /// When the worst-case scratch envelope cannot stay on the stack,
    /// every map must have a proved write into an existing private bank.
    pub direct_only: bool,
    pub projection: Option<ReductionGroup>,
    pub deferred_projection: Option<Bank>,
    collections: BTreeSet<u32>,
}

impl ShadowPhase {
    pub(super) fn derive(
        plan: &Plan,
        proof: &Proof,
        exit: usize,
        controls: &CompilationControls,
        mut record: impl FnMut(&'static str, &'static str, u32, u32),
    ) -> Option<Self> {
        let phase = proof.phase.as_ref()?;
        if proof.tagged.as_ref()?.prefix.is_none()
            || phase.loops.len() != 1
            || !phase.cold.is_empty()
            || !proof.prepaid_sites.is_empty()
            || !proof.scalar_captures.is_empty()
            || proof.map_banks.is_empty()
        {
            return None;
        }
        let mut terminals = proof
            .actions
            .iter()
            .filter_map(|(site, action)| matches!(action, Operation::Fallback).then_some(*site));
        let fallback = terminals.next();
        if terminals.next().is_some() {
            return None;
        }
        let direct_result = proof.result.direct_array();
        let (terminal, returned_roots) = if let Some(array) = direct_result {
            if fallback.is_some() {
                return None;
            }
            (exit, BTreeSet::from([array]))
        } else {
            if !matches!(proof.result, ResultRecipe::Unreachable) {
                return None;
            }
            let terminal = fallback?;
            let mut exits = proof.exits.iter().filter(|exit| exit.to == terminal);
            let returned = exits.next()?;
            if exits.next().is_some()
                || returned.retire_carrier
                || !returned.frames.is_empty()
                || returned.kind != ExitKind::Unsupported
            {
                return None;
            }
            (
                terminal,
                returned.aliases.iter().map(|&(_, root)| root).collect(),
            )
        };
        let carried: BTreeSet<_> = proof
            .arrays
            .iter()
            .enumerate()
            .filter_map(|(at, array)| {
                matches!(array.storage, ArrayStorage::TaggedCarrier { .. }).then_some(at)
            })
            .collect();
        // A direct result can discard unreturned staged owners. Composite
        // publication carries every owner, and no local shadow can escape.
        if returned_roots.is_empty()
            || !returned_roots.is_subset(&carried)
            || (direct_result.is_none() && carried != returned_roots)
        {
            record(
                "unsupported",
                "result is not a closed permutation of carrier loans",
                0,
                0,
            );
            return None;
        }

        let summaries: BTreeSet<_> = phase.summaries.iter().map(|summary| summary.site).collect();
        if !proof.exits.iter().all(|exit| {
            exit.kind == ExitKind::Unsupported
                && (fallback == Some(exit.to) || summaries.contains(&exit.to))
        }) {
            return None;
        }

        let mut maps = BTreeMap::new();
        let mut skipped = BTreeSet::new();
        for (site, action) in &proof.actions {
            match action {
                Operation::Map { replacement } if summaries.contains(site) => {
                    let map = &replacement.source;
                    let bank = proof
                        .map_banks
                        .iter()
                        .find(|bank| bank.array == replacement.target)?;
                    if matches!(
                        proof.arrays.get(replacement.target)?.storage,
                        ArrayStorage::PhaseLocal { .. }
                    ) && replacement.arrays.contains(&replacement.target)
                    {
                        record(
                            "invalid",
                            "unseeded local storage would read its own prior value",
                            0,
                            0,
                        );
                        return None;
                    }
                    if map.elements != bank.elements
                        || map.extents != bank.extents
                        || plan.values().get(map.region.result as usize)?.scalar_kind()
                            != Some(mech_engine::native_artifact::NativeScalarKind::F64)
                        || map.region.output_width != 8
                        || maps.insert(replacement.target, *site).is_some()
                    {
                        return None;
                    }
                    skipped.extend(map.source_sites());
                }
                Operation::Reduce { fold } if summaries.contains(site) => {
                    skipped.extend(fold.source.source_sites());
                }
                Operation::Write { array, .. } | Operation::CellWrite { array, .. }
                    if proof.map_banks.iter().any(|bank| bank.array == *array)
                        && matches!(
                            proof.arrays[*array].storage,
                            ArrayStorage::TaggedCarrier { .. }
                        ) => {}
                Operation::Fallback
                | Operation::Frame
                | Operation::Aggregate
                | Operation::ArrayCopy
                | Operation::Length { .. }
                | Operation::Read { .. }
                | Operation::CellRead { .. } => {}
                _ => return None,
            }
        }
        let mut collections = BTreeSet::new();
        for &site in &skipped {
            match plan.blocks().get(site as usize)?.action() {
                Action::CollectionBegin { collection }
                | Action::CollectionFinish { collection } => {
                    let definition = plan.collections().get(*collection as usize)?;
                    if ![definition.begin(), definition.finish()]
                        .iter()
                        .all(|s| skipped.contains(s))
                    {
                        return None;
                    }
                    collections.insert(*collection);
                }
                _ => {}
            }
        }
        let mut total = 0u32;
        let mut local_bytes = 0u32;
        let mut banks = Vec::new();
        for (array, definition) in proof.arrays.iter().enumerate() {
            if !definition.writable
                && !definition.appends
                && matches!(definition.storage, ArrayStorage::Capture { .. })
            {
                // Immutable captures keep their existing checked views. The
                // transaction only stages arrays written by its maps.
                if proof.map_bank(array).is_some() {
                    return None;
                }
                continue;
            }
            let bank = proof.map_banks.iter().find(|bank| bank.array == array)?;
            let [rows, columns] = bank.extents;
            let bytes = u32::try_from(rows.checked_mul(columns)?.checked_mul(8)?).ok()?;
            if !definition.writable
                || definition.appends
                || definition.width != 8
                || bytes == 0
                || rows * columns != bank.elements
            {
                return None;
            }
            let local_offset = match definition.storage {
                ArrayStorage::PhaseLocal { extents, .. } if extents == bank.extents => {
                    let at = local_bytes;
                    local_bytes = local_bytes.checked_add(bytes)?;
                    Some(at)
                }
                ArrayStorage::TaggedCarrier { .. } => None,
                _ => return None,
            };
            total = total.checked_add(bytes)?;
            banks.push(Bank {
                array,
                elements: bank.elements,
                shape: bank.extents,
                local_offset,
                origin: *maps.get(&array)?,
            });
        }
        if banks.len() != proof.map_banks.len() {
            return None;
        }
        // Carriers already have exclusive, initialized, runtime-owned loans
        // staged below. Their capacity is unrelated to the frame size. Keep
        // locals and scratch bounded, and never synthesize a large spare slot.
        let direct_only = total > PHASE_FRAME_BUDGET;
        if local_bytes > PHASE_FRAME_BUDGET {
            record("resource", "phase-local stack capacity", total, local_bytes);
            return None;
        }
        let projection = (!proof.staged_map_requirements())
            .then(|| ReductionGroup::derive(plan, proof))
            .flatten();
        if direct_only
            && !numeric_compact::direct_bank_plan(plan, proof, controls, projection.as_ref())
        {
            record(
                "unproved",
                "direct writes required beyond scratch capacity",
                total,
                local_bytes,
            );
            return None;
        }
        record(
            "admitted",
            if direct_only {
                "exclusive staged carriers without a spare"
            } else {
                "staged carriers and bounded scratch"
            },
            total,
            local_bytes,
        );
        // Defer finite checks only when a failing value necessarily
        // propagates to the terminal scan. Direct exits have no such scan.
        let deferred_projection = projection.as_ref().and_then(|group| {
            let pair = group.paired(proof)?;
            if direct_result.is_some() {
                return None;
            }
            banks
                .iter()
                .find(|b| b.array == pair.data && b.local_offset.is_none())
                .copied()
        });
        Some(Self {
            terminal,
            direct_result,
            banks,
            local_bytes,
            direct_only,
            projection,
            deferred_projection,
            collections,
        })
    }

    pub(super) fn guard<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        storage: &Arrays,
        collections: &super::super::collections::Collections,
        arrays: &[(usize, bool)],
        replayed: Variable,
        fallback: Block,
    ) -> Result<(), NativeCompileError> {
        let tried = b.use_var(replayed);
        let untried = b.ins().icmp_imm(IntCC::Equal, tried, 0);
        require(b, untried, fallback);
        self.guard_automatic(module, b, storage, fallback)?;
        for &id in &self.collections {
            let view = collections.view(b, id);
            // A split source unit can lack the original collection home.
            // Its local adapter must stay on the regular checked source CFG.
            let empty = match view.get(5).copied() {
                Some(owner) => b.ins().icmp_imm(IntCC::Equal, owner, 0),
                None => b.ins().iconst(types::I8, 0),
            };
            require(b, empty, fallback);
        }
        self.guard_geometry(b, |b, word| words.read(b, word), arrays, fallback);
        Ok(())
    }

    pub(super) fn guard_automatic<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        storage: &Arrays,
        fallback: Block,
    ) -> Result<(), NativeCompileError> {
        let query = super::super::arrays::declare_import(
            module,
            "mech_compact_requires_source_allocations",
            1,
            1,
        )?;
        let query = module.declare_func_in_func(query, b.func);
        let call = b.ins().call(query, &[storage.heap]);
        let bounded = b.inst_results(call)[0];
        let automatic = b.ins().icmp_imm(IntCC::Equal, bounded, 0);
        require(b, automatic, fallback);
        Ok(())
    }

    pub(super) fn release_unreturned(
        &self,
        b: &mut FunctionBuilder<'_>,
        storage: &Arrays,
        arrays: &[(usize, bool)],
        staged: &Staged,
        error: Block,
    ) {
        if let Some(result) = self.direct_result {
            for bank in &self.banks {
                if bank.array != result && bank.local_offset.is_none() {
                    let owner = staged.result_word(arrays[bank.array].0 + 5);
                    storage.free_private(b, owner, error);
                }
            }
        }
    }

    pub(super) fn guard_geometry(
        &self,
        b: &mut FunctionBuilder<'_>,
        read: impl Fn(&mut FunctionBuilder<'_>, usize) -> Value,
        arrays: &[(usize, bool)],
        fallback: Block,
    ) {
        for bank in self.banks.iter().filter(|bank| bank.local_offset.is_none()) {
            let base = arrays[bank.array].0;
            let view = [0, 1, 2, 3, 4].map(|n| read(b, base + n));
            let valid =
                crate::native_artifact::program::codegen::numeric_view_admission::exact_f64_view(
                    b,
                    view,
                    [bank.elements, bank.shape[0], bank.shape[1]],
                    false,
                );
            require(b, valid, fallback);
        }
    }

    /// Place the final results in terminal order in the unpublished span.
    /// Without a projection, the phase itself copies and scans all seeds
    /// in bank order before the first possible observation.
    pub(super) fn stage_into(
        &self,
        b: &mut FunctionBuilder<'_>,
        read: impl Fn(&mut FunctionBuilder<'_>, usize) -> Value,
        storage: &Arrays,
        arrays: &[(usize, bool)],
        output: Value,
        terminal_banks: &[usize],
        seed: Option<&ProjectionSeed>,
    ) -> Staged {
        let zero = b.ins().iconst(types::I64, 0);
        let complete = b.ins().iconst(types::I8, 1);
        let mut staged = Staged {
            views: BTreeMap::new(),
            owners: Vec::new(),
            initial_residual: None,
            residual_coverage: seed.map(|_| complete),
            inherited_triangle: None,
            stencil_inputs: None,
            seed_group: seed
                .is_none()
                .then(|| std::array::from_fn(|i| read(b, arrays[self.banks[i].array].0))),
        };
        let mut offset = 0;
        for &base in terminal_banks {
            let bank = self
                .banks
                .iter()
                .copied()
                .find(|bank| bank.local_offset.is_none() && arrays[bank.array].0 == base)
                .expect("admitted final result bank");
            let previous = read(b, base);
            let data = b.ins().iadd_imm(output, offset);
            let len = b.ins().iconst(types::I64, bank.elements as i64);
            let [rows, columns] = bank.shape.map(|n| b.ins().iconst(types::I64, n as i64));
            if seed.is_some_and(|seed| bank.array == seed.residual) {
                copy_first_column(b, storage, data, previous, bank);
                staged.initial_residual = Some(previous);
            }
            if seed.is_some_and(|seed| Some(bank.array) == seed.upper) && bank.shape[0] > 1 {
                staged.inherited_triangle = Some(InheritedTriangle {
                    complete,
                    source: previous,
                    destination: data,
                    side: bank.shape[0],
                });
            }
            staged
                .views
                .extend((base..base + 6).zip([data, len, len, rows, columns, zero]));
            offset += (bank.elements * 8) as i64;
        }
        staged
    }

    /// The stencil may use the unpublished span for its private recurrence.
    /// The caller has checked it is disjoint from both immutable seeds.
    pub(super) fn stage_stencil_into(
        &self,
        b: &mut FunctionBuilder<'_>,
        read: impl Fn(&mut FunctionBuilder<'_>, usize) -> Value,
        arrays: &[(usize, bool)],
        output: Value,
        stencil: numeric_compact::StencilSeeds,
    ) -> Staged {
        let sources = [stencil.returned, stencil.temporary].map(|array| read(b, arrays[array].0));
        let zero = b.ins().iconst(types::I64, 0);
        let mut views = BTreeMap::new();
        for bank in &self.banks {
            let base = arrays[bank.array].0;
            let data = if bank.array == stencil.returned {
                output
            } else {
                sources[1]
            };
            let len = b.ins().iconst(types::I64, bank.elements as i64);
            let [rows, columns] = bank.shape.map(|n| b.ins().iconst(types::I64, n as i64));
            views.extend((base..base + 6).zip([data, len, len, rows, columns, zero]));
        }
        Staged {
            views,
            owners: Vec::new(),
            initial_residual: None,
            residual_coverage: None,
            inherited_triangle: None,
            stencil_inputs: Some(sources),
            seed_group: None,
        }
    }

    fn stack_result(&self, seed: Option<&ProjectionSeed>) -> Option<usize> {
        // The sole exported bank may outlive the synchronous phase.
        self.direct_result.filter(|&result| {
            seed.is_none()
                && self
                    .banks
                    .iter()
                    .filter(|bank| bank.local_offset.is_none() && bank.array != result)
                    .map(|bank| bank.elements * 8)
                    .sum::<u64>()
                    <= MAX_CALLER_STACK_BYTES
        })
    }

    /// The paired allocator refuses an explicit workspace before reservation.
    pub(super) fn private_pair(
        &self,
        seed: Option<&ProjectionSeed>,
        observes_source_work: bool,
    ) -> Option<[Bank; 2]> {
        if seed.is_some() || observes_source_work || self.stack_result(seed).is_some() {
            return None;
        }
        let mut banks = self
            .banks
            .iter()
            .copied()
            .filter(|bank| bank.local_offset.is_none());
        let [Some(first), Some(second), None] = std::array::from_fn(|_| banks.next()) else {
            return None;
        };
        Some([first, second])
    }

    pub(super) fn checked_inline_result(&self, seed: Option<&ProjectionSeed>) -> Option<usize> {
        let result = self.stack_result(seed)?;
        let bank = self.banks.iter().find(|bank| bank.array == result)?;
        (bank.elements != 0
            && bank.elements <= crate::native_artifact::compact_runtime::INLINE_F64_CELLS as u64)
            .then_some(result)
    }

    pub(super) fn stage<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        read: impl Fn(&mut FunctionBuilder<'_>, usize) -> Value,
        storage: &Arrays,
        arrays: &[(usize, bool)],
        replayed: Variable,
        fallback: Block,
        error: Block,
        seed: Option<&ProjectionSeed>,
        stencil: Option<numeric_compact::StencilSeeds>,
        copies_seed_group: bool,
        inline: Option<[Value; 2]>,
    ) -> Result<Staged, NativeCompileError> {
        let complete = seed
            .and_then(|seed| seed.complete)
            .map(|(counter, limit, columns)| {
                let counter = read(b, counter);
                let limit = read(b, limit);
                let first = b.ins().icmp_imm(IntCC::Equal, counter, 1);
                let all_columns = b.ins().icmp_imm(IntCC::Equal, limit, columns as i64);
                b.ins().band(first, all_columns)
            });
        let residual_coverage = seed
            .filter(|seed| seed.validates_residual)
            .map(|_| complete.unwrap_or_else(|| b.ins().iconst(types::I8, 0)));
        let mut staged = Staged {
            views: BTreeMap::new(),
            owners: Vec::new(),
            initial_residual: None,
            residual_coverage,
            inherited_triangle: None,
            stencil_inputs: None,
            seed_group: None,
        };
        let banks = self
            .banks
            .iter()
            .copied()
            .filter(|bank| bank.local_offset.is_none());
        let stack_except = self.stack_result(seed);
        let checked_inline =
            inline.and_then(|packet| Some((self.checked_inline_result(seed)?, packet)));
        let vector_seeds = stencil.filter(|plan| plan.borrowed_vector);
        let stencil = stencil.filter(|plan| !plan.borrowed_vector);
        if let Some(plan) = vector_seeds {
            if self.direct_result != Some(plan.returned) || seed.is_some() {
                return Err(backend(
                    "borrowed vector stencil requires one private result",
                ));
            }
            staged.stencil_inputs =
                Some([plan.returned, plan.temporary].map(|array| read(b, arrays[array].0)));
        }
        // A borrowed temporary has no backing to allocate, regardless of
        // whether it would have fit the caller's stack.
        if vector_seeds.is_none()
            && let Some(pair) = self.private_pair(seed, storage.observes_source_work())
        {
            let lengths = pair.map(|bank| b.ins().iconst(types::I64, bank.elements as i64));
            let denied = b.create_block();
            b.append_block_param(denied, types::I64);
            b.set_cold_block(denied);
            let backing = storage.allocate_private_f64_pair(module, b, lengths, denied)?;
            // Finish the allocation edge before emitting the denial handler.
            let success = b.create_block();
            b.ins().jump(success, &[]);
            b.switch_to_block(denied);
            staged.abandon(b, storage, replayed, fallback, error);
            b.switch_to_block(success);
            if let Some(stencil) = stencil {
                staged.stencil_inputs = Some(
                    [stencil.returned, stencil.temporary].map(|array| read(b, arrays[array].0)),
                );
            }
            for ((bank, len), [data, owner]) in pair.into_iter().zip(lengths).zip(backing) {
                let base = arrays[bank.array].0;
                let old = read(b, base);
                if stencil.is_some() {
                    copy_stencil_border(b, storage, data, old, bank.shape);
                    let [rows, columns] = bank.shape.map(|n| b.ins().iconst(types::I64, n as i64));
                    staged
                        .views
                        .extend((base..base + 6).zip([data, len, len, rows, columns, owner]));
                } else {
                    staged.initialize(b, storage, bank, base, old, [data, len, owner], None, None);
                }
                staged.owners.push(owner);
            }
            return Ok(staged);
        }
        if stencil.is_some() {
            return Err(backend(
                "stencil seeds require the paired private allocation",
            ));
        }
        let mut group = banks.clone();
        if stack_except.is_none()
            && let [Some(first), Some(second), Some(third), None] =
                std::array::from_fn(|_| group.next())
        {
            let group = [first, second, third];
            let lengths = group.map(|bank| b.ins().iconst(types::I64, bank.elements as i64));
            let inputs = group.map(|bank| read(b, arrays[bank.array].0));
            let hints = seed
                .filter(|seed| seed.complete.is_some())
                .filter(|_| {
                    cfg!(all(target_arch = "aarch64", target_os = "macos"))
                        && module.isa().name() == "aarch64"
                })
                .map(|seed| group.map(|bank| inherited_seed_rows(seed, bank)));
            if let Some(hints) = &hints {
                for (old, offsets) in inputs.into_iter().zip(hints) {
                    for &offset in offsets {
                        let address = b.ins().iadd_imm(old, offset);
                        b.ins().prefetch_read(address);
                    }
                }
            }
            let denied = b.create_block();
            b.append_block_param(denied, types::I64);
            b.set_cold_block(denied);
            let backing = storage.allocate_f64_output_group(
                module,
                b,
                lengths,
                inputs,
                group.map(|bank| bank.origin),
                denied,
            )?;
            let success = b.create_block();
            b.ins().jump(success, &[]);
            b.switch_to_block(denied);
            // The group helper commits every view together. Source replay sees
            // identical original inputs on an empty-heap or allocation refusal.
            staged.abandon(b, storage, replayed, fallback, error);
            b.switch_to_block(success);
            if let Some(hints) = &hints {
                for ([data, _], offsets) in backing.into_iter().zip(hints) {
                    for &offset in offsets {
                        let address = b.ins().iadd_imm(data, offset);
                        b.ins().prefetch_write(address);
                    }
                }
            }
            if copies_seed_group {
                // The numeric phase owns initialization of the complete group.
                // No caller can read these new banks before successful handoff.
                staged.seed_group = Some(inputs);
            }
            for (((bank, len), old), [data, owner]) in
                group.into_iter().zip(lengths).zip(inputs).zip(backing)
            {
                let base = arrays[bank.array].0;
                if copies_seed_group {
                    let [rows, columns] = bank.shape.map(|n| b.ins().iconst(types::I64, n as i64));
                    staged
                        .views
                        .extend((base..base + 6).zip([data, len, len, rows, columns, owner]));
                } else {
                    staged.initialize(
                        b,
                        storage,
                        bank,
                        base,
                        old,
                        [data, len, owner],
                        seed,
                        complete,
                    );
                }
                staged.owners.push(owner);
            }
            return Ok(staged);
        }
        if copies_seed_group {
            return Err(backend("fused seed scan requires a private output group"));
        }
        let element = Type::derive(&mech_core::SchemaBody::FloatingPoint(
            mech_core::FloatWidth::W64,
        ))?;
        for bank in banks {
            let base = arrays[bank.array].0;
            let old = read(b, base);
            let len = b.ins().iconst(types::I64, bank.elements as i64);
            if vector_seeds.is_some_and(|plan| bank.array == plan.temporary) {
                let [rows, columns] = bank.shape.map(|n| b.ins().iconst(types::I64, n as i64));
                let borrowed = b.ins().iconst(types::I64, 0);
                staged
                    .views
                    .extend((base..base + 6).zip([old, len, len, rows, columns, borrowed]));
                continue;
            }
            if stack_except.is_some_and(|result| bank.array != result) {
                let bytes = (bank.elements * 8) as u32;
                let slot = b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    bytes,
                    4,
                ));
                let data = b.ins().stack_addr(types::I64, slot, 0);
                let owner = b.ins().iconst(types::I64, 0);
                staged.initialize(b, storage, bank, base, old, [data, len, owner], None, None);
                continue;
            }
            let denied = b.create_block();
            b.append_block_param(denied, types::I64);
            b.set_cold_block(denied);
            storage.source(bank.origin);
            let (data, owner) = if let Some((_, packet)) =
                checked_inline.filter(|(result, _)| *result == bank.array)
            {
                let [rows, columns] = bank.shape.map(|n| b.ins().iconst(types::I64, n as i64));
                let [data, _, _, _, _, owner] = super::super::arrays::allocate_checked_f64_output(
                    module,
                    b,
                    "mech_compact_allocate_checked_inline_f64_output",
                    storage.heap,
                    len,
                    rows,
                    columns,
                    packet,
                    denied,
                )?;
                // Staging holds a registration only. Publication will
                // install the sole reference after the phase succeeds.
                let private = b.ins().iconst(types::I64, 0);
                b.ins().store(MemFlags::new(), private, owner, 0);
                (data, owner)
            } else {
                let new = storage.allocate(b, len, &element, false, denied)?;
                (new[0], new[5])
            };
            let success = b.create_block();
            b.ins().jump(success, &[]);
            b.switch_to_block(denied);
            staged.abandon(b, storage, replayed, fallback, error);
            b.switch_to_block(success);
            if vector_seeds.is_some() {
                let [rows, columns] = bank.shape.map(|n| b.ins().iconst(types::I64, n as i64));
                staged
                    .views
                    .extend((base..base + 6).zip([data, len, len, rows, columns, owner]));
            } else {
                staged.initialize(
                    b,
                    storage,
                    bank,
                    base,
                    old,
                    [data, len, owner],
                    seed,
                    complete,
                );
            }
            staged.owners.push(owner);
        }
        Ok(staged)
    }
}

/// Snapshot a small fixed input bank in the caller’s registers before
/// writing its staged copy. This retains the same raw bits and COPY event as
/// the general memmove path.
fn copy_small_seed(
    b: &mut FunctionBuilder<'_>,
    storage: &Arrays,
    destination: Value,
    source: Value,
    elements: u64,
    bytes: Value,
) {
    let flags = MemFlags::new();
    let pairs = elements / 2;
    let mut values = (0..pairs)
        .map(|pair| {
            let offset = (pair * 16) as i32;
            (offset, b.ins().load(types::I64X2, flags, source, offset))
        })
        .collect::<Vec<_>>();
    if elements % 2 != 0 {
        let offset = (pairs * 16) as i32;
        values.push((offset, b.ins().load(types::I64, flags, source, offset)));
    }
    for (offset, value) in values {
        b.ins().store(flags, value, destination, offset);
    }
    storage.work(b, super::super::arrays::work_events::COPY, |_| bytes);
}

struct InheritedTriangle {
    complete: Value,
    source: Value,
    destination: Value,
    side: u64,
}

pub(super) struct Staged {
    views: BTreeMap<usize, Value>,
    owners: Vec<Value>,
    pub initial_residual: Option<Value>,
    pub residual_coverage: Option<Value>,
    inherited_triangle: Option<InheritedTriangle>,
    stencil_inputs: Option<[Value; 2]>,
    seed_group: Option<[Value; 3]>,
}

impl Staged {
    fn initialize(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        storage: &Arrays,
        bank: Bank,
        base: usize,
        previous: Value,
        [data, len, owner]: [Value; 3],
        seed: Option<&ProjectionSeed>,
        complete: Option<Value>,
    ) {
        let [rows, cols] = bank.shape.map(|n| b.ins().iconst(types::I64, n as i64));
        let bytes = b.ins().iconst(types::I64, (bank.elements * 8) as i64);
        let residual = seed.is_some_and(|seed| seed.residual == bank.array);
        let orthogonal = seed.is_some_and(|seed| seed.orthogonal == bank.array);
        let upper = seed.and_then(|seed| seed.upper) == Some(bank.array);
        let initial = if let Some(complete) = complete.filter(|_| residual || orthogonal || upper) {
            let overwritten = b.create_block();
            let copy = b.create_block();
            let ready = b.create_block();
            if residual {
                b.append_block_param(ready, types::I64);
            }
            b.ins().brif(complete, overwritten, &[], copy, &[]);
            b.switch_to_block(copy);
            storage.copy(b, data, previous, bytes);
            if residual {
                b.ins().jump(ready, &[data.into()]);
            } else {
                b.ins().jump(ready, &[]);
            }
            b.switch_to_block(overwritten);
            if residual {
                // The first projection writes every trailing cell. Its first
                // column is preserved as raw bits, even when a later pivot fails.
                copy_first_column(b, storage, data, previous, bank);
                b.ins().jump(ready, &[previous.into()]);
            } else {
                if upper && bank.shape[0] > 1 {
                    // The proved projection only writes this bank's upper
                    // triangle. Its inherited cells can wait until success.
                    self.inherited_triangle = Some(InheritedTriangle {
                        complete,
                        source: previous,
                        destination: data,
                        side: bank.shape[0],
                    });
                }
                b.ins().jump(ready, &[]);
            }
            b.switch_to_block(ready);
            if residual {
                b.block_params(ready)[0]
            } else {
                data
            }
        } else {
            if seed.is_none() && cfg!(target_arch = "aarch64") && bank.elements <= 32 {
                copy_small_seed(b, storage, data, previous, bank.elements, bytes);
            } else {
                storage.copy(b, data, previous, bytes);
            }
            data
        };
        if residual {
            self.initial_residual = Some(initial);
        }
        self.views
            .extend((base..base + 6).zip([data, len, len, rows, cols, owner]));
    }

    pub(super) fn finish_seed(&self, b: &mut FunctionBuilder<'_>, storage: &Arrays) {
        let Some(triangle) = &self.inherited_triangle else {
            return;
        };
        let copy = b.create_block();
        let ready = b.create_block();
        b.ins().brif(triangle.complete, copy, &[], ready, &[]);
        b.switch_to_block(copy);
        copy_strict_lower(
            b,
            storage,
            triangle.destination,
            triangle.source,
            triangle.side,
        );
        b.ins().jump(ready, &[]);
        b.switch_to_block(ready);
    }

    pub(super) fn result_word(&self, slot: usize) -> Value {
        self.views[&slot]
    }

    pub fn word(
        &self,
        b: &mut FunctionBuilder<'_>,
        read: impl FnOnce(&mut FunctionBuilder<'_>, usize) -> Value,
        slot: usize,
    ) -> Value {
        self.views
            .get(&slot)
            .copied()
            .unwrap_or_else(|| read(b, slot))
    }

    pub(super) fn write_suffix(
        &self,
        b: &mut FunctionBuilder<'_>,
        packet: cranelift_codegen::ir::StackSlot,
        start: usize,
    ) -> Result<(), NativeCompileError> {
        if let Some([returned, temporary]) = self.stencil_inputs {
            b.ins().stack_store(returned, packet, offset(start)?);
            b.ins().stack_store(temporary, packet, offset(start + 1)?);
        }
        if let Some(seeds) = self.seed_group {
            for (at, seed) in seeds.into_iter().enumerate() {
                b.ins().stack_store(seed, packet, offset(start + at)?);
            }
        }
        if let Some(source) = self.initial_residual {
            b.ins().stack_store(source, packet, offset(start)?);
        }
        if let Some(covered) = self.residual_coverage {
            let word = b.ins().uextend(types::I64, covered);
            b.ins().stack_store(word, packet, offset(start + 1)?);
        }
        Ok(())
    }

    pub fn abandon(
        &self,
        b: &mut FunctionBuilder<'_>,
        storage: &Arrays,
        replayed: Variable,
        fallback: Block,
        error: Block,
    ) {
        for &owner in self.owners.iter().rev() {
            storage.free_private(b, owner, error);
        }
        let yes = b.ins().iconst(types::I64, 1);
        b.def_var(replayed, yes);
        b.ins().jump(fallback, &[]);
    }
}

// Select a small lookahead over addresses the shadow copy will visit.
// The current shape and capacity checks admit both full source spans.
// The group reservation admits the new spans before any write hint.
fn inherited_seed_rows(seed: &ProjectionSeed, bank: Bank) -> Vec<i64> {
    const LINE_SPACING: u64 = 128;
    const MAX_ROWS_HINTED: usize = 8;
    let first_row = if bank.array == seed.residual {
        0
    } else if Some(bank.array) == seed.upper {
        1
    } else {
        return Vec::new();
    };
    let [rows, columns] = bank.shape;
    let pitch = columns * 8;
    if pitch == 0 || bank.elements * 8 < 4 * LINE_SPACING {
        return Vec::new();
    }
    let row_step = LINE_SPACING.div_ceil(pitch);
    (first_row..rows)
        .step_by(row_step as usize)
        .take(MAX_ROWS_HINTED)
        .map(|row| (row * pitch) as i64)
        .collect()
}

fn copy_stencil_border(
    b: &mut FunctionBuilder<'_>,
    storage: &Arrays,
    output: Value,
    input: Value,
    [rows, columns]: [u64; 2],
) {
    let pitch = (columns * 8) as i64;
    let last = (rows as i64 - 1) * pitch;
    let bytes = b.ins().iconst(types::I64, pitch);
    let bottom = b.ins().iadd_imm(input, last);
    let destination = b.ins().iadd_imm(output, last);
    storage.copy(b, output, input, bytes);
    storage.copy(b, destination, bottom, bytes);

    let row = b.create_block();
    let done = b.create_block();
    let at = b.append_block_param(row, types::I64);
    b.ins().jump(row, &[bytes.into()]);
    b.switch_to_block(row);
    let source = b.ins().iadd(input, at);
    let destination = b.ins().iadd(output, at);
    for offset in [0, (pitch - 8) as i32] {
        let bits = b.ins().load(types::I64, MemFlags::new(), source, offset);
        b.ins().store(MemFlags::new(), bits, destination, offset);
    }
    let next = b.ins().iadd_imm(at, pitch);
    let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, last);
    b.ins().brif(more, row, &[next.into()], done, &[]);
    b.switch_to_block(done);
}

fn copy_first_column(
    b: &mut FunctionBuilder<'_>,
    storage: &Arrays,
    output: Value,
    input: Value,
    bank: Bank,
) {
    let step = (bank.shape[1] * 8) as i64;
    let zero = b.ins().iconst(types::I64, 0);
    let loop_ = b.create_block();
    let done = b.create_block();
    b.append_block_param(loop_, types::I64);
    b.ins().jump(loop_, &[zero.into()]);
    b.switch_to_block(loop_);
    let offset = b.block_params(loop_)[0];
    let source = b.ins().iadd(input, offset);
    let destination = b.ins().iadd(output, offset);
    let value = b.ins().load(types::I64, MemFlags::new(), source, 0);
    b.ins().store(MemFlags::new(), value, destination, 0);
    let next = b.ins().iadd_imm(offset, step);
    let more = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThan, next, (bank.elements * 8) as i64);
    b.ins().brif(more, loop_, &[next.into()], done, &[]);
    b.switch_to_block(done);
    storage.work(b, super::super::arrays::work_events::COPY, |b| {
        b.ins().iconst(types::I64, (bank.shape[0] * 8) as i64)
    });
}

fn copy_strict_lower(
    b: &mut FunctionBuilder<'_>,
    storage: &Arrays,
    output: Value,
    input: Value,
    side: u64,
) {
    if side < 2 {
        return;
    }
    let stride = (side * 8) as i64;
    let row = b.create_block();
    let done = b.create_block();
    for _ in 0..3 {
        b.append_block_param(row, types::I64);
    }
    let first_source = b.ins().iadd_imm(input, stride);
    let first_output = b.ins().iadd_imm(output, stride);
    let one_cell = b.ins().iconst(types::I64, 8);
    b.ins().jump(
        row,
        &[first_source.into(), first_output.into(), one_cell.into()],
    );
    b.switch_to_block(row);
    let from = b.block_params(row)[0];
    let to = b.block_params(row)[1];
    let bytes = b.block_params(row)[2];
    crate::native_artifact::program::codegen::numeric_words::copy_f64_span(b, [from, to], bytes);
    let next_from = b.ins().iadd_imm(from, stride);
    let next_to = b.ins().iadd_imm(to, stride);
    let next_bytes = b.ins().iadd_imm(bytes, 8);
    let more = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThan, next_bytes, stride);
    b.ins().brif(
        more,
        row,
        &[next_from.into(), next_to.into(), next_bytes.into()],
        done,
        &[],
    );
    b.switch_to_block(done);
    storage.work(b, super::super::arrays::work_events::COPY, |b| {
        b.ins().iconst(types::I64, (side * (side - 1) * 4) as i64)
    });
}

pub(super) fn require(b: &mut FunctionBuilder<'_>, condition: Value, fallback: Block) {
    let next = b.create_block();
    b.ins().brif(condition, next, &[], fallback, &[]);
    b.switch_to_block(next);
}
