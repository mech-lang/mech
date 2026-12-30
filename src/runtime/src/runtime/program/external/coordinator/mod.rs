use mech_core::{
    CellSlotId, ExternalInteraction, InstanceEpoch, MResult, MechError, MechErrorKind, NodeId,
    ProgramRevision, ReactiveInstanceId, ResidentValueKind, TransactionalEffectProtocol, Value,
    ValueHash,
};
#[cfg(feature = "runtime_bench_probes")]
use mech_engine::resident::turn_profile::{Phase, enter};
use mech_engine::{
    ProgramArtifact,
    resident::{
        CapturedValueInput, PreparedResidentTurn, ReactiveInstance, ResidentExecutionError,
        ResidentExternalPublicationAuthority, ResidentTurnSummary,
    },
};
use std::sync::Arc;

use crate::{
    PreparedRuntimeEffect, ResidentDurabilityPolicy, RuntimeCapabilityOperation,
    RuntimeEffectFailure, RuntimeEffectId, RuntimeEffectProtocol, RuntimeResourceReadRequest,
    RuntimeResourceRegistry, RuntimeResourceWriteIntent, RuntimeResourceWriteRequest,
    TransactionId,
    ledger::{LedgerPermit, PreparedLedgerAppend, RecordEstimate, RetainedTurnLedger, TurnLedger},
    outbox::{
        OutboxDeliveryPolicy, OutboxEffectId, OutboxPermit, OwnedEffectIntent, PreparedOutboxBatch,
        RetainedEffectOutbox,
    },
    turn_record::{
        InputSequence, InputSequenceRange, LedgerSequence, OwnedTurnRecord, TurnFailurePhase,
        TurnFailureRecord, TurnId, TurnRecordHeader, TurnRecordStatus,
    },
};

use super::input_facts::{LiveInputBatch, LiveInputFact};
#[cfg(feature = "resident-routing")]
use super::retained_input_value_bytes;
use super::{
    BoundResidentEffect, BoundResidentExternalPlan, CapturedInputBatch, CapturedInputFact,
    ResidentExternalAuthority, ResidentExternalTurnMode, ResidentOutboxPayload,
    ResidentTurnReceiptV1, ResidentTurnRecord, bind_external_requirements,
    bind_replay_requirements, resident_effect_id, resident_effect_ids_hash,
    resident_idempotency_key, resident_idempotency_keys_hash, resident_outbox_policy,
    resident_transaction_id,
};
use crate::runtime::effect_journal::{
    RuntimeEffectJournal, deliver_prepared_after_commit, validate_prepared_after_commit,
};

mod consumption;
#[cfg(feature = "resident-recovery")]
mod recovery;
#[cfg(feature = "resident-recovery")]
pub(crate) use recovery::{JournalLocation, OpeningJournal};

/// Collected once at admission. A single mutable policy can authorize
/// many paths. Avoid acquiring a lock a second time behind a queued writer.
#[derive(Clone, Default)]
struct PublicationLocks(Option<Arc<[Arc<std::sync::RwLock<()>>]>>);

impl PublicationLocks {
    fn bind(authority: Option<&dyn ResidentExternalAuthority>) -> MResult<Self> {
        let Some(authority) = authority else {
            return Ok(Self::default());
        };
        let mut locks = crate::runtime::extension::invoke_extension(
            "resident authority",
            "publication_locks",
            || authority.publication_locks(),
        )?;
        locks.sort_unstable_by_key(Arc::as_ptr);
        locks.dedup_by(|a, b| Arc::ptr_eq(a, b));
        Ok(Self((!locks.is_empty()).then(|| locks.into())))
    }
}

const MAX_FAILURE_MESSAGE_BYTES: usize = 256;
const MAX_FAILURE_KIND_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResidentExternalLimits {
    pub input_batches: usize,
    pub input_bytes: usize,
    pub receipts: usize,
    pub receipt_bytes: usize,
    pub outbox_effects: usize,
    pub outbox_bytes: usize,
}

