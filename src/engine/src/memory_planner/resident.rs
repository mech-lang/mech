use std::collections::BTreeMap;

use mech_core::{
    AllocationPlan, AllocationRole, ArenaBackingKind, ArenaPlacement, ArenaPlan, AxisCapacityPlan,
    CapacityAuthority, CapacityRequirement, GrowthPolicy, MemoryArenaId, MemoryLifetime,
    MemoryObjectId, MemoryObjectOwner, MemoryPlanError, MemorySpace, PayloadCapacityPlan,
    PhysicalStorageDescriptor, PlannedSlotKind, ResidentValueKind, ResourceDemand, ReuseGroupId,
    ScalarMemoryKind, SlotLayout, StorageAccessCapabilities, StorageAccountingCapability,
    StorageAddressingCapabilities, StorageCanonicalizationCapabilities,
    StorageCapabilityDescriptor, StorageElementKind, StorageExtentCapability, StorageLayoutClass,
    StorageOwnershipCapabilities, StoragePublicationCapabilities, StorageTopology,
    TargetMemoryProfile, TransactionRequirement, ValueLayoutPlan,
};

use super::{
    PlannedValueClass, ProgramMemoryPlan, ValueMemoryPlan, checked_demand_add,
    recompute_program_peak,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentValuePlanInput {
    pub owner: MemoryObjectOwner,
    pub slot: Option<mech_core::CellSlotId>,
    pub descriptor: mech_core::ResolvedValueDescriptor,
    pub class: PlannedValueClass,
    pub kind: ResidentValueKind,
    pub elements: u64,
    pub footprint: mech_core::CurrentMemoryFootprint,
    pub lifetime: MemoryLifetime,
    pub producer: Option<mech_core::NodeId>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentArenaProjection {
    pub plan: ProgramMemoryPlan,
    pub element_offsets: BTreeMap<MemoryObjectOwner, usize>,
}

/// Installs the complete activation-owned metadata baseline for one resident
/// plan. The value replaces, rather than increments, the prior baseline so a
/// later footprint refinement can reapply the same authority without double
/// counting it.
pub fn set_resident_metadata_demand(
    plan: &mut ProgramMemoryPlan,
    owner: MemoryObjectOwner,
    demand: ResourceDemand,
) -> Result<(), MemoryPlanError> {
    let supported = ResourceDemand {
        persistent_bytes: demand.persistent_bytes,
        retained_nodes: demand.retained_nodes,
        ..ResourceDemand::default()
    };
    if demand != supported {
        return Err(MemoryPlanError::DescriptorMismatch);
    }
    // Preserve the current value-footprint contribution as well as arenas and
    // calls. Recomputing from allocations here would drop retained value nodes
    // installed by plan_resident_arenas or a prior footprint refinement.
    let mut peak = plan.peak;
    peak.persistent_bytes = peak
        .persistent_bytes
        .checked_sub(plan.metadata_demand.persistent_bytes)
        .ok_or(MemoryPlanError::DescriptorMismatch)?;
    peak.retained_nodes = peak
        .retained_nodes
        .checked_sub(plan.metadata_demand.retained_nodes)
        .ok_or(MemoryPlanError::DescriptorMismatch)?;
    let peak = checked_demand_add(peak, demand)?;
    let mut violations = plan.budget_violations.to_vec();
    violations.retain(|violation| violation.owner != owner);
    violations.extend(mech_core::evaluate_aggregate_memory_budget(
        owner,
        peak,
        0,
        plan.budget_limits,
    ));
    violations.sort();
    violations.dedup();
    plan.metadata_demand = demand;
    plan.peak = peak;
    plan.budget_violations = violations.into_boxed_slice();
    Ok(())
}

/// Projects the current typed Resident arenas into the shared memory plan.
///
/// Arena identities are stable by `(class, lane, state-buffer-index)`. The
/// second state buffer is explicit in the plan; returned offsets address the
/// published buffer because the runtime uses the same offset in both buffers.
pub fn plan_resident_arenas(
    inputs: &[ResidentValuePlanInput],
) -> Result<ResidentArenaProjection, MemoryPlanError> {
    let target = crate::resident::budget::resident_target()?;
    let mut ordered = inputs.to_vec();
    ordered.sort_by(|left, right| left.owner.cmp(&right.owner));
    let mut cursors = BTreeMap::<(PlannedValueClass, ResidentValueKind, u8), u64>::new();
    let mut members =
        BTreeMap::<(PlannedValueClass, ResidentValueKind, u8), Vec<MemoryObjectId>>::new();
    let mut payload_cursors = BTreeMap::<(PlannedValueClass, u8), u64>::new();
    let mut payload_members = BTreeMap::<(PlannedValueClass, u8), Vec<MemoryObjectId>>::new();
    let mut allocations = Vec::new();
    let mut values = Vec::new();
    let mut offsets = BTreeMap::new();
    let mut footprints_by_owner = BTreeMap::new();
    let mut demand = ResourceDemand::default();
    let mut next_id = 0_u32;
    for input in ordered {
        if input.footprint.logical_elements != input.elements {
            return Err(MemoryPlanError::DescriptorMismatch);
        }
        footprints_by_owner.insert(input.owner.clone(), input.footprint);
        let slot = resident_slot_layout(&target, input.kind);
        let bytes =
            input
                .elements
                .checked_mul(slot.bytes)
                .ok_or(MemoryPlanError::ArithmeticOverflow {
                    field: "resident arena bytes",
                })?;
        let key = (input.class, input.kind, 0);
        let offset_bytes = *cursors.get(&key).unwrap_or(&0);
        let offset_elements = if slot.bytes == 0 {
            0
        } else {
            offset_bytes / slot.bytes
        };
        offsets.insert(
            input.owner.clone(),
            usize::try_from(offset_elements).map_err(|_| MemoryPlanError::TargetAddressOverflow)?,
        );
        let id = MemoryObjectId::new(next_id);
        next_id = checked_next(next_id)?;
        let lifetime = input.lifetime;
        let arena = resident_arena_id(key)?;
        let allocation = AllocationPlan {
            id,
            owner: input.owner.clone(),
            role: AllocationRole::FixedStorage,
            slot: Some(resident_planned_slot(input.kind)),
            space: MemorySpace::ResidentCpu,
            current_bytes: bytes,
            capacity_bytes: bytes,
            payload_block_capacity: 0,
            alignment: slot.alignment,
            lifetime,
            placement: ArenaPlacement {
                arena,
                offset: offset_bytes,
            },
            reuse_group: None,
        };
        cursors.insert(
            key,
            offset_bytes
                .checked_add(bytes)
                .ok_or(MemoryPlanError::ArithmeticOverflow {
                    field: "resident arena capacity",
                })?,
        );
        members.entry(key).or_default().push(id);
        demand = checked_demand_add(demand, allocation_demand(&allocation))?;
        demand.retained_nodes = demand
            .retained_nodes
            .checked_add(input.footprint.retained_nodes)
            .ok_or(MemoryPlanError::ArithmeticOverflow {
                field: "resident retained nodes",
            })?;

        if matches!(
            input.kind,
            ResidentValueKind::String | ResidentValueKind::Snapshot
        ) {
            let payload_id = MemoryObjectId::new(next_id);
            next_id = checked_next(next_id)?;
            let payload_key = (input.class, 0);
            let payload_offset = *payload_cursors.get(&payload_key).unwrap_or(&0);
            let payload = AllocationPlan {
                id: payload_id,
                owner: input.owner.clone(),
                role: AllocationRole::VariablePayload,
                slot: None,
                space: MemorySpace::ResidentCpu,
                current_bytes: input.footprint.payload_bytes,
                capacity_bytes: input.footprint.payload_bytes,
                payload_block_capacity: input.footprint.retained_nodes.max(1),
                alignment: 1,
                lifetime,
                placement: ArenaPlacement {
                    arena: resident_payload_arena_id(payload_key)?,
                    offset: payload_offset,
                },
                reuse_group: None,
            };
            payload_cursors.insert(
                payload_key,
                payload_offset
                    .checked_add(input.footprint.payload_bytes)
                    .ok_or(MemoryPlanError::ArithmeticOverflow {
                        field: "resident payload arena capacity",
                    })?,
            );
            payload_members
                .entry(payload_key)
                .or_default()
                .push(payload_id);
            demand = checked_demand_add(demand, allocation_demand(&payload))?;
            allocations.push(payload);
        }

        let mut transaction = TransactionRequirement::None;
        if input.class == PlannedValueClass::State {
            let next = MemoryObjectId::new(next_id);
            next_id = checked_next(next_id)?;
            let next_key = (input.class, input.kind, 1);
            let next_offset = *cursors.get(&next_key).unwrap_or(&0);
            let next_arena = resident_arena_id(next_key)?;
            let staged = AllocationPlan {
                id: next,
                owner: input.owner.clone(),
                role: AllocationRole::TransactionStage,
                slot: Some(resident_planned_slot(input.kind)),
                space: MemorySpace::ResidentCpu,
                current_bytes: bytes,
                capacity_bytes: bytes,
                payload_block_capacity: 0,
                alignment: slot.alignment,
                lifetime: MemoryLifetime::Activation,
                placement: ArenaPlacement {
                    arena: next_arena,
                    offset: next_offset,
                },
                reuse_group: None,
            };
            cursors.insert(
                next_key,
                next_offset
                    .checked_add(bytes)
                    .ok_or(MemoryPlanError::ArithmeticOverflow {
                        field: "resident state buffer capacity",
                    })?,
            );
            members.entry(next_key).or_default().push(next);
            demand = checked_demand_add(demand, allocation_demand(&staged))?;
            allocations.push(staged);
            if matches!(
                input.kind,
                ResidentValueKind::String | ResidentValueKind::Snapshot
            ) {
                let payload_id = MemoryObjectId::new(next_id);
                next_id = checked_next(next_id)?;
                let payload_key = (input.class, 1);
                let payload_offset = *payload_cursors.get(&payload_key).unwrap_or(&0);
                let payload = AllocationPlan {
                    id: payload_id,
                    owner: input.owner.clone(),
                    role: AllocationRole::TransactionStage,
                    slot: None,
                    space: MemorySpace::ResidentCpu,
                    current_bytes: 0,
                    capacity_bytes: input.footprint.payload_bytes,
                    payload_block_capacity: input.footprint.retained_nodes.max(1),
                    alignment: 1,
                    lifetime: MemoryLifetime::Activation,
                    placement: ArenaPlacement {
                        arena: resident_payload_arena_id(payload_key)?,
                        offset: payload_offset,
                    },
                    reuse_group: None,
                };
                payload_cursors.insert(
                    payload_key,
                    payload_offset
                        .checked_add(input.footprint.payload_bytes)
                        .ok_or(MemoryPlanError::ArithmeticOverflow {
                            field: "resident staged payload capacity",
                        })?,
                );
                payload_members
                    .entry(payload_key)
                    .or_default()
                    .push(payload_id);
                demand = checked_demand_add(demand, allocation_demand(&payload))?;
                allocations.push(payload);
            }
            transaction = TransactionRequirement::DoubleBuffer { current: id, next };
        }
        let layout = resident_value_layout(&input, slot, bytes)?;
        if let Some(value_slot) = input.slot {
            values.push(ValueMemoryPlan {
                slot: value_slot,
                object: id,
                descriptor: input.descriptor,
                layout,
                class: input.class,
                producer: input.producer,
                lifetime,
                alias_group: None,
                reuse_group: None,
                transaction,
            });
        }
        allocations.push(allocation);
    }
    allocations.sort_by_key(|allocation| allocation.id);
    values.sort_by_key(|value| value.slot);
    let mut arenas = cursors
        .into_iter()
        .map(|(key, capacity_bytes)| {
            let id = resident_arena_id(key)?;
            let alignment = resident_slot_layout(&target, key.1).alignment;
            Ok(ArenaPlan {
                id,
                space: MemorySpace::ResidentCpu,
                backing: ArenaBackingKind::ContiguousBytes,
                alignment,
                capacity_bytes,
                members: members.remove(&key).unwrap_or_default().into_boxed_slice(),
            })
        })
        .collect::<Result<Vec<_>, MemoryPlanError>>()?;
    arenas.sort_by_key(|arena| arena.id);
    for (key, capacity_bytes) in payload_cursors {
        arenas.push(ArenaPlan {
            id: resident_payload_arena_id(key)?,
            space: MemorySpace::ResidentCpu,
            backing: ArenaBackingKind::IndirectOwnedPayloads,
            alignment: 1,
            capacity_bytes,
            members: payload_members
                .remove(&key)
                .unwrap_or_default()
                .into_boxed_slice(),
        });
    }
    arenas.sort_by_key(|arena| arena.id);
    let budget_violations = resident_budget_violations(
        &allocations,
        &values,
        &footprints_by_owner,
        demand,
        target.limits,
    )?;
    Ok(ResidentArenaProjection {
        plan: ProgramMemoryPlan {
            values: values.into_boxed_slice(),
            call_nodes: Box::new([]),
            calls: Box::new([]),
            allocations: allocations.into_boxed_slice(),
            arenas: arenas.into_boxed_slice(),
            transfers: Box::new([]),
            budget_limits: target.limits,
            metadata_demand: ResourceDemand::default(),
            peak: demand,
            budget_violations,
        },
        element_offsets: offsets,
    })
}

/// Finalizes the current variable-payload witnesses after the existing
/// Resident activation path has materialized activation values and initial
/// state. Stable zero-capacity payload objects are present in the preliminary
/// plan, so this updates only their sizes and placements; object identities
/// and every call/transaction reference remain unchanged.
pub fn finalize_resident_current_footprints(
    plan: &mut ProgramMemoryPlan,
    footprints: &BTreeMap<MemoryObjectOwner, mech_core::CurrentMemoryFootprint>,
) -> Result<(), MemoryPlanError> {
    let allocation_by_id = resident_allocation_lookup(&plan.allocations);
    for value in &mut plan.values {
        let owner = &allocation_by_id(value.object)
            .ok_or(MemoryPlanError::DescriptorMismatch)?
            .owner;
        let footprint = footprints
            .get(owner)
            .ok_or(MemoryPlanError::DescriptorMismatch)?;
        if footprint.logical_elements != value.layout.current_elements {
            return Err(MemoryPlanError::DescriptorMismatch);
        }
        value.layout.payload.current_bytes = footprint.payload_bytes;
        value.layout.payload.required_bytes = footprint.payload_bytes;
        value.layout.payload.current_nodes = footprint.retained_nodes;
        value.layout.payload.required_nodes = footprint.retained_nodes;
    }

    let payload_arenas = [
        (PlannedValueClass::Constant, 0_u8),
        (PlannedValueClass::Input, 0),
        (PlannedValueClass::State, 0),
        (PlannedValueClass::State, 1),
        (PlannedValueClass::Scratch, 0),
    ]
    .into_iter()
    .map(|key| Ok((resident_payload_arena_id(key)?, key.1)))
    .collect::<Result<BTreeMap<_, _>, MemoryPlanError>>()?;

    for allocation in &mut plan.allocations {
        let Some(&buffer) = payload_arenas.get(&allocation.placement.arena) else {
            continue;
        };
        let footprint = footprints
            .get(&allocation.owner)
            .ok_or(MemoryPlanError::DescriptorMismatch)?;
        allocation.current_bytes = if buffer == 0 {
            footprint.payload_bytes
        } else {
            0
        };
        allocation.capacity_bytes = footprint.payload_bytes;
    }

    let mut payload_offsets = BTreeMap::<MemoryArenaId, u64>::new();
    for allocation in &mut plan.allocations {
        if !payload_arenas.contains_key(&allocation.placement.arena) {
            continue;
        }
        let offset = payload_offsets
            .entry(allocation.placement.arena)
            .or_default();
        allocation.placement.offset = *offset;
        *offset = offset.checked_add(allocation.capacity_bytes).ok_or(
            MemoryPlanError::ArithmeticOverflow {
                field: "resident finalized payload arena capacity",
            },
        )?;
    }
    for arena in &mut plan.arenas {
        if payload_arenas.contains_key(&arena.id) {
            arena.capacity_bytes = payload_offsets.get(&arena.id).copied().unwrap_or(0);
        }
    }

    let mut demand = recompute_program_peak(plan)?;
    for footprint in footprints.values() {
        demand.retained_nodes = demand
            .retained_nodes
            .checked_add(footprint.retained_nodes)
            .ok_or(MemoryPlanError::ArithmeticOverflow {
                field: "resident finalized retained nodes",
            })?;
    }
    plan.peak = demand;
    plan.budget_violations = resident_budget_violations(
        &plan.allocations,
        &plan.values,
        footprints,
        demand,
        plan.budget_limits,
    )?;
    Ok(())
}

fn resident_allocation_lookup<'a>(
    allocations: &'a [AllocationPlan],
) -> impl Fn(MemoryObjectId) -> Option<&'a AllocationPlan> + Copy {
    let dense = allocations
        .iter()
        .enumerate()
        .all(|(index, allocation)| index == allocation.id.get() as usize);
    move |id| {
        if dense {
            allocations.get(id.get() as usize)
        } else {
            allocations.iter().find(|allocation| allocation.id == id)
        }
    }
}

