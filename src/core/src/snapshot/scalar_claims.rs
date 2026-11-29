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
    /// Compile-time facts for the maintained primitive native scalar kinds.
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

/// A real canonical owner or the resource-only representation of a proved
/// word. An optional claim also represents the empty slot. Safe enum layout
/// reuses Value's pointer niche; no payload is reinterpreted or made fake.
#[doc(hidden)]
#[derive(Debug)]
pub enum SnapshotSlot {
    Canonical(Value),
    ScalarClaim(Option<crate::ScalarSnapshotClaim>),
}
impl Default for SnapshotSlot {
    fn default() -> Self {
        Self::ScalarClaim(None)
    }
}
impl From<Option<Value>> for SnapshotSlot {
    fn from(value: Option<Value>) -> Self {
        value.map_or_else(Self::default, Self::Canonical)
    }
}
impl SnapshotSlot {
    pub fn as_ref(&self) -> Option<&Value> {
        match self {
            Self::Canonical(value) => Some(value),
            Self::ScalarClaim(_) => None,
        }
    }
    pub fn is_none(&self) -> bool {
        matches!(self, Self::ScalarClaim(None))
    }
    pub fn is_some(&self) -> bool {
        !self.is_none()
    }
    pub fn take(&mut self) -> Option<Value> {
        // A request for a canonical owner cannot consume a resource-only claim.
        if !matches!(self, Self::Canonical(_)) {
            return None;
        }
        let Self::Canonical(value) = core::mem::take(self) else {
            unreachable!()
        };
        Some(value)
    }
    pub fn memory_budget_retained_bytes(&self, budget: &crate::ManagedMemoryBudget) -> Option<u64> {
        match self {
            Self::Canonical(value) => value.memory_budget_retained_bytes(budget),
            Self::ScalarClaim(claim) => claim.as_ref()?.memory_budget_retained_bytes(budget),
        }
    }
}

#[cfg(test)]
#[path = "scalar_claims_tests.rs"]
mod tests;
