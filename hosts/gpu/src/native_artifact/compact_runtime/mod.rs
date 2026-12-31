//! Concrete diagnostic array backing. No schemas, library binding, dispatch,
//! source word banks or canonical Value identities participate in these calls.
use std::{
    alloc::{Layout, alloc, alloc_zeroed, dealloc},
    marker::PhantomData,
    mem::MaybeUninit,
    ptr::{self, NonNull},
};
mod terminal_appends;
#[path = "zero_pages.rs"]
mod zero_pages;
pub use terminal_appends::mech_compact_finish_byte_appends;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) use terminal_appends::copy_bytes;
pub const ALLOCATION: u64 = 0x19402;
pub const INVALID: u64 = 0x19403;
pub type View = [u64; 6];

#[repr(C)]
pub struct Owner {
    pub references: u64,
    slot: usize,
    data: *mut u8,
    capacity: usize,
    stride: usize,
    alignment_and_mapping: usize,
}
impl Owner {
    // A nonempty validated Layout reserves this high bit. Keeping the backing
    // flag there preserves the original six-word owner descriptor.
    const MAPPED: usize = 1usize << (usize::BITS - 1);
    // This non-power-of-two tag describes an ordinary eight-aligned allocation
    // that may enter the invocation's bounded cache when its owner retires.
    const LOOP_F64: usize = 9;

    fn alignment(&self) -> usize {
        if self.alignment_and_mapping == Self::LOOP_F64 {
            return std::mem::align_of::<u64>();
        }
        self.alignment_and_mapping & !Self::MAPPED
    }

    fn is_mapped(&self) -> bool {
        self.alignment_and_mapping & Self::MAPPED != 0
    }
}
#[derive(Default, Debug)]
pub struct Counters {
    pub parallel_peak_payload_upper_bound: u64,
    pub payload_requests: u64,
    pub requested_payload_bytes: u64,
    pub initialized_bytes_copied: u64,
    pub zeroed_bytes: u64,
    #[cfg(test)]
    pub mapped_payload_requests: u64,
    #[cfg(test)]
    pub mapped_payload_bytes: u64,
    #[cfg(test)]
    pub live_mapped_payload_bytes: u64,
    pub live_payload_bytes: u64,
    pub peak_payload_bytes: u64,
}
#[cfg(test)]
#[derive(Default, Debug)]
pub struct ScratchAudit {
    pub words: Option<usize>,
    pub allocations: u64,
    pub copies: u64,
    pub copied_bytes: u64,
    pub releases: u64,
    pub overwritten_words: u64,
    pub last_overwritten_word: u64,
}

#[cfg(all(test, feature = "canonical-native-program-runtime"))]
#[path = "../../../tests/support/compact_backing_probe.rs"]
pub(in crate::native_artifact) mod backing_probe;
#[cfg(feature = "canonical-native-program-runtime")]
mod bounded;
#[cfg(feature = "canonical-native-program-runtime")]
mod byte_context;
#[cfg(feature = "canonical-native-program-runtime")]
pub use byte_context::CompactByteContext;
#[cfg(all(test, feature = "canonical-native-program-runtime"))]
mod bounded_tests;
mod fixed_transform;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) use fixed_transform::CHECKED_FIXED_REPLAY_WORK;
mod gap_kernel;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) use gap_kernel::{CHECKED_GAP_SORT_STACK, CHECKED_GAP_SORT_WORK};
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod invocation_abi;
#[cfg(feature = "canonical-native-program-runtime")]
mod indexed_history;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) use indexed_history::{
    INDEX_BUCKETS, INDEX_INPUT_MAX, INDEX_INPUT_MIN,
};
mod grid;
mod owner_registry;
mod owner_storage;
#[cfg(feature = "canonical-native-program-runtime")]
mod sliding_history;
#[cfg(feature = "canonical-native-program")]
pub use sliding_history::supports_history_workers;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) use sliding_history::{
    HistoryLayout, RelativeFields, HOST_SCOPE_STACK,
    PREPARED_APPLY_WORK, PREPARED_CALL_STACK,
};
mod small_scratch;
#[cfg(feature = "canonical-native-program")]
pub(crate) use small_scratch::{loop_payload_exceeds_scratch, reusable_payload_size};
mod workspace;
mod workspace_plan;
use owner_registry::{OwnerRegistry, SecondaryOwners};
pub use owner_registry::WorkspaceSlot;
#[cfg(feature = "canonical-native-program-runtime")]
pub use bounded::{CompactOwnedBytes, CompactOwnedU16Row, CompactOwnedU32Row, CompactOwnedU64Row};
pub use owner_storage::OwnerStorage;
pub use workspace::{Workspace, WorkspaceRequirements};
pub use workspace_plan::{F64ProductPlacement, F64StackPlan, F64WorkspacePlan, F64WorkspaceStep};