fn resident_budget_violations(
    allocations: &[AllocationPlan],
    values: &[ValueMemoryPlan],
    footprints_by_owner: &BTreeMap<MemoryObjectOwner, mech_core::CurrentMemoryFootprint>,
    demand: ResourceDemand,
    limits: mech_core::MemoryBudgetLimits,
) -> Result<Box<[mech_core::MemoryBudgetViolation]>, MemoryPlanError> {
    let mut violations = Vec::new();
    let mut output_bytes_by_owner = BTreeMap::<_, Option<u64>>::new();
    for allocation in allocations {
        if matches!(
            allocation.role,
            AllocationRole::FixedStorage | AllocationRole::VariablePayload
        ) {
            let bytes = output_bytes_by_owner
                .entry(&allocation.owner)
                .or_insert(Some(0));
            *bytes = bytes.and_then(|total| total.checked_add(allocation.capacity_bytes));
        }
        violations.extend(mech_core::evaluate_aggregate_memory_budget(
            allocation.owner.clone(),
            allocation_demand(allocation),
            0,
            limits,
        ));
    }
    // A storage lane is not necessarily an operation output. External inputs
    // and literal constants participate in aggregate memory admission, but
    // only values with a producing call carry that call's output limits.
    // Retain producer identity even for activation-folded constants.
    let allocation_by_id = resident_allocation_lookup(allocations);
    for value in values.iter().filter(|value| value.producer.is_some()) {
        let owner = &allocation_by_id(value.object)
            .ok_or(MemoryPlanError::DescriptorMismatch)?
            .owner;
        let footprint = footprints_by_owner
            .get(owner)
            .ok_or(MemoryPlanError::DescriptorMismatch)?;
        let output_bytes = output_bytes_by_owner
            .get(owner)
            .copied()
            .unwrap_or(Some(0))
            .ok_or(MemoryPlanError::ArithmeticOverflow {
                field: "resident published output bytes",
            })?;
        violations.extend(mech_core::evaluate_call_memory_budget(
            owner.clone(),
            ResourceDemand {
                retained_nodes: footprint.retained_nodes,
                output_elements: footprint.logical_elements,
                ..ResourceDemand::default()
            },
            output_bytes,
            0,
            limits,
        ));
    }
    violations.extend(mech_core::evaluate_aggregate_memory_budget(
        allocations
            .first()
            .map(|allocation| allocation.owner.clone())
            .unwrap_or(MemoryObjectOwner::NodeScratch {
                node: mech_core::NodeId::new(0),
                ordinal: 0,
            }),
        demand,
        0,
        limits,
    ));
    violations.sort();
    violations.dedup();
    Ok(violations.into_boxed_slice())
}

