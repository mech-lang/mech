//! Reservation ownership for serial, inline-registry compact heaps.
use super::{
    ALLOCATION, Heap, INVALID, Owner, OwnerRegistry, OwnerStorage, View, allocate_ordinary_backing,
    owner_registry::BOUNDED_OWNERS, owner_storage::RECORDS,
};
use mech_core::{ManagedMemoryBudget, ManagedMemoryReservation, MemoryRuntimeError};
use std::alloc::{Layout, dealloc};

/// Owned U8 backing transferred from a bounded compact heap.
pub struct CompactOwnedBytes {
    // Fields drop in declaration order: free backing before releasing capacity.
    payload: Vec<u8>,
    _reservation: ManagedMemoryReservation,
}

impl CompactOwnedBytes {
    pub fn as_slice(&self) -> &[u8] {
        self.payload.as_slice()
    }

    pub fn len(&self) -> usize {
        self.payload.len()
    }

    pub fn is_empty(&self) -> bool {
        self.payload.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.payload.capacity()
    }
}

pub(super) struct Bounded {
    // Taken out before the enclosing registry and sidecar allocations are freed.
    pub(super) infrastructure: Option<ManagedMemoryReservation>,
    // Each claim covers the payload and any heap-owned descriptor in that slot.
    owners: [Option<ManagedMemoryReservation>; BOUNDED_OWNERS],
    // Total payload capacity in registered private owners. Returned payloads
    // retain their own claims outside the heap.
    live_payload_bytes: u64,
}

pub(super) struct OwnerAdmission {
    slot: usize,
    reservation: ManagedMemoryReservation,
    next_live_payload_bytes: u64,
}

fn reserve(budget: &ManagedMemoryBudget, bytes: usize) -> Result<ManagedMemoryReservation, u64> {
    let bytes = u64::try_from(bytes).map_err(|_| ALLOCATION)?;
    budget.reserve_capacity(bytes).map_err(|error| match error {
        MemoryRuntimeError::BudgetExceeded { .. } | MemoryRuntimeError::AllocationFailed { .. } => {
            ALLOCATION
        }
        _ => INVALID,
    })
}

fn try_box<T>(value: T) -> Result<Box<T>, u64> {
    let backing = allocate_ordinary_backing(Layout::new::<T>(), false, true)?.cast::<T>();
    // SAFETY: the allocator supplied the nonzero Layout of T. Initialize the
    // whole object before transferring it to Box.
    unsafe {
        backing.as_ptr().write(value);
        Ok(Box::from_raw(backing.as_ptr()))
    }
}

fn owner_bytes(slot: usize, payload_bytes: usize) -> Option<usize> {
    let descriptor_bytes = if slot < RECORDS {
        0
    } else {
        size_of::<Owner>()
    };
    payload_bytes.checked_add(descriptor_bytes)
}

impl Bounded {
    pub(super) fn live_payload_bytes(&self) -> u64 {
        self.live_payload_bytes
    }

    pub(super) fn assert_empty(&self) {
        assert_eq!(self.live_payload_bytes, 0, "bounded private payload census");
        assert!(
            self.owners.iter().all(Option::is_none),
            "bounded private owner claims"
        );
    }

    fn payload_after_retirement(&self, slot: usize, bytes: usize) -> Result<u64, u64> {
        let expected = owner_bytes(slot, bytes)
            .and_then(|bytes| u64::try_from(bytes).ok())
            .ok_or(INVALID)?;
        match self.owners.get(slot).and_then(Option::as_ref) {
            Some(claim) if claim.capacity_bytes() == expected => self
                .live_payload_bytes
                .checked_sub(bytes as u64)
                .ok_or(INVALID),
            _ => Err(INVALID),
        }
    }

    pub(super) fn take_owner(
        &mut self,
        slot: usize,
        bytes: usize,
    ) -> Result<ManagedMemoryReservation, u64> {
        let remaining = self.payload_after_retirement(slot, bytes)?;
        let claim = self.owners[slot].take().ok_or(INVALID)?;
        self.live_payload_bytes = remaining;
        Ok(claim)
    }

    fn split_payload(
        &mut self,
        slot: usize,
        bytes: usize,
    ) -> Result<(ManagedMemoryReservation, Option<ManagedMemoryReservation>), u64> {
        let remaining = self.payload_after_retirement(slot, bytes)?;
        let claim = self.owners[slot].as_mut().ok_or(INVALID)?;
        let payload = claim.split_capacity(bytes as u64).map_err(|_| INVALID)?;
        let descriptor = self.owners[slot].take();
        self.live_payload_bytes = remaining;
        Ok((payload, descriptor))
    }
}

impl<'storage> Heap<'storage> {
    /// Borrow stable owner storage and admit a serial compact heap against the
    /// caller's existing account view. The account covers admitted payload
    /// capacity, heap-owned owner records, registry and accounting backing,
    /// and transferred results for the full lifetime of their allocations.
    /// Caller-owned inputs and owner storage, the existing account allocation,
    /// compiled code and the native stack are outside this backing limit.
    ///
    /// The capacity of the first owner slot and the inline registry is fixed.
    /// A request that exceeds available backing or owner slots returns
    /// [`ALLOCATION`]. The caller retains exclusive control of the heap.
    /// Public counters observe the private state. Cleanup visits the registered
    /// slots even after their diagnostic observations are reset.
    pub fn try_with_owner_storage_and_budget(
        storage: &'storage mut OwnerStorage,
        budget: &ManagedMemoryBudget,
    ) -> Result<Self, u64> {
        let bytes = size_of::<OwnerRegistry>()
            .checked_add(size_of::<Bounded>())
            .ok_or(ALLOCATION)?;
        let reservation = reserve(budget, bytes)?;
        let mut registry = try_box(OwnerRegistry::default())?;
        let mut bounded = try_box(Bounded {
            infrastructure: None,
            owners: [const { None }; BOUNDED_OWNERS],
            live_payload_bytes: 0,
        })?;
        bounded.infrastructure = Some(reservation);
        registry.bounded = Some(bounded);
        let mut heap = Self::with_owner_storage(storage);
        heap.registry = Some(registry);
        Ok(heap)
    }

