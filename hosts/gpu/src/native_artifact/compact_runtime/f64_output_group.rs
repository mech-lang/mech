//! Three independently released result views over a single shared allocation.
use super::{ALLOCATION, Heap, INVALID, Owner, OwnerRegistry, f64_output_pair::SecondaryOwners};
use std::{
    alloc::{Layout, alloc, dealloc},
    mem::{align_of, size_of},
    num::NonZeroUsize,
    ptr::{self, NonNull},
    sync::atomic::{AtomicU8, Ordering, fence},
};

const ALIGNMENT: usize = 16;
const TAGS: [usize; 3] = [ALIGNMENT | 5, ALIGNMENT | 6, ALIGNMENT | 7];

#[repr(C, align(16))]
struct OutputGroup {
    owners: [Owner; 3],
    allocated_bytes: usize,
    live: AtomicU8,
}

pub(super) fn lane(tag: usize) -> Option<usize> {
    TAGS.iter().position(|&candidate| candidate == tag)
}

impl OutputGroup {
    fn allocate(heap: &mut Heap<'_>, lengths: [usize; 3]) -> Result<[u64; 6], u64> {
        Self::reserve(heap, lengths, None)
    }

    #[inline(always)]
    fn reserve(
        heap: &mut Heap<'_>, lengths: [usize; 3], inputs: Option<[usize; 3]>,
    ) -> Result<[u64; 6], u64> {
        if heap.workspace().is_some()
            || !heap.first_owner.is_null()
            || !heap.registry.is_none()
            || lengths.contains(&0)
        {
            return Err(INVALID);
        }
        let [Some(left), Some(center), Some(right)] = lengths.map(|length| length.checked_mul(8))
        else {
            return Err(INVALID);
        };
        let bytes = [left, center, right];
        let mut allocated_bytes = size_of::<Self>();
        let mut offsets = [0; 3];
        for (offset, extent) in offsets.iter_mut().zip(bytes) {
            *offset = allocated_bytes
                .checked_next_multiple_of(ALIGNMENT)
                .ok_or(INVALID)?;
            allocated_bytes = offset.checked_add(extent).ok_or(INVALID)?;
        }
        let layout =
            Layout::from_size_align(allocated_bytes, align_of::<Self>()).map_err(|_| INVALID)?;
        #[cfg(feature = "compact-native-inline-group")]
        let inline = inputs.and_then(|inputs| Self::inline_block(heap, inputs, bytes, allocated_bytes));
        #[cfg(not(feature = "compact-native-inline-group"))]
        let inline: Option<NonNull<Self>> = { let _ = inputs; None };
        // SAFETY: the checked layout covers the header and each disjoint extent.
        let block = inline.or_else(|| NonNull::new(unsafe { alloc(layout) }.cast::<Self>()))
            .ok_or(ALLOCATION)?;
        let data = offsets.map(|offset| unsafe { block.cast::<u8>().as_ptr().add(offset) });
        let owners = std::array::from_fn(|slot| Owner {
            references: 0,
            slot,
            data: data[slot],
            capacity: lengths[slot],
            stride: 8,
            alignment_and_mapping: TAGS[slot],
        });
        // SAFETY: the fresh, aligned allocation includes the whole header.
        unsafe {
            block.as_ptr().write(Self {
                owners,
                allocated_bytes: if inline.is_some() { 0 } else { allocated_bytes },
                live: AtomicU8::new(3),
            })
        };
        let first = unsafe { ptr::addr_of_mut!((*block.as_ptr()).owners).cast::<Owner>() };
        let owners = [first, unsafe { first.add(1) }, unsafe { first.add(2) }];
        heap.first_owner = first;
        // SAFETY: lane one and lane two are consecutive, initialized descriptors.
        heap.registry
            .set_inline_slots(unsafe { NonNull::new_unchecked(owners[1]) }, 3);
        for extent in bytes {
            heap.account_allocation(extent, false);
        }
        Ok([
            data[0] as u64,
            owners[0] as u64,
            data[1] as u64,
            owners[1] as u64,
            data[2] as u64,
            owners[2] as u64,
        ])
    }
}

