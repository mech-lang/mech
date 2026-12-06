//! Retain one canonical owner when every use can borrow its immutable String.
use super::*;
use crate::resident::native_collection_semantics::{
    NativeCollectionPrimitive as Primitive, primitive,
};

pub(super) fn retain(
    artifact: &ProgramArtifact,
    catalog: &FunctionCatalog,
    classes: &[NodeClass],
    mut facts: ActivationFacts,
) -> ActivationFacts {
    if !facts.value_backed_observations {
        return facts;
    }
    let mut slots = artifact
        .slots()
        .iter()
        .filter_map(|declaration| {
            let ProducerReference::NodeOutput { node, .. } = declaration.producer else {
                return None;
            };
            let schema = artifact.schemas().get(declaration.schema)?;
            (classes[node.get() as usize] == NodeClass::Observation
                && declaration.role == SlotRole::Derived
                && schema.body() == &SchemaBody::String
                && schema.dimension_parameters().is_empty())
            .then_some(declaration.slot)
        })
        .collect::<BTreeSet<_>>();
    if slots.is_empty() {
        return facts;
    }
    // Exclude exports, aliases, constraints and any consumer whose factory
    // does not carry the exact maintained borrowing implementation.
    for declaration in artifact.slots() {
        if let ProducerReference::Output {
            source: ArtifactSource::Slot(source),
            ..
        } = declaration.producer
        {
            slots.remove(&source);
        }
    }
    for output in artifact.outputs() {
        slots.remove(&output.source);
    }
    for constraint in artifact.constraints() {
        for input in constraint.inputs.iter() {
            if let ArtifactSource::Slot(slot) = input {
                slots.remove(slot);
            }
        }
    }
    for binding in artifact.bindings() {
        if let BindingDeclaration::Input {
            node,
            source: ArtifactSource::Slot(slot),
            ..
        } = binding
            && slots.contains(slot)
            && (classes[node.get() as usize] != NodeClass::Turn
                || !can_borrow(artifact, catalog, *node))
        {
            slots.remove(slot);
        }
    }
    facts.resident_snapshot_slots.extend(slots);
    facts
}

fn can_borrow(artifact: &ProgramArtifact, catalog: &FunctionCatalog, node: NodeId) -> bool {
    let Some(node) = artifact.nodes()[node.get() as usize].as_operation() else {
        return false;
    };
    let factory =
        catalog.resident_factory(&node.operation.module_path, &node.operation.operation_name);
    match factory.and_then(primitive) {
        Some(
            Primitive::TextLines
            | Primitive::SequenceLength
            | Primitive::JoinedLength
            | Primitive::JoinedFirstPosition,
        ) => true,
        #[cfg(feature = "native-artifact")]
        Some(Primitive::TextJoinLines) => true,
        _ => false,
    }
}
