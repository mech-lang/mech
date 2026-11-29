//! Invocation-scoped obligations for proved immutable native scalar constants.
//! Ordinary canonical value storage remains Option<Value>, without extra tags.
use super::{NativeProgramExecutionError as Error, invalid};
use mech_core::{ScalarSnapshotClaim, Value};

pub(super) struct ConstantClaims {
    claims: Vec<ScalarSnapshotClaim>,
}
impl ConstantClaims {
    const INITIAL: usize = 4;

    fn bytes(capacity: usize) -> Option<usize> {
        capacity.checked_mul(core::mem::size_of::<ScalarSnapshotClaim>())
    }
    fn funded(count: usize, old: usize, new: usize) -> bool {
        let physical = old
            .checked_add(new)
            .and_then(Self::bytes)
            .and_then(|n| n.checked_add(core::mem::size_of::<Self>()));
        let funded = u64::try_from(count)
            .ok()
            .and_then(|n| n.checked_mul(Value::memory_budget_claim_metadata_bytes()));
        physical
            .and_then(|n| u64::try_from(n).ok())
            .zip(funded)
            .is_some_and(|(physical, funded)| physical <= funded)
    }
    pub(super) fn supported() -> bool {
        Self::funded(1, 0, Self::INITIAL)
    }
    fn allocation_error(capacity: usize) -> Error {
        mech_core::MemoryRuntimeError::AllocationFailed {
            object: None,
            requested: Self::bytes(capacity)
                .and_then(|n| u64::try_from(n).ok())
                .unwrap_or(u64::MAX),
            alignment: core::mem::align_of::<ScalarSnapshotClaim>() as u32,
            space: mech_core::MemorySpace::Host,
        }
        .into()
    }
    /// Each successful claim retains its original complete canonical bill.
    /// The bank's actual allocations fit inside the metadata it eliminates,
    /// including old/new Vec blocks coexisting during a growth operation.
    pub(super) fn push(
        owner: &mut Option<Box<Self>>,
        claim: ScalarSnapshotClaim,
    ) -> Result<(), Error> {
        if let Some(owner) = owner {
            let count = owner
                .claims
                .len()
                .checked_add(1)
                .ok_or_else(|| invalid("scalar claim count overflows"))?;
            if owner.claims.len() == owner.claims.capacity() {
                let old = owner.claims.capacity();
                let new = old
                    .checked_mul(2)
                    .ok_or_else(|| invalid("scalar claim capacity overflows"))?;
                if !Self::funded(count, old, new) {
                    return Err(invalid("scalar claim growth exceeds source metadata"));
                }
                owner
                    .claims
                    .try_reserve_exact(new - owner.claims.len())
                    .map_err(|_| Self::allocation_error(new))?;
                if owner.claims.capacity() != new {
                    return Err(invalid("scalar claim allocator changed exact capacity"));
                }
            }
            owner.claims.push(claim);
        } else {
            if !Self::supported() {
                return Err(invalid("scalar claim bank exceeds source metadata"));
            }
            let mut claims = Vec::new();
            claims
                .try_reserve_exact(Self::INITIAL)
                .map_err(|_| Self::allocation_error(Self::INITIAL))?;
            if claims.capacity() != Self::INITIAL {
                return Err(invalid("scalar claim allocator changed initial capacity"));
            }
            claims.push(claim);
            *owner = Some(Box::new(Self { claims }));
        }
        Ok(())
    }
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.claims.len()
    }
    #[cfg(test)]
    pub(super) fn physical_bytes(&self) -> usize {
        Self::bytes(self.claims.capacity()).unwrap() + core::mem::size_of::<Self>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scalar_constant_owners_scoped_bank_growth_fits_every_source_prefix() {
        assert!(ConstantClaims::supported());
        let mut capacity = ConstantClaims::INITIAL;
        for count in 1..=65_537 {
            if count > capacity {
                assert!(ConstantClaims::funded(count, capacity, capacity * 2));
                capacity *= 2;
            }
            assert!(ConstantClaims::funded(count, 0, capacity));
        }
        assert!(!ConstantClaims::funded(1, usize::MAX, 1));
        assert!(!ConstantClaims::funded(0, 0, ConstantClaims::INITIAL));
    }
}
