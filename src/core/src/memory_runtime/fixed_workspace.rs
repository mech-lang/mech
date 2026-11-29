//! One physical owner for a fixed cohort of independently admitted typed lanes.
//! The cohort keeps its complete claim until its last projection retires. It is
//! suitable for private invocation banks that have one complete-call lifetime.
use super::*;
use core::{any::TypeId, marker::PhantomData};

#[derive(Clone, Copy, Eq, PartialEq)]
enum ElementKind {
    Byte,
    Word,
    Float,
    String,
    Value,
}
impl ElementKind {
    fn of<T: PlannedArenaElement>() -> Self {
        let id = TypeId::of::<T>();
        if id == TypeId::of::<u8>() {
            Self::Byte
        } else if id == TypeId::of::<u64>() {
            Self::Word
        } else if id == TypeId::of::<f64>() {
            Self::Float
        } else if id == TypeId::of::<String>() {
            Self::String
        } else {
            // The public element trait is sealed to exactly these five types.
            assert_eq!(id, TypeId::of::<Option<crate::Value>>());
            Self::Value
        }
    }
    fn layout(self, count: usize) -> Layout {
        match self {
            Self::Byte => Layout::array::<u8>(count),
            Self::Word => Layout::array::<u64>(count),
            Self::Float => Layout::array::<f64>(count),
            Self::String => Layout::array::<String>(count),
            Self::Value => Layout::array::<Option<crate::Value>>(count),
        }
        .expect("admission validated the full logical element layout")
    }
}

/// Exclusive, non-cloneable receipt for an admitted fixed lane. Creating it
/// executes the original capacity check; physical materialization never charges
/// again. A zero logical lane still has its own fresh opaque identity.
pub struct FixedHostArenaAdmission {
    kind: ElementKind,
    count: usize,
    identity: super::super::MemoryDomainId,
    charge: Option<super::super::ManagedMemoryCharge>,
}
impl FixedHostArenaAdmission {
    pub(super) fn new<T: PlannedArenaElement>(
        count: usize,
        identity: super::super::MemoryDomainId,
        charge: Option<super::super::ManagedMemoryCharge>,
    ) -> Self {
        Self {
            kind: ElementKind::of::<T>(),
            count,
            identity,
            charge,
        }
    }
    fn check<T: PlannedArenaElement>(&self) -> MemoryRuntimeResult<()> {
        if self.kind != ElementKind::of::<T>() {
            return Err(invalid(
                "workspace projection differs from its admitted element type",
            ));
        }
        Ok(())
    }
    pub fn materialize<T: PlannedArenaElement>(
        self,
    ) -> MemoryRuntimeResult<(PlannedArenaProjection<T>, super::super::MemoryDomainId)> {
        self.check::<T>()?;
        let Some(charge) = self.charge else {
            return PlannedArenaProjection::empty().map(|values| (values, self.identity));
        };
        let layout = self.kind.layout(self.count);
        let block = HostBlock::allocate(
            Some(MemoryObjectId::new(0)),
            layout.size() as u64,
            layout.align() as u32,
            MemorySpace::Host,
        )?;
        let allocator = PlannedHostArenaAllocator {
            kind: PlannedHostArenaAllocatorKind::Fixed(Rc::new(FixedHostArenaAuthority {
                block,
                _charge: charge,
                claimed: Cell::new(false),
            })),
        };
        PlannedArenaProjection::initialize(self.count, allocator, Some(MemoryObjectId::new(0)))
            .map(|values| (values, self.identity))
    }
}

fn invalid(reason: &'static str) -> MemoryRuntimeError {
    MemoryRuntimeError::CandidateValidationFailed {
        object: None,
        reason: reason.into(),
    }
}

struct GroupAuthority<const N: usize> {
    // Field drop order releases the physical block before its full capacity.
    _block: HostBlock,
    _charge: Option<super::super::ManagedMemoryCharge>,
    slots: [GroupSlot; N],
}

pub(super) struct GroupSlot {
    owner: Cell<NonNull<()>>,
    release: unsafe fn(NonNull<()>),
    pointer: NonNull<u8>,
    pub(super) bytes: usize,
    identity: super::super::MemoryDomainId,
    kind: Option<ElementKind>,
    issued: Cell<bool>,
    claimed: Cell<bool>,
}

