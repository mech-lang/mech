use std::borrow::Cow;
use std::collections::BTreeMap;

use mech_core::{
    AllocationPlan, ArenaPlan, CallFootprints, CurrentMemoryFootprint, MemoryBudgetLimits, MemoryBudgetViolation,
    MemoryObjectOwner, MemoryPlanError, NodeId, PortDirection, RegionAccessPlan, ResourceDemand,
    TransactionRequirement,
};

use super::{ProgramMemoryPlan, checked_demand_add, place_allocations};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TurnMemoryFacts {
    pub resolved_regions: BTreeMap<(NodeId, u16), RegionAccessPlan>,
    pub resolved_footprints: BTreeMap<(NodeId, PortDirection, u16), CurrentMemoryFootprint>,
    /// The value retained until publication, distinct from the candidate.
    pub published_footprints: BTreeMap<(NodeId, u16), CurrentMemoryFootprint>,
    pub additional_demand: ResourceDemand,
    /// A complete concrete executor estimate for this turn. Each component
    /// replaces a weaker declaration by maximum rather than being added to
    /// the same operation twice.
    pub observed_demand: Option<ResourceDemand>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TurnMemoryPlan {
    pub node: NodeId,
    /// Concrete facts are retained so admission can refine the candidate
    /// without falling back to activation-time input footprints.
    pub facts: TurnMemoryFacts,
    pub call: Option<mech_core::CallMemoryPlan>,
    pub allocations: Box<[AllocationPlan]>,
    pub arenas: Box<[ArenaPlan]>,
    pub transactions: Box<[TransactionRequirement]>,
    pub demand: ResourceDemand,
    pub output_bytes: u64,
    pub storage_buffer_bytes: u64,
    pub budget_limits: MemoryBudgetLimits,
    pub budget_violations: Box<[MemoryBudgetViolation]>,
    /// Scoped independently owned String-index storage already included in
    /// facts.additional_demand. Lazy growth is reconciled at each permit.
    #[cfg(feature = "resident-artifact")]
    pub(crate) resident_text_index_baseline: (u64, u64),
}

pub fn plan_turn_memory(
    plan: &ProgramMemoryPlan,
    node: NodeId,
    facts: &TurnMemoryFacts,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    plan_turn_memory_with_facts(plan, node, Cow::Borrowed(facts))
}

fn plan_turn_memory_with_facts(
    plan: &ProgramMemoryPlan,
    node: NodeId,
    facts: Cow<'_, TurnMemoryFacts>,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    derive_turn_memory(
        TurnPlanSource::program(plan, node),
        node,
        facts,
    )
}

/// Borrow one already-bound call as the same program projection used by the
/// general planner. This stores no current facts, permission or reservation.
/// Only its scratch owners acquire the caller's real source node, exactly as
/// in the former owned one-call ProgramMemoryPlan.
#[cfg(any(
    all(test, feature = "string"),
    all(
        feature = "native-artifact",
        any(
            feature = "pure_text",
            feature = "map_ops",
            feature = "sequence_buffers"
        )
    )
))]
pub(crate) fn plan_single_call_turn_memory(
    call: &mech_core::CallMemoryPlan,
    node: NodeId,
    facts: &TurnMemoryFacts,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    derive_turn_memory(
        TurnPlanSource {
            values: &[],
            call: Some(call),
            allocations: &call.allocations,
            budget_limits: call.target.limits,
            budget_violations: &[],
            scratch_node: Some(node),
        },
        node,
        Cow::Borrowed(facts),
    )
}

// A borrowed projection of the existing semantic plan, not another planning
// algorithm or execution authority. Every current footprint and finite check
// below remains shared by ordinary programs and one selected native call.
struct TurnPlanSource<'a> {
    values: &'a [super::ValueMemoryPlan],
    call: Option<&'a mech_core::CallMemoryPlan>,
    allocations: &'a [AllocationPlan],
    budget_limits: MemoryBudgetLimits,
    budget_violations: &'a [MemoryBudgetViolation],
    scratch_node: Option<NodeId>,
}
impl<'a> TurnPlanSource<'a> {
    fn program(plan: &'a ProgramMemoryPlan, node: NodeId) -> Self {
        Self {
            values: &plan.values,
            call: plan.call_for_node(node),
            allocations: &plan.allocations,
            budget_limits: plan.budget_limits,
            budget_violations: &plan.budget_violations,
            scratch_node: None,
        }
    }

    fn scoped_owner<'owner>(&self, owner: &'owner MemoryObjectOwner) -> Cow<'owner, MemoryObjectOwner> {
        if let (Some(node), MemoryObjectOwner::NodeScratch { ordinal, .. }) =
            (self.scratch_node, owner)
        {
            Cow::Owned(MemoryObjectOwner::NodeScratch {
                node,
                ordinal: *ordinal,
            })
        } else {
            Cow::Borrowed(owner)
        }
    }
    fn scoped_allocation(&self, allocation: &AllocationPlan) -> AllocationPlan {
        let mut allocation = allocation.clone();
        if let (Some(node), MemoryObjectOwner::NodeScratch { node: owner, .. }) =
            (self.scratch_node, &mut allocation.owner)
        {
            *owner = node;
        }
        allocation
    }
}

fn derive_turn_memory(
    plan: TurnPlanSource<'_>,
    node: NodeId,
    facts: Cow<'_, TurnMemoryFacts>,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    let value_transactions = plan
        .values
        .iter()
        .filter(|value| value_transaction_node(value) == Some(node))
        .map(|value| value.transaction)
        .collect::<Vec<_>>();
    let allocations = select_turn_allocations(&plan, node, &value_transactions);
    derive_selected_turn_memory(plan, node, facts, allocations, value_transactions)
}

fn value_transaction_node(value: &super::ValueMemoryPlan) -> Option<NodeId> {
    if value.transaction != TransactionRequirement::None
        && matches!(
            value.class,
            super::PlannedValueClass::State | super::PlannedValueClass::PublishedOutput
        )
    {
        value.producer
    } else {
        None
    }
}

