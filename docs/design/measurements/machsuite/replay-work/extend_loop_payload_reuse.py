"""Extend the existing reusable allocation selection to looped register backings."""
from pathlib import Path

native = Path("hosts/gpu/src/native_artifact")
runtime = native / "compact_runtime"
compiler = native / "program/compact"


def edit(path, changes):
    text = path.read_text()
    for old, new in changes:
        assert text.count(old) == 1, (path, old)
        text = text.replace(old, new, 1)
    path.write_text(text)


edit(runtime / "small_scratch.rs", [
    ("const HEADER: usize = size_of::<Owner>();", """const HEADER: usize = size_of::<Owner>();
const LOOP_PAYLOAD_SLOTS: usize = 8;
const MAX_LOOP_PAYLOAD: usize = 64 * 1024;
const LOOP_PAYLOAD_BUDGET: usize = 2 * MAX_LOOP_PAYLOAD;
const LOOP_ALIGNMENT: usize = align_of::<u64>();"""),
    ("#[derive(Default)]\npub(super) struct SmallScratch", """// Holds ownership only while a payload is between two registered owners.
struct LoopPayload {
    base: NonNull<u8>,
    bytes: usize,
}

impl Drop for LoopPayload {
    fn drop(&mut self) {
        let layout = Layout::from_size_align(self.bytes, LOOP_ALIGNMENT).unwrap();
        // SAFETY: a cached payload keeps its original layout and has no live view.
        unsafe { dealloc(self.base.as_ptr(), layout) };
    }
}

#[derive(Default)]
pub(super) struct SmallScratch"""),
    ("    occupied: [u8; CLASSES.len()],", """    occupied: [u8; CLASSES.len()],
    loop_payloads: [Option<LoopPayload>; LOOP_PAYLOAD_SLOTS],
    loop_bytes: usize,"""),
    ("    pub(super) fn contains(&self, owner: *mut Owner) -> bool {", """    pub(super) fn permits_loop_payload(bytes: usize) -> bool {
        (1..=MAX_LOOP_PAYLOAD).contains(&bytes)
    }

    pub(super) fn take_loop_payload(&mut self, bytes: usize) -> Option<NonNull<u8>> {
        let slot = self.loop_payloads.iter_mut()
            .find(|slot| slot.as_ref().is_some_and(|payload| payload.bytes == bytes))?;
        let payload = slot.take().expect("matching payload");
        self.loop_bytes -= bytes;
        let base = payload.base;
        // Ownership passes back to the new, separately registered owner.
        std::mem::forget(payload);
        Some(base)
    }

    // If the bounded cache has no room, the caller retains the payload.
    pub(super) fn save_loop_payload(&mut self, base: NonNull<u8>, bytes: usize) -> bool {
        debug_assert!(Self::permits_loop_payload(bytes));
        if bytes > LOOP_PAYLOAD_BUDGET - self.loop_bytes {
            return false;
        }
        let Some(slot) = self.loop_payloads.iter_mut().find(|slot| slot.is_none()) else {
            return false;
        };
        *slot = Some(LoopPayload { base, bytes });
        self.loop_bytes += bytes;
        true
    }

    pub(super) fn contains(&self, owner: *mut Owner) -> bool {"""),
])

edit(runtime / "mod.rs", [
    ("    const MAPPED: usize = 1usize << (usize::BITS - 1);", """    const MAPPED: usize = 1usize << (usize::BITS - 1);
    // This non-power-of-two tag describes an ordinary eight-aligned allocation
    // that may enter the invocation's bounded cache when its owner retires.
    const LOOP_F64: usize = 9;"""),
    ("        self.alignment_and_mapping & !Self::MAPPED", """        if self.alignment_and_mapping == Self::LOOP_F64 {
            return std::mem::align_of::<u64>();
        }
        self.alignment_and_mapping & !Self::MAPPED"""),
    ("        let mapped = mapping.is_some();\n        let data = if let Some(header) = small {", """        let mapped = mapping.is_some();
        let loop_backing = PREFER_REUSE
            && small.is_none()
            && !zeroed
            && stride == 8
            && alignment == std::mem::align_of::<u64>()
            && self.owner_storage().is_some()
            && small_scratch::SmallScratch::permits_loop_payload(bytes);
        let recycled = if loop_backing {
            self.registry.as_mut().and_then(|registry| registry.scratch.take_loop_payload(bytes))
        } else {
            None
        };
        let data = if let Some(header) = small {"""),
    ("        } else if let Some(mapping) = mapping {\n            mapping.as_ptr()\n        } else {", """        } else if let Some(backing) = recycled {
            backing.as_ptr()
        } else if let Some(mapping) = mapping {
            mapping.as_ptr()
        } else {"""),
    ("            alignment_and_mapping: if mapped {\n                alignment | Owner::MAPPED\n            } else {", """            alignment_and_mapping: if mapped {
                alignment | Owner::MAPPED
            } else if loop_backing {
                Owner::LOOP_F64
            } else {"""),
    ("        if let Some(registry) = self\n            .registry\n            .as_mut()\n            .filter(|registry| registry.scratch.contains(owner))", """        if record.alignment_and_mapping == Owner::LOOP_F64 {
            let base = NonNull::new(data).ok_or(INVALID)?;
            if !self.registry().scratch.save_loop_payload(base, bytes) {
                // SAFETY: the registered owner held the original allocation.
                unsafe { dealloc(data, layout) };
            }
            // SAFETY: the owner and payload have independent backing.
            unsafe { self.retire_record(owner) };
        } else if let Some(registry) = self
            .registry
            .as_mut()
            .filter(|registry| registry.scratch.contains(owner))"""),
    ("/// Test a current compact F64 bank without changing any owner or reserving", """/// Allocate an empty registered view and prefer reusable payloads on this heap.
////// # Safety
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

/// Test a current compact F64 bank without changing any owner or reserving""".replace("////// # Safety", "/// # Safety")),
    ("mod tests {\n    use super::*;", """mod tests {
    use super::*;

    #[test]
    fn loop_backing_reuses_a_retired_exact_payload_and_keeps_live_owners_disjoint() {
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::with_owner_storage(&mut storage);
        let large = heap.allocate_numeric_scratch::<true>(4096, 8, 8, false).unwrap();
        let held = heap.allocate_numeric_scratch::<true>(4096, 8, 8, false).unwrap();
        assert_ne!(large[0], held[0]);
        unsafe { (held[0] as *mut u64).write(42) };
        unsafe { heap.release(large[5] as *mut Owner) }.unwrap();
        let different = heap.allocate_numeric_scratch::<true>(4097, 8, 8, false).unwrap();
        assert_ne!(large[0], different[0]);
        let reused = heap.allocate_numeric_scratch::<true>(4096, 8, 8, false).unwrap();
        assert_eq!(reused[0], large[0]);
        assert_eq!(unsafe { (held[0] as *const u64).read() }, 42);
        assert_eq!(heap.counters.payload_requests, 4);
        assert_eq!(heap.counters.requested_payload_bytes, (4 * 4096 + 1) * 8);
        heap.discard_private();
        assert_eq!(heap.counters.live_payload_bytes, 0);
    }"""),
])

