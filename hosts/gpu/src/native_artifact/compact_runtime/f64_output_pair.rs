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

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
const INLINE_BYTES: usize = super::INLINE_F64_CELLS * size_of::<f64>();

/// An uninitialized, stable reservation in the ordinary owner storage.
#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
#[repr(C, align(16))]
pub(super) struct InlineStorage(std::mem::MaybeUninit<[u8; INLINE_STORAGE_BYTES]>);

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
impl InlineStorage {
    pub(super) const fn new() -> Self {
        Self(std::mem::MaybeUninit::uninit())
    }
}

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
    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
    fn inline_block(heap: &mut Heap<'_>, bytes: usize) -> Option<*mut Self> {
        if bytes > INLINE_BYTES || !heap.first_owner.is_null() || !heap.registry.is_none() {
            return None;
        }
        let storage = heap.owner_storage()?.cast::<super::OwnerStorage>();
        // SAFETY: the exclusive loan covers the entire storage object. A fresh
        // registry has no live view into its aligned inline reservation.
        Some(unsafe { ptr::addr_of_mut!((*storage.as_ptr()).inline_pair).cast::<Self>() })
    }

    #[inline(always)]
    fn allocate(heap: &mut Heap<'_>, lengths: [usize; 2]) -> Result<[View; 2], u64> {
        Self::allocate_with_inline(heap, lengths, false, 0)
    }

    #[inline(always)]
    fn allocate_with_inline(
        heap: &mut Heap<'_>,
        lengths: [usize; 2],
        _prefer_inline: bool,
        references: u64,
    ) -> Result<[View; 2], u64> {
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
        #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
        let inline = _prefer_inline
            .then(|| Self::inline_block(heap, allocated_bytes))
            .flatten();
        #[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair")))]
        let inline: Option<*mut Self> = None;
        // SAFETY: Each backing covers both descriptors and the two disjoint,
        // aligned payload spans established above.
        let block = inline.unwrap_or_else(|| unsafe { alloc(layout) }.cast::<Self>());
        if block.is_null() {
            return Err(ALLOCATION);
        }
        let first = unsafe { block.add(1).cast::<u8>() };
        let data = [first, unsafe { first.add(second_start) }];
        let owners = [0, 1].map(|i| Owner {
            references,
            slot: 0,
            data: data[i],
            capacity: lengths[i],
            stride: 8,
            alignment_and_mapping: [FIRST, SECOND][i],
        });
        unsafe {
            block.write(Self {
                owners,
                allocated_bytes: if inline.is_some() { 0 } else { allocated_bytes },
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
        // The registry alone governs reuse of inline storage. It has no
        // independently allocated backing to retire.
        #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
        if allocated_bytes == 0 {
            return;
        }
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
    #[cfg(all(
        target_arch = "aarch64", target_os = "macos",
        any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
    ))]
    if record.alignment_and_mapping == INLINE_SINGLE_TAG {
        heap.remove_slot(record.slot);
        heap.counters.live_payload_bytes -= bytes as u64;
        // SAFETY: this descriptor and its payload are part of OwnerStorage.
        unsafe { owner.drop_in_place() };
        return Ok(());
    }
    let side = match record.alignment_and_mapping {
        FIRST => 0,
        SECOND => 1,
        #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
        tag if tag == INLINE_TAGS[0] => 0,
        #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
        tag if tag == INLINE_TAGS[1] => 1,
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

/// Allocate a terminal pair, using the current heap's automatic owner
/// storage when both result spans fit and the registry is empty and unexpanded.
///
/// # Safety
/// The context is the current exclusive heap. The four output words are
/// writable and disjoint from the heap and its retained inputs.
#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_inline_f64_output_pair(
    context: *mut Heap<'_>,
    first: usize,
    second: usize,
    backing: *mut [u64; 4],
) -> u64 {
    if context.is_null() || backing.is_null() {
        return INVALID;
    }
    match OutputPair::allocate_with_inline(unsafe { &mut *context }, [first, second], true, 0) {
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

    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
    #[test]
    fn inline_backing_stays_live_until_both_registered_views_retire() {
        for released in [0, 1] {
            let mut storage = OwnerStorage::default();
            let inline = ptr::addr_of_mut!(storage.inline_pair).addr();
            let mut heap = Heap::with_owner_storage(&mut storage);
            let initial = OutputPair::allocate_with_inline(&mut heap, [3, 5], true, 0).unwrap();
            assert_eq!(initial[0][5] as usize, inline);
            heap.discard_private();

            let pair = OutputPair::allocate_with_inline(&mut heap, [3, 5], true, 0).unwrap();
            assert_eq!(pair[0][5] as usize, inline);
            assert_eq!(heap.counters.live_payload_bytes, 64);
            for (i, view) in pair.iter().enumerate() {
                assert_eq!(view[0] as usize % ALIGNMENT, 0);
                unsafe {
                    (view[0] as *mut u64).write(100 + i as u64);
                    (*(view[5] as *mut Owner)).references = 1;
                }
            }

            let mut moved = heap;
            let first = pair[released][5] as *mut Owner;
            let remaining = pair[1 - released];
            assert_eq!(unsafe { mech_compact_release_owner(&mut moved, first) }, 0);
            let other = OutputPair::allocate_with_inline(&mut moved, [3, 5], true, 0).unwrap();
            assert_ne!(other[0][5] as usize, inline);
            assert_eq!(unsafe { (remaining[0] as *const u64).read() }, 100 + (1 - released) as u64);
            moved.discard_private();
            assert_eq!(moved.counters.live_payload_bytes, 0);

            let wide = OutputPair::allocate_with_inline(&mut moved, [128, 1], true, 0).unwrap();
            assert_ne!(wide[0][5] as usize, inline);
            moved.discard_private();

            drop(moved);
            let mut fresh = Heap::with_owner_storage(&mut storage);
            let retry = OutputPair::allocate_with_inline(&mut fresh, [3, 5], true, 0).unwrap();
            assert_eq!(retry[0][5] as usize, inline);
            fresh.discard_private();
            assert_eq!(fresh.counters.live_payload_bytes, 0);
        }
    }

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
        parent.adopt(&mut worker).expect("worker transfers both owned results");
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

    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
    #[test]
    fn contiguous_pair_preserves_independent_release_and_layout() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        for (lengths, order, expand) in [
            ([3usize, 5usize], [0, 1], false),
            ([40, 40], [1, 0], false),
            ([5, 8], [1, 0], true),
            ([128, 5], [0, 1], false),
        ] {
            let requested_before = heap.counters.payload_requests;
            let pair = unsafe {
                mech_compact_allocate_owned_inline_f64_output_pair(
                    &mut heap, lengths[0], lengths[1],
                )
            };
            assert!(!pair.is_null());
            let owners = [pair, unsafe { pair.add(1) }];
            let first = unsafe { pair.cast::<u8>().add(size_of::<OutputPair>()) };
            let second = unsafe { first.add((lengths[0] * 8).next_multiple_of(ALIGNMENT)) };
            for (index, owner) in owners.into_iter().enumerate() {
                let record = unsafe { &*owner };
                assert_eq!(record.data, [first, second][index]);
                assert_eq!(record.capacity, lengths[index]);
                assert_eq!(record.references, 1);
                if lengths[0] < 128 {
                    assert_eq!(record.alignment_and_mapping, INLINE_TAGS[index]);
                }
                assert_eq!(unsafe { super::super::mech_compact_free(&mut heap, owner) }, INVALID);
                unsafe { record.data.write(index as u8 + 7) };
            }
            let extra = expand.then(|| heap.allocate(8, 8, 8, false).unwrap());
            let bytes = (lengths.iter().sum::<usize>() * 8) as u64;
            let extra_bytes = if expand { 64 } else { 0 };
            assert_eq!(heap.counters.live_payload_bytes, bytes + extra_bytes);
            assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owners[order[0]]) }, 0);
            assert_eq!(unsafe { (*owners[order[1]]).data.read() }, order[1] as u8 + 7);
            assert_eq!(heap.counters.live_payload_bytes, (lengths[order[1]] * 8) as u64 + extra_bytes);
            assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owners[order[1]]) }, 0);
            if let Some(extra) = extra {
                assert_eq!(unsafe { heap.release(extra[5] as *mut Owner) }, Ok(()));
            }
            assert_eq!(heap.counters.payload_requests, requested_before + 2 + u64::from(expand));
            assert_eq!(heap.counters.live_payload_bytes, 0);
        }
        let before = heap.counters.payload_requests;
        for [first, second] in [[0, 4], [4, 0], [usize::MAX, 4]] {
            assert!(unsafe { mech_compact_allocate_owned_inline_f64_output_pair(&mut heap, first, second) }.is_null());
        }
        assert_eq!(heap.counters.payload_requests, before);
    }

    #[cfg(all(
        target_arch = "aarch64", target_os = "macos",
        any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
    ))]
    #[test]
    fn single_terminal_result_keeps_live_output_and_reuses_retired_space() {
        let mut storage = OwnerStorage::default();
        let inline = ptr::addr_of_mut!(storage.inline_pair).cast::<u8>();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let reserve = |heap: &mut Heap<'_>, length| {
            let result = unsafe { mech_compact_allocate_owned_inline_f64_output(heap, length) };
            assert_ne!(result.data, 0);
            result.owner_or_status as *mut Owner
        };
        let first = reserve(&mut heap, 42);
        assert!(!first.is_null());
        assert_eq!(unsafe { (*first).data }, inline);
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, first) }, 0);
        assert_eq!(heap.counters.live_payload_bytes, 0);

        let reused = reserve(&mut heap, INLINE_BYTES / 8);
        assert!(!reused.is_null());
        assert_eq!(unsafe { (*reused).data }, inline);
        unsafe { inline.cast::<u64>().write(37) };
        let next = reserve(&mut heap, 46);
        assert!(!next.is_null());
        assert_ne!(unsafe { (*next).data }, inline);
        assert_eq!(unsafe { inline.cast::<u64>().read() }, 37);
        assert_eq!(heap.counters.live_payload_bytes, INLINE_BYTES as u64 + 8 * 46);
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, next) }, 0);
        assert_eq!(heap.counters.live_payload_bytes, INLINE_BYTES as u64);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
        assert_eq!(heap.counters.payload_requests, 3);
        assert!(reserve(&mut heap, 0).is_null());
        let rejected = unsafe { mech_compact_allocate_owned_inline_f64_output(&mut heap, usize::MAX) };
        assert_eq!(rejected.data, 0);
        assert_eq!(heap.counters.payload_requests, 3);
    }

    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
    #[test]
    fn terminal_pair_starts_with_one_reference_per_result() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        for [first, second] in [[3, 5], [128, 5]] {
            let owners = unsafe {
                mech_compact_allocate_owned_inline_f64_output_pair(&mut heap, first, second)
            };
            assert!(!owners.is_null());
            let sibling = unsafe { owners.add(1) };
            assert_eq!(unsafe { [(*owners).references, (*sibling).references] }, [1, 1]);
            assert_eq!(heap.counters.live_payload_bytes, (first + second) as u64 * 8);
            let data = unsafe { (*sibling).data.cast::<u64>() };
            unsafe { data.write(41) };
            assert_eq!(unsafe { mech_compact_release_owner(&mut heap, owners) }, 0);
            assert_eq!(unsafe { data.read() }, 41);
            assert_eq!(heap.counters.live_payload_bytes, second as u64 * 8);
            assert_eq!(unsafe { mech_compact_release_owner(&mut heap, sibling) }, 0);
            assert_eq!(heap.counters.live_payload_bytes, 0);
        }
        let refused = unsafe {
            mech_compact_allocate_owned_inline_f64_output_pair(&mut heap, 0, 5)
        };
        assert!(refused.is_null());
        assert_eq!(heap.counters.payload_requests, 4);
    }
}

