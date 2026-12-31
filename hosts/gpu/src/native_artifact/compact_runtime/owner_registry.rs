//! The first owner remains in Heap; secondary slots are allocated on demand.
use super::{Owner, fixed_transform::FixedTransforms, small_scratch::SmallScratch};
use std::{
    num::NonZeroUsize,
    ptr::{self, NonNull},
};

const INLINE: usize = 24;
const INLINE_MASK: u32 = (1 << INLINE) - 1;
#[cfg(feature = "canonical-native-program-runtime")]
pub(super) const BOUNDED_OWNERS: usize = 1 + INLINE;

#[derive(Default)]
pub(super) struct OwnerRegistry {
    inline: [*mut Owner; INLINE],
    live: u32,
    // Set only by checked byte-output invocations. Numeric temporaries cannot
    // become caller-owned Vecs in this mode.
    #[cfg(feature = "canonical-native-program-runtime")]
    pub(super) private_numeric_scratch: bool,
    overflow: Vec<*mut Owner>,
    free: Vec<usize>,
    pub(super) scratch: SmallScratch,
    #[cfg(target_os = "macos")]
    pub(super) large_scratch: super::zero_pages::LargeScratch,
    pub(super) fixed_transforms: Option<Box<FixedTransforms>>,
    #[cfg(feature = "canonical-native-program-runtime")]
    pub(super) bounded: Option<super::bounded::Bounded>,
}

impl OwnerRegistry {
    pub(super) fn is_bounded(&self) -> bool {
        #[cfg(feature = "canonical-native-program-runtime")]
        {
            self.bounded.is_some()
        }
        #[cfg(not(feature = "canonical-native-program-runtime"))]
        {
            false
        }
    }

    pub(super) fn get(&self, slot: usize) -> Option<*mut Owner> {
        let index = slot - 1;
        if index < INLINE {
            Some(self.inline[index])
        } else {
            self.overflow.get(index - INLINE).copied()
        }
    }

    pub(super) fn next_inline_slot(&self) -> Option<usize> {
        let available = INLINE_MASK & !self.live;
        (available != 0).then(|| available.trailing_zeros() as usize + 1)
    }

    pub(super) fn next_slot(&self) -> usize {
        self.next_inline_slot().unwrap_or_else(|| {
            INLINE + 1 + self.free.last().copied().unwrap_or(self.overflow.len())
        })
    }

    pub(super) fn insert_inline(&mut self, slot: usize, owner: *mut Owner) {
        let index = slot - 1;
        debug_assert!(index < INLINE && self.inline[index].is_null());
        self.inline[index] = owner;
        self.live |= 1 << index;
    }

    pub(super) fn insert(&mut self, owner: *mut Owner) -> usize {
        let slot = self.next_slot();
        let index = slot - 1;
        if index < INLINE {
            self.insert_inline(slot, owner);
        } else if let Some(vacant) = self.free.pop() {
            self.overflow[vacant] = owner;
        } else {
            self.overflow.push(owner);
        }
        slot
    }

    pub(super) fn remove(&mut self, slot: usize) {
        let index = slot - 1;
        if index < INLINE {
            self.inline[index] = ptr::null_mut();
            self.live &= !(1 << index);
        } else {
            let index = index - INLINE;
            self.overflow[index] = ptr::null_mut();
            self.free.push(index);
        }
    }

    pub(super) fn slots(&self) -> usize {
        // Bound the cleanup walk by the last occupied inline slot. The
        // live mask is maintained by insert/remove, independently of the
        // public counters. Overflow always retains its full address range.
        if self.overflow.is_empty() {
            (u32::BITS - self.live.leading_zeros()) as usize
        } else {
            INLINE + self.overflow.len()
        }
    }

    pub(super) fn owners(&self) -> impl Iterator<Item = *mut Owner> + '_ {
        self.inline.iter().chain(&self.overflow).copied()
    }
}

