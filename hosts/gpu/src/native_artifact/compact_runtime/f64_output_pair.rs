//! An allocation shared by two independently registered terminal F64 results.
use super::{ALLOCATION, Heap, INVALID, Owner, View};
use std::{
    alloc::{Layout, alloc, dealloc},
    mem::{align_of, size_of},
    ptr,
    ptr::NonNull,
    sync::atomic::{AtomicU8, Ordering, fence},
};

const ALIGNMENT: usize = 16;
const FIRST: usize = ALIGNMENT | 1;
const SECOND: usize = ALIGNMENT | 2;

/// A secondary slot can borrow the second descriptor in an output pair.
/// Additional owners expand into the ordinary registry without moving it.
/// An untagged pointer owns a boxed registry. Slot one remains slot one
/// through both representations.
#[derive(Default)]
#[repr(transparent)]
pub(super) struct SecondaryOwners(pub(super) Option<NonNull<()>>);
#[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-grouped-outputs")))]
impl SecondaryOwners {
    const INLINE: usize = 1;

    pub(super) fn is_none(&self) -> bool {
        self.0.is_none()
    }

    fn boxed(&self) -> Option<NonNull<OwnerRegistry>> {
        self.0
            .filter(|pointer| pointer.addr().get() & Self::INLINE == 0)
            .map(NonNull::cast)
    }

    pub(super) fn inline_owner(&self) -> Option<*mut Owner> {
        let tagged = self.0.filter(|pointer| pointer.addr().get() & Self::INLINE != 0)?;
        Some(
            tagged
                .map_addr(|address| NonZeroUsize::new(address.get() & !Self::INLINE).unwrap())
                .cast::<Owner>()
                .as_ptr(),
        )
    }

    fn set_inline(&mut self, owner: NonNull<Owner>) {
        const { assert!(align_of::<Owner>() > 1 && align_of::<OwnerRegistry>() > 1) };
        debug_assert!(self.is_none());
        self.0 = Some(owner.cast().map_addr(|address| address | Self::INLINE));
    }

    pub(super) fn remove_inline(&mut self) -> bool {
        if self.inline_owner().is_none() {
            return false;
        }
        self.0 = None;
        true
    }

    pub(super) fn slots(&self) -> usize {
        if self.inline_owner().is_some() {
            return 1;
        }
        self.as_ref().map_or(0, OwnerRegistry::slots)
    }

    pub(super) fn next_slot(&self) -> usize {
        if self.inline_owner().is_some() {
            return 2;
        }
        self.as_ref().map_or(1, OwnerRegistry::next_slot)
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &Self> {
        std::iter::once(self)
    }

    pub(super) fn owners(&self) -> impl Iterator<Item = *mut Owner> + '_ {
        self.inline_owner().into_iter()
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

    pub(super) fn get_or_insert_with(
        &mut self,
        create: impl FnOnce() -> Box<OwnerRegistry>,
    ) -> &mut OwnerRegistry {
        if self.boxed().is_none() {
            let mut registry = create();
            if let Some(owner) = self.inline_owner() {
                assert_eq!(registry.insert(owner), 1);
            }
            self.0 = NonNull::new(Box::into_raw(registry)).map(NonNull::cast);
        }
        self.as_mut().expect("registered secondary table")
    }
}
#[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-grouped-outputs")))]
impl Drop for SecondaryOwners {
    fn drop(&mut self) {
        if let Some(table) = self.boxed() {
            // SAFETY: this is the unique owner of an untagged boxed registry.
            unsafe { drop(Box::from_raw(table.as_ptr())) };
        }
    }
}
#[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-grouped-outputs")))]
impl Heap<'_> {
    pub(super) fn owner_at(&self, slot: usize) -> Option<*mut Owner> {
        if let Some(registry) = self.workspace() {
            return registry.get(slot);
        }
        match slot {
            0 => Some(self.first_owner),
            1 => self.registry.inline_owner().or_else(|| self.registry.as_ref()?.get(slot)),
            _ => self.registry.as_ref()?.get(slot),
        }
    }

    pub(super) fn remove_slot(&mut self, slot: usize) {
        if slot == 0 {
            self.first_owner = ptr::null_mut();
        } else if slot != 1 || !self.registry.remove_inline() {
            self.registry.as_mut().expect("registered secondary slot").remove(slot);
        }
    }
}

