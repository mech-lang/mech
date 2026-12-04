"""Draft automatic storage for three terminal banks from the pushed compiler."""
import difflib
from pathlib import Path
import subprocess

repo=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
head='92ef6cab78c484a8e16b62699bebadaf66913f37'
native='hosts/gpu/src/native_artifact/'
patch=[]


def replace(name, function):
    source=subprocess.check_output(['git','show',f'{head}:{name}'],cwd=repo,text=True)
    candidate=function(source)
    assert candidate!=source
    patch.extend(difflib.unified_diff(source.splitlines(keepends=True),candidate.splitlines(keepends=True),
                                      fromfile=f'a/{name}',tofile=f'b/{name}'))


def group(source):
    source=source.replace('''    fn allocate(heap: &mut Heap<'_>, lengths: [usize; 3]) -> Result<[u64; 6], u64> {
''','''    fn allocate(heap: &mut Heap<'_>, lengths: [usize; 3]) -> Result<[u64; 6], u64> {
        Self::reserve(heap, lengths, None)
    }

    #[inline(always)]
    fn reserve(
        heap: &mut Heap<'_>, lengths: [usize; 3], inputs: Option<[usize; 3]>,
    ) -> Result<[u64; 6], u64> {
''',1)
    anchor='''        // SAFETY: the checked layout covers the header and each disjoint extent.
        let block = NonNull::new(unsafe { alloc(layout) }.cast::<Self>()).ok_or(ALLOCATION)?;'''
    assert source.count(anchor)==1
    source=source.replace(anchor,'''        #[cfg(feature = "compact-native-inline-group")]
        let inline = inputs.and_then(|inputs| Self::inline_block(heap, inputs, bytes, allocated_bytes));
        #[cfg(not(feature = "compact-native-inline-group"))]
        let inline: Option<NonNull<Self>> = { let _ = inputs; None };
        // SAFETY: the checked layout covers the header and each disjoint extent.
        let block = inline.or_else(|| NonNull::new(unsafe { alloc(layout) }.cast::<Self>()))
            .ok_or(ALLOCATION)?;''',1)
    source=source.replace('''                allocated_bytes,
                live: AtomicU8::new(3),''','''                allocated_bytes: if inline.is_some() { 0 } else { allocated_bytes },
                live: AtomicU8::new(3),''',1)
    source=source.replace('''    unsafe { owner.drop_in_place() };
    if unsafe { (*block).live.fetch_sub(1, Ordering::Release) } == 1 {''','''    unsafe { owner.drop_in_place() };
    #[cfg(feature = "compact-native-inline-group")]
    if allocated_bytes == 0 {
        // The exclusive loan owns this backing. An occupied registry slot
        // keeps it from being reused while any returned view is still live.
        return;
    }
    if unsafe { (*block).live.fetch_sub(1, Ordering::Release) } == 1 {''',1)
    return source+'''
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
'''


def arrays(source):
    anchor='''    /// Keep three positive result spans and their independent owners in one block.
    /// The existing array result slot accommodates the six returned words.
    pub(super) fn allocate_f64_output_group<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        lengths: [Value; 3],
        sites: [usize; 3],
        error: Block,
    ) -> Result<[[Value; 2]; 3], NativeCompileError> {
'''
    assert source.count(anchor)==1
    new='''    /// Keep three positive result spans and their independent owners in one block.
    pub(super) fn allocate_f64_output_group<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        lengths: [Value; 3],
        inputs: [Value; 3],
        sites: [usize; 3],
        error: Block,
    ) -> Result<[[Value; 2]; 3], NativeCompileError> {
        if self.work_observer.is_none()
            && cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().default_call_conv() == cranelift_codegen::isa::CallConv::AppleAarch64
        {
            let alloc = declare_import(module, "mech_compact_allocate_inline_f64_output_group", 7, 1)?;
            let alloc = module.declare_func_in_func(alloc, b.func);
            let [left, center, right] = lengths;
            let [left_input, center_input, right_input] = inputs;
            let call = b.ins().call(
                alloc,
                &[self.heap, left, center, right, left_input, center_input, right_input],
            );
            let first = b.inst_results(call)[0];
            let allocated = b.ins().icmp_imm(IntCC::NotEqual, first, 0);
            guard(b, allocated, error, INVALID);
            return Ok(std::array::from_fn(|i| {
                let owner = b.ins().iadd_imm(first, (i * std::mem::size_of::<Owner>()) as i64);
                let data = b.ins().load(types::I64, MemFlags::new(), owner, Owner::DATA_OFFSET);
                [data, owner]
            }));
        }
        // Observed entries keep the existing source allocation attribution.
'''
    return source.replace(anchor,new)


def phase(source):
    source=source.replace('''            let denied = b.create_block();
            b.append_block_param(denied, types::I64);
            b.set_cold_block(denied);
            let backing = storage.allocate_f64_output_group(
                module, b, lengths, group.map(|bank| bank.origin), denied,
            )?;''','''            let inputs = group.map(|bank| words.read(b, arrays[bank.array].0));
            let denied = b.create_block();
            b.append_block_param(denied, types::I64);
            b.set_cold_block(denied);
            let backing = storage.allocate_f64_output_group(
                module, b, lengths, inputs, group.map(|bank| bank.origin), denied,
            )?;''',1)
    return source.replace('''            for ((bank, len), [data, owner]) in group.into_iter().zip(lengths).zip(backing) {
                let base = arrays[bank.array].0;
                let old = words.read(b, base);''','''            for (((bank, len), old), [data, owner]) in
                group.into_iter().zip(lengths).zip(inputs).zip(backing)
            {
                let base = arrays[bank.array].0;''',1)


def flags(source):
    source=source.replace('    grouped = "mech_compact_allocate_f64_output_group" in symbols', '''    inline_group = "mech_compact_allocate_inline_f64_output_group" in symbols
    grouped = inline_group or "mech_compact_allocate_f64_output_group" in symbols''',1)
    source=source.replace('    inline = single or bool(symbols & {','    inline = inline_group or single or bool(symbols & {',1)
    return source.replace('''    return pair
''','''    if inline_group:
        pair.extend(["--cfg", 'feature="compact-native-inline-group"'])
    return pair
''',1)


replace(native+'compact_runtime/f64_output_group.rs',group)
replace(native+'compact_runtime/f64_output_pair.rs',lambda s:s.replace('''const INLINE_STORAGE_BYTES: usize = if cfg!(feature = "compact-native-inline-wide") {
    4 * 1024''','''pub(super) const INLINE_STORAGE_BYTES: usize = if cfg!(feature = "compact-native-inline-group") {
    32 * 1024
} else if cfg!(feature = "compact-native-inline-wide") {
    4 * 1024''',1))
replace(native+'program/compact/arrays.rs',arrays)
replace(native+'program/compact/shadow_phase.rs',phase)
replace(native+'program/compact/object.rs',lambda s:s.replace('''                | "mech_compact_allocate_f64_output_group"''',
                                                              '''                | "mech_compact_allocate_f64_output_group"
                | "mech_compact_allocate_inline_f64_output_group"''',1))
replace('hosts/gpu/Cargo.toml',lambda s:s.replace('compact-native-grouped-outputs = ["compact-native-paired-outputs"]\n',
    'compact-native-grouped-outputs = ["compact-native-paired-outputs"]\ncompact-native-inline-group = ["compact-native-grouped-outputs", "compact-native-inline-pair"]\n',1))
replace('scripts/qualify-polybench-compact-call.py',flags)
Path(__file__).with_name('planned.patch').write_text(''.join(patch))