fn select_turn_allocations(
    plan: &TurnPlanSource<'_>,
    node: NodeId,
    value_transactions: &[TransactionRequirement],
) -> Vec<AllocationPlan> {
    let call_transactions = plan
        .call
        .map(|call| call.transactions.as_ref())
        .unwrap_or_default();
    let mut transaction_objects = value_transactions
        .iter()
        .chain(call_transactions)
        .filter_map(|transaction| transaction_stage(*transaction))
        .collect::<Vec<_>>();
    transaction_objects.sort_unstable();
    let mut port_objects = plan
        .call
        .into_iter()
        .flat_map(|call| call.inputs.iter().chain(call.outputs.iter()))
        .map(|port| port.object)
        .collect::<Vec<_>>();
    port_objects.sort_unstable();

    // Each call refers to only a small part of the whole program. Sort its
    // local IDs for membership checks and collect both owner lists in one pass
    // without building separate allocation trees for every operation.
    let mut port_owners = Vec::with_capacity(port_objects.len());
    let mut transaction_owners = Vec::with_capacity(transaction_objects.len());
    let dense_owner = |object: &mech_core::MemoryObjectId| {
        let allocation = plan.allocations.get(object.get() as usize)?;
        (allocation.id == *object).then(|| plan.scoped_owner(&allocation.owner))
    };
    // Program allocations normally have dense IDs. Check every requested ID
    // against its actual slot and keep the scan for projected/sparse layouts.
    port_owners.extend(port_objects.iter().map_while(dense_owner));
    transaction_owners.extend(transaction_objects.iter().map_while(dense_owner));
    if port_owners.len() != port_objects.len()
        || transaction_owners.len() != transaction_objects.len()
    {
        port_owners.clear();
        transaction_owners.clear();
        for allocation in plan.allocations {
            if port_objects.binary_search(&allocation.id).is_ok() {
                port_owners.push(plan.scoped_owner(&allocation.owner));
            }
            if transaction_objects.binary_search(&allocation.id).is_ok() {
                transaction_owners.push(plan.scoped_owner(&allocation.owner));
            }
        }
    }
    port_owners.sort_unstable();
    transaction_owners.sort_unstable();
    plan.allocations
        .iter()
        .filter(|allocation| {
            let owner = plan.scoped_owner(&allocation.owner);
            owner_node(&owner) == Some(node)
                || port_objects.binary_search(&allocation.id).is_ok()
                || (allocation.role == mech_core::AllocationRole::VariablePayload
                    && port_owners.binary_search(&owner).is_ok())
                || transaction_objects.binary_search(&allocation.id).is_ok()
                || (allocation.role == mech_core::AllocationRole::TransactionStage
                    && transaction_owners.binary_search(&owner).is_ok())
        })
        .map(|allocation| plan.scoped_allocation(allocation))
        .collect()
}

fn derive_selected_turn_memory(
    plan: TurnPlanSource<'_>,
    node: NodeId,
    facts: Cow<'_, TurnMemoryFacts>,
    mut allocations: Vec<AllocationPlan>,
    value_transactions: Vec<TransactionRequirement>,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    let mut transactions = Vec::new();
    let mut demand = facts.additional_demand;
    let mut output_bytes = 0_u64;
    let mut turn_call = None;
    if let Some(call) = plan.call {
        let mut regions = Cow::Borrowed(call.output_regions.as_ref());
        for (ordinal, region) in call.output_regions.iter().enumerate() {
            if let Some(actual) = facts.resolved_regions.get(&(node, ordinal as u16))
                && actual != region
            {
                regions.to_mut()[ordinal] = actual.clone();
            }
        }
        let resolved_call =
            derive_node_turn_call(call, &regions, node, &facts, call.implementation_memory)?;
        refresh_turn_allocations(&mut allocations, call, &resolved_call, node, &facts)?;
        demand = checked_demand_add(demand, resolved_call.demand)?;
        transactions.extend_from_slice(&call.transactions);
        for deferred in &call.deferred_witnesses {
            if deferred.stage != mech_core::MemoryWitnessStage::Turn {
                continue;
            }
            let Some(footprint) =
                facts
                    .resolved_footprints
                    .get(&(node, deferred.direction, deferred.port))
            else {
                return Err(MemoryPlanError::MissingFootprintWitness {
                    stage: mech_core::MemoryWitnessStage::Turn,
                });
            };
            if deferred.direction == PortDirection::Input {
                let input = call
                    .inputs
                    .get(usize::from(deferred.port))
                    .ok_or(MemoryPlanError::DescriptorArityMismatch)?;
                if let Some(maximum) = input.value.capacity_elements.maximum
                    && footprint.logical_elements > maximum
                {
                    return Err(MemoryPlanError::DynamicCardinalityExceedsBound {
                        current: footprint.logical_elements,
                        maximum,
                    });
                }
            }
        }
        for (ordinal, output) in call.outputs.iter().enumerate() {
            let ordinal_index = ordinal;
            let ordinal =
                u16::try_from(ordinal).map_err(|_| MemoryPlanError::ArithmeticOverflow {
                    field: "turn output ordinal",
                })?;
            if matches!(output.region, RegionAccessPlan::Deferred(_))
                && !facts.resolved_regions.contains_key(&(node, ordinal))
            {
                return Err(MemoryPlanError::MissingFootprintWitness {
                    stage: mech_core::MemoryWitnessStage::Turn,
                });
            }
            let footprint = facts
                .resolved_footprints
                .get(&(node, PortDirection::Output, ordinal));
            if let Some(footprint) = footprint {
                if output
                    .value
                    .capacity_elements
                    .maximum
                    .is_some_and(|maximum| footprint.logical_elements > maximum)
                {
                    return Err(MemoryPlanError::DynamicCardinalityExceedsBound {
                        current: footprint.logical_elements,
                        maximum: output.value.capacity_elements.maximum.unwrap(),
                    });
                }
            }
            let resolved_output = resolved_call
                .outputs
                .get(ordinal_index)
                .ok_or(MemoryPlanError::DescriptorArityMismatch)?;
            output_bytes = output_bytes
                .checked_add(resolved_output.value.capacity_bytes)
                .and_then(|value| value.checked_add(resolved_output.value.payload.required_bytes))
                .ok_or(MemoryPlanError::ArithmeticOverflow {
                    field: "complete turn output bytes",
                })?;
        }
        turn_call = Some(scope_turn_call(resolved_call, call));
    }
    transactions.extend(value_transactions);
    transactions.sort_by_key(transaction_key);
    transactions.dedup();
    if let Some(observed) = facts.observed_demand {
        demand = demand_max(demand, observed);
        output_bytes = output_bytes.max(observed.persistent_bytes);
        grow_transaction_stage_total(
            &mut allocations,
            observed.persistent_bytes,
            observed.persistent_bytes,
        )?;
    }
    let arenas = if allocations.is_empty() {
        Box::new([])
    } else {
        let arenas = place_allocations(&mut allocations)?;
        demand.turn_peak_bytes = demand.turn_peak_bytes.max(turn_storage_peak(&allocations)?);
        arenas
    };
    if let Some(call) = &mut turn_call {
        call.allocations = allocations.clone().into_boxed_slice();
    }
    let mut budget_violations = plan
        .budget_violations
        .iter()
        .filter(|violation| owner_node(&violation.owner) == Some(node))
        .cloned()
        .collect::<Vec<_>>();
    let storage_buffer_bytes = allocations
        .iter()
        .filter(|allocation| matches!(allocation.space, mech_core::MemorySpace::Device { .. }))
        .map(|allocation| allocation.capacity_bytes)
        .max()
        .unwrap_or(0);
    budget_violations.extend(mech_core::evaluate_call_memory_budget(
        MemoryObjectOwner::NodeOutput { node, port: 0 },
        demand,
        output_bytes,
        storage_buffer_bytes,
        plan.budget_limits,
    ));
    budget_violations.sort();
    budget_violations.dedup();
    Ok(TurnMemoryPlan {
        #[cfg(feature = "resident-artifact")]
        resident_text_index_baseline: (0, 0),
        node,
        facts: facts.into_owned(),
        call: turn_call,
        allocations: allocations.into_boxed_slice(),
        arenas,
        transactions: transactions.into_boxed_slice(),
        demand,
        output_bytes,
        storage_buffer_bytes,
        budget_limits: plan.budget_limits,
        budget_violations: budget_violations.into_boxed_slice(),
    })
}