#[repr(C, align(16))]
pub(super) struct OutputPair {
    owners: [Owner; 2],
    allocated_bytes: usize,
    live: AtomicU8,
}

impl OutputPair {
    fn allocate(heap: &mut Heap<'_>, lengths: [usize; 2]) -> Result<[View; 2], u64> {
        if heap.workspace().is_some() || lengths.contains(&0) {
            return Err(INVALID);
        }
        let bytes = lengths.map(|cells| cells.checked_mul(8));
        let [Some(first_bytes), Some(second_bytes)] = bytes else {
            return Err(INVALID);
        };
        let bytes = [first_bytes, second_bytes];
        let second_start = first_bytes
            .checked_next_multiple_of(ALIGNMENT)
            .ok_or(INVALID)?;
        let allocated_bytes = size_of::<Self>()
            .checked_add(second_start)
            .and_then(|sum| sum.checked_add(second_bytes))
            .ok_or(INVALID)?;
        let layout =
            Layout::from_size_align(allocated_bytes, align_of::<Self>()).map_err(|_| INVALID)?;
        // SAFETY: The nonempty layout covers both descriptors and their two
        // disjoint F64 payloads. Each payload is aligned by construction.
        let block = unsafe { alloc(layout) }.cast::<Self>();
        if block.is_null() {
            return Err(ALLOCATION);
        }
        let first = unsafe { block.add(1).cast::<u8>() };
        let data = [first, unsafe { first.add(second_start) }];
        let owners = [0, 1].map(|i| Owner {
            references: 0,
            slot: 0,
            data: data[i],
            capacity: lengths[i],
            stride: 8,
            alignment_and_mapping: [FIRST, SECOND][i],
        });
        unsafe {
            block.write(Self {
                owners,
                allocated_bytes,
                live: AtomicU8::new(2),
            })
        };

        let first = unsafe { ptr::addr_of_mut!((*block).owners).cast::<Owner>() };
        let second = unsafe { first.add(1) };
        // A fresh heap can track both disjoint descriptors without a separate
        // registry allocation. A populated heap uses ordinary registration.
        if heap.first_owner.is_null() && heap.registry.is_none() {
            heap.first_owner = first;
            unsafe {
                (*second).slot = 1;
                heap.registry.set_inline(NonNull::new_unchecked(second));
            }
        } else {
            unsafe {
                heap.register(first);
                heap.register(second);
            }
        }
        let records = [first, second];
        Ok([0, 1].map(|i| {
            heap.account_allocation(bytes[i], false);
            let len = lengths[i] as u64;
            [data[i] as u64, len, len, len, 1, records[i] as u64]
        }))
    }

    /// The caller validated the current registry token and removed its slot.
    unsafe fn retire(owner: *mut Owner, side: usize) {
        // Each record belongs to this exact header and either token retains
        // the allocation until its independent claim is released.
        let block = unsafe { owner.sub(side).cast::<Self>() };
        let allocated_bytes = unsafe { (*block).allocated_bytes };
        unsafe { owner.drop_in_place() };
        if unsafe { (*block).live.fetch_sub(1, Ordering::Release) } == 1 {
            fence(Ordering::Acquire);
            let layout = Layout::from_size_align(allocated_bytes, align_of::<Self>())
                .expect("admitted pair backing layout");
            unsafe { dealloc(block.cast(), layout) };
        }
    }
}

/// Handle a registered owner whose tag identifies a shared allocation.
#[cold]
#[inline(never)]
pub(super) unsafe fn release(
    heap: &mut Heap<'_>,
    owner: *mut Owner,
    bytes: usize,
) -> Result<(), u64> {
    // SAFETY: the caller validated this current registered, unreferenced owner.
    let record = unsafe { &*owner };
    let side = match record.alignment_and_mapping {
        FIRST => 0,
        SECOND => 1,
        _ => return Err(INVALID),
    };
    heap.remove_slot(record.slot);
    heap.counters.live_payload_bytes -= bytes as u64;
    // SAFETY: the tag identifies this exact descriptor's side of the header.
    unsafe { OutputPair::retire(owner, side) };
    Ok(())
}

