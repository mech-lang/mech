//! Fixed size classes for reusable numeric allocations within an invocation.
use super::Owner;
use std::{
    alloc::{Layout, alloc, dealloc},
    mem::{align_of, size_of},
    ptr::NonNull,
};

const CLASSES: [(usize, u8); 5] = [(128, 8), (256, 4), (1536, 6), (2560, 4), (4096, 4)];
// The last class has its own lazy backing so a short invocation keeps the
// original scratch reservation.
const MEDIUM_CLASS: usize = CLASSES.len() - 1;
const HEADER: usize = size_of::<Owner>();
const LOOP_PAYLOAD_SLOTS: usize = 8;
const MAX_LOOP_PAYLOAD: usize = 64 * 1024;
const LOOP_PAYLOAD_BUDGET: usize = 2 * MAX_LOOP_PAYLOAD;
const LOOP_ALIGNMENT: usize = align_of::<u64>();
const STARTS: [usize; CLASSES.len() + 1] = {
    let mut bases = [0; CLASSES.len() + 1];
    let mut at = 0;
    while at < CLASSES.len() {
        let (bytes, slots) = CLASSES[at];
        bases[at + 1] = bases[at] + bytes * slots as usize;
        at += 1;
    }
    bases
};
const SMALL_BYTES: usize = STARTS[MEDIUM_CLASS];
const BANK_BYTES: [usize; 2] = [SMALL_BYTES, STARTS[CLASSES.len()] - SMALL_BYTES];

// Holds ownership only while a payload is between two registered owners.
struct LoopPayload {
    base: NonNull<u8>,
    bytes: usize,
    owner: Option<Box<Owner>>,
}

impl Drop for LoopPayload {
    fn drop(&mut self) {
        let layout = Layout::from_size_align(self.bytes, LOOP_ALIGNMENT).unwrap();
        // SAFETY: a cached payload keeps its original layout and has no live view.
        unsafe { dealloc(self.base.as_ptr(), layout) };
    }
}

#[derive(Default)]
pub(super) struct SmallScratch {
    storage: [Option<NonNull<u8>>; BANK_BYTES.len()],
    occupied: [u8; CLASSES.len()],
    loop_payloads: [Option<LoopPayload>; LOOP_PAYLOAD_SLOTS],
    loop_bytes: usize,
}

impl SmallScratch {
    fn layout(bank: usize) -> Layout {
        Layout::from_size_align(BANK_BYTES[bank], align_of::<Owner>()).unwrap()
    }

    pub(super) fn acquire(
        &mut self,
        requested: Layout,
        prefer_reuse: bool,
    ) -> Option<NonNull<Owner>> {
        if requested.align() > align_of::<Owner>() {
            return None;
        }
        let class = size_class(requested.size())?;
        let (stride, slots) = CLASSES[class];
        let available = (u8::MAX >> (u8::BITS - u32::from(slots))) & !self.occupied[class];
        if available == 0 {
            return None;
        }
        let bank = usize::from(class == MEDIUM_CLASS);
        let storage = match self.storage[bank] {
            Some(storage) => storage,
            None if class == MEDIUM_CLASS && !prefer_reuse => return None,
            None => {
                // SAFETY: the fixed layout is nonempty. Every slot remains
                // inside the exclusively owned invocation backing.
                let storage = NonNull::new(unsafe { alloc(Self::layout(bank)) })?;
                self.storage[bank] = Some(storage);
                storage
            }
        };
        let slot = available.trailing_zeros() as usize;
        self.occupied[class] |= 1 << slot;
        let offset = STARTS[class] - bank * SMALL_BYTES + slot * stride;
        // SAFETY: the selected slot covers the whole header and payload, is
        // naturally aligned, and is now owned by this allocation only.
        Some(unsafe { storage.add(offset) }.cast())
    }

    pub(super) fn permits_loop_payload(bytes: usize) -> bool {
        (1..=MAX_LOOP_PAYLOAD).contains(&bytes)
    }

    pub(super) fn take_loop_payload(
        &mut self,
        bytes: usize,
    ) -> Option<(NonNull<u8>, Option<Box<Owner>>)> {
        let slot = self
            .loop_payloads
            .iter_mut()
            .find(|slot| slot.as_ref().is_some_and(|payload| payload.bytes == bytes))?;
        let mut payload = slot.take().expect("matching payload");
        self.loop_bytes -= bytes;
        let base = payload.base;
        let owner = payload.owner.take();
        // The allocation now belongs to the next registered owner.
        std::mem::forget(payload);
        Some((base, owner))
    }