/// Bounds borrowed planning work against the real node scope without deriving
/// layouts or making a materialization permit. The meter only accumulates
/// traversal work and temporary/clone/node demand; publication facts must be
/// supplied separately at final admission through `apply_observed_turn_demand`.
/// Return the storage pair used to reconcile late text-index growth.
#[cfg(feature = "resident-artifact")]
#[inline]
pub(crate) fn check_turn_planning_progress(
    plan: &TurnMemoryPlan,
    progress: ResourceDemand,
) -> Result<(u64, u64), MemoryPlanError> {
    if progress.persistent_bytes != 0 || progress.output_elements != 0 {
        return Err(MemoryPlanError::DescriptorMismatch);
    }
    let demand = demand_max(
        plan.demand,
        checked_demand_add(progress, plan.facts.additional_demand)?,
    );
    if let Some(violation) = mech_core::first_call_memory_budget_violation(
        MemoryObjectOwner::NodeOutput {
            node: plan.node,
            port: 0,
        },
        demand,
        plan.output_bytes,
        plan.storage_buffer_bytes,
        plan.budget_limits,
    ) {
        return Err(MemoryPlanError::TargetLimitExceeded {
            violation,
        });
    }
    Ok((demand.turn_peak_bytes, demand.retained_nodes))
}

/// Reuse the current turn's placement when the check adds demand without
/// changing output facts. A publication can reuse the placement when the
/// previous fixed footprint and the full staging capacity still fit.
#[cfg(feature = "resident-artifact")]
pub(crate) fn try_admit_fixed_turn_memory(
    plan: &TurnMemoryPlan,
    observed: ResourceDemand,
    final_output: Option<CurrentMemoryFootprint>,
) -> Result<Option<ResourceDemand>, MemoryPlanError> {
    if !plan.budget_violations.is_empty() {
        return Ok(None);
    }
    if observed.persistent_bytes != 0 || observed.output_elements != 0 || final_output.is_some() {
        let Some(call) = plan.call.as_ref() else {
            return Ok(None);
        };
        if call.outputs.len() != 1 || !has_invariant_resident_memory_facts(call) {
            return Ok(None);
        }
        let Some(previous) =
            plan.facts
                .resolved_footprints
                .get(&(plan.node, PortDirection::Output, 0))
        else {
            return Ok(None);
        };
        let fixed = call.outputs[0].value.current_address_span_bytes;
        let retained = final_output
            .map(|f| {
                f.fixed_bytes
                    .checked_add(f.payload_bytes)
                    .ok_or(MemoryPlanError::TargetAddressOverflow)
            })
            .transpose()?
            .unwrap_or(observed.persistent_bytes);
        let elements = final_output.map_or(observed.output_elements, |f| f.logical_elements);
        let nodes = final_output.map_or(observed.retained_nodes, |f| f.retained_nodes);
        if elements != previous.logical_elements
            || retained != fixed
            || retained != previous.encoded_bytes
            || previous.payload_bytes != 0
            || nodes != previous.retained_nodes
        {
            return Ok(None);
        }
    }
    let observed = checked_demand_add(observed, plan.facts.additional_demand)?;
    if observed.persistent_bytes > plan.output_bytes {
        return Ok(None);
    }
    let staging = plan
        .allocations
        .iter()
        .filter(|allocation| is_transaction_stage_allocation(allocation))
        .try_fold((0_u64, 0_u64), |(current, capacity), stage| {
            if stage.current_bytes > stage.capacity_bytes {
                return None;
            }
            Some((
                current.checked_add(stage.current_bytes)?,
                capacity.checked_add(stage.capacity_bytes)?,
            ))
        });
    let Some((current, capacity)) = staging else {
        return Ok(None);
    };
    if observed.persistent_bytes > current || observed.persistent_bytes > capacity {
        return Ok(None);
    }
    let demand = demand_max(plan.demand, observed);
    if let Some(violation) = mech_core::first_call_memory_budget_violation(
        MemoryObjectOwner::NodeOutput {
            node: plan.node,
            port: 0,
        },
        demand,
        plan.output_bytes.max(observed.persistent_bytes),
        plan.storage_buffer_bytes,
        plan.budget_limits,
    ) {
        return Err(MemoryPlanError::TargetLimitExceeded {
            violation,
        });
    }
    Ok(Some(demand))
}

#[cfg(feature = "resident-artifact")]
/// Resident lane lengths and semantic descriptors cannot change during an
/// activation. Index and F64 ordinal lists have invariant cardinality even when their
/// entries change; execution must still validate those entries on every turn.
/// Boolean masks, payloads, and other value-dependent regions are not cached.
pub(crate) fn has_invariant_resident_memory_facts(call: &mech_core::CallMemoryPlan) -> bool {
    call.deferred_witnesses.is_empty()
        // A fixed-width canonical fallback has fixed draft/finalization
        // obligations too. Cache the complete plan, including its scratch
        // allocations and work, rather than dropping its declared class.
        // The zero-payload checks below exclude actual canonical values.
        && matches!(
            call.implementation_memory,
            mech_core::ImplementationMemoryClass::NoAdditionalScratch
                | mech_core::ImplementationMemoryClass::CanonicalFinalize
        )
        && call.output_regions.iter().all(|region| match region {
            RegionAccessPlan::WholeValue
            | RegionAccessPlan::Contiguous { .. }
            | RegionAccessPlan::Strided { .. }
            | RegionAccessPlan::Rectangle { .. }
            | RegionAccessPlan::Gather { .. }
            | RegionAccessPlan::Deferred(mech_core::RegionPolicy::WholeValue) => true,
            RegionAccessPlan::Deferred(policy) => {
                let selectors = match policy {
                    mech_core::RegionPolicy::IndexedAxis { .. }
                    | mech_core::RegionPolicy::SingleElement => 1,
                    mech_core::RegionPolicy::RectangularRegion if call.inputs.len() >= 4 => 2,
                    _ => return false,
                };
                call.inputs.len() >= selectors
                    && call.inputs.iter().rev().take(selectors).all(|port| {
                        matches!(
                            port.value.storage,
                            mech_core::StorageLayoutClass::Scalar {
                                slot: mech_core::PlannedSlotKind::FixedScalar(
                                    mech_core::ScalarMemoryKind::Index
                                        | mech_core::ScalarMemoryKind::Floating(
                                            mech_core::FloatWidth::W64
                                        )
                                )
                            } | mech_core::StorageLayoutClass::DenseColumnMajor {
                                slot: mech_core::PlannedSlotKind::FixedScalar(
                                    mech_core::ScalarMemoryKind::Index
                                        | mech_core::ScalarMemoryKind::Floating(
                                            mech_core::FloatWidth::W64
                                        )
                                )
                            }
                        )
                    })
            }
            RegionAccessPlan::CollectionEntry { .. } => false,
        })
        && call.inputs.iter().chain(&call.outputs).all(|port| {
            matches!(
                port.value.storage,
                mech_core::StorageLayoutClass::Scalar {
                    slot: mech_core::PlannedSlotKind::FixedScalar(_)
                } | mech_core::StorageLayoutClass::DenseColumnMajor {
                    slot: mech_core::PlannedSlotKind::FixedScalar(_)
                }
            ) && port.value.payload.current_bytes == 0
                && port.value.payload.required_bytes == 0
                && port.value.payload.current_nodes == 0
                && port.value.payload.required_nodes == 0
        })
}