/// One actual native owner descriptor and its registry metadata. Each nonempty
/// request uses a fresh slot for the duration of the invocation.
pub struct WorkspaceSlot {
    record: std::mem::MaybeUninit<Owner>,
    live: bool,
}

impl Default for WorkspaceSlot {
    fn default() -> Self {
        Self {
            record: std::mem::MaybeUninit::uninit(),
            live: false,
        }
    }
}

pub(super) struct WorkspaceRegistry {
    data: std::ptr::NonNull<u8>,
    capacity: usize,
    slots: std::ptr::NonNull<WorkspaceSlot>,
    slot_count: usize,
    used: usize,
    issued: usize,
    live: usize,
}

impl WorkspaceRegistry {
    pub(super) fn new(
        words: &mut [std::mem::MaybeUninit<u64>],
        bytes: usize,
        slots: &mut [WorkspaceSlot],
    ) -> Self {
        Self {
            data: std::ptr::NonNull::from(words).cast(),
            capacity: bytes,
            slot_count: slots.len(),
            slots: std::ptr::NonNull::from(slots).cast(),
            used: 0,
            issued: 0,
            live: 0,
        }
    }

    pub(super) fn allocate(
        &mut self,
        layout: std::alloc::Layout,
        capacity: usize,
        stride: usize,
        zeroed: bool,
    ) -> Result<super::View, u64> {
        if self.issued == self.slot_count {
            return Err(super::ALLOCATION);
        }
        let address = self
            .data
            .addr()
            .get()
            .checked_add(self.used)
            .ok_or(super::ALLOCATION)?;
        let pad = address.wrapping_neg() & (layout.align() - 1);
        let start = self.used.checked_add(pad).ok_or(super::ALLOCATION)?;
        let end = start.checked_add(layout.size()).ok_or(super::ALLOCATION)?;
        if end > self.capacity {
            return Err(super::ALLOCATION);
        }
        // SAFETY: Workspace holds the exclusive caller storage loan for this
        // registry. Checked extents and alignment prove that the fresh payload
        // and record are valid and disjoint from every earlier allocation.
        let (data, owner) = unsafe {
            let data = self.data.as_ptr().add(start);
            let slot = self.slots.as_ptr().add(self.issued);
            if zeroed {
                data.write_bytes(0, layout.size());
            }
            let owner = ptr::addr_of_mut!((*slot).record).cast::<Owner>();
            owner.write(Owner {
                references: 0,
                slot: self.issued,
                data,
                capacity,
                stride,
                alignment_and_mapping: layout.align(),
            });
            ptr::addr_of_mut!((*slot).live).write(true);
            (data, owner)
        };
        self.used = end;
        self.issued += 1;
        self.live += 1;
        Ok([data as u64, 0, capacity as u64, 1, 0, owner as u64])
    }

    pub(super) fn get(&self, index: usize) -> Option<*mut Owner> {
        if index >= self.issued {
            return None;
        }
        // SAFETY: Only issued slots are examined. The initialized live flag
        // is disjoint from the Owner's reference count and other fields.
        unsafe {
            let slot = self.slots.as_ptr().add(index);
            (*slot)
                .live
                .then(|| ptr::addr_of_mut!((*slot).record).cast::<Owner>())
        }
    }

    pub(super) fn retire(&mut self, index: usize) {
        // SAFETY: The caller checked get(index) against the exact live token.
        // Owner is plain metadata. Its payload and record belong to the caller.
        unsafe {
            let slot = self.slots.as_ptr().add(index);
            ptr::addr_of_mut!((*slot).live).write(false);
        }
        self.live -= 1;
    }

    pub(super) fn issued(&self) -> usize {
        self.issued
    }

    pub(super) fn reset(&mut self) -> Result<(), u64> {
        if self.live != 0 {
            return Err(super::INVALID);
        }
        self.issued = 0;
        self.used = 0;
        Ok(())
    }
}