pub fn resident_storage_descriptor(
    descriptor: &mech_core::ResolvedValueDescriptor,
    kind: ResidentValueKind,
    lifetime: MemoryLifetime,
) -> Result<PhysicalStorageDescriptor, MemoryPlanError> {
    let scalar = match kind {
        ResidentValueKind::Bool => Some(ScalarMemoryKind::Bool),
        ResidentValueKind::Index => Some(ScalarMemoryKind::Index),
        ResidentValueKind::F64 => Some(ScalarMemoryKind::Floating(mech_core::FloatWidth::W64)),
        ResidentValueKind::String => Some(ScalarMemoryKind::String),
        ResidentValueKind::Snapshot => None,
    };
    let semantic_topology = descriptor
        .schema()
        .type_memory_contract()
        .map_err(|_| MemoryPlanError::DescriptorMismatch)?
        .topology;
    let topology = match semantic_topology {
        mech_core::MemoryTopology::Scalar(_) => scalar
            .map(StorageTopology::Scalar)
            .unwrap_or(StorageTopology::CanonicalValue),
        mech_core::MemoryTopology::DenseSequence { .. } => {
            scalar.map_or(StorageTopology::CanonicalValue, |element| {
                StorageTopology::DenseSequence {
                    element: StorageElementKind::Scalar(element),
                }
            })
        }
        _ => StorageTopology::CanonicalValue,
    };
    let extent = match topology {
        StorageTopology::Scalar(_) => StorageExtentCapability::Single,
        StorageTopology::DenseSequence { .. } => {
            StorageExtentCapability::ResizableDimensions(vec![None, None].into_boxed_slice())
        }
        StorageTopology::CanonicalValue => StorageExtentCapability::Any,
        _ => return Err(MemoryPlanError::UnsupportedStorageLayout),
    };
    Ok(PhysicalStorageDescriptor {
        capabilities: StorageCapabilityDescriptor {
            topology,
            extent,
            addressing: StorageAddressingCapabilities {
                whole_value: true,
                positional: mech_core::PositionalAddressingCapability::AnyRank,
                named_members: kind == ResidentValueKind::Snapshot,
                keyed_members: kind == ResidentValueKind::Snapshot,
                arbitrary_regions: true,
            },
            canonicalization: StorageCanonicalizationCapabilities {
                self_describing: kind == ResidentValueKind::Snapshot,
                recursive: kind == ResidentValueKind::Snapshot
                    || matches!(
                        semantic_topology,
                        mech_core::MemoryTopology::DenseSequence { .. }
                    ),
                tagged: kind == ResidentValueKind::Snapshot,
                ordered_keys: kind == ResidentValueKind::Snapshot,
                unique_keys: kind == ResidentValueKind::Snapshot,
            },
            access: StorageAccessCapabilities {
                readable: true,
                writable: true,
                replaceable: true,
                region_mutable: true,
                canonical_snapshot: true,
            },
            ownership: StorageOwnershipCapabilities {
                shared_read: true,
                exclusive_write: true,
                owned_value: true,
                detachable: true,
            },
            publication: StoragePublicationCapabilities {
                atomic_replace: true,
                preserves_previous_on_failure: true,
            },
            accounting: StorageAccountingCapability::CanonicalSnapshot,
        },
        slot: match kind {
            ResidentValueKind::Bool => PlannedSlotKind::FixedScalar(ScalarMemoryKind::Bool),
            ResidentValueKind::Index => PlannedSlotKind::FixedScalar(ScalarMemoryKind::Index),
            ResidentValueKind::F64 => {
                PlannedSlotKind::FixedScalar(ScalarMemoryKind::Floating(mech_core::FloatWidth::W64))
            }
            ResidentValueKind::String => PlannedSlotKind::StringHeader,
            ResidentValueKind::Snapshot => PlannedSlotKind::CanonicalValueHandle,
        },
        space: MemorySpace::ResidentCpu,
        lifetime,
        reusable_turn_temporary: matches!(lifetime, MemoryLifetime::Turn { .. }),
    })
}