/// Reconciles an executor's complete concrete estimate with the declaration-
/// and footprint-derived turn plan. This preserves real node identity,
/// allocations, transactions, and placement while replacing weaker demand
/// components and growing/re-placing publication stages before admission.
#[cfg(feature = "resident-artifact")]
pub(crate) fn apply_observed_turn_demand(
    plan: impl std::borrow::Borrow<TurnMemoryPlan>,
    observed: ResourceDemand,
    final_output: Option<CurrentMemoryFootprint>,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    refine_turn_demand(plan.borrow(), observed, final_output, None)
}

/// A control block can materialize its selected result directly into
/// an arena-owned payload. No kernel transaction owns those bytes. Keep
/// ordinary stage validation whenever the plan actually has such an owner.
#[cfg(feature = "resident-artifact")]
pub(crate) fn refine_control_output(
    base: &TurnMemoryPlan,
    observed: ResourceDemand,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    if base.call.is_some()
        || !base.transactions.is_empty()
        || base.allocations.iter().any(is_transaction_stage_allocation)
    {
        return apply_observed_turn_demand(base, observed, None);
    }
    // The selected arm's locals stay live during materialization. Charge
    // both populations and keep the result's full byte and element limits.
    // The permit checks these totals before admitting the payload write.
    let mut plan = base.clone();
    plan.demand = checked_demand_add(base.demand, observed)?;
    plan.output_bytes = base.output_bytes.max(observed.persistent_bytes);
    Ok(plan)
}

#[cfg(feature = "resident-artifact")]
pub(crate) fn refine_turn_demand(
    base: &TurnMemoryPlan,
    observed: ResourceDemand,
    final_output: Option<CurrentMemoryFootprint>,
    implementation: Option<mech_core::ImplementationMemoryClass>,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    let mut allocations = base.allocations.clone();
    let mut facts = base.facts.clone();
    let mut demand = base.demand;
    // A measured output replaces the provisional call. Borrow its immutable
    // ports instead of cloning a descriptor and placement we will discard.
    let mut call = if let Some(call) = base.call.as_ref()
        && call.outputs.len() == 1
        && (observed.persistent_bytes != 0
            || observed.output_elements != 0
            || final_output.is_some())
    {
        let old = facts
            .resolved_footprints
            .get(&(base.node, PortDirection::Output, 0))
            .copied()
            .unwrap_or_default();
        let fixed = call.outputs[0].value.current_address_span_bytes;
        let retained = final_output
            .map(|f| {
                f.fixed_bytes
                    .checked_add(f.payload_bytes)
                    .ok_or(MemoryPlanError::TargetAddressOverflow)
            })
            .transpose()?
            .unwrap_or(observed.persistent_bytes);
        let candidate = CurrentMemoryFootprint {
            logical_elements: final_output.map_or(observed.output_elements, |f| f.logical_elements),
            fixed_bytes: fixed,
            payload_bytes: retained.saturating_sub(fixed),
            // Resident preflight reports complete retained bytes. This is
            // a conservative encoded-size bound until a finalized value
            // exists; unlike the published side, it is not a live value.
            encoded_bytes: retained,
            retained_nodes: final_output.map_or(observed.retained_nodes, |f| f.retained_nodes),
            schema_bytes: old.schema_bytes,
            shape_parameter_count: old.shape_parameter_count,
        };
        facts
            .resolved_footprints
            .insert((base.node, PortDirection::Output, 0), candidate);
        let complete = derive_node_turn_call(
            call,
            &call.output_regions,
            base.node,
            &facts,
            implementation.unwrap_or(call.implementation_memory),
        )?;
        refresh_turn_allocations(&mut allocations, call, &complete, base.node, &facts)?;
        demand = checked_demand_add(complete.demand, facts.additional_demand)?;
        Some(scope_turn_call(complete, call))
    } else {
        base.call.clone()
    };
    let observed = checked_demand_add(observed, facts.additional_demand)?;
    demand = demand_max(demand, observed);
    let output_bytes = base.output_bytes.max(observed.persistent_bytes);
    grow_transaction_stage_total(
        &mut allocations,
        observed.persistent_bytes,
        observed.persistent_bytes,
    )?;
    // Only size, alignment or payload backing can change during refresh.
    // Keep the global placements only when all three remain identical.
    let arenas = if !base.arenas.is_empty()
        && allocations.iter().zip(&base.allocations).all(|(a, b)| {
            a.capacity_bytes == b.capacity_bytes
                && a.alignment == b.alignment
                && a.payload_block_capacity == b.payload_block_capacity
        }) {
        base.arenas.clone()
    } else {
        place_allocations(&mut allocations)?
    };
    if let Some(call) = &mut call {
        call.allocations = allocations.clone();
    }
    demand.turn_peak_bytes = demand.turn_peak_bytes.max(turn_storage_peak(&allocations)?);
    let storage_buffer_bytes = allocations
        .iter()
        .filter(|allocation| matches!(allocation.space, mech_core::MemorySpace::Device { .. }))
        .map(|allocation| allocation.capacity_bytes)
        .max()
        .unwrap_or(0);
    let mut violations = mech_core::evaluate_call_memory_budget(
        MemoryObjectOwner::NodeOutput {
            node: base.node,
            port: 0,
        },
        demand,
        output_bytes,
        storage_buffer_bytes,
        base.budget_limits,
    )
    .into_vec();
    // The scoped plan can still contain a provisional candidate. Admission
    // evaluates the complete replacement, not obsolete candidate violations.
    violations.sort();
    violations.dedup();
    Ok(TurnMemoryPlan {
        node: base.node,
        facts,
        call,
        allocations,
        arenas,
        transactions: base.transactions.clone(),
        demand,
        output_bytes,
        storage_buffer_bytes,
        budget_limits: base.budget_limits,
        budget_violations: violations.into_boxed_slice(),
        resident_text_index_baseline: base.resident_text_index_baseline,
    })
}

/// Positions of immutable allocation families in an activated Resident plan.
/// Current regions, payloads, work and publication are still derived on each
/// invocation. A backed index is optional when its metadata cannot fit.
#[cfg(feature = "resident-artifact")]
#[derive(Debug)]
pub(crate) struct ResidentTurnMemoryIndex {
    // Offsets in call_nodes order, followed by allocation positions.
    // Non-call control sites can still select from the family index.
    selections: Box<[u32]>,
    node_allocations: Box<[u32]>,
    payload_allocations: Box<[u32]>,
    stage_allocations: Box<[u32]>,
    values_with_transactions: Box<[u32]>,
    _reservation: mech_core::ManagedMemoryReservation,
    _nodes: mech_core::ManagedNodeReservation,
}

