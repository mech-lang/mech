//! A consumption is a transaction with a typed reply. Reservation takes
//! place at the selected graph step. Once all steps succeed the ordinary
//! journal owns its decision alongside all other transactional effects.
use super::*;
use crate::{
    RuntimeConsumeRequest, RuntimeEffectMetadata, RuntimeEffectSource, RuntimeParticipantDecision,
    RuntimeTransactionalEffect,
};

pub(super) const REQUEST_HASH: ValueHash = ValueHash::from_bytes([0; 32]);

#[derive(Debug)]
pub(super) struct Reservation {
    binding: crate::resource::RuntimeResidentProviderBinding,
    id: RuntimeEffectId,
    key: String,
}

impl RuntimeTransactionalEffect for Reservation {
    fn metadata(&self) -> RuntimeEffectMetadata {
        RuntimeEffectMetadata::new(
            RuntimeEffectSource::ResourceProvider {
                scheme: self.binding.scheme().into(),
            },
            "consume",
        )
    }
    fn prepare(&mut self) -> MResult<()> {
        // Already reserved at the point where the reply was needed.
        Ok(())
    }
    fn commit(&mut self) -> MResult<()> {
        resolve_participant(
            &self.binding,
            RuntimeResourceWriteIntent::Consume,
            self.id,
            &self.key,
            RuntimeParticipantDecision::Commit,
        )
    }
    fn abort(&mut self) -> MResult<()> {
        resolve_participant(
            &self.binding,
            RuntimeResourceWriteIntent::Consume,
            self.id,
            &self.key,
            RuntimeParticipantDecision::Abort,
        )
    }
}

impl ResidentExternalCoordinator {
    pub(super) fn consume(&mut self, turn: TurnId, ordinal: u32) -> MResult<Value> {
        let site = self
            .bound
            .effects()
            .iter()
            .find(|e| e.ordinal == ordinal)
            .ok_or_else(|| invalid_value("unknown consumption site".into()))?;
        if !site.requires_participant() || site.request.intent != mech_core::ResourceIntent::Consume
        {
            return invalid_coordinator("consumption requires an isolated participant");
        }
        let id = resident_effect_id(self.instance_id, turn, ordinal);
        if self.consuming.iter().any(|r| r.id == id) {
            return invalid_coordinator("repeated occurrence of one participant site");
        }
        let requirement = self
            .artifact
            .requirements()
            .get(site.requirement)
            .ok_or_else(|| invalid_value("missing consumption requirement".into()))?;
        let key = resident_idempotency_key(
            self.instance_id,
            self.artifact.revision(),
            turn,
            ordinal,
            requirement,
            REQUEST_HASH,
        )?;
        let binding = site
            .provider_binding
            .as_ref()
            .ok_or_else(|| invalid_value("missing consumption binding".into()))?;
        let source = RuntimeResourceReadRequest {
            base_uri: site.request.base_uri.clone(),
            path: site.request.path.clone(),
            context_name: site.request.context_name.clone(),
        };
        // If interruption loses the reply, recovery must still know how
        // to abort every reservation, including this possibly absent one.
        #[cfg(feature = "resident-recovery")]
        self.save_abort_decisions(
            std::iter::once((id, key.clone()))
                .chain(self.consuming.iter().rev().map(|r| (r.id, r.key.clone()))),
        )?;
        self.authorize(site.requirement)?;
        self.consuming.push_back(Reservation {
            binding: binding.clone(),
            id,
            key: key.clone(),
        });
        binding.prepare_consume(RuntimeConsumeRequest {
            source,
            id,
            idempotency_key: key,
        })
    }

    pub(super) fn transfer_consumption(
        &mut self,
        effect: &MaterializedEffect,
    ) -> MResult<PreparedRuntimeEffect> {
        if !self
            .consuming
            .front()
            .is_some_and(|r| r.id == effect.id && r.key == effect.idempotency_key)
        {
            return invalid_coordinator("participant reply and prepared identity differ");
        }
        Ok(PreparedRuntimeEffect::Transactional(Box::new(
            self.consuming.pop_front().unwrap(),
        )))
    }