#[derive(Default)]
pub struct Heap<'storage> {
    pub parallel_peak_workers: u64,
    pub parallel_batches: u64,
    // Slot zero is inline. The vectors use zero-based indices for slots one and up.
    first_owner: *mut Owner,
    // A single provenance-preserving tagged pointer keeps the offsets already
    // embedded in retained compact Objects. Its lifetime is the exclusive loan.
    storage: Option<NonNull<()>>,
    owner_loan: PhantomData<&'storage mut OwnerStorage>,
    registry: SecondaryOwners,
    pub counters: Counters,
    #[cfg(test)]
    pub scratch_audit: ScratchAudit,
    #[cfg(test)]
    pub scratch_poison: Option<u32>,
}
impl Heap<'static> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<'storage> Heap<'storage> {
    /// Keep owner records at stable addresses owned by the caller. The heap
    /// cannot outlive that exclusive loan. Scratch payload allocation and the
    /// owner token exposed to generated code keep their existing representation.
    pub fn with_owner_storage(storage: &'storage mut OwnerStorage) -> Self {
        let mut heap = Self::default();
        heap.storage = Some(NonNull::from(storage).cast());
        heap
    }

    /// Start a serial invocation over prepared caller backing. The exclusive
    /// borrow prevents moving or reusing that backing during the invocation.
    pub fn with_workspace(workspace: &'storage mut Workspace<'_>) -> Result<Self, u64> {
        workspace.registry.reset()?;
        let mut heap = Self::default();
        let address = NonNull::from(&mut workspace.registry).cast();
        heap.storage = Some(address.map_addr(|a| a | 1));

        Ok(heap)
    }

    /// Rewind cumulative reservations for the next invocation after the caller
    /// has released every output and the entry has discarded private scratch.
    pub fn reset_workspace(&mut self) -> Result<(), u64> {
        self.workspace_mut().ok_or(INVALID)?.reset()
    }

    fn owner_storage(&self) -> Option<NonNull<Owner>> {
        self.storage
            .filter(|p| p.addr().get() & 1 == 0)
            .map(NonNull::cast)
    }

    fn workspace_ptr(&self) -> Option<NonNull<owner_registry::WorkspaceRegistry>> {
        // Both concrete storage types are word aligned. Clear the discriminator
        // with map_addr so the pointer retains its original allocation provenance.
        const {
            assert!(
                align_of::<OwnerStorage>() > 1
                    && align_of::<owner_registry::WorkspaceRegistry>() > 1
            )
        };
        let p = self.storage.filter(|p| p.addr().get() & 1 != 0)?;
        Some(
            p.map_addr(|a| std::num::NonZeroUsize::new(a.get() & !1).unwrap())
                .cast(),
        )
    }

    fn workspace(&self) -> Option<&owner_registry::WorkspaceRegistry> {
        // SAFETY: with_workspace installed this pointer under the Heap's loan.
        self.workspace_ptr().map(|p| unsafe { p.as_ref() })
    }

    fn workspace_mut(&mut self) -> Option<&mut owner_registry::WorkspaceRegistry> {
        // SAFETY: the Heap owns the only active mutable borrow of this context.
        self.workspace_ptr().map(|mut p| unsafe { p.as_mut() })
    }
    #[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs")))]
    fn owner_at(&self, slot: usize) -> Option<*mut Owner> {
        if let Some(registry) = self.workspace() {
            return registry.get(slot);
        }
        if slot == 0 {
            Some(self.first_owner)
        } else {
            self.registry.as_ref()?.get(slot)
        }
    }

    /// The pointer is a fresh or transferred owner, exclusively held here.
    unsafe fn register(&mut self, owner: *mut Owner) {
        let slot = if self.first_owner.is_null() {
            self.first_owner = owner;
            0
        } else {
            self.registry().insert(owner)
        };
        unsafe { (*owner).slot = slot };
    }

    fn registry(&mut self) -> &mut OwnerRegistry {
        self.registry.get_or_insert_with(Box::default)
    }

    fn is_bounded(&self) -> bool {
        self.workspace().is_some() || self.registry.as_ref().is_some_and(|r| r.is_bounded())
    }

    #[inline]
    fn sync_bounded_payload_observation(&mut self) -> bool {
        #[cfg(feature = "canonical-native-program-runtime")]
        if let Some(bounded) = self.bounded_mut() {
            self.counters.live_payload_bytes = bounded.live_payload_bytes();
            return true;
        }
        false
    }

    #[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs")))]
    fn remove_slot(&mut self, slot: usize) {
        if slot == 0 {
            self.first_owner = ptr::null_mut();
        } else {
            self.registry
                .as_mut()
                .expect("registered secondary slot")
                .remove(slot);
        }
    }

    pub fn discard_private(&mut self) {
        if let Some(workspace) = self.workspace() {
            // Output inspection must precede explicit discard or heap drop.
            for slot in 0..workspace.issued() {
                if let Some(owner) = self.owner_at(slot) {
                    // SAFETY: the bounded registry lent this exact live token.
                    unsafe {
                        (*owner).references = 0;
                        self.release(owner).expect("registered workspace owner");
                    }
                }
            }
            debug_assert_eq!(self.counters.live_payload_bytes, 0);
            return;
        }
        #[cfg(feature = "canonical-native-program-runtime")]
        if let Some(registry) = self.registry.as_mut()
            && registry.is_bounded()
        {
            registry.evict_fixed_transforms();
        }
        if !self.first_owner.is_null() {
            let owner = self.first_owner;
            unsafe {
                (*owner).references = 0;
                self.release(owner)
                    .expect("owned diagnostic backing cleanup");
            }
        }
        // Bounded owners are always discovered by visiting the registry,
        // including after the caller edits the public observation.
        let slots = if self.counters.live_payload_bytes == 0 && !self.is_bounded() {
            0
        } else {
            #[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs")))]
            { self.registry.as_ref().map_or(0, |registry| registry.slots()) }
            #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs"))] { self.registry.slots() }
        };
        for slot in 1..=slots {
            if let Some(owner) = self.owner_at(slot).filter(|owner| !owner.is_null()) {
                unsafe {
                    (*owner).references = 0;
                    self.release(owner)
                        .expect("owned diagnostic backing cleanup");
                }
            }
        }
        #[cfg(feature = "canonical-native-program-runtime")]
        if let Some(registry) = self.registry.as_ref()
            && let Some(bounded) = &registry.bounded
        {
            assert!(
                self.first_owner.is_null(),
                "bounded first owner still registered"
            );
            assert!(
                registry.owners().all(|owner| owner.is_null()),
                "bounded secondary owners still registered"
            );
            bounded.assert_empty();
            self.counters.live_payload_bytes = bounded.live_payload_bytes();
        }
        assert_eq!(self.counters.live_payload_bytes, 0);
        #[cfg(target_os = "macos")]
        if let Some(registry) = self.registry.as_mut() {
            registry.large_scratch.clear();
        }
        #[cfg(test)]
        assert_eq!(self.counters.live_mapped_payload_bytes, 0);
    }
    fn allocate(
        &mut self,
        capacity: usize,
        stride: usize,
        alignment: usize,
        zeroed: bool,
    ) -> Result<View, u64> {
        self.allocate_numeric_scratch::<false>(capacity, stride, alignment, zeroed)
    }

    fn allocate_numeric_scratch<const PREFER_REUSE: bool>(
        &mut self,
        capacity: usize,
        stride: usize,
        alignment: usize,
        zeroed: bool,
    ) -> Result<View, u64> {
        if stride == 0 || alignment == 0 || !alignment.is_power_of_two() {
            return Err(INVALID);
        }
        let bytes = capacity.checked_mul(stride).ok_or(1u64)?;
        let layout = Layout::from_size_align(bytes, alignment).map_err(|_| 1u64)?;
        if bytes == 0 {
            self.sync_bounded_payload_observation();
            return Ok([alignment as u64, 0, 0, 1, 0, 0]);
        }
        if let Some(workspace) = self.workspace_mut() {
            let view = workspace.allocate(layout, capacity, stride, zeroed)?;
            self.account_allocation(bytes, zeroed);
            return Ok(view);
        }
        debug_assert_eq!(alignment & Owner::MAPPED, 0);
        #[cfg(feature = "canonical-native-program-runtime")]
        let admission = self.admit_owner(layout)?;
        #[cfg(feature = "canonical-native-program-runtime")]
        let bounded = admission.is_some();
        #[cfg(not(feature = "canonical-native-program-runtime"))]
        let bounded = false;
        // Fresh page mappings provide the same initialized zero words.
        // Byte outputs keep their original allocator for direct Vec transfer.
        // Worker heaps use owned descriptors and can transfer them to their
        // caller. Only the final invocation heap borrows owner storage.
        let small = if !bounded
            && stride != 1
            && !self.first_owner.is_null()
            && self.owner_storage().is_some()
            && (owner_storage::RECORDS == 1 || self.counters.live_payload_bytes <= 2 * 1024 * 1024)
        {
            self.registry().scratch.acquire(layout, PREFER_REUSE)
        } else {
            None
        };
        #[cfg(feature = "canonical-native-program-runtime")]
        let allow_mapping = admission.as_ref().is_none_or(|a| a.private_zero_pages);
        #[cfg(not(feature = "canonical-native-program-runtime"))]
        let allow_mapping = true;
        let mapping = if allow_mapping && small.is_none() && zeroed && stride != 1 {
            zero_pages::reserve(layout)?
        } else {
            None
        };
        // Only invocation-local, uninitialized word arrays can borrow
        // dirty pages. Workers transfer their backing across heaps.
        #[cfg(target_os = "macos")]
        let mapping = if !zeroed && stride == 8 && alignment == 8
            && bytes >= zero_pages::LARGE_BYTES && self.owner_storage().is_some()
        {
            debug_assert!(small.is_none());
            self.registry().large_scratch.acquire(layout)?
        } else {
            mapping
        };
        let mapped = mapping.is_some();
        let loop_backing = PREFER_REUSE
            && small.is_none()
            && !zeroed
            && stride == 8
            && alignment == std::mem::align_of::<u64>()
            && self.owner_storage().is_some()
            && small_scratch::SmallScratch::permits_loop_payload(bytes);
        let (recycled, recycled_owner) = if loop_backing {
            self.registry
                .as_mut()
                .and_then(|registry| registry.scratch.take_loop_payload(bytes))
                .map_or((None, None), |(base, owner)| (Some(base), owner))
        } else {
            (None, None)
        };
        let data = if let Some(header) = small {
            // SAFETY: the acquired span includes this complete payload and
            // is exclusively reserved for the current logical allocation.
            let payload = unsafe {
                header
                    .as_ptr()
                    .cast::<u8>()
                    .add(std::mem::size_of::<Owner>())
            };
            if zeroed {
                unsafe { payload.write_bytes(0, bytes) };
            }
            payload
        } else if let Some(backing) = recycled {
            backing.as_ptr()
        } else if let Some(mapping) = mapping {
            mapping.as_ptr()
        } else {
            allocate_ordinary_backing(layout, zeroed, bounded)?.as_ptr()
        };
        let record = Owner {
            references: 0,
            slot: 0,
            data,
            capacity,
            stride,
            alignment_and_mapping: if mapped {
                alignment | Owner::MAPPED
            } else if loop_backing {
                Owner::LOOP_F64
            } else {
                alignment
            },
        };
        #[cfg(feature = "canonical-native-program-runtime")]
        let owner = match admission {
            Some(admission) => self.install_bounded_owner(admission, record, layout)?,
            None => self.install_diagnostic_owner(record, small, recycled_owner),
        };
        #[cfg(not(feature = "canonical-native-program-runtime"))]
        let owner = self.install_diagnostic_owner(record, small, recycled_owner);

        #[cfg(test)]
        if stride == size_of::<u32>() && alignment >= align_of::<u32>()
            && Some(capacity) == self.scratch_audit.words && zeroed {
            self.scratch_audit.allocations += 1;
            if let Some(poison) = self.scratch_poison {
                // The original allocator and its initialization/failure
                // behavior have completed. This separate diagnostic supplies
                // alternate initialized bit patterns before native use.
                for index in 0..capacity {
                    unsafe { data.cast::<u32>().add(index).write(poison) };
                }
            }
        }
        self.account_allocation(bytes, zeroed);
        #[cfg(test)]
        if mapped {
            self.counters.mapped_payload_requests += 1;
            self.counters.mapped_payload_bytes += bytes as u64;
            self.counters.live_mapped_payload_bytes += bytes as u64;
        }
        Ok([data as u64, 0, capacity as u64, 1, 0, owner as u64])
    }

    fn account_allocation(&mut self, bytes: usize, zeroed: bool) {
        self.counters.payload_requests += 1;
        self.counters.requested_payload_bytes += bytes as u64;
        if !self.sync_bounded_payload_observation() {
            self.counters.live_payload_bytes += bytes as u64;
        }
        self.counters.peak_payload_bytes = self
            .counters
            .peak_payload_bytes
            .max(self.counters.live_payload_bytes);
        if zeroed {
            self.counters.zeroed_bytes += bytes as u64
        }
    }

    /// # Safety
    /// The slot must be vacant and immediately registered after this write.
    unsafe fn store_inline_owner(
        &mut self,
        owner: Owner,
        slot: usize,
    ) -> Result<*mut Owner, Owner> {
        let Some(storage) = self.owner_storage() else {
            return Err(owner);
        };
        // SAFETY: this heap exclusively borrows the storage and the caller has
        // chosen the vacant slot that immediate registration will consume.
        unsafe { OwnerStorage::store(storage.as_ptr().cast(), owner, slot) }
    }

    fn install_diagnostic_owner(
        &mut self,
        owner: Owner,
        small: Option<NonNull<Owner>>,
        recycled_owner: Option<Box<Owner>>,
    ) -> *mut Owner {
        let boxed = |owner| {
            if let Some(mut recycled_owner) = recycled_owner {
                // Initialize a fresh record before registration. No live
                // view or registry slot refers to the retired descriptor.
                *recycled_owner = owner;
                Box::into_raw(recycled_owner)
            } else {
                Box::into_raw(Box::new(owner))
            }
        };
        let owner = if let Some(header) = small {
            // SAFETY: the scratch span remains exclusive up to retirement.
            unsafe { header.as_ptr().write(owner) };
            header.as_ptr()
        } else if owner_storage::RECORDS > 1 && self.owner_storage().is_some() {
            let vacant = if self.first_owner.is_null() {
                0
            } else {
                #[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs")))]
                { self.registry.as_ref().map_or(1, |registry| registry.next_slot()) }
                #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs"))] { self.registry.next_slot() }
            };
            // SAFETY: registration immediately consumes this same vacant slot.
            match unsafe { self.store_inline_owner(owner, vacant) } {
                Ok(record) => record,
                Err(record) => boxed(record),
            }
        } else if self.first_owner.is_null()
            && let Some(storage) = self.owner_storage()
        {
            // SAFETY: the exclusive storage loan outlives this heap. A vacant
            // first slot means no live owner token points into its record.
            unsafe { storage.as_ptr().write(owner) };
            storage.as_ptr()
        } else {
            boxed(owner)
        };
        // SAFETY: this fresh owner is transferred to the scope of this heap.
        unsafe { self.register(owner) };
        owner
    }

    unsafe fn release(&mut self, owner: *mut Owner) -> Result<(), u64> {
        if owner.is_null() {
            self.sync_bounded_payload_observation();
            return Ok(());
        }
        // SAFETY: only the owning native transaction supplies concrete owner
        // pointers, and a zero refcount is required before physical release.
        let record = unsafe { &*owner };
        if record.references != 0 || self.owner_at(record.slot) != Some(owner) {
            return Err(INVALID);
        }
        let bytes = record.capacity.checked_mul(record.stride).ok_or(INVALID)?;
        if let Some(workspace) = self.workspace_mut() {
            workspace.retire(record.slot);
            self.counters.live_payload_bytes -= bytes as u64;
            return Ok(());
        }
        let Some(layout) = (unsafe { self.release_layout(owner, bytes) })? else { return Ok(()) };
        let slot = record.slot;
        let data = record.data;
        #[cfg(feature = "canonical-native-program-runtime")]
        let reservation = match self.registry.as_mut() {
            Some(registry) if registry.is_bounded() => {
                let bounded = registry.bounded.as_mut().ok_or(INVALID)?;
                if record.is_mapped() {
                    if !registry.private_numeric_scratch
                        || slot >= owner_storage::RECORDS
                        || record.stride == 1
                    {
                        return Err(INVALID);
                    }
                    // Keep both the registered owner and its full capacity
                    // claim intact until the operating system accepts release.
                    bounded.check_retirement(slot, bytes)?;
                    None
                } else {
                    Some(bounded.take_owner(slot, bytes)?)
                }
            }
            _ => None,
        };
        #[cfg(test)]
        if record.stride == size_of::<u32>() && record.alignment() >= align_of::<u32>()
            && Some(record.capacity) == self.scratch_audit.words && record.is_mapped() {
            self.scratch_audit.releases += 1;
            if let Some(poison) = self.scratch_poison {
                // Every original word was initialized by the mapping and the
                // diagnostic fill, so untouched words can be inspected here.
                let words = unsafe { std::slice::from_raw_parts(data.cast::<u32>(), record.capacity) };
                for (index, &word) in words.iter().enumerate() {
                    if word != poison {
                        self.scratch_audit.overwritten_words += 1;
                        self.scratch_audit.last_overwritten_word = (index + 1) as u64;
                    }
                }
            }
        }
        if let Some(registry) = self
            .registry
            .as_mut()
            .filter(|registry| registry.scratch.contains(owner))
        {
            // SAFETY: owner and payload are the two disjoint parts of this
            // live scratch reservation. No source reference remains.
            unsafe { owner.drop_in_place() };
            registry.scratch.release(owner, bytes);
        } else {
            if record.is_mapped() {
                #[cfg(target_os = "macos")]
                let pooled = match self.registry.as_mut() {
                    Some(registry) => registry.large_scratch.retire(data, bytes)?,
                    None => false,
                };
                #[cfg(not(target_os = "macos"))]
                let pooled = false;
                if !pooled {
                    // SAFETY: standalone mappings have one exact live owner.
                    unsafe { zero_pages::release(data, bytes)? };
                }
                #[cfg(feature = "canonical-native-program-runtime")]
                if let Some(bounded) = self.bounded_mut() {
                    // The exclusive heap and registered descriptor have not
                    // changed since check_retirement above.
                    drop(
                        bounded
                            .take_owner(slot, bytes)
                            .expect("validated mapped owner"),
                    );
                }
                #[cfg(test)]
                {
                    self.counters.live_mapped_payload_bytes = self
                        .counters
                        .live_mapped_payload_bytes
                        .saturating_sub(bytes as u64);
                }
            } else {
                // SAFETY: this pointer retains its original allocator layout.
                unsafe { dealloc(data, layout) };
            }
            // SAFETY: this owner belongs to the heap and its payload is retired.
            unsafe { self.retire_record(owner) };
        }
        self.remove_slot(slot);
        if !self.sync_bounded_payload_observation() {
            self.counters.live_payload_bytes -= bytes as u64;
        }
        #[cfg(feature = "canonical-native-program-runtime")]
        drop(reservation);
        Ok(())
    }
    unsafe fn retire_record(&self, owner: *mut Owner) {
        if owner_storage::RECORDS > 1
            && let Some(storage) = self.owner_storage()
            // SAFETY: release/take_u8 validated this registered owner; retire
            // checks that the record lies inside this exclusive storage loan.
            && unsafe { OwnerStorage::retire(storage.as_ptr().cast(), owner) }
        {
            return;
        }
        if self
            .owner_storage()
            .is_some_and(|storage| storage.as_ptr() == owner)
        {
            // SAFETY: this registered record was initialized in the loan. End
            // its lifetime without deallocating caller-owned storage.
            unsafe { owner.drop_in_place() };
        } else {
            // SAFETY: every record outside the borrowed storage was boxed.
            unsafe { drop(Box::from_raw(owner)) };
        }
    }

    fn writable(
        &mut self,
        source: View,
        consume: bool,
        minimum: usize,
        stride: usize,
        alignment: usize,
    ) -> Result<View, u64> {
        let length = usize::try_from(source[1]).map_err(|_| INVALID)?;
        let capacity = usize::try_from(source[2]).map_err(|_| INVALID)?;
        if length > capacity || minimum < length {
            return Err(INVALID);
        }
        let owner = source[5] as *mut Owner;
        if consume && !owner.is_null() {
            // SAFETY: current private owner came from this live transaction;
            // native last-use permits replacing this source, not a live alias.
            let record = unsafe { &*owner };
            // A valid stronger backing alignment satisfies the view. The
            // owner keeps its original allocation layout through reuse.
            if self.owner_at(record.slot) != Some(owner)
                || record.stride != stride
                || record.alignment() < alignment
                || !alignment.is_power_of_two()
                || record.data as u64 != source[0]
                || record.capacity != capacity
            {
                return Err(INVALID);
            }
            if record.references == 1 && minimum <= capacity {
                return Ok(source);
            }
        }
        let mut result = self.allocate(capacity.max(minimum), stride, alignment, false)?;
        let bytes = length.checked_mul(stride).ok_or(1u64)?;
        if bytes != 0 {
            // SAFETY: source's actual initialized prefix is valid for this
            // synchronous call; fresh destination has at least that capacity.
            unsafe {
                ptr::copy_nonoverlapping(source[0] as *const u8, result[0] as *mut u8, bytes)
            };
        }
        #[cfg(test)]
        if stride == size_of::<u32>() && Some(capacity) == self.scratch_audit.words && bytes != 0 {
            self.scratch_audit.copies += 1;
            self.scratch_audit.copied_bytes += bytes as u64;
        }
        self.counters.initialized_bytes_copied += bytes as u64;
        result[1] = source[1];
        result[3] = source[3];
        result[4] = source[4];
        Ok(result)
    }
}

