//! The live coordinator's decision record. This is not a replay log.
//! The file contains either the prior owner with cancellation obligations
//! or the successor with commitment obligations and ordered deferred sends.
use super::*;
use crate::{RuntimeEffectFailurePhase, RuntimeProgramExecutionInfo, turn_record::AccountedRecord};
use mech_core::ValueDraft;
use mech_engine::resident::{ActivatedTurnStep, ResidentCheckpoint};
use serde::{Deserialize, Serialize};

mod participant;
mod storage;
pub(crate) use storage::JournalLocation;
use storage::Store;

fn error(context: impl std::fmt::Debug) -> MechError {
    invalid_value(format!("resident recovery: {context:?}"))
}

pub(crate) struct OpeningJournal {
    store: Store,
    image: Option<Image>,
    instance: ReactiveInstanceId,
}

impl OpeningJournal {
    pub(crate) fn open(location: JournalLocation, revision: ProgramRevision) -> MResult<Self> {
        let (store, image) = location.open()?;
        let instance = if let Some(record) = &image {
            if record.revision != revision {
                return Err(error("journal belongs to another program revision"));
            }
            record.instance
        } else {
            // A new program in another directory must not reuse the keys
            // of instance 1, turn 1 in another process.
            let id = uuid::Uuid::now_v7().as_u128() as u64;
            ReactiveInstanceId::new(id as u32, (id >> 32) as u32)
        };
        Ok(Self {
            store,
            image,
            instance,
        })
    }
    pub(crate) fn instance(&self) -> ReactiveInstanceId {
        self.instance
    }
}

