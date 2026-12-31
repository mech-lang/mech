//! Occurrence and payload reduction for graph trigger nodes. Readiness uses
//! the admitted input identities. Projecting a payload never tests its bits.
use super::*;
use crate::TriggerOp;
use mech_core::snapshot::{EnumDraft, SnapshotValidationContext, ValueDraft};
use mech_core::{SchemaBody, SchemaId, ValueDataDraft as Data};

#[derive(Debug, Clone, Default)]
pub(super) struct Reductions {
    pub(super) outputs: BTreeMap<CellSlotId, usize>,
    pub(super) handlers: BTreeMap<u32, usize>,
    pub(super) leaves: BTreeMap<NodeId, BTreeSet<CellSlotId>>,
    pub(super) retained: Vec<ArrivalLayout>,
    pub(super) prerequisites: BTreeMap<u32, BTreeSet<CellSlotId>>,
    pub(super) nodes: Vec<u32>,
    pub(super) explicit_tick: bool,
    decisions: usize,
    reserved: usize,
    owners: BTreeMap<usize, PendingOwner>,
}

/// A comma's slots are local to the handler. The checked postorder includes
/// producer identities, nesting, source labels and arities. State targets
/// distinguish observers of the same producer tree across a slot remap.
#[derive(Debug, Clone)]
struct PendingOwner {
    trigger: NodeId,
    ops: Box<[TriggerOp]>,
    inputs: Box<[Box<[PendingInput]>]>,
    output: CellSlotId,
    writes: BTreeSet<CellSlotId>,
    slots: std::ops::Range<usize>,
}

// Immutable linked contracts, never versions, grants or attempt evidence.
// Keep the boundary of each leaf even when two leaves share an input.
#[derive(Clone, Debug)]
struct PendingInput {
    slot: CellSlotId,
    request: Option<mech_core::ExecutionResourceRequest>,
    observation: Option<crate::artifact::SampleRequirement>,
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
    // Immutable initial data can have a payload type but no arrivals.
    Dormant,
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

/// One typed slot per direct comma child. Components share the existing
/// artifact schema table, including nested nominal alternatives.
#[derive(Debug, Clone)]
pub(super) struct ArrivalLayout {
    pub(super) schema: SchemaId,
    pub(super) shape: Box<[u64]>,
}

impl ActivatedTrigger {
    pub(super) fn retains(&self) -> bool {
        self.steps
            .iter()
            .any(|s| matches!(s, Step::Rendezvous { .. }))
    }
}

impl Reductions {
    pub(super) fn bind_owner(&mut self, handler: u32, writes: impl Iterator<Item = CellSlotId>) {
        if let Some(root) = self.handlers.get(&handler)
            && let Some(owner) = self.owners.get_mut(root)
        {
            owner.writes.extend(writes);
        }
    }