#[inline]
fn allocate_ordinary_backing(
    layout: Layout,
    zeroed: bool,
    _bounded: bool,
) -> Result<NonNull<u8>, u64> {
    if layout.size() == 0 {
        return Err(INVALID);
    }
    #[cfg(all(test, feature = "canonical-native-program-runtime"))]
    if _bounded && bounded_tests::deny_backing_allocation() {
        return Err(ALLOCATION);
    }
    // SAFETY: the caller supplies a validated nonzero layout. Both allocation
    // paths use the same global allocator and signal refusal with a null pointer.
    let data = unsafe {
        if zeroed {
            alloc_zeroed(layout)
        } else {
            alloc(layout)
        }
    };
    NonNull::new(data).ok_or(ALLOCATION)
}

impl Drop for Heap<'_> {
    fn drop(&mut self) {
        // A failed private transaction publishes no roots. Generated values
        // and views cannot escape this lifetime; discard all remaining scratch.
        self.discard_invocation();
        #[cfg(feature = "canonical-native-program-runtime")]
        if let Some(bounded) = self.bounded_mut() {
            let infrastructure = bounded.infrastructure.take();
            drop(std::mem::take(&mut self.registry));
            drop(infrastructure);
        }
    }
}

/// A caller-supplied append-only arena has observable source-order allocation
/// failures. A regional optimization may omit allocations only when a complete
/// funding proof covers its continuation, or when using automatic storage.
#[unsafe(no_mangle)]
pub extern "C" fn mech_compact_requires_source_allocations(context: &Heap<'_>) -> u64 {
    u64::from(context.workspace().is_some())
}

/// Successful allocation publishes the empty row geometry (length 0,
/// one row, zero columns), even with zero backing capacity.
///
/// # Safety
/// Current owning Heap and a disjoint six-word output lane outlive the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate(
    context: *mut Heap,
    capacity: u64,
    stride: u64,
    alignment: u64,
    zeroed: u64,
    output: *mut u64,
) -> u64 {
    // SAFETY: the caller supplied this invocation's heap and output lane.
    unsafe { allocate_view::<false>(context, capacity, stride, alignment, zeroed, output) }
}

/// Prefer reusable backing for a numeric allocation reached inside a loop.
/// The bounded workspace and logical allocation checks use the usual policy.
///
/// # Safety
/// Current owning Heap and a disjoint six-word output lane outlive the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_reusable(
    context: *mut Heap,
    capacity: u64,
    stride: u64,
    alignment: u64,
    zeroed: u64,
    output: *mut u64,
) -> u64 {
    // SAFETY: the caller supplied this invocation's heap and output lane.
    unsafe { allocate_view::<true>(context, capacity, stride, alignment, zeroed, output) }
}

unsafe fn allocate_view<const PREFER_REUSE: bool>(
    context: *mut Heap,
    capacity: u64,
    stride: u64,
    alignment: u64,
    zeroed: u64,
    output: *mut u64,
) -> u64 {
    if context.is_null() || output.is_null() {
        return INVALID;
    }
    let result = unsafe { &mut *context }.allocate_numeric_scratch::<PREFER_REUSE>(
        capacity as usize,
        stride as usize,
        alignment as usize,
        zeroed != 0,
    );
    match result {
        Ok(view) => {
            unsafe { ptr::copy_nonoverlapping(view.as_ptr(), output, 6) };
            0
        }
        Err(status) => status,
    }
}

// Apple AArch64 returns this two-word C aggregate in x0 and x1. Every
// successful allocation has a nonzero data address, including an empty view.
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[repr(C)]
pub struct BackingResult {
    data: u64,
    owner_or_status: u64,
}

#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
impl From<Result<View, u64>> for BackingResult {
    fn from(result: Result<View, u64>) -> Self {
        match result {
            Ok(view) => {
                debug_assert_ne!(view[0], 0);
                Self {
                    data: view[0],
                    owner_or_status: view[5],
                }
            }
            Err(status) => Self {
                data: 0,
                owner_or_status: status,
            },
        }
    }
}

