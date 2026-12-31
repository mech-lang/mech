//! The first owner remains in Heap; secondary slots are allocated on demand.
use super::{Owner, fixed_transform::FixedTransforms, small_scratch::SmallScratch};
use std::ptr;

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

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs"))]
pub(super) use super::f64_output_pair::SecondaryOwners;
#[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-paired-outputs")))]
pub(super) type SecondaryOwners = Option<Box<OwnerRegistry>>;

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
