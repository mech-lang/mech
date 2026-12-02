//! A proved native word can retain its full logical source obligation without
//! constructing a canonical wrapper. Ordinary canonical import semantics and
//! their alias registry are deliberately independent of this representation.
use super::*;

/// Cached facts about one exact immutable scalar source. The private fields
/// cannot be supplied by an image, and every claim checks all owner identities.
#[doc(hidden)]
#[derive(Debug)]
pub struct ScalarSnapshotImportWitness {
    data: Weak<FrozenSnapshotData>,
    schemas: Weak<SchemaTable>,
    shape: Weak<ShapeInstance>,
    retained: u64,
    nodes: u64,
}
impl ScalarSnapshotImportWitness {
    fn matches(&self, value: &Value) -> bool {
        self.data.as_ptr() == Arc::as_ptr(&value.root.data)
            && value
                .schemas
                .as_ref()
                .is_some_and(|schemas| self.schemas.as_ptr() == Arc::as_ptr(schemas))
            && self.shape.as_ptr() == Arc::as_ptr(&value.shape)
    }
}
impl Value {
    /// Compile-time facts for plain scalar literals, including Index selectors.
    /// This method grants no permission to omit a canonical reader; the caller
    /// must separately prove every source use consumes only the native word.
    #[doc(hidden)]
    pub fn scalar_snapshot_import_witness(
        &self,
    ) -> crate::MemoryRuntimeResult<Option<ScalarSnapshotImportWitness>> {
        if !matches!(
            self.data(),
            ValueData::Bool(_)
                | ValueData::U8(_)
                | ValueData::U16(_)
                | ValueData::U32(_)
                | ValueData::U64(_)
                | ValueData::I64(_)
                | ValueData::F64(_)
                | ValueData::Index(_)
        ) {
            return Ok(None);
        }
        let (retained, nodes) = self.memory_budget_ownership_witness()?;
        Ok(Some(ScalarSnapshotImportWitness {
            data: Arc::downgrade(&self.root.data),
            schemas: Arc::downgrade(self.schemas.as_ref().expect("checked ownership schema")),
            shape: Arc::downgrade(&self.shape),
            retained,
            nodes,
        }))
    }

    /// Retain the exact independent import obligation, without materializing
    /// or registering any canonical Value. The compiler owns the read-use
    /// proof; this API only owns resource admission. A source already admitted
    /// in this account declines so its existing real alias remains canonical.
    #[doc(hidden)]
    pub fn claim_scalar_snapshot_import(
        &self,
        witness: &ScalarSnapshotImportWitness,
        reservation: &mut crate::ManagedMemoryReservation,
    ) -> crate::MemoryRuntimeResult<Option<crate::ScalarSnapshotClaim>> {
        if !witness.matches(self) {
            return Err(crate::MemoryRuntimeError::CandidateValidationFailed {
                object: None,
                reason: "scalar import witness belongs to another source".into(),
            });
        }
        let budget = reservation.budget();
        if self.memory_budget_retained_bytes(&budget).is_some() {
            return Ok(None);
        }
        let admitted =
            self.unshared_memory_budget_admission_for_required(&budget, witness.retained)?;
        if admitted > reservation.capacity_bytes() {
            return Err(crate::MemoryRuntimeError::BudgetExceeded {
                operation: None,
                requested: admitted,
                limit: reservation.capacity_bytes(),
            });
        }
        // The ordinary caller clones its plan constant, so both original
        // registration and shared-wrapper checks remain logical obligations.
        budget.check_snapshot_import_allocation(
            Self::budget_registration_allocation_bytes(),
            core::mem::align_of::<SnapshotBudgetRegistration>() as u32,
        )?;
        budget.check_snapshot_import_allocation(
            core::mem::size_of::<FrozenSnapshotStorage>() as u64,
            core::mem::align_of::<FrozenSnapshotStorage>() as u32,
        )?;
        reservation
            .split_scalar_snapshot_capacity(admitted, witness.nodes, witness.retained)
            .map(Some)
    }
}

/// Closed, consecutive imports for source-proved primitive word literals.
/// This recipe retains its exact immutable sources and supplies only pooled
/// byte and node obligations. The compiler proves all native word readers.
#[doc(hidden)]
#[derive(Debug)]
pub struct ScalarSnapshotImportRun {
    sources: Box<[Value]>,
    peak: u64,
    capacity: u64,
    nodes: u64,
    retained: u64,
}

impl ScalarSnapshotImportRun {
    pub fn prepare<'a>(
        sources: impl IntoIterator<Item = (&'a Value, &'a ScalarSnapshotImportWitness, u64)>,
    ) -> Option<Self> {
        let (mut peak, mut capacity, mut nodes, mut retained) = (0u64, 0u64, 0u64, 0u64);
        let mut exact = Vec::new();
        for (source, witness, bound) in sources {
            if !witness.matches(source)
                || matches!(source.data(), ValueData::Index(_))
                || !Self::independent(source)
            {
                return None;
            }
            let admitted = witness
                .retained
                .checked_add(Value::budget_registration_allocation_bytes())?;
            if admitted > bound {
                return None;
            }
            peak = peak.max(capacity.checked_add(bound)?);
            capacity = capacity.checked_add(admitted)?;
            nodes = nodes.checked_add(witness.nodes)?;
            retained = retained.checked_add(witness.retained)?;
            exact.push(source.clone());
        }
        (exact.len() > 1).then(|| Self {
            sources: exact.into_boxed_slice(),
            peak,
            capacity,
            nodes,
            retained,
        })
    }

    fn independent(source: &Value) -> bool {
        source.root.memory_budget.is_none() && source.root.data.ownership.get().is_none()
    }

    pub fn retained_bytes(&self) -> u64 {
        self.retained
    }

    /// Admit the original peak temporary capacity and the final live nodes in
    /// one step. A refused claim releases its reservation before ordered replay.
    #[inline(never)]
    pub fn try_claim(
        &self,
        budget: &crate::ManagedMemoryBudget,
    ) -> Option<crate::ScalarSnapshotClaimPool> {
        if budget.snapshot_import_failure_armed() || !self.sources.iter().all(Self::independent) {
            return None;
        }
        let mut reservation = budget.reserve_capacity(self.peak).ok()?;
        let claim = reservation
            .split_scalar_snapshot_capacity(self.capacity, self.nodes, self.retained)
            .ok()?;
        let mut pool = crate::ScalarSnapshotClaimPool::default();
        pool.retain(claim).ok()?;
        Some(pool)
    }
}


#[cfg(test)]
#[path = "scalar_claims_tests.rs"]
mod tests;