#[cfg(feature = "resident-artifact")]
impl ResidentTurnMemoryIndex {
    pub(crate) fn new(
        plan: &ProgramMemoryPlan,
        budget: Option<mech_core::ManagedMemoryBudget>,
    ) -> Option<Self> {
        // Optional resident metadata must leave a finite caller account's
        // capacity available to the program's later inputs and publications.
        if budget.as_ref().is_some_and(|budget| {
            budget.limit_bytes() != u64::MAX || budget.limit_nodes() != u64::MAX
        }) {
            return None;
        }
        u32::try_from(plan.allocations.len()).ok()?;
        u32::try_from(plan.values.len()).ok()?;
        for (position, allocation) in plan.allocations.iter().enumerate() {
            if allocation.id.get() as usize != position {
                return None;
            }
        }

        let allocations = |include: fn(&AllocationPlan) -> bool| {
            plan.allocations
                .iter()
                .enumerate()
                .filter_map(move |(at, allocation)| include(allocation).then_some(at as u32))
        };
        let node_positions = allocations(|allocation| owner_node(&allocation.owner).is_some());
        let payload_positions =
            allocations(|allocation| allocation.role == mech_core::AllocationRole::VariablePayload);
        let stage_positions = allocations(|allocation| {
            allocation.role == mech_core::AllocationRole::TransactionStage
        });
        let transactions = plan
            .values
            .iter()
            .enumerate()
            .filter_map(|(at, value)| value_transaction_node(value).map(|_| at as u32));
        let counts = [
            node_positions.clone().count(),
            payload_positions.clone().count(),
            stage_positions.clone().count(),
            transactions.clone().count(),
        ];
        let entries = counts.into_iter().try_fold(0_usize, usize::checked_add)?;
        // Each port/stage normally selects a primary and one companion.
        // Bound optional metadata linearly even with many shared families.
        // If a site would exceed that bound use the unindexed planner.
        let offsets = plan.call_nodes.len().checked_add(1)?;
        let capacity = plan
            .calls
            .iter()
            .try_fold(offsets.checked_add(entries)?, |n, call| {
                let ports = call.inputs.len().checked_add(call.outputs.len())?;
                n.checked_add(ports.checked_add(call.transactions.len())?.checked_mul(2)?)
            })?;
        u32::try_from(capacity).ok()?;
        let bytes = u64::try_from(
            entries
                .checked_add(capacity)?
                .checked_mul(core::mem::size_of::<u32>())?,
        )
        .ok()?;
        let nodes = counts.into_iter().filter(|&entries| entries != 0).count() as u64 + 1;
        let peak = checked_demand_add(
            plan.peak,
            ResourceDemand {
                persistent_bytes: bytes,
                retained_nodes: nodes,
                ..ResourceDemand::default()
            },
        )
        .ok()?;
        let site = plan.call_nodes.first().copied()?;
        if !mech_core::evaluate_aggregate_memory_budget(
            MemoryObjectOwner::NodeScratch {
                node: site,
                ordinal: u16::MAX,
            },
            peak,
            0,
            plan.budget_limits,
        )
        .is_empty()
        {
            return None;
        }
        let budget = budget.unwrap_or_else(|| mech_core::ManagedMemoryBudget::new(u64::MAX));
        let reservation = budget.reserve_capacity(bytes).ok()?;
        let nodes = budget.reserve_nodes(nodes).ok()?;
        let [node_count, payload_count, stage_count, value_count] = counts;
        let mut node_allocations = resident_index_positions(node_count, node_positions)?;
        let mut payload_allocations = resident_index_positions(payload_count, payload_positions)?;
        let mut stage_allocations = resident_index_positions(stage_count, stage_positions)?;
        let mut values_with_transactions = resident_index_positions(value_count, transactions)?;
        node_allocations
            .sort_unstable_by_key(|&at| owner_node(&plan.allocations[at as usize].owner));
        let by_owner = |a: &u32, b: &u32| {
            plan.allocations[*a as usize]
                .owner
                .cmp(&plan.allocations[*b as usize].owner)
        };
        payload_allocations.sort_unstable_by(by_owner);
        stage_allocations.sort_unstable_by(by_owner);
        values_with_transactions
            .sort_unstable_by_key(|&at| (value_transaction_node(&plan.values[at as usize]), at));
        let mut index = Self {
            selections: Box::new([]),
            node_allocations,
            payload_allocations,
            stage_allocations,
            values_with_transactions,
            _reservation: reservation,
            _nodes: nodes,
        };
        let mut table = Vec::new();
        table.try_reserve_exact(capacity).ok()?;
        table.resize(offsets, offsets as u32);
        for (site, &node) in plan.call_nodes.iter().enumerate() {
            let source = TurnPlanSource::program(plan, node);
            let transactions = index.value_transactions(&source, node);
            let positions = index.select_positions(&source, node, &transactions);
            if positions.len() > capacity - table.len() {
                return None;
            }
            table.extend_from_slice(&positions);
            table[site + 1] = table.len() as u32;
        }
        index.selections = table.into_boxed_slice();
        Some(index)
    }

    fn value_transactions(
        &self,
        plan: &TurnPlanSource<'_>,
        node: NodeId,
    ) -> Vec<TransactionRequirement> {
        matching_turn_positions(&self.values_with_transactions, |at| {
            value_transaction_node(&plan.values[at]).cmp(&Some(node))
        })
        .iter()
        .map(|&at| plan.values[at as usize].transaction)
        .collect()
    }

    fn select_positions(
        &self,
        plan: &TurnPlanSource<'_>,
        node: NodeId,
        value_transactions: &[TransactionRequirement],
    ) -> Vec<u32> {
        let mut positions = matching_turn_positions(&self.node_allocations, |at| {
            owner_node(&plan.allocations[at].owner).cmp(&Some(node))
        })
        .to_vec();
        let mut add_family = |object: mech_core::MemoryObjectId, family: &[u32]| {
            let Some(allocation) = plan.allocations.get(object.get() as usize) else {
                return;
            };
            positions.push(object.get());
            positions.extend_from_slice(matching_turn_positions(family, |at| {
                plan.allocations[at].owner.cmp(&allocation.owner)
            }));
        };
        if let Some(call) = plan.call {
            for port in call.inputs.iter().chain(call.outputs.iter()) {
                add_family(port.object, &self.payload_allocations);
            }
        }
        for transaction in value_transactions.iter().chain(
            plan.call
                .into_iter()
                .flat_map(|call| call.transactions.iter()),
        ) {
            if let Some(object) = transaction_stage(*transaction) {
                add_family(object, &self.stage_allocations);
            }
        }
        positions.sort_unstable();
        positions.dedup();
        positions
    }
}

#[cfg(feature = "resident-artifact")]
fn resident_index_positions(
    count: usize,
    positions: impl Iterator<Item = u32>,
) -> Option<Box<[u32]>> {
    let mut result = Vec::new();
    result.try_reserve_exact(count).ok()?;
    if result.capacity() != count {
        return None;
    }
    result.extend(positions);
    Some(result.into_boxed_slice())
}

