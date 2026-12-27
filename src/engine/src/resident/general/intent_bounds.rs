//! Reconstruct capacity evidence from validated SSA edges at activation.
//! Scratch addresses can be reused and never identify selector versions.
use super::*;
use crate::{ControlValue, ExecutableNodeBody, MatchPattern};
use mech_core::ValueData;

#[derive(Debug, Default, Clone, Copy)]
pub(super) struct IntentBounds {
    pub total: usize,
    pub ordinary: usize,
    pub transactional: usize,
}

impl IntentBounds {
    fn add(&mut self, other: Self) -> Result<(), ResidentActivationError> {
        let checked = |a: usize, b| {
            a.checked_add(b)
                .ok_or(ResidentActivationError::RegionSizeOverflow)
        };
        self.total = checked(self.total, other.total)?;
        self.ordinary = checked(self.ordinary, other.ordinary)?;
        self.transactional = checked(self.transactional, other.transactional)?;
        Ok(())
    }
    fn join(&mut self, other: Self) {
        self.total = self.total.max(other.total);
        self.ordinary = self.ordinary.max(other.ordinary);
        self.transactional = self.transactional.max(other.transactional);
    }
}

enum Guard {
    Disabled,
    Case(CellSlotId, u64),
}

/// Recognize exactly a literal test of one pre-update selector. The generic
/// fallback for richer conditions, captures and other versions is addition.
fn guard(
    artifact: &ProgramArtifact,
    positions: &BTreeMap<NodeId, u32>,
    site: &ActivatedExternalNode,
) -> Option<Guard> {
    site.guard?;
    let input = |node: NodeId, ordinal: u32| {
        let range = &artifact.nodes().get(node.get() as usize)?.input_bindings;
        let i = range.start.checked_add(ordinal)?;
        if i >= range.end {
            return None;
        }
        match artifact.bindings().get(i as usize)? {
            BindingDeclaration::Input { source, .. } => Some(*source),
            _ => None,
        }
    };
    let constant = |c| artifact.constants().get(c).map(|v| v.data());
    let predicate = match input(site.artifact_node, 1)? {
        ArtifactSource::Constant(c) => {
            return matches!(constant(c)?, ValueData::Bool(false)).then_some(Guard::Disabled);
        }
        ArtifactSource::Slot(slot) => &artifact.slots()[slot.get() as usize],
    };
    if predicate.role != SlotRole::Derived {
        return None;
    }
    let ProducerReference::NodeOutput {
        node,
        output_ordinal: 0,
    } = predicate.producer
    else {
        return None;
    };
    let (ExecutableNodeBody::Match(control) | ExecutableNodeBody::Activation(control)) =
        &artifact.nodes()[node.get() as usize].body
    else {
        return None;
    };
    let [yes, no] = control.arms.as_ref() else {
        return None;
    };
    let MatchPattern::Literal(c) = yes.pattern else {
        return None;
    };
    let ValueData::Index(index) = constant(c)? else {
        return None;
    };
    if !control.captures.is_empty() || !matches!(no.pattern, MatchPattern::Wildcard) {
        return None;
    }
    for (arm, expected) in [(yes, true), (no, false)] {
        if arm.guard.is_some() || !arm.body.operations.is_empty() {
            return None;
        }
        let ControlValue::Constant(c) = arm.body.yield_value else {
            return None;
        };
        if !matches!(constant(c)?,ValueData::Bool(b) if *b==expected) {
            return None;
        }
    }
    match input(node, u32::from(control.scrutinee))? {
        ArtifactSource::Constant(c) => {
            matches!(constant(c)?,ValueData::Index(v) if v!=index).then_some(Guard::Disabled)
        }
        ArtifactSource::Slot(slot) => {
            let ProducerReference::NodeOutput { node: writer, .. } =
                artifact.slots()[slot.get() as usize].producer
            else {
                return None;
            };
            if !artifact.callback_selectors.contains_key(&slot)
                || positions.get(&node)? >= positions.get(&writer)?
            {
                return None;
            }
            Some(Guard::Case(slot, *index))
        }
    }
}

pub(super) fn derive(
    artifact: &ProgramArtifact,
    positions: &BTreeMap<NodeId, u32>,
    steps: &[ActivatedTurnStep],
) -> Result<IntentBounds, ResidentActivationError> {
    let mut unconditional = IntentBounds::default();
    let mut groups = BTreeMap::<CellSlotId, BTreeMap<u64, IntentBounds>>::new();
    for step in steps {
        let ActivatedTurnStep::External(site) = step else {
            continue;
        };
        let ordinary = matches!(site.interaction, ExternalInteraction::Effect(_));
        let counter = match guard(artifact, positions, site) {
            Some(Guard::Disabled) => continue,
            Some(Guard::Case(slot, case)) => {
                groups.entry(slot).or_default().entry(case).or_default()
            }
            None => &mut unconditional,
        };
        counter.add(IntentBounds {
            total: 1,
            ordinary: usize::from(ordinary),
            transactional: usize::from(!ordinary),
        })?;
    }
    for alternatives in groups.into_values() {
        let mut worst = IntentBounds::default();
        for case in alternatives.into_values() {
            worst.join(case);
        }
        unconditional.add(worst)?;
    }
    Ok(unconditional)
}