pub(super) unsafe fn retire(heap: &mut Heap<'_>, owner: *mut Owner, lane: usize, bytes: usize) {
    let slot = unsafe { (*owner).slot };
    heap.remove_slot(slot);
    heap.counters.live_payload_bytes -= bytes as u64;
    // SAFETY: the exact retired owner occupies its tag's position in the header.
    let block = unsafe { owner.sub(lane).cast::<OutputGroup>() };
    let allocated_bytes = unsafe { (*block).allocated_bytes };
    unsafe { owner.drop_in_place() };
    #[cfg(feature = "compact-native-inline-group")]
    if allocated_bytes == 0 {
        // The exclusive loan owns this backing. An occupied registry slot
        // keeps it from being reused while any returned view is still live.
        return;
    }
    if unsafe { (*block).live.fetch_sub(1, Ordering::Release) } == 1 {
        fence(Ordering::Acquire);
        let layout = Layout::from_size_align(allocated_bytes, align_of::<OutputGroup>())
            .expect("admitted result group layout");
        unsafe { dealloc(block.cast(), layout) };
    }
}

/// Reserve three private F64 result spans with distinct owner tokens.
///
/// # Safety
/// The heap must be exclusively borrowed for this invocation. If nonnull,
/// the result pointer names six writable words disjoint from live inputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_f64_output_group(
    heap: *mut Heap<'_>,
    left: usize,
    center: usize,
    right: usize,
    result: *mut [u64; 6],
) -> u64 {
    let Some(mut heap) = NonNull::new(heap) else {
        return INVALID;
    };
    let Some(result) = NonNull::new(result) else {
        return INVALID;
    };
    match OutputGroup::allocate(unsafe { heap.as_mut() }, [left, center, right]) {
        Ok(words) => {
            unsafe { result.as_ptr().write(words) };
            0
        }
        Err(status) => status,
    }
}

impl SecondaryOwners {
    const INLINE_SLOTS: usize = 2;
    const INLINE_MASK: usize = (1 << Self::INLINE_SLOTS) - 1;

    pub(super) fn is_none(&self) -> bool {
        self.0.is_none()
    }

    fn occupied(&self) -> usize {
        self.0
            .map_or(0, |pointer| pointer.addr().get() & Self::INLINE_MASK)
    }

    fn boxed(&self) -> Option<NonNull<OwnerRegistry>> {
        self.0
            .filter(|pointer| pointer.addr().get() & Self::INLINE_MASK == 0)
            .map(NonNull::cast)
    }

    fn at_inline_slot(&self, slot: usize) -> Option<*mut Owner> {
        let offset = slot.checked_sub(1)?;
        if offset >= Self::INLINE_SLOTS || self.occupied() & (1 << offset) == 0 {
            return None;
        }
        let tagged = self.0.expect("occupied secondary owner lane");
        let base = tagged
            .map_addr(|address| NonZeroUsize::new(address.get() & !Self::INLINE_MASK).unwrap())
            .cast::<Owner>();
        // SAFETY: The inline tag was installed with live consecutive owners.
        // The shared allocation remains live as long as any lane is occupied.
        Some(unsafe { base.as_ptr().add(offset) })
    }

    pub(super) fn inline_owner(&self) -> Option<*mut Owner> {
        self.at_inline_slot(1)
    }

    pub(super) fn set_inline(&mut self, owner: NonNull<Owner>) {
        self.set_inline_slots(owner, 1);
    }

    pub(super) fn set_inline_slots(&mut self, owner: NonNull<Owner>, occupied: usize) {
        const {
            assert!(align_of::<Owner>() > Self::INLINE_MASK);
            assert!(align_of::<OwnerRegistry>() > Self::INLINE_MASK);
        }
        assert!(occupied != 0 && occupied <= Self::INLINE_MASK);
        debug_assert!(self.is_none());
        self.0 = Some(owner.cast().map_addr(|address| address | occupied));
    }

