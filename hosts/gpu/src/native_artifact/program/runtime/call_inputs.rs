//! Canonical call owners have a source-derived span, independent of raw words.
use super::*;

pub(super) struct CallInputs {
    backing: NativeTypedStorage<Option<Value>>,
    funded: usize,
}

impl CallInputs {
    pub(super) fn new(
        funded: usize,
        values: usize,
        limit: u64,
        memory: &ManagedMemoryBudget,
    ) -> Result<Self, NativeProgramExecutionError> {
        let backing = NativeTypedStorage::materialize(Self::admit(funded, values, limit, memory)?)?;
        Ok(Self::from_admitted(backing, funded))
    }

    pub(super) fn admit(
        funded: usize,
        values: usize,
        limit: u64,
        memory: &ManagedMemoryBudget,
    ) -> Result<mech_core::FixedHostArenaAdmission, NativeProgramExecutionError> {
        if values > funded {
            return Err(invalid("canonical arguments exceed admitted backing"));
        }
        // The original complete logical claim includes omitted raw arguments.
        Ok(NativeTypedStorage::<Option<Value>>::admit_compact(
            funded, values, limit, memory,
        )?)
    }

    pub(super) fn from_admitted(backing: NativeTypedStorage<Option<Value>>, funded: usize) -> Self {
        Self { backing, funded }
    }

    pub(super) fn values(&self) -> &[Option<Value>] {
        self.backing.values()
    }

    pub(super) fn values_mut(&mut self) -> &mut [Option<Value>] {
        self.backing.values_mut()
    }

    /// Conservative original header price, even for unexposed empty slots.
    pub(super) fn funded_len(&self) -> usize {
        self.funded
    }

    #[cfg(test)]
    pub(super) fn physical_len(&self) -> usize {
        self.backing.values().len()
    }
}
