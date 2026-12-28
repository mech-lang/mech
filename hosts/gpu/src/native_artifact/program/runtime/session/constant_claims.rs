//! Scoped ownership of admitted word and Index constants for a complete call.
use super::{NativeProgramExecutionError as Error, invalid};
use mech_core::snapshot::IndexSnapshotClaim;
use mech_core::{ScalarSnapshotClaim, ScalarSnapshotClaimPool, Value};

struct IndexClaim {
    slot: u32,
    constant: u32,
    claim: IndexSnapshotClaim,
}

#[derive(Default)]
pub(in crate::native_artifact::program::runtime) struct ConstantClaims {
    words: ScalarSnapshotClaimPool,
    word_count: usize,
    indices: Vec<IndexClaim>,
}

impl ConstantClaims {
    fn bytes(index_capacity: usize) -> Option<usize> {
        index_capacity
            .checked_mul(size_of::<IndexClaim>())?
            .checked_add(size_of::<Self>())
    }

    // The independent source claims fund this private backing. Include both
    // old and new index buffers while a partially populated table grows.
    fn funded(count: usize, capacity: usize) -> bool {
        Self::bytes(capacity)
            .and_then(|bytes| u64::try_from(bytes).ok())
            .zip(
                u64::try_from(count)
                    .ok()
                    .and_then(|n| n.checked_mul(Value::memory_budget_claim_metadata_bytes())),
            )
            .is_some_and(|(physical, source)| physical <= source)
    }

    pub(super) fn supported() -> bool {
        Self::funded(1, 1)
            && Self::funded(2, 3)
            && size_of::<IndexClaim>()
                .checked_mul(5)
                .and_then(|bytes| u64::try_from(bytes).ok())
                .zip(Value::memory_budget_claim_metadata_bytes().checked_mul(2))
                .is_some_and(|(physical, source)| physical <= source)
    }

    fn owner(owner: &mut Option<Box<Self>>) -> &mut Self {
        owner.get_or_insert_with(Box::default)
    }

    pub(super) fn push_scalar(
        owner: &mut Option<Box<Self>>,
        claim: ScalarSnapshotClaim,
    ) -> Result<(), Error> {
        let owner = Self::owner(owner);
        let count = owner
            .word_count
            .checked_add(1)
            .ok_or_else(|| invalid("literal word count overflows"))?;
        owner.words.retain(claim)?;
        owner.word_count = count;
        Ok(())
    }

    pub(super) fn push_scalar_run(
        owner: &mut Option<Box<Self>>,
        claims: ScalarSnapshotClaimPool,
        words: usize,
    ) -> Result<(), Error> {
        let owner = Self::owner(owner);
        let count = owner
            .word_count
            .checked_add(words)
            .ok_or_else(|| invalid("literal word count overflows"))?;
        owner.words.retain_pool(claims)?;
        owner.word_count = count;
        Ok(())
    }

    pub(super) fn push_index(
        owner: &mut Option<Box<Self>>,
        slot: u32,
        constant: u32,
        claim: IndexSnapshotClaim,
    ) -> Result<(), Error> {
        let owner = Self::owner(owner);
        if owner.indices.len() == owner.indices.capacity() {
            let count = owner
                .word_count
                .checked_add(owner.indices.len())
                .and_then(|n| n.checked_add(1))
                .ok_or_else(|| invalid("literal count overflows"))?;
            let old = owner.indices.capacity();
            let grow = old.div_ceil(2).max(1);
            let new = old
                .checked_add(grow)
                .ok_or_else(|| invalid("literal Index capacity overflows"))?;
            if !old
                .checked_add(new)
                .is_some_and(|both| Self::funded(count, both))
            {
                return Err(invalid("literal Index storage exceeds source metadata"));
            }
            owner.indices.try_reserve_exact(grow).map_err(|_| {
                mech_core::MemoryRuntimeError::AllocationFailed {
                    object: None,
                    requested: new
                        .checked_mul(size_of::<IndexClaim>())
                        .and_then(|n| u64::try_from(n).ok())
                        .unwrap_or(u64::MAX),
                    alignment: align_of::<IndexClaim>() as u32,
                    space: mech_core::MemorySpace::Host,
                }
            })?;
            if owner.indices.capacity() != new {
                return Err(invalid("literal Index bank changed exact capacity"));
            }
        }
        owner.indices.push(IndexClaim {
            slot,
            constant,
            claim,
        });
        Ok(())
    }

    pub(in crate::native_artifact::program::runtime) fn observe_index<'a>(
        &'a self,
        slot: u32,
        descriptor: &'a crate::native_artifact::NativeProgramDescriptor,
    ) -> Result<Option<mech_core::snapshot::AdmittedIndexSnapshot<'a>>, Error> {
        let Some(entry) = self.indices.iter().find(|entry| entry.slot == slot) else {
            return Ok(None);
        };
        let constant = descriptor
            .metadata()
            .plan
            .constants()
            .get(entry.constant as usize)
            .ok_or_else(|| invalid("claimed Index lost source constant"))?;
        if constant.value().get() != slot {
            return Err(invalid("claimed Index source slot differs"));
        }
        entry
            .claim
            .observe(constant.constant())
            .map(Some)
            .ok_or_else(|| invalid("claimed Index source identity differs"))
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.word_count + self.indices.len()
    }
    #[cfg(test)]
    pub(super) fn index_len(&self) -> usize {
        self.indices.len()
    }
    #[cfg(test)]
    pub(super) fn physical_bytes(&self) -> usize {
        Self::bytes(self.indices.capacity()).unwrap()
    }
}

#[cfg(test)]
#[test]
fn scalar_constant_owners_pooled_storage_fits_each_mixed_growth_prefix() {
    assert!(ConstantClaims::supported());
    for (word_interval, words_first) in [(1, true), (2, true), (3, true), (17, false), (1, false)] {
        let (mut indices, mut capacity) = (0usize, 0usize);
        for count in 1..=65537 {
            if (count % word_interval == 0) != words_first {
                indices += 1;
                if indices > capacity {
                    let new = capacity + capacity.div_ceil(2).max(1);
                    assert!(ConstantClaims::funded(count, capacity + new));
                    capacity = new;
                }
            }
            assert!(ConstantClaims::funded(count, capacity));
        }
    }
    assert!(!ConstantClaims::funded(0, 0));
    assert!(!ConstantClaims::funded(1, usize::MAX));
}
