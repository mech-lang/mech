//! The exact prepared text queries can publish directly to a native U64 lane.
use super::{InvokeError, NativePreparedLibraryCall, finite_limits};
use crate::native_artifact::NativeCollectionPrimitive as Primitive;
use crate::resident::{
    budget::{
        NativeLibraryWorkBudget, checked_u64, native_turn_plan_cache::NativeProjectionIndexContext,
    },
    pure_text,
};
use mech_core::{
    IntegerWidth, MemoryBudgetLimits, MemoryObjectOwner, MemoryPlanError, ResourceDemand,
    SchemaBody, Value, ValueData, first_call_memory_budget_violation,
};

impl NativePreparedLibraryCall {
    pub fn supports_joined_text_word(&self) -> bool {
        let arity = match self.template.primitive() {
            Primitive::JoinedLength => 1,
            Primitive::JoinedFirstPosition => 2,
            _ => return false,
        };
        self.template.inputs().len() == arity
            && self.template.inputs().iter().all(|schema| {
                schema.body() == &SchemaBody::String && schema.dimension_parameters().is_empty()
            })
            && self.template.output().body() == &SchemaBody::UnsignedInteger(IntegerWidth::W64)
            && self.template.output().dimension_parameters().is_empty()
    }

    /// The caller proves the current visit and its native scalar lane. The
    /// borrowed inputs must already belong to this invocation's memory budget.
    pub fn joined_text_word(
        &self,
        source: &Value,
        order: Option<&Value>,
        limits: MemoryBudgetLimits,
        work: &NativeLibraryWorkBudget,
        mut demand: ResourceDemand,
    ) -> Result<u64, InvokeError> {
        let node = self.template.origin().node();
        finite_limits(node, limits).map_err(InvokeError::Binding)?;
        let arity = 1 + usize::from(order.is_some());
        if !self.supports_joined_text_word() || arity != self.template.inputs().len() {
            return Err(InvokeError::InvalidInput);
        }
        let mech_core::ResolvedOperationContract::Declared(contract) = self.template.contract()
        else {
            return Err(InvokeError::InvalidInput);
        };
        let memory = work.memory_budget();
        let mut texts = [""; 2];
        for (index, value) in core::iter::once(source).chain(order).enumerate() {
            if value.schema() != contract.inputs[index].schema
                || value.schema_key() != self.input_keys[index]
                || !value.shape().parameter_values().is_empty()
            {
                return Err(InvokeError::InvalidInput);
            }
            value
                .validate_against(&self.schemas)
                .map_err(|_| InvokeError::InvalidInput)?;
            let ValueData::String(text) = value.data() else {
                return Err(InvokeError::InvalidInput);
            };
            let bytes = value
                .memory_budget_retained_bytes(&memory)
                .ok_or(InvokeError::UnadmittedValue)?;
            let nodes = value
                .memory_budget_retained_nodes(&memory)
                .ok_or(InvokeError::UnadmittedValue)?;
            if index == 0 || !core::ptr::eq(value, source) {
                demand.turn_peak_bytes = add(demand.turn_peak_bytes, bytes)?;
                demand.retained_nodes = add(demand.retained_nodes, nodes)?;
            }
            texts[index] = text;
        }
        const WORD_BYTES: u64 = size_of::<u64>() as u64;
        demand.output_elements = add(demand.output_elements, 1)?;
        demand.turn_peak_bytes = add(demand.turn_peak_bytes, WORD_BYTES)?;
        demand.retained_nodes = add(demand.retained_nodes, 1)?;
        let check_capacity = |demand| {
            if let Some(violation) = first_call_memory_budget_violation(
                MemoryObjectOwner::NodeOutput { node, port: 0 },
                demand,
                WORD_BYTES,
                0,
                limits,
            ) {
                return Err(InvokeError::Plan(MemoryPlanError::TargetLimitExceeded {
                    violation,
                }));
            }
            Ok(())
        };
        work.with_call_limits(
            limits.max_compute_work.unwrap(),
            limits.max_comparison_work.unwrap(),
            || {
                let context = NativeProjectionIndexContext::new(work, limits, demand);
                check_capacity(demand)?;
                context.charge(add(self.lookup_work, 128)?, 1)?;
                let charge = |units| -> Result<(), InvokeError> {
                    Ok(context.charge(checked_u64(units)?, 0)?)
                };
                let reserve = |bytes| -> Result<_, InvokeError> {
                    let bytes = checked_u64(bytes)?;
                    let mut live = demand;
                    live.turn_peak_bytes = add(live.turn_peak_bytes, bytes)?;
                    live.cloned_bytes = add(live.cloned_bytes, bytes)?;
                    check_capacity(live)?;
                    let copy_work = bytes.checked_mul(8).ok_or(InvokeError::InvalidInput)?;
                    context.charge(copy_work, 0)?;
                    Ok(Some(memory.reserve_capacity(bytes)?))
                };
                if order.is_some() {
                    pure_text::joined_first_position(texts[0], texts[1], charge, reserve)
                } else {
                    pure_text::joined_length(texts[0], charge, reserve).map(|(length, _)| length)
                }
            },
        )?
    }
}

fn add(left: u64, right: u64) -> Result<u64, InvokeError> {
    left.checked_add(right).ok_or(InvokeError::InvalidInput)
}