#[cfg(feature = "resident-artifact")]
fn matching_turn_positions(
    positions: &[u32],
    compare: impl Fn(usize) -> core::cmp::Ordering,
) -> &[u32] {
    let start = positions.partition_point(|&at| compare(at as usize).is_lt());
    let rest = &positions[start..];
    let length = rest.partition_point(|&at| compare(at as usize).is_eq());
    &rest[..length]
}

/// The runtime must supply live borrowed facts. No footprint can be recovered
/// from an activation allocation plan after a value has changed.
#[cfg(feature = "resident-artifact")]
pub(crate) fn plan_current_resident_turn(
    plan: &ProgramMemoryPlan,
    node: NodeId,
    facts: TurnMemoryFacts,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    plan_indexed_resident_turn(plan, None, node, facts)
}

#[cfg(feature = "resident-artifact")]
pub(crate) fn plan_indexed_resident_turn(
    plan: &ProgramMemoryPlan,
    index: Option<&ResidentTurnMemoryIndex>,
    node: NodeId,
    mut facts: TurnMemoryFacts,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    let text_baseline = add_resident_text_index_demand(&mut facts.additional_demand)?;
    plan_resident_turn_with_text(plan, index, node, facts, text_baseline)
}

/// Match one retained layout against every currently measured fact, including
/// the text-index baseline. Only layout is reused; the active kernel must
/// still admit its work and publication.
#[cfg(feature = "resident-artifact")]
pub(crate) fn plan_repeated_resident_turn(
    plan: &ProgramMemoryPlan,
    index: &ResidentTurnMemoryIndex,
    node: NodeId,
    mut facts: TurnMemoryFacts,
    cached: &mut Option<std::sync::Arc<TurnMemoryPlan>>,
) -> Result<std::sync::Arc<TurnMemoryPlan>, MemoryPlanError> {
    let text_baseline = add_resident_text_index_demand(&mut facts.additional_demand)?;
    if let Some(previous) = cached
        && previous.node == node
        && previous.resident_text_index_baseline == text_baseline
        && previous.facts == facts
    {
        return Ok(previous.clone());
    }
    *cached = None;
    let current = std::sync::Arc::new(plan_resident_turn_with_text(
        plan, Some(index), node, facts, text_baseline,
    )?);
    if current.budget_violations.is_empty() && current.allocations.len() <= 12 {
        *cached = Some(current.clone());
    }
    Ok(current)
}

#[cfg(feature = "resident-artifact")]
fn plan_resident_turn_with_text(
    plan: &ProgramMemoryPlan,
    index: Option<&ResidentTurnMemoryIndex>,
    node: NodeId,
    facts: TurnMemoryFacts,
    text_baseline: (u64, u64),
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    let mut current = if let Some(index) = index {
        let source = TurnPlanSource::program(plan, node);
        let transactions = index.value_transactions(&source, node);
        let control;
        let positions = match plan.call_nodes.binary_search(&node) {
            Ok(site) => {
                let start = index.selections[site] as usize;
                let end = index.selections[site + 1] as usize;
                &index.selections[start..end]
            }
            Err(_) => {
                control = index.select_positions(&source, node, &transactions);
                &control[..]
            }
        };
        let allocations = positions
            .iter()
            .map(|&at| source.allocations[at as usize].clone())
            .collect();
        derive_selected_turn_memory(source, node, Cow::Owned(facts), allocations, transactions)?
    } else {
        plan_turn_memory_with_facts(plan, node, Cow::Owned(facts))?
    };
    current.resident_text_index_baseline = text_baseline;
    Ok(current)
}

/// The activation plan already resolved these ports, regions and placements.
/// Lexical and text-index storage can increase the current call's live demand
/// without changing any of that geometry.
#[cfg(feature = "resident-artifact")]
pub(crate) fn plan_fixed_resident_turn(
    fixed: &TurnMemoryPlan,
    live_bytes: u64,
    live_nodes: u64,
) -> Result<TurnMemoryPlan, MemoryPlanError> {
    let call = fixed.call.as_ref().ok_or(MemoryPlanError::DescriptorMismatch)?;
    debug_assert!(fixed.facts.observed_demand.is_none());
    debug_assert_eq!(fixed.resident_text_index_baseline, (0, 0));
    debug_assert!(fixed.budget_violations.is_empty());
    let mut additional = fixed.facts.additional_demand;
    add_resident_live_storage(&mut additional, live_bytes, live_nodes)?;
    let text_baseline = add_resident_text_index_demand(&mut additional)?;
    // Retain the placement's peak as a floor. Surrounding live storage is
    // additive to the original call demand, before that floor is applied.
    let current = checked_demand_add(call.demand, additional)?;
    let mut plan = fixed.clone();
    plan.demand.turn_peak_bytes = fixed.demand.turn_peak_bytes.max(current.turn_peak_bytes);
    plan.demand.retained_nodes = current.retained_nodes;
    plan.facts.additional_demand = additional;
    plan.resident_text_index_baseline = text_baseline;
    plan.budget_violations = mech_core::evaluate_call_memory_budget(
        MemoryObjectOwner::NodeOutput { node: plan.node, port: 0 },
        plan.demand,
        plan.output_bytes,
        plan.storage_buffer_bytes,
        plan.budget_limits,
    );
    Ok(plan)
}

#[cfg(feature = "resident-artifact")]
pub(crate) fn add_resident_live_storage(
    demand: &mut ResourceDemand,
    bytes: u64,
    nodes: u64,
) -> Result<(), MemoryPlanError> {
    demand.turn_peak_bytes = demand
        .turn_peak_bytes
        .checked_add(bytes)
        .ok_or(MemoryPlanError::TargetAddressOverflow)?;
    demand.retained_nodes = demand
        .retained_nodes
        .checked_add(nodes)
        .ok_or(MemoryPlanError::TargetAddressOverflow)?;
    Ok(())
}

#[cfg(feature = "resident-artifact")]
fn add_resident_text_index_demand(
    demand: &mut ResourceDemand,
) -> Result<(u64, u64), MemoryPlanError> {
    let (bytes, nodes) = crate::resident::text_index::live_demand();
    add_resident_live_storage(demand, bytes, nodes)?;
    Ok((bytes, nodes))
}

fn derive_node_turn_call(
    template: &mech_core::CallMemoryPlan,
    regions: &[RegionAccessPlan],
    node: NodeId,
    facts: &TurnMemoryFacts,
    implementation: mech_core::ImplementationMemoryClass,
) -> Result<mech_core::CallMemoryPlan, MemoryPlanError> {
    let footprints = CallFootprints::Node {
        node,
        entries: &facts.resolved_footprints,
    };
    let published = |ordinal: usize| {
        let ordinal = ordinal as u16;
        facts
            .published_footprints
            .get(&(node, ordinal))
            .or_else(|| {
                facts
                    .resolved_footprints
                    .get(&(node, PortDirection::Output, ordinal))
            })
            .copied()
            .unwrap_or_default()
    };
    match template.outputs.len() {
        0 => derive_turn_call(template, implementation, regions, footprints, Some(&[])),
        1 => derive_turn_call(
            template,
            implementation,
            regions,
            footprints,
            Some(&[published(0)]),
        ),
        count => {
            let published = (0..count).map(published).collect::<Vec<_>>();
            derive_turn_call(
                template,
                implementation,
                regions,
                footprints,
                Some(&published),
            )
        }
    }
}