#[cfg(not(any(feature = "canonical-native-runtime", feature = "compact-native-grouped-outputs")))]
use {super::OwnerRegistry, std::num::NonZeroUsize};

/// Reserve one fully overwritten final F64 result with its sole reference.
/// An automatic heap can use its exclusive inline payload when it is empty.
/// Caller-funded requests replay against their original source allocation order.
///
/// # Safety
/// `context` is the current exclusive heap. The caller fully initializes the
/// returned owner's payload before publishing the final view.
#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_owned_inline_f64_output(
    context: *mut Heap<'_>,
    length: usize,
) -> super::BackingResult {
    // SAFETY: the native entry supplies its current exclusive heap.
    let Some(heap) = (unsafe { context.as_mut() }) else {
        return Err(INVALID).into();
    };
    if heap.workspace().is_some() {
        return Err(INVALID).into();
    }
    const CELL_BYTES: usize = size_of::<f64>();
    if length == 0 {
        return Ok([align_of::<f64>() as u64, 0, 0, 1, 0, 0]).into();
    }
    if length <= INLINE_BYTES / CELL_BYTES {
        let bytes = length * CELL_BYTES;
        if let Some(payload) = OutputPair::inline_block(heap, bytes) {
            let owner = heap.owner_storage().expect("inline backing has owner storage");
            return unsafe { initialize_inline_single(heap, owner, payload.cast(), length) };
        }
    }
    allocate_owned_single(heap, length)
}

