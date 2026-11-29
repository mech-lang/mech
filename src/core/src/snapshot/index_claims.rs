//! A narrow Index observation backed by the exact live independent source claim.
//! No immutable Value is tagged, registered, published or made writable here.
use super::*;

/// Scoped ownership and exact immutable identity for one source Index literal.
/// This is not a canonical owner and cannot be supplied by a serialized image.
#[doc(hidden)]
#[derive(Debug)]
pub struct IndexSnapshotClaim {
    obligation: crate::ScalarSnapshotClaim,
    data: Weak<FrozenSnapshotData>,
    schemas: Weak<SchemaTable>,
    shape: Weak<ShapeInstance>,
}
impl IndexSnapshotClaim {
    /// Match the original immutable source before lending a read observation.
    /// The borrow prevents the real byte/node claim from retiring while read.
    pub fn observe<'a>(&'a self, source: &'a Value) -> Option<AdmittedIndexSnapshot<'a>> {
        if self.data.as_ptr() != Arc::as_ptr(&source.root.data)
            || !source
                .schemas
                .as_ref()
                .is_some_and(|schemas| self.schemas.as_ptr() == Arc::as_ptr(schemas))
            || self.shape.as_ptr() != Arc::as_ptr(&source.shape)
            || !matches!(source.data(), ValueData::Index(index) if *index != 0)
            || !source.shape.parameter_values().is_empty()
        {
            return None;
        }
        Some(AdmittedIndexSnapshot {
            source,
            claim: &self.obligation,
        })
    }

    pub fn obligation(&self) -> &crate::ScalarSnapshotClaim {
        &self.obligation
    }
}

/// Read-only source observation. Only `retained_in` establishes admission for
/// the caller's CURRENT account. `source()` remains an unregistered source
/// Value; ordinary canonical APIs do not inherit this observation's rights.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct AdmittedIndexSnapshot<'a> {
    source: &'a Value,
    claim: &'a crate::ScalarSnapshotClaim,
}
impl<'a> AdmittedIndexSnapshot<'a> {
    pub fn source(self) -> &'a Value {
        self.source
    }
    pub fn retained_in(self, memory: &crate::ManagedMemoryBudget) -> Option<(u64, u64)> {
        Some((
            self.claim.memory_budget_retained_bytes(memory)?,
            self.claim.memory_budget_retained_nodes(memory)?,
        ))
    }
}
impl Value {
    /// Retain the full ordinary independent import obligation and source
    /// identities. The compiler must separately prove each selector use; this
    /// method never grants a different source or a canonical arena handle.
    #[doc(hidden)]
    pub fn claim_index_snapshot_import(
        &self,
        witness: &ScalarSnapshotImportWitness,
        reservation: &mut crate::ManagedMemoryReservation,
    ) -> crate::MemoryRuntimeResult<Option<IndexSnapshotClaim>> {
        if !matches!(self.data(), ValueData::Index(index) if *index != 0) {
            return Ok(None);
        }
        Ok(self
            .claim_scalar_snapshot_import(witness, reservation)?
            .map(|obligation| IndexSnapshotClaim {
                obligation,
                data: Arc::downgrade(&self.root.data),
                schemas: Arc::downgrade(self.schemas.as_ref().expect("checked Index schema")),
                shape: Arc::downgrade(&self.shape),
            }))
    }
}

#[cfg(test)]
#[path = "index_claims_tests.rs"]
mod tests;
