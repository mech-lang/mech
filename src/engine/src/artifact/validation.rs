#[path = "ieee_validation.rs"]
pub(super) mod ieee;

use std::collections::{BTreeMap, BTreeSet};

use mech_core::{
    AccessMode, AliasPolicy, ApplicationRequirement, CellSlotId, ConstantId, DeliveryMode,
    ExternalInteraction, NodeId, OperationContractError, OperationContractId, OutputConstruction,
    PortDirection, ResolvedOperationContract, ResourceDelivery, ResourceIntent, SchemaId,
    validate_contract_schemas, validate_signal_bindings,
};

use super::{
    ArtifactBuildError, ArtifactSource, BindingDeclaration, InitializerReference,
    OperationReference, ProducerReference, ProgramArtifactDraft, SlotRole,
};

pub(super) fn validate(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    super::control::validate_control_counts(draft)?;
    validate_dense_identities(draft)?;
    validate_contract_table(draft)?;
    validate_interfaces(draft)?;
    validate_slots(draft)?;
    validate_nodes_and_bindings(draft)?;
    validate_outputs_and_constraints(draft)?;
    validate_compute_regions(draft)?;
    validate_constants(draft)?;
    validate_combinational_graph(draft)
}

fn validate_contract_table(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    draft.contracts.validate_canonical_order()?;
    for contract in draft.contracts.iter() {
        validate_contract_schemas(contract, &draft.schemas)?;
    }
    Ok(())
}

fn canonical_name(value: &str) -> bool {
    !value.is_empty()
        && value.trim() == value
        && value != "."
        && value != ".."
        && !value.contains(['\0', '/', '\\'])
}

pub(super) fn validate_operation(operation: &OperationReference) -> Result<(), ArtifactBuildError> {
    // An old operation ID can never be rebound to a differently named
    // factory. Require recompilation instead of providing a source alias.
    if operation.module_path.as_ref() == ["set"] {
        let replacement = match operation.operation_name.as_str() {
            "not_equals" => Some("set/not-equals"),
            "proper_subset" => Some("set/proper-subset"),
            _ => None,
        };
        if let Some(replacement) = replacement {
            return Err(ArtifactBuildError::StaleOperationIdentity {
                operation: operation.clone(),
                stale_id: mech_core::hash_str(&operation.canonical_name()),
                replacement,
            });
        }
    }
    if operation.module_path.is_empty()
        || !canonical_name(&operation.operation_name)
        || operation
            .module_path
            .iter()
            .any(|segment| !canonical_name(segment))
    {
        return Err(ArtifactBuildError::InvalidOperationReference {
            operation: operation.clone(),
        });
    }
    Ok(())
}

/// The power's last port is the fixed exponent that determined the
/// output kind. It must remain a constant in every kind of control block.
/// The actual exponent edge is compared with it at the point of use.
pub(super) fn validate_call<T>(
    draft: &ProgramArtifactDraft,
    node: NodeId,
    operation: &OperationReference,
    inputs: &[T],
    constant: impl FnOnce(&T) -> Option<ConstantId>,
) -> Result<(), ArtifactBuildError> {
    validate_operation(operation)?;
    if operation.module_path.as_ref() == ["core"]
        && operation.operation_name == "quantity-power"
        && !(inputs.len() == 3
            && matches!(
                constant(&inputs[2])
                    .and_then(|id| draft.constants.get(id))
                    .map(|v| v.data()),
                Some(mech_core::ValueData::I32(_))
            ))
    {
        return Err(ArtifactBuildError::InvalidControl {
            node,
            reason: "integer power requires a fixed i32 witness",
        });
    }
    Ok(())
}

fn expect_dense(
    identity: &'static str,
    expected: usize,
    found: u32,
) -> Result<(), ArtifactBuildError> {
    let expected = u32::try_from(expected).unwrap_or(u32::MAX);
    if found != expected {
        return Err(ArtifactBuildError::NonCanonicalIdentity {
            identity,
            expected,
            found,
        });
    }
    Ok(())
}

fn validate_dense_identities(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    for (index, input) in draft.inputs.iter().enumerate() {
        expect_dense("InputId", index, input.input.get())?;
    }
    for (index, slot) in draft.slots.iter().enumerate() {
        expect_dense("CellSlotId", index, slot.slot.get())?;
    }
    for (index, node) in draft.nodes.iter().enumerate() {
        expect_dense("NodeId", index, node.node.get())?;
    }
    for (index, binding) in draft.bindings.iter().enumerate() {
        expect_dense("BindingId", index, binding.id().get())?;
    }
    for (index, output) in draft.outputs.iter().enumerate() {
        expect_dense("OutputId", index, output.output.get())?;
    }
    for (index, constraint) in draft.constraints.iter().enumerate() {
        expect_dense("IntegrityConstraintId", index, constraint.constraint.get())?;
    }
    for (index, region) in draft.compute_regions.iter().enumerate() {
        expect_dense("ComputeRegionId", index, region.id.get())?;
    }
    Ok(())
}

fn validate_compute_regions(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    let mut names = BTreeSet::new();
    let mut assigned_nodes = BTreeSet::new();
    for region in &draft.compute_regions {
        if !canonical_name(&region.name) {
            return Err(ArtifactBuildError::InvalidComputeRegionName { region: region.id });
        }
        if !names.insert(region.name.as_ref()) {
            return Err(ArtifactBuildError::DuplicateComputeRegionName {
                name: region.name.clone(),
            });
        }
        if region.nodes.is_empty() {
            return Err(ArtifactBuildError::EmptyComputeRegion { region: region.id });
        }
        let mut previous = None;
        for node in &region.nodes {
            require_node(draft, *node)?;
            if previous.is_some_and(|previous| previous >= *node) {
                return Err(ArtifactBuildError::NonCanonicalComputeRegionNodes {
                    region: region.id,
                });
            }
            if !assigned_nodes.insert(*node) {
                return Err(ArtifactBuildError::DuplicateComputeRegionNode { node: *node });
            }
            previous = Some(*node);
        }
    }
    Ok(())
}