#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
))]
#[cold]
#[inline(never)]
fn allocate_owned_single(heap: &mut Heap<'_>, length: usize) -> super::BackingResult {
    let allocation = heap.allocate(length, size_of::<f64>(), align_of::<f64>(), false);
    if let Ok(view) = &allocation {
        let owner = view[5] as *mut Owner;
        // SAFETY: a positive successful allocation has a fresh registered owner.
        unsafe { (*owner).references = 1 };
    }
    allocation.into()
}

#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
))]
const INLINE_SINGLE_TAG: usize = ALIGNMENT | 8;

/// Reserve both final writable spans and their sole published references.
/// The returned pointer is the first of two contiguous owner records.
/// A null result leaves the original operation available for source-order replay.
///
/// # Safety
/// The context is the current exclusive heap. On success the native body
/// initializes both spans completely before publishing either view.
#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_owned_inline_f64_output_pair(
    context: *mut Heap<'_>,
    first: usize,
    second: usize,
) -> *mut Owner {
    // SAFETY: the caller supplies the current exclusive heap when nonnull.
    let Some(heap) = (unsafe { context.as_mut() }) else {
        return ptr::null_mut();
    };
    let lengths = [first, second];
    OutputPair::allocate_fresh_inline(heap, lengths)
        .unwrap_or_else(|| allocate_owned_pair_slow(heap, first, second))
}

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
#[cold]
#[inline(never)]
extern "C" fn allocate_owned_pair_slow(heap: &mut Heap<'_>, first: usize, second: usize) -> *mut Owner {
    match OutputPair::allocate_with_inline(heap, [first, second], false, 1) {
        Ok([first, _]) => first[5] as *mut Owner,
        Err(_) => ptr::null_mut(),
    }
}

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
const INLINE_TAGS: [usize; 2] = [ALIGNMENT | 3, ALIGNMENT | 4];

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
impl OutputPair {
    /// Write the two independently owned records into the checked inline span.
    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
    #[inline(always)]
    unsafe fn initialize_inline(
        block: *mut Self,
        lengths: [usize; 2],
        second_start: usize,
    ) -> [*mut Owner; 2] {
        let first = unsafe { block.add(1).cast::<u8>() };
        let data = [first, unsafe { first.add(second_start) }];
        let owners = [0, 1].map(|i| Owner {
            references: 1,
            slot: i,
            data: data[i],
            capacity: lengths[i],
            stride: size_of::<f64>(),
            alignment_and_mapping: INLINE_TAGS[i],
        });
        // SAFETY: this backing contains the two records and both disjoint spans.
        unsafe {
            block.write(Self { owners, allocated_bytes: 0, live: AtomicU8::new(2) })
        };
        let first = unsafe { ptr::addr_of_mut!((*block).owners).cast::<Owner>() };
        [first, unsafe { first.add(1) }]
    }