    fn remove_inline(&mut self, slot: usize) -> bool {
        if self.at_inline_slot(slot).is_none() {
            return false;
        }
        let occupied = self.occupied() & !(1 << (slot - 1));
        self.0 = self.0.filter(|_| occupied != 0).map(|pointer| {
            pointer.map_addr(|address| {
                NonZeroUsize::new((address.get() & !Self::INLINE_MASK) | occupied).unwrap()
            })
        });
        true
    }

    pub(super) fn slots(&self) -> usize {
        let occupied = self.occupied();
        if occupied != 0 {
            return usize::BITS as usize - occupied.leading_zeros() as usize;
        }
        self.as_ref().map_or(0, OwnerRegistry::slots)
    }

    pub(super) fn next_slot(&self) -> usize {
        let occupied = self.occupied();
        if occupied != 0 {
            return occupied.trailing_ones() as usize + 1;
        }
        self.as_ref().map_or(1, OwnerRegistry::next_slot)
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self)
    }

    pub(super) fn owners(&self) -> impl Iterator<Item = *mut Owner> + '_ {
        (1..=Self::INLINE_SLOTS)
            .filter_map(|slot| self.at_inline_slot(slot))
            .chain(self.as_ref().into_iter().flat_map(OwnerRegistry::owners))
    }

    pub(super) fn as_ref(&self) -> Option<&OwnerRegistry> {
        // SAFETY: an untagged pointer is owned by this slot until it is dropped.
        self.boxed().map(|pointer| unsafe { pointer.as_ref() })
    }

    pub(super) fn as_mut(&mut self) -> Option<&mut OwnerRegistry> {
        // SAFETY: the exclusive slot borrow also covers the live registry.
        self.boxed().map(|mut pointer| unsafe { pointer.as_mut() })
    }

    pub(super) fn take_registry(&mut self) -> Option<Box<OwnerRegistry>> {
        let table = self.boxed()?;
        self.0 = None;
        // SAFETY: the tag was checked and this slot has relinquished
        // exclusive ownership of the registry allocation.
        Some(unsafe { Box::from_raw(table.as_ptr()) })
    }

    pub(super) fn get_or_insert_with(
        &mut self,
        create: impl FnOnce() -> Box<OwnerRegistry>,
    ) -> &mut OwnerRegistry {
        if self.boxed().is_none() {
            let mut registry = create();
            for slot in 1..=Self::INLINE_SLOTS {
                if let Some(owner) = self.at_inline_slot(slot) {
                    registry.insert_inline(slot, owner);
                }
            }
            self.0 = NonNull::new(Box::into_raw(registry)).map(NonNull::cast);
        }
        self.as_mut().expect("registered secondary table")
    }
}

impl Drop for SecondaryOwners {
    fn drop(&mut self) {
        drop(self.take_registry());
    }
}