pub(super) struct Journal {
    store: Store,
    published: ResidentCheckpoint,
    accepted: u64,
    rejected: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Image<S = ResidentCheckpoint> {
    revision: ProgramRevision,
    instance: ReactiveInstanceId,
    published: S,
    through: u64,
    accepted: u64,
    rejected: u64,
    next_turn: u64,
    next_input: u64,
    latest: Vec<Option<ValueDraft>>,
    held: Vec<Option<ValueDraft>>,
    pending: Vec<Option<ValueDraft>>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    committed_samples: std::collections::BTreeMap<u32, u64>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    sample_versions: std::collections::BTreeMap<u64, core::num::NonZeroU64>,
    // Existing dense journals keep their exact array of triples. A null
    // entry anchors a missing driven input to its observation ordinal.
    inputs: Vec<(
        LedgerSequence,
        Vec<Option<(InputSequence, bool, ValueDraft)>>,
    )>,
    receipts: Vec<(LedgerSequence, ResidentTurnRecord)>,
    next_batch: LedgerSequence,
    next_receipt: LedgerSequence,
    decisions: Vec<(RuntimeEffectId, String)>,
    sends: Vec<OwnedEffectIntent<Payload>>,
}

#[derive(Serialize, Deserialize)]
struct Payload {
    data: ValueDraft,
    attempts: u32,
    uncertain: bool,
    failure: Option<RuntimeEffectFailurePhase>,
}

use super::consumption::store_value;
fn save_inputs(values: &[Option<Value>]) -> MResult<Vec<Option<ValueDraft>>> {
    values
        .iter()
        .map(|v| v.as_ref().map(store_value).transpose())
        .collect()
}
fn store_effect(
    intent: &OwnedEffectIntent<ResidentOutboxPayload>,
) -> MResult<OwnedEffectIntent<Payload>> {
    Ok(OwnedEffectIntent {
        id: intent.id,
        operation: intent.operation.clone(),
        target: intent.target.clone(),
        idempotency_key: intent.idempotency_key.clone(),
        delivery: intent.delivery,
        payload: Payload {
            data: store_value(&intent.payload.value)?,
            attempts: intent.payload.attempts,
            uncertain: intent.payload.uncertain,
            failure: intent.payload.last_failure,
        },
    })
}

impl ResidentExternalCoordinator {
    /// Install into a *new* unexposed coordinator. Ordinary binding has
    /// already checked the provider contracts, views and live grants.
    pub(crate) fn attach_journal(
        &mut self,
        opening: OpeningJournal,
        info: &mut RuntimeProgramExecutionInfo,
    ) -> MResult<bool> {
        let OpeningJournal { store, image, .. } = opening;
        if self.bound.effects().iter().any(|e| {
            matches!(e.interaction, ExternalInteraction::TransactionalExternal(_))
                && !e.requires_participant()
        }) {
            return Err(error("durable mutation needs recoverable prepare/commit"));
        }
        for site in self
            .bound
            .effects()
            .iter()
            .filter(|site| site.requires_participant())
        {
            let binding = site
                .provider_binding
                .as_ref()
                .ok_or_else(|| error("unbound participant"))?;
            participant::require_durable(binding, request_write_intent(site)?)?;
        }
        self.durability = ResidentDurabilityPolicy::SynchronousDurable;
        let mut resume = false;
        if let Some(image) = image {
            if image.next_turn == 0
                || image.next_input == 0
                || image.next_turn <= image.through
                || image.accepted > image.through
                || image
                    .accepted
                    .checked_add(image.rejected)
                    .is_none_or(|n| n >= image.next_turn)
            {
                return Err(error("invalid turn sequence"));
            }
            self.instance
                .as_mut()
                .unwrap()
                .restore_checkpoint(image.published, &self.publication_authority)?;
            self.published_state_hash = self.instance().published_state_hash();
            self.next_turn = image.next_turn;
            self.next_input = image.next_input;
            self.published_through_turn = image.through;
            info.resident_accepted_turns = image.accepted;
            info.resident_rejected_turns = image.rejected;
            self.install_live_input_replacements(self.restore_inputs(image.latest)?)?;
            self.install_published_live_input_replacements(self.restore_inputs(image.held)?)?;
            self.install_pending_live_input_replacements(self.restore_inputs(image.pending)?)?;
            if image.committed_samples.len() != self.committed_samples.len() {
                return Err(error("missing committed sample history"));
            }
            for (slot, version) in &mut self.committed_samples {
                *version = *image
                    .committed_samples
                    .get(&slot.get())
                    .ok_or_else(|| error("wrong sample producer"))?;
            }
            let mut versions = image.sample_versions;
            let mut batches = Vec::new();
            for (seq, rows) in image.inputs {
                let mut facts = Vec::new();
                if rows.len() > self.bound.observations().len()
                    || rows.last().is_some_and(Option::is_none)
                {
                    return Err(error("invalid observation positions"));
                }
                for (i, row) in rows.iter().enumerate() {
                    if row.is_none()
                        && !self.independent_driver(i, |slot| {
                            rows.iter()
                                .zip(self.bound.observations())
                                .any(|(fact, port)| {
                                    port.input.artifact_slot == slot
                                        && matches!(fact, Some((_, true, _)))
                                })
                        })
                    {
                        return Err(error("missing required observation"));
                    }
                }
                for (i, row) in rows.into_iter().enumerate() {
                    let Some((sequence, trigger, raw)) = row else {
                        continue;
                    };
                    let value = self.restore_observation(i, raw)?;
                    let obs = &self.bound.observations()[i];
                    let mut fact = CapturedInputFact::new_with_trigger(
                        sequence,
                        obs.requirement,
                        obs.node,
                        obs.input.artifact_slot,
                        obs.input.schema_key,
                        value.shape().clone(),
                        value,
                        trigger,
                        self.artifact.schemas(),
                    )?;
                    fact.sample_version = versions.remove(&sequence.get());
                    if fact.sample_version.is_some()
                        && (!fact.trigger || !self.committed_samples.contains_key(&fact.slot))
                    {
                        return Err(error("invalid stored sample version"));
                    }
                    facts.push(fact);
                }
                batches.push((seq, CapturedInputBatch::new(facts)?));
            }
            if !versions.is_empty() {
                return Err(error("unbound stored sample version"));
            }
            self.input_ledger
                .restore_entries(image.next_batch, batches)?;
            for (_, r) in &image.receipts {
                if r.body.instance != self.instance_id
                    || r.body.program_revision != self.program_revision
                    || r.body.version != ResidentTurnReceiptV1::VERSION
                    || r.header.turn_id.get() >= image.next_turn
                    || resident_transaction_id(self.instance_id, r.header.turn_id)
                        != r.header.transaction_id
                {
                    return Err(error("invalid receipt identity"));
                }
                r.validate()?;
                self.replay_replies(&r.body)?;
            }
            self.receipt_ledger
                .restore_entries(image.next_receipt, image.receipts)?;
            self.restore_sends(image.sends)?;
            if !image.decisions.is_empty() {
                let turn = TurnId::new(image.next_turn - 1).ok_or_else(sequence_exhausted)?;
                let mut distinct = std::collections::BTreeSet::new();
                for (id, key) in image.decisions {
                    if !self.bound.effects().iter().any(|b| {
                        b.requires_participant()
                            && resident_effect_id(self.instance_id, turn, b.ordinal) == id
                    }) || key.is_empty()
                        || !distinct.insert(id)
                    {
                        return Err(error("invalid participant identity"));
                    }
                    self.unresolved.push_back((id, key));
                }
                self.health = if turn.get() == image.through {
                    ResidentExternalHealth::PoisonedPostpublicationCommit {
                        turn,
                        failure_hash: [0; 32],
                    }
                } else {
                    ResidentExternalHealth::PoisonedPrepublicationCleanup {
                        turn,
                        failure_hash: [0; 32],
                    }
                };
            }
            resume = image.through > 0;
        }
        let published = self
            .instance()
            .checkpoint_published(&self.publication_authority)?;
        self.recovery = Some(Journal {
            store,
            published,
            accepted: info.resident_accepted_turns,
            rejected: info.resident_rejected_turns,
        });
        // An interrupted first activation has no committed output. Finish
        // its cancellation before the loader can attempt a new bootstrap.
        if !resume && self.needs_recovery() {
            self.recover_participants()?;
        }
        self.save_progress()?;
        Ok(resume)
    }