    #[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
    #[inline(always)]
    fn allocate_fresh_inline(heap: &mut Heap<'_>, lengths: [usize; 2]) -> Option<*mut Owner> {
        const CELL_BYTES: usize = size_of::<f64>();
        const MAX_CELLS: usize = (INLINE_BYTES - size_of::<OutputPair>()) / CELL_BYTES;
        let [first, second] = lengths;
        // Bound both operands before aligning or scaling the extents.
        if !(1..=MAX_CELLS).contains(&first) || !(1..=MAX_CELLS).contains(&second) {
            return None;
        }
        let first_bytes = first * CELL_BYTES;
        let second_bytes = second * CELL_BYTES;
        let second_start = (first_bytes + ALIGNMENT - 1) & !(ALIGNMENT - 1);
        let bytes = size_of::<Self>() + second_start + second_bytes;
        let block = Self::inline_block(heap, bytes)?;
        // SAFETY: the empty registry has exclusive use of the entire aligned
        // backing. The checked total includes both descriptors and payloads.
        let [first, second] = unsafe { Self::initialize_inline(block, lengths, second_start) };
        heap.first_owner = first;
        heap.registry.set_inline(unsafe { NonNull::new_unchecked(second) });
        // Both successful reservations add positive bytes to the same
        // running total, so the second total also covers the first peak.
        let combined = (first_bytes + second_bytes) as u64;
        heap.counters.payload_requests += 2;
        heap.counters.requested_payload_bytes += combined;
        heap.counters.live_payload_bytes += combined;
        heap.counters.peak_payload_bytes =
            heap.counters.peak_payload_bytes.max(heap.counters.live_payload_bytes);
        Some(first)
    }
}

/// Retire an inline pair owner directly while its current slot is unexpanded.
/// The caller supplies a live owner pointer. A miss leaves the record intact.
#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
#[inline(always)]
pub(super) unsafe fn release_inline(heap: &mut Heap<'_>, owner: NonNull<Owner>) -> bool {
    // SAFETY: the runtime release entry receives a live owner pointer.
    let record = unsafe { owner.as_ref() };
    if record.references != 0 {
        return false;
    }
    match (record.alignment_and_mapping, record.slot) {
        #[cfg(all(
            target_arch = "aarch64", target_os = "macos",
            any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
        ))]
        (INLINE_SINGLE_TAG, 0) if heap.first_owner == owner.as_ptr() => {
            heap.first_owner = ptr::null_mut();
        }
        (tag, 0) if tag == INLINE_TAGS[0] && heap.first_owner == owner.as_ptr() => {
            heap.first_owner = ptr::null_mut();
        }
        (tag, 1) if tag == INLINE_TAGS[1]
            && heap.registry.0 == Some(owner.cast().map_addr(|address| address | 1)) =>
        {
            heap.registry.0 = None;
        }
        _ => return false,
    }
    // Inline results retain the original, unrounded F64 payload capacity.
    heap.counters.live_payload_bytes -= record.capacity as u64 * size_of::<f64>() as u64;
    unsafe { owner.as_ptr().drop_in_place() };
    true
}

