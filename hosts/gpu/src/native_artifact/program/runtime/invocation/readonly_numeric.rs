//! Invocation-current views. The admitted carrier owns every borrowed backing;
//! no ordinary helper can run while the same closed-tail loan is outstanding.
use super::{Error, Invocation, invalid};
use crate::native_artifact::program::prepare::readonly_numeric::{Array, ArrayStorage, Operation};
use crate::native_artifact::program::runtime::amount;
use crate::native_artifact::program::runtime::buffer_frames::BufferFrames;
use mech_engine::native_artifact::NativeIterationAction as Action;

// A movable read of an empty immutable capture must still have a valid physical
// address. Source length remains zero and its original selector guard rejects.
static EMPTY_CAPTURE_CELL: u64 = 0;

impl Invocation<'_, '_, '_> {
    /// A descriptor-proved immutable capture stays in its current arena slot
    /// for the whole synchronous loan. Mutable roots retain private lanes.
    pub(in crate::native_artifact::program::runtime) fn numeric_array_owner(
        &self,
        array: &Array,
    ) -> Result<Option<&mech_core::Value>, Error> {
        match array.storage {
            ArrayStorage::PhaseLocal { value, .. } => Ok(self
                .state
                .buffer_frames
                .map_local_owner(value, array.schema)),
            ArrayStorage::TaggedCarrier { .. } => Ok(self.state.buffer_frames.numeric_owner(
                self.numeric_array_physical(array)?
                    .ok_or_else(|| invalid("tagged root lost its current home"))?,
                array.schema,
            )),
            ArrayStorage::Carrier { physical, .. } => Ok(self
                .state
                .buffer_frames
                .numeric_owner(physical, array.schema)),
            ArrayStorage::FrameCapture { physical, .. } => Ok(self
                .state
                .buffer_frames
                .numeric_owner(physical, array.schema)),
            ArrayStorage::Capture { value } => Ok(self
                .state
                .arena
                .native_entry_preview(value, &self.state.control.work)?),
        }
    }

    pub(super) fn project_numeric_array_owner(
        &mut self,
        array: &Array,
    ) -> Result<mech_core::Value, Error> {
        self.borrow_numeric_array_owner(array).cloned()
    }

    #[inline(always)]
    fn borrow_numeric_array_owner(&mut self, array: &Array) -> Result<&mech_core::Value, Error> {
        match array.storage {
            ArrayStorage::PhaseLocal { value, .. } => self
                .state
                .buffer_frames
                .map_local_owner(value, array.schema)
                .ok_or_else(|| invalid("local map has no current frozen result")),
            ArrayStorage::TaggedCarrier { .. } => {
                let physical = self
                    .numeric_array_physical(array)?
                    .ok_or_else(|| invalid("tagged projection lost current home"))?;
                self.state.buffer_frames.borrow_numeric_owner(
                    physical,
                    array.schema,
                    &mut self.state.control.work,
                )
            }
            ArrayStorage::Carrier { physical, .. }
            | ArrayStorage::FrameCapture { physical, .. } => self
                .state
                .buffer_frames
                .borrow_numeric_owner(physical, array.schema, &mut self.state.control.work),
            ArrayStorage::Capture { value } => Ok(self
                .state
                .arena
                .borrow_current(value, &mut self.state.control.work)?),
        }
    }

    pub(super) fn begin_numeric_views(&mut self, id: usize) -> Result<bool, Error> {
        #[cfg(all(test, feature = "canonical-native-program"))]
        if super::super::composition_tests::observe::decline_numeric_phase() {
            return Ok(false);
        }
        let descriptor = self.descriptor;
        let metadata = descriptor.metadata();
        let region = &metadata.closed_tails.regions[id];
        let proof = region
            .numeric
            .as_ref()
            .ok_or_else(|| invalid("missing numeric leaf proof"))?;
        if proof
            .tagged
            .as_ref()
            .and_then(|variant| variant.prefix.as_ref())
            .is_some_and(|prefix| {
                prefix.retired_managed_tags != 0 || proof.staged_map_requirements()
            })
        {
            return Ok(false);
        }
        if let Some(variant) = &proof.tagged
            && variant.prefix.is_none()
        {
            let [root] = metadata
                .buffer_frames
                .fields_at(variant.carrier as usize)
                .ok_or_else(|| invalid("guarded numeric carrier lost frame"))?
            else {
                return Err(invalid("guarded numeric carrier is not an enum"));
            };
            if self.state.buffer_frames.current_tag(*root)? != variant.ordinal as usize {
                return Ok(false);
            }
        }
        // A worker's observed shared remainder is not an exclusive reservation.
        // Whole phases initially borrow only the synchronous invocation account.
        if proof.phase.is_some() && self.worker.is_some() {
            return Ok(false);
        }
        if self.has_uninventoried_private_owners() {
            return Ok(false);
        }
        // Pure same-account/availability preview precedes any potentially
        // failing optimization work. Unsupported/tight contexts keep the route.
        let memory = self.state.library.memory_budget();
        let mut entry_work = metadata
            .observation_schema_bytes
            .checked_mul(proof.arrays.len() as u64 * 8)
            .and_then(|n| n.checked_add(proof.words as u64 * 128 + 2048));
        let mut owner_bytes = Some(0u64);
        let mut owner_nodes = Some(0u64);
        for at in 0..proof.arrays.len() {
            let Some((bytes, nodes)) = self.numeric_entry_envelope(proof, at, &memory)? else {
                return Ok(false);
            };
            owner_bytes = owner_bytes.and_then(|n| n.checked_add(bytes));
            owner_nodes = owner_nodes.and_then(|n| n.checked_add(nodes));
        }
        let Some(owner_bytes) = owner_bytes else {
            return Ok(false);
        };
        entry_work = entry_work.and_then(|n| n.checked_add(owner_bytes.checked_mul(8)?));
        for (_, action) in &proof.actions {
            if let Some(budget) = action.summary_budget() {
                entry_work = entry_work.and_then(|n| n.checked_add(budget.setup));
            }
        }
        let Some(entry_work) = entry_work else {
            return Ok(false);
        };
        let mut cold_scalar_work = Some(0u64);
        for (_, bindings) in &proof.cold_scalars {
            for binding in bindings {
                if !self
                    .state
                    .buffer_frames
                    .empty_scalar_binding(binding.physical)
                {
                    return Ok(false);
                }
                cold_scalar_work = cold_scalar_work.and_then(|n| {
                    n.checked_add((binding.steps as u64).checked_mul(64)?.checked_add(64)?)
                });
            }
        }
        for (_, bindings) in &proof.cold_frames {
            for &(physical, array) in bindings {
                let root = &proof.arrays[array];
                if Some(physical) != root.physical()
                    && !self.state.buffer_frames.empty_numeric_owner(physical)
                {
                    return Ok(false);
                }
                cold_scalar_work = cold_scalar_work.and_then(|n| n.checked_add(64));
            }
        }
        let Some(entry_work) = cold_scalar_work.and_then(|n| n.checked_add(entry_work)) else {
            return Ok(false);
        };
        let Some(cold_alias_count) = proof
            .cold_aliases
            .iter()
            .try_fold(0usize, |n, (_, aliases)| n.checked_add(aliases.len()))
        else {
            return Ok(false);
        };
        let Some(entry_work) =
            entry_work.checked_add(BufferFrames::cold_publication_work(cold_alias_count)?)
        else {
            return Ok(false);
        };
        let Some((remaining, _)) = self.state.library.unscoped_remaining() else {
            return Ok(false);
        };
        let mut publication_work = if let Some(array) = proof.result.direct_array() {
            self.numeric_publication_bound(proof, array, &memory)?
                .and_then(|n| n.checked_mul(4))
                .and_then(|n| n.checked_add(64))
        } else {
            Some(0)
        };
        // Tickets bind empty current slots, exact schemas and this arena
        // generation before entering generated code. They retain no Value and
        // therefore cannot introduce a hidden COW alias during a private loan.
        for (_, aliases) in &proof.cold_aliases {
            for alias in aliases {
                let Some(array) = proof.arrays.get(alias.array) else {
                    return Err(invalid("numeric cold alias has a foreign array"));
                };
                let work = if proof.map_bank(alias.array).is_some() {
                    if self
                        .state
                        .arena
                        .native_entry_preview(alias.value, &self.state.control.work)?
                        .is_some()
                    {
                        return Ok(false);
                    }
                    self.numeric_publication_bound(proof, alias.array, &memory)?
                        .and_then(|n| n.checked_mul(4))
                        .and_then(|n| n.checked_add(64))
                } else {
                    let Some(owner) = self.numeric_array_owner(array)? else {
                        return Err(invalid("numeric cold alias lost its current owner"));
                    };
                    self.state.arena.native_alias_put_work(
                        alias.value,
                        owner,
                        &self.state.control.work,
                    )?
                };
                let Some(work) = work else {
                    return Ok(false);
                };
                publication_work = publication_work.and_then(|n| n.checked_add(work));
            }
        }
        let fold_credit = proof.phase.as_ref().map_or(0, |phase| phase.replay_credit);
        if publication_work
            .and_then(|n| n.checked_add(entry_work))
            .and_then(|n| n.checked_add(fold_credit))
            .is_none_or(|n| n > remaining)
        {
            return Ok(false);
        }
        self.state.control.work.charge(
            crate::native_artifact::NativeExecutionPhase::Setup,
            entry_work,
        )?;
        if !self.admit_numeric_reductions(id, owner_bytes, owner_nodes, &memory)? {
            return Ok(false);
        }
        // Temporary validation metadata is separately admitted once. A capacity
        // miss declines optimization and retains the original source boundary.
        let temporary = metadata
            .observation_schema_bytes
            .checked_mul(proof.arrays.len() as u64)
            .and_then(|n| n.checked_add(proof.words as u64 * 8 + 1024));
        let Some(temporary) = temporary else {
            return Ok(false);
        };
        let Ok(_temporary) = memory.reserve_capacity(temporary) else {
            return Ok(false);
        };
        for (at, array) in proof.arrays.iter().enumerate() {
            let bytes = if matches!(array.storage, ArrayStorage::PhaseLocal { .. }) {
                let Some((bytes, _)) = self.numeric_entry_envelope(proof, at, &memory)? else {
                    return Ok(false);
                };
                bytes
            } else {
                let owner = self
                    .numeric_array_owner(array)?
                    .ok_or_else(|| invalid("numeric entry lost current owner"))?;
                let Ok(footprint) = owner.retained_footprint(&metadata.schemas) else {
                    return Ok(false);
                };
                footprint.retained_bytes
            };
            self.write_borrowed_word(2 + proof.view(at), bytes)?;
        }
        // All private packs, including duplicate managed fields in a helper,
        // retain their logical output bounds. A miss declines, never traps.
        let scalar_bytes = (core::mem::size_of::<mech_core::Value>()
            + core::mem::size_of::<mech_core::ValueData>()
            + 8) as u64;
        for frame in &proof.frames {
            let Some(mut bytes) = scalar_bytes.checked_mul(frame.scalar_nodes() as u64) else {
                return Ok(false);
            };
            for array in frame.arrays.iter().flatten() {
                let bound = self.read_borrowed_word(2 + proof.view(*array))?;
                let Some(total) = bytes.checked_add(bound) else {
                    return Ok(false);
                };
                bytes = total;
            }
            if self
                .limits
                .max_output_elements
                .is_some_and(|n| n < frame.maximum_arity as u64)
                || self
                    .limits
                    .max_output_bytes
                    .is_some_and(|n| n < bytes.max(8))
            {
                return Ok(false);
            }
        }
        // The same carrier retains each immutable owner through the loan.
        // Pay the ordinary projection fee and borrow just long enough to
        // build the synchronous view in the existing transport.
        let output_elements = self.limits.max_output_elements;
        for (at, array) in proof.arrays.iter().enumerate() {
            if let ArrayStorage::PhaseLocal { extents, .. } = array.storage {
                let Some(count) = extents[0].checked_mul(extents[1]) else {
                    return Ok(false);
                };
                for (index, word) in [0, count, extents[0], extents[1]].into_iter().enumerate() {
                    self.write_borrowed_word(2 + proof.view(at) + index, word)?;
                }
                continue;
            }
            if array.witness == usize::MAX {
                if array.width != 0 || array.writable || array.appends {
                    return Err(invalid("opaque numeric leaf has content effects"));
                }
                for index in 0..4 {
                    self.write_borrowed_word(2 + proof.view(at) + index, 0)?;
                }
                continue;
            }
            let owner = self.borrow_numeric_array_owner(array)?;
            let call = metadata.calls[array.witness]
                .as_ref()
                .ok_or_else(|| invalid("numeric view lost factory"))?;
            let Some(mut view) = call.scalar_matrix_native_view(owner, &memory) else {
                return Ok(false);
            };
            if array.immutable_capture() && view[1] == 0 {
                view[0] = (&EMPTY_CAPTURE_CELL as *const u64) as u64;
            }
            // A no-op store still has the selected array output contract.
            // Decline, rather than reject at entry: an earlier assertion or
            // unselected store must keep its original source/error ordering.
            if output_elements.is_some_and(|limit| view[1] > limit) {
                return Ok(false);
            }
            if let Some(slot) = proof.capacity(at) {
                let mech_core::ValueData::Matrix(matrix) = owner.data() else {
                    return Ok(false);
                };
                let Some(capacity) = matrix.unsigned_buffer_capacity() else {
                    return Ok(false);
                };
                if view[2] != 1 || output_elements.is_some_and(|limit| capacity as u64 > limit) {
                    return Ok(false);
                }
                self.write_borrowed_word(2 + slot, capacity as u64)?;
            }
            for (index, word) in view.into_iter().enumerate() {
                self.write_borrowed_word(2 + proof.view(at) + index, word)?;
            }
        }
        self.validate_numeric_prefix(id)?;
        for binding in proof.scalar_inputs.iter().chain(&proof.scalar_captures) {
            self.state.control.work.charge(
                crate::native_artifact::NativeExecutionPhase::Setup,
                amount(binding.steps, 64, 0)?,
            )?;
            if !proof
                .tagged
                .as_ref()
                .and_then(|v| v.prefix.as_ref())
                .is_some_and(|p| p.tag(binding.value).is_some())
                && !self
                    .state
                    .buffer_frames
                    .current_scalar_binding(binding.physical, binding.kind)
            {
                return Err(invalid("numeric scalar has no current word"));
            }
        }
        if proof.writes() || proof.result.direct_array().is_some() || cold_alias_count != 0 {
            let publication = if let Some(array) = proof
                .result
                .direct_array()
                .filter(|&array| proof.map_bank(array).is_none())
            {
                let owner = self
                    .numeric_array_owner(&proof.arrays[array])?
                    .ok_or_else(|| invalid("numeric result lost owner"))?
                    .clone();
                Some(self.state.arena.prepare_put(
                    region.tail.returned().get(),
                    &owner,
                    &mut self.state.control.work,
                )?)
            } else {
                None
            };
            if !self.state.buffer_frames.prepare_private(
                id,
                proof.arrays.len(),
                proof.arrays.iter().any(|a| a.appends),
                publication,
                cold_alias_count,
                &memory,
            )? {
                return Ok(false);
            }
            for (at, array) in proof.arrays.iter().enumerate().filter(|(_, a)| a.appends) {
                let owner = self
                    .numeric_array_owner(array)?
                    .ok_or_else(|| invalid("append preparation lost current owner"))?;
                let Ok(Some(preparation)) = owner.prepare_private_unsigned_appends(&memory) else {
                    drop(self.state.buffer_frames.finish_private(id)?);
                    return Ok(false);
                };
                *self.state.buffer_frames.append_preparation_mut(id, at)? = Some(preparation);
            }
            for (index, alias) in proof
                .cold_aliases
                .iter()
                .flat_map(|(_, aliases)| aliases)
                .enumerate()
            {
                if proof.map_bank(alias.array).is_some() {
                    continue;
                }
                let owner = self
                    .numeric_array_owner(&proof.arrays[alias.array])?
                    .ok_or_else(|| invalid("numeric cold alias lost its admitted owner"))?
                    .clone();
                let ticket = self.state.arena.prepare_put(
                    alias.value,
                    &owner,
                    &mut self.state.control.work,
                )?;
                self.state
                    .buffer_frames
                    .set_private_alias(id, index, alias.value, ticket)?;
            }
        }
        if !self.initialize_numeric_map_banks(id)? {
            return Ok(false);
        }
        if let Some(phase) = &proof.phase {
            for counter in phase.counters() {
                self.write_borrowed_word(2 + counter, 0)?;
            }
            for word in phase.loops.iter().filter_map(|debit| debit.first_visit) {
                self.write_borrowed_word(2 + word, 0)?;
            }
        }
        if proof.writes() {
            for array in 0..proof.arrays.len() {
                self.write_borrowed_word(2 + proof.private_flag(array), 0)?;
            }
        }
        if !proof.scalar_inputs.is_empty()
            || !proof.scalar_captures.is_empty()
            || region.numeric_tree.is_some()
        {
            let bank = self
                .state
                .buffer_frames
                .scalar_bank_pointer(&metadata.buffer_frames)?;
            self.write_borrowed_word(2, bank)?;
        }
        Ok(true)
    }
    /// No allocation or new resource admission is needed to restore current
    /// scalar fields. Managed owners have remained in these exact lanes.
    pub(super) fn synchronize_numeric_carrier(
        &mut self,
        region: usize,
        site: usize,
        mode: u64,
    ) -> Result<(), Error> {
        let descriptor = self.descriptor;
        let metadata = descriptor.metadata();
        let id = region;
        let region = &metadata.closed_tails.regions[id];
        let Some(proof) = &region.numeric else {
            return Ok(());
        };
        if mode == 0 && matches!(proof.result, crate::native_artifact::program::prepare::readonly_numeric::ResultRecipe::Unreachable) {
            return Err(invalid("native interval reached an ordinary-only finish"));
        }
        let prefix = proof.tagged.as_ref().and_then(|v| v.prefix.as_ref());
        if prefix.is_none()
            && ((mode != 0 && mode != 3)
                || (region.numeric_tree.is_none() && proof.phase.is_some()))
        {
            // Resumable fuel/bounds/first-write boundaries restore current
            // scalar fields. Terminal mode3 cannot publish or resume a scalar
            // consumer; owner/shape/fuel reconciliation below remains intact.
            for binding in &proof.scalar_inputs {
                let bits = self.read_borrowed_word(2 + binding.word)?;
                self.state.buffer_frames.synchronize_scalar_binding(
                    binding.physical,
                    binding.kind,
                    bits,
                )?;
            }
        }
        if mode == 5 {
            return Ok(());
        }
        if proof.writes()
            || proof.result.direct_array().is_some()
            || proof
                .cold_aliases
                .iter()
                .any(|(_, aliases)| !aliases.is_empty())
        {
            for (at, array) in proof.arrays.iter().enumerate() {
                if let Some(private) = self.state.buffer_frames.private_array_mut(id, at)?.take() {
                    if proof.map_bank(at).is_some()
                        && self.read_borrowed_word(2 + proof.private_flag(at))? == 0
                    {
                        drop(private); // An uncommitted map never replaces the entry owner.
                        continue;
                    }
                    let length = if array.appends {
                        Some(self.read_borrowed_word(2 + proof.view(at) + 1)?)
                    } else {
                        None
                    };
                    let owner = Self::finish_numeric_array(private, length)?;
                    if let ArrayStorage::PhaseLocal { value, .. } = array.storage {
                        self.state.buffer_frames.set_map_local(id, value, owner)?;
                    } else {
                        self.state.buffer_frames.synchronize_numeric_owner(
                            self.numeric_array_mutable_home(array)?.ok_or_else(|| {
                                invalid("captured array cannot receive a mutable owner")
                            })?,
                            array.schema,
                            owner,
                        )?;
                    }
                }
            }
            let publication = self.state.buffer_frames.finish_private(id)?;
            if mode == 0 {
                if let Some(array) = proof.result.direct_array() {
                    let owner = self
                        .numeric_array_owner(&proof.arrays[array])?
                        .ok_or_else(|| invalid("numeric result lost final owner"))?
                        .clone();
                    self.state.arena.put_prepared(
                        publication
                            .ok_or_else(|| invalid("numeric result lost publication admission"))?,
                        owner,
                    )?;
                }
            }
        }
        // Dirty owners have returned to their entry homes. Only now may the
        // active tag change and clear its old physical variant bank.
        if prefix.is_some() && mode != 3 {
            self.export_numeric_prefix(id, region.tail.carrier().get())?;
        }
        if mode == 0 {
            if let Some(value) = proof.result.frame() {
                // The returned scalar need not equal a carrier scalar. Its
                // exact terminal Pack/Copy lanes were spilled at the exit.
                let frame = proof
                    .frames
                    .iter()
                    .find(|f| f.value == value)
                    .ok_or_else(|| invalid("numeric result lost exact frame lanes"))?;
                // Success-edge generated stores publish the exact scalar
                // result after this checked managed-owner reconciliation.
                for &(physical, array) in &frame.array_bindings {
                    {
                        // Clone only after private cells have frozen. No extra
                        // entry pin can defeat the consuming first-write handoff.
                        let owner = self
                            .numeric_array_owner(&proof.arrays[array])?
                            .ok_or_else(|| invalid("numeric result lost current array owner"))?
                            .clone();
                        self.state.buffer_frames.synchronize_numeric_owner(
                            physical,
                            proof.arrays[array].schema,
                            owner,
                        )?;
                    }
                }
            }
        }
        if matches!(mode, 6 | 7) {
            self.export_numeric_continuation(id, site)?;
        }
        if mode == 2 {
            // A bounds or bulk-count rejection executes the original selected
            // operation at its exact source position. Export only its owner.
            let Some(
                Operation::Read { array, .. }
                | Operation::Write { array, .. }
                | Operation::CellRead { array, .. }
                | Operation::CellWrite { array, .. }
                | Operation::AppendLeBytes { array, .. },
            ) = proof.action(site)
            else {
                return Err(invalid("numeric rejection outside selected access"));
            };
            let Action::LibraryCall { operands, .. } = metadata.plan.blocks()[site].action() else {
                return Err(invalid("numeric bounds lost call"));
            };
            let owner = self.project_numeric_array_owner(&proof.arrays[*array])?;
            self.state
                .arena
                .put(operands[0].get(), &owner, &mut self.state.control.work)?;
        }
        if proof
            .arrays
            .iter()
            .any(|array| matches!(array.storage, ArrayStorage::PhaseLocal { .. }))
        {
            self.state.buffer_frames.clear_map_locals(id)?;
        }
        Ok(())
    }
}