pub fn resident_arena_id(
    key: (PlannedValueClass, ResidentValueKind, u8),
) -> Result<MemoryArenaId, MemoryPlanError> {
    let class = match key.0 {
        PlannedValueClass::Constant => 0_u32,
        PlannedValueClass::Input => 1,
        PlannedValueClass::State => 2,
        PlannedValueClass::PublishedOutput => {
            return Err(MemoryPlanError::DescriptorMismatch);
        }
        PlannedValueClass::Scratch => 3,
    };
    let kind = match key.1 {
        ResidentValueKind::Bool => 0_u32,
        ResidentValueKind::Index => 1,
        ResidentValueKind::F64 => 2,
        ResidentValueKind::String => 3,
        ResidentValueKind::Snapshot => 4,
    };
    let raw = u32::from(key.2)
        .checked_mul(20)
        .and_then(|base| {
            class
                .checked_mul(5)
                .and_then(|class| base.checked_add(class))
        })
        .and_then(|base| base.checked_add(kind))
        .ok_or(MemoryPlanError::ArithmeticOverflow {
            field: "resident arena id",
        })?;
    Ok(MemoryArenaId::new(raw))
}

pub(crate) fn resident_payload_arena_id(
    key: (PlannedValueClass, u8),
) -> Result<MemoryArenaId, MemoryPlanError> {
    let class = match key.0 {
        PlannedValueClass::Constant => 0_u32,
        PlannedValueClass::Input => 1,
        PlannedValueClass::State => 2,
        PlannedValueClass::PublishedOutput => {
            return Err(MemoryPlanError::DescriptorMismatch);
        }
        PlannedValueClass::Scratch => 3,
    };
    let raw = u32::from(key.1)
        .checked_mul(4)
        .and_then(|base| base.checked_add(class))
        .and_then(|value| value.checked_add(40))
        .ok_or(MemoryPlanError::ArithmeticOverflow {
            field: "resident payload arena id",
        })?;
    Ok(MemoryArenaId::new(raw))
}