/// Copy a borrowed fixed F64 view into inline backing when the reservation fits.
/// The returned owner has no references until the ordinary source write commits.
/// # Safety
/// The heap is exclusive, and the view and any recorded owner belong to this
/// invocation. The consume flag requires last-use proof for an owned input.
#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_writable_inline_f64(
    context: *mut Heap<'_>,
    data: u64,
    length: usize,
    capacity: usize,
    owner: u64,
    consume: u64,
) -> super::BackingResult {
    let Some(heap) = (unsafe { context.as_mut() }) else {
        return Err(INVALID).into();
    };
    let source = [data, length as u64, capacity as u64, 0, 0, owner];
    if owner == 0 && length <= capacity
        && (1..=super::INLINE_F64_CELLS).contains(&capacity)
        && let Some(result) = copy_borrowed_inline(heap, data as usize, length, capacity)
    {
        return result;
    }
    heap.writable(source, consume != 0, capacity, size_of::<f64>(), align_of::<f64>()).into()
}

#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
))]
#[inline(always)]
fn copy_borrowed_inline(
    heap: &mut Heap<'_>,
    source: usize,
    length: usize,
    capacity: usize,
) -> Option<super::BackingResult> {
    let payload = OutputPair::inline_block(heap, capacity * size_of::<f64>())?;
    let copied = length * size_of::<f64>();
    if copied != 0 {
        // Decline before either the owner record or the inline payload could
        // overwrite an input address supplied by the caller.
        let storage = heap.owner_storage()?.addr().get();
        let storage_end = storage.checked_add(size_of::<super::OwnerStorage>())?;
        let source_end = source.checked_add(copied)?;
        if !(source_end <= storage || source >= storage_end) {
            return None;
        }
    }
    // SAFETY: this exclusive heap's checked inline reservation is still empty.
    let result = unsafe { mech_compact_allocate_owned_inline_f64_output(heap, capacity) };
    if result.data == 0 {
        return None;
    }
    let owner = NonNull::new(result.owner_or_status as *mut Owner)?;
    debug_assert_eq!(result.data, payload as u64);
    if copied != 0 {
        // SAFETY: the source prefix is initialized and was checked disjoint
        // from this reservation. Its capacity is at least the copied length.
        unsafe { ptr::copy_nonoverlapping(source as *const u8, result.data as *mut u8, copied) };
    }
    // SAFETY: this backing hasn't been published. The cell write establishes
    // the source reference at its normal commit point.
    unsafe { (*owner.as_ptr()).references = 0 };
    heap.counters.initialized_bytes_copied += copied as u64;
    Some(result)
}

#[cfg(all(
    test,
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
))]
mod inline_writable_tests {
    use super::*;
    use crate::native_artifact::compact_runtime::OwnerStorage;

    #[test]
    fn checked_inline_result_leaves_overlapping_input_intact() {
        let mut storage = OwnerStorage::default();
        let inline = ptr::addr_of_mut!(storage.inline_pair).cast::<u64>();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let seed = [0x8000_0000_0000_0000u64, 0x7ff8_0000_0000_004e];
        let input = [seed.as_ptr() as u64, seed.len() as u64];

        let result = unsafe {
            mech_compact_allocate_checked_inline_f64_output(&mut heap, 2, input.as_ptr(), 1)
        };
        assert_eq!(result.data, inline as u64);
        let owner = result.owner_or_status as *mut Owner;
        assert_eq!(unsafe { (*owner).references }, 1);
        unsafe { inline.cast::<[u64; 2]>().write(seed) };
        assert_eq!(unsafe { super::super::mech_compact_release_owner(&mut heap, owner) }, 0);

        let overlapping = [inline as u64, seed.len() as u64];
        let result = unsafe {
            mech_compact_allocate_checked_inline_f64_output(&mut heap, 2, overlapping.as_ptr(), 1)
        };
        assert_ne!(result.data, 0);
        assert_ne!(result.data, inline as u64);
        unsafe { (result.data as *mut [u64; 2]).write([0, 0]) };
        assert_eq!(unsafe { inline.cast::<[u64; 2]>().read() }, seed);
        assert_eq!(
            unsafe { super::super::mech_compact_release_owner(&mut heap, result.owner_or_status as *mut Owner) },
            0,
        );
        assert_eq!(heap.counters.initialized_bytes_copied, 0);
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }

