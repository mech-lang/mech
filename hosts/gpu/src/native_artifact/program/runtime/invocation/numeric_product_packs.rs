//! One checked loan for final numeric fields of a source-closed aggregate.
//! No canonical child snapshot or intermediate arena publication is created.
use super::numeric_binary::{cells, dims, fits};
use super::numeric_product_epilogues::Loan as Pending;
use super::{Error, Invocation, invalid};
use crate::native_artifact::iteration_abi::Progress;
use crate::native_artifact::program::{
    prepare::{
        ProgramMetadata,
        numeric_product_epilogues::{InputValidation, MAX_INPUTS},
        numeric_product_packs::{Candidate, FieldGeometry, Geometry, GeometryInputs, MAX_OUTPUTS},
    },
    protocol::{
        GlobalHelper,
        abi::{NumericBinaryFrame, NumericProductFrame, NumericProductLeaf},
    },
};
use mech_core::{
    ManagedMemoryReservation, ManagedNodeReservation, Value,
    snapshot::{F64Bits, F64MatrixPackConstructor},
};
use mech_engine::native_artifact::NativeScalarKind;

pub(in crate::native_artifact::program::runtime) struct Loan {
    // The issued frames form the first half. The sealed copy starts
    // immediately after them in the same admitted allocation.
    frames: Vec<NumericProductFrame>,
    site: usize,
    output: u32,
    epoch: u64,
    cells: Vec<Vec<F64Bits>>,
    constructor: F64MatrixPackConstructor,
    reservation: ManagedMemoryReservation,
    _nodes: ManagedNodeReservation,
}
impl ProgramMetadata {
    #[inline(never)]
    fn derive_pack_geometry(
        &self,
        recipe: &Candidate,
        call: &mech_engine::native_artifact::NativePreparedLibraryCall,
        current: &GeometryInputs,
    ) -> Option<Geometry> {
        let m = self;
        let site = recipe.entry as usize;
        let mut field_storage = [FieldGeometry::default(); MAX_OUTPUTS];
        let fields = field_storage.get_mut(..recipe.fields.len())?;
        let mut compute = 0u64;
        let mut comparison = 0u64;
        let mut temporary = 0u64;
        let mut nodes = 0u64;
        let mut cloned = 0u64;
        let mut max_output = 0u64;
        let mut max_elements = 0u64;
        let mut credit = 0u64;
        let mut raw_bytes = 0u64;
        let mut old_copies = recipe.fields.len() as u64;
        for (field_index, (field, indexes)) in
            recipe.fields.iter().zip(&recipe.field_inputs).enumerate()
        {
            let mut ds = [[1usize; 2]; MAX_INPUTS];
            let mut bs = [0u64; MAX_INPUTS];
            for (local, &global) in indexes.iter().enumerate() {
                ds[local] = current.dimensions[global];
                bs[local] = current.retained_bytes[global];
            }
            // The very same complete source/geometry envelope also funds
            // standalone product regions. No logical factory is dropped.
            let super::numeric_product_epilogues::ProductGeometry {
                axes,
                count,
                shape: None,
                modes,
                scratch: None,
                compute: w,
                comparison: c,
                temporary: t,
                nodes: n,
                cloned: cl,
                max_output: out,
                max_elements: e,
                credit: cr,
            } = m.product_geometry(site, Some(field_index), field, ds, bs)?
            else {
                return None;
            };
            let length = usize::try_from(count).ok()?;
            core::alloc::Layout::array::<F64Bits>(length).ok()?;
            compute = compute.checked_add(w)?;
            comparison = comparison.checked_add(c)?;
            temporary = temporary.checked_add(t)?;
            nodes = nodes.checked_add(n)?;
            cloned = cloned.checked_add(cl)?;
            max_output = max_output.max(out);
            max_elements = max_elements.max(e);
            credit = credit.checked_add(cr)?;
            raw_bytes = raw_bytes.checked_add(count.checked_mul(8)?)?;
            old_copies = old_copies.checked_add(
                field
                    .external
                    .iter()
                    .filter(|v| m.plan.values()[v.get() as usize].scalar_kind().is_none())
                    .count() as u64,
            )?;
            fields[field_index] = FieldGeometry {
                axes,
                count,
                modes,
                retained_bound: out,
            };
        }
        let normalization = call.canonical_numeric_pack_normalization()?;
        let inputs = fields.iter().try_fold(0u64, |sum, field| {
            sum.checked_add(field.count)?.checked_add(1)
        })?;
        let (demand, replay) = call.canonical_numeric_pack_source_bound(inputs, inputs)?;
        let metadata_nodes = normalization
            .metadata_nodes
            .checked_add((fields.len() as u64).checked_mul(2)?)?
            .checked_add(8)?;
        let pack_peak = demand
            .turn_peak_bytes
            .checked_add(normalization.temporary_bytes)?;
        let extra_normal = normalization
            .temporary_bytes
            .checked_mul(8)?
            .checked_add(normalization.compute_work)?;
        let pack_compute = demand.work.compute.checked_add(extra_normal)?;
        let pack_credit = pack_compute
            .checked_add(replay)?
            .checked_add(extra_normal.checked_mul(128)?)?;
        compute = compute.checked_add(pack_compute)?;
        comparison = comparison.checked_add(demand.work.comparison)?;
        temporary = temporary.checked_add(pack_peak)?;
        nodes = nodes
            .checked_add(demand.retained_nodes)?
            .checked_add(metadata_nodes)?;
        cloned = cloned.checked_add(demand.cloned_bytes)?;
        max_output = max_output.max(demand.persistent_bytes);
        max_elements = max_elements.max(demand.output_elements);
        credit = credit.checked_add(pack_credit)?;
        // Preserve the original canonical field puts/retirements. The
        // source-derived persistent envelope dominates each cached owner.
        let mut omitted = 0u64;
        for (field, plan) in recipe.fields.iter().zip(fields.iter()) {
            omitted = omitted.checked_add(plan.retained_bound.checked_mul(4)?.checked_add(128)?)?;
            if field.entry != recipe.entry {
                omitted = omitted.checked_add(m.visits[field.entry as usize].work)?;
            }
        }
        // Unique input reads below still debit 32 each. Keep every
        // source field retain and old constructor-child retain logically.
        let paid_inputs = recipe
            .external
            .iter()
            .filter(|v| m.plan.values()[v.get() as usize].scalar_kind().is_none())
            .count() as u64;
        omitted = omitted.checked_add(old_copies.checked_sub(paid_inputs)?.checked_mul(32)?)?;
        for &at in &recipe.sites {
            if !recipe
                .fields
                .iter()
                .any(|field| field.steps.iter().any(|step| step.site() == at))
            {
                omitted = omitted.checked_add(m.visits[at as usize].work)?;
            }
        }
        for alias in &recipe.aliases {
            let retained = if let Some(i) = recipe
                .fields
                .iter()
                .position(|field| field.output == alias.source)
            {
                fields[i].retained_bound
            } else {
                current.retained_bytes[recipe.external.iter().position(|&v| v == alias.source)?]
            };
            omitted = omitted.checked_add(retained.checked_mul(4)?.checked_add(128)?)?;
        }
        compute = compute.checked_add(omitted)?;
        credit = credit.checked_add(omitted.checked_mul(3)?)?;
        // Include the actual alternative loan, both sealed frame arrays,
        // all final private banks and aggregate coexistence. Retain the
        // larger full source peak even though publication owners vanish.
        // Retain the original owner-list and separate frame-bank
        // metadata claim even though the physical loan shares both lanes.
        let frame_and_owner_headers = 2 * size_of::<Box<[NumericProductFrame]>>()
            + size_of::<Vec<Option<Value>>>()
            - size_of::<Vec<NumericProductFrame>>();
        let metadata = (core::mem::size_of::<Pending>() as u64)
            .checked_add((size_of::<Loan>() + frame_and_owner_headers) as u64)?
            .checked_add((fields.len() as u64).checked_mul(
                (2 * core::mem::size_of::<NumericProductFrame>()
                    + core::mem::size_of::<Vec<F64Bits>>()
                    + core::mem::size_of::<FieldGeometry>()) as u64,
            )?)?
            .checked_add(
                (recipe.external.len() as u64)
                    .checked_mul(core::mem::size_of::<Option<Value>>() as u64)?,
            )?
            .checked_add(1024)?;
        let physical = metadata
            .checked_add(raw_bytes)?
            .checked_add(demand.persistent_bytes)?
            .checked_add(normalization.temporary_bytes)?;
        temporary = temporary.max(physical);
        let native_nodes = (fields.len() as u64)
            .checked_mul(5)?
            .checked_add(metadata_nodes)?;
        if native_nodes > nodes {
            return None;
        }
        let guarded = recipe
            .fields
            .iter()
            .zip(fields.iter())
            .all(|(field, plan)| {
                field.input_validation != InputValidation::Scan && plan.axes.iter().all(|&n| n != 0)
            });
        Some(Geometry {
            fields: field_storage,
            compute,
            comparison,
            temporary,
            nodes,
            native_nodes,
            cloned,
            max_output,
            max_elements,
            credit,
            guarded,
        })
    }
}

