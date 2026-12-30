//! Occurrence and payload reduction for graph trigger nodes. Readiness uses
//! the admitted input identities. Projecting a payload never tests its bits.
use super::*;
use crate::TriggerOp;
use mech_core::ValueDataDraft as Data;
use mech_core::snapshot::{EnumDraft, SnapshotValidationContext, ValueDraft};

#[derive(Debug, Clone, Default)]
pub(super) struct Reductions {
    pub(super) outputs: BTreeMap<CellSlotId, usize>,
    pub(super) handlers: BTreeMap<u32, usize>,
    pub(super) leaves: BTreeMap<NodeId, BTreeSet<CellSlotId>>,
    pub(super) retained: usize,
    pub(super) prerequisites: BTreeMap<u32, BTreeSet<CellSlotId>>,
    pub(super) nodes: Vec<u32>,
    decisions: usize,
}

#[derive(Debug, Clone)]
pub struct ActivatedTrigger {
    pub(super) node: NodeId,
    pub(super) output: ResolvedSlot,
    start: usize,
    steps: Box<[Step]>,
}

#[derive(Debug, Clone)]
enum Step {
    Input {
        roots: BTreeSet<CellSlotId>,
        read: ResidentReadLocation,
        slot: ResolvedSlot,
    },
    Tick,
    And(usize, usize),
    Or(usize, usize),
    Rendezvous {
        first: usize,
        children: Box<[usize]>,
    },
}

impl Reductions {
    pub(super) fn add(
        &mut self,
        artifact: &ProgramArtifact,
        node: NodeId,
        tree: &[TriggerOp],
        layout: &LayoutBuild,
        inputs: &BTreeSet<CellSlotId>,
    ) -> Result<ActivatedTrigger, ResidentActivationError> {
        let invalid = || ResidentActivationError::InvalidDependency { node };
        let mut edges = node_inputs(artifact, node)?.into_iter();
        let output = layout.slots[node_output_slot(artifact, node)?.get() as usize].clone();
        let mut stack = Vec::new();
        let mut steps = Vec::with_capacity(tree.len());
        let start = self.decisions;
        for op in tree {
            let step = match op {
                TriggerOp::Input { .. } => {
                    let source = edges.next().ok_or_else(invalid)?;
                    let ArtifactSource::Slot(id) = source else {
                        return Err(invalid());
                    };
                    let mut roots = BTreeSet::new();
                    collect_resident_input_dependencies(
                        artifact,
                        source,
                        inputs,
                        &mut BTreeSet::new(),
                        &mut roots,
                    )?;
                    if roots.is_empty() {
                        return Err(invalid());
                    }
                    self.leaves
                        .entry(node)
                        .or_default()
                        .extend(roots.iter().copied());
                    Step::Input {
                        roots,
                        read: resolve_read(layout, source)?,
                        slot: layout.slots[id.get() as usize].clone(),
                    }
                }
                TriggerOp::Tick => Step::Tick,
                TriggerOp::Or | TriggerOp::And => {
                    let b = stack.pop().ok_or_else(invalid)?;
                    let a = stack.pop().ok_or_else(invalid)?;
                    if matches!(op, TriggerOp::Or) {
                        Step::Or(a, b)
                    } else {
                        Step::And(a, b)
                    }
                }
                TriggerOp::Rendezvous(n) => {
                    let count = *n as usize;
                    let children = stack
                        .split_off(stack.len().checked_sub(count).ok_or_else(invalid)?)
                        .into_boxed_slice();
                    let first = self.retained;
                    self.retained += count;
                    Step::Rendezvous { first, children }
                }
            };
            stack.push(steps.len());
            steps.push(step);
            self.decisions += 1;
        }
        if stack.len() != 1 || edges.next().is_some() {
            return Err(invalid());
        }
        self.outputs.insert(output.artifact_id, start + stack[0]);
        Ok(ActivatedTrigger {
            node,
            output,
            start,
            steps: steps.into_boxed_slice(),
        })
    }
}

/// No grants, samples or attempts survive in a pending slot. Successful
/// publication applies only the touched slots. Abort discards the overlay.
#[derive(Debug)]
pub(super) struct Attempt {
    pub(super) emitted: Box<[bool]>,
    pub(super) writes: Vec<(usize, Option<Data>)>,
    pub(super) firings: usize,
    pub(super) guards: usize,
}

impl Attempt {
    pub(super) fn new(plan: &Reductions) -> Self {
        Self {
            firings: 0,
            guards: 0,
            emitted: vec![false; plan.decisions].into_boxed_slice(),
            writes: Vec::with_capacity(plan.retained),
        }
    }
}