/// A thin strong Rc reference pointing at a stable slot inside its owner. Its
/// single-pointer size keeps all existing typed container/charged frame layouts.
/// It never escapes the sealed allocator or grants arbitrary byte projections.
pub(super) struct GroupHandle {
    slot: NonNull<GroupSlot>,
    _not_send: PhantomData<Rc<()>>,
}
impl GroupHandle {
    pub(super) fn slot(&self) -> &GroupSlot {
        // SAFETY: every handle owns one strong count of the enclosing Rc. The
        // embedded slot is immovable and outlives the handle, including Drop.
        unsafe { self.slot.as_ref() }
    }
    pub(super) fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let slot = self.slot();
        let kind = slot.kind.ok_or(AllocError)?;
        if layout.size() != slot.bytes
            || layout.align() > kind.layout(0).align()
            || slot.claimed.replace(true)
        {
            return Err(AllocError);
        }
        Ok(NonNull::slice_from_raw_parts(slot.pointer, slot.bytes))
    }
    pub(super) fn deallocate(&self, pointer: NonNull<u8>, layout: Layout) {
        debug_assert_eq!(pointer, self.slot().pointer);
        debug_assert_eq!(layout.size(), self.slot().bytes);
        // Box drops its initialized elements; this handle subsequently drops
        // the strong count. Individual slices never deallocate shared backing.
    }
}
impl Drop for GroupHandle {
    fn drop(&mut self) {
        let owner = self.slot().owner.get();
        let release = self.slot().release;
        // SAFETY: construction incremented this exact Rc once for this unique
        // handle. Copy both fields before the last decrement destroys the slot.
        unsafe { release(owner) };
    }
}
unsafe fn release<const N: usize>(owner: NonNull<()>) {
    // SAFETY: only a GroupHandle created from this exact GroupAuthority<N>
    // stores this matching callback and balances one retained strong count.
    unsafe { Rc::decrement_strong_count(owner.cast::<GroupAuthority<N>>().as_ptr()) };
}

enum WorkspaceKind<const N: usize> {
    Shared(Rc<GroupAuthority<N>>),
    Separate([Option<FixedHostArenaAdmission>; N]),
}

/// Materialization of a fixed, nonescaping cohort. Claims must all already be
/// admitted, in the caller's source order. The workspace never reserves, grows,
/// rehomes or publishes storage. Ineligible geometry/metadata and failed combined
/// physical allocations fall back to the same separately admitted lanes.
pub struct FixedHostArenaWorkspace<const N: usize> {
    kind: WorkspaceKind<N>,
}
impl<const N: usize> FixedHostArenaWorkspace<N> {
    pub fn new(lanes: [Option<FixedHostArenaAdmission>; N]) -> Self {
        Self::new_with_allocator(lanes, |bytes, alignment| {
            HostBlock::allocate(
                Some(MemoryObjectId::new(0)),
                bytes,
                alignment,
                MemorySpace::Host,
            )
        })
    }

    fn new_with_allocator(
        mut lanes: [Option<FixedHostArenaAdmission>; N],
        allocate: impl FnOnce(u64, u32) -> MemoryRuntimeResult<HostBlock>,
    ) -> Self {
        let geometry = Self::geometry(&lanes);
        let Some((layout, offsets)) = geometry else {
            return Self {
                kind: WorkspaceKind::Separate(lanes),
            };
        };
        let Ok(block) = allocate(layout.size() as u64, layout.align() as u32) else {
            return Self {
                kind: WorkspaceKind::Separate(lanes),
            };
        };
        // geometry requires at least one funded lane and identical accounts.
        let first = lanes.iter().flatten().next().unwrap().identity;
        let mut charge: Option<super::super::ManagedMemoryCharge> = None;
        let slots = core::array::from_fn(|i| {
            let lane = lanes[i].take();
            let (kind, identity, bytes, pointer) = if let Some(lane) = lane {
                let lane_layout = lane.kind.layout(lane.count);
                if let Some(next) = lane.charge {
                    if let Some(charge) = &mut charge {
                        // This only transfers existing same-account capacity;
                        // geometry checked identity and the original total.
                        charge
                            .merge_capacity(next)
                            .expect("checked workspace account and capacity");
                    } else {
                        charge = Some(next);
                    }
                }
                let pointer = if lane_layout.size() == 0 {
                    NonNull::new(lane_layout.align() as *mut u8).unwrap()
                } else {
                    // SAFETY: Layout::extend proved this entire nonempty
                    // disjoint slice lies inside the live shared HostBlock.
                    unsafe {
                        NonNull::new_unchecked(block.pointer().unwrap().as_ptr().add(offsets[i]))
                    }
                };
                (Some(lane.kind), lane.identity, lane_layout.size(), pointer)
            } else {
                (None, first, 0, NonNull::dangling())
            };
            GroupSlot {
                owner: Cell::new(NonNull::dangling()),
                release: release::<N>,
                pointer,
                bytes,
                identity,
                kind,
                issued: Cell::new(false),
                claimed: Cell::new(false),
            }
        });
        let owner = Rc::new(GroupAuthority {
            _block: block,
            _charge: charge,
            slots,
        });
        let pointer = NonNull::from(owner.as_ref()).cast::<()>();
        for slot in &owner.slots {
            slot.owner.set(pointer);
        }
        Self {
            kind: WorkspaceKind::Shared(owner),
        }
    }