fn require_schema(
    draft: &ProgramArtifactDraft,
    schema: SchemaId,
) -> Result<(), ArtifactBuildError> {
    if draft.schemas.get(schema).is_none() {
        return Err(ArtifactBuildError::UnknownSchema { schema });
    }
    Ok(())
}

fn require_constant(
    draft: &ProgramArtifactDraft,
    constant: ConstantId,
) -> Result<(), ArtifactBuildError> {
    if draft.constants.get(constant).is_none() {
        return Err(ArtifactBuildError::UnknownConstant { constant });
    }
    Ok(())
}

fn require_slot(
    draft: &ProgramArtifactDraft,
    slot: CellSlotId,
) -> Result<&super::SlotDeclaration, ArtifactBuildError> {
    draft
        .slots
        .get(slot.get() as usize)
        .filter(|declaration| declaration.slot == slot)
        .ok_or(ArtifactBuildError::UnknownSlot { slot })
}

fn require_node(
    draft: &ProgramArtifactDraft,
    node: NodeId,
) -> Result<&super::NodeDeclaration, ArtifactBuildError> {
    draft
        .nodes
        .get(node.get() as usize)
        .filter(|declaration| declaration.node == node)
        .ok_or(ArtifactBuildError::UnknownNode { node })
}

fn require_contract(
    draft: &ProgramArtifactDraft,
    contract: OperationContractId,
) -> Result<&ResolvedOperationContract, ArtifactBuildError> {
    draft
        .contracts
        .get(contract)
        .ok_or(ArtifactBuildError::UnknownOperationContract { contract })
}

fn contract_input_schema(contract: &ResolvedOperationContract, ordinal: usize) -> Option<SchemaId> {
    match contract {
        ResolvedOperationContract::Declared(contract) => {
            contract.inputs.get(ordinal).map(|port| port.schema)
        }
        _ => None,
    }
}

fn contract_output_schema(
    contract: &ResolvedOperationContract,
    ordinal: usize,
) -> Option<SchemaId> {
    match contract {
        ResolvedOperationContract::Declared(contract) => {
            contract.outputs.get(ordinal).map(|port| port.schema)
        }
        _ => None,
    }
}

fn contract_port_counts(contract: &ResolvedOperationContract) -> (usize, usize) {
    match contract {
        ResolvedOperationContract::Declared(contract) => {
            (contract.inputs.len(), contract.outputs.len())
        }
        _ => (0, 0),
    }
}

fn validate_interfaces(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    let mut input_names = BTreeSet::new();
    for input in &draft.inputs {
        require_schema(draft, input.schema)?;
        if !canonical_name(&input.name) {
            return Err(ArtifactBuildError::InvalidInterfaceName {
                interface: "input",
                name: input.name.clone(),
            });
        }
        if !input_names.insert(input.name.clone()) {
            return Err(ArtifactBuildError::DuplicateInterfaceName {
                interface: "input",
                name: input.name.clone(),
            });
        }
    }
    let mut output_names = BTreeSet::new();
    let mut interactive_symbols = BTreeSet::new();
    for output in &draft.outputs {
        require_schema(draft, output.schema)?;
        if !canonical_name(&output.name) {
            return Err(ArtifactBuildError::InvalidInterfaceName {
                interface: "output",
                name: output.name.clone(),
            });
        }
        if !output_names.insert(output.name.clone()) {
            return Err(ArtifactBuildError::DuplicateInterfaceName {
                interface: "output",
                name: output.name.clone(),
            });
        }
        if let Some(binding) = &output.interactive_binding {
            if binding.output != output.output || binding.storage != output.source {
                return Err(ArtifactBuildError::InvalidInteractiveBinding {
                    name: binding.lexical_name.clone(),
                });
            }
            validate_source(draft, binding.artifact_source)?;
            let storage = require_slot(draft, binding.storage)?;
            let source_matches = match storage.producer {
                ProducerReference::Output { source, .. } => source == binding.artifact_source,
                _ => binding.artifact_source == ArtifactSource::Slot(binding.storage),
            };
            if !source_matches {
                return Err(ArtifactBuildError::InvalidInteractiveBinding {
                    name: binding.lexical_name.clone(),
                });
            }
            if !interactive_symbols.insert(binding.lexical_name.clone()) {
                return Err(ArtifactBuildError::DuplicateInterfaceName {
                    interface: "interactive output",
                    name: binding.lexical_name.clone(),
                });
            }
        }
    }
    Ok(())
}

