//! Scoped full source obligations; no tags in the ordinary Option<Value> arena.
use super::{NativeProgramExecutionError as Error, invalid};
use mech_core::snapshot::IndexSnapshotClaim;
use mech_core::{ScalarSnapshotClaim, Value};

struct IndexClaim {
    slot: u32,
    constant: u32,
    claim: IndexSnapshotClaim,
}
pub(in crate::native_artifact::program::runtime) struct ConstantClaims {
    scalars: Vec<ScalarSnapshotClaim>,
    indices: Vec<IndexClaim>,
}
impl ConstantClaims {
    const SCALARS: usize = 3;
    const INDICES: usize = 2;
    fn bytes(scalars: usize, indices: usize) -> Option<usize> {
        scalars
            .checked_mul(size_of::<ScalarSnapshotClaim>())?
            .checked_add(indices.checked_mul(size_of::<IndexClaim>())?)?
            .checked_add(size_of::<Self>())
    }
    fn funded(count: usize, scalars: usize, indices: usize) -> bool {
        Self::bytes(scalars, indices)
            .and_then(|n| u64::try_from(n).ok())
            .zip(
                u64::try_from(count)
                    .ok()
                    .and_then(|n| n.checked_mul(Value::memory_budget_claim_metadata_bytes())),
            )
            .is_some_and(|(physical, source)| physical <= source)
    }
    pub(super) fn supported() -> bool {
        Self::funded(1, Self::SCALARS, 0)
            && Self::funded(1, 0, Self::INDICES)
            && size_of::<IndexClaim>()
                .checked_mul(5)
                .and_then(|n| u64::try_from(n).ok())
                .zip(Value::memory_budget_claim_metadata_bytes().checked_mul(2))
                .is_some_and(|(physical, source)| physical <= source)
    }
    fn allocation_error<T>(capacity: usize) -> Error {
        mech_core::MemoryRuntimeError::AllocationFailed {
            object: None,
            requested: capacity
                .checked_mul(size_of::<T>())
                .and_then(|n| u64::try_from(n).ok())
                .unwrap_or(u64::MAX),
            alignment: align_of::<T>() as u32,
            space: mech_core::MemorySpace::Host,
        }
        .into()
    }
    fn owner(owner: &mut Option<Box<Self>>) -> &mut Self {
        owner.get_or_insert_with(|| {
            Box::new(Self {
                scalars: Vec::new(),
                indices: Vec::new(),
            })
        })
    }
    pub(super) fn push_scalar(
        owner: &mut Option<Box<Self>>,
        claim: ScalarSnapshotClaim,
    ) -> Result<(), Error> {
        let owner = Self::owner(owner);
        let count = owner
            .scalars
            .len()
            .checked_add(owner.indices.len())
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| invalid("literal claim count overflows"))?;
        if owner.scalars.len() == owner.scalars.capacity() {
            let old = owner.scalars.capacity();
            let new = if old == 0 {
                Self::SCALARS
            } else {
                old.checked_next_power_of_two()
                    .and_then(|n| n.checked_mul(2))
                    .ok_or_else(|| invalid("literal bank overflows"))?
            };
            if !Self::funded(
                count,
                old.checked_add(new)
                    .ok_or_else(|| invalid("literal bank overflows"))?,
                owner.indices.capacity(),
            ) {
                return Err(invalid("literal scalar bank exceeds source metadata"));
            }
            owner
                .scalars
                .try_reserve_exact(new - owner.scalars.len())
                .map_err(|_| Self::allocation_error::<ScalarSnapshotClaim>(new))?;
            if owner.scalars.capacity() != new {
                return Err(invalid("literal scalar bank changed exact capacity"));
            }
        }
        owner.scalars.push(claim);
        Ok(())
    }
    pub(super) fn push_index(
        owner: &mut Option<Box<Self>>,
        slot: u32,
        constant: u32,
        claim: IndexSnapshotClaim,
    ) -> Result<(), Error> {
        let owner = Self::owner(owner);
        let count = owner
            .scalars
            .len()
            .checked_add(owner.indices.len())
            .and_then(|n| n.checked_add(1))
            .ok_or_else(|| invalid("literal claim count overflows"))?;
        if owner.indices.len() == owner.indices.capacity() {
            let old = owner.indices.capacity();
            let new = if old == 0 {
                Self::INDICES
            } else {
                old.checked_add(old.div_ceil(2))
                    .ok_or_else(|| invalid("literal bank overflows"))?
            };
            if !Self::funded(
                count,
                owner.scalars.capacity(),
                old.checked_add(new)
                    .ok_or_else(|| invalid("literal bank overflows"))?,
            ) {
                return Err(invalid("literal Index bank exceeds source metadata"));
            }
            owner
                .indices
                .try_reserve_exact(new - owner.indices.len())
                .map_err(|_| Self::allocation_error::<IndexClaim>(new))?;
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
        self.scalars.len() + self.indices.len()
    }
    #[cfg(test)]
    pub(super) fn index_len(&self) -> usize {
        self.indices.len()
    }
    #[cfg(test)]
    pub(super) fn physical_bytes(&self) -> usize {
        Self::bytes(self.scalars.capacity(), self.indices.capacity()).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scalar_constant_owners_scoped_two_banks_fit_all_mixed_source_prefixes_and_growth() {
        assert!(ConstantClaims::supported());
        for scalars_first in [true, false] {
            for ratio in [1, 2, 3, 17] {
                let (mut ns, mut ni, mut cs, mut ci) = (0usize, 0usize, 0usize, 0usize);
                for count in 1..=65537 {
                    if (count % ratio == 0) == scalars_first {
                        ns += 1;
                        if ns > cs {
                            let new = if cs == 0 {
                                ConstantClaims::SCALARS
                            } else {
                                cs.next_power_of_two() * 2
                            };
                            assert!(ConstantClaims::funded(count, cs + new, ci));
                            cs = new;
                        }
                    } else {
                        ni += 1;
                        if ni > ci {
                            let new = if ci == 0 {
                                ConstantClaims::INDICES
                            } else {
                                ci + ci.div_ceil(2)
                            };
                            assert!(ConstantClaims::funded(count, cs, ci + new));
                            ci = new;
                        }
                    }
                    assert!(ConstantClaims::funded(count, cs, ci));
                }
            }
        }
        assert!(!ConstantClaims::funded(0, 0, ConstantClaims::INDICES));
        assert!(!ConstantClaims::funded(1, usize::MAX, 1));
    }
}