/// Allocate backing for an empty row and return its address and owner.
/// # Safety
/// A nonnull context must point to the current exclusive heap.
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_backing(
    context: *mut Heap,
    capacity: u64,
    stride: u64,
    alignment: u64,
    zeroed: u64,
) -> BackingResult {
    if context.is_null() {
        return Err(INVALID).into();
    }
    unsafe { &mut *context }
        .allocate(
            capacity as usize,
            stride as usize,
            alignment as usize,
            zeroed != 0,
        )
        .into()
}
/// Allocate an empty registered view and prefer reusable payloads on this heap.
/// # Safety
/// A nonnull context must point to the current exclusive heap.
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_reusable_backing(
    context: *mut Heap,
    capacity: u64,
    stride: u64,
    alignment: u64,
    zeroed: u64,
) -> BackingResult {
    if context.is_null() {
        return Err(INVALID).into();
    }
    unsafe { &mut *context }
        .allocate_numeric_scratch::<true>(
            capacity as usize, stride as usize, alignment as usize, zeroed != 0,
        )
        .into()
}

/// Test a current compact F64 bank without changing any owner or reserving
/// storage. The compiler additionally proves last use and checks for raw
/// borrowed spans that carry no counted owner.
///
/// # Safety
/// A nonzero owner token is from a live compact view, as for writable().
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_exclusive_f64(
    heap: &Heap<'_>,
    owner: *mut Owner,
    data: *const u8,
    cells: usize,
) -> u64 {
    if owner.is_null() {
        return 0;
    }
    let record = unsafe { &*owner };
    u64::from(
        heap.owner_at(record.slot) == Some(owner)
            && record.references == 1
            && record.data.cast_const() == data
            && record.capacity == cells
            && record.stride == 8
            && record.alignment() >= 8,
    )
}

/// A successful writable view keeps the source's length, rows, and columns,
/// whether its backing was reused or copied.
///
/// # Safety
/// Both lanes and the current concrete backing owners belong to this live
/// transaction. `consume` additionally requires the compiler's last-use proof.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_writable(
    context: *mut Heap,
    source: *const u64,
    consume: u64,
    minimum: u64,
    stride: u64,
    alignment: u64,
    output: *mut u64,
) -> u64 {
    if context.is_null() || source.is_null() || output.is_null() {
        return INVALID;
    }
    let view = unsafe { ptr::read(source.cast::<View>()) };
    let result = unsafe { &mut *context }.writable(
        view,
        consume != 0,
        minimum as usize,
        stride as usize,
        alignment as usize,
    );
    match result {
        Ok(view) => {
            unsafe { ptr::copy_nonoverlapping(view.as_ptr(), output, 6) };
            0
        }
        Err(status) => status,
    }
}

/// Return the writable backing of a scalar view. The caller carries its
/// unchanged logical geometry and only reads backing words 0, 2, and 5.
///
/// # Safety
/// The source and the output belong to the current live heap. The output is
/// a disjoint six-word lane. The low bit of `layout` requires last-use proof
/// when set, and the remaining bits carry the scalar stride and alignment.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_writable_scalar(
    context: *mut Heap,
    data: u64,
    length: u64,
    capacity: u64,
    owner: u64,
    minimum: u64,
    layout: u64,
    output: *mut u64,
) -> u64 {
    let width = layout >> 1;
    if context.is_null() || output.is_null() || !matches!(width, 1 | 2 | 4 | 8) {
        return INVALID;
    }
    let result = unsafe { &mut *context }.writable(
        [data, length, capacity, 0, 0, owner],
        layout & 1 != 0,
        minimum as usize,
        width as usize,
        width as usize,
    );
    match result {
        Ok(view) => {
            unsafe {
                output.write(view[0]);
                output.add(2).write(view[2]);
                output.add(5).write(view[5]);
            }
            0
        }
        Err(status) => status,
    }
}

/// Return only the address and owner of a writable scalar view.
/// Successful capacity is the maximum of the source capacity and the minimum.
/// # Safety
/// The source and all current owners belong to the exclusive heap. The low
/// bit of `layout` requires last-use proof when set. Its other bits carry the
/// scalar stride and alignment.
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_writable_scalar_backing(
    context: *mut Heap,
    data: u64,
    length: u64,
    capacity: u64,
    owner: u64,
    minimum: u64,
    layout: u64,
) -> BackingResult {
    let width = layout >> 1;
    if context.is_null() || !matches!(width, 1 | 2 | 4 | 8) {
        return Err(INVALID).into();
    }
    // An empty or borrowed source seeks new backing. A reused owner has
    // already been checked against its nonzero, registered data address.
    unsafe { &mut *context }
        .writable(
            [data, length, capacity, 0, 0, owner],
            layout & 1 != 0,
            minimum as usize,
            width as usize,
            width as usize,
        )
        .into()
}

// Keep this as a tail-call target for the shared decrement. An inlined
// final release would require a frame even when another reference stays live.
/// Release a registered owner after its last reference is retired.
///
/// # Safety
/// The generated final release has decremented this current owner's count to zero.
#[inline(never)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_free(context: *mut Heap, owner: *mut Owner) -> u64 {
    if context.is_null() {
        return INVALID;
    }
    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
    {
        let heap = unsafe { &mut *context };
        if let Some(owner) = NonNull::new(owner)
            && unsafe { f64_output_pair::release_inline(heap, owner) }
        {
            return 0;
        }
        unsafe { release_final_owner(heap, owner) }
    }
    #[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair")))]
    match unsafe { (&mut *context).release(owner) } {
        Ok(()) => 0,
        Err(status) => status,
    }
}

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
#[cold]
#[inline(never)]
unsafe extern "C" fn release_final_owner(heap: &mut Heap<'_>, owner: *mut Owner) -> u64 {
    match unsafe { heap.release(owner) } {
        Ok(()) => 0,
        Err(status) => status,
    }
}

/// Retire one live reference, returning the status of any final release.
///
/// # Safety
/// The owner is nonnull and holds a reference from the current exclusive heap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_release_owner(context: *mut Heap, owner: *mut Owner) -> u64 {
    let references = unsafe { &mut (*owner).references };
    *references = references.wrapping_sub(1);
    if *references == 0 {
        unsafe { mech_compact_free(context, owner) }
    } else {
        0
    }
}

unsafe fn release_owners(context: *mut Heap, owners: &[*mut Owner]) -> u64 {
    for &owner in owners {
        if !owner.is_null() {
            // SAFETY: each nonnull owner holds its own reference in this heap.
            let status = unsafe { mech_compact_release_owner(context, owner) };
            if status != 0 {
                return status;
            }
        }
    }
    0
}

/// Retire one reference if present.
/// # Safety
/// A nonnull owner holds a reference from the exclusive current heap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_release_nullable(
    context: *mut Heap,
    owner: *mut Owner,
) -> u64 {
    unsafe { release_owners(context, &[owner]) }
}

/// Retire two references in source order, stopping at the first failure.
/// # Safety
/// Each nonnull owner holds a reference from the exclusive current heap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_release_two(
    context: *mut Heap,
    first: *mut Owner,
    second: *mut Owner,
) -> u64 {
    unsafe { release_owners(context, &[first, second]) }
}

/// Retire up to three references in source order, stopping at the first failure.
/// # Safety
/// Each nonnull owner holds a reference from the exclusive current heap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_release_three(
    context: *mut Heap,
    first: *mut Owner,
    second: *mut Owner,
    third: *mut Owner,
) -> u64 {
    unsafe { release_owners(context, &[first, second, third]) }
}