impl Invocation<'_, '_, '_> {
    pub(super) fn numeric_product_pack_helper(
        &mut self,
        site: usize,
        tag: GlobalHelper,
        args: [u64; 3],
    ) -> Result<Option<u64>, Error> {
        if tag == GlobalHelper::NumericProductPackFinish {
            return self.finish_numeric_product_pack(site, args);
        }
        let descriptor = self.descriptor;
        let m = descriptor.metadata();
        let (recipe, observed) = m
            .numeric_binary
            .prepared_pack(site)
            .ok_or_else(|| invalid("numeric output region outside source proof"))?;
        if tag != GlobalHelper::NumericProductPackPrepare
            || args != [self.arguments as u64, recipe.scalars.len() as u64, 0]
            || self.arguments.is_null()
            || self.argument_capacity < recipe.scalars.len()
            || self.state.consumed
            || self.numeric_product.is_some()
            || self.state.control.previous != Some(site as u32)
            || self.state.control.current != recipe.parent
        {
            return Err(invalid("numeric output region outside fresh exact entry"));
        }
        let call = m.calls[recipe.end as usize]
            .as_ref()
            .ok_or_else(|| invalid("numeric output region lacks constructor"))?;
        if !call.supports_canonical_numeric_pack()
            || self.worker.is_some()
            || self.state.scalar_path.is_some()
            || self.numeric_prepaid.is_some()
            || self.has_uninventoried_private_owners()
            || recipe.sites.iter().any(|&at| {
                let v = &m.visits[at as usize];
                v.progress != Progress::Normal
                    || v.complete
                    || v.arithmetic
                    || v.reject
                    || v.integrity
                    || m.map_admission.group(at as usize).is_some()
            })
        {
            return Ok(Some(0));
        }
        let mut words = [0u64; MAX_INPUTS];
        for (index, (at, _)) in recipe.scalars.iter().enumerate() {
            words[*at] = self.read_borrowed_word(index)?;
        }
        let memory = self.state.library.memory_budget();
        let mut current = GeometryInputs {
            dimensions: [[1; 2]; MAX_INPUTS],
            retained_bytes: [0; MAX_INPUTS],
        };
        for (at, &id) in recipe.external.iter().enumerate() {
            let ty = &m.plan.values()[id.get() as usize];
            if ty.scalar_kind() == Some(NativeScalarKind::F64) {
                if f64::from_bits(words[at]).is_nan() {
                    return Ok(Some(0));
                }
                continue;
            }
            let Some(value) = self
                .state
                .arena
                .native_entry_preview(id.get(), &self.state.control.work)?
            else {
                return Ok(Some(0));
            };
            if value.schema() != ty.schema() || value.schema_key() != ty.schema_key() {
                return Ok(Some(0));
            }
            let Some(bytes) = value.memory_budget_retained_bytes(&memory) else {
                return Ok(Some(0));
            };
            let Some(axes) = dims(value, ty.definition()) else {
                return Ok(Some(0));
            };
            current.dimensions[at] = axes;
            current.retained_bytes[at] = bytes;
        }
        if recipe.fields.len() > MAX_OUTPUTS {
            return Err(invalid("numeric output exceeds admitted field count"));
        }
        let cached = observed.get();
        let local;
        let geometry = if let Some((_, geometry)) = cached.filter(|(key, _)| *key == current) {
            geometry
        } else {
            let Some(geometry) = m.derive_pack_geometry(recipe, call, &current) else {
                return Ok(Some(0));
            };
            if cached.is_none() {
                let _ = observed.get_or_init(|| (current, geometry.clone()));
            }
            local = geometry;
            &local
        };
        let Geometry {
            compute,
            comparison,
            temporary,
            nodes,
            native_nodes,
            cloned,
            max_output,
            max_elements,
            credit,
            guarded,
            ..
        } = *geometry;
        let fields = &geometry.fields[..recipe.fields.len()];
        // The selected factory still binds this invocation's constructor.
        // No stored geometry can by itself publish a value or spend a claim.
        let Some(constructor) = call.bind_f64_matrix_pack(recipe.field_order.len(), |i| {
            let at = *recipe.field_order.get(i)?;
            let field = recipe.fields.get(at)?;
            let [rows, columns, _] = fields.get(at)?.axes;
            Some((m.types[field.output.get() as usize].schema, [rows, columns]))
        }) else {
            return Ok(Some(0));
        };
        let caps = self.limits;
        if !fits(max_elements, caps.max_output_elements)
            || !fits(max_output, caps.max_output_bytes)
            || !fits(temporary, caps.max_temporary_bytes)
            || !fits(nodes, caps.max_retained_nodes)
            || !fits(cloned, caps.max_cloned_bytes)
            || !fits(compute, caps.max_compute_work)
            || !fits(comparison, caps.max_comparison_work)
            || !fits(0, caps.max_scalar_instructions)
            || !fits(0, caps.max_transfer_bytes)
            || !fits(0, caps.max_storage_buffer_bytes)
            || caps.max_storage_bindings.is_none()
            || self
                .state
                .control
                .work
                .limit()
                .saturating_sub(self.state.control.work.used())
                < credit
            || self
                .state
                .library
                .unscoped_remaining()
                .is_none_or(|(w, c)| w < credit || comparison.checked_mul(3).is_none_or(|n| c < n))
        {
            return Ok(Some(0));
        }
        let Some(prior) = self.retained_caller_geometry(site)? else {
            return Ok(Some(0));
        };
        if prior
            .live_bytes
            .checked_add(temporary)
            .is_none_or(|n| !fits(n, caps.max_temporary_bytes))
            || prior
                .live_nodes
                .checked_add(nodes)
                .is_none_or(|n| !fits(n, caps.max_retained_nodes))
        {
            return Ok(Some(0));
        }
        let reservation = match memory.reserve_capacity(temporary) {
            Ok(v) => v,
            Err(mech_core::MemoryRuntimeError::BudgetExceeded { .. }) => return Ok(Some(0)),
            Err(e) => return Err(e.into()),
        };
        let probe = match memory.reserve_nodes(nodes) {
            Ok(v) => v,
            Err(mech_core::MemoryRuntimeError::BudgetExceeded { .. }) => return Ok(Some(0)),
            Err(e) => return Err(e.into()),
        };
        drop(probe);
        let held_nodes = memory.reserve_nodes(native_nodes)?;
        self.state.control.work.charge(
            crate::native_artifact::NativeExecutionPhase::Node(
                m.plan.blocks()[site].origin().node(),
            ),
            compute,
        )?;
        self.state
            .library
            .charge(0, comparison)
            .map_err(|error| Error::Collection {
                origin: m.plan.blocks()[site].origin(),
                error,
            })?;
        let mut inputs = [NumericProductLeaf::default(); MAX_INPUTS];
        for (at, &id) in recipe.external.iter().enumerate() {
            if m.plan.values()[id.get() as usize].scalar_kind() == Some(NativeScalarKind::F64) {
                inputs[at].scalar = words[at];
                continue;
            }
            // The invocation owns the original arena values throughout this
            // synchronous loan. Both visit and helper reject interleaving
            // before any slot changes. Finish consumes the loan before
            // publishing, and no borrowed input address escapes the frames.
            let value = self
                .state
                .arena
                .borrow_current(id.get(), &mut self.state.control.work)?;
            if value.validate_against(&m.schemas).is_err() {
                return Ok(Some(0));
            }
            let Some(bank) = cells(value) else {
                return Ok(Some(0));
            };
            if !guarded && bank.iter().any(|v| v.to_f64().is_nan()) {
                return Ok(Some(0));
            }
            inputs[at] = NumericProductLeaf {
                pointer: bank.as_ptr() as u64,
                mode: 1,
                scalar: bank.first().map_or(0, |v| v.to_f64().to_bits()),
            };
        }
        let mut frames = Vec::with_capacity(fields.len() * 2);
        frames.resize(fields.len(), NumericProductFrame::default());
        let mut banks = Vec::with_capacity(fields.len());
        for (index, ((field, indexes), plan)) in recipe
            .fields
            .iter()
            .zip(&recipe.field_inputs)
            .zip(fields.iter())
            .enumerate()
        {
            let bank = vec![
                F64Bits::from_bits(0);
                usize::try_from(plan.count)
                    .map_err(|_| invalid("numeric output length changed"))?
            ];
            let frame = &mut frames[index];
            for (local, &global) in indexes.iter().enumerate() {
                let mut input = inputs[global];
                if input.mode != 0 {
                    input.mode = plan.modes[local];
                }
                frame.leaves[local] = input;
            }
            let [left, right] = field
                .physical_roots()
                .ok_or_else(|| invalid("numeric output product roots changed"))?;
            frame.product = NumericBinaryFrame {
                left: frame.leaves[left].pointer,
                right: frame.leaves[right].pointer,
                output: 0,
                count: plan.count,
                columns: plan.axes[1],
                inner: plan.axes[2],
                left_mode: 1,
                right_mode: 1,
                left_scalar: 0,
                right_scalar: 0,
            };
            banks.push(bank);
        }
        #[cfg(all(test, feature = "canonical-native-program"))]
        {
            let mut present = false;
            for &value in &recipe.elided_values {
                present |= self
                    .state
                    .arena
                    .native_entry_preview(value, &self.state.control.work)?
                    .is_some();
            }
            super::super::composition_tests::observe::product_output_region(
                site,
                banks.iter().map(Vec::len).collect(),
                present,
            );
        }
        let mut loan = Box::new(Loan {
            frames,
            site,
            output: recipe.output.get(),
            epoch: self.state.control.visits,
            cells: banks,
            constructor,
            reservation,
            _nodes: held_nodes,
        });
        // Grant mutable pointers from the final owners, after their last move.
        for (frame, bank) in loan.frames.iter_mut().zip(&mut loan.cells) {
            frame.product.output = bank.as_mut_ptr() as u64;
        }
        loan.frames.extend_from_within(..);
        let pointer = loan.frames.as_ptr() as u64;
        self.numeric_product = Some(Box::new(Pending::Pack(loan)));
        Ok(Some(pointer))
    }
    fn finish_numeric_product_pack(
        &mut self,
        site: usize,
        args: [u64; 3],
    ) -> Result<Option<u64>, Error> {
        let mut pending = self
            .numeric_product
            .take()
            .ok_or_else(|| invalid("numeric output finish without loan"))?;
        let Pending::Pack(loan) = pending.as_mut() else {
            return Err(invalid("numeric output finish has another loan kind"));
        };
        let m = self.descriptor.metadata();
        let recipe = m
            .numeric_binary
            .pack(site)
            .ok_or_else(|| invalid("numeric output finish lost source proof"))?;
        let (frames, sealed) = loan.frames.split_at(loan.frames.len() / 2);
        if site != loan.site
            || self.state.control.previous != Some(site as u32)
            || self.state.consumed
            || self.state.control.visits != loan.epoch
            || self.state.control.current != recipe.parent
            || loan.output != recipe.output.get()
            || args[0] != frames.as_ptr() as u64
            || args[1] != frames.len() as u64
            || args[2] > 1
            || frames != sealed
            || frames.len() != recipe.fields.len()
            || frames.len() != loan.cells.len()
            || loan.reservation.budget() != self.state.library.memory_budget()
            || frames.iter().zip(&mut loan.cells).any(|(frame, bank)| {
                frame.product.output != bank.as_mut_ptr() as u64
                    || frame.product.count != bank.len() as u64
            })
        {
            return Err(invalid(
                "numeric output finish differs from sealed current loan",
            ));
        }
        if args[2] == 1 {
            return Ok(Some(0));
        }
        let Pending::Pack(mut loan) = *pending else {
            unreachable!("numeric output loan validated");
        };
        // Explicit checked late-decline response2 differs from cancellation0.
        // The generated success continuation can replay a fresh resource refusal.
        let banks = &mut loan.cells;
        let Some(value) = loan.constructor.finish(
            |index| {
                let bank = banks.get_mut(*recipe.field_order.get(index)?)?;
                Some(std::mem::take(bank).into_boxed_slice())
            },
            &mut loan.reservation,
        ) else {
            return Ok(Some(2));
        };
        if value.schema_key() != m.types[loan.output as usize].key {
            return Err(invalid("numeric output aggregate schema differs"));
        }
        self.state
            .arena
            .put(loan.output, &value, &mut self.state.control.work)?;
        self.state.control.previous = Some(recipe.end);
        self.state.consumed = true;
        Ok(Some(1))
    }
}
