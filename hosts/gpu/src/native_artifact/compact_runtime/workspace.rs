//! Serial caller-backed storage for the compact array ABI.
use super::{ALLOCATION, INVALID, owner_registry::WorkspaceRegistry};
use std::{alloc::Layout, marker::PhantomData, mem::MaybeUninit};

/// Cumulative maximum storage for a sequence of non-recycled allocations.
/// Append a request for each materialized backing in its admitted execution
/// order, including any source-required temporary that is released early.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceRequirements {
    bytes: usize,
    slots: usize,
    alignment: usize,
}

impl WorkspaceRequirements {
    /// Configure explicit space limits for an already-sized caller backing.
    pub fn from_limits(bytes: usize, slots: usize, alignment: usize) -> Result<Self, u64> {
        Layout::from_size_align(bytes, alignment).map_err(|_| INVALID)?;
        Layout::array::<super::WorkspaceSlot>(slots).map_err(|_| INVALID)?;
        Ok(Self {
            bytes,
            slots,
            alignment,
        })
    }

    pub fn require_allocation(
        &mut self,
        capacity: usize,
        stride: usize,
        alignment: usize,
    ) -> Result<(), u64> {
        if stride == 0 {
            return Err(INVALID);
        }
        let bytes = capacity.checked_mul(stride).ok_or(INVALID)?;
        let layout = Layout::from_size_align(bytes, alignment).map_err(|_| INVALID)?;
        if bytes == 0 {
            return Ok(());
        }
        let prefix =
            Layout::from_size_align(self.bytes, self.alignment.max(1)).map_err(|_| INVALID)?;
        let (combined, _) = prefix.extend(layout).map_err(|_| INVALID)?;
        let slots = self.slots.checked_add(1).ok_or(INVALID)?;
        Layout::array::<super::WorkspaceSlot>(slots).map_err(|_| INVALID)?;
        self.bytes = combined.size();
        self.alignment = combined.align();
        self.slots = slots;
        Ok(())
    }

    pub fn require_f64_matrix(&mut self, rows: usize, columns: usize) -> Result<(), u64> {
        let cells = rows.checked_mul(columns).ok_or(INVALID)?;
        self.require_allocation(cells, size_of::<f64>(), align_of::<f64>())
    }

    /// Apply the shape rule of one admitted, materializing F64 matrix product.
    /// The resulting geometry can feed subsequent operators in an acyclic graph.
    pub fn require_f64_product(
        &mut self,
        left: [usize; 2],
        right: [usize; 2],
    ) -> Result<[usize; 2], u64> {
        if left[1] != right[0] {
            return Err(INVALID);
        }
        let result = [left[0], right[1]];
        self.require_f64_matrix(result[0], result[1])?;
        Ok(result)
    }

    pub fn payload_bytes(&self) -> usize {
        self.bytes
    }
    pub fn payload_alignment(&self) -> usize {
        self.alignment.max(1)
    }
    pub fn payload_words(&self) -> usize {
        self.bytes.div_ceil(size_of::<u64>())
    }
    /// Registry flags and owner records live in this exact caller allocation.
    pub fn owner_bytes(&self) -> usize {
        self.slots * size_of::<super::WorkspaceSlot>()
    }
    pub fn owner_slots(&self) -> usize {
        self.slots
    }
}

/// Borrowed payload, owner records and registry metadata. The context may move
/// while its backing remains at the caller's addresses. No operation grows it.
pub struct Workspace<'a> {
    pub(super) registry: WorkspaceRegistry,
    backing: PhantomData<(&'a mut [MaybeUninit<u64>], &'a mut [super::WorkspaceSlot])>,
}

impl<'a> Workspace<'a> {
    pub fn new(
        requirements: WorkspaceRequirements,
        words: &'a mut [MaybeUninit<u64>],
        owners: &'a mut [super::WorkspaceSlot],
    ) -> Result<Self, u64> {
        if words.len() < requirements.payload_words() || owners.len() < requirements.owner_slots() {
            return Err(ALLOCATION);
        }
        if words.as_ptr().addr() % requirements.payload_alignment() != 0 {
            return Err(INVALID);
        }
        let registry =
            WorkspaceRegistry::new(words, requirements.bytes, &mut owners[..requirements.slots]);
        Ok(Self {
            registry,
            backing: PhantomData,
        })
    }
}