/// Retire up to four references in source order, stopping at the first failure.
/// # Safety
/// Each nonnull owner holds a reference from the exclusive current heap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_release_four(
    context: *mut Heap,
    first: *mut Owner,
    second: *mut Owner,
    third: *mut Owner,
    fourth: *mut Owner,
) -> u64 {
    unsafe { release_owners(context, &[first, second, third, fourth]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_backing_reuses_a_retired_exact_payload_and_keeps_live_owners_disjoint() {
        for borrowed_slots in [0, owner_storage::RECORDS] {
            let mut storage = OwnerStorage::default();
            let mut heap = Heap::with_owner_storage(&mut storage);
            // Exhaust the borrowed descriptor slots in the second pass so
            // the retired recurrence bank has a separately boxed record.
            for _ in 0..borrowed_slots {
                heap.allocate(1, 8, 8, true).unwrap();
            }
            let large = heap.allocate_numeric_scratch::<true>(4096, 8, 8, false).unwrap();
            let held = heap.allocate_numeric_scratch::<true>(4096, 8, 8, false).unwrap();
            assert_ne!(large[0], held[0]);
            unsafe { (held[0] as *mut u64).write(42) };
            unsafe { heap.release(large[5] as *mut Owner) }.unwrap();
            let different = heap.allocate_numeric_scratch::<true>(4097, 8, 8, false).unwrap();
            assert_ne!(large[0], different[0]);
            let reused = heap.allocate_numeric_scratch::<true>(4096, 8, 8, false).unwrap();
            assert_eq!(reused[0], large[0]);
            if borrowed_slots != 0 {
                assert_eq!(reused[5], large[5]);
            }
            assert_eq!(unsafe { (held[0] as *const u64).read() }, 42);
            assert_eq!(heap.counters.payload_requests, 4 + borrowed_slots as u64);
            assert_eq!(
                heap.counters.requested_payload_bytes,
                (4 * 4096 + 1 + borrowed_slots as u64) * 8,
            );
            heap.discard_private();
            assert_eq!(heap.counters.live_payload_bytes, 0);
        }
    }
    #[test]
    fn workspace_plan_tracks_cumulative_geometry_alignment_and_overflow() {
        let mut plan = WorkspaceRequirements::default();
        let e = plan.require_f64_product([2, 3], [3, 5]).unwrap();
        let f = plan.require_f64_product([5, 4], [4, 7]).unwrap();
        assert_eq!(plan.require_f64_product(e, f), Ok([2, 7]));
        assert_eq!(
            (plan.payload_words(), plan.owner_slots()),
            (10 + 35 + 14, 3)
        );
        assert_eq!(plan.owner_bytes(), 3 * size_of::<WorkspaceSlot>());
        let before = plan;
        assert_eq!(plan.require_f64_product([2, 4], [3, 2]), Err(INVALID));
        assert_eq!(plan.require_f64_matrix(usize::MAX, 2), Err(INVALID));
        assert_eq!(plan.require_f64_matrix(usize::MAX, 1), Err(INVALID));
        assert_eq!(plan.require_allocation(1, 8, 3), Err(INVALID));
        assert_eq!(plan.require_allocation(1, 0, 1), Err(INVALID));
        plan.require_f64_matrix(0, 10).unwrap();
        assert_eq!(plan, before);
        let mut plan = WorkspaceRequirements::default();
        plan.require_allocation(3, 1, 1).unwrap();
        plan.require_f64_matrix(1, 1).unwrap();
        assert_eq!((plan.payload_bytes(), plan.payload_words()), (16, 2));
        let mut words = [MaybeUninit::new(u64::MAX); 2];
        let mut slots = [WorkspaceSlot::default(), WorkspaceSlot::default()];
        assert!(matches!(
            Workspace::new(plan, &mut words[..1], &mut slots),
            Err(ALLOCATION)
        ));
        assert!(matches!(
            Workspace::new(plan, &mut words, &mut slots[..1]),
            Err(ALLOCATION)
        ));
        let mut workspace = Workspace::new(plan, &mut words, &mut slots).unwrap();
        let mut heap = Heap::with_workspace(&mut workspace).unwrap();
        let bytes = heap.allocate(3, 1, 1, false).unwrap();
        unsafe {
            std::ptr::write_bytes(bytes[0] as *mut u8, 6, 3);
        }
        unsafe {
            heap.release(bytes[5] as *mut Owner).unwrap();
        }
        // The first issued record is retired; its payload cannot be reused yet.
        assert_eq!(heap.allocate(2, 8, 8, true), Err(ALLOCATION));
        let aligned = heap.allocate(1, 8, 8, true).unwrap();
        assert_eq!(aligned[0], bytes[0] + 8);
        assert_eq!(unsafe { (aligned[0] as *const u64).read() }, 0);
        assert_eq!(heap.counters.live_payload_bytes, 8);
        assert_eq!(heap.counters.requested_payload_bytes, 11);
        assert_eq!(heap.counters.payload_requests, 2);
        assert!(heap.registry.is_none());
    }

    #[test]
    fn projection_loan_checks_heap_backing_shape_and_live_reference() {
        let mut heap = Heap::new();
        let other = Heap::new();
        let view = heap.allocate(4, 8, 8, false).unwrap();
        let owner = view[5] as *mut Owner;
        let data = view[0] as *const u8;
        // SAFETY: all queries use this still-live owner and never dereference data.
        unsafe {
            assert_eq!(mech_compact_exclusive_f64(&heap, owner, data, 4), 0);
            (*owner).references = 1;
            assert_eq!(mech_compact_exclusive_f64(&heap, owner, data, 4), 1);
            assert_eq!(mech_compact_exclusive_f64(&other, owner, data, 4), 0);
            assert_eq!(
                mech_compact_exclusive_f64(&heap, owner, data.wrapping_add(8), 4),
                0
            );
            assert_eq!(mech_compact_exclusive_f64(&heap, owner, data, 3), 0);
            (*owner).references = 2;
            assert_eq!(mech_compact_exclusive_f64(&heap, owner, data, 4), 0);
            (*owner).references = 0;
            heap.release(owner).unwrap();
        }
    }

    #[test]
    fn workspace_outputs_live_until_release_and_returned_bytes_cannot_transfer() {
        let mut plan = WorkspaceRequirements::default();
        for _ in 0..2 {
            plan.require_allocation(8, 1, 1).unwrap();
        }
        let mut backing = [MaybeUninit::new(0xa5a5_a5a5_a5a5_a5a5u64); 2];
        let mut slots = [WorkspaceSlot::default(), WorkspaceSlot::default()];
        let mut workspace = Workspace::new(plan, &mut backing, &mut slots).unwrap();
        let source = [1u8, 2, 3];
        let mut heap = Heap::with_workspace(&mut workspace).unwrap();
        let mut first = heap
            .writable([source.as_ptr() as u64, 3, 3, 1, 3, 0], true, 8, 1, 1)
            .unwrap();
        assert_ne!(first[0], source.as_ptr() as u64);
        assert_ne!(first[5], 0);
        unsafe {
            (*(first[5] as *mut Owner)).references = 2;
        }
        let second = heap.writable(first, true, 8, 1, 1).unwrap();
        assert_ne!((first[0], first[5]), (second[0], second[5]));
        unsafe {
            (second[0] as *mut u8).write(42);
            (*(second[5] as *mut Owner)).references = 1;
            assert_eq!((first[0] as *const u8).read(), 1);
            assert_eq!((first[0] as *const u8).add(7).read(), 0xa5);
            assert_eq!(
                mech_compact_release_owner(&mut heap, first[5] as *mut Owner),
                0
            );
            assert_eq!(heap.take_u8(first), Err(INVALID));
        }
        assert_eq!(heap.reset_workspace(), Err(INVALID));
        assert_eq!(heap.allocate(1, 1, 1, false), Err(ALLOCATION));
        assert_eq!(heap.counters.live_payload_bytes, 16);
        unsafe {
            assert_eq!(
                mech_compact_release_owner(&mut heap, first[5] as *mut Owner),
                0
            );
            assert_eq!((second[0] as *const u8).read(), 42);
            assert_eq!(heap.counters.live_payload_bytes, 8);
            assert_eq!(
                mech_compact_release_owner(&mut heap, second[5] as *mut Owner),
                0
            );
        }
        heap.reset_workspace().unwrap();
        first = heap.allocate(8, 1, 1, true).unwrap();
        assert_eq!(unsafe { (first[0] as *const u8).read() }, 0);
        assert_eq!(source, [1, 2, 3]);
        drop(heap); // An unexported result can be reclaimed after a failed invocation.
        let mut second_call = Heap::with_workspace(&mut workspace).unwrap();
        assert!(second_call.allocate(8, 1, 1, true).is_ok());
    }

    #[test]
    fn workspace_rejects_parallel_entry_before_starting_workers() {
        let mut workspace =
            Workspace::new(WorkspaceRequirements::default(), &mut [], &mut []).unwrap();
        let mut heap = Heap::with_workspace(&mut workspace).unwrap();
        let input = [1u64];
        let mut output = [u64::MAX];
        // The serial context must reject before looking through a worker address.
        let result = unsafe {
            mech_compact_parallel(&mut heap, 1, input.as_ptr(), 1, 1, 1, output.as_mut_ptr())
        };
        assert_eq!(result.status, INVALID);
        assert_eq!(output, [u64::MAX]);
        assert_eq!(heap.parallel_batches, 0);
    }

    #[test]
    fn shared_retirement_keeps_the_live_alias_until_its_final_release() {
        let mut heap = Heap::new();
        let view = heap.allocate(12, 1, 1, true).unwrap();
        let owner = view[5] as *mut Owner;
        unsafe {
            (*owner).references = 2;
            (*owner).data.write(37);
        }
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owner) }, 0);
        assert_eq!(unsafe { (*owner).references }, 1);
        assert_eq!(unsafe { (*owner).data.read() }, 37);
        assert_eq!(heap.counters.live_payload_bytes, 12);
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owner) }, 0);
        assert!(heap.first_owner.is_null());
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }

    #[test]
    fn allocation_and_writable_results_keep_their_abi_geometry() {
        let mut heap = Heap::new();
        for capacity in [0, 12] {
            let mut view = [u64::MAX; 6];
            assert_eq!(
                unsafe { mech_compact_allocate(&mut heap, capacity, 1, 1, 1, view.as_mut_ptr()) },
                0
            );
            assert_eq!([view[1], view[3], view[4]], [0, 1, 0]);
        }
        let mut source = heap.allocate(12, 1, 1, true).unwrap();
        source[1] = 6;
        source[3] = 2;
        source[4] = 3;
        unsafe { (*(source[5] as *mut Owner)).references = 1 };
        for (consume, capacity, reuses) in [(0, 12, false), (1, 12, true), (1, 20, false)] {
            let mut view = [u64::MAX; 6];
            assert_eq!(
                unsafe {
                    mech_compact_writable(
                        &mut heap,
                        source.as_ptr(),
                        consume,
                        capacity,
                        1,
                        1,
                        view.as_mut_ptr(),
                    )
                },
                0
            );
            assert_eq!([view[1], view[3], view[4]], [6, 2, 3]);
            assert_eq!(view[5] == source[5], reuses);
        }
    }

    #[test]
    fn owned_f64_result_can_reuse_a_stronger_backing_alignment() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let first = heap.allocate(2, 8, 8, true).unwrap();
        let mut view = heap.allocate(5, 8, 16, true).unwrap();
        view[1] = 5;
        view[3] = 5;
        view[4] = 1;
        let owner = view[5] as *mut Owner;
        assert_eq!(view[0] % 16, 0);
        assert_eq!(unsafe { (*owner).alignment() }, 16);
        // The two result banks remain independent and neither needs the slab.
        assert!(!heap.registry.as_ref().unwrap().scratch.contains(owner));
        unsafe { (*owner).references = 1 };
        assert_eq!(
            unsafe { mech_compact_exclusive_f64(&heap, owner, view[0] as *const u8, 5) },
            1
        );
        assert_eq!(heap.writable(view, true, 5, 8, 8).unwrap(), view);
        for alignment in [0, 3, 32] {
            assert_eq!(heap.writable(view, true, 5, 8, alignment), Err(INVALID));
        }
        unsafe { heap.release(first[5] as *mut Owner).unwrap() };
        assert_eq!(heap.counters.live_payload_bytes, 40);
        assert_eq!(unsafe { (view[0] as *const u64).read() }, 0);
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owner) }, 0);
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }

    #[test]
    fn borrowed_owner_storage_survives_heap_moves_and_failure_retries() {
        let mut storage = OwnerStorage::default();
        let address = storage.records.as_mut_ptr().cast::<Owner>();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let mut output = heap.allocate(13, 1, 1, false).unwrap();
        let owner = output[5] as *mut Owner;
        assert_eq!(owner, address);
        let scratch = heap.allocate(4, 8, 8, false).unwrap();
        assert_ne!(scratch[5] as *mut Owner, owner);
        unsafe {
            (output[0] as *mut u8).write(17);
            (*owner).references = 2;
        }
        output[1] = 1;
        output[4] = 1;
        let mut moved = heap;
        assert_eq!(unsafe { moved.take_u8(output) }, Err(INVALID));
        unsafe { (*owner).references = 1 };
        let published = unsafe { moved.take_u8(output) }.unwrap();
        assert_eq!(published, [17]);
        assert_eq!(published.capacity(), 13);
        let retry = moved.allocate(3, 2, 2, false).unwrap();
        assert_eq!(retry[5] as *mut Owner, address);
        moved.discard_private();
        assert_eq!(moved.counters.live_payload_bytes, 0);
        assert_eq!(published, [17]);
    }

    #[test]
    fn inline_owner_transfers_with_live_tail_and_reuses_its_slot() {
        let mut heap = Heap::new();
        let mut result = heap.allocate(13, 1, 1, false).unwrap();
        let owner = result[5] as *mut Owner;
        assert_eq!(heap.owner_at(0), Some(owner));
        assert!(heap.registry.is_none());
        let scratch = heap.allocate(4, 8, 8, false).unwrap();
        let scratch_owner = scratch[5] as *mut Owner;
        assert_eq!(heap.owner_at(1), Some(scratch_owner));
        unsafe {
            (result[0] as *mut u8).write(17);
            (*owner).references = 2;
        }
        result[1] = 1;
        result[4] = 1;
        assert_eq!(unsafe { heap.take_u8(result) }, Err(INVALID));
        assert_eq!(heap.owner_at(0), Some(owner));
        unsafe { (*owner).references = 1 };
        let published = unsafe { heap.take_u8(result) }.unwrap();
        assert_eq!(published, [17]);
        assert_eq!(published.capacity(), 13);
        assert_eq!(heap.owner_at(0), Some(ptr::null_mut()));
        assert_eq!(heap.owner_at(1), Some(scratch_owner));
        assert!(
            heap.registry
                .as_ref()
                .is_some_and(|r| r.get(1) == Some(scratch_owner))
        );
        let next = heap.allocate(9, 2, 2, false).unwrap();
        assert_eq!(heap.owner_at(0), Some(next[5] as *mut Owner));
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        assert_eq!(heap.owner_at(0), Some(ptr::null_mut()));
        assert_eq!(heap.owner_at(1), Some(ptr::null_mut()));
        assert_eq!(published, [17]);
    }

    #[test]
    fn live_alias_copies_initialized_prefix_and_keeps_capacity() {
        let mut heap = Heap::new();
        let mut original = heap.allocate(305257, 8, 8, false).unwrap();
        unsafe {
            (original[0] as *mut u64).write(17);
            (original[0] as *mut u64).add(1).write(29);
            (*(original[5] as *mut Owner)).references = 2;
        }
        original[1] = 2;
        original[4] = 2;
        let copy = heap.writable(original, true, 2, 8, 8).unwrap();
        assert_ne!(copy[0], original[0]);
        assert_eq!(copy[2], 305257);
        assert_eq!(heap.counters.initialized_bytes_copied, 16);
        unsafe {
            (copy[0] as *mut u64).write(99);
            assert_eq!((original[0] as *const u64).read(), 17);
        }
        let before = heap.counters.payload_requests;
        unsafe {
            (*(original[5] as *mut Owner)).references = 1;
        }
        let reused = heap.writable(original, true, 2, 8, 8).unwrap();
        assert_eq!(reused, original);
        assert_eq!(heap.counters.payload_requests, before);
    }
    #[test]
    fn scratch_probe_observes_only_the_explicitly_selected_word_count() {
        for words in [13, 47, 103] {
            let mut heap = Heap::new();
            heap.scratch_audit.words = Some(words);
            heap.scratch_poison = Some(17);
            let selected = heap.allocate(words, 4, 4, true).unwrap();
            let other = heap.allocate(words + 1, 4, 4, true).unwrap();
            assert_eq!(heap.scratch_audit.allocations, 1);
            // SAFETY: both live U32 arrays were fully initialized.
            unsafe {
                assert_eq!((selected[0] as *const u32).add(words - 1).read(), 17);
                assert_eq!((other[0] as *const u32).add(words - 1).read(), 0);
            }
        }
    }
    #[test]
    fn real_cache_and_tree_are_initialized_but_path_reserve_is_not() {
        let mut heap = Heap::new();
        let tree = heap.allocate(262144, 2, 2, true).unwrap();
        let cache = heap.allocate(1500513, 4, 4, true).unwrap();
        let nodes = heap.allocate(305257, 8, 8, false).unwrap();
        unsafe {
            assert_eq!((tree[0] as *const u16).add(262143).read(), 0);
            assert_eq!((cache[0] as *const u32).add(1500512).read(), 0);
        }
        assert_eq!(heap.counters.zeroed_bytes, 262144 * 2 + 1500513 * 4);
        assert_eq!(nodes[1], 0);
        assert_eq!(nodes[2], 305257);
        assert_eq!(heap.counters.initialized_bytes_copied, 0);
    }
    #[test]
    fn clear_keeps_private_capacity_and_copies_no_elements() {
        let mut heap = Heap::new();
        let mut source = heap.allocate(305257, 8, 8, false).unwrap();
        unsafe {
            (*(source[5] as *mut Owner)).references = 1;
        }
        // A clear result has an empty initialized prefix. No unread bytes are
        // exposed and no old element is copied into a new backing.
        source[1] = 0;
        source[3] = 1;
        source[4] = 0;
        let requests = heap.counters.payload_requests;
        assert_eq!(heap.writable(source, true, 0, 8, 8).unwrap(), source);
        assert_eq!(heap.counters.payload_requests, requests);
        unsafe {
            (*(source[5] as *mut Owner)).references = 2;
        }
        let other = heap.writable(source, true, 0, 8, 8).unwrap();
        assert_ne!(other[0], source[0]);
        assert_eq!(other[2], 305257);
        assert_eq!(heap.counters.initialized_bytes_copied, 0);
    }
    #[test]
    fn rejected_physical_size_keeps_source_and_result_lane_and_recovers() {
        let mut heap = Heap::new();
        let mut source = heap.allocate(13, 1, 1, false).unwrap();
        source[1] = 2;
        source[4] = 2;
        unsafe {
            (source[0] as *mut u8).write(17);
            (source[0] as *mut u8).add(1).write(29);
            (*(source[5] as *mut Owner)).references = 2;
        }
        let before = source;
        let mut output = [0x5555555555555555u64; 6];
        let expected = output;
        // usize::MAX cannot describe a Rust allocation. This rejects without
        // attempting an enormous allocation or changing current owned storage.
        let status = unsafe {
            mech_compact_writable(
                &mut heap,
                source.as_ptr(),
                0,
                u64::MAX,
                1,
                1,
                output.as_mut_ptr(),
            )
        };
        assert_eq!(status, 1);
        assert_eq!(source, before);
        assert_eq!(output, expected);
        unsafe {
            assert_eq!((source[0] as *const u8).read(), 17);
            assert_eq!((source[0] as *const u8).add(1).read(), 29);
            assert_eq!((*(source[5] as *const Owner)).references, 2);
        }
        let status = unsafe {
            mech_compact_writable(&mut heap, source.as_ptr(), 0, 3, 1, 1, output.as_mut_ptr())
        };
        assert_eq!(status, 0);
        assert_eq!(output[1], 2);
        assert_eq!(output[2], 13);
        assert_ne!(output[0], source[0]);
        assert_eq!(heap.counters.initialized_bytes_copied, 2);
    }
}