    // If the bounded cache has no room, the caller retains the payload.
    pub(super) fn save_loop_payload(
        &mut self,
        base: NonNull<u8>,
        bytes: usize,
        owner: Option<Box<Owner>>,
    ) -> bool {
        debug_assert!(Self::permits_loop_payload(bytes));
        if bytes > LOOP_PAYLOAD_BUDGET - self.loop_bytes {
            return false;
        }
        let Some(slot) = self.loop_payloads.iter_mut().find(|slot| slot.is_none()) else {
            return false;
        };
        *slot = Some(LoopPayload { base, bytes, owner });
        self.loop_bytes += bytes;
        true
    }

    pub(super) fn contains(&self, owner: *mut Owner) -> bool {
        self.storage.iter().zip(BANK_BYTES).any(|(storage, bytes)| {
            storage
                .is_some_and(|storage| owner.addr().wrapping_sub(storage.as_ptr().addr()) < bytes)
        })
    }

    /// The heap checked the registered owner and its exact layout.
    pub(super) fn release(&mut self, owner: *mut Owner, payload_bytes: usize) {
        let class = size_class(payload_bytes).expect("known scratch payload layout");
        let bank = usize::from(class == MEDIUM_CLASS);
        let storage = self.storage[bank].expect("live scratch has backing");
        let stride = CLASSES[class].0;
        let base = STARTS[class] - bank * SMALL_BYTES;
        let offset = owner.addr() - storage.as_ptr().addr() - base;
        let slot = offset / stride;
        let mask = 1 << slot;
        debug_assert_eq!(offset % stride, 0);
        debug_assert_ne!(self.occupied[class] & mask, 0);
        self.occupied[class] &= !mask;
    }
}

fn size_class(payload: usize) -> Option<usize> {
    let size = HEADER.checked_add(payload)?;
    CLASSES.iter().position(|&(stride, _)| size <= stride)
}

#[cfg(feature = "canonical-native-program")]
pub(crate) fn loop_payload_exceeds_scratch(bytes: usize) -> bool {
    size_class(bytes).is_none() && SmallScratch::permits_loop_payload(bytes)
}

#[cfg(feature = "canonical-native-program")]
pub(crate) fn reusable_payload_size(bytes: usize) -> bool {
    size_class(bytes) == Some(MEDIUM_CLASS)
}

impl Drop for SmallScratch {
    fn drop(&mut self) {
        debug_assert_eq!(self.occupied, [0; CLASSES.len()]);
        for (bank, storage) in self.storage.into_iter().enumerate() {
            if let Some(storage) = storage {
                // SAFETY: the heap retired each owner before this field dropped.
                unsafe { dealloc(storage.as_ptr(), Self::layout(bank)) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_slots_are_disjoint_and_return_only_after_release() {
        let mut scratch = SmallScratch::default();
        let mut occupied = Vec::new();
        for (class, (bytes, number)) in CLASSES.into_iter().enumerate() {
            let payload = bytes - HEADER;
            let layout = Layout::from_size_align(payload, align_of::<Owner>()).unwrap();
            if class == MEDIUM_CLASS {
                assert!(scratch.acquire(layout, false).is_none());
            }
            for _ in 0..number {
                let owner = scratch.acquire(layout, true).unwrap();
                assert!(scratch.contains(owner.as_ptr()));
                let at = owner.as_ptr().addr();
                assert!(
                    occupied
                        .iter()
                        .all(|&(other, _, size)| at + bytes <= other || other + size <= at)
                );
                occupied.push((at, payload, bytes));
            }
            assert!(scratch.acquire(layout, true).is_none());
        }
        for (address, payload, _) in occupied {
            let loan = std::ptr::without_provenance_mut::<Owner>(address);
            scratch.release(loan, payload);
            let layout = Layout::from_size_align(payload, align_of::<Owner>()).unwrap();
            let replacement = scratch.acquire(layout, false).unwrap();
            scratch.release(replacement.as_ptr(), payload);
        }
    }
}