    pub(super) fn retain_children(
        &mut self,
        schemas: &mech_core::SchemaTable,
        trigger: &ActivatedTrigger,
    ) -> Option<()> {
        let steps = &trigger.steps;
        if !trigger.retains() {
            return Some(());
        }
        let output = &trigger.output;
        let root = schemas.get(output.schema)?;
        let closed = root.closed_body(&output.shape).ok()?;
        let mut stack = vec![(root.body(), &closed)];
        let mut slots = Vec::new();
        for step in steps.iter().rev() {
            let (body, shape) = stack.pop()?;
            match step {
                Step::And(..) | Step::Rendezvous { .. } => {
                    let (SchemaBody::Tuple(fields), SchemaBody::Tuple(values)) = (body, shape)
                    else {
                        return None;
                    };
                    // Reverse postorder visits the rightmost operand first.
                    stack.extend(fields.iter().zip(values.iter()));
                    if let Step::Rendezvous { first, children } = step {
                        for (offset, (field, value)) in fields.iter().zip(values.iter()).enumerate()
                        {
                            let schema =
                                comprehension::canonical_component_schema_id(root, field, schemas)?;
                            let component = schemas.get(schema)?;
                            let shape = if component.dimension_parameters().is_empty() {
                                Box::default()
                            } else {
                                mech_core::shape_for_schema_components(
                                    component,
                                    &[(component.body(), value.clone())],
                                    None,
                                )
                                .ok()?
                                .parameter_values()
                                .into()
                            };
                            slots.push((first + offset, ArrivalLayout { schema, shape }));
                        }
                        if children.len() != fields.len() {
                            return None;
                        }
                    }
                }
                Step::Or(..) => {
                    let (
                        SchemaBody::Enum { variants, .. },
                        SchemaBody::Enum {
                            variants: values, ..
                        },
                    ) = (body, shape)
                    else {
                        return None;
                    };
                    for i in 0..2 {
                        stack.push((
                            variants.get(i)?.payload.as_ref()?,
                            values.get(i)?.payload.as_ref()?,
                        ));
                    }
                }
                Step::Input { .. } | Step::Tick | Step::Dormant => {}
            }
        }
        if !stack.is_empty() {
            return None;
        }
        slots.sort_unstable_by_key(|(slot, _)| *slot);
        for (slot, layout) in slots {
            if slot != self.retained.len() {
                return None;
            }
            self.retained.push(layout);
        }
        Some(())
    }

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
        let first = self.reserved;
        let retains = tree.iter().any(|op| matches!(op, TriggerOp::Rendezvous(_)));
        let mut sources = Vec::new();
        for op in tree {
            let step = match op {
                TriggerOp::Input { .. } => {
                    let source = edges.next().ok_or_else(invalid)?;
                    let mut roots = BTreeSet::new();
                    collect_resident_input_dependencies(
                        artifact,
                        source,
                        inputs,
                        &mut BTreeSet::new(),
                        &mut roots,
                    )?;
                    if retains {
                        sources.push(
                            roots
                                .iter()
                                .map(|&slot| PendingInput {
                                    slot,
                                    request: artifact.observation_request(slot).cloned(),
                                    observation: artifact.sample_producers().get(&slot).cloned(),
                                })
                                .collect::<Box<[_]>>(),
                        );
                    }
                    self.leaves
                        .entry(node)
                        .or_default()
                        .extend(roots.iter().copied());
                    if roots.is_empty() {
                        Step::Dormant
                    } else {
                        let ArtifactSource::Slot(id) = source else {
                            return Err(invalid());
                        };
                        Step::Input {
                            roots,
                            read: resolve_read(layout, source)?,
                            slot: layout.slots[id.get() as usize].clone(),
                        }
                    }
                }
                TriggerOp::Tick => {
                    self.explicit_tick = true;
                    Step::Tick
                }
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
                    let first = self.reserved;
                    self.reserved = first.checked_add(count).ok_or_else(invalid)?;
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
        let root = start + stack[0];
        self.outputs.insert(output.artifact_id, root);
        if self.reserved > first {
            self.owners.insert(
                root,
                PendingOwner {
                    trigger: node,
                    ops: tree.into(),
                    inputs: sources.into_boxed_slice(),
                    output: output.artifact_id,
                    writes: BTreeSet::new(),
                    slots: first..self.reserved,
                },
            );
        }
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
    // None = untouched, Some(None) = consumed, Some(Some(_)) = replaced.
    writes: Box<[Option<Option<Value>>]>,
    pub(super) snapshots: usize,
    pub(super) firings: usize,
    pub(super) guards: usize,
}

impl Attempt {
    pub(super) fn reset(&mut self) {
        self.writes.fill(None);
    }

    pub(super) fn publish(&mut self, pending: &mut [Option<Value>]) {
        for (write, slot) in self.writes.iter_mut().zip(pending) {
            if let Some(replacement) = write.take() {
                *slot = replacement;
            }
        }
    }

    pub(super) fn new(plan: &Reductions) -> Self {
        Self {
            firings: 0,
            guards: 0,
            emitted: vec![false; plan.decisions].into_boxed_slice(),
            writes: vec![None; plan.retained.len()].into_boxed_slice(),
            snapshots: 0,
        }
    }
}

impl ReactiveInstance {
    /// Prepare the whole replacement before publishing any state. Rebind
    /// to the candidate schema table and memory domain. No attempt evidence
    /// crosses the boundary.
    pub(super) fn migrated_arrivals(
        &self,
        source: &Self,
        mappings: &BTreeMap<CellSlotId, CellSlotId>,
        policy: StateMigrationPolicy,
    ) -> Result<Vec<Option<Value>>, ResidentActivationError> {
        let invalid = || ResidentActivationError::InvalidStateMigration;
        let mut values = vec![None; self.pending_arrivals.len()];
        let mut claimed = BTreeSet::new();
        for old in source.plan.reductions.owners.values() {
            if source.pending_arrivals[old.slots.clone()]
                .iter()
                .all(Option::is_none)
            {
                continue;
            }
            let mut matches = self.plan.reductions.owners.values().filter(|new| {
                let from = &source.plan.slots[old.output.get() as usize];
                let to = &self.plan.slots[new.output.get() as usize];
                old.ops == new.ops
                    && old.inputs.len() == new.inputs.len()
                    && old.inputs.iter().zip(&new.inputs).all(|(a, b)| {
                        a.len() == b.len()
                            && a.iter().zip(b.iter()).all(|(before, after)| {
                                before.request == after.request
                                    && before.observation == after.observation
                                    && self.plan.can_migrate(
                                        &self.plan.slots[after.slot.get() as usize],
                                        &source.plan,
                                        &source.plan.slots[before.slot.get() as usize],
                                    )
                            })
                    })
                    && old.slots.len() == new.slots.len()
                    && self.plan.can_migrate(to, &source.plan, from)
                    && old.writes.len() == new.writes.len()
                    && if new.writes.is_empty() {
                        old.trigger == new.trigger
                    } else {
                        new.writes.iter().all(|slot| {
                            mappings.get(slot).is_some_and(|id| old.writes.contains(id))
                        })
                    }
            });
            let Some(new) = matches.next().filter(|_| matches.next().is_none()) else {
                if policy == StateMigrationPolicy::PreserveCompatibleRejectIncompatible {
                    return Err(invalid());
                }
                continue;
            };
            if !claimed.insert(new.trigger) {
                return Err(invalid());
            }
            for (i, j) in old.slots.clone().zip(new.slots.clone()) {
                let Some(value) = &source.pending_arrivals[i] else {
                    continue;
                };
                let target = &self.plan.reductions.retained[j];
                let mut rebound = ValueDraft {
                    schema: target.schema,
                    shape_values: target.shape.clone(),
                    data: value.canonical_data_draft().map_err(|_| invalid())?,
                }
                .finalize(&self.plan.snapshot_validation_context())
                .map_err(|_| invalid())?;
                if let Some(budget) = self.memory_budget() {
                    rebound = rebound
                        .admit_into_memory_budget(&budget)
                        .map_err(|error| ResidentActivationError::MemoryRuntime { error })?;
                }
                values[j] = Some(rebound);
            }
        }
        Ok(values)
    }

    pub(super) fn arrivals_at(&self, epoch: InstanceEpoch) -> impl Iterator<Item = Option<&Value>> {
        let candidate = epoch != self.published_epoch();
        self.pending_arrivals
            .iter()
            .zip(&self.workspace.trigger_attempt.writes)
            .map(move |(held, staged)| {
                if candidate && let Some(value) = staged {
                    return value.as_ref();
                }
                held.as_ref()
            })
    }

    pub(super) fn prepare_reductions(&mut self, batch: Option<&[CellSlotId]>, explicit_tick: bool) {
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
                    Step::Dormant => false,
                    Step::Tick => explicit_tick,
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
                            tuple.push(match new {
                                Some(value) => value,
                                None => self.pending_arrivals[slot]
                                    .as_ref()
                                    .ok_or_else(invalid)?
                                    .canonical_data_draft()
                                    .map_err(|_| invalid())?,
                            });
                            self.workspace.trigger_attempt.writes[slot] = Some(None);
                        } else if let Some(data) = new {
                            let layout = &self.plan.reductions.retained[slot];
                            let mut value = ValueDraft {
                                schema: layout.schema,
                                shape_values: layout.shape.clone(),
                                data,
                            }
                            .finalize(&self.plan.snapshot_validation_context())
                            .map_err(|_| invalid())?;
                            if let Some(budget) = self.memory_budget() {
                                value =
                                    value.admit_into_memory_budget(&budget).map_err(|error| {
                                        ResidentExecutionError::MemoryRuntime { error }
                                    })?;
                            }
                            self.workspace.trigger_attempt.snapshots += 1;
                            self.workspace.trigger_attempt.writes[slot] = Some(Some(value));
                        }
                    }
                    emitted[id].then(|| Data::Tuple(tuple.into_boxed_slice()))
                }
                Step::Dormant => None,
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
        self.workspace.trigger_attempt.snapshots += 1;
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