impl Heap<'_> {
    /// Transfer the sole final U8 allocation without a payload copy. All view
    /// aliases are counted by the generated typed source-value lifetime code.
    ///
    /// # Safety
    /// The view must originate from this heap in the exact generated entry.
    #[inline]
    pub unsafe fn take_u8(&mut self, view: View) -> Result<Vec<u8>, u64> {
        if self.is_bounded() {
            return Err(INVALID);
        }
        // SAFETY: this diagnostic view and its owner are live in this heap.
        let slot = unsafe { self.checked_row_slot(view, 1, 1)? };
        let [pointer, length, capacity, _, _, owner] = view;
        self.remove_slot(slot);
        self.counters.live_payload_bytes -= capacity;
        // SAFETY: the validated record is sole and belongs to the current heap.
        unsafe { self.retire_record(owner as *mut Owner) };
        // Allocation uses this exact U8 layout through the pinned global
        // allocator. The Vec becomes its sole owner and retains full capacity.
        let result =
            unsafe { Vec::from_raw_parts(pointer as *mut u8, length as usize, capacity as usize) };
        Ok(result)
    }

    unsafe fn checked_row_slot(
        &self,
        view: View,
        stride: usize,
        align: usize,
    ) -> Result<usize, u64> {
        let [pointer, length, capacity, rows, columns, owner] = view;
        if rows != 1 || columns != length || length > capacity || owner == 0 {
            return Err(INVALID);
        }
        let owner = owner as *mut Owner;
        // SAFETY: final views are returned by the exact linked native body. A
        // current heap slot, exact backing geometry and sole reference are all
        // checked before removing that owner and constructing the Vec.
        let record = unsafe { &*owner };
        if self.owner_at(record.slot) != Some(owner)
            || record.references != 1
            || record.stride != stride
            || record.alignment_and_mapping != align
            || record.data as u64 != pointer
            || record.capacity as u64 != capacity
        {
            return Err(INVALID);
        }
        Ok(record.slot)
    }
}

#[cfg(all(test, target_os = "macos"))]
mod mapped_tests {
    use super::*;

    #[test]
    fn smaller_numeric_zeros_keep_allocator_backing_and_recover_after_release() {
        let count = zero_pages::minimum_mapping_bytes() / 2 / 2;
        let mut heap = Heap::new();
        zero_pages::DENY.with(|deny| deny.set(true));
        let first = heap.allocate(count, 2, 2, true);
        zero_pages::DENY.with(|deny| deny.set(false));
        let mut first = first.unwrap();
        let words = unsafe { std::slice::from_raw_parts_mut(first[0] as *mut u16, count) };
        assert!(words.iter().all(|word| *word == 0));
        words[0] = 17;
        words[count - 1] = 29;
        first[1] = count as u64;
        first[4] = count as u64;
        unsafe { (*(first[5] as *mut Owner)).references = 2 };
        let copied = heap.writable(first, true, count, 2, 2).unwrap();
        assert_ne!(copied[0], first[0]);
        unsafe { (copied[0] as *mut u16).write(73) };
        assert_eq!((words[0], words[count - 1]), (17, 29));
        assert_eq!(heap.counters.mapped_payload_requests, 0);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        let retry = heap.allocate(count, 2, 2, true).unwrap();
        assert!(
            unsafe { std::slice::from_raw_parts(retry[0] as *const u16, count) }
                .iter()
                .all(|word| *word == 0)
        );
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        assert_eq!(heap.counters.live_mapped_payload_bytes, 0);
    }