fn validate_slots(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    let mut producers = BTreeSet::new();
    for slot in &draft.slots {
        require_schema(draft, slot.schema)?;
        if !producers.insert(producer_key(slot.producer)) {
            return Err(ArtifactBuildError::DuplicateProducer {
                producer: slot.producer,
            });
        }
        match (slot.role, slot.producer, slot.initializer) {
            (SlotRole::Input, ProducerReference::Input(_), None)
            | (SlotRole::State, ProducerReference::NodeOutput { .. }, None)
            | (SlotRole::State, ProducerReference::NodeOutput { .. }, Some(_))
            | (SlotRole::Derived, ProducerReference::NodeOutput { .. }, None)
            | (SlotRole::Output, ProducerReference::Output { .. }, None)
            | (
                SlotRole::Output,
                ProducerReference::Output { .. },
                Some(InitializerReference::Constant(_)),
            ) => {}
            _ => return Err(ArtifactBuildError::InvalidSlotRole { slot: slot.slot }),
        }
        if let Some(InitializerReference::Activation(source)) = slot.initializer {
            let source = draft
                .slots
                .get(source.get() as usize)
                .filter(|source_slot| source_slot.slot == source)
                .ok_or(ArtifactBuildError::UnknownSlot { slot: source })?;
            if source.schema != slot.schema
                || !matches!(source.role, SlotRole::Input | SlotRole::Derived)
            {
                return Err(ArtifactBuildError::InvalidSlotRole { slot: slot.slot });
            }
        }
        if let Some(InitializerReference::Constant(constant)) = slot.initializer {
            require_constant(draft, constant)?;
            let value = draft
                .constants
                .get(constant)
                .expect("require_constant accepted the initializer");
            let schema_key = draft
                .schemas
                .entry(slot.schema)
                .expect("require_schema accepted the state slot schema")
                .key();
            if value.schema() != slot.schema || value.schema_key() != schema_key {
                return Err(ArtifactBuildError::InitializerSchemaMismatch {
                    slot: slot.slot,
                    constant,
                });
            }
        }
        match slot.producer {
            ProducerReference::Input(input) => {
                let Some(declaration) = draft.inputs.get(input.get() as usize) else {
                    return Err(ArtifactBuildError::UnknownInput { input });
                };
                if declaration.input != input
                    || declaration.slot != slot.slot
                    || declaration.schema != slot.schema
                {
                    return Err(ArtifactBuildError::ProducerBindingMismatch { slot: slot.slot });
                }
            }
            ProducerReference::NodeOutput { node, .. } => {
                require_node(draft, node)?;
            }
            ProducerReference::Output { output, source } => {
                let Some(declaration) = draft.outputs.get(output.get() as usize) else {
                    return Err(ArtifactBuildError::InvalidSlotRole { slot: slot.slot });
                };
                if declaration.output != output || declaration.source != slot.slot {
                    return Err(ArtifactBuildError::ProducerBindingMismatch { slot: slot.slot });
                }
                validate_source(draft, source)?;
                if source == ArtifactSource::Slot(slot.slot)
                    || source_schema(draft, source)? != slot.schema
                {
                    return Err(ArtifactBuildError::ProducerBindingMismatch { slot: slot.slot });
                }
            }
        }
    }
    for input in &draft.inputs {
        let slot = require_slot(draft, input.slot)?;
        if slot.role != SlotRole::Input
            || slot.schema != input.schema
            || slot.producer != ProducerReference::Input(input.input)
        {
            return Err(ArtifactBuildError::InterfaceSlotMismatch {
                interface: "input",
                slot: input.slot,
            });
        }
    }
    Ok(())
}

fn producer_key(producer: ProducerReference) -> (u8, u32, u16) {
    match producer {
        ProducerReference::Input(input) => (0, input.get(), 0),
        ProducerReference::NodeOutput {
            node,
            output_ordinal,
        } => (1, node.get(), output_ordinal),
        ProducerReference::Output { output, .. } => (2, output.get(), 0),
    }
}

fn checked_range(
    range: &core::ops::Range<u32>,
    len: usize,
    node: NodeId,
) -> Result<core::ops::Range<usize>, ArtifactBuildError> {
    let start = range.start as usize;
    let end = range.end as usize;
    if start > end || end > len {
        return Err(ArtifactBuildError::BindingRangeMismatch { node });
    }
    Ok(start..end)
}