/// Adds the turn-scoped capture backing for an external effect to the shared
/// resident plan and returns its element offset in the dedicated effect arena.
pub fn plan_resident_effect_payload(
    plan: &mut ProgramMemoryPlan,
    node: mech_core::NodeId,
    position: u32,
    kind: ResidentValueKind,
    elements: u64,
) -> Result<usize, MemoryPlanError> {
    plan_resident_saved_value(
        plan,
        position,
        kind,
        elements,
        1,
        MemoryObjectOwner::NodeInput { node, port: 0 },
        false,
    )
}

/// Plan the prior derived RMW output used for final change detection.
pub fn plan_resident_rmw_previous(
    plan: &mut ProgramMemoryPlan,
    node: mech_core::NodeId,
    position: u32,
    kind: ResidentValueKind,
    elements: u64,
) -> Result<usize, MemoryPlanError> {
    plan_resident_saved_value(
        plan,
        position,
        kind,
        elements,
        2,
        MemoryObjectOwner::TransactionStage { node, output: 0 },
        true,
    )
}

fn plan_resident_saved_value(
    plan: &mut ProgramMemoryPlan,
    position: u32,
    kind: ResidentValueKind,
    elements: u64,
    buffer: u8,
    owner: MemoryObjectOwner,
    reuse_turn_local: bool,
) -> Result<usize, MemoryPlanError> {
    let target = TargetMemoryProfile::current_resident_cpu()?;
    let slot = resident_slot_layout(&target, kind);
    let bytes = elements
        .checked_mul(slot.bytes)
        .ok_or(MemoryPlanError::ArithmeticOverflow {
            field: "resident saved-value payload bytes",
        })?;
    let key = (PlannedValueClass::Scratch, kind, buffer);
    let arena_id = resident_arena_id(key)?;
    let mut arenas = plan.arenas.to_vec();
    let arena_index = match arenas.iter().position(|arena| arena.id == arena_id) {
        Some(index) => index,
        None => {
            arenas.push(ArenaPlan {
                id: arena_id,
                space: MemorySpace::ResidentCpu,
                backing: ArenaBackingKind::ContiguousBytes,
                alignment: slot.alignment,
                capacity_bytes: 0,
                members: Box::new([]),
            });
            arenas.len() - 1
        }
    };
    let offset_bytes = if reuse_turn_local {
        0
    } else {
        arenas[arena_index].capacity_bytes
    };
    let end = if reuse_turn_local {
        arenas[arena_index].capacity_bytes.max(bytes)
    } else {
        offset_bytes
            .checked_add(bytes)
            .ok_or(MemoryPlanError::ArithmeticOverflow {
                field: "resident saved-value arena capacity",
            })?
    };
    let id = MemoryObjectId::new(u32::try_from(plan.allocations.len()).map_err(|_| {
        MemoryPlanError::ArithmeticOverflow {
            field: "resident saved-value memory-object id",
        }
    })?);
    let (first, last) = super::schedule_points(position)?;
    let reuse_group = if reuse_turn_local {
        if let Some(group) = plan
            .allocations
            .iter()
            .find(|allocation| allocation.placement.arena == arena_id)
            .and_then(|allocation| allocation.reuse_group)
        {
            Some(group)
        } else {
            let raw = plan
                .allocations
                .iter()
                .filter_map(|allocation| allocation.reuse_group)
                .map(ReuseGroupId::get)
                .max()
                .map_or(Ok(0), |value| {
                    value
                        .checked_add(1)
                        .ok_or(MemoryPlanError::ArithmeticOverflow {
                            field: "resident saved-value reuse group",
                        })
                })?;
            Some(ReuseGroupId::new(raw))
        }
    } else {
        None
    };
    let allocation = AllocationPlan {
        id,
        owner: owner.clone(),
        role: AllocationRole::Scratch,
        slot: Some(resident_planned_slot(kind)),
        space: MemorySpace::ResidentCpu,
        current_bytes: bytes,
        capacity_bytes: bytes,
        payload_block_capacity: 0,
        alignment: slot.alignment,
        lifetime: MemoryLifetime::Turn { first, last },
        placement: ArenaPlacement {
            arena: arena_id,
            offset: offset_bytes,
        },
        reuse_group,
    };
    let mut allocations = plan.allocations.to_vec();
    allocations.push(allocation);
    arenas[arena_index].capacity_bytes = end;
    let mut members = arenas[arena_index].members.to_vec();
    members.push(id);
    arenas[arena_index].members = members.into_boxed_slice();
    arenas.sort_by_key(|arena| arena.id);
    plan.allocations = allocations.into_boxed_slice();
    plan.arenas = arenas.into_boxed_slice();
    if reuse_turn_local {
        plan.peak.turn_peak_bytes = recompute_program_peak(plan)?.turn_peak_bytes;
    } else {
        plan.peak.turn_peak_bytes = plan.peak.turn_peak_bytes.checked_add(bytes).ok_or(
            MemoryPlanError::ArithmeticOverflow {
                field: "resident saved-value turn peak",
            },
        )?;
    }
    let mut violations = plan.budget_violations.to_vec();
    violations.extend(mech_core::evaluate_aggregate_memory_budget(
        owner,
        allocation_demand(
            plan.allocations
                .last()
                .ok_or(MemoryPlanError::DescriptorMismatch)?,
        ),
        0,
        plan.budget_limits,
    ));
    violations.extend(mech_core::evaluate_aggregate_memory_budget(
        plan.allocations
            .last()
            .ok_or(MemoryPlanError::DescriptorMismatch)?
            .owner
            .clone(),
        plan.peak,
        0,
        plan.budget_limits,
    ));
    violations.sort();
    violations.dedup();
    plan.budget_violations = violations.into_boxed_slice();
    Ok(usize::try_from(offset_bytes / slot.bytes)
        .map_err(|_| MemoryPlanError::TargetAddressOverflow)?)
}