    #[test]
    fn inline_f64_copy_preserves_the_borrow_and_original_release_contract() {
        let mut storage = OwnerStorage::default();
        let inline = ptr::addr_of_mut!(storage.inline_pair).cast::<u64>();
        let values = [1u64, 0x8000_0000_0000_0000, 0x7ff8_0000_0000_004e];
        let mut heap = Heap::with_owner_storage(&mut storage);
        let copied = unsafe {
            mech_compact_writable_inline_f64(&mut heap, values.as_ptr() as u64, 3, 5, 0, 1)
        };
        assert_eq!(copied.data, inline as u64);
        assert_eq!(unsafe { std::slice::from_raw_parts(inline, 3) }, values);
        let owner = copied.owner_or_status as *mut Owner;
        assert_eq!(unsafe { (*owner).references }, 0);
        assert_eq!(heap.counters.initialized_bytes_copied, 24);
        assert_eq!(heap.counters.live_payload_bytes, 40);
        assert_eq!(unsafe { heap.release(owner) }, Ok(()));
        assert_eq!(heap.counters.live_payload_bytes, 0);

        // A borrow that intersects storage falls back and retains every word.
        let copied = unsafe {
            mech_compact_writable_inline_f64(&mut heap, inline as u64, 3, 3, 0, 0)
        };
        assert_ne!(copied.data, inline as u64);
        assert_eq!(unsafe { std::slice::from_raw_parts(copied.data as *const u64, 3) }, values);
        assert_eq!(unsafe { std::slice::from_raw_parts(inline, 3) }, values);
        assert_eq!(heap.counters.initialized_bytes_copied, 48);
        assert_eq!(unsafe { heap.release(copied.owner_or_status as *mut Owner) }, Ok(()));
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }
}

#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
pub(super) const INLINE_STORAGE_BYTES: usize = if cfg!(feature = "compact-native-inline-group") {
    32 * 1024
} else if cfg!(feature = "compact-native-inline-dense-output") {
    super::INLINE_DENSE_RESULT_BYTES
} else if cfg!(feature = "compact-native-inline-wide") {
    super::INLINE_WIDE_RESULT_BYTES
} else {
    INLINE_BYTES
};

#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
))]
#[inline(always)]
unsafe fn initialize_inline_single(
    heap: &mut Heap<'_>, owner: NonNull<Owner>, data: *mut u8, length: usize,
) -> super::BackingResult {
    // SAFETY: the caller checked the vacant record and the disjoint aligned
    // payload range under the heap's exclusive owner-storage loan.
    unsafe {
        owner.as_ptr().write(Owner {
            references: 1,
            slot: 0,
            data,
            capacity: length,
            stride: size_of::<f64>(),
            alignment_and_mapping: INLINE_SINGLE_TAG,
        });
    }
    heap.first_owner = owner.as_ptr();
    heap.account_allocation(length * size_of::<f64>(), false);
    super::BackingResult { data: data as u64, owner_or_status: owner.as_ptr() as u64 }
}

/// Reserve the terminal result in the automatic heap's aligned owner storage.
/// The ordinary owned allocation still serves bounded and occupied heaps.
/// # Safety
/// The caller owns this heap exclusively and fully initializes the payload
/// before publishing it. Each set bit identifies the data word of a readable
/// matrix view whose length is the following word. The packet is aligned,
/// readable through all recorded fields, and disjoint from the heap loan.
#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-wide")
))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_owned_row_product_output(
    context: *mut Heap<'_>, length: usize, input: *const u64, matrix_fields: u64,
) -> super::BackingResult {
    let Some(heap) = (unsafe { context.as_mut() }) else {
        return Err(INVALID).into();
    };
    if length == 0 {
        return Ok([align_of::<f64>() as u64, 0, 0, 1, 0, 0]).into();
    }
    if length <= INLINE_STORAGE_BYTES / size_of::<f64>()
        && heap.first_owner.is_null()
        && heap.registry.is_none()
        && let Some(owner) = heap.owner_storage()
    {
        let start = owner.addr().get();
        let end = start.checked_add(size_of::<super::OwnerStorage>());
        if let Some(end) = end
            && unsafe { disjoint_product_inputs(input, matrix_fields, start, end) }
        {
            let storage = owner.cast::<super::OwnerStorage>();
            // SAFETY: the live loan covers all of the uninitialized reservation.
            let data = unsafe { ptr::addr_of_mut!((*storage.as_ptr()).inline_pair).cast::<u8>() };
            return unsafe { initialize_inline_single(heap, owner, data, length) };
        }
    }
    allocate_owned_single(heap, length)
}

/// Reserve a dense result using the artifact's larger inline owner storage.
/// # Safety
/// The same input loan, initialization and publication rules as
/// [mech_compact_allocate_owned_row_product_output] apply.
#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-dense-output")
))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_owned_dense_product_output(
    context: *mut Heap<'_>, length: usize, input: *const u64, matrix_fields: u64,
) -> super::BackingResult {
    // SAFETY: the caller provides the exclusive heap and validated packet.
    unsafe { mech_compact_allocate_owned_row_product_output(context, length, input, matrix_fields) }
}