    fn restore_observation(&self, i: usize, raw: ValueDraft) -> MResult<Value> {
        let source = self
            .bound
            .observations()
            .get(i)
            .ok_or_else(|| error("invalid observation ordinal"))?;
        if raw.schema != source.input.schema {
            return Err(error("observation schema changed"));
        }
        let value = raw
            .finalize(&self.instance().plan.snapshot_validation_context())
            .map_err(error)?;
        self.rebind_observation_value(source, &value)
    }
    fn restore_inputs(
        &self,
        saved: Vec<Option<ValueDraft>>,
    ) -> MResult<Vec<(usize, Value, usize)>> {
        if saved.len() != self.bound.observations().len() {
            return Err(error("invalid observation count"));
        }
        let mut result = vec![];
        for (i, raw) in saved.into_iter().enumerate() {
            if let Some(raw) = raw {
                let value = self.restore_observation(i, raw)?;
                let size =
                    retained_input_value_bytes(&value, value.shape(), self.artifact.schemas())?;
                result.push((i, value, size));
            }
        }
        Ok(result)
    }

    fn restore_sends(&mut self, entries: Vec<OwnedEffectIntent<Payload>>) -> MResult<()> {
        if entries.is_empty() {
            return Ok(());
        }
        let mut out = Vec::with_capacity(entries.len());
        let mut bytes = 0usize;
        for item in entries {
            let site = self
                .bound
                .effects()
                .iter()
                .find(|b| b.ordinal == item.id.ordinal)
                .ok_or_else(|| error("unknown outbox site"))?;
            let delivery = resident_outbox_policy(&site.interaction)?
                .ok_or_else(|| error("outbox protocol"))?;
            let schema = self
                .instance()
                .plan
                .steps
                .iter()
                .find_map(|step| match step {
                    ActivatedTurnStep::External(node) if node.effect_ordinal == item.id.ordinal => {
                        Some(node.payload_schema)
                    }
                    _ => None,
                })
                .ok_or_else(|| error("outbox site missing"))?;
            if item.id.turn_id.get() > self.published_through_turn
                || item.payload.data.schema != schema
                || delivery != item.delivery
                || (item.payload.uncertain && (item.payload.attempts == 0 || !out.is_empty()))
                || out
                    .last()
                    .is_some_and(|prior: &OwnedEffectIntent<_>| prior.id >= item.id)
            {
                return Err(error("invalid outbox order, schema or attempts"));
            }
            let value = item
                .payload
                .data
                .finalize(&self.instance().plan.snapshot_validation_context())
                .map_err(error)?;
            let effect = materialize_effect(
                site,
                value,
                &self.artifact,
                self.instance_id,
                item.id.turn_id,
            )?;
            let mut intent = effect.outbox_intent(delivery);
            if (
                intent.operation.as_str(),
                intent.target.as_str(),
                intent.idempotency_key.as_str(),
            ) != (
                item.operation.as_str(),
                item.target.as_str(),
                item.idempotency_key.as_str(),
            ) {
                return Err(error("different outbox target or payload"));
            }
            intent.payload.attempts = item.payload.attempts;
            intent.payload.uncertain = item.payload.uncertain;
            intent.payload.last_failure = item.payload.failure;
            intent.validate()?;
            bytes = bytes
                .checked_add(intent.retained_bytes())
                .ok_or_else(count_overflow)?;
            out.push(intent);
        }
        let permit = self.outbox.reserve(RecordEstimate {
            records: out.len(),
            bytes,
        })?;
        let batch = self.outbox.prepare_batch(permit, out)?;
        self.outbox.append(batch);
        Ok(())
    }