    pub(super) fn cancel_consumption(&mut self, turn: TurnId) -> Option<MechError> {
        let mut failures = Vec::new();
        while let Some(mut reservation) = self.consuming.pop_back() {
            if let Err(error) = reservation.abort() {
                self.unresolved.push_back((reservation.id, reservation.key));
                failures.push(RuntimeEffectFailure {
                    effect_id: reservation.id,
                    phase: crate::RuntimeEffectFailurePhase::Abort,
                    message: bounded_failure_message(&error),
                });
            }
        }
        if failures.is_empty() {
            return None;
        }
        self.health = ResidentExternalHealth::PoisonedPrepublicationCleanup {
            turn,
            failure_hash: failures_hash(&failures),
        };
        Some(MechError::new(
            ResidentExternalCleanupFailed { turn, failures },
            None,
        ))
    }
}

use super::super::ConsumptionReply;

pub(super) fn store_value(value: &Value) -> MResult<mech_core::ValueDraft> {
    let schemas = value
        .schemas()
        .ok_or_else(|| invalid_value("unbound snapshot".into()))?;
    let schema = value
        .validate_against(&schemas)
        .map_err(|e| invalid_value(format!("invalid snapshot: {e:?}")))?;
    Ok(mech_core::ValueDraft {
        schema: value.schema(),
        shape_values: value.shape().parameter_values().into(),
        data: mech_core::snapshot::canonical_snapshot_data_draft_in(
            schema.body(),
            value.data(),
            &schemas,
        )
        .map_err(|e| invalid_value(format!("invalid snapshot data: {e:?}")))?,
    })
}

fn reply_bytes(value: &Value) -> MResult<usize> {
    let schemas = value
        .schemas()
        .ok_or_else(|| invalid_value("unbound participant reply".into()))?;
    let schema = schemas
        .get(value.schema())
        .ok_or_else(|| invalid_value("missing reply schema".into()))?;
    let size = mech_core::snapshot::canonical_data_retained_footprint(schema.body(), value.data())
        .map_err(|e| invalid_value(format!("reply footprint: {e:?}")))?;
    let bytes = mech_core::canonical_snapshot_draft_bytes(mech_core::CurrentMemoryFootprint {
        retained_nodes: size.node_count,
        payload_bytes: size.retained_bytes,
        encoded_bytes: size.encoded_bytes,
        shape_parameter_count: value.shape().parameter_values().len() as u64,
        ..Default::default()
    })
    .map_err(|_| count_overflow())?;
    usize::try_from(bytes)
        .ok()
        .and_then(|b| b.checked_add(size_of::<ConsumptionReply>()))
        .ok_or_else(count_overflow)
}

impl ConsumptionReply {
    pub(super) fn capture(effect: &MaterializedEffect) -> MResult<Self> {
        Ok(Self {
            ordinal: effect.bound.ordinal,
            value: store_value(&effect.value)?,
            retained_bytes: reply_bytes(&effect.value)?,
        })
    }
}

impl ResidentExternalCoordinator {
    // Offline replay supplies the original responses, without binding or
    // calling providers. Reproduced receipts must match all replies exactly.
    pub(super) fn replay_replies(
        &self,
        body: &ResidentTurnReceiptV1,
    ) -> MResult<std::collections::VecDeque<(u32, Value)>> {
        if body.consumption.len() > body.transactional_effect_count as usize {
            return invalid_coordinator("excess recorded participant replies");
        }
        let mut replies = std::collections::VecDeque::new();
        for r in &body.consumption {
            if !self.bound.effects().iter().any(|e| {
                e.ordinal == r.ordinal && e.request.intent == mech_core::ResourceIntent::Consume
            }) || replies.back().is_some_and(|&(n, _)| n >= r.ordinal)
            {
                return invalid_coordinator("invalid recorded consumption site");
            }
            let value = r
                .value
                .clone()
                .finalize(&self.instance().plan.snapshot_validation_context())
                .map_err(|e| invalid_value(format!("invalid recorded reply: {e:?}")))?;
            if !value.data().has_finite_components() || reply_bytes(&value)? != r.retained_bytes {
                return invalid_coordinator("invalid recorded reply or byte count");
            }
            replies.push_back((r.ordinal, value));
        }
        Ok(replies)
    }
}