fn validate_nodes_and_bindings(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    let mut cursor = 0usize;
    let mut bound_producers = BTreeSet::new();
    let mut state_writers = BTreeMap::<CellSlotId, Vec<(NodeId, u16)>>::new();
    for node in &draft.nodes {
        let inputs = checked_range(&node.input_bindings, draft.bindings.len(), node.node)?;
        let outputs = checked_range(&node.output_bindings, draft.bindings.len(), node.node)?;
        if inputs.start != cursor || inputs.end != outputs.start {
            return Err(ArtifactBuildError::BindingRangeMismatch { node: node.node });
        }
        cursor = outputs.end;

        let (input_schemas, output_schemas, operation_contract) = match &node.body {
            super::ExecutableNodeBody::Operation(operation) => {
                validate_call(
                    draft,
                    node.node,
                    &operation.operation,
                    &draft.bindings[inputs.clone()],
                    |input| match input {
                        BindingDeclaration::Input {
                            source: ArtifactSource::Constant(id),
                            ..
                        } => Some(*id),
                        _ => None,
                    },
                )?;
                let contract = require_contract(draft, operation.contract)?;
                validate_node_requirement(draft, node.node, operation, contract)?;
                validate_signal_bindings(contract)?;
                let (expected_inputs, expected_outputs) = contract_port_counts(contract);
                for (direction, expected, actual) in [
                    (PortDirection::Input, expected_inputs, inputs.len()),
                    (PortDirection::Output, expected_outputs, outputs.len()),
                ] {
                    if expected != actual {
                        return Err(OperationContractError::PortCountMismatch {
                            direction,
                            expected: expected as u64,
                            actual: actual as u64,
                        }
                        .into());
                    }
                }
                (
                    (0..expected_inputs)
                        .map(|ordinal| contract_input_schema(contract, ordinal).unwrap())
                        .collect::<Vec<_>>(),
                    (0..expected_outputs)
                        .map(|ordinal| contract_output_schema(contract, ordinal).unwrap())
                        .collect::<Vec<_>>(),
                    Some(operation.contract),
                )
            }
            super::ExecutableNodeBody::Match(_)
            | super::ExecutableNodeBody::Trigger(_)
            | super::ExecutableNodeBody::Activation(_)
            | super::ExecutableNodeBody::Comprehension(_)
            | super::ExecutableNodeBody::Fsm(_)
            | super::ExecutableNodeBody::Iteration(_) => {
                let input_schemas = draft.bindings[inputs.clone()]
                    .iter()
                    .map(|binding| match binding {
                        BindingDeclaration::Input { source, .. } => source_schema(draft, *source),
                        _ => Err(ArtifactBuildError::BindingDirectionMismatch {
                            binding: binding.id(),
                        }),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let [BindingDeclaration::Output { target, .. }] = &draft.bindings[outputs.clone()]
                else {
                    return Err(ArtifactBuildError::InvalidControl {
                        node: node.node,
                        reason: "control requires exactly one output",
                    });
                };
                let output = require_slot(draft, *target)?;
                if output.role != SlotRole::Derived {
                    if let super::ExecutableNodeBody::Activation(control) = &node.body {
                        if output.role == SlotRole::State
                            && activation_trigger_states(draft, node, control.scrutinee)?
                                .contains(target)
                        {
                            return Err(ArtifactBuildError::InvalidControl {
                                node: node.node,
                                reason: "activation cannot write its own trigger state",
                            });
                        }
                    }
                    return Err(ArtifactBuildError::InvalidControl {
                        node: node.node,
                        reason: "control output must be an owned derived slot",
                    });
                }
                match &node.body {
                    super::ExecutableNodeBody::Match(control) => super::control::validate_match(
                        draft,
                        node.node,
                        control,
                        &input_schemas,
                        output.schema,
                    )?,
                    super::ExecutableNodeBody::Trigger(tree) => {
                        validate_trigger(draft, node.node, tree, &input_schemas, output.schema)?
                    }
                    super::ExecutableNodeBody::Activation(control) => {
                        if control.scrutinee != 0 || control.partial {
                            return Err(ArtifactBuildError::InvalidControl {
                                node: node.node,
                                reason: "activation requires input zero as an exhaustive trigger",
                            });
                        }
                        super::control::validate_activation(
                            draft,
                            node.node,
                            control,
                            &input_schemas,
                            output.schema,
                        )?
                    }
                    super::ExecutableNodeBody::Comprehension(control) => {
                        super::comprehension::validate_comprehension(
                            draft,
                            node.node,
                            control,
                            &input_schemas,
                            output.schema,
                        )?
                    }
                    super::ExecutableNodeBody::Iteration(control) => {
                        // A repeated invocation owns immutable capture snapshots;
                        // it cannot capture a mutable graph state cell directly.
                        for capture in &control.captures {
                            let binding = draft.bindings[inputs.clone()]
                                .get(capture.input as usize)
                                .ok_or(ArtifactBuildError::InvalidControl {
                                    node: node.node,
                                    reason: "unknown iteration capture",
                                })?;
                            if let BindingDeclaration::Input {
                                source: ArtifactSource::Slot(slot),
                                ..
                            } = binding
                            {
                                if require_slot(draft, *slot)?.role == SlotRole::State {
                                    return Err(ArtifactBuildError::InvalidControl {
                                        node: node.node,
                                        reason: "iteration cannot directly capture mutable state",
                                    });
                                }
                            }
                        }
                        super::iteration::validate_iteration(
                            draft,
                            node.node,
                            control,
                            &input_schemas,
                            output.schema,
                        )?;
                    }
                    super::ExecutableNodeBody::Fsm(control) => {
                        super::fsm::validate_fsm(node.node, control, &input_schemas)?
                    }
                    _ => unreachable!(),
                }
                (input_schemas, vec![output.schema], None)
            }
        };

        for (ordinal, binding) in draft.bindings[inputs.clone()].iter().enumerate() {
            validate_binding_identity(binding, node.node, ordinal)?;
            let BindingDeclaration::Input { source, .. } = binding else {
                return Err(ArtifactBuildError::BindingDirectionMismatch {
                    binding: binding.id(),
                });
            };
            validate_source(draft, *source)?;
            let expected = input_schemas[ordinal];
            let actual = source_schema(draft, *source)?;
            if actual != expected {
                return Err(ArtifactBuildError::ContractInputSchemaMismatch {
                    contract: operation_contract.expect("control schema was validated"),
                    port: ordinal as u16,
                    expected,
                    actual,
                });
            }
        }
        for (ordinal, binding) in draft.bindings[outputs.clone()].iter().enumerate() {
            validate_binding_identity(binding, node.node, ordinal)?;
            let BindingDeclaration::Output { target, .. } = binding else {
                return Err(ArtifactBuildError::BindingDirectionMismatch {
                    binding: binding.id(),
                });
            };
            let slot = require_slot(draft, *target)?;
            let expected = output_schemas[ordinal];
            if slot.schema != expected {
                return Err(ArtifactBuildError::ContractOutputSchemaMismatch {
                    contract: operation_contract.expect("control schema was validated"),
                    port: ordinal as u16,
                    expected,
                    actual: slot.schema,
                });
            }
            let writer = ProducerReference::NodeOutput {
                node: node.node,
                output_ordinal: ordinal as u16,
            };
            if slot.role == SlotRole::State {
                state_writers
                    .entry(*target)
                    .or_default()
                    .push((node.node, ordinal as u16));
            } else {
                if slot.producer != writer {
                    return Err(ArtifactBuildError::ProducerBindingMismatch { slot: *target });
                }
                if !bound_producers.insert(producer_key(slot.producer)) {
                    return Err(ArtifactBuildError::ProducerBindingMismatch { slot: *target });
                }
            }
        }
    }
    if cursor != draft.bindings.len() {
        let node = draft
            .nodes
            .last()
            .map(|node| node.node)
            .unwrap_or(NodeId(0));
        return Err(ArtifactBuildError::BindingRangeMismatch { node });
    }
    validate_trigger_consumers(draft)?;
    validate_activation_trigger_writes(draft, &state_writers)?;
    for slot in &draft.slots {
        if slot.role == SlotRole::State {
            let writers = state_writers
                .get(&slot.slot)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            validate_state_writer_chain(draft, slot.slot, writers)?;
            bound_producers.insert(producer_key(slot.producer));
        }
        if matches!(slot.producer, ProducerReference::NodeOutput { .. })
            && !bound_producers.contains(&producer_key(slot.producer))
        {
            return Err(ArtifactBuildError::MissingProducerBinding {
                slot: slot.slot,
                producer: slot.producer,
            });
        }
    }
    Ok(())
}

fn source_activation_dependency(
    draft: &ProgramArtifactDraft,
    source: ArtifactSource,
    activations: &BTreeSet<NodeId>,
) -> Result<Option<NodeId>, ArtifactBuildError> {
    let mut pending = vec![source];
    let mut visited_slots = BTreeSet::new();
    let mut visited_nodes = BTreeSet::new();
    while let Some(source) = pending.pop() {
        let ArtifactSource::Slot(slot_id) = source else {
            continue;
        };
        if !visited_slots.insert(slot_id) {
            continue;
        }
        let slot = require_slot(draft, slot_id)?;
        if slot.role == SlotRole::State {
            continue;
        }
        let node = match slot.producer {
            ProducerReference::Output { source, .. } => {
                pending.push(source);
                continue;
            }
            ProducerReference::NodeOutput { node, .. } => node,
            ProducerReference::Input(_) => continue,
        };
        if activations.contains(&node) {
            return Ok(Some(node));
        }
        if !visited_nodes.insert(node) {
            continue;
        }
        let declaration = require_node(draft, node)?;
        let inputs = checked_range(
            &declaration.input_bindings,
            draft.bindings.len(),
            declaration.node,
        )?;
        pending.extend(draft.bindings[inputs].iter().filter_map(|binding| {
            let BindingDeclaration::Input { source, .. } = binding else {
                return None;
            };
            Some(*source)
        }));
    }
    Ok(None)
}

fn source_state_dependencies(
    draft: &ProgramArtifactDraft,
    source: ArtifactSource,
) -> Result<BTreeSet<CellSlotId>, ArtifactBuildError> {
    let mut states = BTreeSet::new();
    let mut pending = vec![source];
    let mut visited_slots = BTreeSet::new();
    let mut visited_nodes = BTreeSet::new();
    while let Some(source) = pending.pop() {
        let ArtifactSource::Slot(slot_id) = source else {
            continue;
        };
        if !visited_slots.insert(slot_id) {
            continue;
        }
        let slot = require_slot(draft, slot_id)?;
        if slot.role == SlotRole::State {
            states.insert(slot_id);
            continue;
        }
        let node = match slot.producer {
            ProducerReference::Output { source, .. } => {
                pending.push(source);
                continue;
            }
            ProducerReference::NodeOutput { node, .. } => node,
            ProducerReference::Input(_) => continue,
        };
        if !visited_nodes.insert(node) {
            continue;
        }
        let declaration = require_node(draft, node)?;
        let inputs = checked_range(
            &declaration.input_bindings,
            draft.bindings.len(),
            declaration.node,
        )?;
        pending.extend(draft.bindings[inputs].iter().filter_map(|binding| {
            let BindingDeclaration::Input { source, .. } = binding else {
                return None;
            };
            Some(*source)
        }));
    }
    Ok(states)
}

// A reduction has no ordinary value on an incomplete turn. Its only
// legal consumers are the activation regions protected by its fire bit.
// Check after binding validation so ranges and slot identities are trusted.
fn validate_trigger_consumers(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    use super::ExecutableNodeBody;
    let mut triggers = BTreeMap::new();
    for node in &draft.nodes {
        if matches!(node.body, ExecutableNodeBody::Trigger(_))
            && let BindingDeclaration::Output { target, .. } =
                draft.bindings[node.output_bindings.start as usize]
        {
            triggers.insert(target, (node.node, false));
        }
    }
    if triggers.is_empty() {
        return Ok(());
    }
    let invalid = |node| ArtifactBuildError::InvalidControl {
        node,
        reason: "a trigger payload is only defined at its activation scrutinee",
    };
    for binding in &draft.bindings {
        if let BindingDeclaration::Input {
            source: ArtifactSource::Slot(id),
            node,
            port_ordinal,
            ..
        } = binding
            && let Some((owner, used)) = triggers.get_mut(id)
        {
            let consumer = require_node(draft, *node)?;
            if !matches!(&consumer.body,ExecutableNodeBody::Activation(control) if *port_ordinal == control.scrutinee)
            {
                return Err(invalid(*owner));
            }
            *used = true;
        }
    }
    for slot in &draft.slots {
        let source = match (slot.producer, slot.initializer) {
            (
                ProducerReference::Output {
                    source: ArtifactSource::Slot(id),
                    ..
                },
                _,
            )
            | (_, Some(InitializerReference::Activation(id))) => id,
            _ => continue,
        };
        if let Some((owner, _)) = triggers.get(&source) {
            return Err(invalid(*owner));
        }
    }
    for out in &draft.outputs {
        if let Some((owner, _)) = triggers.get(&out.source) {
            return Err(invalid(*owner));
        }
    }
    for (owner, used) in triggers.into_values() {
        if !used {
            return Err(invalid(owner));
        }
    }
    Ok(())
}

fn validate_activation_trigger_writes(
    draft: &ProgramArtifactDraft,
    state_writers: &BTreeMap<CellSlotId, Vec<(NodeId, u16)>>,
) -> Result<(), ArtifactBuildError> {
    let mut activations_by_trigger = BTreeMap::<CellSlotId, BTreeSet<NodeId>>::new();
    for activation in &draft.nodes {
        let super::ExecutableNodeBody::Activation(control) = &activation.body else {
            continue;
        };
        for trigger in activation_trigger_states(draft, activation, control.scrutinee)? {
            activations_by_trigger
                .entry(trigger)
                .or_default()
                .insert(activation.node);
        }
    }
    for (trigger, activations) in activations_by_trigger {
        for (writer, _) in state_writers.get(&trigger).into_iter().flatten() {
            if activations.contains(writer) {
                return Err(ArtifactBuildError::InvalidControl {
                    node: *writer,
                    reason: "activation cannot write its own trigger state",
                });
            }
            let declaration = require_node(draft, *writer)?;
            let writer_inputs = checked_range(
                &declaration.input_bindings,
                draft.bindings.len(),
                declaration.node,
            )?;
            for binding in &draft.bindings[writer_inputs] {
                let BindingDeclaration::Input { source, .. } = binding else {
                    continue;
                };
                if let Some(activation) =
                    source_activation_dependency(draft, *source, &activations)?
                {
                    return Err(ArtifactBuildError::InvalidControl {
                        node: activation,
                        reason: "activation cannot write its own trigger state",
                    });
                }
            }
        }
    }
    Ok(())
}

fn activation_trigger_states(
    draft: &ProgramArtifactDraft,
    activation: &super::NodeDeclaration,
    scrutinee: u16,
) -> Result<BTreeSet<CellSlotId>, ArtifactBuildError> {
    let inputs = checked_range(
        &activation.input_bindings,
        draft.bindings.len(),
        activation.node,
    )?;
    let Some(BindingDeclaration::Input {
        source: trigger, ..
    }) = draft.bindings.get(inputs.start + usize::from(scrutinee))
    else {
        return Ok(BTreeSet::new());
    };
    source_state_dependencies(draft, *trigger)
}

fn validate_node_requirement(
    draft: &ProgramArtifactDraft,
    node_id: NodeId,
    node: &super::OperationNodeBody,
    contract: &ResolvedOperationContract,
) -> Result<(), ArtifactBuildError> {
    let requirement = match node.requirement {
        Some(id) => Some(draft.requirements.get(id).ok_or(
            ArtifactBuildError::UnknownApplicationRequirement {
                requirement: id.get(),
            },
        )?),
        None => None,
    };
    if node.operation.is_consuming_input()
        || matches!(requirement, Some(ApplicationRequirement::Resource(req)) if req.intent == ResourceIntent::Consume)
    {
        let mismatch =
            || ArtifactBuildError::ApplicationRequirementInteractionMismatch { node: node_id };
        let ResolvedOperationContract::Declared(declared) = contract else {
            return Err(mismatch());
        };
        let [gate] = declared.inputs.as_ref() else {
            return Err(mismatch());
        };
        let [reply] = declared.outputs.as_ref() else {
            return Err(mismatch());
        };
        if !node.operation.is_consuming_input()
            || !matches!(requirement, Some(ApplicationRequirement::Resource(req))
                if req.intent == ResourceIntent::Consume
                    && req.operation == "consume" && req.delivery == ResourceDelivery::Snapshot)
            || !matches!(
                draft.schemas.get(gate.schema).map(|s| s.body()),
                Some(mech_core::SchemaBody::Bool)
            )
        {
            return Err(mismatch());
        }
        let expected = mech_core::OperationContractDeclaration::consuming_resource();
        let input = expected.inputs.resolve(1).map_err(|_| mismatch())?;
        let out = &expected.outputs[0];
        if declared.interaction != expected.interaction
            || gate.access != input[0].access
            || gate.delivery != input[0].delivery
            || reply.access != out.access
            || reply.delivery != out.delivery
            || reply.construction != out.construction
            || reply.alias != out.alias
            || reply.change_detection != out.change_detection
        {
            return Err(mismatch());
        }
        return Ok(());
    }
    let ResolvedOperationContract::Declared(contract) = contract else {
        // Host calls remain valid generic artifact data until their explicit
        // resident contract is declared. Resident external admission rejects them.
        return Ok(());
    };
    // The protocol is part of the operation identity. Substituting a
    // different resource requirement must not turn a send into a store.
    if let Some((intent, guarded)) = node.operation.resource_write()
        && (!matches!(requirement, Some(ApplicationRequirement::Resource(request)) if request.intent == intent)
            || contract.inputs.len() != 1 + usize::from(guarded))
    {
        return Err(
            ArtifactBuildError::ApplicationRequirementInteractionMismatch { node: node_id },
        );
    }
    if node.operation.is_guarded_write()
        && !(matches!(&contract.interaction, ExternalInteraction::Effect(_))
            && matches!(&*contract.inputs, [_, guard]
                if guard.access == mech_core::AccessMode::Read
                    && guard.delivery == mech_core::DeliveryMode::Signal
                    && matches!(draft.schemas.get(guard.schema).map(|s|s.body()), Some(mech_core::SchemaBody::Bool))))
    {
        return Err(
            ArtifactBuildError::ApplicationRequirementInteractionMismatch { node: node_id },
        );
    }
    match (&contract.interaction, requirement) {
        (ExternalInteraction::Pure, None) => Ok(()),
        (ExternalInteraction::Pure, Some(_)) => {
            Err(ArtifactBuildError::UnexpectedApplicationRequirement { node: node_id })
        }
        (ExternalInteraction::Observation(_), Some(ApplicationRequirement::Resource(request)))
            if request.intent == ResourceIntent::Read
                && request.delivery == ResourceDelivery::Live =>
        {
            Ok(())
        }
        (ExternalInteraction::Effect(_), Some(ApplicationRequirement::Resource(request)))
            if matches!(
                request.intent,
                ResourceIntent::Assign | ResourceIntent::Send
            ) && request.delivery == ResourceDelivery::Snapshot
                && contract.outputs.is_empty() =>
        {
            Ok(())
        }
        (
            ExternalInteraction::TransactionalExternal(_),
            Some(ApplicationRequirement::Resource(request)),
        ) if matches!(
            request.intent,
            ResourceIntent::Assign | ResourceIntent::Send
        ) && request.delivery == ResourceDelivery::Snapshot =>
        {
            Ok(())
        }
        (
            ExternalInteraction::Observation(_)
            | ExternalInteraction::Effect(_)
            | ExternalInteraction::TransactionalExternal(_),
            None,
        ) => Err(ArtifactBuildError::MissingApplicationRequirement { node: node_id }),
        _ => Err(ArtifactBuildError::ApplicationRequirementInteractionMismatch { node: node_id }),
    }
}

fn validate_state_writer_chain(
    draft: &ProgramArtifactDraft,
    slot_id: CellSlotId,
    writers: &[(NodeId, u16)],
) -> Result<(), ArtifactBuildError> {
    let slot = require_slot(draft, slot_id)?;
    let Some(&(final_node, final_output)) = writers.last() else {
        return Err(ArtifactBuildError::MissingProducerBinding {
            slot: slot_id,
            producer: slot.producer,
        });
    };
    if slot.producer
        != (ProducerReference::NodeOutput {
            node: final_node,
            output_ordinal: final_output,
        })
    {
        return Err(ArtifactBuildError::ProducerBindingMismatch { slot: slot_id });
    }

    enum WriterForm {
        FullWrite,
        ReadModifyWrite,
    }
    let mut form = None;
    for &(node_id, output_ordinal) in writers {
        let node = require_node(draft, node_id)?;
        let super::ExecutableNodeBody::Operation(operation) = &node.body else {
            return Err(ArtifactBuildError::InvalidStateWriterChain {
                slot: slot_id,
                reason: "control blocks cannot write state",
            });
        };
        let ResolvedOperationContract::Declared(contract) =
            require_contract(draft, operation.contract)?
        else {
            return Err(ArtifactBuildError::InvalidStateWriterChain {
                slot: slot_id,
                reason: "state writers require declared operation contracts",
            });
        };
        let output = contract.outputs.get(output_ordinal as usize).ok_or(
            ArtifactBuildError::InvalidStateWriterChain {
                slot: slot_id,
                reason: "state writer output is absent from its contract",
            },
        )?;
        let current = match (&output.construction, output.access, output.alias) {
            (OutputConstruction::FullWrite { .. }, AccessMode::Write, AliasPolicy::NoAlias) => {
                WriterForm::FullWrite
            }
            (
                OutputConstruction::ReadModifyWrite { base_input, .. },
                AccessMode::ReadWrite,
                AliasPolicy::MayAlias { input },
            ) if *base_input == input => {
                let inputs = checked_range(&node.input_bindings, draft.bindings.len(), node.node)?;
                let binding = draft
                    .bindings
                    .get(inputs.start + *base_input as usize)
                    .ok_or(ArtifactBuildError::InvalidStateWriterChain {
                        slot: slot_id,
                        reason: "state writer base input is out of range",
                    })?;
                if !matches!(
                    binding,
                    BindingDeclaration::Input {
                        source: ArtifactSource::Slot(base),
                        ..
                    } if *base == slot_id
                ) {
                    return Err(ArtifactBuildError::InvalidStateWriterChain {
                        slot: slot_id,
                        reason: "read-modify-write base input must resolve to the same state slot",
                    });
                }
                WriterForm::ReadModifyWrite
            }
            _ => {
                return Err(ArtifactBuildError::InvalidStateWriterChain {
                    slot: slot_id,
                    reason: "state writer access, construction, and alias policies disagree",
                });
            }
        };
        match (&form, &current) {
            (None, _) => form = Some(current),
            (Some(WriterForm::FullWrite), WriterForm::FullWrite)
            | (Some(WriterForm::FullWrite), WriterForm::ReadModifyWrite)
            | (Some(WriterForm::ReadModifyWrite), WriterForm::FullWrite) => {
                return Err(ArtifactBuildError::InvalidStateWriterChain {
                    slot: slot_id,
                    reason: "a state slot must use one full writer or an ordered RMW chain",
                });
            }
            (Some(WriterForm::ReadModifyWrite), WriterForm::ReadModifyWrite) => {}
        }
    }
    Ok(())
}

fn validate_binding_identity(
    binding: &BindingDeclaration,
    node: NodeId,
    ordinal: usize,
) -> Result<(), ArtifactBuildError> {
    if binding.node() != node {
        return Err(ArtifactBuildError::BindingNodeMismatch {
            binding: binding.id(),
        });
    }
    let expected =
        u16::try_from(ordinal).map_err(|_| ArtifactBuildError::ArtifactIdentityExhausted {
            identity: "binding port ordinal",
        })?;
    if binding.port_ordinal() != expected {
        return Err(ArtifactBuildError::BindingPortMismatch {
            binding: binding.id(),
            expected,
            found: binding.port_ordinal(),
        });
    }
    Ok(())
}

fn validate_source(
    draft: &ProgramArtifactDraft,
    source: ArtifactSource,
) -> Result<(), ArtifactBuildError> {
    match source {
        ArtifactSource::Constant(constant) => require_constant(draft, constant),
        ArtifactSource::Slot(slot) => require_slot(draft, slot).map(|_| ()),
    }
}

fn source_schema(
    draft: &ProgramArtifactDraft,
    source: ArtifactSource,
) -> Result<SchemaId, ArtifactBuildError> {
    match source {
        ArtifactSource::Constant(constant) => draft
            .constants
            .get(constant)
            .map(|value| value.schema())
            .ok_or(ArtifactBuildError::UnknownConstant { constant }),
        ArtifactSource::Slot(slot) => require_slot(draft, slot).map(|slot| slot.schema),
    }
}

fn validate_outputs_and_constraints(
    draft: &ProgramArtifactDraft,
) -> Result<(), ArtifactBuildError> {
    for output in &draft.outputs {
        let slot = require_slot(draft, output.source)?;
        if slot.schema != output.schema || !matches!(slot.role, SlotRole::State | SlotRole::Output)
        {
            return Err(ArtifactBuildError::InterfaceSlotMismatch {
                interface: "output",
                slot: output.source,
            });
        }
    }
    for constraint in &draft.constraints {
        validate_operation(&constraint.operation)?;
        let contract = require_contract(draft, constraint.contract)?;
        let ResolvedOperationContract::Declared(contract) = contract else {
            return Err(ArtifactBuildError::IntegrityConstraintContractInvalid {
                constraint: constraint.constraint,
            });
        };
        if contract.interaction != ExternalInteraction::Pure
            || !contract.outputs.is_empty()
            || contract.inputs.len() != constraint.inputs.len()
        {
            return Err(ArtifactBuildError::IntegrityConstraintContractInvalid {
                constraint: constraint.constraint,
            });
        }
        for (ordinal, source) in constraint.inputs.iter().enumerate() {
            validate_source(draft, *source)?;
            let port = &contract.inputs[ordinal];
            if port.access != AccessMode::Read
                || port.delivery != DeliveryMode::Signal
                || port.schema != source_schema(draft, *source)?
            {
                return Err(ArtifactBuildError::IntegrityConstraintContractInvalid {
                    constraint: constraint.constraint,
                });
            }
        }
    }
    Ok(())
}

fn validate_constants(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    for raw in 0..draft.constants.len() {
        let constant = ConstantId::new(raw as u32);
        let value = draft.constants.get(constant).expect("dense ConstantStore");
        value.validate_against(&draft.schemas)?;
        if !value.data().has_finite_components() {
            return Err(ArtifactBuildError::NonFiniteConstant { constant });
        }
    }
    Ok(())
}

fn validate_combinational_graph(draft: &ProgramArtifactDraft) -> Result<(), ArtifactBuildError> {
    let mut incoming = vec![0usize; draft.nodes.len()];
    let mut downstream = vec![Vec::<usize>::new(); draft.nodes.len()];
    let mut latest_state_writer = BTreeMap::<CellSlotId, usize>::new();
    for node in &draft.nodes {
        let range = node.input_bindings.start as usize..node.input_bindings.end as usize;
        for binding in &draft.bindings[range] {
            let BindingDeclaration::Input {
                source: ArtifactSource::Slot(slot),
                ..
            } = binding
            else {
                continue;
            };
            let slot = require_slot(draft, *slot)?;
            let from = if slot.role == SlotRole::State {
                latest_state_writer.get(&slot.slot).copied()
            } else {
                match slot.producer {
                    ProducerReference::NodeOutput { node: producer, .. } => {
                        Some(producer.get() as usize)
                    }
                    ProducerReference::Input(_) => None,
                    ProducerReference::Output { .. } => None,
                }
            };
            let Some(from) = from else { continue };
            let to = node.node.get() as usize;
            if !downstream[from].contains(&to) {
                downstream[from].push(to);
                incoming[to] += 1;
            }
        }
        let outputs = node.output_bindings.start as usize..node.output_bindings.end as usize;
        for binding in &draft.bindings[outputs] {
            let BindingDeclaration::Output { target, .. } = binding else {
                continue;
            };
            if require_slot(draft, *target)?.role == SlotRole::State {
                latest_state_writer.insert(*target, node.node.get() as usize);
            }
        }
    }

    let mut ready = incoming
        .iter()
        .enumerate()
        .filter_map(|(node, count)| (*count == 0).then_some(node))
        .collect::<Vec<_>>();
    let mut visited = 0usize;
    let mut unchecked = draft
        .nodes
        .iter()
        .any(ieee::starts_expression)
        .then(|| vec![false; draft.slots.len()]);
    while let Some(node) = ready.pop() {
        visited += 1;
        if let Some(unchecked) = &mut unchecked {
            ieee::visit(draft, &draft.nodes[node], unchecked)?;
        }
        for next in &downstream[node] {
            incoming[*next] -= 1;
            if incoming[*next] == 0 {
                ready.push(*next);
            }
        }
    }
    if visited != draft.nodes.len() {
        return Err(ArtifactBuildError::CombinationalCycle);
    }
    if let Some(unchecked) = &unchecked {
        ieee::validate_boundaries(draft, unchecked)?;
    }
    Ok(())
}

#[cfg(test)]
mod operation_identity_tests {
    use super::*;

    #[test]
    fn stale_set_operations_report_the_old_id_and_require_recompilation() {
        for (old, current) in [
            ("not_equals", "not-equals"),
            ("proper_subset", "proper-subset"),
        ] {
            let operation = |name: &str| OperationReference {
                module_path: Box::new(["set".into()]),
                operation_name: name.into(),
            };
            let old = operation(old);
            let current = operation(current);
            let Err(ArtifactBuildError::StaleOperationIdentity {
                stale_id,
                replacement,
                ..
            }) = validate_operation(&old)
            else {
                panic!("accepted stale {}", old.canonical_name());
            };
            assert_eq!(stale_id, mech_core::hash_str(&old.canonical_name()));
            assert_ne!(stale_id, mech_core::hash_str(&current.canonical_name()));
            assert_eq!(replacement, current.canonical_name());
            validate_operation(&current).unwrap();
        }
    }
}

/// Check the encoded reduction against its actual input and output schemas.
/// Descending from the output also verifies the exact nested enum payloads.
fn validate_trigger(
    draft: &ProgramArtifactDraft,
    node: NodeId,
    tree: &[super::TriggerOp],
    inputs: &[SchemaId],
    output: SchemaId,
) -> Result<(), ArtifactBuildError> {
    use super::TriggerOp::*;
    use mech_core::SchemaBody;
    fn check<'a>(
        draft: &ProgramArtifactDraft,
        tree: &mut std::iter::Rev<std::slice::Iter<'a, super::TriggerOp>>,
        inputs: &mut std::iter::Rev<std::slice::Iter<'_, SchemaId>>,
        body: &SchemaBody,
        depth: usize,
    ) -> Option<Option<&'a str>> {
        if depth > 128 {
            return None;
        }
        match tree.next()? {
            Input { label, producer } => {
                if label.is_empty() || producer.0.is_empty() || producer.1.is_empty() {
                    return None;
                }
                let schema = draft.schemas.get(*inputs.next()?)?;
                (schema.body() == body).then_some(Some(label.as_str()))
            }
            Tick => (*body == SchemaBody::Bool).then_some(Some("tick")),
            op @ (And | Rendezvous(_)) => {
                let SchemaBody::Tuple(fields) = body else {
                    return None;
                };
                let n = if let Rendezvous(n) = op {
                    *n as usize
                } else {
                    2
                };
                if n < 2 || n != fields.len() {
                    return None;
                }
                for field in fields.iter().rev() {
                    check(draft, tree, inputs, field, depth + 1)?;
                }
                Some(None)
            }
            Or => {
                let SchemaBody::Enum { variants, .. } = body else {
                    return None;
                };
                let [a, b, both] = variants.as_ref() else {
                    return None;
                };
                let SchemaBody::Tuple(pair) = both.payload.as_ref()? else {
                    return None;
                };
                if both.name != "both"
                    || pair.len() != 2
                    || &pair[0] != a.payload.as_ref()?
                    || &pair[1] != b.payload.as_ref()?
                {
                    return None;
                }
                let right = check(draft, tree, inputs, &pair[1], depth + 1)?;
                let left = check(draft, tree, inputs, &pair[0], depth + 1)?;
                let (x, y) = match (left, right) {
                    (Some(x), Some(y)) if x != y && x != "both" && y != "both" => (x, y),
                    _ => ("left", "right"),
                };
                (x == a.name && y == b.name).then_some(None)
            }
        }
    }
    let mut ops = tree.iter().rev();
    let mut schemas = inputs.iter().rev();
    if draft
        .schemas
        .get(output)
        .and_then(|schema| check(draft, &mut ops, &mut schemas, schema.body(), 0))
        != Some(None)
        || ops.next().is_some()
        || schemas.next().is_some()
    {
        return Err(ArtifactBuildError::InvalidControl {
            node,
            reason: "invalid trigger reduction, arity, label or payload schema",
        });
    }
    Ok(())
}