    #[test]
    fn mapped_numeric_zeros_remain_readable_and_live_aliases_keep_their_words() {
        assert_eq!(
            std::mem::size_of::<Owner>(),
            6 * std::mem::size_of::<usize>()
        );
        let mut heap = Heap::new();
        let mut source = heap.allocate(262144, 4, 4, true).unwrap();
        let bytes = 262144 * 4;
        assert_eq!(heap.counters.mapped_payload_requests, 1);
        assert_eq!(heap.counters.mapped_payload_bytes, bytes);
        let old = unsafe { std::slice::from_raw_parts_mut(source[0] as *mut u32, 262144) };
        assert!(old.iter().all(|value| *value == 0));
        old[0] = 17;
        old[262143] = 29;
        source[1] = 262144;
        source[4] = 262144;
        unsafe { (*(source[5] as *mut Owner)).references = 2 };
        let copied = heap.writable(source, true, 262144, 4, 4).unwrap();
        assert_ne!(source[0], copied[0]);
        assert_eq!(copied[2], source[2]);
        unsafe { (copied[0] as *mut u32).write(99) };
        assert_eq!(old[0], 17);
        assert_eq!(old[262143], 29);
        assert_eq!(heap.counters.initialized_bytes_copied, bytes);
        assert_eq!(heap.counters.mapped_payload_requests, 1);
        heap.discard_private();
        assert_eq!(heap.counters.live_mapped_payload_bytes, 0);
    }

    #[test]
    fn failed_mapping_keeps_prior_backing_and_recovers_on_retry() {
        let mut heap = Heap::new();
        let prior = heap.allocate(262144, 4, 4, true).unwrap();
        unsafe { (prior[0] as *mut u32).write(73) };
        let requests = heap.counters.payload_requests;
        zero_pages::DENY.with(|deny| deny.set(true));
        assert_eq!(heap.allocate(1500513, 4, 4, true), Err(ALLOCATION));
        zero_pages::DENY.with(|deny| deny.set(false));
        assert_eq!(heap.counters.payload_requests, requests);
        assert_eq!(unsafe { (prior[0] as *const u32).read() }, 73);
        let retry = heap.allocate(1500513, 4, 4, true).unwrap();
        assert_eq!(unsafe { (retry[0] as *const u32).add(1500512).read() }, 0);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        assert_eq!(heap.counters.live_mapped_payload_bytes, 0);
    }

    #[test]
    fn byte_output_retains_the_original_allocator_and_transfer() {
        let mut heap = Heap::new();
        let mut output = heap.allocate(131072, 1, 1, true).unwrap();
        assert_eq!(heap.counters.mapped_payload_requests, 0);
        unsafe {
            (output[0] as *mut u8).write(42);
            (*(output[5] as *mut Owner)).references = 1;
        }
        output[1] = 1;
        output[4] = 1;
        let published = unsafe { heap.take_u8(output) }.unwrap();
        assert_eq!(published, [42]);
        assert_eq!(published.capacity(), 131072);
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}

#[cfg(all(test, target_os = "macos"))]
pub(crate) fn deny_test_mapping(denied: bool) {
    zero_pages::DENY.with(|deny| deny.set(denied));
}

/// Concrete native thread entry and storage transfer. Captures are immutable
/// typed word packets with zero borrowed owner lanes. Workers execute the
/// generated function, own disjoint heaps, and finish before this call returns.
/// No source operation, schema, tag, post or scoring algorithm is known here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeStatus {
    pub status: u64,
    pub origin: u64,
}
struct Completed {
    heap: Heap<'static>,
    status: NativeStatus,
}
impl Heap<'_> {
    fn adopt(&mut self, other: &mut Heap<'static>) -> Result<(), u64> {
        if self.is_bounded() || other.is_bounded() {
            return Err(INVALID);
        }
        debug_assert!(
            other.storage.is_none(),
            "workers use owned descriptors"
        );
        let secondary = other.registry.iter().flat_map(|registry| registry.owners());
        for owner in std::iter::once(other.first_owner).chain(secondary) {
            if owner.is_null() {
                continue;
            }
            // SAFETY: the joined worker transfers each live concrete allocation
            // once. No other job or thread can subsequently touch its owner.
            unsafe { self.register(owner) };
        }
        self.counters.payload_requests += other.counters.payload_requests;
        self.counters.requested_payload_bytes += other.counters.requested_payload_bytes;
        self.counters.initialized_bytes_copied += other.counters.initialized_bytes_copied;
        self.counters.zeroed_bytes += other.counters.zeroed_bytes;
        #[cfg(test)]
        {
            self.counters.mapped_payload_requests += other.counters.mapped_payload_requests;
            self.counters.mapped_payload_bytes += other.counters.mapped_payload_bytes;
            self.counters.live_mapped_payload_bytes += other.counters.live_mapped_payload_bytes;
            other.counters.live_mapped_payload_bytes = 0;
        }
        self.counters.live_payload_bytes += other.counters.live_payload_bytes;
        self.counters.peak_payload_bytes = self
            .counters
            .peak_payload_bytes
            .max(self.counters.live_payload_bytes);
        other.first_owner = ptr::null_mut();
        other.registry = Default::default();
        other.counters.live_payload_bytes = 0;
        Ok(())
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_parallel(
    context: *mut Heap,
    function: usize,
    input: *const u64,
    input_words: usize,
    output_words: usize,
    count: usize,
    output: *mut u64,
) -> NativeStatus {
    let invalid = NativeStatus {
        status: INVALID,
        origin: u64::MAX,
    };
    if context.is_null() {
        return invalid;
    }
    // SAFETY: the caller supplies the exclusive invocation's live heap.
    // End this borrow before any diagnostic jobs run.
    if unsafe { (&*context).is_bounded() } {
        return invalid;
    }
    if function == 0
        || input.is_null()
        || output.is_null()
        || count == 0
        || count > 8
        || input_words == 0
        || output_words == 0
    {
        return invalid;
    }
    // Serial workspace has no independently owned worker arenas. Reject
    // this unsupported entry before allocating jobs or spawning threads.
    if unsafe { (*context).workspace().is_some() } {
        return invalid;
    }
    let Some(input_length) = count.checked_mul(input_words) else {
        return invalid;
    };
    let Some(output_length) = count.checked_mul(output_words) else {
        return invalid;
    };
    if input_length > isize::MAX as usize / 8 || output_length > isize::MAX as usize / 8 {
        return invalid;
    }
    // SAFETY: compiler-owned typed entry and bounded disjoint stack packets.
    let call: unsafe extern "C" fn(*mut Heap, *const u64, *mut u64) -> NativeStatus =
        unsafe { std::mem::transmute(function) };
    let packets = unsafe { std::slice::from_raw_parts(input, input_length) };
    let output_address = output as usize;
    let mut failed = false;
    // Keep concrete job storage in this caller's scope. Each native worker has
    // one exclusive slot; no heap or owner type acquires a blanket Send promise.
    let mut jobs = (0..count)
        .map(|_| Completed {
            heap: Heap::new(),
            status: invalid,
        })
        .collect::<Vec<_>>();
    let completed = std::thread::scope(|scope| {
        let mut threads = Vec::with_capacity(count);
        for (ordinal, job) in jobs.iter_mut().enumerate() {
            let packet = &packets[ordinal * input_words..(ordinal + 1) * input_words];
            let destination = output_address + ordinal * output_words * 8;
            let job_address = job as *mut Completed as usize;
            match std::thread::Builder::new().spawn_scoped(scope, move || {
                // SAFETY: jobs never moves or resizes until every scoped join
                // completes. Only this worker touches its initialized slot;
                // captures are immutable and output packets do not overlap.
                let job = unsafe { &mut *(job_address as *mut Completed) };
                job.status =
                    unsafe { call(&mut job.heap, packet.as_ptr(), destination as *mut u64) };
            }) {
                Ok(thread) => threads.push(thread),
                Err(_) => {
                    failed = true;
                    break;
                }
            }
        }
        let mut completed = 0;
        for thread in threads {
            match thread.join() {
                Ok(()) => completed += 1,
                Err(_) => failed = true,
            }
        }
        completed
    });
    // SAFETY: every spawned worker has joined. Only this thread uses context.
    let parent = unsafe { &mut *context };
    parent.parallel_batches += 1;
    parent.parallel_peak_workers = parent.parallel_peak_workers.max(completed as u64);
    let status = if failed {
        NativeStatus {
            status: ALLOCATION,
            origin: u64::MAX,
        }
    } else {
        jobs.iter()
            .find_map(|job| (job.status.status != 0).then_some(job.status))
            .unwrap_or(NativeStatus {
                status: 0,
                origin: 0,
            })
    };
    if status.status != 0 {
        for job in &mut jobs {
            job.heap.discard_private();
        }
        return status;
    }
    let upper = parent.counters.live_payload_bytes
        + jobs
            .iter()
            .map(|job| job.heap.counters.peak_payload_bytes)
            .sum::<u64>();
    parent.counters.parallel_peak_payload_upper_bound =
        parent.counters.parallel_peak_payload_upper_bound.max(upper);
    for job in &mut jobs {
        if let Err(status) = parent.adopt(&mut job.heap) {
            return NativeStatus {
                status,
                origin: u64::MAX,
            };
        }
    }
    status
}

#[cfg(test)]
mod parallel_tests {
    use super::*;

    fn mapped_words() -> usize {
        #[cfg(target_os = "macos")]
        {
            zero_pages::minimum_mapping_bytes() / 8
        }
        #[cfg(not(target_os = "macos"))]
        {
            32768
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn refused_mapping_preserves_existing_storage_and_recovers() {
        let mut heap = Heap::new();
        let existing = heap.allocate(3, 8, 8, false).unwrap();
        deny_test_mapping(true);
        let denied = heap.allocate(mapped_words(), 8, 8, true);
        deny_test_mapping(false);
        assert_eq!(denied.unwrap_err(), ALLOCATION);
        assert_eq!(heap.counters.live_payload_bytes, 24);
        assert_eq!(heap.first_owner, existing[5] as *mut Owner);
        heap.allocate(mapped_words(), 8, 8, true).unwrap();
        heap.discard_private();
    }
    unsafe extern "C" fn copy_borrow(
        context: *mut Heap,
        input: *const u64,
        output: *mut u64,
    ) -> NativeStatus {
        // SAFETY: the test passes four initialized words per packet.
        let packet = unsafe { std::slice::from_raw_parts(input, 4) };
        let heap = unsafe { &mut *context };
        let mut view = heap.allocate(mapped_words(), 8, 8, true).unwrap();
        view[1] = 3;
        view[4] = 3;
        // The native writer initializes its own storage; the shared input is
        // an immutable borrow and never appears in a worker owner registry.
        for i in 0..3 {
            unsafe {
                (view[0] as *mut u64)
                    .add(i)
                    .write((packet[0] as *const u64).add(i).read() + packet[1]);
            }
        }
        unsafe {
            (*(view[5] as *mut Owner)).references = 1;
        }
        if packet[2] != 0 {
            return NativeStatus {
                status: packet[2],
                origin: packet[3],
            };
        }
        unsafe {
            ptr::copy_nonoverlapping(view.as_ptr(), output, 6);
        }
        NativeStatus {
            status: 0,
            origin: 0,
        }
    }
    #[test]
    fn joined_workers_transfer_owned_mappings_and_preserve_borrowed_inputs() {
        for count in [1, 2, 4, 8] {
            let mut parent = Heap::new();
            let existing = parent.allocate(3, 8, 8, false).unwrap();
            let borrowed = [11u64, 19, 31];
            let input = (0..count)
                .flat_map(|i| [borrowed.as_ptr() as u64, i as u64, 0, 0])
                .collect::<Vec<_>>();
            let mut output = vec![[0u64; 6]; count];
            let status = unsafe {
                mech_compact_parallel(
                    &mut parent,
                    copy_borrow as *const () as usize,
                    input.as_ptr(),
                    4,
                    6,
                    count,
                    output.as_mut_ptr().cast(),
                )
            };
            assert_eq!(status.status, 0);
            assert_eq!(parent.parallel_peak_workers, count as u64);
            assert_eq!(parent.parallel_batches, 1);
            assert_eq!(
                parent.counters.live_payload_bytes,
                24 + count as u64 * mapped_words() as u64 * 8
            );
            assert_eq!(parent.counters.payload_requests, 1 + count as u64);
            assert_eq!(parent.first_owner, existing[5] as *mut Owner);
            for (i, view) in output.iter().enumerate() {
                let owner = view[5] as *mut Owner;
                assert_eq!(parent.owner_at(unsafe { (*owner).slot }), Some(owner));
                let values = unsafe { std::slice::from_raw_parts(view[0] as *const u64, 3) };
                assert_eq!(values, borrowed.map(|v| v + i as u64));
                assert_eq!(unsafe { (*(view[5] as *const Owner)).references }, 1);
            }
            assert_eq!(borrowed, [11, 19, 31]);
            #[cfg(target_os = "macos")]
            assert_eq!(
                parent.counters.live_mapped_payload_bytes,
                count as u64 * mapped_words() as u64 * 8
            );
            parent.discard_private();
            assert_eq!(parent.counters.live_payload_bytes, 0);
        }
    }
    #[test]
    fn failed_workers_report_first_source_ordinal_without_adopting_partial_outputs() {
        let mut parent = Heap::new();
        let existing = parent.allocate(3, 8, 8, false).unwrap();
        let borrowed = [11u64, 19, 31];
        let input = (0..4)
            .flat_map(|i| {
                [
                    borrowed.as_ptr() as u64,
                    i,
                    if i == 1 || i == 3 { 71 + i } else { 0 },
                    100 + i,
                ]
            })
            .collect::<Vec<_>>();
        let mut output = [[0u64; 6]; 4];
        let status = unsafe {
            mech_compact_parallel(
                &mut parent,
                copy_borrow as *const () as usize,
                input.as_ptr(),
                4,
                6,
                4,
                output.as_mut_ptr().cast(),
            )
        };
        assert_eq!(status.status, 72);
        assert_eq!(status.origin, 101);
        assert_eq!(parent.counters.live_payload_bytes, 24);
        assert_eq!(parent.first_owner, existing[5] as *mut Owner);
        assert!(parent.registry.is_none());
        parent.discard_private();
    }
    #[test]
    fn invalid_parallel_packet_geometry_rejects_before_any_worker_runs() {
        let mut parent = Heap::new();
        let input = [0u64; 4];
        let mut output = [0u64; 6];
        for (input_words, output_words, count) in [
            (0, 6, 4),
            (4, 0, 4),
            (4, 6, 0),
            (4, 6, 9),
            (usize::MAX, 6, 4),
            (4, usize::MAX, 4),
        ] {
            let status = unsafe {
                mech_compact_parallel(
                    &mut parent,
                    copy_borrow as *const () as usize,
                    input.as_ptr(),
                    input_words,
                    output_words,
                    count,
                    output.as_mut_ptr(),
                )
            };
            assert_eq!(status.status, INVALID);
            assert_eq!(parent.parallel_batches, 0);
            assert_eq!(parent.counters.payload_requests, 0);
        }
    }
}

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs"))]
mod f64_output_pair;

#[cfg(all(test, feature = "canonical-native-program"))]
pub(crate) use f64_output_pair::{
    mech_compact_allocate_checked_inline_f64_output,
    mech_compact_allocate_exact_borrowed_product_output,
    mech_compact_allocate_f64_output_pair,
    mech_compact_allocate_inline_f64_output_pair,
    mech_compact_allocate_owned_dense_product_output,
    mech_compact_allocate_owned_inline_f64_output,
    mech_compact_allocate_owned_inline_f64_output_pair,
    mech_compact_allocate_owned_row_product_output,
    mech_compact_writable_inline_f64,
};
#[cfg(all(
    test,
    not(feature = "canonical-native-program"),
    feature = "canonical-native-runtime",
    target_arch = "aarch64",
    target_os = "macos"
))]
pub(in crate::native_artifact) use f64_output_pair::mech_compact_allocate_owned_row_product_output;

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-grouped-outputs"))]
mod f64_output_group;

