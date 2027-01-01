//! Fixed F64 input and output shapes make the cold power call's entire resource
//! schedule independent of its two words. Derive it from the selected binding.
use super::{NativePreparedLibraryCall, bind_current, finite_limits};
use crate::memory_planner::{
    TurnMemoryFacts, apply_observed_turn_demand, plan_single_call_turn_memory,
};
use crate::native_artifact::NativeCollectionPrimitive;
use crate::resident::{budget, general::live, numeric, text_index};
use mech_core::{
    FloatWidth, ManagedMemoryBudget, MemoryBudgetLimits, MemoryObjectOwner, ResidentValueRef,
    ResourceDemand, SchemaBody, SchemaId, TargetMemoryProfile, Value, ValueDataDraft,
    snapshot::{F64Bits, SnapshotValidationContext, ValueDraft},
};

#[derive(Debug)]
pub(super) struct SourceCost {
    compute: u64,
    policy: ResourceDemand,
    storage_bytes: u64,
    peak_bytes: u64,
    first_input_bytes: u64,
    input_capacity: u64,
    input_nodes: u64,
    output_schema: SchemaId,
}

impl NativePreparedLibraryCall {
    pub(super) fn with_scalar_power_cost(mut self) -> Self {
        self.scalar_power = self.derive_scalar_power_cost().map(Box::new);
        self
    }

    fn derive_scalar_power_cost(&self) -> Option<SourceCost> {
        let template = &self.template;
        if template.primitive() != NativeCollectionPrimitive::F64Power
            || template.inputs().len() != 2
            || self.binding_nodes != 0
            || !template
                .inputs()
                .iter()
                .chain([template.output()])
                .all(|schema| {
                    schema.body() == &SchemaBody::FloatingPoint(FloatWidth::W64)
                        && schema.dimension_parameters().is_empty()
                })
        {
            return None;
        }
        // This binds the real NativeHost factory and its memory declarations.
        // No source operand or arithmetic runs during preparation.
        let bound = bind_current(
            &self.schemas,
            template.clone(),
            self.factory,
            Some(self.binding_metadata()),
            &[&[], &[]],
            &[],
            None,
            TargetMemoryProfile::current_resident_cpu().ok()?.limits,
        )
        .ok()?;
        let node = template.origin().node();
        let memory = ManagedMemoryBudget::new(u64::MAX);
        let scalar = |schema| {
            ValueDraft {
                schema,
                shape_values: Box::new([]),
                data: ValueDataDraft::F64(F64Bits::from_bits(0)),
            }
            .finalize(&SnapshotValidationContext::with_shared_schemas(
                &self.schemas,
            ))
            .ok()
        };
        let mut inputs = [None, None];
        let mut first_input_bytes = 0;
        let mut input_capacity = 0;
        for (i, layout) in bound.inputs().iter().enumerate() {
            let raw = scalar(layout.schema_id)?;
            let bytes = raw.memory_budget_admission_bytes(&memory).ok()?;
            input_capacity = input_capacity.max(bytes);
            let mut reservation = memory.reserve_capacity(bytes).ok()?;
            inputs[i] = Some(raw.into_memory_budget(&mut reservation).ok()?);
            drop(reservation);
            if i == 0 {
                first_input_bytes = memory.used_bytes();
            }
        }
        let mut facts = TurnMemoryFacts::default();
        let arguments = inputs
            .each_ref()
            .map(|v| ResidentValueRef::Snapshot(std::slice::from_ref(v)));
        live::facts_with_indexed_into(
            bound.memory_plan(),
            node,
            &arguments,
            ResidentValueRef::Snapshot(&[None]),
            &self.schemas,
            &mut facts,
            |ordinal, value, descriptor, schemas, demand| {
                let layout = ordinal.map_or(bound.output(), |i| &bound.inputs()[i]);
                let entry = schemas
                    .entry(layout.schema_id)
                    .ok_or(mech_core::MemoryPlanError::DescriptorMismatch)?;
                live::footprint_with_schema_check(value, descriptor, entry, demand, &mut |_, _| {
                    Ok(())
                })
            },
        )
        .ok()?;
        let kernel = numeric::scalar_power_demand(template.output().body()).ok()?;
        let compute = self
            .binding_work
            .checked_add(bound.invocation_metadata_bytes)?
            .checked_add(facts.additional_demand.work.compute)?
            .checked_add(kernel.work.compute)?;
        let base = plan_single_call_turn_memory(bound.memory_plan(), node, &facts).ok()?;
        let turn = apply_observed_turn_demand(base, kernel, None).ok()?;
        if !turn.budget_violations.is_empty()
            || kernel.work.comparison != 0
            || facts.additional_demand.work.comparison != 0
        {
            return None;
        }
        let output_schema = bound.output().schema_id;
        let published = scalar(output_schema)?
            .memory_budget_admission_bytes(&memory)
            .ok()?;
        let candidate = turn
            .demand
            .turn_peak_bytes
            .max(
                turn.call
                    .as_ref()?
                    .outputs
                    .first()?
                    .value
                    .payload
                    .required_bytes,
            )
            .checked_add(Value::memory_budget_claim_metadata_bytes())?;
        let reservation = bound.invocation_metadata_bytes.checked_add(candidate)?;
        // The ordinary scope transfers the published owner out of this same reservation.
        if published > reservation {
            return None;
        }
        let peak_bytes = memory
            .used_bytes()
            .checked_add(self.binding_bytes)?
            .checked_add(budget::payload::native_scope_metadata_bytes())?
            .checked_add(reservation)?;
        let (mut policy, _) = self.f64_matrix_source_bound(2, 1, 1)?;
        policy.work.scalar_instructions = turn.demand.work.scalar_instructions;
        policy.storage_bindings = turn.demand.storage_bindings;
        policy.transfer_bytes = turn.demand.transfer_bytes;
        Some(SourceCost {
            compute,
            policy,
            peak_bytes,
            storage_bytes: turn.storage_buffer_bytes,
            first_input_bytes,
            input_capacity,
            input_nodes: memory.retained_nodes(),
            output_schema,
        })
    }