impl Heap<'_> {
    pub(super) fn owner_at(&self, slot: usize) -> Option<*mut Owner> {
        if let Some(registry) = self.workspace() {
            return registry.get(slot);
        }
        match slot {
            0 => Some(self.first_owner),
            1 => self
                .registry
                .inline_owner()
                .or_else(|| self.registry.as_ref()?.get(slot)),
            _ => self
                .registry
                .at_inline_slot(slot)
                .or_else(|| self.registry.as_ref()?.get(slot)),
        }
    }

    pub(super) fn remove_slot(&mut self, slot: usize) {
        if slot == 0 {
            self.first_owner = ptr::null_mut();
        } else if !self.registry.remove_inline(slot) {
            self.registry
                .as_mut()
                .expect("registered secondary slot")
                .remove(slot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_artifact::compact_runtime::{OwnerStorage, mech_compact_release_owner};

    #[test]
    fn group_preserves_disjoint_values_in_every_owner_release_order() {
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let mut storage = OwnerStorage::default();
            let mut heap = Heap::with_owner_storage(&mut storage);
            let [a, oa, r, or, q, oq] = OutputGroup::allocate(&mut heap, [7, 13, 3]).unwrap();
            let views = [(a, oa, 7), (r, or, 13), (q, oq, 3)];
            let mut live = [true; 3];
            for (i, &(data, owner, size)) in views.iter().enumerate() {
                assert_eq!(data % 16, 0);
                assert_eq!(heap.owner_at(i), Some(owner as *mut Owner));
                unsafe {
                    (*(owner as *mut Owner)).references = 1;
                    (data as *mut u64).write_bytes((i + 1) as u8, size);
                };
            }
            assert_eq!(heap.counters.payload_requests, 3);
            assert_eq!(heap.counters.requested_payload_bytes, 184);
            assert_eq!(heap.counters.peak_payload_bytes, 184);
            let mut remaining = 184;
            for i in order {
                assert_eq!(
                    unsafe { mech_compact_release_owner(&mut heap, views[i].1 as *mut Owner) },
                    0
                );
                live[i] = false;
                remaining -= 8 * views[i].2 as u64;
                assert_eq!(heap.counters.live_payload_bytes, remaining);
                for (j, &(data, _, size)) in views.iter().enumerate().filter(|(j, _)| live[*j]) {
                    let current = unsafe { std::slice::from_raw_parts(data as *const u64, size) };
                    assert!(
                        current
                            .iter()
                            .all(|&word| word == u64::from_ne_bytes([(j + 1) as u8; 8]))
                    );
                }
            }
            assert!(heap.first_owner.is_null() && heap.registry.is_none());
        }
    }

    #[test]
    fn fresh_slot_insertion_preserves_a_surviving_group_lane() {
        let mut heap = Heap::new();
        let [_, first, _, second, _, third] = OutputGroup::allocate(&mut heap, [1, 2, 3]).unwrap();
        unsafe { (*(second as *mut Owner)).references = 1 };
        assert_eq!(
            unsafe { mech_compact_release_owner(&mut heap, second as *mut Owner) },
            0
        );
        let replacement = heap.allocate(9, 8, 8, true).unwrap();
        assert_eq!(heap.owner_at(0), Some(first as *mut Owner));
        assert_eq!(heap.owner_at(1), Some(replacement[5] as *mut Owner));
        assert_eq!(heap.owner_at(2), Some(third as *mut Owner));
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }

    #[test]
    fn allocation_refusal_keeps_owners_and_obligations_unchanged() {
        let mut heap = Heap::new();
        assert_eq!(OutputGroup::allocate(&mut heap, [0, 2, 3]), Err(INVALID));
        assert_eq!(
            OutputGroup::allocate(&mut heap, [1, 2, usize::MAX]),
            Err(INVALID)
        );
        assert_eq!(heap.counters.payload_requests, 0);
        let owned = heap.allocate(7, 8, 8, true).unwrap();
        assert_eq!(OutputGroup::allocate(&mut heap, [1, 2, 3]), Err(INVALID));
        assert_eq!(heap.first_owner, owned[5] as *mut Owner);
        assert_eq!(heap.counters.payload_requests, 1);
        heap.discard_private();
    }
}

#[cfg(feature = "compact-native-inline-group")]
impl OutputGroup {
    fn inline_block(
        heap: &Heap<'_>, inputs: [usize; 3], bytes: [usize; 3], size: usize,
    ) -> Option<NonNull<Self>> {
        if size > super::f64_output_pair::INLINE_STORAGE_BYTES {
            return None;
        }
        let storage = heap.owner_storage()?.cast::<super::OwnerStorage>();
        let start = storage.addr().get();
        let end = start.checked_add(size_of::<super::OwnerStorage>())?;
        let disjoint = inputs.into_iter().zip(bytes).all(|(data, extent)| {
            data.checked_add(extent).is_some_and(|limit| limit <= start || end <= data)
        });
        if !disjoint {
            return None;
        }
        // SAFETY: reserve checked that all owner slots are vacant. The live
        // loan covers this aligned, uninitialized span and all of its header.
        Some(unsafe {
            NonNull::new_unchecked(ptr::addr_of_mut!((*storage.as_ptr()).inline_pair).cast::<Self>())
        })
    }
}

/// Reserve three staged F64 results and return the first owner record.
/// The next two records belong to the same reservation. A null result leaves
/// the original source state available for replay.
/// # Safety
/// The heap is exclusive. Each input address denotes its full initialized
/// F64 span. The caller initializes the output spans before publication.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_inline_f64_output_group(
    heap: *mut Heap<'_>, left: usize, center: usize, right: usize,
    left_input: usize, center_input: usize, right_input: usize,
) -> *mut Owner {
    let Some(heap) = (unsafe { heap.as_mut() }) else {
        return ptr::null_mut();
    };
    OutputGroup::reserve(heap, [left, center, right], Some([left_input, center_input, right_input]))
        .map_or(ptr::null_mut(), |words| words[1] as *mut Owner)
}

