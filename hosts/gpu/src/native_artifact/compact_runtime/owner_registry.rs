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