/// Re-run the complete call derivation with both the live candidate and the
/// distinct published output footprints. Publication comparison is therefore
/// derived once by the core planner rather than patched through subtraction.
fn derive_turn_call(
    template: &mech_core::CallMemoryPlan,
    implementation: mech_core::ImplementationMemoryClass,
    regions: &[RegionAccessPlan],
    resolved: CallFootprints<'_>,
    published: Option<&[CurrentMemoryFootprint]>,
) -> Result<mech_core::CallMemoryPlan, MemoryPlanError> {
    // The node's limits are enforced on its complete demand after placement.
    let target = mech_core::TargetMemoryProfile {
        limits: MemoryBudgetLimits::default(),
        ..template.target.clone()
    };
    let mut call = mech_core::resolve_call_memory_for_implementation(
        template,
        &template.bound_call,
        resolved,
        published,
        regions,
        &target,
        implementation,
    )?;
    call.target.limits = template.target.limits;
    Ok(call)
}

fn scope_turn_call(
    mut resolved: mech_core::CallMemoryPlan,
    original: &mech_core::CallMemoryPlan,
) -> mech_core::CallMemoryPlan {
    for (port, global) in resolved
        .inputs
        .iter_mut()
        .zip(&original.inputs)
        .chain(resolved.outputs.iter_mut().zip(&original.outputs))
    {
        port.object = global.object;
    }
    resolved.transactions = original.transactions.clone();
    resolved
}

/// Refresh stable global objects from a freshly derived call-local plan.
/// Scratch IDs are matched by their declared ordinal, never by allocation order.
fn refresh_turn_allocations(
    allocations: &mut [AllocationPlan],
    original: &mech_core::CallMemoryPlan,
    resolved: &mech_core::CallMemoryPlan,
    node: NodeId,
    facts: &TurnMemoryFacts,
) -> Result<(), MemoryPlanError> {
    for (direction, old_ports, new_ports) in [
        (PortDirection::Input, &original.inputs, &resolved.inputs),
        (PortDirection::Output, &original.outputs, &resolved.outputs),
    ] {
        for (ordinal, (old, new)) in old_ports.iter().zip(new_ports.iter()).enumerate() {
            let current = if direction == PortDirection::Output {
                facts.published_footprints.get(&(node, ordinal as u16))
            } else {
                facts
                    .resolved_footprints
                    .get(&(node, direction, ordinal as u16))
            };
            let Some(current) = current else {
                continue;
            };
            let fixed = allocations
                .iter_mut()
                .find(|a| a.id == old.object)
                .ok_or(MemoryPlanError::DescriptorMismatch)?;
            let owner = fixed.owner.clone();
            fixed.current_bytes = new.value.current_address_span_bytes;
            fixed.capacity_bytes = fixed.capacity_bytes.max(fixed.current_bytes);
            if let Some(payload) = allocations
                .iter_mut()
                .find(|a| a.owner == owner && a.role == mech_core::AllocationRole::VariablePayload)
            {
                payload.current_bytes = current.payload_bytes;
                payload.capacity_bytes = payload.capacity_bytes.max(current.payload_bytes);
                payload.payload_block_capacity = payload
                    .payload_block_capacity
                    .max(current.retained_nodes.max(1));
            }
        }
    }
    for local in resolved
        .allocations
        .iter()
        .filter(|a| matches!(a.owner, MemoryObjectOwner::NodeScratch { .. }))
    {
        let MemoryObjectOwner::NodeScratch { ordinal, .. } = local.owner else {
            unreachable!()
        };
        let global = allocations
            .iter_mut()
            .find(|a| a.owner == MemoryObjectOwner::NodeScratch { node, ordinal })
            .ok_or(MemoryPlanError::DescriptorMismatch)?;
        global.current_bytes = local.current_bytes;
        global.capacity_bytes = local.capacity_bytes;
        global.payload_block_capacity = local.payload_block_capacity;
        global.alignment = local.alignment;
    }
    for (old, new) in original.transactions.iter().zip(&resolved.transactions) {
        if let (Some(primary), Some(resolved_primary)) =
            (transaction_stage(*old), transaction_stage(*new))
        {
            grow_transaction_family(
                allocations,
                primary,
                resolved_primary,
                &resolved.allocations,
            )?;
        }
    }
    Ok(())
}

fn turn_storage_peak(allocations: &[AllocationPlan]) -> Result<u64, MemoryPlanError> {
    use mech_core::{MemoryLifetime, MemoryPlanPoint};

    // Small calls usually share a handful of lifetime endpoints. The inline
    // table avoids allocating a B-tree node on each such turn.
    const INLINE_ALLOCATIONS: usize = 8;
    let intervals = allocations.iter().filter_map(|allocation| {
        match allocation.lifetime {
            MemoryLifetime::Turn { first, last }
            | MemoryLifetime::Transaction { first, last }
            | MemoryLifetime::Transfer { first, last } => {
                Some((first, last, allocation.capacity_bytes))
            }
            _ => None,
        }
    });
    let mut live = 0_u64;
    let mut peak = 0_u64;
    let mut observe = |(starts, ends)| -> Result<(), MemoryPlanError> {
        // Lifetimes include both endpoints. New allocations are live before
        // allocations with the same last point are released.
        live = add_turn_storage(live, starts)?;
        peak = peak.max(live);
        live = live
            .checked_sub(ends)
            .ok_or(MemoryPlanError::LifetimeOrderInvalid)?;
        Ok(())
    };
    if allocations.len() <= INLINE_ALLOCATIONS {
        let mut events = [(MemoryPlanPoint::new(0), (0, 0)); 2 * INLINE_ALLOCATIONS];
        let mut len = 0;
        let mut record = |point, bytes, is_start| -> Result<(), MemoryPlanError> {
            let index = match events[..len].binary_search_by_key(&point, |&(point, _)| point) {
                Ok(index) => index,
                Err(index) => {
                    events.copy_within(index..len, index + 1);
                    events[index] = (point, (0, 0));
                    len += 1;
                    index
                }
            };
            let (starts, ends) = &mut events[index].1;
            let total = if is_start { starts } else { ends };
            *total = add_turn_storage(*total, bytes)?;
            Ok(())
        };
        for (first, last, bytes) in intervals {
            record(first, bytes, true)?;
            record(last, bytes, false)?;
        }
        for &(_, event) in &events[..len] {
            observe(event)?;
        }
    } else {
        let mut events = BTreeMap::<MemoryPlanPoint, (u64, u64)>::new();
        for (first, last, bytes) in intervals {
            let (starts, _) = events.entry(first).or_default();
            *starts = add_turn_storage(*starts, bytes)?;
            let (_, ends) = events.entry(last).or_default();
            *ends = add_turn_storage(*ends, bytes)?;
        }
        for event in events.into_values() {
            observe(event)?;
        }
    }
    Ok(peak)
}

