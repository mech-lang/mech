"""Use an optional page-sized inline owner reservation for a proved terminal product."""
import difflib
from pathlib import Path
import subprocess

repo=Path('/Users/cim310/.codex/worktrees/polybench-pr1000/mech')
head='cde6e24ec550c640aad031339bfd1ebaa32ad40e'
native='hosts/gpu/src/native_artifact/'
patch=[]


def replace(name, function):
    source=subprocess.check_output(['git','show',f'{head}:{name}'],cwd=repo,text=True)
    candidate=function(source)
    assert candidate!=source
    patch.extend(difflib.unified_diff(source.splitlines(keepends=True),candidate.splitlines(keepends=True),
                                      fromfile=f'a/{name}',tofile=f'b/{name}'))


def runtime(source):
    source=source.replace('MaybeUninit<[u8; INLINE_BYTES]>','MaybeUninit<[u8; INLINE_STORAGE_BYTES]>',1)
    start=source.index('            // SAFETY: the reservation is empty, the first descriptor is')
    end=source.index('\n        }\n    }\n    allocate_owned_single',start)
    source=source[:start]+'''            return unsafe { initialize_inline_single(heap, owner, payload.cast(), length) };'''+source[end:]
    return source+'''
#[cfg(any(feature = "canonical-native-runtime", feature = "compact-native-inline-pair"))]
const INLINE_STORAGE_BYTES: usize = if cfg!(feature = "compact-native-inline-wide") {
    4 * 1024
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

/// The set bits come from the compiler's current packet layout.
/// Each reached span is checked independently against the owner loan.
#[cfg(all(
    target_arch = "aarch64", target_os = "macos",
    any(feature = "canonical-native-runtime", feature = "compact-native-inline-wide")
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
'''


def emitter(source):
    place = '        let inline_result = normal\n'
    assert source.count(place) == 1
    source = source.replace(place, '''        let row_product_inputs = if row_tiled {
            plan.inputs.iter().filter(|port| port.matrix).try_fold(0u64, |mask, port| {
                let shift = u32::try_from(port.packet_offset).ok()?;
                Some(mask | 1u64.checked_shl(shift)?)
            })
        } else {
            None
        };
''' + place)
    source=source.replace('            && streamed_body.is_some()\n','            && (streamed_body.is_some() || row_product_inputs.is_some())\n',1)
    begin=source.index('            // The allocator declines caller-funded heaps before any storage')
    end=source.index('            let pointer = view[0];',begin)
    return source[:begin]+'''            let view = if let Some(matrix_fields) = row_product_inputs {
                let fields = b.ins().iconst(types::I64, matrix_fields as i64);
                arrays::allocate_row_product_output(
                    module, &mut b, args[0], ready.result.count, ready.result.rows,
                    ready.result.columns, [input, fields], allocation_error,
                )?
            } else {
                // A declined streamed reservation replays the original source.
                arrays::allocate_inline_f64_output(
                    module, &mut b, args[0], ready.result.count, ready.result.rows,
                    ready.result.columns, allocation_error,
                )?
            };
'''+source[end:]

def arrays(source):
    return source+'''
/// Reserve the final F64 bank with the existing already-owned backing return.
pub(super) fn allocate_row_product_output<M: Module>(
    module: &mut M,
    b: &mut FunctionBuilder<'_>,
    heap: Value,
    count: Value,
    rows: Value,
    columns: Value,
    input_layout: [Value; 2],
    error: Block,
) -> Result<[Value; 6], NativeCompileError> {
    let alloc = declare_import(module, "mech_compact_allocate_owned_row_product_output", 4, 2)?;
    let alloc = module.declare_func_in_func(alloc, b.func);
    let call = b.ins().call(alloc, &[heap, count, input_layout[0], input_layout[1]]);
    let (data, owner) = backing_result(b, call, error);
    Ok([data, count, count, rows, columns, owner])
}
'''


def flags(source):
    source=source.replace('    single = bool(symbols & {','    wide = "mech_compact_allocate_owned_row_product_output" in symbols\n    single = wide or bool(symbols & {',1)
    return source.replace('    return pair\n','    if wide:\n        pair.extend(["--cfg", \'feature="compact-native-inline-wide"\'])\n    return pair\n',1)


replace(native+'compact_runtime/f64_output_pair.rs',runtime)
replace(native+'program/compact/automatic_products.rs',emitter)
replace(native+'program/compact/arrays.rs',arrays)
replace(native+'program/compact/object.rs',lambda s:s.replace('                | "mech_compact_allocate_owned_inline_f64_output"\n',
       '                | "mech_compact_allocate_owned_inline_f64_output"\n                | "mech_compact_allocate_owned_row_product_output"\n',1))
replace('scripts/qualify-polybench-compact-call.py',flags)
replace('hosts/gpu/Cargo.toml',lambda s:s.replace('compact-native-inline-single = ["compact-native-inline-pair"]\n',
        'compact-native-inline-single = ["compact-native-inline-pair"]\ncompact-native-inline-wide = ["compact-native-inline-single"]\n',1))
Path(__file__).with_name('planned.patch').write_text(''.join(patch))