impl Default for ResidentExternalLimits {
    fn default() -> Self {
        Self {
            input_batches: 1_024,
            input_bytes: 16 * 1_024 * 1_024,
            receipts: 1_024,
            receipt_bytes: 4 * 1_024 * 1_024,
            outbox_effects: 4_096,
            outbox_bytes: 32 * 1_024 * 1_024,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResidentExternalHealth {
    Healthy,
    PoisonedPrepublicationCleanup {
        turn: TurnId,
        failure_hash: [u8; 32],
    },
    PoisonedPostpublicationCommit {
        turn: TurnId,
        failure_hash: [u8; 32],
    },
    PoisonedRetainedEffectCleanup {
        turn: TurnId,
        failure_hash: [u8; 32],
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResidentExternalTurnOutcome {
    Accepted {
        turn: TurnId,
        receipt_sequence: LedgerSequence,
        delivery_failures: Box<[RuntimeEffectFailure]>,
    },
    Rejected {
        turn: TurnId,
        receipt_sequence: LedgerSequence,
        phase: TurnFailurePhase,
        /// The durable rejection evidence written to the turn receipt.
        ///
        /// Keeping it on the immediate outcome prevents host-facing callers
        /// from replacing the actual cause with a count-only summary.
        failure: TurnFailureRecord,
    },
    PublishedIndeterminate {
        turn: TurnId,
        receipt_sequence: LedgerSequence,
        failures: Box<[RuntimeEffectFailure]>,
    },
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ResidentExternalStructuralProbe {
    pub live_sample_checks: usize,
    pub activation_firings: usize,
    pub activation_guards: usize,
    pub activation_snapshots: usize,
    pub publication_store_count: usize,
    pub outbox_batch_append_count: usize,
    pub commit_runtime_call_count: usize,
    pub legacy_journal_capture_count: usize,
    pub runtime_execution_transaction_construction_count: usize,
    pub effects_delivered_before_publication: usize,
    pub effects_delivered_for_rejected_turns: usize,
    pub scene_effects_prepared: usize,
    pub scene_effects_delivered: usize,
}

enum PreparedLiveReceipt {
    Retained(PreparedLedgerAppend<ResidentTurnRecord>),
    Volatile(PreparedLedgerAppend<()>),
}

enum RetainedDeliveryFailure {
    /// The provider did not return a delivery handle, so no delivery attempt
    /// occurred and every policy must retain the outbox entry.
    Preparation {
        failure: RuntimeEffectFailure,
        cleanup: Vec<RuntimeEffectFailure>,
    },
    /// The provider was invoked. The outcome needs independent evidence.
    Delivery(RuntimeEffectFailure),
}

#[derive(Clone, Copy, Debug)]
struct RuntimeResidentPublicationAuthority {
    _private: (),
}

// SAFETY: this type never escapes the resident external coordinator. The
// coordinator invokes authority-backed publication only after input capture,
// candidate execution/integrity, effect materialization, provider preparation,
// accepted-receipt and ordinary-outbox preparation, transactional preparation,
// and compensatable application all succeed. Its only post-publication work is
// infallible local append, transactional commit, and after-commit delivery.
unsafe impl ResidentExternalPublicationAuthority for RuntimeResidentPublicationAuthority {}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ResidentExternalReplayBootstrap {
    initial_publication_required: bool,
    deferred_captures: bool,
    driverless_trigger_inputs: Box<[CellSlotId]>,
}

impl ResidentExternalReplayBootstrap {
    pub fn new(
        initial_publication_required: bool,
        driverless_trigger_inputs: Box<[CellSlotId]>,
    ) -> Self {
        Self {
            initial_publication_required,
            deferred_captures: false,
            driverless_trigger_inputs,
        }
    }

    pub const fn initial_publication_required(&self) -> bool {
        self.initial_publication_required
    }

    pub fn driverless_trigger_inputs(&self) -> &[CellSlotId] {
        &self.driverless_trigger_inputs
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResidentExternalReplayLoadingPhase {
    InitialPublication,
    InitialContinuation,
    DriverlessBootstrap,
    DriverlessContinuation,
    Complete,
    Failed,
}

pub struct ResidentExternalCoordinator {
    // Only empty storage crosses a turn boundary. The frozen plan bounds
    // the number of distinct effect sites, never their payload sizes.
    effect_workspace: Option<Vec<MaterializedEffect>>,
    instance: Option<ReactiveInstance>,
    #[cfg(feature = "resident-recovery")]
    recovery: Option<recovery::Journal>,
    publication_authority: RuntimeResidentPublicationAuthority,
    instance_id: ReactiveInstanceId,
    program_revision: ProgramRevision,
    plan_generation: mech_core::PlanGeneration,
    layout_generation: mech_core::LayoutGeneration,
    artifact: Arc<ProgramArtifact>,
    authority: Option<Box<dyn ResidentExternalAuthority>>,
    publication_locks: PublicationLocks,
    replay_bootstrap: ResidentExternalReplayBootstrap,
    replay_loading_phase: ResidentExternalReplayLoadingPhase,
    bound: BoundResidentExternalPlan,
    latest_live_inputs: Vec<Option<Value>>,
    latest_live_input_bytes: Vec<usize>,
    latest_live_input_retained_bytes: usize,
    // The latest capture may belong to a rejected turn. Projections of the
    // published state must retain the snapshot that actually published.
    published_live_inputs: Vec<Option<Value>>,
    published_live_input_bytes: Vec<usize>,
    published_live_input_retained_bytes: usize,
    // A failed attempt cannot advance these high-water marks.
    committed_samples: std::collections::BTreeMap<CellSlotId, u64>,
    pending_live_inputs: Vec<Option<Value>>,
    pending_live_input_bytes: Vec<usize>,
    pending_live_input_retained_bytes: usize,
    replay_pending_snapshot_step: bool,
    latest_live_input_byte_limit: usize,
    durability: ResidentDurabilityPolicy,
    health: ResidentExternalHealth,
    // Selected isolated inputs are prepared before graph evaluation completes.
    // Transfer to the common effect journal once materialization succeeds.
    consuming: std::collections::VecDeque<consumption::Reservation>,
    unresolved: std::collections::VecDeque<(RuntimeEffectId, String)>,
    published_state_hash: u64,
    next_turn: u64,
    next_input: u64,
    input_ledger: RetainedTurnLedger<CapturedInputBatch>,
    receipt_ledger: RetainedTurnLedger<ResidentTurnRecord>,
    outbox: RetainedEffectOutbox<ResidentOutboxPayload>,
    structural_probe: ResidentExternalStructuralProbe,
    published_through_turn: u64,
    last_rejected_turn: Option<TurnId>,
}

/// Capacity and identity reserved before a host packet leaves runtime ingress.
/// Once constructed, ordinary retained-capacity admission cannot fail midway
/// through consumption of that packet.
pub(crate) struct ResidentExternalTurnAdmission {
    sample_versions: std::collections::BTreeMap<CellSlotId, core::num::NonZeroU64>,
    input_permit: Option<LedgerPermit>,
    receipt_permit: LedgerPermit,
    outbox_permit: Option<OutboxPermit>,
    turn: TurnId,
    transaction: TransactionId,
    before_epoch: InstanceEpoch,
}

/// A one-use admission owns the checked values in observation order.
/// A caller cannot swap the packet between admission and capture. Missing
/// paths remain absent so held samples do not become new triggers.
pub(crate) struct AdmittedHostTurn {
    admission: ResidentExternalTurnAdmission,
    values: Vec<Option<Value>>,
}

impl ResidentExternalCoordinator {
    #[cfg(feature = "resident-routing")]
    pub(crate) fn reserve_effect_workspace(&mut self, enabled: bool) {
        self.effect_workspace = enabled.then(|| Vec::with_capacity(self.bound.intent_bound));
    }

    /// Keep a live authority for the whole session. Clones of a revocable
    /// authority must observe the same policy changes as the original.
    pub fn new_live(
        instance: ReactiveInstance,
        artifact: Arc<ProgramArtifact>,
        providers: &RuntimeResourceRegistry,
        authority: &(impl ResidentExternalAuthority + Clone + 'static),
        durability: ResidentDurabilityPolicy,
        limits: ResidentExternalLimits,
    ) -> MResult<Self> {
        let bound = bind_external_requirements(&instance.plan, &artifact, providers, authority)?;
        let mut coordinator = Self::from_bound(
            instance,
            artifact,
            Some(Box::new(authority.clone())),
            ResidentExternalReplayBootstrap::default(),
            bound,
            durability,
            limits,
        )?;
        let trigger_sources = coordinator.trigger_sources()?;
        let driverless_trigger_inputs = coordinator.driverless_trigger_inputs()?;
        let initial_publication_required = (trigger_sources.is_empty()
            && driverless_trigger_inputs.is_empty())
            || (!driverless_trigger_inputs.is_empty()
                && coordinator.instance().plan.has_activation_scopes());
        coordinator.replay_bootstrap = ResidentExternalReplayBootstrap::new(
            initial_publication_required,
            driverless_trigger_inputs,
        );
        // Capture-only inputs are dormant at initial publication. A packet
        // producer cannot be polled to invent a snapshot for the first tick.
        coordinator.replay_bootstrap.deferred_captures =
            coordinator.instance().plan.turn_trigger_inputs.is_empty()
                && !coordinator.bound.observations().is_empty()
                && coordinator
                    .bound
                    .observations()
                    .iter()
                    .all(|o| o.packet_only);
        Ok(coordinator)
    }

    /// Constructs an offline replay coordinator without live providers or
    /// present-day external authorization.
    ///
    /// Replay remains bound to the exact activated artifact and validates all
    /// canonical captured facts, but it performs no provider reads, writes, or
    /// deliveries. Live turns and outbox retries are rejected on this mode.
    pub fn new_replay(
        instance: ReactiveInstance,
        artifact: Arc<ProgramArtifact>,
        replay_bootstrap: ResidentExternalReplayBootstrap,
        durability: ResidentDurabilityPolicy,
        limits: ResidentExternalLimits,
    ) -> MResult<Self> {
        let bound = bind_replay_requirements(&instance.plan, &artifact)?;
        Self::from_bound(
            instance,
            artifact,
            None,
            replay_bootstrap,
            bound,
            durability,
            limits,
        )
    }

    fn from_bound(
        instance: ReactiveInstance,
        artifact: Arc<ProgramArtifact>,
        authority: Option<Box<dyn ResidentExternalAuthority>>,
        replay_bootstrap: ResidentExternalReplayBootstrap,
        bound: BoundResidentExternalPlan,
        durability: ResidentDurabilityPolicy,
        limits: ResidentExternalLimits,
    ) -> MResult<Self> {
        if !matches!(
            durability,
            ResidentDurabilityPolicy::Volatile | ResidentDurabilityPolicy::Retained
        ) {
            return Err(MechError::new(
                UnsupportedResidentDurability { durability },
                None,
            ));
        }
        let live = authority.is_some();
        let publication_locks = PublicationLocks::bind(authority.as_deref())?;
        if artifact.revision() != instance.plan.program_revision {
            return Err(MechError::new(
                ResidentExternalCoordinatorInvalid {
                    reason: "resident instance and external authority artifact revisions differ"
                        .to_owned(),
                },
                None,
            ));
        }
        if bound.observations().len() != instance.plan.inputs.len() {
            return Err(MechError::new(
                ResidentExternalCoordinatorInvalid {
                    reason: "every resident external turn input must be an admitted observation"
                        .to_owned(),
                },
                None,
            ));
        }
        let trigger_inputs = instance
            .plan
            .turn_trigger_inputs
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let observation_inputs = bound
            .observations()
            .iter()
            .map(|observation| observation.input.artifact_slot)
            .collect::<std::collections::BTreeSet<_>>();
        if (replay_bootstrap.deferred_captures
            && (!trigger_inputs.is_empty() || observation_inputs.is_empty()))
            || (!live
                && trigger_inputs.is_empty()
                && !replay_bootstrap.initial_publication_required)
            || (!replay_bootstrap.driverless_trigger_inputs.is_empty()
                && !replay_bootstrap.initial_publication_required
                && instance.plan.has_activation_scopes())
            || replay_bootstrap
                .driverless_trigger_inputs
                .windows(2)
                .any(|inputs| inputs[0] >= inputs[1])
            || replay_bootstrap
                .driverless_trigger_inputs
                .iter()
                .any(|input| !trigger_inputs.contains(input) || !observation_inputs.contains(input))
        {
            return invalid_coordinator("invalid retained replay bootstrap profile");
        }
        let instance_id = instance.id;
        let published_state_hash = instance.published_state_hash();
        let program_revision = instance.plan.program_revision;
        let plan_generation = instance.plan.plan_generation;
        let layout_generation = instance.plan.layout_generation;
        let publication_authority = RuntimeResidentPublicationAuthority { _private: () };
        let latest_live_inputs = vec![None; bound.observations().len()];
        let latest_live_input_bytes = vec![0; bound.observations().len()];
        let published_live_inputs = vec![None; bound.observations().len()];
        let published_live_input_bytes = vec![0; bound.observations().len()];
        let pending_live_inputs = vec![None; bound.observations().len()];
        let pending_live_input_bytes = vec![0; bound.observations().len()];
        let committed_samples = bound
            .observations()
            .iter()
            .filter_map(|o| {
                let slot = o.input.artifact_slot;
                // A versioned arrival must not be paired twice, even when no
                // consumer requires a current data contribution.
                (artifact.sample_producer(slot).is_some()
                    || instance
                        .plan
                        .activation_input_groups()
                        .any(|group| group.contains(&slot)))
                .then_some((slot, 0))
            })
            .collect();
        Ok(Self {
            committed_samples,
            instance: Some(instance),
            #[cfg(feature = "resident-recovery")]
            recovery: None,
            effect_workspace: None,
            publication_authority,
            instance_id,
            program_revision,
            plan_generation,
            layout_generation,
            artifact,
            authority,
            publication_locks,
            replay_loading_phase: if live {
                ResidentExternalReplayLoadingPhase::Complete
            } else if replay_bootstrap.initial_publication_required {
                ResidentExternalReplayLoadingPhase::InitialPublication
            } else if !replay_bootstrap.driverless_trigger_inputs.is_empty() {
                ResidentExternalReplayLoadingPhase::DriverlessBootstrap
            } else {
                ResidentExternalReplayLoadingPhase::Complete
            },
            replay_bootstrap,
            bound,
            latest_live_inputs,
            latest_live_input_bytes,
            latest_live_input_retained_bytes: 0,
            published_live_inputs,
            published_live_input_bytes,
            published_live_input_retained_bytes: 0,
            pending_live_inputs,
            pending_live_input_bytes,
            pending_live_input_retained_bytes: 0,
            replay_pending_snapshot_step: false,
            latest_live_input_byte_limit: limits.input_bytes,
            durability,
            health: ResidentExternalHealth::Healthy,
            consuming: Default::default(),
            unresolved: Default::default(),
            published_state_hash,
            next_turn: 1,
            next_input: 1,
            input_ledger: RetainedTurnLedger::new(limits.input_batches, limits.input_bytes)?,
            receipt_ledger: RetainedTurnLedger::new(limits.receipts, limits.receipt_bytes)?,
            outbox: RetainedEffectOutbox::new(limits.outbox_effects, limits.outbox_bytes)?,
            structural_probe: ResidentExternalStructuralProbe::default(),
            published_through_turn: 0,
            last_rejected_turn: None,
        })
    }

    pub const fn durability(&self) -> ResidentDurabilityPolicy {
        self.durability
    }

    /// Whether the live loader must publish one dormant turn before admitting
    /// provider-backed triggers. Retained replay must persist and restore this
    /// decision because offline bindings intentionally omit provider policy.
    pub const fn initial_publication_required(&self) -> bool {
        self.replay_bootstrap.initial_publication_required
    }

    pub fn replay_bootstrap(&self) -> ResidentExternalReplayBootstrap {
        self.replay_bootstrap.clone()
    }

    pub fn health(&self) -> &ResidentExternalHealth {
        &self.health
    }

    pub fn instance(&self) -> &ReactiveInstance {
        self.instance
            .as_ref()
            .expect("resident instance is present")
    }

    /// Selection changes the next turn's dispatch. Never change the active
    /// implementation under a prepared turn or outstanding delivery.
    #[cfg(feature = "resident-routing")]
    pub(crate) fn select_callback(
        &mut self,
        slot: &str,
        module: &str,
        export: &str,
        incompatible: impl FnOnce(mech_engine::resident::ResidentActivationError) -> MechError,
    ) -> MResult<()> {
        self.ensure_healthy()?;
        if self.has_active_candidate() || self.pending_outbox_count() != 0 {
            return invalid_coordinator(
                "cannot replace a callback during a turn or pending delivery",
            );
        }
        let locks = self.publication_locks.clone();
        let _authorized = self.authorize_publication(&locks)?;
        let mut instance = self.instance.take().expect("resident instance is present");
        let result = instance
            .prepare_callback_selection(slot, module, export)
            .map_err(incompatible)
            .and_then(|choice| {
                #[cfg(feature = "resident-recovery")]
                self.save_selection(&choice)?;
                choice.commit();
                Ok(())
            });
        self.instance = Some(instance);
        result?;
        self.published_state_hash = self.instance().published_state_hash();
        #[cfg(feature = "resident-recovery")]
        self.check_store()?;
        Ok(())
    }

    #[cfg(feature = "resident-routing-source")]
    pub(crate) fn instance_mut(&mut self) -> &mut ReactiveInstance {
        self.instance
            .as_mut()
            .expect("resident instance is present")
    }

    /// Transfers the latest captured snapshot, the last published snapshot,
    /// and staged capture-only replacements across a compatible replacement.
    /// Observation node/slot identities are artifact local, so migration
    /// matches the stable resource request plus its schema and shape, then
    /// re-materializes the value against the candidate schema table. Every
    /// compatible candidate observation inherits that same authoritative
    /// value, including duplicates introduced by the candidate. Observations
    /// with a newly introduced source identity remain unseeded and will read
    /// their provider on first use.
    #[cfg(feature = "resident-routing-source")]
    pub(crate) fn preserve_compatible_live_inputs_from(
        &mut self,
        previous: &ResidentExternalCoordinator,
    ) -> MResult<()> {
        let replacements = self.compatible_live_input_replacements_from(
            previous,
            &previous.latest_live_inputs,
            "live input snapshot",
        )?;
        self.install_live_input_replacements(replacements)?;
        let published_replacements = self.compatible_live_input_replacements_from(
            previous,
            &previous.published_live_inputs,
            "published input snapshot",
        )?;
        self.install_published_live_input_replacements(published_replacements)?;
        let pending_replacements = self.compatible_live_input_replacements_from(
            previous,
            &previous.pending_live_inputs,
            "pending live input snapshot",
        )?;
        self.install_pending_live_input_replacements(pending_replacements)?;
        for (slot, version) in &mut self.committed_samples {
            let producer = self.artifact.sample_producer(*slot);
            if let Some((_, prior)) = previous.committed_samples.iter().find(|(old, _)| {
                previous.artifact.sample_producer(**old) == producer
                    && self.bound.observations().iter().any(|target| {
                        target.input.artifact_slot == *slot
                            && previous.bound.observations().iter().any(|source| {
                                source.input.artifact_slot == **old
                                    && observations_share_host_source(source, target)
                            })
                    })
            }) {
                *version = *prior;
            }
        }
        Ok(())
    }

    #[cfg(feature = "resident-routing-source")]
    pub(crate) fn refresh_output_projections(
        &mut self,
        targets: &std::collections::BTreeSet<CellSlotId>,
        candidate_owned_states: &std::collections::BTreeSet<CellSlotId>,
    ) -> Result<(), ResidentExecutionError> {
        let inputs = self
            .bound
            .observations()
            .iter()
            .zip(&self.published_live_inputs)
            .filter_map(|(observation, value)| {
                Some(CapturedValueInput {
                    slot: observation.input.slot,
                    value: value.as_ref()?,
                })
            })
            .collect::<Vec<_>>();
        let instance = self
            .instance
            .as_mut()
            .expect("resident instance is present");
        instance.refresh_replacement_projections(
            &self.artifact,
            targets,
            &inputs,
            candidate_owned_states,
        )?;
        // Migration changes the published snapshot without creating a turn.
        // The next rejected receipt must describe that same snapshot.
        self.published_state_hash = instance.published_state_hash();
        Ok(())
    }

    #[cfg(feature = "resident-routing-source")]
    fn compatible_live_input_replacements_from(
        &self,
        previous: &ResidentExternalCoordinator,
        previous_inputs: &[Option<Value>],
        snapshot_name: &str,
    ) -> MResult<Vec<(usize, Value, usize)>> {
        let mut replacements = Vec::new();
        for (target_ordinal, target) in self.bound.observations().iter().enumerate() {
            let Some(value) = previous.bound.observations().iter().enumerate().find_map(
                |(source_ordinal, source)| {
                    observations_share_snapshot(source, target)
                        .then(|| previous_inputs.get(source_ordinal)?.as_ref())
                        .flatten()
                },
            ) else {
                continue;
            };
            let migrated = self
                .rebind_observation_value(target, value)
                .map_err(|error| {
                    invalid_value(format!(
                        "{snapshot_name} is incompatible with the replacement: {error:?}"
                    ))
                })?;
            let retained_bytes =
                retained_input_value_bytes(&migrated, migrated.shape(), self.artifact.schemas())?;
            replacements.push((target_ordinal, migrated, retained_bytes));
        }
        Ok(replacements)
    }

    #[cfg(feature = "resident_external_test_support")]
    #[doc(hidden)]
    pub fn set_next_epoch_for_benchmark(&mut self, next: u64) {
        self.instance
            .as_mut()
            .expect("resident instance is present")
            .set_next_epoch_for_test(next);
    }

    pub fn input_facts(&self) -> impl Iterator<Item = (LedgerSequence, &CapturedInputBatch)> {
        self.input_ledger.iter()
    }

    pub fn receipts(&self) -> impl Iterator<Item = (LedgerSequence, &ResidentTurnRecord)> {
        self.receipt_ledger.iter()
    }

    pub fn outbox(&self) -> impl Iterator<Item = &OwnedEffectIntent<ResidentOutboxPayload>> {
        self.outbox.iter()
    }

    pub fn pending_delivery(&self) -> Option<super::ResidentPendingDelivery<'_>> {
        let front = self.outbox.front()?;
        Some(super::ResidentPendingDelivery {
            id: resident_effect_id(self.instance_id, front.id.turn_id, front.id.ordinal),
            idempotency_key: &front.idempotency_key,
            attempts: front.payload.attempts,
            uncertain: front.payload.uncertain,
            last_failure: front.payload.last_failure,
        })
    }

    #[cfg(feature = "resident-routing")]
    pub(in crate::runtime::program) fn needs_recovery(&self) -> bool {
        self.health != ResidentExternalHealth::Healthy || self.outbox.front().is_some()
    }

    pub fn pending_outbox_count(&self) -> usize {
        self.outbox.iter().count()
    }

    pub fn has_active_candidate(&self) -> bool {
        self.instance().has_active_candidate()
    }

    pub fn input_sources(&self) -> MResult<Box<[crate::RuntimeHostInputSource]>> {
        let mut sources = std::collections::BTreeSet::new();
        for observation in self.bound.observations() {
            let binding = observation.provider_binding.as_ref().ok_or_else(|| {
                invalid_value("live observation has no provider binding".to_owned())
            })?;
            let request = RuntimeResourceReadRequest {
                base_uri: observation.request.base_uri.clone(),
                path: observation.request.path.clone(),
                context_name: observation.request.context_name.clone(),
            };
            if binding.observation_requires_input_driver(&request)? {
                sources.insert(crate::RuntimeHostInputSource::new(
                    request.base_uri,
                    request.path,
                )?);
            }
        }
        Ok(sources.into_iter().collect::<Vec<_>>().into_boxed_slice())
    }

    pub fn trigger_sources(&self) -> MResult<Box<[crate::RuntimeHostInputSource]>> {
        let triggers = self
            .instance()
            .plan
            .turn_trigger_inputs
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let mut sources = std::collections::BTreeSet::new();
        for observation in self.bound.observations() {
            if !triggers.contains(&observation.input.artifact_slot) {
                continue;
            }
            let binding = observation.provider_binding.as_ref().ok_or_else(|| {
                invalid_value("live observation has no provider binding".to_owned())
            })?;
            let request = RuntimeResourceReadRequest {
                base_uri: observation.request.base_uri.clone(),
                path: observation.request.path.clone(),
                context_name: observation.request.context_name.clone(),
            };
            if binding.observation_requires_input_driver(&request)? {
                sources.insert(crate::RuntimeHostInputSource::new(
                    request.base_uri,
                    request.path,
                )?);
            }
        }
        Ok(sources.into_iter().collect::<Vec<_>>().into_boxed_slice())
    }

    fn driverless_trigger_inputs(&self) -> MResult<Box<[CellSlotId]>> {
        let triggers = self
            .instance()
            .plan
            .turn_trigger_inputs
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let mut driverless = std::collections::BTreeSet::new();
        for observation in self.bound.observations() {
            if !triggers.contains(&observation.input.artifact_slot) {
                continue;
            }
            let binding = observation.provider_binding.as_ref().ok_or_else(|| {
                invalid_value("live observation has no provider binding".to_owned())
            })?;
            let request = RuntimeResourceReadRequest {
                base_uri: observation.request.base_uri.clone(),
                path: observation.request.path.clone(),
                context_name: observation.request.context_name.clone(),
            };
            if !binding.observation_requires_input_driver(&request)? {
                driverless.insert(observation.input.artifact_slot);
            }
        }
        Ok(driverless
            .into_iter()
            .collect::<Vec<_>>()
            .into_boxed_slice())
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn has_driverless_trigger_observation(&self) -> MResult<bool> {
        Ok(!self.replay_bootstrap.driverless_trigger_inputs.is_empty())
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn sample_host_updates(
        &mut self,
        updates: &[crate::RuntimeHostInputUpdate],
    ) -> MResult<()> {
        self.ensure_live_bindings()?;
        let values = self.bind_host_updates(updates)?;
        let mut replacements = Vec::new();
        for (ordinal, value) in values.into_iter().enumerate() {
            let Some(value) = value else { continue };
            let retained_bytes =
                retained_input_value_bytes(&value, value.shape(), self.artifact.schemas())?;
            replacements.push((ordinal, value, retained_bytes));
        }
        self.install_pending_live_input_replacements(replacements)
    }

    #[cfg(any(feature = "resident-routing-source", feature = "resident-recovery"))]
    fn install_live_input_replacements(
        &mut self,
        replacements: Vec<(usize, Value, usize)>,
    ) -> MResult<()> {
        let retained_bytes = live_input_retained_bytes_after_replacements(
            self.latest_live_input_retained_bytes,
            &self.latest_live_input_bytes,
            replacements
                .iter()
                .map(|(ordinal, _, retained_bytes)| (*ordinal, *retained_bytes)),
            self.latest_live_input_byte_limit,
        )?;
        for (ordinal, value, replacement_bytes) in replacements {
            self.latest_live_inputs[ordinal] = Some(value);
            self.latest_live_input_bytes[ordinal] = replacement_bytes;
        }
        self.latest_live_input_retained_bytes = retained_bytes;
        Ok(())
    }

    #[cfg(feature = "resident-routing")]
    fn install_pending_live_input_replacements(
        &mut self,
        replacements: Vec<(usize, Value, usize)>,
    ) -> MResult<()> {
        let effective_bytes = self
            .latest_live_input_bytes
            .iter()
            .zip(&self.pending_live_inputs)
            .zip(&self.pending_live_input_bytes)
            .map(|((latest, pending), pending_bytes)| {
                if pending.is_some() {
                    *pending_bytes
                } else {
                    *latest
                }
            })
            .collect::<Vec<_>>();
        let effective_retained_bytes =
            effective_bytes.iter().try_fold(0usize, |total, bytes| {
                total
                    .checked_add(*bytes)
                    .ok_or_else(|| invalid_value("live input snapshot byte accounting".to_owned()))
            })?;
        live_input_retained_bytes_after_replacements(
            effective_retained_bytes,
            &effective_bytes,
            replacements
                .iter()
                .map(|(ordinal, _, retained_bytes)| (*ordinal, *retained_bytes)),
            self.latest_live_input_byte_limit,
        )?;
        let pending_retained_bytes = live_input_retained_bytes_after_replacements(
            self.pending_live_input_retained_bytes,
            &self.pending_live_input_bytes,
            replacements
                .iter()
                .map(|(ordinal, _, retained_bytes)| (*ordinal, *retained_bytes)),
            self.latest_live_input_byte_limit,
        )?;
        for (ordinal, value, replacement_bytes) in replacements {
            self.pending_live_inputs[ordinal] = Some(value);
            self.pending_live_input_bytes[ordinal] = replacement_bytes;
        }
        self.pending_live_input_retained_bytes = pending_retained_bytes;
        Ok(())
    }

    #[cfg(any(feature = "resident-routing-source", feature = "resident-recovery"))]
    fn install_published_live_input_replacements(
        &mut self,
        replacements: Vec<(usize, Value, usize)>,
    ) -> MResult<()> {
        let retained_bytes = live_input_retained_bytes_after_replacements(
            self.published_live_input_retained_bytes,
            &self.published_live_input_bytes,
            replacements
                .iter()
                .map(|(ordinal, _, retained_bytes)| (*ordinal, *retained_bytes)),
            self.latest_live_input_byte_limit,
        )?;
        for (ordinal, value, replacement_bytes) in replacements {
            self.published_live_inputs[ordinal] = Some(value);
            self.published_live_input_bytes[ordinal] = replacement_bytes;
        }
        self.published_live_input_retained_bytes = retained_bytes;
        Ok(())
    }

    #[cfg(feature = "resident-routing")]
    fn has_pending_live_inputs(&self) -> bool {
        self.pending_live_inputs.iter().any(Option::is_some)
    }

    fn clear_pending_live_inputs(&mut self) {
        self.pending_live_inputs.fill(None);
        self.pending_live_input_bytes.fill(0);
        self.pending_live_input_retained_bytes = 0;
    }

    pub const fn structural_probe(&self) -> ResidentExternalStructuralProbe {
        self.structural_probe
    }

    /// Releases the oldest retained input batch and transfers ownership to the
    /// caller for checkpointing, replication, or archival.
    pub fn release_next_input_batch(&mut self) -> Option<(LedgerSequence, CapturedInputBatch)> {
        self.input_ledger.pop_front()
    }

    /// Releases the oldest retained receipt and transfers ownership to the
    /// caller. Release order is the ledger's canonical FIFO order.
    pub fn release_next_receipt(&mut self) -> Option<(LedgerSequence, ResidentTurnRecord)> {
        self.receipt_ledger.pop_front()
    }

    pub fn execute_turn(&mut self) -> MResult<ResidentExternalTurnOutcome> {
        self.ensure_live_bindings()?;
        let admission = self.reserve_live_turn()?;
        self.execute_live_turn(
            None,
            admission,
            ResidentExternalTurnMode::Ordinary,
            false,
            |_| Ok(()),
        )
    }

    /// Executes one live turn while using owned ingress values for matching
    /// observations. Values absent from the update set retain the last accepted
    /// input snapshot; providers seed only observations that have not yet
    /// appeared in an accepted batch. This keeps queue order authoritative and
    /// prevents a future provider snapshot from leaking across the dequeue
    /// boundary.
    pub fn execute_turn_with_host_updates(
        &mut self,
        updates: &[crate::RuntimeHostInputUpdate],
    ) -> MResult<ResidentExternalTurnOutcome> {
        let admission = self.admit_host_turn(updates)?;
        self.execute_admitted_host_turn(admission, |_| Ok(()))
    }

    pub(crate) fn admit_host_turn(
        &mut self,
        updates: &[crate::RuntimeHostInputUpdate],
    ) -> MResult<AdmittedHostTurn> {
        self.admit_host_samples(updates, None)
    }

    pub(crate) fn admit_host_samples(
        &mut self,
        updates: &[crate::RuntimeHostInputUpdate],
        versions: Option<&std::collections::BTreeMap<crate::RuntimeHostInputSource, u64>>,
    ) -> MResult<AdmittedHostTurn> {
        self.ensure_live_bindings()?;
        let values = self.bind_host_updates(updates)?;
        let mut admission = self.reserve_live_turn()?;
        if let Some(versions) = versions.filter(|v| !v.is_empty()) {
            for (source, &version) in versions {
                for (ordinal, observation) in self.bound.observations().iter().enumerate() {
                    let slot = observation.input.artifact_slot;
                    if self.committed_samples.contains_key(&slot)
                        && values[ordinal].is_some()
                        && source.base_uri() == observation.request.base_uri
                        && source.path() == observation.request.path
                        && let Some(version) = core::num::NonZeroU64::new(version)
                    {
                        admission.sample_versions.insert(slot, version);
                    }
                }
            }
        }
        Ok(AdmittedHostTurn { admission, values })
    }

    pub(crate) fn execute_admitted_host_turn<F>(
        &mut self,
        host: AdmittedHostTurn,
        prepublication: F,
    ) -> MResult<ResidentExternalTurnOutcome>
    where
        F: FnOnce(&PreparedResidentTurn<'_>) -> MResult<()>,
    {
        self.execute_live_turn(
            Some(&host.values),
            host.admission,
            ResidentExternalTurnMode::Ordinary,
            true,
            prepublication,
        )
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn execute_admitted_initial_turn<F>(
        &mut self,
        admission: ResidentExternalTurnAdmission,
        prepublication: F,
    ) -> MResult<ResidentExternalTurnOutcome>
    where
        F: FnOnce(&PreparedResidentTurn<'_>) -> MResult<()>,
    {
        self.execute_live_turn(
            None,
            admission,
            ResidentExternalTurnMode::InitialPublication,
            false,
            prepublication,
        )
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn execute_admitted_provider_turn<F>(
        &mut self,
        admission: ResidentExternalTurnAdmission,
        prepublication: F,
    ) -> MResult<ResidentExternalTurnOutcome>
    where
        F: FnOnce(&PreparedResidentTurn<'_>) -> MResult<()>,
    {
        self.execute_live_turn(
            None,
            admission,
            ResidentExternalTurnMode::DriverlessBootstrap,
            false,
            prepublication,
        )
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn execute_admitted_step_turn<F>(
        &mut self,
        admission: ResidentExternalTurnAdmission,
        prepublication: F,
    ) -> MResult<ResidentExternalTurnOutcome>
    where
        F: FnOnce(&PreparedResidentTurn<'_>) -> MResult<()>,
    {
        let consumes_pending_inputs = self.has_pending_live_inputs();
        let mode = if consumes_pending_inputs {
            ResidentExternalTurnMode::ExplicitSnapshotStep
        } else {
            ResidentExternalTurnMode::ExplicitStep
        };
        self.execute_live_turn(
            Some(&[]),
            admission,
            mode,
            consumes_pending_inputs,
            prepublication,
        )
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn execute_admitted_continuation_turn<F>(
        &mut self,
        admission: ResidentExternalTurnAdmission,
        prepublication: F,
    ) -> MResult<ResidentExternalTurnOutcome>
    where
        F: FnOnce(&PreparedResidentTurn<'_>) -> MResult<()>,
    {
        // `Some(&[])` deliberately captures from the last accepted host
        // snapshot. A continuation belongs to that accepted input turn and
        // must not read a provider value whose packet is still queued.
        self.execute_live_turn(
            Some(&[]),
            admission,
            ResidentExternalTurnMode::ContinuationDrain,
            false,
            prepublication,
        )
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn admit_turn(&mut self) -> MResult<ResidentExternalTurnAdmission> {
        self.ensure_live_bindings()?;
        self.reserve_live_turn()
    }

    /// Resolve geometry in the target schema's own dimension environment.
    /// The planning value seeds activation geometry; only Turn declarations
    /// permit later observations to differ from that seed.
    fn rebind_observation_value(
        &self,
        observation: &super::BoundResidentObservation,
        value: &Value,
    ) -> MResult<Value> {
        let plan = &self.instance().plan;
        let target = plan
            .slots
            .iter()
            .find(|slot| slot.artifact_id == observation.input.artifact_slot)
            .ok_or_else(|| invalid_value("observation slot is unavailable".to_owned()))?;
        let schema = self
            .artifact
            .schemas()
            .get(observation.input.schema)
            .ok_or_else(|| invalid_value("observation schema is unavailable".to_owned()))?;
        if target.schema != observation.input.schema
            || target.schema_key != observation.input.schema_key
            || target.shape != observation.input.shape
            || schema.key() != observation.input.schema_key
        {
            return Err(invalid_value(
                "observation differs from its activated slot".to_owned(),
            ));
        }
        let source_schemas = value
            .schemas()
            .ok_or_else(|| invalid_value("observation value has no schema owner".to_owned()))?;
        let source_schema = value.validate_against(&source_schemas).map_err(|error| {
            invalid_value(format!("observation snapshot is invalid: {error:?}"))
        })?;
        // Closed Strings with the exact current schema and shape need no
        // dimension solve. Use the activation's existing schema owner.
        if schema.body() == &mech_core::SchemaBody::String
            && schema.dimension_parameters().is_empty()
            && source_schema.key() == schema.key()
            && value.shape() == &target.shape
            && plan
                .schemas()
                .get(target.schema)
                .is_some_and(|entry| entry.key() == schema.key())
        {
            return value
                .rebind_with_context(
                    target.schema,
                    &target.shape,
                    &plan.snapshot_validation_context(),
                )
                .map_err(|error| {
                    invalid_value(format!(
                        "observation payload does not match its declared schema: {error:?}"
                    ))
                });
        }
        let actual_body = source_schema.closed_body(value.shape())?;
        let shape =
            mech_core::shape_for_schema_components(schema, &[(schema.body(), actual_body)], None)
                .map_err(|error| {
                invalid_value(format!(
                    "observation geometry does not satisfy its declared schema: {error:?}"
                ))
            })?;
        if (target.activation_fixed_shape && shape != target.shape)
            || !mech_core::shape_change_allowed(schema, &target.shape, &shape)
        {
            return Err(invalid_value(
                "observation changes fixed activation geometry".to_owned(),
            ));
        }
        value
            .rebind(observation.input.schema, &shape, self.artifact.schemas())
            .map_err(|error| {
                invalid_value(format!(
                    "observation payload does not match its declared schema: {error:?}"
                ))
            })
    }

    fn bind_host_updates(
        &self,
        updates: &[crate::RuntimeHostInputUpdate],
    ) -> MResult<Vec<Option<Value>>> {
        #[cfg(feature = "runtime_bench_probes")]
        let _phase = enter(Phase::Validation);
        let observations = self.bound.observations();
        let mut values = vec![None; observations.len()];
        let mut sources = std::collections::BTreeSet::new();
        for update in updates {
            if !sources.insert(&update.source) {
                return invalid_coordinator("host input repeats an activated source value");
            }
            let mut matching = observations
                .iter()
                .enumerate()
                .filter(|(_, observation)| {
                    update.source.base_uri() == observation.request.base_uri
                        && update.source.path() == observation.request.path
                })
                .peekable();
            if matching.peek().is_none() {
                return invalid_coordinator("host input does not match an activated observation");
            }
            update.value.validate_finite()?;
            let value = update.value.clone().into_value()?;
            for (ordinal, observation) in matching {
                // Several ports can observe the same source. Validate each
                // declared schema, including its current shape and lifetime.
                values[ordinal] = Some(
                    self.rebind_observation_value(observation, &value)
                        .map_err(|error| {
                            invalid_value(format!(
                                "host input does not match its activated schema: {error:?}"
                            ))
                        })?,
                );
            }
        }
        Ok(values)
    }

    /// Replays one canonical recorded turn attempt.
    ///
    /// The receipt is the decision authority. Accepted records execute and
    /// must reproduce the complete receipt exactly. Rejected records preserve
    /// the recorded decision; post-materialization rejections prepare and
    /// abort the deterministic resident candidate only to authenticate their
    /// effect evidence, without invoking providers or publishing. Input-only
    /// replay is intentionally unsupported because it cannot preserve
    /// rejection decisions.
    pub fn execute_replay_batch(
        &mut self,
        batch: Option<&CapturedInputBatch>,
        record: &ResidentTurnRecord,
    ) -> MResult<ResidentExternalTurnOutcome> {
        self.execute_replay_attempt(batch.cloned(), record.clone())
    }

    fn reserve_live_turn(&mut self) -> MResult<ResidentExternalTurnAdmission> {
        self.ensure_healthy()?;
        if let Some(pending) = self.pending_delivery().filter(|p| p.uncertain) {
            return Err(invalid_value(format!(
                "delivery of {} is uncertain; resolve the outbox before another turn",
                pending.id
            )));
        }
        self.authorize_turn()?;
        let before_epoch = self.instance().published_epoch();
        let input_permit = if self.bound.observations().is_empty() {
            None
        } else {
            Some(self.input_ledger.reserve(self.input_estimate())?)
        };
        let receipt_permit = self.receipt_ledger.reserve(self.receipt_estimate())?;
        let outbox_permit = self.reserve_outbox()?;
        let turn = self.allocate_turn()?;
        let transaction = resident_transaction_id(self.instance_id, turn);
        Ok(ResidentExternalTurnAdmission {
            sample_versions: Default::default(),
            input_permit,
            receipt_permit,
            outbox_permit,
            turn,
            transaction,
            before_epoch,
        })
    }

    fn turn_error(&self, turn: TurnId, error: ResidentExecutionError) -> MechError {
        if let ResidentExecutionError::MissingCurrentSample { slot } = &error
            && let Some((module, event)) = self.artifact.sample_producer(*slot)
        {
            return invalid_value(format!(
                "attempt {} requires :fresh({event}) from {module}",
                turn.get()
            ));
        }
        resident_execution_error(error)
    }

    // Versions arrive only through the one-use admission or the exact
    // recorded batch. Held snapshot rows are never evidence for a turn.
    fn checked_samples(
        &mut self,
        turn: TurnId,
        facts: impl Iterator<Item = (CellSlotId, bool, Option<core::num::NonZeroU64>)> + Clone,
    ) -> MResult<Vec<(CellSlotId, u64)>> {
        let mut updates = Vec::new();
        if !self.committed_samples.is_empty() {
            for (slot, triggered, version) in facts.clone() {
                if !triggered {
                    continue;
                }
                let Some(&committed) = self.committed_samples.get(&slot) else {
                    continue;
                };
                let producer = self.artifact.sample_producer(slot);
                if producer.is_none() || self.artifact.sample_at_use(slot) {
                    // A repeated occurrence cannot start an arm, including an
                    // arm with no protected uses. A plain packet can still
                    // take an unprotected branch. The selected consumer alone
                    // checks for missing live evidence.
                    if let Some(version) = version {
                        if version.get() <= committed {
                            let port = producer.map_or_else(
                                || format!("input {}", slot.get()),
                                |(module, event)| format!(":fresh({event}) from {module}"),
                            );
                            return Err(invalid_value(format!(
                                "attempt {} repeats {port} version {version} after committed version {committed}",
                                turn.get()
                            )));
                        }
                        updates.push((slot, version.get()));
                    }
                    continue;
                }
                self.structural_probe.live_sample_checks =
                    self.structural_probe.live_sample_checks.saturating_add(1);
                let Some(version) = version.filter(|v| v.get() > committed) else {
                    let (module, event) = self
                        .artifact
                        .sample_producer(slot)
                        .expect("checked producer");
                    return Err(invalid_value(format!(
                        "attempt {} requires :fresh({event}) from {module}, received {} after committed version {committed}",
                        turn.get(),
                        version.map_or_else(|| "no version".into(), |v| format!("version {v}"))
                    )));
                };
                updates.push((slot, version.get()));
            }
        }
        // Verify all joint obligations against the same admitted batch.
        // A held snapshot cannot stand in for an absent member. Nothing
        // advances the committed versions until the transaction publishes.
        if !self
            .committed_samples
            .keys()
            .any(|slot| self.artifact.sample_activation(*slot).is_some())
        {
            return Ok(updates);
        }
        let triggers = facts
            .filter_map(|(id, active, _)| active.then_some(id))
            .collect::<std::collections::BTreeSet<_>>();
        let active = self
            .instance()
            .plan
            .activation_input_groups()
            .filter(|group| group.iter().any(|id| triggers.contains(id)))
            .flat_map(|group| {
                group
                    .iter()
                    .filter_map(|id| self.artifact.sample_activation(*id))
            })
            .collect::<std::collections::BTreeSet<_>>();
        if !active.is_empty() {
            updates.sort_unstable_by_key(|(slot, _)| *slot);
            for &slot in self.committed_samples.keys() {
                if !self.artifact.sample_at_use(slot)
                    && let Some(activation) = self.artifact.sample_activation(slot)
                    && active.contains(&activation)
                    && updates.binary_search_by_key(&slot, |(id, _)| *id).is_err()
                {
                    let (_, origin) = self
                        .artifact
                        .sample_producer(slot)
                        .expect("checked producer");
                    return Err(invalid_value(format!(
                        "attempt {} requires :fresh({origin}) on {}/{}",
                        turn.get(),
                        activation.0,
                        activation.1,
                    )));
                }
            }
        }
        Ok(updates)
    }

    fn execute_live_turn<F>(
        &mut self,
        host_updates: Option<&[Option<Value>]>,
        admission: ResidentExternalTurnAdmission,
        mode: ResidentExternalTurnMode,
        consumes_pending_inputs: bool,
        prepublication: F,
    ) -> MResult<ResidentExternalTurnOutcome>
    where
        F: FnOnce(&PreparedResidentTurn<'_>) -> MResult<()>,
    {
        #[cfg(feature = "runtime_bench_probes")]
        let capture_phase = enter(Phase::Validation);
        let ResidentExternalTurnAdmission {
            sample_versions,
            input_permit,
            receipt_permit,
            outbox_permit,
            turn,
            transaction,
            before_epoch,
        } = admission;

        // An explicit step may precede the first packet of every
        // alternative. There is no provider observation to record yet.
        let input_permit = input_permit.filter(|_| !self.no_input_batch(mode));
        let (batch, input_evidence) = if let Some(input_permit) = input_permit {
            let batch = match self.capture_with_providers(host_updates, mode, &sample_versions) {
                Ok(batch) => batch,
                Err(failure) => {
                    let evidence = if let Some(prefix) = failure.captured_prefix {
                        let retained_bytes = match live_input_retained_bytes_after_replacements(
                            self.latest_live_input_retained_bytes,
                            &self.latest_live_input_bytes,
                            prefix.facts.iter().enumerate().map(|(i, fact)| {
                                (self.fact_ordinal(i, fact.slot), fact.retained_bytes)
                            }),
                            self.latest_live_input_byte_limit,
                        ) {
                            Ok(retained_bytes) => retained_bytes,
                            Err(error) => {
                                drop(input_permit);
                                drop(outbox_permit);
                                return self.append_rejected(
                                    receipt_permit,
                                    turn,
                                    transaction,
                                    TurnEvidence::default(),
                                    before_epoch,
                                    mode,
                                    TurnFailurePhase::InputInstallation,
                                    error,
                                );
                            }
                        };
                        let evidence = match self.append_live_input(input_permit, &prefix) {
                            Ok(evidence) => evidence,
                            Err(error) => {
                                drop(outbox_permit);
                                return self.append_rejected(
                                    receipt_permit,
                                    turn,
                                    transaction,
                                    TurnEvidence::default(),
                                    before_epoch,
                                    mode,
                                    TurnFailurePhase::Recording,
                                    error,
                                );
                            }
                        };
                        self.install_live_inputs(&prefix)?;
                        debug_assert_eq!(self.latest_live_input_retained_bytes, retained_bytes);
                        evidence
                    } else {
                        drop(input_permit);
                        TurnEvidence::default()
                    };
                    drop(outbox_permit);
                    return self.append_rejected(
                        receipt_permit,
                        turn,
                        transaction,
                        evidence,
                        before_epoch,
                        mode,
                        TurnFailurePhase::InputInstallation,
                        failure.error,
                    );
                }
            };
            let evidence = match self.append_live_input(input_permit, &batch) {
                Ok(evidence) => evidence,
                Err(error) => {
                    drop(outbox_permit);
                    return self.append_rejected(
                        receipt_permit,
                        turn,
                        transaction,
                        TurnEvidence::default(),
                        before_epoch,
                        mode,
                        TurnFailurePhase::Recording,
                        error,
                    );
                }
            };
            self.install_live_inputs(&batch)?;
            if consumes_pending_inputs {
                self.clear_pending_live_inputs();
            }
            (Some(batch), evidence)
        } else {
            if host_updates.is_some_and(|updates| !updates.is_empty()) {
                drop(outbox_permit);
                return self.append_rejected(
                    receipt_permit,
                    turn,
                    transaction,
                    TurnEvidence::default(),
                    before_epoch,
                    mode,
                    TurnFailurePhase::InputInstallation,
                    invalid_value("input-free resident turn received host updates".to_owned()),
                );
            }
            (None, TurnEvidence::default())
        };

        let facts = batch.iter().flat_map(|batch| &batch.facts);
        let samples = match self.checked_samples(
            turn,
            facts.clone().map(|f| (f.slot, f.trigger, f.sample_version)),
        ) {
            Ok(samples) => samples,
            Err(error) => {
                drop(outbox_permit);
                return self.append_rejected(
                    receipt_permit,
                    turn,
                    transaction,
                    input_evidence,
                    before_epoch,
                    mode,
                    TurnFailurePhase::Execution,
                    error,
                );
            }
        };
        let inputs = self.turn_inputs_from(
            facts
                .clone()
                .map(|fact| (fact.node, fact.slot, &fact.value)),
        );
        let activation_triggers = facts
            .filter(|fact| fact.trigger)
            .map(|fact| fact.slot)
            .collect::<Vec<_>>();
        #[cfg(feature = "runtime_bench_probes")]
        drop(capture_phase);
        let mut instance = self.instance.take().expect("resident instance is present");
        let result = (|| {
            let mut input_error = None;
            let authority = self.publication_authority;
            let prepared = prepare_resident_turn(
                &authority,
                &samples,
                &mut instance,
                mode,
                &inputs,
                &activation_triggers,
                &mut |ordinal| match self.consume(turn, ordinal) {
                    Ok(reply) => Some(reply),
                    Err(error) => {
                        input_error = Some(error);
                        None
                    }
                },
            );
            let prepared_turn = match prepared {
                Ok(prepared) => prepared,
                Err(error) => {
                    drop(outbox_permit);
                    let phase = if input_error.is_some() {
                        // The graph has not finished or materialized an effect batch.
                        TurnFailurePhase::Execution
                    } else if matches!(
                        error,
                        ResidentExecutionError::Integrity { .. }
                            | ResidentExecutionError::LexicalIntegrity { .. }
                    ) {
                        TurnFailurePhase::Integrity
                    } else {
                        TurnFailurePhase::Execution
                    };
                    return self.append_rejected(
                        receipt_permit,
                        turn,
                        transaction,
                        input_evidence,
                        before_epoch,
                        mode,
                        phase,
                        input_error.unwrap_or_else(|| self.turn_error(turn, error)),
                    );
                }
            };

            self.prepare_and_publish(
                prepared_turn,
                &samples,
                turn,
                transaction,
                input_evidence,
                receipt_permit,
                outbox_permit,
                mode,
                prepublication,
            )
        })();
        let (fired, guards, snapshots) = instance.take_activation_counts();
        self.structural_probe.activation_snapshots = self
            .structural_probe
            .activation_snapshots
            .saturating_add(snapshots);
        self.structural_probe.activation_firings = self
            .structural_probe
            .activation_firings
            .saturating_add(fired);
        self.structural_probe.activation_guards = self
            .structural_probe
            .activation_guards
            .saturating_add(guards);
        self.structural_probe.live_sample_checks = self
            .structural_probe
            .live_sample_checks
            .saturating_add(instance.take_sample_checks());
        self.instance = Some(instance);
        // Also unwind an internal error before a receipt could be created.
        if let Some(error) = self.cancel_consumption(turn) {
            return Err(error);
        }
        result
    }

    fn captured_turn_inputs<'a>(
        &self,
        batch: Option<&'a CapturedInputBatch>,
    ) -> Vec<CapturedValueInput<'a>> {
        self.turn_inputs_from(
            batch
                .iter()
                .flat_map(|batch| batch.facts.iter())
                .map(|fact| (fact.node, fact.slot, &fact.value)),
        )
    }

    fn turn_inputs_from<'a>(
        &self,
        facts: impl Iterator<Item = (NodeId, CellSlotId, &'a Value)>,
    ) -> Vec<CapturedValueInput<'a>> {
        facts
            .map(|(node, slot, value)| CapturedValueInput {
                slot: self
                    .bound
                    .observations()
                    .iter()
                    .find(|observation| {
                        observation.node == node && observation.input.artifact_slot == slot
                    })
                    .expect("captured input matches its bound observation")
                    .input
                    .slot,
                value,
            })
            .collect()
    }

    fn execute_replay_attempt(
        &mut self,
        batch: Option<CapturedInputBatch>,
        record: ResidentTurnRecord,
    ) -> MResult<ResidentExternalTurnOutcome> {
        self.ensure_healthy()?;
        if self.authority.is_some() {
            return invalid_coordinator("recorded replay requires an offline coordinator");
        }
        if self.replay_loading_phase == ResidentExternalReplayLoadingPhase::Failed {
            return invalid_coordinator(
                "recorded replay cannot continue after a rejected loading turn",
            );
        }
        let batch = batch
            .map(|batch| self.validate_replay_batch(batch, record.body.mode))
            .transpose()?;
        self.validate_replay_record(batch.as_ref(), &record)?;
        self.validate_rejected_materialized_effect_evidence(batch.as_ref(), &record)?;

        let input_permit = batch
            .as_ref()
            .map(|batch| {
                self.input_ledger.reserve(RecordEstimate {
                    records: 1,
                    bytes: batch.retained_bytes(),
                })
            })
            .transpose()?;
        let mut estimate = self.receipt_estimate();
        estimate.bytes = estimate
            .bytes
            .max(crate::turn_record::AccountedRecord::retained_bytes(&record));
        let receipt_permit = self.receipt_ledger.reserve(estimate)?;
        let turn = TurnId::new(self.next_turn).ok_or_else(sequence_exhausted)?;
        let next_turn = self
            .next_turn
            .checked_add(1)
            .ok_or_else(sequence_exhausted)?;
        let next_input = batch
            .as_ref()
            .map(|batch| {
                batch
                    .range
                    .last()
                    .get()
                    .checked_add(1)
                    .ok_or_else(sequence_exhausted)
            })
            .transpose()?;
        let transaction = resident_transaction_id(self.instance_id, turn);
        let prepared_input = input_permit
            .zip(batch.as_ref())
            .map(|(permit, batch)| self.input_ledger.prepare_append(permit, batch.clone()))
            .transpose()?;
        let prepared_receipt = self
            .receipt_ledger
            .prepare_append(receipt_permit, record.clone())?;

        match record.header.status {
            TurnRecordStatus::Rejected => {
                let failure = record
                    .header
                    .failure
                    .as_ref()
                    .expect("validated rejected replay receipt")
                    .clone();
                let phase = failure.phase;
                if let Some(prepared) = prepared_input {
                    self.append_prepared_input(prepared);
                }
                if let Some(batch) = batch.as_ref() {
                    self.remember_live_inputs(batch);
                    self.discard_unpublished_samples();
                }
                if let Some(next_input) = next_input {
                    self.next_input = next_input;
                }
                self.next_turn = next_turn;
                let receipt_sequence = self.append_receipt(prepared_receipt);
                self.last_rejected_turn = Some(turn);
                if record.body.mode == ResidentExternalTurnMode::ExplicitSnapshotStep {
                    self.replay_pending_snapshot_step = matches!(
                        phase,
                        TurnFailurePhase::InputInstallation | TurnFailurePhase::Recording
                    );
                }
                if self.replay_loading_phase != ResidentExternalReplayLoadingPhase::Complete {
                    self.replay_loading_phase = ResidentExternalReplayLoadingPhase::Failed;
                }
                Ok(ResidentExternalTurnOutcome::Rejected {
                    turn,
                    receipt_sequence,
                    phase,
                    failure,
                })
            }
            TurnRecordStatus::Accepted => self.execute_replay_accepted(
                batch.as_ref(),
                record,
                prepared_input,
                prepared_receipt,
                next_input,
                next_turn,
                turn,
                transaction,
            ),
            TurnRecordStatus::Staged => {
                invalid_coordinator("staged resident turns are not replay decisions")
            }
        }
    }

    fn execute_replay_accepted(
        &mut self,
        batch: Option<&CapturedInputBatch>,
        expected: ResidentTurnRecord,
        prepared_input: Option<PreparedLedgerAppend<CapturedInputBatch>>,
        prepared_receipt: PreparedLedgerAppend<ResidentTurnRecord>,
        next_input: Option<u64>,
        next_turn: u64,
        turn: TurnId,
        transaction: TransactionId,
    ) -> MResult<ResidentExternalTurnOutcome> {
        let samples = self.checked_samples(
            turn,
            batch
                .iter()
                .flat_map(|b| &b.facts)
                .map(|f| (f.slot, f.trigger, f.sample_version)),
        )?;
        let mut replies = self.replay_replies(&expected.body)?;
        let inputs = self.captured_turn_inputs(batch);
        let activation_triggers = captured_activation_triggers(batch);
        let mut instance = self.instance.take().expect("resident instance is present");
        let result = (|| {
            let prepared_turn = prepare_resident_turn(
                &self.publication_authority,
                &samples,
                &mut instance,
                expected.body.mode,
                &inputs,
                &activation_triggers,
                &mut |ordinal| {
                    replies
                        .pop_front()
                        .filter(|(o, _)| *o == ordinal)
                        .map(|(_, v)| v)
                },
            )
            .map_err(|error| self.turn_error(turn, error))?;
            let materialized = match materialize_effects(
                &prepared_turn,
                &self.artifact,
                self.bound.effects(),
                self.instance_id,
                turn,
            ) {
                Ok(materialized) => materialized,
                Err(error) => {
                    prepared_turn.abort();
                    return Err(error);
                }
            };
            let evidence = batch
                .map(TurnEvidence::from_input)
                .unwrap_or_default()
                .with_effects(&materialized)?;
            let summary = prepared_turn.summary();
            let reproduced =
                self.accepted_record(turn, transaction, evidence, summary, expected.body.mode)?;
            if reproduced != expected {
                prepared_turn.abort();
                return invalid_coordinator(
                    "recorded accepted receipt does not match replayed resident turn",
                );
            }
            self.observe_prepared_turn(prepared_turn.structural_probe());
            self.publish_prepared(turn, prepared_turn)?;
            if let Some(prepared) = prepared_input {
                self.append_prepared_input(prepared);
            }
            if let Some(batch) = batch {
                self.remember_live_inputs(batch);
            }
            self.remember_published_inputs(&samples);
            if let Some(next_input) = next_input {
                self.next_input = next_input;
            }
            self.next_turn = next_turn;
            if expected.body.mode == ResidentExternalTurnMode::ExplicitSnapshotStep {
                self.replay_pending_snapshot_step = false;
            }
            self.advance_replay_loading_after_accepted(
                expected.body.mode,
                instance.continuation_wakeup().is_some(),
            );
            let receipt_sequence = self.append_receipt(prepared_receipt);
            Ok(ResidentExternalTurnOutcome::Accepted {
                turn,
                receipt_sequence,
                delivery_failures: Box::new([]),
            })
        })();
        self.instance = Some(instance);
        result
    }

    fn validate_rejected_materialized_effect_evidence(
        &mut self,
        batch: Option<&CapturedInputBatch>,
        record: &ResidentTurnRecord,
    ) -> MResult<()> {
        if record.header.status != TurnRecordStatus::Rejected
            || !matches!(
                record
                    .header
                    .failure
                    .as_ref()
                    .expect("validated rejected replay receipt")
                    .phase,
                TurnFailurePhase::Publication
                    | TurnFailurePhase::ExternalPrepare
                    | TurnFailurePhase::ExternalApply
            )
        {
            return Ok(());
        }

        let samples = self.checked_samples(
            record.header.turn_id,
            batch
                .iter()
                .flat_map(|b| &b.facts)
                .map(|f| (f.slot, f.trigger, f.sample_version)),
        )?;
        let mut replies = self.replay_replies(&record.body)?;
        let inputs = self.captured_turn_inputs(batch);
        let activation_triggers = captured_activation_triggers(batch);
        let mut instance = self.instance.take().expect("resident instance is present");
        let result = (|| {
            let prepared_turn = match prepare_resident_turn(
                &self.publication_authority,
                &samples,
                &mut instance,
                record.body.mode,
                &inputs,
                &activation_triggers,
                &mut |ordinal| {
                    replies
                        .pop_front()
                        .filter(|(o, _)| *o == ordinal)
                        .map(|(_, v)| v)
                },
            ) {
                Ok(prepared_turn) => prepared_turn,
                Err(_) => {
                    return invalid_coordinator(
                        "rejected replay effect evidence does not reproduce its resident turn",
                    );
                }
            };
            let materialized = match materialize_effects(
                &prepared_turn,
                &self.artifact,
                self.bound.effects(),
                self.instance_id,
                record.header.turn_id,
            ) {
                Ok(materialized) => materialized,
                Err(_) => {
                    prepared_turn.abort();
                    return invalid_coordinator(
                        "rejected replay effect evidence does not reproduce its resident turn",
                    );
                }
            };
            let evidence = batch
                .map(TurnEvidence::from_input)
                .unwrap_or_default()
                .with_effects(&materialized);
            prepared_turn.abort();
            if !evidence?.matches_effect_receipt(&record.body) {
                return invalid_coordinator(
                    "rejected replay effect evidence does not match its materialized turn",
                );
            }
            Ok(())
        })();
        self.instance = Some(instance);
        result
    }

    fn advance_replay_loading_after_accepted(
        &mut self,
        mode: ResidentExternalTurnMode,
        continuation_ready: bool,
    ) {
        use ResidentExternalReplayLoadingPhase as Loading;

        let driverless_pending = !self.replay_bootstrap.driverless_trigger_inputs.is_empty();
        self.replay_loading_phase = match (self.replay_loading_phase, mode) {
            (Loading::InitialPublication, ResidentExternalTurnMode::InitialPublication)
            | (Loading::InitialContinuation, ResidentExternalTurnMode::ContinuationDrain) => {
                if continuation_ready {
                    Loading::InitialContinuation
                } else if driverless_pending {
                    Loading::DriverlessBootstrap
                } else {
                    Loading::Complete
                }
            }
            (Loading::DriverlessBootstrap, ResidentExternalTurnMode::DriverlessBootstrap)
            | (Loading::DriverlessContinuation, ResidentExternalTurnMode::ContinuationDrain) => {
                if continuation_ready {
                    Loading::DriverlessContinuation
                } else {
                    Loading::Complete
                }
            }
            (Loading::Complete, _) => Loading::Complete,
            _ => Loading::Failed,
        };
    }

    fn validate_replay_record(
        &self,
        batch: Option<&CapturedInputBatch>,
        record: &ResidentTurnRecord,
    ) -> MResult<()> {
        record.validate()?;
        let expected_turn = TurnId::new(self.next_turn).ok_or_else(sequence_exhausted)?;
        let expected_transaction = resident_transaction_id(self.instance_id, expected_turn);
        let mode = record.body.mode;
        let continuation_ready = self.instance().continuation_wakeup().is_some();
        use ResidentExternalReplayLoadingPhase as Loading;
        let loading_mode_matches = match self.replay_loading_phase {
            Loading::InitialPublication => {
                mode == ResidentExternalTurnMode::InitialPublication && !continuation_ready
            }
            Loading::InitialContinuation | Loading::DriverlessContinuation => {
                mode == ResidentExternalTurnMode::ContinuationDrain && continuation_ready
            }
            Loading::DriverlessBootstrap => {
                mode == ResidentExternalTurnMode::DriverlessBootstrap && !continuation_ready
            }
            Loading::Complete => match mode {
                ResidentExternalTurnMode::Ordinary
                | ResidentExternalTurnMode::ExplicitStep
                | ResidentExternalTurnMode::ExplicitSnapshotStep => !continuation_ready,
                ResidentExternalTurnMode::ContinuationDrain => continuation_ready,
                ResidentExternalTurnMode::InitialPublication
                | ResidentExternalTurnMode::DriverlessBootstrap => false,
            },
            Loading::Failed => false,
        };
        if record.header.turn_id != expected_turn
            || record.header.transaction_id != expected_transaction
            || record.body.version != ResidentTurnReceiptV1::VERSION
            || record.body.instance != self.instance_id
            || record.body.program_revision != self.program_revision
            || record.body.plan_generation != self.plan_generation
            || record.body.layout_generation != self.layout_generation
            || record.body.before_epoch != self.instance().published_epoch()
            || !loading_mode_matches
            || (self.replay_pending_snapshot_step && mode == ResidentExternalTurnMode::ExplicitStep)
            || (matches!(
                mode,
                ResidentExternalTurnMode::ExplicitStep
                    | ResidentExternalTurnMode::ExplicitSnapshotStep
            ) && !self.instance().plan.accepts_explicit_step())
        {
            return invalid_coordinator(
                "recorded replay receipt does not match the next activated turn",
            );
        }
        match batch {
            Some(batch)
                if record.header.input_range == Some(batch.range)
                    && record.body.input_batch_hash == batch.batch_hash => {}
            None if record.header.input_range.is_none()
                && record.body.input_batch_hash == [0; 32] => {}
            _ => {
                return invalid_coordinator(
                    "recorded replay receipt does not identify its captured input",
                );
            }
        }
        if let Some(batch) = batch {
            live_input_retained_bytes_after_replacements(
                self.latest_live_input_retained_bytes,
                &self.latest_live_input_bytes,
                batch
                    .facts
                    .iter()
                    .enumerate()
                    .map(|(i, fact)| (self.fact_ordinal(i, fact.slot), fact.retained_bytes())),
                self.latest_live_input_byte_limit,
            )?;
        }
        self.validate_replay_activation_scope(batch, record)?;
        let facts = batch.iter().flat_map(|batch| &batch.facts);
        if facts.enumerate().any(|(index, fact)| {
            let ordinal = self.fact_ordinal(index, fact.slot);
            let observation = &self.bound.observations()[ordinal];
            let belongs_to_trigger_source = self.bound.observations().iter().any(|candidate| {
                self.instance()
                    .plan
                    .turn_trigger_inputs
                    .contains(&candidate.input.artifact_slot)
                    && observations_share_host_source(candidate, observation)
            });
            let must_reuse_snapshot = mode.reuses_input_snapshot()
                || (mode == ResidentExternalTurnMode::ExplicitSnapshotStep
                    && belongs_to_trigger_source);
            must_reuse_snapshot
                && self
                    .latest_live_inputs
                    .get(ordinal)
                    .and_then(|value| value.as_ref())
                    .is_some_and(|value| {
                        value.value_hash(self.artifact.schemas()).ok() != Some(fact.payload_hash)
                    })
        }) {
            return invalid_coordinator("recorded replay turn changes its retained input snapshot");
        }
        let complete_inputs = if self.no_input_batch(mode) {
            batch.is_none()
        } else {
            // Interior gaps were checked as the batch was bound. Only a
            // suffix of dormant drivers may follow the final captured slot.
            batch.is_some_and(|batch| {
                batch.facts.last().is_some_and(|last| {
                    let end = self.fact_ordinal(batch.facts.len() - 1, last.slot) + 1;
                    (end..self.bound.observations().len()).all(|i| {
                        self.can_omit_input(mode, i, |slot| {
                            batch.facts.iter().any(|f| f.slot == slot && f.trigger)
                        })
                    })
                })
            })
        };
        match record.header.status {
            TurnRecordStatus::Accepted => {
                if !complete_inputs || record.body.after_epoch.is_none() {
                    return invalid_coordinator(
                        "accepted replay requires the activated complete input boundary",
                    );
                }
            }
            TurnRecordStatus::Rejected => {
                if record.body.after_epoch.is_some()
                    || record.body.state_hash != self.published_state_hash
                    || record.body.touched_slots != 0
                    || record.body.changed_slots != 0
                    || record.body.executed_nodes != 0
                {
                    return invalid_coordinator(
                        "rejected replay receipt must preserve the published state",
                    );
                }
                let phase = record
                    .header
                    .failure
                    .as_ref()
                    .expect("validated rejected replay receipt")
                    .phase;
                let empty_effect_evidence = record.body.effect_count == 0
                    && record.body.outbox_effect_count == 0
                    && record.body.transactional_effect_count == 0
                    && record.body.effect_batch_hash == [0; 32]
                    && record.body.effect_ids_hash == [0; 32]
                    && record.body.idempotency_keys_hash == [0; 32];
                let effect_counts_match_plan = record
                    .body
                    .outbox_effect_count
                    .checked_add(record.body.transactional_effect_count)
                    == Some(record.body.effect_count)
                    && usize::try_from(record.body.effect_count)
                        .is_ok_and(|count| count <= self.bound.intent_bound)
                    && usize::try_from(record.body.outbox_effect_count)
                        .is_ok_and(|count| count <= self.bound.ordinary_effect_count())
                    && usize::try_from(record.body.transactional_effect_count)
                        .is_ok_and(|count| count <= self.bound.transactional_bound);
                let evidence_matches_phase = match phase {
                    TurnFailurePhase::InputInstallation => {
                        empty_effect_evidence
                            && batch.is_none_or(|batch| {
                                batch.facts.last().is_none_or(|last| {
                                    self.fact_ordinal(batch.facts.len() - 1, last.slot) + 1
                                        < self.bound.observations().len()
                                })
                            })
                    }
                    TurnFailurePhase::Recording => empty_effect_evidence && batch.is_none(),
                    TurnFailurePhase::Execution
                    | TurnFailurePhase::Integrity
                    | TurnFailurePhase::EffectMaterialization => {
                        empty_effect_evidence && complete_inputs
                    }
                    TurnFailurePhase::Publication
                    | TurnFailurePhase::ExternalPrepare
                    | TurnFailurePhase::ExternalApply => {
                        complete_inputs && effect_counts_match_plan
                    }
                    TurnFailurePhase::Admission
                    | TurnFailurePhase::ExternalCommit
                    | TurnFailurePhase::EffectDelivery
                    | TurnFailurePhase::Finalization => false,
                };
                if !evidence_matches_phase {
                    return invalid_coordinator(
                        "rejected replay evidence does not match its failure phase",
                    );
                }
            }
            TurnRecordStatus::Staged => {
                return invalid_coordinator("staged resident turns are not replay decisions");
            }
        }
        Ok(())
    }

    fn validate_replay_activation_scope(
        &self,
        batch: Option<&CapturedInputBatch>,
        record: &ResidentTurnRecord,
    ) -> MResult<()> {
        let mode = record.body.mode;
        let eligible = &self.instance().plan.turn_trigger_inputs;
        let facts = batch.map_or(&[][..], |batch| batch.facts.as_ref());
        let trigger_count = facts.iter().filter(|fact| fact.trigger).count();
        let driverless = self.replay_bootstrap.driverless_trigger_inputs();
        let invalid_fact = facts
            .iter()
            .any(|fact| fact.trigger && !eligible.contains(&fact.slot));
        let aligned = || self.align_observations(facts, |fact| fact.slot);
        let split_source_group = mode == ResidentExternalTurnMode::Ordinary
            && aligned().enumerate().any(|(ordinal, (fact, observation))| {
                eligible.contains(&fact.slot)
                    && aligned()
                        .take(ordinal)
                        .any(|(previous_fact, previous_observation)| {
                            eligible.contains(&previous_fact.slot)
                                && observations_share_host_source(previous_observation, observation)
                                && previous_fact.trigger != fact.trigger
                        })
            });
        let conflicting_host_payload =
            matches!(
                mode,
                ResidentExternalTurnMode::Ordinary | ResidentExternalTurnMode::ExplicitSnapshotStep
            ) && aligned().enumerate().any(|(ordinal, (fact, observation))| {
                let source_was_triggered = aligned().any(|(candidate_fact, candidate)| {
                    candidate_fact.trigger && observations_share_host_source(candidate, observation)
                });
                // Explicit snapshot steps always capture a dense prefix.
                let source_was_sampled = mode == ResidentExternalTurnMode::ExplicitSnapshotStep
                    && aligned().enumerate().any(
                        |(candidate_ordinal, (candidate_fact, candidate))| {
                            observations_share_host_payload(candidate, observation)
                                && self.latest_live_inputs[candidate_ordinal]
                                    .as_ref()
                                    .is_some_and(|previous| {
                                        previous.value_hash(self.artifact.schemas()).ok()
                                            != Some(candidate_fact.payload_hash)
                                    })
                        },
                    );
                (source_was_triggered || source_was_sampled)
                    && aligned()
                        .take(ordinal)
                        .any(|(previous_fact, previous_observation)| {
                            observations_share_host_payload(previous_observation, observation)
                                && previous_fact.payload_hash != fact.payload_hash
                        })
            });
        let invalid_driverless = mode == ResidentExternalTurnMode::DriverlessBootstrap
            && (facts
                .iter()
                .any(|fact| fact.trigger != driverless.contains(&fact.slot))
                || (record.header.status == TurnRecordStatus::Accepted
                    && facts
                        .iter()
                        .filter(|fact| fact.trigger)
                        .map(|fact| fact.slot)
                        .collect::<std::collections::BTreeSet<_>>()
                        != driverless.iter().copied().collect()));
        let trigger_free_ordinary = record.header.status == TurnRecordStatus::Accepted
            && mode == ResidentExternalTurnMode::Ordinary
            && trigger_count == 0;
        let snapshot_step_without_capture_source = mode
            == ResidentExternalTurnMode::ExplicitSnapshotStep
            && self.bound.observations().iter().all(|observation| {
                self.bound.observations().iter().any(|candidate| {
                    eligible.contains(&candidate.input.artifact_slot)
                        && observations_share_host_source(candidate, observation)
                })
            });
        if conflicting_host_payload {
            return invalid_coordinator(CONFLICTING_HOST_PAYLOAD);
        }
        if invalid_fact
            || (!mode.admits_trigger_facts() && trigger_count != 0)
            || split_source_group
            || invalid_driverless
            || trigger_free_ordinary
            || snapshot_step_without_capture_source
        {
            return invalid_coordinator(
                "recorded replay triggers do not match the activated turn scope",
            );
        }
        Ok(())
    }

    fn prepare_and_publish<F>(
        &mut self,
        prepared_turn: PreparedResidentTurn<'_>,
        samples: &[(CellSlotId, u64)],
        turn: TurnId,
        transaction: TransactionId,
        input_evidence: TurnEvidence,
        receipt_permit: LedgerPermit,
        outbox_permit: Option<OutboxPermit>,
        mode: ResidentExternalTurnMode,
        prepublication: F,
    ) -> MResult<ResidentExternalTurnOutcome>
    where
        F: FnOnce(&PreparedResidentTurn<'_>) -> MResult<()>,
    {
        #[cfg(feature = "runtime_bench_probes")]
        let _phase = enter(Phase::Staging);
        let before_epoch = prepared_turn.summary().before_epoch;
        let workspace = self.effect_workspace.as_mut().map(std::mem::take);
        let mut materialized = match materialize_effects_in(
            workspace,
            &prepared_turn,
            &self.artifact,
            self.bound.effects(),
            self.instance_id,
            turn,
        ) {
            Ok(materialized) => materialized,
            Err(error) => {
                prepared_turn.abort();
                drop(outbox_permit);
                return self.append_rejected(
                    receipt_permit,
                    turn,
                    transaction,
                    input_evidence,
                    before_epoch,
                    mode,
                    TurnFailurePhase::EffectMaterialization,
                    error,
                );
            }
        };
        let rejected_evidence = input_evidence.with_effects(&materialized)?;
        self.observe_prepared_turn(prepared_turn.structural_probe());
        let summary = prepared_turn.summary();
        let header = accepted_header(turn, transaction, rejected_evidence.input_range);
        let mut journal = RuntimeEffectJournal::new();
        #[cfg(feature = "resident-recovery")]
        if let Err(error) = self.before_prepare(&materialized) {
            prepared_turn.abort();
            drop(outbox_permit);
            return self.append_rejected(
                receipt_permit,
                turn,
                transaction,
                rejected_evidence,
                before_epoch,
                mode,
                TurnFailurePhase::Recording,
                error,
            );
        }
        if let Err(failure) = self.prepare_provider_effects(&materialized, &mut journal) {
            prepared_turn.abort();
            drop(outbox_permit);
            return self.reject_with_cleanup(
                &materialized,
                receipt_permit,
                turn,
                transaction,
                rejected_evidence,
                before_epoch,
                mode,
                TurnFailurePhase::ExternalPrepare,
                failure.error,
                failure.cleanup,
            );
        }

        let prepared_outbox = match self.prepare_outbox(outbox_permit, &materialized) {
            Ok(prepared) => prepared,
            Err(error) => {
                let cleanup = journal.abort_all();
                prepared_turn.abort();
                return self.reject_with_cleanup(
                    &materialized,
                    receipt_permit,
                    turn,
                    transaction,
                    rejected_evidence,
                    before_epoch,
                    mode,
                    TurnFailurePhase::ExternalPrepare,
                    error,
                    cleanup,
                );
            }
        };

        if let Err(step) = journal.prepare_transactional() {
            let cleanup = journal.abort_all();
            prepared_turn.abort();
            drop(prepared_outbox);
            return self.reject_with_cleanup(
                &materialized,
                receipt_permit,
                turn,
                transaction,
                rejected_evidence,
                before_epoch,
                mode,
                TurnFailurePhase::ExternalPrepare,
                step.error,
                cleanup,
            );
        }
        if let Err(step) = journal.apply_compensatable() {
            let mut cleanup = journal.compensate_applied_reverse();
            cleanup.extend(journal.abort_all());
            prepared_turn.abort();
            drop(prepared_outbox);
            return self.reject_with_cleanup(
                &materialized,
                receipt_permit,
                turn,
                transaction,
                rejected_evidence,
                before_epoch,
                mode,
                TurnFailurePhase::ExternalApply,
                step.error,
                cleanup,
            );
        }

        // A revoker may run during preparation. Pin all shared policies
        // through the decision, and release them before provider callbacks.
        let locks = self.publication_locks.clone();
        let approval = match prepublication(&prepared_turn)
            .and_then(|()| self.authorize_publication(&locks))
        {
            Ok(guards) => guards,
            Err(error) => {
                let mut cleanup = journal.compensate_applied_reverse();
                cleanup.extend(journal.abort_all());
                prepared_turn.abort();
                drop(prepared_outbox);
                return self.reject_with_cleanup(
                    &materialized,
                    receipt_permit,
                    turn,
                    transaction,
                    rejected_evidence,
                    before_epoch,
                    mode,
                    TurnFailurePhase::Publication,
                    error,
                    cleanup,
                );
            }
        };

        #[cfg(feature = "runtime_bench_probes")]
        let _phase = enter(Phase::Publication);
        let prepared_receipt = self
            .prepare_live_receipt(receipt_permit, header, || {
                self.accepted_receipt_body(rejected_evidence, summary, mode)
            })
            .and_then(|receipt| {
                #[cfg(feature = "resident-recovery")]
                self.before_publish(
                    turn,
                    samples,
                    &prepared_turn,
                    &materialized,
                    &receipt,
                    prepared_outbox.as_ref(),
                )?;
                // Dropping the unpublished turn also discards its candidate.
                self.publish_prepared(turn, prepared_turn)?;
                Ok(receipt)
            });
        let prepared_receipt = match prepared_receipt {
            Ok(receipt) => receipt,
            Err(error) => {
                drop(approval);
                let mut cleanup = journal.compensate_applied_reverse();
                cleanup.extend(journal.abort_all());
                return Err(self
                    .record_cleanup_failure(turn, &materialized, cleanup)
                    .unwrap_or(error));
            }
        };
        self.remember_published_inputs(&samples);
        let receipt_sequence = self.append_live_receipt(prepared_receipt);
        if let Some(prepared) = prepared_outbox {
            self.outbox.append(prepared);
            self.structural_probe.outbox_batch_append_count = self
                .structural_probe
                .outbox_batch_append_count
                .saturating_add(1);
        }

        drop(approval);
        #[cfg(feature = "runtime_bench_probes")]
        let _phase = enter(Phase::Delivery);
        #[cfg(feature = "resident-recovery")]
        self.check_store()?;
        let commit = journal.commit_transactional();
        if !commit.failures.is_empty() {
            let failures = commit
                .failures
                .into_iter()
                .map(|failure| failure.failure)
                .collect::<Vec<_>>();
            self.retain_failed_participants(&materialized, &failures);
            self.health = ResidentExternalHealth::PoisonedPostpublicationCommit {
                turn,
                failure_hash: failures_hash(&failures),
            };
            #[cfg(feature = "resident-recovery")]
            self.save_progress()?;
            return Ok(ResidentExternalTurnOutcome::PublishedIndeterminate {
                turn,
                receipt_sequence,
                failures: failures.into_boxed_slice(),
            });
        }

        if let Some(workspace) = self.effect_workspace.as_mut() {
            materialized.clear();
            *workspace = materialized;
        }
        let delivery_failures = self.deliver_fifo(Some((transaction, &mut journal)))?;
        Ok(ResidentExternalTurnOutcome::Accepted {
            turn,
            receipt_sequence,
            delivery_failures: delivery_failures.into_boxed_slice(),
        })
    }

    // A missing observation is never a sample. A driven port used only
    // by its own dormant activation has no value to capture until the
    // first packet. Aliased sources keep their joint snapshot boundary.
    fn independent_driver(&self, ordinal: usize, active: impl Fn(CellSlotId) -> bool) -> bool {
        let observations = self.bound.observations();
        let observation = &observations[ordinal];
        let slot = observation.input.artifact_slot;
        self.instance().plan.can_omit_trigger_input(slot, active)
            && !self
                .replay_bootstrap
                .driverless_trigger_inputs()
                .contains(&slot)
            && observations.iter().enumerate().all(|(i, other)| {
                i == ordinal || !observations_share_host_source(other, observation)
            })
    }

    fn no_input_batch(&self, mode: ResidentExternalTurnMode) -> bool {
        self.bound.observations().is_empty()
            || (mode == ResidentExternalTurnMode::InitialPublication
                && self.replay_bootstrap.deferred_captures)
            || (mode == ResidentExternalTurnMode::ExplicitStep
                && (0..self.bound.observations().len())
                    .all(|i| self.can_omit_input(mode, i, |_| false)))
    }

    fn can_omit_input(
        &self,
        mode: ResidentExternalTurnMode,
        ordinal: usize,
        active: impl Fn(CellSlotId) -> bool,
    ) -> bool {
        let may_skip = match mode {
            ResidentExternalTurnMode::Ordinary | ResidentExternalTurnMode::ExplicitSnapshotStep => {
                self.pending_live_inputs[ordinal].is_none()
            }
            // A pending packet belongs to a later turn. Resume from the
            // accepted snapshot, including an independent port's absence.
            ResidentExternalTurnMode::ContinuationDrain
            | ResidentExternalTurnMode::ExplicitStep => true,
            _ => false,
        };
        may_skip
            && self.latest_live_inputs[ordinal].is_none()
            && self.independent_driver(ordinal, active)
    }

    // Advance once over the plan for each pass through an already bound
    // batch or validated prefix, including when the first slot is absent.
    fn align_observations<'a, T>(
        &'a self,
        facts: &'a [T],
        slot: impl Fn(&T) -> CellSlotId + 'a,
    ) -> impl Iterator<Item = (&'a T, &'a super::BoundResidentObservation)> + 'a {
        let mut plan = self.bound.observations().iter();
        facts.iter().map(move |fact| {
            let slot = slot(fact);
            let observation = plan
                .find(|o| o.input.artifact_slot == slot)
                .expect("facts are bound in observation order");
            (fact, observation)
        })
    }

    // Only use after binding or replay identity validation. A dense batch
    // has the same order as the plan. Sparse facts retain their true slot.
    fn fact_ordinal(&self, index: usize, slot: CellSlotId) -> usize {
        let observations = self.bound.observations();
        if observations[index].input.artifact_slot == slot {
            return index;
        }
        observations
            .iter()
            .position(|o| o.input.artifact_slot == slot)
            .expect("input fact was checked against the observation plan")
    }

    fn capture_with_providers(
        &self,
        host_updates: Option<&[Option<Value>]>,
        mode: ResidentExternalTurnMode,
        versions: &std::collections::BTreeMap<CellSlotId, core::num::NonZeroU64>,
    ) -> Result<LiveInputBatch, CaptureFailure> {
        let mut facts: Vec<LiveInputFact> = Vec::with_capacity(self.bound.observations().len());
        let retain_history = self.durability != ResidentDurabilityPolicy::Volatile;
        let packet = host_updates.is_some_and(|updates| updates.iter().any(Option::is_some));
        for (ordinal, observation) in self.bound.observations().iter().enumerate() {
            let packet_value = host_updates
                .and_then(|values| values.get(ordinal))
                .and_then(Option::as_ref);
            if (packet
                || mode.reuses_input_snapshot()
                || mode == ResidentExternalTurnMode::ExplicitSnapshotStep)
                && packet_value.is_none()
                && self.can_omit_input(mode, ordinal, |slot| {
                    mode.admits_trigger_facts()
                        && self
                            .bound
                            .observations()
                            .iter()
                            .enumerate()
                            .any(|(i, port)| {
                                port.input.artifact_slot == slot
                                    && host_updates
                                        .and_then(|values| values.get(i))
                                        .is_some_and(Option::is_some)
                            })
                })
            {
                continue;
            }
            let fact = (|| -> MResult<LiveInputFact> {
                let sequence_value = self
                    .next_input
                    .checked_add(facts.len() as u64)
                    .ok_or_else(sequence_exhausted)?;
                let sequence = InputSequence::new(sequence_value).ok_or_else(sequence_exhausted)?;
                let value = if let Some(value) = packet_value {
                    value.clone()
                } else if let Some(value) = matches!(
                    mode,
                    ResidentExternalTurnMode::Ordinary
                        | ResidentExternalTurnMode::ExplicitSnapshotStep
                )
                .then(|| {
                    self.bound.observations().iter().enumerate().find_map(
                        |(candidate_ordinal, candidate)| {
                            observations_share_snapshot(candidate, observation)
                                .then(|| {
                                    self.pending_live_inputs
                                        .get(candidate_ordinal)
                                        .and_then(|value| value.as_ref())
                                })
                                .flatten()
                        },
                    )
                })
                .flatten()
                {
                    value.clone()
                } else if let Some(value) = host_updates.and_then(|_| {
                    self.bound.observations().iter().enumerate().find_map(
                        |(candidate_ordinal, candidate)| {
                            observations_share_snapshot(candidate, observation)
                                .then(|| {
                                    self.latest_live_inputs
                                        .get(candidate_ordinal)
                                        .and_then(|value| value.as_ref())
                                })
                                .flatten()
                        },
                    )
                }) {
                    value.clone()
                } else if let Some(value) = self
                    .align_observations(&facts, |fact| fact.slot)
                    .find_map(|(fact, candidate)| {
                        observations_share_sample(candidate, observation).then_some(&fact.value)
                    })
                {
                    value.clone()
                } else {
                    let provider_binding =
                        observation.provider_binding.as_ref().ok_or_else(|| {
                            invalid_value("live observation has no provider binding".to_owned())
                        })?;
                    self.authorize(observation.requirement)?;
                    if let Some((_, event)) = self
                        .artifact
                        .sample_producer(observation.input.artifact_slot)
                    {
                        return Err(invalid_value(format!(
                            "missing payload for :fresh({event})"
                        )));
                    }
                    if observation.packet_only {
                        return Err(invalid_value(
                            "packet-only observation has no captured payload".into(),
                        ));
                    }
                    let source_value = provider_binding.read(RuntimeResourceReadRequest {
                        base_uri: observation.request.base_uri.clone(),
                        path: observation.request.path.clone(),
                        context_name: observation.request.context_name.clone(),
                    })?;
                    self.rebind_observation_value(observation, &source_value)
                        .map_err(|error| {
                            invalid_value(format!(
                                "provider input does not match the observed schema: {error:?}"
                            ))
                        })?
                };
                let eligible_provider_trigger =
                    if mode == ResidentExternalTurnMode::DriverlessBootstrap {
                        let provider_binding =
                            observation.provider_binding.as_ref().ok_or_else(|| {
                                invalid_value("live observation has no provider binding".to_owned())
                            })?;
                        !provider_binding.observation_requires_input_driver(
                            &RuntimeResourceReadRequest {
                                base_uri: observation.request.base_uri.clone(),
                                path: observation.request.path.clone(),
                                context_name: observation.request.context_name.clone(),
                            },
                        )?
                    } else {
                        true
                    };
                let trigger = mode.admits_trigger_facts()
                    && eligible_provider_trigger
                    && self
                        .instance()
                        .plan
                        .turn_trigger_inputs
                        .contains(&observation.input.artifact_slot)
                    && (host_updates.is_none() || packet_value.is_some());
                LiveInputFact::new(
                    sequence,
                    observation.requirement,
                    observation.node,
                    observation.input.artifact_slot,
                    observation.input.schema_key,
                    value,
                    trigger,
                    self.artifact.schemas(),
                    retain_history,
                )
            })();
            match fact {
                Ok(mut fact) => {
                    fact.sample_version = versions.get(&fact.slot).copied();
                    facts.push(fact);
                }
                Err(error) => return Err(CaptureFailure::with_prefix(facts, error)),
            }
        }
        LiveInputBatch::new(facts).map_err(CaptureFailure::without_prefix)
    }

    fn validate_replay_batch(
        &self,
        batch: CapturedInputBatch,
        mode: ResidentExternalTurnMode,
    ) -> MResult<CapturedInputBatch> {
        let facts = batch
            .facts
            .iter()
            .map(|fact| {
                let mut canonical = CapturedInputFact::new_with_trigger(
                    fact.sequence,
                    fact.requirement,
                    fact.node,
                    fact.slot,
                    fact.schema_key,
                    fact.shape.clone(),
                    fact.value.clone(),
                    fact.trigger,
                    self.artifact.schemas(),
                )?;
                canonical.sample_version = fact.sample_version;
                if canonical.sample_version.is_some()
                    && (!fact.trigger || !self.committed_samples.contains_key(&fact.slot))
                {
                    return invalid_coordinator("sample version outside the activated observation");
                }
                if canonical.payload_hash != fact.payload_hash {
                    return invalid_coordinator("replay fact payload hash is invalid");
                }
                Ok(canonical)
            })
            .collect::<MResult<Vec<_>>>()?;
        let canonical = CapturedInputBatch::new(facts)?;
        if batch.facts.len() > self.bound.observations().len()
            || canonical.range.first().get() != self.next_input
            || batch.range != canonical.range
            || batch.batch_hash != canonical.batch_hash
        {
            return invalid_coordinator(
                "replay input identities do not match the next admitted batch",
            );
        }
        let mut next = 0;
        let observations = self.bound.observations();
        for (i, fact) in canonical.facts.iter().enumerate() {
            while next < observations.len()
                && observations[next].input.artifact_slot != fact.slot
                && self.can_omit_input(mode, next, |slot| {
                    canonical.facts.iter().any(|f| f.slot == slot && f.trigger)
                })
            {
                next += 1;
            }
            let Some(observation) = observations.get(next) else {
                return invalid_coordinator(
                    "replay batch differs from the activated observation plan",
                );
            };
            next += 1;
            if fact.requirement != observation.requirement
                || fact.node != observation.node
                || fact.slot != observation.input.artifact_slot
                || fact.schema_key != observation.input.schema_key
                || fact.value.schema() != observation.input.schema
                || fact.value.schema_key() != observation.input.schema_key
                || fact.value.shape() != &fact.shape
                || fact.value.value_hash(self.artifact.schemas()).ok() != Some(fact.payload_hash)
            {
                return invalid_coordinator(
                    "replay batch differs from the activated observation plan",
                );
            }
            let rebound = self.rebind_observation_value(observation, &fact.value)?;
            if rebound.shape() != &fact.shape {
                return invalid_coordinator(
                    "replay fact differs from its validated observation geometry",
                );
            }
            for (previous_fact, previous_observation) in
                self.align_observations(&canonical.facts[..i], |fact| fact.slot)
            {
                if previous_fact.payload_hash != fact.payload_hash
                    && observations_share_sample(previous_observation, observation)
                {
                    let reason = if previous_observation.request.context_name
                        == observation.request.context_name
                    {
                        "replay batch contains conflicting snapshots for one source identity"
                    } else {
                        CONFLICTING_HOST_PAYLOAD
                    };
                    return invalid_coordinator(reason);
                }
            }
        }
        Ok(canonical)
    }

    fn prepare_provider_effects(
        &mut self,
        effects: &[MaterializedEffect],
        journal: &mut RuntimeEffectJournal,
    ) -> Result<(), ProviderPreparationFailure> {
        for effect in effects {
            let is_scene = effect
                .bound
                .provider_binding
                .as_ref()
                .is_some_and(|binding| binding.scheme() == "scene");
            let result = (|| -> MResult<PreparedRuntimeEffect> {
                self.authorize(effect.bound.requirement)?;
                let intent = request_write_intent(&effect.bound)?;
                if intent == RuntimeResourceWriteIntent::Consume {
                    return self.transfer_consumption(effect);
                }
                let value = effect.value.clone();
                let provider_binding = effect.bound.provider_binding.as_ref().ok_or_else(|| {
                    invalid_value("live effect has no provider binding".to_owned())
                })?;
                provider_binding.prepare_write(RuntimeResourceWriteRequest {
                    base_uri: effect.bound.request.base_uri.clone(),
                    path: effect.bound.request.path.clone(),
                    context_name: effect.bound.request.context_name.clone(),
                    operation: RuntimeCapabilityOperation::from_name(
                        effect.bound.request.operation.clone(),
                    )?,
                    value,
                    intent,
                    effect_id: effect.id,
                    idempotency_key: effect.idempotency_key.clone(),
                })
            })();
            let result = match result {
                Ok(result) => result,
                Err(error) => return Err(ProviderPreparationFailure::new(error, journal)),
            };
            let actual = result.protocol();
            if let Err(failure) = journal.stage_exact(effect.id, result) {
                let mut cleanup = failure.cleanup;
                cleanup.extend(journal.abort_all());
                return Err(ProviderPreparationFailure {
                    error: failure.error,
                    cleanup,
                });
            }
            if !prepared_protocol_matches(&effect.bound.interaction, actual) {
                return Err(ProviderPreparationFailure::new(
                    MechError::new(
                        ResidentPreparedEffectProtocolMismatch {
                            effect: effect.id,
                            actual,
                        },
                        None,
                    ),
                    journal,
                ));
            }
            if is_scene {
                self.structural_probe.scene_effects_prepared = self
                    .structural_probe
                    .scene_effects_prepared
                    .saturating_add(1);
            }
        }
        Ok(())
    }

    fn prepare_outbox(
        &mut self,
        permit: Option<OutboxPermit>,
        effects: &[MaterializedEffect],
    ) -> MResult<Option<PreparedOutboxBatch<ResidentOutboxPayload>>> {
        let mut ordinary = Vec::with_capacity(self.bound.ordinary_effect_count());
        for effect in effects {
            if let Some(delivery) = resident_outbox_policy(&effect.bound.interaction)? {
                ordinary.push(effect.outbox_intent(delivery));
            }
        }
        if ordinary.is_empty() {
            return Ok(None);
        }
        let permit = permit.ok_or_else(|| {
            MechError::new(
                ResidentExternalCoordinatorInvalid {
                    reason: "ordinary effects were not pre-reserved in the outbox".to_owned(),
                },
                None,
            )
        })?;
        self.outbox.prepare_batch(permit, ordinary).map(Some)
    }

    fn authorize_dispatch(
        &self,
        id: RuntimeEffectId,
        requirement: mech_core::ApplicationRequirementId,
    ) -> Result<(), RetainedDeliveryFailure> {
        self.authorize(requirement)
            .map_err(|error| RetainedDeliveryFailure::Preparation {
                failure: RuntimeEffectFailure {
                    effect_id: id,
                    phase: crate::RuntimeEffectFailurePhase::Authorize,
                    message: format!("{error:?}"),
                },
                cleanup: Vec::new(),
            })
    }

    // A fresh query is a provider access too. The result never authorizes
    // dispatch. A retry still has to pass authorization after the query.
    fn delivery_status(&self, id: RuntimeEffectId) -> MResult<crate::RuntimeDeliveryStatus> {
        let front = self.outbox.front().expect("attempted delivery");
        self.authorize(front.payload.requirement)?;
        let site = self.outbox_site(front)?;
        let provider = site
            .provider_binding
            .as_ref()
            .ok_or_else(|| invalid_value("retained effect has no provider binding".into()))?;
        provider.delivery_status(id, &front.idempotency_key)
    }

    fn outbox_site(
        &self,
        front: &OwnedEffectIntent<ResidentOutboxPayload>,
    ) -> MResult<&BoundResidentEffect> {
        self.bound
            .effects()
            .iter()
            .find(|site| {
                site.ordinal == front.id.ordinal && site.requirement == front.payload.requirement
            })
            .ok_or_else(|| invalid_value("missing bound resident outbox effect".into()))
    }

    fn can_deduplicate(&self, front: &OwnedEffectIntent<ResidentOutboxPayload>) -> MResult<bool> {
        if front.delivery == OutboxDeliveryPolicy::AtMostOnce {
            return Ok(false);
        }
        self.authorize(front.payload.requirement)?;
        let site = self.outbox_site(front)?;
        let provider = site
            .provider_binding
            .as_ref()
            .ok_or_else(|| invalid_value("retained effect has no provider binding".into()))?;
        provider.supports_idempotency(request_write_intent(site)?)
    }

    fn deliver_fifo(
        &mut self,
        mut current: Option<(TransactionId, &mut RuntimeEffectJournal)>,
    ) -> MResult<Vec<RuntimeEffectFailure>> {
        let mut failures = Vec::new();
        loop {
            let Some(front) = self.outbox.front() else {
                break;
            };
            let front_turn = front.id.turn_id;
            let delivery = front.delivery;
            let is_scene = self
                .outbox_site(front)?
                .provider_binding
                .as_ref()
                .is_some_and(|binding| binding.scheme() == "scene");
            if front_turn.get() > self.published_through_turn {
                self.structural_probe.effects_delivered_before_publication = self
                    .structural_probe
                    .effects_delivered_before_publication
                    .saturating_add(1);
            }
            if self.last_rejected_turn == Some(front_turn) {
                self.structural_probe.effects_delivered_for_rejected_turns = self
                    .structural_probe
                    .effects_delivered_for_rejected_turns
                    .saturating_add(1);
            }
            let id = resident_effect_id(self.instance_id, front_turn, front.id.ordinal);
            use crate::{RuntimeDeliveryStatus, RuntimeEffectFailurePhase};
            if front.payload.uncertain {
                match self.delivery_status(id)? {
                    RuntimeDeliveryStatus::Delivered => {
                        self.outbox.acknowledge_front();
                        continue;
                    }
                    RuntimeDeliveryStatus::NotDelivered
                        if delivery == OutboxDeliveryPolicy::AtMostOnce =>
                    {
                        failures.push(RuntimeEffectFailure {
                            effect_id: id,
                            phase: RuntimeEffectFailurePhase::Deliver,
                            message: "provider confirmed non-delivery of an at-most-once effect"
                                .into(),
                        });
                        self.outbox.acknowledge_front();
                        continue;
                    }
                    RuntimeDeliveryStatus::NotDelivered => (),
                    RuntimeDeliveryStatus::Unknown if self.can_deduplicate(front)? => (),
                    RuntimeDeliveryStatus::Unknown => {
                        failures.push(RuntimeEffectFailure {
                            effect_id: id,
                            phase: RuntimeEffectFailurePhase::Uncertain,
                            message: "waiting for delivery evidence or provider deduplication"
                                .into(),
                        });
                        break;
                    }
                }
            }
            #[cfg(feature = "resident-recovery")]
            self.before_delivery()?;
            let result = self
                .authorize_dispatch(id, front.payload.requirement)
                .and_then(|()| match current.as_mut() {
                    Some((transaction, journal)) if *transaction == id.transaction => journal
                        .validate_after_commit_exact(id)
                        .map_err(|failure| RetainedDeliveryFailure::Preparation {
                            failure: failure.failure,
                            cleanup: failure.cleanup,
                        })
                        .and_then(|()| {
                            journal
                                .deliver_after_commit_exact(id)
                                .map_err(RetainedDeliveryFailure::Delivery)
                        }),
                    _ => self.prepare_retained_delivery(id),
                });
            match result {
                Ok(()) => {
                    if is_scene {
                        self.structural_probe.scene_effects_delivered = self
                            .structural_probe
                            .scene_effects_delivered
                            .saturating_add(1);
                    }
                    self.outbox.acknowledge_front();
                }
                Err(RetainedDeliveryFailure::Preparation { failure, cleanup }) => {
                    self.outbox
                        .front_mut()
                        .expect("pending delivery")
                        .payload
                        .last_failure = Some(failure.phase);
                    failures.push(failure);
                    if !cleanup.is_empty() {
                        self.health = ResidentExternalHealth::PoisonedRetainedEffectCleanup {
                            turn: front_turn,
                            failure_hash: failures_hash(&cleanup),
                        };
                        return Err(MechError::new(
                            ResidentExternalCleanupFailed {
                                turn: front_turn,
                                failures: cleanup,
                            },
                            None,
                        ));
                    }
                    break;
                }
                Err(RetainedDeliveryFailure::Delivery(mut failure)) => {
                    // A failed query, including revocation, leaves the action
                    // unresolved. Never let a later send pass that action.
                    let status = self.delivery_status(id).unwrap_or_default();
                    let payload = &mut self.outbox.front_mut().expect("attempted delivery").payload;
                    payload.attempts = payload.attempts.saturating_add(1);
                    payload.uncertain = status == RuntimeDeliveryStatus::Unknown;
                    if payload.uncertain {
                        failure.phase = RuntimeEffectFailurePhase::Uncertain;
                    }
                    payload.last_failure = Some(failure.phase);
                    match status {
                        RuntimeDeliveryStatus::Delivered => {
                            self.outbox.acknowledge_front();
                        }
                        RuntimeDeliveryStatus::NotDelivered
                            if delivery == OutboxDeliveryPolicy::AtMostOnce =>
                        {
                            failures.push(failure);
                            self.outbox.acknowledge_front();
                        }
                        _ => {
                            failures.push(failure);
                            break;
                        }
                    }
                }
            }
        }
        #[cfg(feature = "resident-recovery")]
        self.save_progress()?;
        Ok(failures)
    }

    fn prepare_retained_delivery(
        &mut self,
        id: RuntimeEffectId,
    ) -> Result<(), RetainedDeliveryFailure> {
        let front = self.outbox.front().expect("retained outbox front");
        let bound = self
            .outbox_site(front)
            .expect("bound resident outbox effect");
        let prepared = (|| -> MResult<PreparedRuntimeEffect> {
            let intent = request_write_intent(bound)?;
            let provider_binding = bound.provider_binding.as_ref().ok_or_else(|| {
                invalid_value("live retained effect has no provider binding".to_owned())
            })?;
            provider_binding.prepare_write(RuntimeResourceWriteRequest {
                base_uri: bound.request.base_uri.clone(),
                path: bound.request.path.clone(),
                context_name: bound.request.context_name.clone(),
                operation: RuntimeCapabilityOperation::from_name(bound.request.operation.clone())?,
                value: front.payload.value.clone(),
                intent,
                effect_id: id,
                idempotency_key: front.idempotency_key.clone(),
            })
        })();
        let mut prepared = prepared.map_err(|error| RetainedDeliveryFailure::Preparation {
            failure: RuntimeEffectFailure {
                effect_id: id,
                phase: crate::RuntimeEffectFailurePhase::Prepare,
                message: format!("{error:?}"),
            },
            cleanup: Vec::new(),
        })?;
        if bound
            .provider_binding
            .as_ref()
            .is_some_and(|binding| binding.scheme() == "scene")
        {
            self.structural_probe.scene_effects_prepared = self
                .structural_probe
                .scene_effects_prepared
                .saturating_add(1);
        }
        validate_prepared_after_commit(id, &mut prepared).map_err(|failure| {
            RetainedDeliveryFailure::Preparation {
                failure: failure.failure,
                cleanup: failure.cleanup,
            }
        })?;
        // A retained provider can change its policy during re-preparation.
        self.authorize_dispatch(id, front.payload.requirement)?;
        deliver_prepared_after_commit(id, &mut prepared).map_err(RetainedDeliveryFailure::Delivery)
    }

    // Only participants with an admitted recovery contract may be retried.
    // Never reinterpret indeterminate compensation as an isolated abort.
    fn retain_failed_participants(
        &mut self,
        effects: &[MaterializedEffect],
        failures: &[RuntimeEffectFailure],
    ) {
        debug_assert!(self.unresolved.is_empty());
        for failure in failures {
            let Some(effect) = effects.iter().find(|e| e.id == failure.effect_id) else {
                self.unresolved.clear();
                return;
            };
            if !effect.bound.requires_participant()
                || !matches!(
                    failure.phase,
                    crate::RuntimeEffectFailurePhase::Commit
                        | crate::RuntimeEffectFailurePhase::Abort
                )
            {
                self.unresolved.clear();
                return;
            }
            self.unresolved
                .push_back((effect.id, effect.idempotency_key.clone()));
        }
    }

    /// Complete only outstanding decisions. No graph execution, fresh
    /// reservation, authorization grant or deferred dispatch occurs here.
    pub fn recover_participants(&mut self) -> MResult<()> {
        use crate::RuntimeParticipantDecision;
        #[cfg(feature = "resident-recovery")]
        self.check_store()?;
        self.ensure_live_bindings()?;
        let decision = match self.health {
            ResidentExternalHealth::Healthy => return Ok(()),
            ResidentExternalHealth::PoisonedPostpublicationCommit { .. } => {
                RuntimeParticipantDecision::Commit
            }
            ResidentExternalHealth::PoisonedPrepublicationCleanup { .. } => {
                RuntimeParticipantDecision::Abort
            }
            ResidentExternalHealth::PoisonedRetainedEffectCleanup { .. } => {
                return self.ensure_healthy();
            }
        };
        if self.unresolved.is_empty() {
            return self.ensure_healthy();
        }
        while let Some((id, key)) = self.unresolved.front() {
            let effect = self
                .bound
                .effects()
                .iter()
                .find(|site| u64::from(site.ordinal) == id.sequence)
                .ok_or_else(|| invalid_value("missing participant site".into()))?;
            let binding = effect
                .provider_binding
                .as_ref()
                .ok_or_else(|| invalid_value("missing participant provider".into()))?;
            resolve_participant(binding, request_write_intent(effect)?, *id, key, decision)?;
            self.unresolved.pop_front();
            #[cfg(feature = "resident-recovery")]
            self.save_progress()?;
        }
        self.health = ResidentExternalHealth::Healthy;
        Ok(())
    }

    pub fn retry_outbox(&mut self) -> MResult<Box<[RuntimeEffectFailure]>> {
        self.recover_participants()?;
        self.retry_after_recovery()
    }

    pub(in crate::runtime::program) fn retry_after_recovery(
        &mut self,
    ) -> MResult<Box<[RuntimeEffectFailure]>> {
        self.ensure_healthy()?;
        self.ensure_live_bindings()?;
        Ok(self.deliver_fifo(None)?.into_boxed_slice())
    }

    fn reserve_outbox(&self) -> MResult<Option<OutboxPermit>> {
        let count = self.bound.ordinary_effect_count();
        if count == 0 {
            return Ok(None);
        }
        self.outbox
            .reserve(RecordEstimate {
                records: count,
                bytes: self.bound.ordinary_bytes,
            })
            .map(Some)
    }

    fn input_estimate(&self) -> RecordEstimate {
        let bytes = core::mem::size_of::<CapturedInputBatch>()
            + self
                .bound
                .observations()
                .iter()
                .map(|observation| {
                    core::mem::size_of::<CapturedInputFact>()
                        + observation.input.region.len
                            * resident_scalar_bytes(observation.input.region.kind)
                        + observation.input.shape.parameter_values().len() * 8
                })
                .sum::<usize>();
        RecordEstimate { records: 1, bytes }
    }

    fn receipt_estimate(&self) -> RecordEstimate {
        RecordEstimate {
            records: 1,
            bytes: core::mem::size_of::<ResidentTurnReceiptV1>()
                + MAX_FAILURE_KIND_BYTES
                + MAX_FAILURE_MESSAGE_BYTES,
        }
    }

    fn accepted_record(
        &self,
        turn: TurnId,
        transaction: TransactionId,
        evidence: TurnEvidence,
        summary: ResidentTurnSummary,
        mode: ResidentExternalTurnMode,
    ) -> MResult<ResidentTurnRecord> {
        Ok(OwnedTurnRecord {
            header: accepted_header(turn, transaction, evidence.input_range),
            body: self.accepted_receipt_body(evidence, summary, mode),
        })
    }

    fn accepted_receipt_body(
        &self,
        evidence: TurnEvidence,
        summary: ResidentTurnSummary,
        mode: ResidentExternalTurnMode,
    ) -> ResidentTurnReceiptV1 {
        ResidentTurnReceiptV1 {
            version: ResidentTurnReceiptV1::VERSION,
            instance: summary.instance,
            program_revision: summary.program_revision,
            plan_generation: self.plan_generation,
            layout_generation: self.layout_generation,
            input_batch_hash: evidence.recorded_input_hash(),
            mode,
            before_epoch: summary.before_epoch,
            after_epoch: Some(summary.after_epoch),
            state_hash: summary.state_hash,
            touched_slots: u32::from(summary.touched_slots),
            changed_slots: u32::from(summary.changed_slots),
            executed_nodes: u32::from(summary.dirty_nodes),
            effect_count: evidence.effect_count,
            outbox_effect_count: evidence.outbox_effect_count,
            transactional_effect_count: evidence.transactional_effect_count,
            effect_batch_hash: evidence.effect_batch_hash,
            effect_ids_hash: evidence.effect_ids_hash,
            idempotency_keys_hash: evidence.idempotency_keys_hash,
            consumption: evidence.consumption,
        }
    }

    #[cfg(all(test, feature = "semantic-compiler"))]
    pub(super) fn accepted_record_without_materialized_effects_for_test(
        &self,
        summary: ResidentTurnSummary,
    ) -> MResult<ResidentTurnRecord> {
        let evidence = TurnEvidence::default().with_effects(&[])?;
        self.accepted_record(
            TurnId::new(1).expect("non-zero test turn"),
            TransactionId(1),
            evidence,
            summary,
            ResidentExternalTurnMode::Ordinary,
        )
    }

    fn append_rejected(
        &mut self,
        permit: LedgerPermit,
        turn: TurnId,
        transaction: TransactionId,
        evidence: TurnEvidence,
        before_epoch: InstanceEpoch,
        mode: ResidentExternalTurnMode,
        phase: TurnFailurePhase,
        error: MechError,
    ) -> MResult<ResidentExternalTurnOutcome> {
        self.discard_unpublished_samples();
        let cleanup = self.cancel_consumption(turn);
        let message = bounded_failure_message(&error);
        let failure = TurnFailureRecord {
            phase,
            kind: error.kind_name(),
            message,
        };
        let header = TurnRecordHeader {
            turn_id: turn,
            transaction_id: transaction,
            input_range: evidence.input_range,
            status: TurnRecordStatus::Rejected,
            failure: Some(failure.clone()),
        };
        let prepared = self.prepare_live_receipt(permit, header, || ResidentTurnReceiptV1 {
            version: ResidentTurnReceiptV1::VERSION,
            instance: self.instance_id,
            program_revision: self.program_revision,
            plan_generation: self.plan_generation,
            layout_generation: self.layout_generation,
            input_batch_hash: evidence.recorded_input_hash(),
            mode,
            before_epoch,
            after_epoch: None,
            state_hash: self.published_state_hash,
            touched_slots: 0,
            changed_slots: 0,
            executed_nodes: 0,
            effect_count: evidence.effect_count,
            outbox_effect_count: evidence.outbox_effect_count,
            transactional_effect_count: evidence.transactional_effect_count,
            effect_batch_hash: evidence.effect_batch_hash,
            effect_ids_hash: evidence.effect_ids_hash,
            idempotency_keys_hash: evidence.idempotency_keys_hash,
            consumption: evidence.consumption,
        })?;
        let receipt_sequence = self.append_live_receipt(prepared);
        self.last_rejected_turn = Some(turn);
        #[cfg(feature = "resident-recovery")]
        self.save_rejection()?;
        if let Some(error) = cleanup {
            return Err(error);
        }
        Ok(ResidentExternalTurnOutcome::Rejected {
            turn,
            receipt_sequence,
            phase,
            failure,
        })
    }

    fn reject_with_cleanup(
        &mut self,
        materialized: &[MaterializedEffect],
        permit: LedgerPermit,
        turn: TurnId,
        transaction: TransactionId,
        evidence: TurnEvidence,
        before_epoch: InstanceEpoch,
        mode: ResidentExternalTurnMode,
        phase: TurnFailurePhase,
        error: MechError,
        cleanup: Vec<RuntimeEffectFailure>,
    ) -> MResult<ResidentExternalTurnOutcome> {
        // Retain outstanding decisions even if recording the rejection fails.
        let cleanup_error = self.record_cleanup_failure(turn, materialized, cleanup);
        let outcome = self.append_rejected(
            permit,
            turn,
            transaction,
            evidence,
            before_epoch,
            mode,
            phase,
            error,
        );
        match cleanup_error {
            Some(error) => Err(error),
            None => outcome,
        }
    }

    fn record_cleanup_failure(
        &mut self,
        turn: TurnId,
        materialized: &[MaterializedEffect],
        cleanup: Vec<RuntimeEffectFailure>,
    ) -> Option<MechError> {
        if cleanup.is_empty() {
            return None;
        }
        self.retain_failed_participants(materialized, &cleanup);
        self.health = ResidentExternalHealth::PoisonedPrepublicationCleanup {
            turn,
            failure_hash: failures_hash(&cleanup),
        };
        Some(MechError::new(
            ResidentExternalCleanupFailed {
                turn,
                failures: cleanup,
            },
            None,
        ))
    }

    fn append_live_input(
        &mut self,
        mut permit: LedgerPermit,
        batch: &LiveInputBatch,
    ) -> MResult<TurnEvidence> {
        permit.cover_captured_bytes(batch.retained_bytes)?;
        if self.durability == ResidentDurabilityPolicy::Volatile {
            let prepared = self
                .input_ledger
                .prepare_discard(permit, batch.retained_bytes)?;
            self.input_ledger.append_discarded(prepared);
            Ok(TurnEvidence {
                input_range: Some(batch.range),
                ..TurnEvidence::default()
            })
        } else {
            let recorded = batch.recorded()?;
            let evidence = TurnEvidence::from_input(&recorded);
            let prepared = self.input_ledger.prepare_append(permit, recorded)?;
            self.append_prepared_input(prepared);
            Ok(evidence)
        }
    }

    fn prepare_live_receipt(
        &self,
        mut permit: LedgerPermit,
        header: TurnRecordHeader,
        body: impl FnOnce() -> ResidentTurnReceiptV1,
    ) -> MResult<PreparedLiveReceipt> {
        if self.durability == ResidentDurabilityPolicy::Volatile {
            let bytes = header.checked_record_bytes(ResidentTurnReceiptV1::RETAINED_BYTES)?;
            self.receipt_ledger
                .prepare_discard(permit, bytes)
                .map(PreparedLiveReceipt::Volatile)
        } else {
            let record = OwnedTurnRecord {
                header,
                body: body(),
            };
            if !record.body.consumption.is_empty() {
                permit.cover_captured_bytes(
                    crate::turn_record::AccountedRecord::retained_bytes(&record),
                )?;
            }
            self.receipt_ledger
                .prepare_append(permit, record)
                .map(PreparedLiveReceipt::Retained)
        }
    }

    fn append_live_receipt(&mut self, prepared: PreparedLiveReceipt) -> LedgerSequence {
        match prepared {
            PreparedLiveReceipt::Retained(prepared) => self.append_receipt(prepared),
            PreparedLiveReceipt::Volatile(prepared) => {
                self.receipt_ledger.append_discarded(prepared)
            }
        }
    }

    fn append_prepared_input(&mut self, prepared: PreparedLedgerAppend<CapturedInputBatch>) {
        let sequence = self.input_ledger.append(prepared);
        if self.durability == ResidentDurabilityPolicy::Volatile {
            let (discarded, _) = self
                .input_ledger
                .pop_front()
                .expect("volatile input append is immediately releasable");
            debug_assert_eq!(discarded, sequence);
        }
    }

    fn append_receipt(
        &mut self,
        prepared: PreparedLedgerAppend<ResidentTurnRecord>,
    ) -> LedgerSequence {
        let sequence = self.receipt_ledger.append(prepared);
        if self.durability == ResidentDurabilityPolicy::Volatile {
            let (discarded, _) = self
                .receipt_ledger
                .pop_front()
                .expect("volatile receipt append is immediately releasable");
            debug_assert_eq!(discarded, sequence);
        }
        sequence
    }

    fn observe_prepared_turn(&mut self, probe: mech_engine::resident::ResidentStructuralProbe) {
        self.structural_probe.commit_runtime_call_count = self
            .structural_probe
            .commit_runtime_call_count
            .saturating_add(probe.commit_runtime_call_count);
        self.structural_probe.legacy_journal_capture_count = self
            .structural_probe
            .legacy_journal_capture_count
            .saturating_add(probe.legacy_journal_capture_count);
        self.structural_probe
            .runtime_execution_transaction_construction_count = self
            .structural_probe
            .runtime_execution_transaction_construction_count
            .saturating_add(probe.runtime_execution_transaction_construction_count);
    }

    fn ensure_healthy(&self) -> MResult<()> {
        #[cfg(feature = "resident-recovery")]
        self.check_store()?;
        if self.health == ResidentExternalHealth::Healthy {
            Ok(())
        } else {
            Err(MechError::new(
                ResidentExternalCoordinatorPoisoned {
                    health: self.health.clone(),
                },
                None,
            ))
        }
    }

    fn authorize(&self, id: mech_core::ApplicationRequirementId) -> MResult<()> {
        let authority = self
            .authority
            .as_deref()
            .ok_or_else(|| invalid_value("offline coordinator has no live authority".into()))?;
        let requirement = self
            .artifact
            .requirements()
            .get(id)
            .ok_or_else(|| invalid_value("missing external requirement".into()))?;
        authority.authorize(requirement)
    }

    fn authorize_publication<'a>(
        &self,
        locks: &'a PublicationLocks,
    ) -> MResult<Vec<std::sync::RwLockReadGuard<'a, ()>>> {
        let mut guards = Vec::new();
        if let Some(shared) = &locks.0 {
            guards.reserve(shared.len());
            for lock in shared.iter() {
                // Do not wait on a host writer while holding other locks.
                guards.push(lock.try_read().map_err(|_| {
                    invalid_value("resident grant policy is changing or poisoned".into())
                })?);
            }
        }
        self.authorize_turn()?;
        Ok(guards)
    }

    fn authorize_turn(&self) -> MResult<()> {
        // Include requirements of unselected callback alternatives.
        for (id, _) in self.artifact.requirements().iter() {
            self.authorize(id)?;
        }
        Ok(())
    }

    fn ensure_live_bindings(&self) -> MResult<()> {
        if self.authority.is_some()
            && self
                .bound
                .observations()
                .iter()
                .all(|observation| observation.provider_binding.is_some())
            && self
                .bound
                .effects()
                .iter()
                .all(|effect| effect.provider_binding.is_some())
        {
            Ok(())
        } else {
            invalid_coordinator(
                "offline replay coordinator cannot execute live provider operations",
            )
        }
    }

    fn publish_prepared(
        &mut self,
        turn: TurnId,
        prepared_turn: PreparedResidentTurn<'_>,
    ) -> MResult<()> {
        let summary = prepared_turn
            .publish_external(&self.publication_authority)
            .map_err(resident_execution_error)?;
        self.published_state_hash = summary.state_hash;
        self.published_through_turn = turn.get();
        self.structural_probe.publication_store_count = self
            .structural_probe
            .publication_store_count
            .saturating_add(1);
        Ok(())
    }

    fn allocate_turn(&mut self) -> MResult<TurnId> {
        let turn = TurnId::new(self.next_turn).ok_or_else(sequence_exhausted)?;
        self.next_turn = self
            .next_turn
            .checked_add(1)
            .ok_or_else(sequence_exhausted)?;
        Ok(turn)
    }

    fn advance_input_identity(&mut self, range: InputSequenceRange) -> MResult<()> {
        self.next_input = range
            .last()
            .get()
            .checked_add(1)
            .ok_or_else(sequence_exhausted)?;
        Ok(())
    }

    // A rejected turn can retain its receipt but must not seed a later
    // held-value read with any of the aborted packet's candidate values.
    fn discard_unpublished_samples(&mut self) {
        if !self.committed_samples.is_empty() {
            self.latest_live_inputs
                .clone_from(&self.published_live_inputs);
            self.latest_live_input_bytes
                .clone_from(&self.published_live_input_bytes);
            self.latest_live_input_retained_bytes = self.published_live_input_retained_bytes;
        }
    }

    fn remember_published_inputs(&mut self, samples: &[(CellSlotId, u64)]) {
        for &(slot, version) in samples {
            *self
                .committed_samples
                .get_mut(&slot)
                .expect("checked sample slot") = version;
        }
        // The complete captured snapshot was admitted against input_bytes
        // before execution. Value clones retain immutable Arc-backed payloads;
        // clone_from reuses these fixed observation-sized vectors.
        self.published_live_inputs
            .clone_from(&self.latest_live_inputs);
        self.published_live_input_bytes
            .clone_from(&self.latest_live_input_bytes);
        self.published_live_input_retained_bytes = self.latest_live_input_retained_bytes;
        debug_assert!(
            self.published_live_input_retained_bytes <= self.latest_live_input_byte_limit
        );
    }

    fn install_live_inputs(&mut self, batch: &LiveInputBatch) -> MResult<()> {
        self.advance_input_identity(batch.range)?;
        self.remember_input_values(
            batch
                .facts
                .iter()
                .map(|fact| (fact.slot, &fact.value, fact.retained_bytes)),
        );
        Ok(())
    }

    fn remember_live_inputs(&mut self, batch: &CapturedInputBatch) {
        self.remember_input_values(
            batch
                .facts
                .iter()
                .map(|fact| (fact.slot, &fact.value, fact.retained_bytes())),
        );
    }

    fn remember_input_values<'a>(
        &mut self,
        facts: impl Iterator<Item = (CellSlotId, &'a Value, usize)>,
    ) {
        for (i, (slot, value, retained_bytes)) in facts.enumerate() {
            let ordinal = self.fact_ordinal(i, slot);
            self.latest_live_input_retained_bytes = self
                .latest_live_input_retained_bytes
                .checked_sub(self.latest_live_input_bytes[ordinal])
                .and_then(|bytes| bytes.checked_add(retained_bytes))
                .expect("validated live input byte accounting");
            self.latest_live_inputs[ordinal] = Some(value.clone());
            self.latest_live_input_bytes[ordinal] = retained_bytes;
        }
        debug_assert!(
            self.latest_live_input_retained_bytes <= self.latest_live_input_byte_limit,
            "an admitted input batch fits the live snapshot byte limit"
        );
    }
}

fn live_input_retained_bytes_after_replacements(
    mut retained_bytes: usize,
    current_bytes: &[usize],
    replacements: impl IntoIterator<Item = (usize, usize)>,
    retained_byte_limit: usize,
) -> MResult<usize> {
    for (ordinal, replacement_bytes) in replacements {
        let previous = *current_bytes.get(ordinal).ok_or_else(|| {
            invalid_value("live input snapshot ordinal is out of bounds".to_owned())
        })?;
        retained_bytes = retained_bytes
            .checked_sub(previous)
            .and_then(|bytes| bytes.checked_add(replacement_bytes))
            .ok_or_else(|| invalid_value("live input snapshot byte accounting".to_owned()))?;
    }
    if retained_bytes > retained_byte_limit {
        return Err(invalid_value(format!(
            "live input snapshot requires {retained_bytes} retained bytes, maximum {retained_byte_limit}"
        )));
    }
    Ok(retained_bytes)
}

#[cfg(test)]
mod live_input_accounting_tests {
    use super::live_input_retained_bytes_after_replacements;

    #[test]
    fn partial_prefix_is_admitted_against_the_retained_suffix() {
        let error = live_input_retained_bytes_after_replacements(90, &[10, 80], [(0, 30)], 100)
            .unwrap_err();
        assert!(
            error
                .simple_message()
                .contains("live input snapshot requires 110 retained bytes, maximum 100")
        );
    }
}

const CONFLICTING_HOST_PAYLOAD: &str =
    "recorded replay contains conflicting payloads for one activated host source";

fn observations_share_snapshot(
    left: &super::BoundResidentObservation,
    right: &super::BoundResidentObservation,
) -> bool {
    // Persisted snapshots retain the original view identity as well as
    // the schema. A compatible sample alone cannot justify migration.
    left.request.context_name == right.request.context_name
        && observations_share_sample(left, right)
}

fn observations_share_sample(
    left: &super::BoundResidentObservation,
    right: &super::BoundResidentObservation,
) -> bool {
    // Admission checks each view independently. Within a turn, two
    // authorized names for the same observation share one sample.
    observations_share_host_payload(left, right)
        && left.request.operation == right.request.operation
        && left.request.intent == right.request.intent
        && left.request.delivery == right.request.delivery
        && left.unit == right.unit
}

fn observations_share_host_source(
    left: &super::BoundResidentObservation,
    right: &super::BoundResidentObservation,
) -> bool {
    left.request.base_uri == right.request.base_uri && left.request.path == right.request.path
}

fn observations_share_host_payload(
    left: &super::BoundResidentObservation,
    right: &super::BoundResidentObservation,
) -> bool {
    // Replay compares the bytes supplied by one host packet. Its aliases
    // cannot claim different payloads, even through distinct typed views.
    observations_share_host_source(left, right)
        && left.input.schema_key == right.input.schema_key
        && left.input.shape == right.input.shape
}

fn accepted_header(
    turn: TurnId,
    transaction: TransactionId,
    input_range: Option<InputSequenceRange>,
) -> TurnRecordHeader {
    TurnRecordHeader {
        turn_id: turn,
        transaction_id: transaction,
        input_range,
        status: TurnRecordStatus::Accepted,
        failure: None,
    }
}

fn captured_activation_triggers(batch: Option<&CapturedInputBatch>) -> Vec<CellSlotId> {
    batch
        .iter()
        .flat_map(|batch| batch.facts.iter())
        .filter(|fact| fact.trigger)
        .map(|fact| fact.slot)
        .collect()
}

fn prepare_resident_turn<'a>(
    authority: &RuntimeResidentPublicationAuthority,
    samples: &[(CellSlotId, u64)],
    instance: &'a mut ReactiveInstance,
    mode: ResidentExternalTurnMode,
    inputs: &[CapturedValueInput<'_>],
    activation_triggers: &[CellSlotId],
    replies: &mut dyn FnMut(u32) -> Option<Value>,
) -> Result<PreparedResidentTurn<'a>, ResidentExecutionError> {
    #[cfg(feature = "runtime_bench_probes")]
    let _phase = enter(Phase::Scheduling);
    use mech_engine::resident::ResidentTurnRoots;
    let roots = match mode {
        ResidentExternalTurnMode::InitialPublication => ResidentTurnRoots::Initial,
        ResidentExternalTurnMode::ContinuationDrain => ResidentTurnRoots::Continuation,
        ResidentExternalTurnMode::Ordinary | ResidentExternalTurnMode::DriverlessBootstrap => {
            ResidentTurnRoots::Triggers(activation_triggers)
        }
        ResidentExternalTurnMode::ExplicitStep | ResidentExternalTurnMode::ExplicitSnapshotStep => {
            ResidentTurnRoots::ExplicitStep
        }
    };
    instance.prepare_coordinated_turn(authority, samples, inputs, roots, replies)
}

#[derive(Clone, Debug)]
struct MaterializedEffect {
    turn: TurnId,
    id: RuntimeEffectId,
    bound: BoundResidentEffect,
    value: Value,
    payload_hash: ValueHash,
    idempotency_key: String,
    retained_bytes: usize,
}

#[derive(Clone, Debug, Default)]
struct TurnEvidence {
    consumption: Box<[super::ConsumptionReply]>,
    input_range: Option<InputSequenceRange>,
    input_batch_hash: Option<[u8; 32]>,
    effect_count: u32,
    outbox_effect_count: u32,
    transactional_effect_count: u32,
    effect_batch_hash: [u8; 32],
    effect_ids_hash: [u8; 32],
    idempotency_keys_hash: [u8; 32],
}

impl TurnEvidence {
    fn from_input(batch: &CapturedInputBatch) -> Self {
        Self {
            input_range: Some(batch.range),
            input_batch_hash: Some(batch.batch_hash),
            ..Self::default()
        }
    }

    fn recorded_input_hash(&self) -> [u8; 32] {
        if self.input_range.is_some() {
            self.input_batch_hash
                .expect("retained receipt has its input hash")
        } else {
            [0; 32]
        }
    }

    fn with_effects(mut self, effects: &[MaterializedEffect]) -> MResult<Self> {
        self.consumption = effects
            .iter()
            .filter(|e| e.bound.request.intent == mech_core::ResourceIntent::Consume)
            .map(super::ConsumptionReply::capture)
            .collect::<MResult<_>>()?;
        self.effect_count = u32::try_from(effects.len()).map_err(|_| count_overflow())?;
        self.outbox_effect_count = u32::try_from(
            effects
                .iter()
                .filter(|effect| matches!(effect.bound.interaction, ExternalInteraction::Effect(_)))
                .count(),
        )
        .map_err(|_| count_overflow())?;
        self.transactional_effect_count = u32::try_from(
            effects
                .iter()
                .filter(|effect| {
                    matches!(
                        effect.bound.interaction,
                        ExternalInteraction::TransactionalExternal(_)
                    )
                })
                .count(),
        )
        .map_err(|_| count_overflow())?;
        self.effect_batch_hash = effect_batch_hash(effects);
        self.effect_ids_hash = resident_effect_ids_hash(effects.iter().map(|effect| effect.id));
        self.idempotency_keys_hash = resident_idempotency_keys_hash(
            effects.iter().map(|effect| effect.idempotency_key.as_str()),
        );
        Ok(self)
    }

    fn matches_effect_receipt(self, receipt: &ResidentTurnReceiptV1) -> bool {
        self.consumption == receipt.consumption
            && self.effect_count == receipt.effect_count
            && self.outbox_effect_count == receipt.outbox_effect_count
            && self.transactional_effect_count == receipt.transactional_effect_count
            && self.effect_batch_hash == receipt.effect_batch_hash
            && self.effect_ids_hash == receipt.effect_ids_hash
            && self.idempotency_keys_hash == receipt.idempotency_keys_hash
    }
}

struct CaptureFailure {
    captured_prefix: Option<LiveInputBatch>,
    error: MechError,
}

impl CaptureFailure {
    fn without_prefix(error: MechError) -> Self {
        Self {
            captured_prefix: None,
            error,
        }
    }

    fn with_prefix(facts: Vec<LiveInputFact>, error: MechError) -> Self {
        if facts.is_empty() {
            return Self::without_prefix(error);
        }
        match LiveInputBatch::new(facts) {
            Ok(batch) => Self {
                captured_prefix: Some(batch),
                error,
            },
            Err(error) => Self::without_prefix(error),
        }
    }
}

struct ProviderPreparationFailure {
    error: MechError,
    cleanup: Vec<RuntimeEffectFailure>,
}

impl ProviderPreparationFailure {
    fn new(error: MechError, journal: &mut RuntimeEffectJournal) -> Self {
        Self {
            error,
            cleanup: journal.abort_all(),
        }
    }
}

impl MaterializedEffect {
    fn outbox_intent(
        &self,
        delivery: OutboxDeliveryPolicy,
    ) -> OwnedEffectIntent<ResidentOutboxPayload> {
        let effect = self;
        OwnedEffectIntent {
            id: OutboxEffectId {
                turn_id: effect.turn,
                ordinal: effect.bound.ordinal,
            },
            operation: effect.bound.request.operation.clone(),
            target: format!(
                "{}#{}",
                effect.bound.request.base_uri, effect.bound.request.path
            ),
            payload: ResidentOutboxPayload::new(
                effect.bound.requirement,
                effect.value.clone(),
                effect.payload_hash,
                effect.retained_bytes,
            ),
            idempotency_key: effect.idempotency_key.clone(),
            delivery,
        }
    }
}

fn materialize_effects(
    prepared: &PreparedResidentTurn<'_>,
    artifact: &ProgramArtifact,
    bound: &[BoundResidentEffect],
    instance: ReactiveInstanceId,
    turn: TurnId,
) -> MResult<Vec<MaterializedEffect>> {
    materialize_effects_in(None, prepared, artifact, bound, instance, turn)
}

fn materialize_effects_in(
    workspace: Option<Vec<MaterializedEffect>>,
    prepared: &PreparedResidentTurn<'_>,
    artifact: &ProgramArtifact,
    bound: &[BoundResidentEffect],
    instance: ReactiveInstanceId,
    turn: TurnId,
) -> MResult<Vec<MaterializedEffect>> {
    let mut effects = workspace.unwrap_or_else(|| Vec::with_capacity(bound.len()));
    for intent in prepared.effect_intents() {
        let binding = bound
            .iter()
            .find(|binding| binding.ordinal == intent.ordinal)
            .ok_or_else(|| {
                MechError::new(
                    ResidentExternalCoordinatorInvalid {
                        reason: "staged effect has no frozen provider binding".to_owned(),
                    },
                    None,
                )
            })?;
        let value = prepared.materialize_effect_payload(intent.ordinal)?;
        effects.push(materialize_effect(
            binding, value, artifact, instance, turn,
        )?);
    }
    Ok(effects)
}

fn materialize_effect(
    binding: &BoundResidentEffect,
    value: Value,
    artifact: &ProgramArtifact,
    instance: ReactiveInstanceId,
    turn: TurnId,
) -> MResult<MaterializedEffect> {
    let value_schemas = value
        .schemas()
        .ok_or_else(|| invalid_value("effect payload lost its schema table".to_owned()))?;
    let payload_hash = value
        .value_hash(&value_schemas)
        .map_err(|error| invalid_value(format!("effect payload hash failed: {error:?}")))?;
    let retained_bytes = value
        .canonical_payload_len(&value_schemas)
        .map_err(|error| invalid_value(format!("effect payload encoding failed: {error:?}")))?
        .checked_add(core::mem::size_of::<ResidentOutboxPayload>())
        .ok_or_else(|| invalid_value("effect payload byte accounting overflows".to_owned()))?;
    let requirement = artifact
        .requirements()
        .get(binding.requirement)
        .ok_or_else(|| invalid_value("effect requirement disappeared from artifact".to_owned()))?;
    let idempotency_key = resident_idempotency_key(
        instance,
        artifact.revision(),
        turn,
        binding.ordinal,
        requirement,
        // The key for an inputless mutation must be fixed *before* requesting
        // the reply. The receipt still covers the actual payload hash.
        if binding.request.intent == mech_core::ResourceIntent::Consume {
            consumption::REQUEST_HASH
        } else {
            payload_hash
        },
    )?;
    Ok(MaterializedEffect {
        turn,
        id: resident_effect_id(instance, turn, binding.ordinal),
        bound: binding.clone(),
        value,
        payload_hash,
        idempotency_key,
        retained_bytes,
    })
}

fn effect_batch_hash(effects: &[MaterializedEffect]) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(b"mech-resident-effect-batch-v1");
    for effect in effects {
        hash.update(&effect.id.transaction.as_u128().to_le_bytes());
        hash.update(&effect.id.sequence.to_le_bytes());
        hash.update(effect.payload_hash.as_bytes());
        hash.update(effect.idempotency_key.as_bytes());
    }
    *hash.finalize().as_bytes()
}

fn resolve_participant(
    binding: &crate::resource::RuntimeResidentProviderBinding,
    intent: RuntimeResourceWriteIntent,
    id: RuntimeEffectId,
    key: &str,
    decision: crate::RuntimeParticipantDecision,
) -> MResult<()> {
    let participant = binding
        .participant(intent)?
        .ok_or_else(|| invalid_value("provider lacks isolated decision recovery".into()))?;
    crate::runtime::extension::invoke_extension(
        format_args!("resource provider `{}`", binding.scheme()),
        "resolve",
        || participant.resolve(id, key, decision),
    )
}

fn request_write_intent(effect: &BoundResidentEffect) -> MResult<RuntimeResourceWriteIntent> {
    super::provider::write_intent(&effect.request)
        .ok_or_else(|| invalid_value("effect requirement is not a write".into()))
}

fn prepared_protocol_matches(
    interaction: &ExternalInteraction,
    protocol: RuntimeEffectProtocol,
) -> bool {
    match interaction {
        ExternalInteraction::Effect(_) => protocol == RuntimeEffectProtocol::AfterCommit,
        ExternalInteraction::TransactionalExternal(contract) => match contract.protocol {
            TransactionalEffectProtocol::PrepareCommit => {
                protocol == RuntimeEffectProtocol::Transactional
            }
            TransactionalEffectProtocol::PrepareCommitCompensate => {
                protocol == RuntimeEffectProtocol::Compensatable
            }
        },
        _ => false,
    }
}

pub(super) fn resident_scalar_bytes(kind: ResidentValueKind) -> usize {
    match kind {
        ResidentValueKind::Bool => 1,
        ResidentValueKind::Index | ResidentValueKind::F64 => 8,
        // String payloads are dynamic. Reserve a conservative bounded lane
        // before provider capture/effect materialization; numeric estimates
        // remain exact and structurally unchanged.
        ResidentValueKind::String => 64 * 1_024,
        // Composite snapshots may contain dynamic strings. Reserve the same
        // conservative bounded lane used by scalar strings; exact retained
        // bytes are still checked when the canonical payload is prepared.
        ResidentValueKind::Snapshot => 64 * 1_024,
    }
}

fn failures_hash(failures: &[RuntimeEffectFailure]) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    hash.update(b"mech-resident-external-failure-v1");
    for failure in failures {
        hash.update(&failure.effect_id.transaction.as_u128().to_le_bytes());
        hash.update(&failure.effect_id.sequence.to_le_bytes());
        hash.update(format!("{:?}", failure.phase).as_bytes());
        hash.update(failure.message.as_bytes());
    }
    *hash.finalize().as_bytes()
}

fn resident_execution_error(error: ResidentExecutionError) -> MechError {
    invalid_value(format!("resident candidate failed: {error:?}"))
}

fn invalid_value(reason: String) -> MechError {
    MechError::new(ResidentExternalCoordinatorInvalid { reason }, None)
}

fn invalid_coordinator<T>(reason: &'static str) -> MResult<T> {
    Err(invalid_value(reason.to_owned()))
}

fn sequence_exhausted() -> MechError {
    invalid_value("resident external identity sequence exhausted".to_owned())
}

fn count_overflow() -> MechError {
    invalid_value("resident external receipt count exceeds u32".to_owned())
}

fn bounded_failure_message(error: &MechError) -> String {
    let rendered = format!("{error:?}");
    if rendered.len() <= MAX_FAILURE_MESSAGE_BYTES {
        return rendered;
    }
    let mut end = MAX_FAILURE_MESSAGE_BYTES;
    while !rendered.is_char_boundary(end) {
        end -= 1;
    }
    let mut bounded = rendered[..end].to_owned();
    bounded.shrink_to_fit();
    bounded
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnsupportedResidentDurability {
    pub durability: ResidentDurabilityPolicy,
}

impl MechErrorKind for UnsupportedResidentDurability {
    fn name(&self) -> &str {
        "UnsupportedResidentDurability"
    }
    fn message(&self) -> String {
        format!(
            "resident durability {:?} is not implemented in resident external execution",
            self.durability
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentExternalCoordinatorInvalid {
    pub reason: String,
}

impl MechErrorKind for ResidentExternalCoordinatorInvalid {
    fn name(&self) -> &str {
        "ResidentExternalCoordinatorInvalid"
    }
    fn message(&self) -> String {
        self.reason.clone()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentPreparedEffectProtocolMismatch {
    pub effect: RuntimeEffectId,
    pub actual: RuntimeEffectProtocol,
}

impl MechErrorKind for ResidentPreparedEffectProtocolMismatch {
    fn name(&self) -> &str {
        "ResidentPreparedEffectProtocolMismatch"
    }
    fn message(&self) -> String {
        format!(
            "resident effect {} returned unexpected protocol {:?}",
            self.effect, self.actual
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentExternalCoordinatorPoisoned {
    pub health: ResidentExternalHealth,
}

impl MechErrorKind for ResidentExternalCoordinatorPoisoned {
    fn name(&self) -> &str {
        "ResidentExternalCoordinatorPoisoned"
    }
    fn message(&self) -> String {
        format!(
            "resident external coordinator is poisoned: {:?}",
            self.health
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentExternalCleanupFailed {
    pub turn: TurnId,
    pub failures: Vec<RuntimeEffectFailure>,
}

impl MechErrorKind for ResidentExternalCleanupFailed {
    fn name(&self) -> &str {
        "ResidentExternalCleanupFailed"
    }
    fn message(&self) -> String {
        format!("resident external cleanup failed for turn {}", self.turn)
    }
}