impl Heap<'_> {
    unsafe fn release_loop_payload(
        &mut self,
        owner: *mut Owner,
        bytes: usize,
    ) -> Result<(), u64> {
        // SAFETY: the owner is live, registered here, and has zero references.
        let record = unsafe { &*owner };
        let slot = record.slot;
        let base = NonNull::new(record.data).ok_or(INVALID)?;
        let layout = Layout::from_size_align(bytes, std::mem::align_of::<u64>())
            .map_err(|_| INVALID)?;
        self.remove_slot(slot);
        let boxed_owner = if self.owner_storage().is_some_and(|storage| {
            // SAFETY: this was the registered, zero-reference owner for
            // the slot that just became vacant.
            unsafe { OwnerStorage::retire(storage.as_ptr().cast(), owner) }
        }) {
            None
        } else {
            // SAFETY: a standalone loop payload has a separate boxed
            // owner unless the descriptor was borrowed from OwnerStorage.
            Some(unsafe { Box::from_raw(owner) })
        };
        if !self.registry().scratch.save_loop_payload(base, bytes, boxed_owner) {
            // SAFETY: cache admission failed and did not take this allocation.
            unsafe { dealloc(base.as_ptr(), layout) };
        }
        self.counters.live_payload_bytes -= bytes as u64;
        Ok(())
    }

    #[inline(always)]
    unsafe fn release_layout(
        &mut self,
        owner: *mut Owner,
        bytes: usize,
    ) -> Result<Option<Layout>, u64> {
        // SAFETY: release has validated the current zero-reference owner.
        let alignment = unsafe { (*owner).alignment_and_mapping } & !Owner::MAPPED;
        match Layout::from_size_align(bytes, alignment) {
            Ok(layout) => Ok(Some(layout)),
            Err(_) if alignment == Owner::LOOP_F64 => {
                // SAFETY: the regular release checked the registered owner.
                unsafe { self.release_loop_payload(owner, bytes)? };
                Ok(None)
            }
            Err(_) => {
                #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-grouped-outputs"))]
                if let Some(lane) = f64_output_group::lane(alignment) {
                    // SAFETY: the caller validated a live zero-reference owner.
                    unsafe { f64_output_group::retire(self, owner, lane, bytes) };
                    return Ok(None);
                }
                #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs"))]
                {
                    // SAFETY: the paired release validates its layout tag.
                    unsafe { f64_output_pair::release(self, owner, bytes) }?;
                    Ok(None)
                }
                #[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs")))]
                Err(INVALID)
            }
        }
    }
}

impl Owner {
    #[cfg(feature = "canonical-native-program")]
    pub(crate) const DATA_OFFSET: i32 = std::mem::offset_of!(Self, data) as i32;
}

/// Number of F64 cells in the inline payload of an automatic heap.
pub const INLINE_F64_CELLS: usize = 128;
pub(crate) const INLINE_WIDE_RESULT_BYTES: usize = 4 * 1024;
pub(crate) const INLINE_DENSE_RESULT_BYTES: usize = 8 * 1024;

impl Heap<'_> {
    #[inline(always)]
    fn discard_invocation(&mut self) {
        #[cfg(any(feature = "compact-native-terminal-pair", feature = "compact-native-terminal-group"))]
        if self.discard_complete_outputs() {
            return;
        }
        self.discard_private();
    }
}

mod borrowed_f64_input;
pub use borrowed_f64_input::BorrowedF64Input;

#[cfg(any(feature = "compact-native-terminal-pair", feature = "compact-native-terminal-group"))]
impl Heap<'_> {
    #[inline(always)]
    fn discard_complete_outputs(&mut self) -> bool {
        #[cfg(feature = "compact-native-terminal-pair")]
        if f64_output_pair::discard_complete_inline_pair(self) {
            return true;
        }
        #[cfg(feature = "compact-native-terminal-group")]
        if f64_output_group::discard_complete_group(self) {
            return true;
        }
        false
    }
}