    pub(super) fn admit_owner(&self, layout: Layout) -> Result<Option<OwnerAdmission>, u64> {
        let Some(registry) = self.registry.as_deref() else {
            return Ok(None);
        };
        let Some(bounded) = registry.bounded.as_deref() else {
            return Ok(None);
        };
        let slot = if self.first_owner.is_null() {
            0
        } else {
            registry.next_inline_slot().ok_or(ALLOCATION)?
        };
        if bounded.owners[slot].is_some() || self.owner_storage.is_none() {
            return Err(INVALID);
        }
        let payload_bytes = u64::try_from(layout.size()).map_err(|_| ALLOCATION)?;
        let next_live_payload_bytes = bounded
            .live_payload_bytes
            .checked_add(payload_bytes)
            .ok_or(ALLOCATION)?;
        let bytes = owner_bytes(slot, layout.size()).ok_or(ALLOCATION)?;
        let budget = bounded.infrastructure.as_ref().ok_or(INVALID)?.budget();
        let reservation = reserve(&budget, bytes)?;
        Ok(Some(OwnerAdmission {
            slot,
            reservation,
            next_live_payload_bytes,
        }))
    }

    pub(super) fn install_bounded_owner(
        &mut self,
        admission: OwnerAdmission,
        mut record: Owner,
        layout: Layout,
    ) -> Result<*mut Owner, u64> {
        let OwnerAdmission {
            slot,
            reservation,
            next_live_payload_bytes,
        } = admission;
        record.slot = slot;
        let data = record.data;
        // The admission was just acquired for this vacant slot. It holds the
        // entire claim through the record allocation and any rollback.
        // SAFETY: admission selected the vacant slot before any backing was
        // created. The exclusive heap borrow spans allocation and registration.
        let owner = match unsafe { self.store_inline_owner(record, slot) } {
            Ok(owner) => owner,
            Err(record) => match try_box(record) {
                Ok(owner) => Box::into_raw(owner),
                Err(status) => {
                    // SAFETY: only this request owns the new ordinary backing.
                    unsafe { dealloc(data, layout) };
                    return Err(status);
                }
            },
        };
        let registry = self.registry.as_mut().expect("admitted registry");
        if slot == 0 {
            self.first_owner = owner;
        } else {
            registry.insert_inline(slot, owner);
        }
        let bounded = registry.bounded.as_mut().expect("admitted sidecar");
        bounded.owners[slot] = Some(reservation);
        bounded.live_payload_bytes = next_live_payload_bytes;
        Ok(owner)
    }

    /// Transfer the sole final U8 allocation and its capacity claim together.
    /// A canonical empty view transfers without allocating. An allocated
    /// empty view retains its full backing capacity. The result owns its
    /// backing after the heap and storage are dropped.
    ///
    /// # Safety
    /// The view must originate from the exact generated entry and this live
    /// heap. An owner token must point to a live descriptor for inspection.
    pub unsafe fn take_u8_owned(&mut self, view: View) -> Result<CompactOwnedBytes, u64> {
        if !self.is_bounded() {
            return Err(INVALID);
        }
        let [pointer, length, capacity, rows, columns, owner] = view;
        if owner == 0 {
            if (length, capacity, rows, columns) != (0, 0, 1, 0) {
                return Err(INVALID);
            }
            // Split a zero claim from the existing account view. No new
            // admission or access to the empty view's data pointer is needed.
            let reservation = self
                .bounded_mut()
                .and_then(|bounded| bounded.infrastructure.as_mut())
                .ok_or(INVALID)?
                .split_capacity(0)
                .map_err(|_| INVALID)?;
            self.sync_bounded_payload_observation();
            return Ok(CompactOwnedBytes {
                payload: Vec::new(),
                _reservation: reservation,
            });
        }
        // SAFETY: the caller lends the final view and its live descriptor.
        let slot = unsafe { self.checked_u8_slot(view)? };
        let (reservation, descriptor) = self
            .bounded_mut()
            .ok_or(INVALID)?
            .split_payload(slot, capacity as usize)?;
        self.remove_slot(slot);
        // SAFETY: the checked sole owner belongs to this heap and the payload
        // claim has moved out of its slot. Free the record before its claim.
        unsafe { self.retire_record(owner as *mut Owner) };
        drop(descriptor);
        // SAFETY: the layout and initialized prefix match the exact U8 Vec
        // allocation and the extracted claim retains the entire capacity.
        let payload =
            unsafe { Vec::from_raw_parts(pointer as *mut u8, length as usize, capacity as usize) };
        self.sync_bounded_payload_observation();
        Ok(CompactOwnedBytes {
            payload,
            _reservation: reservation,
        })
    }

    pub(super) fn bounded_mut(&mut self) -> Option<&mut Bounded> {
        self.registry.as_mut()?.bounded.as_deref_mut()
    }
}