fn resident_slot_layout(target: &TargetMemoryProfile, kind: ResidentValueKind) -> SlotLayout {
    match kind {
        ResidentValueKind::Bool => target.primitives.bool_slot,
        ResidentValueKind::Index => target.primitives.index_slot,
        ResidentValueKind::F64 => target.primitives.f64_slot,
        ResidentValueKind::String => target.primitives.string_header,
        ResidentValueKind::Snapshot => target.primitives.canonical_value_handle,
    }
}

fn resident_planned_slot(kind: ResidentValueKind) -> PlannedSlotKind {
    match kind {
        ResidentValueKind::Bool => PlannedSlotKind::FixedScalar(ScalarMemoryKind::Bool),
        ResidentValueKind::Index => PlannedSlotKind::FixedScalar(ScalarMemoryKind::Index),
        ResidentValueKind::F64 => {
            PlannedSlotKind::FixedScalar(ScalarMemoryKind::Floating(mech_core::FloatWidth::W64))
        }
        ResidentValueKind::String => PlannedSlotKind::StringHeader,
        ResidentValueKind::Snapshot => PlannedSlotKind::CanonicalValueHandle,
    }
}

fn resident_value_layout(
    input: &ResidentValuePlanInput,
    slot: SlotLayout,
    bytes: u64,
) -> Result<ValueLayoutPlan, MemoryPlanError> {
    let dimensions = input.descriptor.current_extents().unwrap_or_default();
    let axes = dimensions
        .iter()
        .copied()
        .map(|current| AxisCapacityPlan {
            current,
            capacity: CapacityRequirement {
                current,
                required: current,
                maximum: Some(current),
                authority: CapacityAuthority::ActivationSemantic,
                growth: GrowthPolicy::Fixed,
            },
            evolution: mech_core::ExtentEvolution::ActivationFixed,
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let strides_bytes = if dimensions.len() == 2 {
        vec![
            slot.bytes,
            dimensions[0]
                .checked_mul(slot.bytes)
                .ok_or(MemoryPlanError::ArithmeticOverflow {
                    field: "resident column stride",
                })?,
        ]
        .into_boxed_slice()
    } else {
        Box::new([])
    };
    Ok(ValueLayoutPlan {
        storage: match input.kind {
            ResidentValueKind::Snapshot => StorageLayoutClass::CanonicalSnapshot {
                topology: input
                    .descriptor
                    .schema()
                    .type_memory_contract()
                    .map_err(|_| MemoryPlanError::DescriptorMismatch)?
                    .topology,
            },
            ResidentValueKind::String if dimensions.is_empty() => StorageLayoutClass::Scalar {
                slot: PlannedSlotKind::StringHeader,
            },
            kind => StorageLayoutClass::DenseColumnMajor {
                slot: match kind {
                    ResidentValueKind::Bool => PlannedSlotKind::FixedScalar(ScalarMemoryKind::Bool),
                    ResidentValueKind::Index => {
                        PlannedSlotKind::FixedScalar(ScalarMemoryKind::Index)
                    }
                    ResidentValueKind::F64 => PlannedSlotKind::FixedScalar(
                        ScalarMemoryKind::Floating(mech_core::FloatWidth::W64),
                    ),
                    ResidentValueKind::String => PlannedSlotKind::StringHeader,
                    ResidentValueKind::Snapshot => unreachable!(),
                },
            },
        },
        axes,
        current_elements: input.elements,
        capacity_elements: CapacityRequirement {
            current: input.elements,
            required: input.elements,
            maximum: Some(input.elements),
            authority: CapacityAuthority::ActivationSemantic,
            growth: GrowthPolicy::Fixed,
        },
        slot,
        strides_bytes,
        current_address_span_bytes: bytes,
        capacity_bytes: bytes,
        payload: PayloadCapacityPlan {
            current_bytes: input.footprint.payload_bytes,
            required_bytes: input.footprint.payload_bytes,
            maximum_bytes: None,
            current_nodes: input.footprint.retained_nodes,
            required_nodes: input.footprint.retained_nodes,
            maximum_nodes: None,
            authority: CapacityAuthority::CurrentValueWitness,
            growth: GrowthPolicy::ReplanBeforeGrowth,
        },
    })
}

fn allocation_demand(allocation: &AllocationPlan) -> ResourceDemand {
    let mut demand = ResourceDemand::default();
    match allocation.lifetime {
        MemoryLifetime::Program => demand.persistent_bytes = allocation.capacity_bytes,
        MemoryLifetime::Activation => demand.activation_bytes = allocation.capacity_bytes,
        MemoryLifetime::Turn { .. } => demand.turn_peak_bytes = allocation.capacity_bytes,
        MemoryLifetime::Transaction { .. } => {
            demand.transaction_peak_bytes = allocation.capacity_bytes
        }
        MemoryLifetime::Transfer { .. } => demand.transfer_bytes = allocation.capacity_bytes,
    }
    demand
}

fn checked_next(value: u32) -> Result<u32, MemoryPlanError> {
    value
        .checked_add(1)
        .ok_or(MemoryPlanError::ArithmeticOverflow {
            field: "resident memory-object id",
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::{DimensionExpr, FloatWidth, SchemaBody, SchemaDraft};

    fn string_descriptor() -> mech_core::ResolvedValueDescriptor {
        let schema = SchemaDraft {
            dimension_parameters: Box::new([]),
            body: SchemaBody::String,
        }
        .finalize()
        .unwrap();
        let shape = schema.instantiate_shape(Box::new([])).unwrap();
        mech_core::ResolvedValueDescriptor::from_schema(schema, shape).unwrap()
    }

    #[test]
    fn resident_arena_ids_are_stable_and_state_buffers_are_distinct() {
        let current =
            resident_arena_id((PlannedValueClass::State, ResidentValueKind::F64, 0)).unwrap();
        let next =
            resident_arena_id((PlannedValueClass::State, ResidentValueKind::F64, 1)).unwrap();
        assert_eq!(current, MemoryArenaId::new(12));
        assert_eq!(next, MemoryArenaId::new(32));
    }

    #[test]
    fn resident_effect_payload_retains_its_typed_arena_slot() {
        let mut projection = plan_resident_arenas(&[]).unwrap();
        plan_resident_effect_payload(
            &mut projection.plan,
            mech_core::NodeId::new(7),
            0,
            ResidentValueKind::Bool,
            3,
        )
        .unwrap();
        let effect = projection
            .plan
            .allocations
            .iter()
            .find(|allocation| {
                allocation.owner
                    == MemoryObjectOwner::NodeInput {
                        node: mech_core::NodeId::new(7),
                        port: 0,
                    }
            })
            .unwrap();
        assert_eq!(
            effect.slot,
            Some(PlannedSlotKind::FixedScalar(ScalarMemoryKind::Bool))
        );
    }

    #[test]
    fn resident_rmw_backups_reuse_one_non_overlapping_region_per_kind() {
        let mut projection = plan_resident_arenas(&[]).unwrap();
        projection.plan.budget_limits.max_temporary_bytes = Some(48);
        let first = plan_resident_rmw_previous(
            &mut projection.plan,
            mech_core::NodeId::new(7),
            1,
            ResidentValueKind::F64,
            3,
        )
        .unwrap();
        let second = plan_resident_rmw_previous(
            &mut projection.plan,
            mech_core::NodeId::new(8),
            4,
            ResidentValueKind::F64,
            5,
        )
        .unwrap();
        assert_eq!((first, second), (0, 0));
        assert_eq!(projection.plan.allocations.len(), 2);
        let group = projection.plan.allocations[0].reuse_group.unwrap();
        assert!(
            projection
                .plan
                .allocations
                .iter()
                .all(|allocation| allocation.reuse_group == Some(group))
        );
        let arena = projection
            .plan
            .arenas
            .iter()
            .find(|arena| arena.id == projection.plan.allocations[0].placement.arena)
            .unwrap();
        assert_eq!(arena.capacity_bytes, 5 * 8);
        assert_eq!(projection.plan.peak.turn_peak_bytes, 5 * 8);
        assert!(
            projection.plan.budget_violations.is_empty(),
            "the 48-byte budget admits the 40-byte simultaneous peak, not the 64-byte sum"
        );
        crate::memory_runtime::ManagedProgramMemory::realize(&projection.plan).unwrap();
    }

    #[test]
    fn resident_arena_admission_uses_semantic_elements_not_only_lane_bytes() {
        let schema = SchemaDraft {
            dimension_parameters: Box::new([]),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::FloatingPoint(FloatWidth::W64)),
                dimensions: vec![DimensionExpr::Constant(1), DimensionExpr::Constant(65_537)]
                    .into_boxed_slice(),
            },
        }
        .finalize()
        .unwrap();
        let shape = schema.instantiate_shape(Box::new([])).unwrap();
        let descriptor = mech_core::ResolvedValueDescriptor::from_schema(schema, shape).unwrap();
        let projection = plan_resident_arenas(&[ResidentValuePlanInput {
            owner: MemoryObjectOwner::Slot(mech_core::CellSlotId::new(0)),
            slot: Some(mech_core::CellSlotId::new(0)),
            descriptor,
            class: PlannedValueClass::Scratch,
            kind: ResidentValueKind::F64,
            elements: 65_537,
            footprint: mech_core::CurrentMemoryFootprint {
                logical_elements: 65_537,
                ..mech_core::CurrentMemoryFootprint::default()
            },
            lifetime: MemoryLifetime::Activation,
            producer: Some(mech_core::NodeId::new(0)),
        }])
        .unwrap();
        assert!(projection.plan.budget_violations.iter().any(|violation| {
            violation.dimension == mech_core::MemoryBudgetDimension::OutputElements
                && violation.required == 65_537
        }));
    }

    #[test]
    fn resident_inputs_and_constants_do_not_inherit_call_output_limits() {
        let target = TargetMemoryProfile::current_resident_cpu().unwrap();
        let elements = target.limits.max_output_elements.unwrap() + 1;
        let schema = SchemaDraft {
            dimension_parameters: Box::new([]),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::FloatingPoint(FloatWidth::W64)),
                dimensions: vec![
                    DimensionExpr::Constant(1),
                    DimensionExpr::Constant(elements),
                ]
                .into_boxed_slice(),
            },
        }
        .finalize()
        .unwrap();
        let shape = schema.instantiate_shape(Box::new([])).unwrap();
        let descriptor = mech_core::ResolvedValueDescriptor::from_schema(schema, shape).unwrap();
        let footprint = mech_core::CurrentMemoryFootprint {
            logical_elements: elements,
            ..mech_core::CurrentMemoryFootprint::default()
        };
        for (owner, slot, class) in [
            (
                MemoryObjectOwner::Constant(mech_core::ConstantId::new(0)),
                None,
                PlannedValueClass::Constant,
            ),
            (
                MemoryObjectOwner::Slot(mech_core::CellSlotId::new(0)),
                Some(mech_core::CellSlotId::new(0)),
                PlannedValueClass::Input,
            ),
        ] {
            let mut projection = plan_resident_arenas(&[ResidentValuePlanInput {
                owner: owner.clone(),
                slot,
                descriptor: descriptor.clone(),
                class,
                kind: ResidentValueKind::F64,
                elements,
                footprint,
                lifetime: MemoryLifetime::Activation,
                producer: None,
            }])
            .unwrap();
            assert!(projection.plan.budget_violations.is_empty());
            let footprints = BTreeMap::from([(owner, footprint)]);
            finalize_resident_current_footprints(&mut projection.plan, &footprints).unwrap();
            assert!(projection.plan.budget_violations.is_empty());

            // Removing the output quota does not remove the input's actual
            // backing from the aggregate memory plan.
            assert_eq!(projection.plan.peak.activation_bytes, elements * 8);
        }
    }

    #[test]
    fn resident_projection_retains_string_and_snapshot_footprint_witnesses() {
        let descriptor = string_descriptor();
        let footprint = mech_core::CurrentMemoryFootprint {
            logical_elements: 1,
            payload_bytes: 7,
            retained_nodes: 1,
            ..mech_core::CurrentMemoryFootprint::default()
        };
        let projection = plan_resident_arenas(&[ResidentValuePlanInput {
            owner: MemoryObjectOwner::Slot(mech_core::CellSlotId::new(0)),
            slot: Some(mech_core::CellSlotId::new(0)),
            descriptor,
            class: PlannedValueClass::Input,
            kind: ResidentValueKind::String,
            elements: 1,
            footprint,
            lifetime: MemoryLifetime::Activation,
            producer: None,
        }])
        .unwrap();
        assert_eq!(projection.plan.values[0].layout.payload.current_bytes, 7);
        assert_eq!(projection.plan.values[0].layout.payload.current_nodes, 1);
        assert!(projection.plan.allocations.iter().any(|allocation| {
            allocation.role == AllocationRole::VariablePayload
                && allocation.current_bytes == 7
                && allocation.capacity_bytes == 7
        }));
    }

    #[test]
    fn resident_payload_identity_survives_current_footprint_finalization() {
        let descriptor = string_descriptor();
        let owner = MemoryObjectOwner::Slot(mech_core::CellSlotId::new(0));
        let mut projection = plan_resident_arenas(&[ResidentValuePlanInput {
            owner: owner.clone(),
            slot: Some(mech_core::CellSlotId::new(0)),
            descriptor,
            class: PlannedValueClass::Constant,
            kind: ResidentValueKind::String,
            elements: 1,
            footprint: mech_core::CurrentMemoryFootprint {
                logical_elements: 1,
                ..mech_core::CurrentMemoryFootprint::default()
            },
            lifetime: MemoryLifetime::Program,
            producer: Some(mech_core::NodeId::new(0)),
        }])
        .unwrap();
        let payload_id = projection
            .plan
            .allocations
            .iter()
            .find(|allocation| allocation.role == AllocationRole::VariablePayload)
            .unwrap()
            .id;
        assert_eq!(
            projection
                .plan
                .allocations
                .iter()
                .find(|allocation| allocation.id == payload_id)
                .unwrap()
                .capacity_bytes,
            0
        );

        finalize_resident_current_footprints(
            &mut projection.plan,
            &BTreeMap::from([(
                owner,
                mech_core::CurrentMemoryFootprint {
                    logical_elements: 1,
                    payload_bytes: 9,
                    retained_nodes: 1,
                    ..mech_core::CurrentMemoryFootprint::default()
                },
            )]),
        )
        .unwrap();

        assert_eq!(projection.plan.values[0].layout.payload.current_bytes, 9);
        let payload = projection
            .plan
            .allocations
            .iter()
            .find(|allocation| allocation.id == payload_id)
            .unwrap();
        assert_eq!(payload.current_bytes, 9);
        assert_eq!(payload.capacity_bytes, 9);
        assert!(projection.plan.budget_violations.is_empty());
    }

    #[test]
    fn metadata_baseline_survives_refinement_and_replacement_once() {
        let owner = MemoryObjectOwner::Slot(mech_core::CellSlotId::new(0));
        let footprint = mech_core::CurrentMemoryFootprint {
            logical_elements: 1,
            payload_bytes: 9,
            retained_nodes: 3,
            ..mech_core::CurrentMemoryFootprint::default()
        };
        let mut plan = plan_resident_arenas(&[ResidentValuePlanInput {
            owner: owner.clone(),
            slot: Some(mech_core::CellSlotId::new(0)),
            descriptor: string_descriptor(),
            class: PlannedValueClass::Constant,
            kind: ResidentValueKind::String,
            elements: 1,
            footprint,
            lifetime: MemoryLifetime::Program,
            producer: None,
        }])
        .unwrap()
        .plan;
        let base = plan.peak;
        let metadata_owner = MemoryObjectOwner::NodeScratch {
            node: mech_core::NodeId::new(7),
            ordinal: u16::MAX,
        };
        let metadata = ResourceDemand {
            persistent_bytes: 123,
            retained_nodes: 5,
            ..ResourceDemand::default()
        };
        for _ in 0..2 {
            set_resident_metadata_demand(&mut plan, metadata_owner.clone(), metadata).unwrap();
            assert_eq!(plan.peak, checked_demand_add(base, metadata).unwrap());
        }
        finalize_resident_current_footprints(
            &mut plan,
            &BTreeMap::from([(owner.clone(), footprint)]),
        )
        .unwrap();
        assert_eq!(plan.peak, checked_demand_add(base, metadata).unwrap());
        let grown = mech_core::CurrentMemoryFootprint {
            payload_bytes: 19,
            retained_nodes: 4,
            ..footprint
        };
        finalize_resident_current_footprints(&mut plan, &BTreeMap::from([(owner, grown)])).unwrap();
        assert_eq!(plan.peak.persistent_bytes, base.persistent_bytes + 10 + 123);
        assert_eq!(plan.peak.retained_nodes, base.retained_nodes + 1 + 5);
        let refined = plan.peak;
        set_resident_metadata_demand(&mut plan, metadata_owner.clone(), metadata).unwrap();
        assert_eq!(plan.peak, refined);
        set_resident_metadata_demand(&mut plan, metadata_owner, ResourceDemand::default()).unwrap();
        assert_eq!(plan.peak.persistent_bytes, base.persistent_bytes + 10);
        assert_eq!(plan.peak.retained_nodes, base.retained_nodes + 1);
    }

    #[test]
    fn metadata_nodes_are_admitted_at_the_exact_limit() {
        let owner = MemoryObjectOwner::NodeScratch {
            node: mech_core::NodeId::new(7),
            ordinal: u16::MAX,
        };
        let metadata = ResourceDemand {
            persistent_bytes: 123,
            retained_nodes: 5,
            ..ResourceDemand::default()
        };
        for limit in [None, Some(5), Some(4)] {
            let mut plan = plan_resident_arenas(&[]).unwrap().plan;
            plan.budget_limits.max_retained_nodes = limit;
            set_resident_metadata_demand(&mut plan, owner.clone(), metadata).unwrap();
            assert_eq!(plan.peak, metadata);
            assert_eq!(plan.budget_violations.is_empty(), limit != Some(4));
            finalize_resident_current_footprints(&mut plan, &BTreeMap::new()).unwrap();
            assert_eq!(plan.peak, metadata);
            assert_eq!(plan.budget_violations.is_empty(), limit != Some(4));
        }
    }
}
