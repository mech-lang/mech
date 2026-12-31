use std::collections::VecDeque;

use mech_core::{MResult, MechError};

use crate::turn_record::{AccountedRecord, LedgerSequence};

use super::{
    CapacityController, LedgerPermit, PreparedLedgerAppend, RecordEstimate, TurnLedger,
    capacity::LedgerAllocationFailed, prepare, reserve,
};

/// A bounded FIFO ledger that retains owned records until explicitly drained.
#[derive(Debug)]
pub struct RetainedTurnLedger<R> {
    records: VecDeque<(LedgerSequence, R)>,
    record_bytes: VecDeque<usize>,
    controller: CapacityController,
}

impl<R> RetainedTurnLedger<R> {
    pub fn new(max_records: usize, max_bytes: usize) -> MResult<Self> {
        let controller = CapacityController::new(max_records, max_bytes)?;
        let mut records = VecDeque::new();
        records.try_reserve_exact(max_records).map_err(|_| {
            MechError::new(
                LedgerAllocationFailed {
                    resource: "record slots",
                },
                None,
            )
        })?;
        let mut record_bytes = VecDeque::new();
        record_bytes.try_reserve_exact(max_records).map_err(|_| {
            MechError::new(
                LedgerAllocationFailed {
                    resource: "record accounting slots",
                },
                None,
            )
        })?;
        Ok(Self {
            records,
            record_bytes,
            controller,
        })
    }

    #[cfg(any(
        test,
        feature = "runtime_bench_probes",
        feature = "resident_ekf_benchmarks"
    ))]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    #[cfg(any(test, feature = "runtime_bench_probes"))]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    #[cfg(any(test, feature = "runtime_bench_probes"))]
    pub fn retained_bytes(&self) -> usize {
        self.controller.retained().bytes
    }

    #[cfg(feature = "resident-recovery")]
    pub(crate) fn next_sequence(&self) -> MResult<LedgerSequence> {
        self.controller.next_sequence()
    }

    /// Only used by a coordinator installing a private, freshly allocated
    /// ledger. Never allow restoration to rewind a running stream.
    #[cfg(feature = "resident-recovery")]
    pub(crate) fn restore_entries(
        &mut self,
        next: LedgerSequence,
        entries: Vec<(LedgerSequence, R)>,
    ) -> MResult<()>
    where
        R: AccountedRecord,
    {
        let mut last = 0;
        for (sequence, record) in entries {
            if sequence.get() <= last || sequence >= next {
                return Err(super::invalid_permit("invalid retained ledger sequence"));
            }
            self.controller
                .set_next_sequence(sequence.get().try_into().unwrap());
            let permit = self.reserve(RecordEstimate {
                records: 1,
                bytes: record.retained_bytes(),
            })?;
            let prepared = self.prepare_append(permit, record)?;
            self.append(prepared);
            last = sequence.get();
        }
        self.controller
            .set_next_sequence(next.get().try_into().unwrap());
        Ok(())
    }

    pub fn iter(&self) -> impl Iterator<Item = (LedgerSequence, &R)> {
        self.records
            .iter()
            .map(|(sequence, record)| (*sequence, record))
    }

    #[cfg(feature = "resident_ekf_benchmarks")]
    pub fn last(&self) -> Option<(LedgerSequence, &R)> {
        self.records
            .back()
            .map(|(sequence, record)| (*sequence, record))
    }

    pub fn pop_front(&mut self) -> Option<(LedgerSequence, R)> {
        let entry = self.records.pop_front()?;
        let bytes = self
            .record_bytes
            .pop_front()
            .expect("retained record byte accounting entry");
        self.controller.release_retained(1, bytes);
        Some(entry)
    }


    /// Bind the same capacity and sequence as an append whose history is
    /// released at commit, without constructing the record payload.
    #[cfg(feature = "resident-external")]
    pub(crate) fn prepare_discard(
        &self,
        permit: LedgerPermit,
        bytes: usize,
    ) -> MResult<PreparedLedgerAppend<()>> {
        let (controller, reservation) =
            super::prepare_reservation(&self.controller, permit, 1, bytes)?;
        Ok(PreparedLedgerAppend {
            controller,
            reservation: Some(reservation),
            record: Some(()),
        })
    }

    #[cfg(feature = "resident-external")]
    pub(crate) fn append_discarded(
        &mut self,
        prepared: PreparedLedgerAppend<()>,
    ) -> LedgerSequence {
        let reservation = prepared.reservation();
        self.controller
            .commit_prepared(prepared.controller(), reservation);
        let (_, ()) = prepared.into_parts();
        self.controller
            .release_retained(reservation.records, reservation.bytes);
        reservation.sequence
    }

    #[cfg(any(test, feature = "runtime_bench_probes"))]
    pub fn drain(&mut self) -> RetainedLedgerDrain<'_, R> {
        RetainedLedgerDrain { ledger: self }
    }

    #[cfg(test)]
    pub(super) fn set_sequence_for_test(&self, next: core::num::NonZeroU64) {
        self.controller.set_next_sequence(next);
    }
}

impl<R: AccountedRecord> TurnLedger<R> for RetainedTurnLedger<R> {
    fn reserve(&self, estimate: RecordEstimate) -> MResult<LedgerPermit> {
        reserve(&self.controller, estimate)
    }

    fn prepare_append(&self, permit: LedgerPermit, record: R) -> MResult<PreparedLedgerAppend<R>> {
        prepare(&self.controller, permit, record)
    }

    fn append(&mut self, prepared: PreparedLedgerAppend<R>) -> LedgerSequence {
        let reservation = prepared.reservation();
        let sequence = reservation.sequence;
        self.controller
            .commit_prepared(prepared.controller(), reservation);
        let (_, record) = prepared.into_parts();
        self.records.push_back((sequence, record));
        self.record_bytes.push_back(reservation.bytes);
        sequence
    }
}

#[cfg(any(test, feature = "runtime_bench_probes"))]
pub struct RetainedLedgerDrain<'a, R> {
    ledger: &'a mut RetainedTurnLedger<R>,
}

#[cfg(any(test, feature = "runtime_bench_probes"))]
impl<R> Iterator for RetainedLedgerDrain<'_, R> {
    type Item = (LedgerSequence, R);

    fn next(&mut self) -> Option<Self::Item> {
        self.ledger.pop_front()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.ledger.len();
        (len, Some(len))
    }
}

#[cfg(any(test, feature = "runtime_bench_probes"))]
impl<R> ExactSizeIterator for RetainedLedgerDrain<'_, R> {}

#[cfg(any(test, feature = "runtime_bench_probes"))]
impl<R> Drop for RetainedLedgerDrain<'_, R> {
    fn drop(&mut self) {
        while self.ledger.pop_front().is_some() {}
    }
}
