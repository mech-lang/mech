use mech_core::{
    InstanceEpoch, LayoutGeneration, PlanGeneration, ProgramRevision, ReactiveInstanceId,
};

use crate::turn_record::{AccountedRecord, OwnedTurnRecord, sealed::Sealed};

#[cfg_attr(
    feature = "resident-recovery",
    derive(serde::Serialize, serde::Deserialize)
)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ResidentExternalTurnMode {
    Ordinary = 0,
    InitialPublication = 1,
    DriverlessBootstrap = 2,
    ExplicitStep = 3,
    ContinuationDrain = 4,
    ExplicitSnapshotStep = 5,
}

impl ResidentExternalTurnMode {
    pub const fn reuses_input_snapshot(self) -> bool {
        matches!(self, Self::ExplicitStep | Self::ContinuationDrain)
    }

    pub const fn admits_trigger_facts(self) -> bool {
        matches!(self, Self::Ordinary | Self::DriverlessBootstrap)
    }
}

#[cfg_attr(
    feature = "resident-recovery",
    derive(serde::Serialize, serde::Deserialize)
)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentTurnReceiptV1 {
    pub version: u16,
    pub instance: ReactiveInstanceId,
    pub program_revision: ProgramRevision,
    pub plan_generation: PlanGeneration,
    pub layout_generation: LayoutGeneration,
    pub input_batch_hash: [u8; 32],
    pub mode: ResidentExternalTurnMode,
    pub before_epoch: InstanceEpoch,
    pub after_epoch: Option<InstanceEpoch>,
    pub state_hash: u64,
    pub touched_slots: u32,
    pub changed_slots: u32,
    pub executed_nodes: u32,
    pub effect_count: u32,
    pub outbox_effect_count: u32,
    pub transactional_effect_count: u32,
    pub effect_batch_hash: [u8; 32],
    pub effect_ids_hash: [u8; 32],
    pub idempotency_keys_hash: [u8; 32],
    /// Replies of the selected isolated input sites, in execution order.
    #[cfg_attr(
        feature = "resident-recovery",
        serde(default, skip_serializing_if = "is_empty")
    )]
    pub(super) consumption: Box<[ConsumptionReply]>,
}

#[cfg(feature = "resident-recovery")]
fn is_empty(items: &[ConsumptionReply]) -> bool {
    items.is_empty()
}

#[cfg_attr(
    feature = "resident-recovery",
    derive(serde::Serialize, serde::Deserialize)
)]
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ConsumptionReply {
    pub ordinal: u32,
    pub value: mech_core::ValueDraft,
    pub retained_bytes: usize,
}

// Snapshot drafts store floating components as bit patterns, including
// signed zeros. Equality of the retained payload is structural and exact.
impl Eq for ConsumptionReply {}

impl ResidentTurnReceiptV1 {
    pub const VERSION: u16 = 1;
    pub(super) const RETAINED_BYTES: usize = core::mem::size_of::<Self>();
}

impl Sealed for ResidentTurnReceiptV1 {}

impl AccountedRecord for ResidentTurnReceiptV1 {
    fn retained_bytes(&self) -> usize {
        self.consumption
            .iter()
            .fold(Self::RETAINED_BYTES, |bytes, r| {
                bytes.saturating_add(r.retained_bytes)
            })
    }
}

pub type ResidentTurnRecord = OwnedTurnRecord<ResidentTurnReceiptV1>;