/// Secondary slots borrow consecutive descriptors in a shared result or
/// own one boxed registry. Promotion keeps occupied slot numbers unchanged.
#[derive(Default)]
#[repr(transparent)]
pub(super) struct SecondaryOwners(pub(super) Option<NonNull<()>>);

impl From<Box<OwnerRegistry>> for SecondaryOwners {
    fn from(registry: Box<OwnerRegistry>) -> Self {
        Self(NonNull::new(Box::into_raw(registry)).map(NonNull::cast))
    }
}

impl SecondaryOwners {
    const INLINE_SLOTS: usize = if cfg!(any(
        feature = "canonical-native-runtime",
        feature = "compact-native-grouped-outputs"
    )) {
        2
    } else if cfg!(feature = "compact-native-paired-outputs") {
        1
    } else {
        0
    };
    pub(super) const INLINE_MASK: usize = (1 << Self::INLINE_SLOTS) - 1;

    #[cfg(any(test, feature = "canonical-native-runtime", feature = "compact-native-paired-outputs"))]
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

    pub(super) fn at_inline_slot(&self, slot: usize) -> Option<*mut Owner> {
        let offset = slot.checked_sub(1)?;
        if self.occupied().checked_shr(u32::try_from(offset).ok()?)? & 1 == 0 {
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

    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs"))]
    pub(super) fn set_inline(&mut self, owner: NonNull<Owner>) {
        self.set_inline_slots(owner, 1);
    }

    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs"))]
    pub(super) fn set_inline_slots(&mut self, owner: NonNull<Owner>, occupied: usize) {
        const {
            assert!(align_of::<Owner>() > Self::INLINE_MASK);
            assert!(align_of::<OwnerRegistry>() > Self::INLINE_MASK);
        }
        assert!(occupied != 0 && occupied <= Self::INLINE_MASK);
        debug_assert!(self.is_none());
        self.0 = Some(owner.cast().map_addr(|address| address | occupied));
    }

    pub(super) fn remove_inline(&mut self, slot: usize) -> bool {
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

    pub(super) fn ensure_registry(&mut self) -> &mut OwnerRegistry {
        if self.boxed().is_none() {
            let mut registry = Box::<OwnerRegistry>::default();
            for slot in 1..=Self::INLINE_SLOTS {
                if let Some(owner) = self.at_inline_slot(slot) {
                    registry.insert_inline(slot, owner);
                }
            }
            *self = registry.into();
        }
        self.as_mut().expect("registered secondary table")
    }
}

impl Drop for SecondaryOwners {
    fn drop(&mut self) {
        drop(self.take_registry());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_span_tracks_sparse_holes_and_recycled_overflow() {
        let mut registry = OwnerRegistry::default();
        // These tokens only exercise the registry. No owner is dereferenced.
        let token = ptr::dangling_mut::<Owner>();
        assert_eq!(registry.slots(), 0);
        for high in 1..=INLINE {
            registry.insert_inline(high, token);
            assert_eq!(registry.slots(), high);
            assert_eq!(registry.get(high), Some(token));
            registry.remove(high);
            assert_eq!(registry.slots(), 0);
        }
        for i in 1..=INLINE + 2 {
            assert_eq!(registry.insert(token), i);
        }
        for i in 2..=INLINE + 1 {
            registry.remove(i);
        }
        assert_eq!(registry.slots(), INLINE + 2);
        assert_eq!(registry.get(1), Some(token));
        assert_eq!(registry.get(INLINE + 2), Some(token));
        assert_eq!(registry.get(INLINE + 1), Some(ptr::null_mut()));
        for i in 2..=INLINE + 1 {
            assert_eq!(registry.insert(token), i);
        }
        assert_eq!(registry.slots(), INLINE + 2);
        for i in 1..=registry.slots() {
            assert_eq!(registry.get(i), Some(token));
            registry.remove(i);
        }
        assert!(registry.owners().all(|owner| owner.is_null()));
    }
}