impl ReactiveInstance {
    pub(super) fn prepare_reductions(&mut self, batch: Option<&[CellSlotId]>) {
        if self.plan.reductions.outputs.is_empty() {
            return;
        }
        for (&index, inputs) in &self.plan.reductions.prerequisites {
            if batch.is_some_and(|ids| !ids.iter().any(|id| inputs.contains(id))) {
                execution::clear_bit(&mut self.workspace.dirty_bits, index as usize);
                execution::set_bit(
                    &mut self.workspace.suppressed_activation_bits,
                    index as usize,
                );
            } else {
                execution::set_bit(&mut self.workspace.dirty_bits, index as usize);
            }
        }
        for &index in &self.plan.reductions.nodes {
            let i = index as usize;
            let ActivatedTurnStep::Trigger(trigger) = &self.plan.steps[i] else {
                unreachable!()
            };
            let flags =
                &mut self.workspace.trigger_attempt.emitted[trigger.start..][..trigger.steps.len()];
            for (id, step) in trigger.steps.iter().enumerate() {
                flags[id] = match step {
                    Step::Tick => true,
                    Step::Input { roots, .. } => {
                        batch.is_none_or(|batch| roots.iter().any(|id| batch.contains(id)))
                    }
                    Step::And(a, b) => flags[*a] && flags[*b],
                    Step::Or(a, b) => flags[*a] || flags[*b],
                    Step::Rendezvous { children, first } => children
                        .iter()
                        .enumerate()
                        .all(|(j, &c)| flags[c] || self.pending_arrivals[first + j].is_some()),
                };
            }
            if flags.iter().any(|flag| *flag) {
                execution::set_bit(&mut self.workspace.dirty_bits, i);
            } else {
                execution::clear_bit(&mut self.workspace.dirty_bits, i);
                execution::set_bit(&mut self.workspace.suppressed_activation_bits, i);
            }
        }
    }

    pub(super) fn reduce_trigger(
        &mut self,
        trigger: std::sync::Arc<ActivatedTrigger>,
        epoch: InstanceEpoch,
    ) -> Result<bool, ResidentExecutionError> {
        let node = trigger.node;
        let error = |error| ResidentExecutionError::Kernel { node, error };
        let invalid = || error(ResidentKernelError::InvalidShape);
        let emitted =
            &self.workspace.trigger_attempt.emitted[trigger.start..][..trigger.steps.len()];
        let mut values = Vec::<Option<Data>>::with_capacity(trigger.steps.len());
        for (id, step) in trigger.steps.iter().enumerate() {
            let payload = match step {
                Step::Rendezvous { first, children } => {
                    let mut tuple = Vec::new();
                    for (i, &child) in children.iter().enumerate() {
                        let slot = first + i;
                        let new = values[child].take();
                        if emitted[id] {
                            tuple.push(
                                new.or_else(|| self.pending_arrivals[slot].clone())
                                    .ok_or_else(invalid)?,
                            );
                            self.workspace.trigger_attempt.writes.push((slot, None));
                        } else if new.is_some() {
                            self.workspace.trigger_attempt.writes.push((slot, new));
                        }
                    }
                    emitted[id].then(|| Data::Tuple(tuple.into_boxed_slice()))
                }
                _ if !emitted[id] => None,
                Step::Tick => Some(Data::Bool(true)),
                Step::Input { read, slot, .. } => {
                    let source = self.read_location(*read, epoch).ok_or_else(invalid)?;
                    let snapshot = crate::resident::numeric::resident_value_to_snapshot(
                        &self.plan.schemas,
                        slot.schema,
                        &slot.shape,
                        slot.region.shape,
                        source,
                    )
                    .map_err(error)?;
                    Some(snapshot.canonical_data_draft().map_err(|_| invalid())?)
                }
                Step::And(a, b) => Some(Data::Tuple(Box::new([
                    values[*a].take().ok_or_else(invalid)?,
                    values[*b].take().ok_or_else(invalid)?,
                ]))),
                Step::Or(a, b) => {
                    let (ordinal, payload) = match (values[*a].take(), values[*b].take()) {
                        (Some(a), Some(b)) => (2, Data::Tuple(Box::new([a, b]))),
                        (Some(a), None) => (0, a),
                        (None, Some(b)) => (1, b),
                        _ => return Err(invalid()),
                    };
                    Some(Data::Enum(EnumDraft {
                        ordinal,
                        payload: Some(Box::new(payload)),
                    }))
                }
            };
            values.push(payload);
        }
        let Some(data) = values.pop().flatten() else {
            return Ok(false);
        };
        let output = &trigger.output;
        let snapshot = ValueDraft {
            schema: output.schema,
            shape_values: output.shape.parameter_values().into(),
            data,
        }
        .finalize(&SnapshotValidationContext::with_shared_schemas(
            &self.plan.schemas,
        ))
        .map_err(|_| invalid())?;
        crate::resident_value_adapter::write_value(
            &mut self.workspace.scratch,
            output.region,
            &snapshot,
        )
        .map_err(|e| match e {
            ResidentActivationError::MemoryRuntime { error } => {
                ResidentExecutionError::MemoryRuntime { error }
            }
            _ => invalid(),
        })?;
        Ok(true)
    }
}
