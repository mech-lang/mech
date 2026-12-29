"""Keep separately boxed owner records with retired exact-layout payloads."""
from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/compact_runtime")

def change(path, changes):
    source = path.read_text()
    for before, after in changes:
        assert source.count(before) == 1, (path, before[:90])
        source = source.replace(before, after)
    path.write_text(source)

change(root / "small_scratch.rs", [
    ("""struct LoopPayload {
    base: NonNull<u8>,
    bytes: usize,
}""", """struct LoopPayload {
    base: NonNull<u8>,
    bytes: usize,
    owner: Option<Box<Owner>>,
}"""),
    ("""    pub(super) fn take_loop_payload(&mut self, bytes: usize) -> Option<NonNull<u8>> {
""", """    pub(super) fn take_loop_payload(
        &mut self,
        bytes: usize,
    ) -> Option<(NonNull<u8>, Option<Box<Owner>>)> {
"""),
    ("""        let payload = slot.take().expect("matching payload");
        self.loop_bytes -= bytes;
        let base = payload.base;
        // Ownership passes back to the new, separately registered owner.
        std::mem::forget(payload);
        Some(base)
""", """        let mut payload = slot.take().expect("matching payload");
        self.loop_bytes -= bytes;
        let base = payload.base;
        let owner = payload.owner.take();
        // The allocation now belongs to the next registered owner.
        std::mem::forget(payload);
        Some((base, owner))
"""),
    ("""    pub(super) fn save_loop_payload(&mut self, base: NonNull<u8>, bytes: usize) -> bool {
""", """    pub(super) fn save_loop_payload(
        &mut self,
        base: NonNull<u8>,
        bytes: usize,
        owner: Option<Box<Owner>>,
    ) -> bool {
"""),
    ("""        *slot = Some(LoopPayload { base, bytes });
""", """        *slot = Some(LoopPayload { base, bytes, owner });
"""),
])

change(root / "mod.rs", [
    ("""        let recycled = if loop_backing {
            self.registry.as_mut().and_then(|registry| registry.scratch.take_loop_payload(bytes))
        } else {
            None
        };
""", """        let (recycled, recycled_owner) = if loop_backing {
            self.registry
                .as_mut()
                .and_then(|registry| registry.scratch.take_loop_payload(bytes))
                .map_or((None, None), |(base, owner)| (Some(base), owner))
        } else {
            (None, None)
        };
"""),
    ("""        let owner = if let Some(header) = small {
""", """        let boxed = |owner| {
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
"""),
    ("""                Err(record) => Box::into_raw(Box::new(record)),
""", """                Err(record) => boxed(record),
"""),
    ("""        } else {
            Box::into_raw(Box::new(owner))
        };
        // SAFETY: this fresh owner is transferred""",
     """        } else {
            boxed(owner)
        };
        // SAFETY: this fresh owner is transferred"""),
    ("""        let base = NonNull::new(record.data).ok_or(INVALID)?;
        if !self.registry().scratch.save_loop_payload(base, bytes) {
            let layout = Layout::from_size_align(bytes, std::mem::align_of::<u64>())
                .map_err(|_| INVALID)?;
            // SAFETY: the owner transfers the exact original allocation.
            unsafe { dealloc(base.as_ptr(), layout) };
        }
        // SAFETY: the standalone payload and its owner have separate backing.
        unsafe { self.retire_record(owner) };
        self.remove_slot(slot);
""", """        let base = NonNull::new(record.data).ok_or(INVALID)?;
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
"""),
])


path = root / "mod.rs"
source = path.read_text()
name = "    fn loop_backing_reuses_a_retired_exact_payload_and_keeps_live_owners_disjoint() {\n"
begin = source.index(name) + len(name)
end = source.index("    }\n    #[test]", begin)
original = source[begin:end]
before = """        let mut heap = Heap::with_owner_storage(&mut storage);
"""
after = """        let mut heap = Heap::with_owner_storage(&mut storage);
        // Exhaust the borrowed descriptor slots in the second pass so
        // the retired recurrence bank has a separately boxed record.
        for _ in 0..borrowed_slots {
            heap.allocate(1, 8, 8, true).unwrap();
        }
"""
assert original.count(before) == 1
body = original.replace(before, after).replace(
    "        assert_eq!(reused[0], large[0]);",
    """        assert_eq!(reused[0], large[0]);
        if borrowed_slots != 0 {
            assert_eq!(reused[5], large[5]);
        }""",
).replace(
    "        assert_eq!(heap.counters.payload_requests, 4);",
    "        assert_eq!(heap.counters.payload_requests, 4 + borrowed_slots as u64);",
).replace(
    "        assert_eq!(heap.counters.requested_payload_bytes, (4 * 4096 + 1) * 8);",
    """        assert_eq!(
            heap.counters.requested_payload_bytes,
            (4 * 4096 + 1 + borrowed_slots as u64) * 8,
        );""",
)
body = "        for borrowed_slots in [0, owner_storage::RECORDS] {\n" + "".join(
    "    " + line if line.strip() else line for line in body.splitlines(keepends=True)
) + "        }\n"
path.write_text(source[:begin] + body + source[end:])
