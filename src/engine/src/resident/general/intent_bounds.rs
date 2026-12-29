//! Reconstruct capacity evidence from validated SSA edges at activation.
//! Scratch addresses can be reused and never identify selector versions.
use super::*;
use crate::{ControlValue, ExecutableNodeBody, MatchPattern};
use mech_core::ValueData;

#[derive(Debug, Clone)]
pub(super) struct IntentBounds {
    pub total: usize,
    pub ordinary: usize,
    pub transactional: usize,
    // Activation-local proof, independent of the host's byte policy. Keep
    // physical step indices, never coalesce ordinals or payload regions.
    sites: Box<[(usize, Guard)]>,
}

#[derive(Debug, Clone, Copy)]
enum Guard {
    Always,
    Disabled,
    Case(CellSlotId, u64),
}

/// Group literal tests of one selector version. The generic fallback for
/// richer conditions, captures and other versions is addition.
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
    let predicate = match input(site.artifact_node, u32::from(!site.consumes))? {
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
            let selector = artifact.slots().get(slot.get() as usize)?;
            let ProducerReference::NodeOutput { node: writer, .. } = selector.producer else {
                return None;
            };
            let read = positions.get(&node)?;
            let written = positions.get(&writer)?;
            match selector.role {
                // State can change during the turn. Only group reads of the
                // same committed callback before its successor is installed.
                SlotRole::State
                    if read < written && artifact.callback_selectors().contains_key(&slot) => {}
                // A materialized argument is immutable after its unique SSA
                // producer. Use the snapshot's own identity, even if two
                // snapshots were taken from the same mutable binding.
                SlotRole::Derived if written < read => {}
                _ => return None,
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
    let sites: Box<[_]> = steps
        .iter()
        .enumerate()
        .filter_map(|(i, step)| {
            let ActivatedTurnStep::External(site) = step else {
                return None;
            };
            Some((i, guard(artifact, positions, site).unwrap_or(Guard::Always)))
        })
        .collect();
    let [total, ordinary, transactional] = measure(&sites, steps, |site| {
        let ordinary = matches!(site.interaction, ExternalInteraction::Effect(_));
        Some([1, usize::from(ordinary), usize::from(!ordinary)])
    })
    .ok_or(ResidentActivationError::RegionSizeOverflow)?;
    Ok(IntentBounds {
        total,
        ordinary,
        transactional,
        sites,
    })
}

// Within a case, all sends can execute. Across disjoint selector cases
// the worst case may differ for each resource (e.g. records and bytes).
fn measure<const N: usize>(
    sites: &[(usize, Guard)],
    steps: &[ActivatedTurnStep],
    mut weight: impl FnMut(&ActivatedExternalNode) -> Option<[usize; N]>,
) -> Option<[usize; N]> {
    let add = |sum: &mut [usize; N], next: [usize; N]| {
        for (a, b) in sum.iter_mut().zip(next) {
            *a = a.checked_add(b)?;
        }
        Some(())
    };
    let mut unconditional = [0; N];
    let mut groups = BTreeMap::<CellSlotId, BTreeMap<u64, [usize; N]>>::new();
    for &(index, guard) in sites {
        let ActivatedTurnStep::External(site) = steps.get(index)? else {
            return None;
        };
        let counter = match guard {
            Guard::Disabled => continue,
            Guard::Case(slot, case) => groups
                .entry(slot)
                .or_default()
                .entry(case)
                .or_insert([0; N]),
            Guard::Always => &mut unconditional,
        };
        add(counter, weight(site)?)?;
    }
    for alternatives in groups.into_values() {
        let mut worst = [0; N];
        for case in alternatives.into_values() {
            for (maximum, cost) in worst.iter_mut().zip(case) {
                *maximum = (*maximum).max(cost);
            }
        }
        add(&mut unconditional, worst)?;
    }
    Some(unconditional)
}

impl ActivatedPlan {
    /// Apply the host's checked payload estimate to the same selector
    /// evidence that established the ordinary outbox record bound.
    pub fn ordinary_byte_bound(
        &self,
        mut estimate: impl FnMut(&ActivatedExternalNode) -> Option<usize>,
    ) -> Option<usize> {
        let [bytes] = measure(&self.intent_bounds.sites, &self.steps, |site| {
            if matches!(site.interaction, ExternalInteraction::Effect(_)) {
                Some([estimate(site)?])
            } else {
                Some([0])
            }
        })?;
        Some(bytes)
    }
}