#[cfg(all(test, feature = "compact-native-inline-group"))]
mod inline_tests {
    use super::*;
    use crate::native_artifact::compact_runtime::{OwnerStorage, mech_compact_release_owner};

    #[test]
    fn inline_group_survives_all_release_orders_and_reuses_the_loan() {
        let inputs = [[0u64; 7], [1; 7], [2; 7]];
        let pointers = inputs.each_ref().map(|input| input.as_ptr() as usize);
        let mut storage = OwnerStorage::default();
        let payload = ptr::addr_of_mut!(storage.inline_pair).cast::<Owner>();
        let mut heap = Heap::with_owner_storage(&mut storage);
        for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let first = unsafe {
                mech_compact_allocate_inline_f64_output_group(
                    &mut heap, 7, 7, 7, pointers[0], pointers[1], pointers[2],
                )
            };
            assert_eq!(first, payload);
            let owners: [*mut Owner; 3] = std::array::from_fn(|i| unsafe { first.add(i) });
            for (i, &owner) in owners.iter().enumerate() {
                assert_eq!(heap.owner_at(i), Some(owner));
                unsafe {
                    (*owner).references = 1;
                    (*owner).data.write_bytes(i as u8 + 1, 7 * 8);
                }
            }
            assert_eq!(heap.counters.live_payload_bytes, 168);
            let mut live = [true; 3];
            for (n, i) in order.into_iter().enumerate() {
                assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owners[i]) }, 0);
                live[i] = false;
                assert_eq!(heap.counters.live_payload_bytes, ((2 - n) * 56) as u64);
                if n != 2 {
                    assert_eq!(OutputGroup::reserve(&mut heap, [7; 3], Some(pointers)), Err(INVALID));
                }
                for (i, &owner) in owners.iter().enumerate().filter(|(i, _)| live[*i]) {
                    let data = unsafe { std::slice::from_raw_parts((*owner).data, 7 * 8) };
                    assert!(data.iter().all(|&byte| byte == i as u8 + 1));
                }
            }
            assert!(heap.first_owner.is_null() && heap.registry.is_none());
        }
    }

    #[test]
    fn overlap_and_insufficient_capacity_use_the_regular_group() {
        let mut storage = OwnerStorage::default();
        let payload = ptr::addr_of_mut!(storage.inline_pair).cast::<Owner>();
        let borrowed = payload.cast::<u64>();
        let other = [0u64; 1536];
        let other = other.as_ptr() as usize;
        let mut heap = Heap::with_owner_storage(&mut storage);
        unsafe { borrowed.write(0x7ff8_0000_0000_0123) };
        for (lengths, inputs) in [
            ([1; 3], [borrowed as usize, other, other]),
            ([1536; 3], [other; 3]),
        ] {
            let view = OutputGroup::reserve(&mut heap, lengths, Some(inputs)).unwrap();
            assert_ne!(view[1], payload as u64);
            assert_eq!(unsafe { borrowed.read() }, 0x7ff8_0000_0000_0123);
            heap.discard_private();
            assert_eq!(heap.counters.live_payload_bytes, 0);
        }
    }
}