/// Reserve a fully overwritten result using the ordinary inline capacity.
///
/// # Safety
/// The caller owns the heap exclusively and proves a positive cell count.
/// The packet contains readable data/length pairs at the supplied field bits
/// and is disjoint from the heap loan. The result stays private until filled.
#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-single")
))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_checked_inline_f64_output(
    context: *mut Heap<'_>,
    length: usize,
    input: *const u64,
    matrix_fields: u64,
) -> super::BackingResult {
    let Some(heap) = (unsafe { context.as_mut() }) else {
        return Err(INVALID).into();
    };
    if length == 0 || heap.workspace().is_some() {
        return Err(INVALID).into();
    }
    if let Some(data) = length
        .checked_mul(size_of::<f64>())
        .and_then(|bytes| OutputPair::inline_block(heap, bytes))
    {
        let owner = heap.owner_storage().expect("inline backing has owner storage");
        let start = owner.addr().get();
        if let Some(end) = start.checked_add(size_of::<super::OwnerStorage>())
            && unsafe { disjoint_product_inputs(input, matrix_fields, start, end) }
        {
            // SAFETY: the guarded reservation is vacant and disjoint from all input spans.
            return unsafe { initialize_inline_single(heap, owner, data.cast(), length) };
        }
    }
    allocate_owned_single(heap, length)
}

/// Reserve a positive, fully overwritten result for an exact borrowed product.
/// The packet has already been admitted by the compact entry.
///
/// # Safety
/// The context is exclusive and disjoint from the initialized input spans.
/// The caller proves a positive cell count and fills the whole result before
/// publication. A miss keeps the ordinary heap allocation and refusal behavior.
#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-wide")
))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mech_compact_allocate_exact_borrowed_product_output(
    context: *mut Heap<'_>, length: usize,
) -> super::BackingResult {
    let Some(heap) = (unsafe { context.as_mut() }) else {
        return Err(INVALID).into();
    };
    debug_assert!(length > 0);
    if length <= INLINE_STORAGE_BYTES / size_of::<f64>()
        && heap.first_owner.is_null()
        && heap.registry.is_none()
        && let Some(owner) = heap.owner_storage()
    {
        let storage = owner.cast::<super::OwnerStorage>();
        // SAFETY: the entire inline reservation is disjoint under the
        // borrowed-input contract and remains private until publication.
        let data = unsafe { ptr::addr_of_mut!((*storage.as_ptr()).inline_pair).cast::<u8>() };
        return unsafe { initialize_inline_single(heap, owner, data, length) };
    }
    allocate_owned_single(heap, length)
}

/// The set bits come from the compiler's current packet layout.
/// Each reached span is checked independently against the owner loan.
#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(
        feature = "canonical-native-runtime",
        feature = "compact-native-inline-wide",
        feature = "compact-native-inline-single"
    )
))]
unsafe fn disjoint_product_inputs(
    input: *const u64, mut fields: u64, start: usize, end: usize,
) -> bool {
    while fields != 0 {
        let at = fields.trailing_zeros() as usize;
        fields &= fields - 1;
        // SAFETY: the compiler supplied the data and length word positions.
        let (data, length) = unsafe { (*input.add(at) as usize, *input.add(at + 1) as usize) };
        if length == 0 {
            continue;
        }
        let Some(limit) = length.checked_mul(size_of::<f64>()).and_then(|bytes| data.checked_add(bytes)) else {
            return false;
        };
        if data < end && start < limit {
            return false;
        }
    }
    true
}

#[cfg(all(test, target_arch = "aarch64", target_os = "macos", feature = "compact-native-inline-wide"))]
mod inline_wide_tests {
    use super::*;
    use crate::native_artifact::compact_runtime::{OwnerStorage, mech_compact_release_owner};

    #[test]
    fn wide_result_uses_a_vacant_disjoint_loan_and_releases_normally() {
        let mut storage = OwnerStorage::default();
        let payload = ptr::addr_of_mut!(storage.inline_pair).cast::<u64>();
        let capacity = INLINE_STORAGE_BYTES / size_of::<f64>();
        let borrowed = [0x8000_0000_0000_0000u64, 0x7ff8_0000_0000_0019];
        let input = [borrowed.as_ptr() as u64, borrowed.len() as u64];
        let mut heap = Heap::with_owner_storage(&mut storage);
        let result = unsafe { mech_compact_allocate_owned_row_product_output(&mut heap, capacity, input.as_ptr(), 1) };
        assert_eq!(result.data, payload as u64);
        assert_eq!(heap.counters.live_payload_bytes, INLINE_STORAGE_BYTES as u64);
        let first = result.owner_or_status as *mut Owner;
        let occupied = unsafe { mech_compact_allocate_owned_row_product_output(&mut heap, 3, input.as_ptr(), 1) };
        assert_ne!(occupied.data, result.data);
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, occupied.owner_or_status as *mut Owner) }, 0);
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, first) }, 0);
        assert_eq!(heap.counters.live_payload_bytes, 0);

        // Attest an input covering the inline payload. Acquisition must leave it readable.
        unsafe { payload.write(borrowed[0]) };
        let before = payload as usize;
        let overlapping_input = [before as u64, 1];
        let overlap = unsafe {
            mech_compact_allocate_owned_row_product_output(&mut heap, 2, overlapping_input.as_ptr(), 1)
        };
        assert_ne!(overlap.data, before as u64);
        assert_eq!(unsafe { payload.read() }, borrowed[0]);
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, overlap.owner_or_status as *mut Owner) }, 0);
        let larger = unsafe { mech_compact_allocate_owned_row_product_output(&mut heap, capacity + 1, input.as_ptr(), 1) };
        assert_ne!(larger.data, payload as u64);
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, larger.owner_or_status as *mut Owner) }, 0);
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }

    #[test]
    fn separate_borrows_can_straddle_the_loan() {
        let packet = [256u64, 4, 4096, 16, 1024, 0];
        let matrix_fields = 0b010101;
        assert!(unsafe { disjoint_product_inputs(packet.as_ptr(), matrix_fields, 1024, 2048) });
        assert!(!unsafe { disjoint_product_inputs(packet.as_ptr(), matrix_fields, 4000, 4100) });
        let overflow = [u64::MAX - 7, 2];
        assert!(!unsafe { disjoint_product_inputs(overflow.as_ptr(), 1, 1024, 2048) });
    }
}