path = compiler / "allocation_stubs.rs"
text = path.read_text()
start = text.index("    let mut calls", text.index("pub(super) fn reuse_in_loops"))
stop = text.index("\npub(super) fn specialize", start)
text = text[:start] + """    let mut calls = Vec::new();
    for block in f.layout.blocks() {
        for inst in f.layout.block_insts(block) {
            let InstructionData::Call { func_ref, .. } = f.dfg.insts[inst] else {
                continue;
            };
            let Some(target) = super::inlining::module_callee(f, func_ref) else {
                continue;
            };
            let decl = module.declarations().get_function_decl(target);
            if decl.linkage != Linkage::Import
                || decl.signature.call_conv != module.isa().default_call_conv()
                || f.dfg.signatures[f.dfg.ext_funcs[func_ref].signature] != decl.signature
            {
                continue;
            }
            let args = f.dfg.inst_args(inst);
            let [_, capacity, stride, alignment, zeroed, ..] = args else {
                continue;
            };
            if constant(f, *stride) != Some(8) || constant(f, *alignment) != Some(8) {
                continue;
            }
            let names = (decl.name.as_deref(), decl.signature.params.as_slice(),
                         decl.signature.returns.as_slice());
            let provider = match names {
                (Some("mech_compact_allocate"), params, returns)
                    if params == [word; 6] && returns == [word]
                        && constant_capacity(f, *capacity, 8)
                            .and_then(|cells| cells.checked_mul(8))
                            .and_then(|bytes| usize::try_from(bytes).ok())
                            .is_some_and(crate::native_artifact::compact_runtime::reusable_payload_size) =>
                {
                    ("mech_compact_allocate_reusable", 6, 1)
                }
                (Some("mech_compact_allocate_backing"), params, returns)
                    if params == [word; 5] && returns == [word; 2]
                        && constant(f, *zeroed) == Some(0) =>
                {
                    ("mech_compact_allocate_reusable_backing", 5, 2)
                }
                _ => continue,
            };
            calls.push((block, inst, provider));
        }
    }
    if calls.is_empty() {
        return Ok(0);
    }
    context.compute_cfg();
    context.compute_domtree();
    context.compute_loop_analysis();
    calls.retain(|&(block, _, _)| context.loop_analysis.innermost_loop(block).is_some());
    let mut imports = BTreeMap::new();
    let f = &mut context.func;
    for &(_, inst, (name, params, returns)) in &calls {
        let provider = match imports.get(name) {
            Some(&provider) => provider,
            None => {
                let id = super::arrays::declare_import(module, name, params, returns)?;
                let provider = module.declare_func_in_func(id, f);
                imports.insert(name, provider);
                provider
            }
        };
        let InstructionData::Call { func_ref, .. } = &mut f.dfg.insts[inst] else {
            unreachable!("selected allocation call");
        };
        *func_ref = provider;
    }
    Ok(calls.len())
}
""" + text[stop:]
path.write_text(text)
edit(compiler / "object.rs", [
    ('                | "mech_compact_allocate_backing"', """                | "mech_compact_allocate_backing"
                | "mech_compact_allocate_reusable_backing\""""),
])

edit(native / "program/runtime/composition_tests/compact_automatic_products.rs", [
    ("""            runtime::mech_compact_allocate_backing as *const u8,
        );""", """            runtime::mech_compact_allocate_backing as *const u8,
        );
        builder.symbol(
            "mech_compact_allocate_reusable_backing",
            runtime::mech_compact_allocate_reusable_backing as *const u8,
        );"""),
])