    fn geometry(lanes: &[Option<FixedHostArenaAdmission>; N]) -> Option<(Layout, [usize; N])> {
        let mut layout = Layout::from_size_align(0, 1).ok()?;
        let mut offsets = [0; N];
        let mut original_bytes = 0usize;
        let mut funded = 0usize;
        let mut account = None;
        for (i, lane) in lanes.iter().enumerate() {
            let Some(lane) = lane else {
                continue;
            };
            if let Some(charge) = &lane.charge {
                let budget = charge.budget();
                if account.as_ref().is_some_and(|account| *account != budget) {
                    return None;
                }
                account = Some(budget);
                funded = funded.checked_add(1)?;
            }
            let next = lane.kind.layout(lane.count);
            original_bytes = original_bytes.checked_add(next.size())?;
            let (combined, offset) = layout.extend(next).ok()?;
            layout = combined;
            offsets[i] = offset;
        }
        // No extra uncharged metadata or padding: the complete shared owner
        // must fit within the old raw blocks plus standalone authorities. Rc's
        // one header replaces at least one identical Rc header. Small/scalar
        // cohorts naturally keep their existing allocation behavior.
        let before = original_bytes
            .checked_add(funded.checked_mul(core::mem::size_of::<FixedHostArenaAuthority>())?)?;
        let after = layout
            .size()
            .checked_add(core::mem::size_of::<GroupAuthority<N>>())?;
        if funded == 0 || after > before {
            return None;
        }
        Some((layout, offsets))
    }

    /// Issue exactly one initialized projection of the lane's original type.
    /// A rejected type/index or repeated projection does not consume a lane.
    pub fn project<T: PlannedArenaElement>(
        &mut self,
        index: usize,
    ) -> MemoryRuntimeResult<(PlannedArenaProjection<T>, super::super::MemoryDomainId)> {
        match &mut self.kind {
            WorkspaceKind::Separate(lanes) => {
                let lane = lanes
                    .get_mut(index)
                    .and_then(Option::as_mut)
                    .ok_or_else(|| invalid("workspace lane absent or already projected"))?;
                lane.check::<T>()?;
                lanes[index].take().unwrap().materialize::<T>()
            }
            WorkspaceKind::Shared(owner) => {
                let slot = owner
                    .slots
                    .get(index)
                    .ok_or_else(|| invalid("workspace lane index outside its plan"))?;
                if slot.kind != Some(ElementKind::of::<T>()) {
                    return Err(invalid(
                        "workspace projection differs from its admitted element type",
                    ));
                }
                if slot.issued.replace(true) {
                    return Err(invalid("workspace lane already projected"));
                }
                let count = slot.bytes / core::mem::size_of::<T>();
                // SAFETY: owner remains live in this workspace; the callback
                // in the returned unique handle balances this one increment.
                unsafe { Rc::increment_strong_count(Rc::as_ptr(owner)) };
                let allocator = PlannedHostArenaAllocator {
                    kind: PlannedHostArenaAllocatorKind::Grouped(GroupHandle {
                        slot: NonNull::from(slot),
                        _not_send: PhantomData,
                    }),
                };
                PlannedArenaProjection::initialize(count, allocator, Some(MemoryObjectId::new(0)))
                    .map(|values| (values, slot.identity))
            }
        }
    }

    pub fn is_grouped(&self) -> bool {
        matches!(self.kind, WorkspaceKind::Shared(_))
    }
}

#[path = "fixed_workspace_tests.rs"]
#[cfg(test)]
mod tests;