/// Closing a complete invocation can retire its two inline owners together.
/// Each recognized tag belongs to an in-place record with no allocated backing.
#[cfg(feature = "compact-native-terminal-pair")]
#[inline(always)]
pub(super) fn discard_complete_inline_pair(heap: &mut Heap<'_>) -> bool {
    let (Some(first), Some(tagged)) = (NonNull::new(heap.first_owner), heap.registry.0) else {
        return false;
    };
    let sibling = first.as_ptr().wrapping_add(1);
    if tagged.addr().get() != (sibling as usize | 1) {
        return false;
    }
    let second = tagged.as_ptr().map_addr(|addr| addr & !1).cast::<Owner>();
    // SAFETY: the first slot and the exact unexpanded secondary slot are
    // registered for this heap, and remain live until their removal below.
    let [left, right] = unsafe { [first.as_ref(), &*second] };
    if [left.alignment_and_mapping, right.alignment_and_mapping] != INLINE_TAGS
        || [left.slot, right.slot] != [0, 1]
        || [left.references, right.references] != [1, 1]
        || heap.counters.live_payload_bytes != ((left.capacity + right.capacity) * size_of::<f64>()) as u64
    {
        return false;
    }
    heap.first_owner = ptr::null_mut();
    heap.registry.0 = None;
    heap.counters.live_payload_bytes = 0;
    // SAFETY: both validated inline owners were removed together. Their loan
    // is still borrowed by the heap and releases no independent allocation.
    unsafe {
        first.as_ptr().drop_in_place();
        second.drop_in_place();
    }
    true
}

#[cfg(all(test, feature = "compact-native-terminal-pair"))]
mod terminal_pair_tests {
    use super::*;
    use crate::native_artifact::compact_runtime::{OwnerStorage, mech_compact_release_owner};

    #[test]
    fn finish_reclaims_a_complete_pair_and_preserves_single_lane_release() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let allocate = |heap: &mut Heap<'_>| unsafe {
            mech_compact_allocate_owned_inline_f64_output_pair(heap, 4, 5)
        };
        let first = allocate(&mut heap);
        assert!(!first.is_null());
        assert!(discard_complete_inline_pair(&mut heap));
        assert!(heap.first_owner.is_null() && heap.registry.is_none());
        assert_eq!(heap.counters.live_payload_bytes, 0);
        assert_eq!(heap.counters.payload_requests, 2);
        let first = allocate(&mut heap);
        assert!(!first.is_null());
        let second = unsafe { first.add(1) };
        let data = unsafe { (*second).data.cast::<u64>() };
        unsafe { data.write(19) };
        assert_eq!(unsafe { mech_compact_release_owner(&mut heap, first) }, 0);
        assert!(!discard_complete_inline_pair(&mut heap));
        assert_eq!(unsafe { data.read() }, 19);
        heap.discard_invocation();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }

    #[test]
    fn finish_uses_full_cleanup_for_heap_backing_and_expanded_registries() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        for lengths in [[4, 5], [256, 5]] {
            let pair = unsafe { mech_compact_allocate_owned_inline_f64_output_pair(
                &mut heap, lengths[0], lengths[1],
            ) };
            assert!(!pair.is_null());
            if lengths[0] == 4 {
                heap.allocate(1, size_of::<f64>(), align_of::<f64>(), true).unwrap();
            }
            assert!(!discard_complete_inline_pair(&mut heap));
            heap.discard_invocation();
            assert_eq!(heap.counters.live_payload_bytes, 0);
            assert!(heap.first_owner.is_null());
        }
    }
}