    /// Work to create, validate, import and retire one native scalar argument.
    pub fn scalar_argument_setup_work(scalar_bytes: u64) -> Option<u64> {
        scalar_bytes.checked_mul(8)?.checked_add(128)
    }

    /// Whether this immutable selection has a proved single-visit word route.
    pub fn supports_scalar_f64_power_words(&self) -> bool {
        self.scalar_power.is_some()
    }

    /// The caller proves the current once-only source site and still publishes
    /// through its usual checked arena slot. A miss spends no invocation work.
    pub fn try_scalar_f64_power_words(
        &self,
        words: [u64; 2],
        scalar_bytes: u64,
        native_work_limit: u64,
        limits: MemoryBudgetLimits,
        work: &budget::NativeLibraryWorkBudget,
    ) -> Option<Value> {
        let cost = self.scalar_power.as_ref()?;
        let node = self.template.origin().node();
        if scalar_bytes < cost.input_capacity
            || work.is_worker_budget()
            || text_index::has_index_scope()
            || text_index::live_demand() != (0, 0)
            || finite_limits(node, limits).is_err()
            || mech_core::first_call_memory_budget_violation(
                MemoryObjectOwner::NodeOutput { node, port: 0 },
                cost.policy,
                cost.policy.persistent_bytes,
                cost.storage_bytes,
                limits,
            )
            .is_some()
        {
            return None;
        }
        let compute = Self::scalar_argument_setup_work(scalar_bytes)?
            .checked_mul(2)?
            .checked_add(cost.compute)?;
        let (remaining, _) = work.unscoped_remaining()?;
        if compute > remaining || work.used().0.checked_add(compute)? > native_work_limit {
            return None;
        }
        // Credit the original maximum simultaneous claims, including both
        // input owners, before forming the result. Transfer the real output
        // out of that reservation just as the ordinary publication would.
        let memory = work.memory_budget();
        let peak = cost
            .peak_bytes
            .max(cost.first_input_bytes.checked_add(scalar_bytes)?);
        let mut bytes = memory.reserve_capacity(peak).ok()?;
        let _inputs = memory.reserve_nodes(cost.input_nodes).ok()?;
        let result =
            numeric::scalar_f64_power(F64Bits::from_bits(words[0]), F64Bits::from_bits(words[1]));
        let result = ValueDraft {
            schema: cost.output_schema,
            shape_values: Box::new([]),
            data: ValueDataDraft::F64(result),
        }
        .finalize(&SnapshotValidationContext::with_shared_schemas(
            &self.schemas,
        ))
        .ok()?
        .into_memory_budget(&mut bytes)
        .ok()?;
        work.charge_compute_with_limit(compute, native_work_limit)
            .ok()?;
        Some(result)
    }
}
