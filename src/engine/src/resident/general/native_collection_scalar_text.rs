//! The selected once-only U64-to-String call has a fixed input layout and a
//! result bounded by the decimal width of U64. Its native word need not first
//! become an allocated scalar snapshot.
use super::{NativePreparedLibraryCall, bind_current, finite_limits};
use crate::memory_planner::{
    TurnMemoryFacts, apply_observed_turn_demand, plan_single_call_turn_memory,
};
use crate::native_artifact::NativeCollectionPrimitive;
use crate::resident::{budget, conversion, general::live, text_index};
use mech_core::{
    BuiltinScalarKind, ConversionMode, ConversionStep, IntegerWidth, ManagedMemoryBudget,
    MemoryBudgetLimits, MemoryObjectOwner, ResidentValueRef, ResourceDemand, ScalarConversion,
    SchemaBody, SchemaId, TargetMemoryProfile, Value, ValueDataDraft, execute_conversion_draft,
    snapshot::{SnapshotValidationContext, ValueDraft},
};

#[derive(Debug)]
pub(super) struct SourceCost {
    work: (u64, u64),
    policy: ResourceDemand,
    peak_bytes: u64,
    storage_bytes: u64,
    output_bytes: u64,
    input_capacity: u64,
    input_nodes: u64,
    output_schema: SchemaId,
}

const CONVERSION: ConversionStep = ConversionStep::Scalar(ScalarConversion::Builtin {
    source: BuiltinScalarKind::U64,
    target: BuiltinScalarKind::String,
    mode: ConversionMode::Explicit,
});

impl NativePreparedLibraryCall {
    pub(super) fn with_scalar_u64_text_cost(mut self) -> Self {
        self.scalar_u64_text = self.derive_scalar_u64_text_cost().map(Box::new);
        self
    }

    fn derive_scalar_u64_text_cost(&self) -> Option<SourceCost> {
        let template = &self.template;
        let [input] = template.inputs() else {
            return None;
        };
        if template.primitive() != NativeCollectionPrimitive::ScalarTextConversion
            || input.body() != &SchemaBody::UnsignedInteger(IntegerWidth::W64)
            || !input.dimension_parameters().is_empty()
            || template.output().body() != &SchemaBody::String
            || !template.output().dimension_parameters().is_empty()
            || self.binding_nodes != 0
        {
            return None;
        }
        let bound = bind_current(
            &self.schemas,
            template.clone(),
            self.factory,
            Some(self.binding_metadata()),
            &[&[]],
            &[],
            None,
            TargetMemoryProfile::current_resident_cpu().ok()?.limits,
        )
        .ok()?;
        let context = SnapshotValidationContext::with_shared_schemas(&self.schemas);
        let memory = ManagedMemoryBudget::new(u64::MAX);
        let widest = ValueDraft {
            schema: bound.inputs().first()?.schema_id,
            shape_values: Box::new([]),
            data: ValueDataDraft::U64(u64::MAX),
        }
        .finalize(&context)
        .ok()?;
        let input_capacity = widest.memory_budget_admission_bytes(&memory).ok()?;
        let mut input_funds = memory.reserve_capacity(input_capacity).ok()?;
        let input = Some(widest.into_memory_budget(&mut input_funds).ok()?);
        drop(input_funds);
        let mut facts = TurnMemoryFacts::default();
        let node = template.origin().node();
        live::facts_with_indexed_into(
            bound.memory_plan(),
            node,
            &[ResidentValueRef::Snapshot(core::slice::from_ref(&input))],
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
        let kernel = conversion::u64_text_cost(input.as_ref()?, &self.schemas).ok()?.resource_demand();
        let work = (
            self.binding_work
                .checked_add(bound.invocation_metadata_bytes)?
                .checked_add(facts.additional_demand.work.compute)?
                .checked_add(kernel.work.compute)?,
            facts
                .additional_demand
                .work
                .comparison
                .checked_add(kernel.work.comparison)?,
        );
        let base = plan_single_call_turn_memory(bound.memory_plan(), node, &facts).ok()?;
        let turn = apply_observed_turn_demand(base, kernel, None).ok()?;
        if !turn.budget_violations.is_empty() {
            return None;
        }

        let candidate = turn
            .demand
            .turn_peak_bytes
            .max(turn.call.as_ref()?.outputs.first()?.value.payload.required_bytes)
            .checked_add(Value::memory_budget_claim_metadata_bytes())?;
        let reservation = bound.invocation_metadata_bytes.checked_add(candidate)?;
        let mut policy = turn.demand;
        policy.turn_peak_bytes = policy
            .turn_peak_bytes
            .max(bound.invocation_metadata_bytes)
            .checked_add(self.binding_bytes)?;
        policy.work.compute = policy.work.compute.max(work.0);
        policy.work.comparison = policy.work.comparison.max(work.1);
        Some(SourceCost {
            work,
            policy,
            peak_bytes: self.binding_bytes
                .checked_add(budget::payload::native_scope_metadata_bytes())?
                .checked_add(reservation)?,
            storage_bytes: turn.storage_buffer_bytes,
            output_bytes: turn.output_bytes,
            input_capacity,
            input_nodes: memory.retained_nodes(),
            output_schema: bound.output().schema_id,
        })
    }

    pub fn supports_scalar_u64_text_word(&self) -> bool {
        self.scalar_u64_text.is_some()
    }

    /// Use the fixed input geometry and conservative output envelope. If
    /// that envelope cannot be admitted, the original ordered call reports
    /// its precise failure. The caller still owns the original site visit and
    /// commits the resulting canonical String through the ordinary arena put.
    pub fn try_scalar_u64_text_word(
        &self,
        word: u64,
        scalar_bytes: u64,
        native_work_limit: u64,
        limits: MemoryBudgetLimits,
        work: &budget::NativeLibraryWorkBudget,
    ) -> Option<Value> {
        let cost = self.scalar_u64_text.as_ref()?;
        let node = self.template.origin().node();
        if scalar_bytes < cost.input_capacity
            || work.is_worker_budget()
            || text_index::has_index_scope()
            || text_index::live_demand() != (0, 0)
            || finite_limits(node, limits).is_err()
            || mech_core::first_call_memory_budget_violation(
                MemoryObjectOwner::NodeOutput { node, port: 0 },
                cost.policy,
                cost.output_bytes,
                cost.storage_bytes,
                limits,
            )
            .is_some()
        {
            return None;
        }
        let compute = Self::scalar_argument_setup_work(scalar_bytes)?.checked_add(cost.work.0)?;
        let (remaining, comparisons) = work.unscoped_remaining()?;
        if compute > remaining
            || cost.work.1 > comparisons
            || work.used().0.checked_add(compute)? > native_work_limit
        {
            return None;
        }
        // The ordinary input snapshot and all call owners would fit even
        // alongside the existing invocation state. Transfer only the real
        // String out of that same budget and release the rest.
        let memory = work.memory_budget();
        let mut funds = memory
            .reserve_capacity(scalar_bytes.max(cost.peak_bytes.checked_add(cost.input_capacity)?))
            .ok()?;
        let _input = memory.reserve_nodes(cost.input_nodes).ok()?;
        let result = ValueDraft {
            schema: cost.output_schema,
            shape_values: Box::new([]),
            data: execute_conversion_draft(ValueDataDraft::U64(word), &CONVERSION).ok()?,
        }
        .finalize(&SnapshotValidationContext::with_shared_schemas(&self.schemas))
        .ok()?
        .into_memory_budget(&mut funds)
        .ok()?;
        work.charge(compute, cost.work.1).ok()?;
        Some(result)
    }
}