/// Each live slot must still belong to the same three-result reservation.
/// The invocation owner consumes every result before closing the heap.
#[cfg(feature = "compact-native-terminal-group")]
#[inline(always)]
pub(super) fn discard_complete_group(heap: &mut Heap<'_>) -> bool {
    let (Some(first), Some(tagged)) = (NonNull::new(heap.first_owner), heap.registry.0) else {
        return false;
    };
    let second = first.as_ptr().wrapping_add(1);
    if tagged.addr().get() != (second.addr() | SecondaryOwners::INLINE_MASK) {
        return false;
    }
    let group = first.cast::<OutputGroup>();
    // SAFETY: only a complete group allocation installs both inline slots.
    // Their base is the second record of the group whose first slot we hold.
    let record = unsafe { group.as_ref() };
    let bytes = record.owners.iter().enumerate().try_fold(0usize, |total, (slot, owner)| {
        if owner.alignment_and_mapping != TAGS[slot] || owner.slot != slot || owner.references != 1 {
            return None;
        }
        total.checked_add(owner.capacity.checked_mul(owner.stride)?)
    });
    if bytes.map(|n| n as u64) != Some(heap.counters.live_payload_bytes) {
        return false;
    }
    let allocated = record.allocated_bytes;
    let layout = if allocated == 0 {
        None
    } else {
        let Ok(layout) = Layout::from_size_align(allocated, align_of::<OutputGroup>()) else {
            return false;
        };
        Some(layout)
    };
    heap.first_owner = ptr::null_mut();
    heap.registry.0 = None;
    heap.counters.live_payload_bytes = 0;
    // SAFETY: all three records were removed together. If the group has a
    // physical allocation, the last three claims release its original layout.
    unsafe {
        group.as_ptr().drop_in_place();
        if let Some(layout) = layout {
            dealloc(group.cast().as_ptr(), layout);
        }
    }
    true
}

#[cfg(all(test, feature = "compact-native-terminal-group"))]
mod terminal_group_tests {
    use super::*;
    use crate::native_artifact::compact_runtime::{OwnerStorage, mech_compact_release_owner};

    #[test]
    fn closes_both_inline_and_allocated_groups() {
        let data = [[0u64; 12]; 3];
        let inputs = data.each_ref().map(|array| array.as_ptr() as usize);
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        for borrowed in [Some(inputs), None, Some(inputs)] {
            let words = OutputGroup::reserve(&mut heap, [5, 12, 7], borrowed).unwrap();
            let first = words[1] as *mut OutputGroup;
            assert_eq!(unsafe { (*first).allocated_bytes == 0 }, borrowed.is_some());
            for slot in [1, 3, 5] {
                unsafe { (*(words[slot] as *mut Owner)).references = 1 };
            }
            assert_eq!(heap.counters.live_payload_bytes, 192);
            assert!(discard_complete_group(&mut heap));
            assert_eq!(heap.counters.live_payload_bytes, 0);
            assert!(heap.first_owner.is_null() && heap.registry.is_none());
        }
    }

    #[test]
    fn a_surviving_group_lane_can_be_released_independently() {
        let mut heap = Heap::new();
        let words = OutputGroup::allocate(&mut heap, [5, 12, 7]).unwrap();
        for slot in [1, 3, 5] {
            unsafe { (*(words[slot] as *mut Owner)).references = 1 };
        }
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, words[3] as *mut Owner) }, 0);
        assert!(!discard_complete_group(&mut heap));
        assert_eq!(heap.counters.live_payload_bytes, 96);
        heap.discard_invocation();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}