    fn image<'a>(
        &self,
        j: &Journal,
        state: &'a ResidentCheckpoint,
    ) -> MResult<Image<&'a ResidentCheckpoint>> {
        let mut inputs = vec![];
        let mut sample_versions = std::collections::BTreeMap::new();
        for (seq, batch) in self.input_facts() {
            let mut rows = Vec::with_capacity(batch.facts.len());
            for (i, f) in batch.facts.iter().enumerate() {
                if let Some(version) = f.sample_version {
                    sample_versions.insert(f.sequence.get(), version);
                }
                rows.resize_with(self.fact_ordinal(i, f.slot), || None);
                rows.push(Some((f.sequence, f.trigger, store_value(&f.value)?)));
            }
            inputs.push((seq, rows));
        }
        Ok(Image {
            revision: self.program_revision,
            instance: self.instance_id,
            published: state,
            through: self.published_through_turn,
            accepted: j.accepted,
            rejected: j.rejected,
            next_turn: self.next_turn,
            next_input: self.next_input,
            latest: save_inputs(&self.latest_live_inputs)?,
            held: save_inputs(&self.published_live_inputs)?,
            pending: save_inputs(&self.pending_live_inputs)?,
            committed_samples: self
                .committed_samples
                .iter()
                .map(|(slot, version)| (slot.get(), *version))
                .collect(),
            sample_versions,
            inputs,
            receipts: self.receipts().map(|(s, r)| (s, r.clone())).collect(),
            next_batch: self.input_ledger.next_sequence()?,
            next_receipt: self.receipt_ledger.next_sequence()?,
            decisions: self.unresolved.iter().cloned().collect(),
            sends: self.outbox().map(store_effect).collect::<MResult<_>>()?,
        })
    }
    pub(super) fn check_store(&self) -> MResult<()> {
        if let Some(j) = &self.recovery {
            j.store.check()?;
        }
        Ok(())
    }
    /// A failure after the decision cannot invoke the compensating path.
    /// Leave the most recent conservative record for the next opener.
    pub(crate) fn save_progress(&self) -> MResult<()> {
        let Some(j) = &self.recovery else {
            return Ok(());
        };
        let result = self
            .image(j, &j.published)
            .and_then(|image| j.store.save(&image, || Ok(())))
            .and_then(|_| j.store.check());
        if result.is_err() {
            j.store.stopped.set(true);
        }
        result
    }
    pub(super) fn before_prepare(&self, effects: &[MaterializedEffect]) -> MResult<()> {
        self.save_abort_decisions(
            effects
                .iter()
                .rev()
                .filter(|e| e.bound.requires_participant())
                .map(|e| (e.id, e.idempotency_key.clone())),
        )
    }
    pub(super) fn save_abort_decisions(
        &self,
        decisions: impl Iterator<Item = (RuntimeEffectId, String)>,
    ) -> MResult<()> {
        let Some(j) = &self.recovery else {
            return Ok(());
        };
        let mut frame = self.image(j, &j.published)?;
        if !self.committed_samples.is_empty() {
            frame.latest.clone_from(&frame.held);
        }
        frame.decisions.extend(decisions);
        if frame.decisions.is_empty() {
            return Ok(());
        }
        j.store.save(&frame, || Ok(()))?;
        j.store.check()
    }
    pub(super) fn before_publish(
        &mut self,
        turn: TurnId,
        samples: &[(CellSlotId, u64)],
        candidate: &PreparedResidentTurn<'_>,
        effects: &[MaterializedEffect],
        receipt: &PreparedLiveReceipt,
        outbox: Option<&PreparedOutboxBatch<ResidentOutboxPayload>>,
    ) -> MResult<()> {
        let Some(j) = &self.recovery else {
            return Ok(());
        };
        let state = candidate.checkpoint_candidate(&self.publication_authority)?;
        let mut frame = self.image(j, &state)?;
        frame.through = turn.get();
        for &(slot, version) in samples {
            frame.committed_samples.insert(slot.get(), version);
        }
        frame.held.clone_from(&frame.latest);
        frame.accepted = frame
            .accepted
            .checked_add(1)
            .ok_or_else(sequence_exhausted)?;
        frame.decisions.extend(
            effects
                .iter()
                .filter(|e| e.bound.requires_participant())
                .map(|e| (e.id, e.idempotency_key.clone())),
        );
        let PreparedLiveReceipt::Retained(r) = receipt else {
            return Err(error("durable turn missing receipt"));
        };
        let (seq, record) = r.entry();
        frame.receipts.push((seq, record.clone()));
        if let Some(batch) = outbox {
            for intent in batch.iter() {
                frame.sends.push(store_effect(intent)?);
            }
        }
        j.store.save(&frame, || self.authorize_turn())?;
        let current = self.recovery.as_mut().unwrap();
        current.accepted = frame.accepted;
        current.published = state;
        Ok(())
    }
    pub(super) fn before_delivery(&self) -> MResult<()> {
        let Some(j) = &self.recovery else {
            return Ok(());
        };
        let mut image = self.image(j, &j.published)?;
        let head = &mut image.sends[0].payload;
        head.uncertain = true;
        head.attempts = head.attempts.checked_add(1).ok_or_else(count_overflow)?;
        head.failure = Some(RuntimeEffectFailurePhase::Uncertain);
        j.store.save(&image, || Ok(()))?;
        j.store.check()
    }
    pub(super) fn save_rejection(&mut self) -> MResult<()> {
        if let Some(j) = &mut self.recovery {
            j.rejected = j.rejected.checked_add(1).ok_or_else(sequence_exhausted)?;
        }
        self.save_progress()
    }
    pub(super) fn save_selection(
        &mut self,
        choice: &mech_engine::resident::PreparedCallbackSelection<'_>,
    ) -> MResult<()> {
        if let Some(j) = &self.recovery {
            let state = choice.checkpoint(&self.publication_authority)?;
            j.store
                .save(&self.image(j, &state)?, || self.authorize_turn())?;
            self.recovery.as_mut().unwrap().published = state;
        }
        Ok(())
    }
}