/// Bind two positive F64 column results to one private backing. The first and
/// second results still each own a registrable descriptor and complete span.
///
/// # Safety
///
/// The context is the caller's current exclusive heap. `backing` names four
/// writable words disjoint from the context and every retained input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_f64_output_pair(
    context: *mut Heap<'_>,
    first: usize,
    second: usize,
    backing: *mut [u64; 4],
) -> u64 {
    if context.is_null() || backing.is_null() {
        return INVALID;
    }
    match OutputPair::allocate(unsafe { &mut *context }, [first, second]) {
        Ok([a, b]) => {
            unsafe { backing.write([a[0], a[5], b[0], b[5]]) };
            0
        }
        Err(status) => status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_artifact::compact_runtime::{
        OwnerStorage, mech_compact_exclusive_f64, mech_compact_release_owner,
    };

    #[test]
    fn paired_results_retain_independent_views_across_release_and_reuse() {
        let mut storage = OwnerStorage::default();
        for [released, remaining] in [[0, 1], [1, 0]] {
            let mut heap = Heap::with_owner_storage(&mut storage);
            let views = OutputPair::allocate(&mut heap, [3, 7]).unwrap();
            for (index, view) in views.iter().enumerate() {
                let count = view[1] as usize;
                let owner = view[5] as *mut Owner;
                assert_eq!(view[0] % 16, 0);
                assert_eq!(unsafe { (*owner).data } as u64, view[0]);
                unsafe { (*owner).references = 1 };
                assert_eq!(
                    unsafe {
                        mech_compact_exclusive_f64(&heap, owner, view[0] as *const u8, count)
                    },
                    1
                );
                assert_eq!(heap.writable(*view, true, count, 8, 16), Ok(*view));
                for at in 0..count {
                    unsafe {
                        (view[0] as *mut u64)
                            .add(at)
                            .write((100 * index + at) as u64)
                    };
                }
            }
            assert!(heap.registry.as_ref().is_none());
            assert_eq!(heap.registry.inline_owner(), Some(views[1][5] as *mut Owner));
            assert_eq!(heap.counters.payload_requests, 2);
            assert_eq!(heap.counters.live_payload_bytes, 80);
            let owner = views[released][5] as *mut Owner;
            assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owner) }, 0);
            let replacement = heap.allocate(4, 8, 8, true).unwrap();
            assert_eq!(
                heap.counters.live_payload_bytes,
                views[remaining][1] * 8 + 32
            );
            let values = unsafe {
                std::slice::from_raw_parts(
                    views[remaining][0] as *const u64,
                    views[remaining][1] as usize,
                )
            };
            assert!(
                values
                    .iter()
                    .copied()
                    .eq((0..values.len()).map(|at| (100 * remaining + at) as u64))
            );
            heap.discard_private();
            assert_eq!(heap.counters.live_payload_bytes, 0);
            assert_ne!(replacement[0], 0);
        }
    }

    #[test]
    fn registering_another_owner_preserves_the_inline_token() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let [_, view] = OutputPair::allocate(&mut heap, [3, 7]).unwrap();
        let second = view[5] as *mut Owner;
        let additional = heap.allocate(4, 8, 8, true).unwrap();
        let additional = additional[5] as *mut Owner;
        assert_eq!(heap.owner_at(1), Some(second));
        assert_eq!(heap.owner_at(2), Some(additional));
        assert!(heap.registry.inline_owner().is_none());
        assert_eq!(heap.counters.live_payload_bytes, 112);
        unsafe { heap.release(second).unwrap() };
        assert_eq!(heap.counters.live_payload_bytes, 56);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }

    #[test]
    fn adopting_a_pair_transfers_both_slots() {
        let mut worker = Heap::new();
        let views = OutputPair::allocate(&mut worker, [3, 7]).unwrap();
        let mut parent = Heap::new();
        parent.adopt(&mut worker);
        drop(worker);
        for view in views {
            let owner = view[5] as *mut Owner;
            assert_eq!(parent.owner_at(unsafe { (*owner).slot }), Some(owner));
            unsafe { parent.release(owner).unwrap() };
        }
        assert_eq!(parent.counters.live_payload_bytes, 0);
    }

    #[test]
    fn rejected_binding_leaves_heap_and_results_unmodified() {
        let mut heap = Heap::new();
        let mut packet = [11; 4];
        let rejected = unsafe {
            mech_compact_allocate_f64_output_pair(
                &mut heap,
                isize::MAX as usize / 8,
                1,
                &mut packet,
            )
        };
        assert_ne!(rejected, 0);
        assert_eq!(packet, [11; 4]);
        assert_eq!(heap.counters.payload_requests, 0);
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}

#[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-grouped-outputs")))]
use {super::OwnerRegistry, std::num::NonZeroUsize};