fn add_turn_storage(left: u64, right: u64) -> Result<u64, MemoryPlanError> {
    left.checked_add(right)
        .ok_or(MemoryPlanError::TargetAddressOverflow)
}

fn demand_max(left: ResourceDemand, right: ResourceDemand) -> ResourceDemand {
    ResourceDemand {
        persistent_bytes: left.persistent_bytes.max(right.persistent_bytes),
        activation_bytes: left.activation_bytes.max(right.activation_bytes),
        turn_peak_bytes: left.turn_peak_bytes.max(right.turn_peak_bytes),
        transaction_peak_bytes: left
            .transaction_peak_bytes
            .max(right.transaction_peak_bytes),
        cloned_bytes: left.cloned_bytes.max(right.cloned_bytes),
        transfer_bytes: left.transfer_bytes.max(right.transfer_bytes),
        retained_nodes: left.retained_nodes.max(right.retained_nodes),
        output_elements: left.output_elements.max(right.output_elements),
        storage_bindings: left.storage_bindings.max(right.storage_bindings),
        work: mech_core::WorkDemand {
            comparison: left.work.comparison.max(right.work.comparison),
            compute: left.work.compute.max(right.work.compute),
            canonicalization: left.work.canonicalization.max(right.work.canonicalization),
            scalar_instructions: left
                .work
                .scalar_instructions
                .max(right.work.scalar_instructions),
        },
    }
}

fn grow_transaction_family(
    allocations: &mut [AllocationPlan],
    primary: mech_core::MemoryObjectId,
    resolved_primary: mech_core::MemoryObjectId,
    resolved: &[AllocationPlan],
) -> Result<(), MemoryPlanError> {
    let local = resolved
        .iter()
        .find(|a| a.id == resolved_primary)
        .ok_or(MemoryPlanError::DescriptorMismatch)?;
    let fixed = allocations
        .iter_mut()
        .find(|allocation| allocation.id == primary)
        .ok_or(MemoryPlanError::DescriptorMismatch)?;
    let owner = fixed.owner.clone();
    let lifetime = fixed.lifetime;
    fixed.current_bytes = local.current_bytes;
    fixed.capacity_bytes = fixed.capacity_bytes.max(local.capacity_bytes);
    fixed.alignment = local.alignment;
    if let Some(local_payload) = resolved.iter().find(|a| {
        a.owner == local.owner
            && a.lifetime == local.lifetime
            && a.role == mech_core::AllocationRole::VariablePayload
    }) {
        // Standalone calls retain VariablePayload transaction members. Program
        // and Resident projections identify them as TransactionStage members;
        // both represent the same separately owned payload, never header bytes.
        let payload = allocations
            .iter_mut()
            .find(|a| {
                a.owner == owner
                    && a.payload_block_capacity != 0
                    && (a.role == mech_core::AllocationRole::TransactionStage
                        || (a.role == mech_core::AllocationRole::VariablePayload
                            && a.lifetime == lifetime))
            })
            .ok_or(MemoryPlanError::DescriptorMismatch)?;
        payload.current_bytes = local_payload.current_bytes;
        payload.capacity_bytes = payload.capacity_bytes.max(local_payload.capacity_bytes);
        payload.payload_block_capacity = payload
            .payload_block_capacity
            .max(local_payload.payload_block_capacity);
        payload.alignment = local_payload.alignment;
    }
    Ok(())
}

fn is_transaction_stage_allocation(allocation: &AllocationPlan) -> bool {
    allocation.role == mech_core::AllocationRole::TransactionStage
        || (allocation.role == mech_core::AllocationRole::VariablePayload
            && matches!(allocation.lifetime, mech_core::MemoryLifetime::Transaction { .. }))
}

fn grow_transaction_stage_total(
    allocations: &mut [AllocationPlan],
    current_bytes: u64,
    capacity_bytes: u64,
) -> Result<(), MemoryPlanError> {
    let mut current_total = Some(0_u64);
    let mut capacity_total = Some(0_u64);
    let mut first = None;
    let mut first_payload = None;
    for (index, allocation) in allocations.iter().enumerate() {
        if is_transaction_stage_allocation(allocation) {
            first.get_or_insert(index);
            if allocation.payload_block_capacity != 0 {
                first_payload.get_or_insert(index);
            }
            current_total = current_total
                .and_then(|total| total.checked_add(allocation.current_bytes));
            capacity_total = capacity_total
                .and_then(|total| total.checked_add(allocation.capacity_bytes));
        }
    }
    let Some(target) = first_payload.or(first) else {
        return if current_bytes == 0 && capacity_bytes == 0 {
            Ok(())
        } else {
            Err(MemoryPlanError::DescriptorMismatch)
        };
    };
    let current_total = current_total.ok_or(MemoryPlanError::ArithmeticOverflow {
        field: "transaction family current bytes",
    })?;
    let capacity_total = capacity_total.ok_or(MemoryPlanError::ArithmeticOverflow {
        field: "transaction family capacity bytes",
    })?;
    let capacity_delta = capacity_bytes.saturating_sub(capacity_total);
    allocations[target].capacity_bytes = allocations[target]
        .capacity_bytes
        .checked_add(capacity_delta)
        .ok_or(MemoryPlanError::ArithmeticOverflow {
            field: "grown transaction family capacity",
        })?;
    let current_delta = current_bytes.saturating_sub(current_total);
    allocations[target].current_bytes = allocations[target]
        .current_bytes
        .checked_add(current_delta)
        .ok_or(MemoryPlanError::ArithmeticOverflow {
            field: "grown transaction family current bytes",
        })?;
    if allocations[target].current_bytes > allocations[target].capacity_bytes {
        return Err(MemoryPlanError::CapacityBelowCurrent {
            current: allocations[target].current_bytes,
            maximum: allocations[target].capacity_bytes,
        });
    }
    Ok(())
}

fn transaction_stage(transaction: TransactionRequirement) -> Option<mech_core::MemoryObjectId> {
    match transaction {
        TransactionRequirement::StageAndSwap { staged, .. } => Some(staged),
        TransactionRequirement::DoubleBuffer { next, .. } => Some(next),
        TransactionRequirement::UndoSnapshot { undo, .. } => Some(undo),
        _ => None,
    }
}

fn owner_node(owner: &MemoryObjectOwner) -> Option<NodeId> {
    match *owner {
        MemoryObjectOwner::NodeInput { node, .. }
        | MemoryObjectOwner::NodeOutput { node, .. }
        | MemoryObjectOwner::NodeScratch { node, .. }
        | MemoryObjectOwner::TransactionStage { node, .. } => Some(node),
        _ => None,
    }
}

fn transaction_key(transaction: &TransactionRequirement) -> (u8, u32, u32) {
    match *transaction {
        TransactionRequirement::None => (0, 0, 0),
        TransactionRequirement::StageAndSwap { current, staged } => {
            (1, current.get(), staged.get())
        }
        TransactionRequirement::UndoSnapshot { target, undo } => (2, target.get(), undo.get()),
        TransactionRequirement::DoubleBuffer { current, next } => (3, current.get(), next.get()),
    }
}

#[cfg(all(test, feature = "string"))]
#[path = "turn_tests.rs"]
mod tests;
