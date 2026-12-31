//! An IEEE intermediate belongs to a single arithmetic expression. Validate
//! every outgoing use, including fan-out, before accepting a serialized graph.
//! Root slots follow the combinational schedule. Lexical locals are already
//! ordered by dominance and cannot carry unchecked values across a block edge.

use super::*;
use crate::artifact::{
    ComprehensionValue, ControlBlock, ControlOperationBody, ControlValue, ExecutableNodeBody,
    NodeDeclaration,
};
use mech_core::{FloatWidth, SchemaBody, ShapeRule};

fn invalid(node: NodeId) -> ArtifactBuildError {
    ArtifactBuildError::InvalidControl {
        node,
        reason: "IEEE intermediate must pass through core/require-finite before leaving arithmetic",
    }
}

fn binary(op: &OperationReference) -> bool {
    op.module_path.as_ref() == ["core"]
        && matches!(
            op.operation_name.as_str(),
            "ieee-add" | "ieee-sub" | "ieee-mul" | "ieee-div"
        )
}

pub(super) fn starts_expression(node: &NodeDeclaration) -> bool {
    matches!(&node.body, ExecutableNodeBody::Operation(call) if binary(&call.operation))
}

/// Only a pure, correctly typed guard can discharge the obligation. In
/// particular an external call with the same spelling is never a guard.
fn unchecked_result(
    draft: &ProgramArtifactDraft,
    node: NodeId,
    call: Option<(&OperationReference, OperationContractId)>,
    unchecked_input: bool,
) -> Result<bool, ArtifactBuildError> {
    let Some((op, contract)) = call else {
        return if unchecked_input {
            Err(invalid(node))
        } else {
            Ok(false)
        };
    };
    let binary = binary(op);
    if !unchecked_input && !binary {
        return Ok(false);
    }
    let guard = op.module_path.as_ref() == ["core"] && op.operation_name == "require-finite";
    let unary = op.module_path.as_ref() == ["math"]
        && matches!(op.operation_name.as_str(), "exp" | "sqrt" | "neg");
    if !(binary || guard || unary) {
        return Err(invalid(node));
    }
    let Some(ResolvedOperationContract::Declared(contract)) = draft.contracts.get(contract) else {
        return Err(invalid(node));
    };
    let [output] = contract.outputs.as_ref() else {
        return Err(invalid(node));
    };
    let matrix = |id| match draft.schemas.get(id).map(|s| s.body()) {
        Some(SchemaBody::FloatingPoint(FloatWidth::W64)) => Ok(false),
        Some(SchemaBody::Matrix {
            dimensions,
            element,
        }) if dimensions.len() == 2 && **element == SchemaBody::FloatingPoint(FloatWidth::W64) => {
            Ok(true)
        }
        _ => Err(invalid(node)),
    };
    let mut matrix_input = false;
    for input in &contract.inputs {
        if input.access != AccessMode::Read || input.delivery != DeliveryMode::Signal {
            return Err(invalid(node));
        }
        matrix_input |= matrix(input.schema)?;
    }
    let (arity, shape) = if binary {
        (2, ShapeRule::Declared)
    } else {
        (1, ShapeRule::SameAsInput { input: 0 })
    };
    if contract.interaction != ExternalInteraction::Pure
        || contract.inputs.len() != arity
        || output.access != AccessMode::Write
        || output.delivery != DeliveryMode::Signal
        || output.alias != AliasPolicy::NoAlias
        || output.construction != (OutputConstruction::FullWrite { shape })
        || matrix(output.schema)? != matrix_input
        || (guard && contract.inputs[0].schema != output.schema)
    {
        return Err(invalid(node));
    }
    Ok(!guard)
}

pub(super) fn visit(
    draft: &ProgramArtifactDraft,
    node: &NodeDeclaration,
    unchecked: &mut [bool],
) -> Result<(), ArtifactBuildError> {
    let inputs = node.input_bindings.start as usize..node.input_bindings.end as usize;
    let raw = draft.bindings[inputs].iter().any(|binding| matches!(binding,
        BindingDeclaration::Input { source: ArtifactSource::Slot(id), .. } if unchecked[id.get() as usize]
    ));
    let call = match &node.body {
        ExecutableNodeBody::Operation(call) => {
            if call.requirement.is_some() && (raw || binary(&call.operation)) {
                return Err(invalid(node.node));
            }
            Some((&call.operation, call.contract))
        }
        _ => None,
    };
    if unchecked_result(draft, node.node, call, raw)? {
        // Contract arity, binding direction and dense slot IDs were checked
        // before the combinational traversal.
        let BindingDeclaration::Output { target, .. } =
            draft.bindings[node.output_bindings.start as usize]
        else {
            return Err(invalid(node.node));
        };
        if draft.slots[target.get() as usize].role != SlotRole::Derived {
            return Err(invalid(node.node));
        }
        unchecked[target.get() as usize] = true;
    }
    Ok(())
}

pub(super) fn validate_boundaries(
    draft: &ProgramArtifactDraft,
    unchecked: &[bool],
) -> Result<(), ArtifactBuildError> {
    let check = |slot: CellSlotId| {
        let index = slot.get() as usize;
        if unchecked[index]
            && let ProducerReference::NodeOutput { node, .. } = draft.slots[index].producer
        {
            return Err(invalid(node));
        }
        Ok(())
    };
    for slot in &draft.slots {
        if let ProducerReference::Output {
            source: ArtifactSource::Slot(id),
            ..
        } = slot.producer
        {
            check(id)?;
        }
        if let Some(InitializerReference::Activation(id)) = slot.initializer {
            check(id)?;
        }
    }
    for constraint in &draft.constraints {
        for source in &constraint.inputs {
            if let ArtifactSource::Slot(id) = source {
                check(*id)?;
            }
        }
    }
    Ok(())
}

pub(in crate::artifact) fn local(
    draft: &ProgramArtifactDraft,
    node: NodeId,
    body: &ControlOperationBody,
    unchecked_input: bool,
) -> Result<bool, ArtifactBuildError> {
    let call = match body {
        ControlOperationBody::Operation {
            operation,
            contract,
        } => Some((operation, *contract)),
        _ => None,
    };
    unchecked_result(draft, node, call, unchecked_input)
}

pub(in crate::artifact) fn block(
    draft: &ProgramArtifactDraft,
    node: NodeId,
    block: &ControlBlock,
) -> Result<(), ArtifactBuildError> {
    if !block.operations.iter().any(|op| {
        matches!(&op.body, ControlOperationBody::Operation { operation, .. } if binary(operation))
    }) {
        return Ok(());
    }
    let mut unchecked = Vec::with_capacity(block.operations.len());
    let raw = |value: &ControlValue, unchecked: &[bool]| matches!(value, ControlValue::Local { node, .. } if unchecked[*node as usize]);
    for op in &block.operations {
        let input = op.inputs.iter().any(|value| raw(value, &unchecked));
        unchecked.push(local(draft, node, &op.body, input)?);
    }
    if raw(&block.yield_value, &unchecked) {
        return Err(invalid(node));
    }
    Ok(())
}

pub(in crate::artifact) fn raw_local(value: ComprehensionValue, unchecked: &[bool]) -> bool {
    matches!(value, ComprehensionValue::Local(id) if unchecked.get(id as usize) == Some(&true))
}

#[cfg(test)]
#[path = "ieee_validation_tests.rs"]
mod tests;
