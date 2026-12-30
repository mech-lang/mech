//! Logical state at one atomic publication boundary. Never save arena
//! addresses, temporary working buffers, kernels or a publication authority.
use super::super::{
    ReactiveInstance, ResidentExternalPublicationAuthority, ResidentValueKind, ResidentValueRef,
};
use super::{PreparedResidentTurn, state_hash};
use mech_core::{
    CellSlotId, GenericError, InstanceEpoch, MResult, MechError, ProgramRevision, ValueDraft,
};
use std::sync::atomic::Ordering;

/// A checkpoint can contain private state. Only the coordinator holding
/// publication authority can take or install it.
#[doc(hidden)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResidentCheckpoint {
    revision: ProgramRevision,
    epoch: InstanceEpoch,
    next: Option<InstanceEpoch>,
    slots: Vec<(CellSlotId, Option<ValueDraft>)>,
    #[serde(default)]
    arrivals: Vec<Option<ValueDraft>>,
    outputs: Box<[bool]>,
    hash: u64,
}

fn invalid(context: impl std::fmt::Debug) -> MechError {
    MechError::new(
        GenericError {
            msg: format!("invalid resident checkpoint: {context:?}"),
        },
        None,
    )
}

impl PreparedResidentTurn<'_> {
    /// Capture a candidate before crossing the coordinator's decision point.
    #[doc(hidden)]
    pub fn checkpoint_candidate(
        &self,
        _: &impl ResidentExternalPublicationAuthority,
    ) -> MResult<ResidentCheckpoint> {
        // No fallible publication check may remain after the durable decision.
        self.check_external_publication().map_err(invalid)?;
        let instance = self.instance.as_deref().expect("unpublished turn");
        if self.will_have_ready_continuation() {
            return Err(invalid(
                "suspended continuations require a durable capture frame",
            ));
        }
        instance.checkpoint_at(
            self.working_epoch,
            &instance.workspace.candidate_output_ready,
        )
    }
}

impl ReactiveInstance {
    #[doc(hidden)]
    pub fn checkpoint_published(
        &self,
        _: &impl ResidentExternalPublicationAuthority,
    ) -> MResult<ResidentCheckpoint> {
        self.checkpoint_at(self.published_epoch(), &self.output_ready)
    }

    fn checkpoint_at(&self, epoch: InstanceEpoch, outputs: &[bool]) -> MResult<ResidentCheckpoint> {
        if self.has_suspended_continuation() {
            return Err(invalid(
                "a suspended continuation must not lose its captures",
            ));
        }
        let mut slots = Vec::with_capacity(self.plan.state_slots.len());
        for &id in &self.plan.state_slots {
            let slot = &self.plan.slots[id.get() as usize];
            let data = self.state.read_published(id, epoch);
            if matches!(data, ResidentValueRef::Snapshot([None])) {
                slots.push((id, None));
                continue;
            }
            let value = crate::resident_value_adapter::materialize_resident_value(
                &self.plan.schemas,
                slot.schema,
                &slot.shape,
                slot.region,
                data,
                self.memory_budget().as_ref(),
            )?;
            slots.push((
                id,
                Some(ValueDraft {
                    schema: slot.schema,
                    shape_values: value.shape().parameter_values().into(),
                    data: value.canonical_data_draft().map_err(invalid)?,
                }),
            ));
        }
        let arrivals = self
            .arrivals_at(epoch)
            .map(|arrival| {
                arrival
                    .map(|value| {
                        Ok::<_, MechError>(ValueDraft {
                            schema: value.schema(),
                            shape_values: value.shape().parameter_values().into(),
                            data: value.canonical_data_draft().map_err(invalid)?,
                        })
                    })
                    .transpose()
            })
            .collect::<MResult<_>>()?;
        Ok(ResidentCheckpoint {
            arrivals,
            revision: self.plan.program_revision,
            epoch,
            next: self.next_epoch,
            slots,
            outputs: outputs.into(),
            hash: state_hash(self, epoch),
        })
    }

    /// Install only on an unpublished, freshly activated instance. The caller
    /// owns the new instance and discards it completely on validation error.
    #[doc(hidden)]
    pub fn restore_checkpoint(
        &mut self,
        image: ResidentCheckpoint,
        _: &impl ResidentExternalPublicationAuthority,
    ) -> MResult<()> {
        if self.candidate_active
            || self.published_epoch() != InstanceEpoch::ZERO
            || image.revision != self.plan.program_revision
            || image.slots.len() != self.plan.state_slots.len()
            || image.arrivals.len() != self.plan.reductions.retained.len()
            || image.outputs.len() != self.output_ready.len()
            || image.next.is_some_and(|n| n <= image.epoch)
        {
            return Err(invalid("activation, revision or geometry mismatch"));
        }
        for (&expected, (id, draft)) in self.plan.state_slots.iter().zip(image.slots) {
            if id != expected {
                return Err(invalid("wrong checkpoint slot"));
            }
            let slot = &self.plan.slots[id.get() as usize];
            if let Some(draft) = draft {
                if draft.schema != slot.schema {
                    return Err(invalid(("wrong slot schema", id)));
                }
                let value = draft
                    .finalize(&self.plan.snapshot_validation_context())
                    .map_err(invalid)?;
                if (slot.activation_fixed_shape || slot.region.kind != ResidentValueKind::Snapshot)
                    && value.shape() != &slot.shape
                {
                    return Err(invalid(("wrong slot shape", id)));
                }
                if let Some(selector) = self.plan.callback_selectors.get(&id) {
                    let mech_core::ValueData::Index(tag) = value.data() else {
                        return Err(invalid("selector representation"));
                    };
                    if !tag
                        .checked_sub(1)
                        .and_then(|i| usize::try_from(i).ok())
                        .is_some_and(|i| i < selector.targets.len())
                    {
                        return Err(invalid("unlinked selector"));
                    }
                }
                self.state.initialize(id, &value).map_err(invalid)?;
            } else if !matches!(
                self.state.read_published(id, InstanceEpoch::ZERO),
                ResidentValueRef::Snapshot([None])
            ) {
                return Err(invalid(("missing initialized state", id)));
            }
            self.state.version_mut(id).epochs = [Some(image.epoch), None];
        }
        let budget = self.memory_budget();
        for (index, draft) in image.arrivals.into_iter().enumerate() {
            let layout = &self.plan.reductions.retained[index];
            if let Some(draft) = draft {
                if draft.schema != layout.schema || draft.shape_values != layout.shape {
                    return Err(invalid(("wrong pending payload", index)));
                }
                let mut value = draft
                    .finalize(&self.plan.snapshot_validation_context())
                    .map_err(invalid)?;
                if let Some(budget) = &budget {
                    value = value.admit_into_memory_budget(budget).map_err(invalid)?;
                }
                self.pending_arrivals[index] = Some(value);
            }
        }
        if state_hash(self, image.epoch) != image.hash {
            return Err(invalid("restored state hash mismatch"));
        }
        self.output_ready = image.outputs;
        self.next_epoch = image.next;
        self.published_epoch
            .store(image.epoch.get(), Ordering::Release);
        Ok(())
    }
}
