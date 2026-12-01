use super::{
    Counters, Heap, Owner, OwnerStorage, View, owner_registry::BOUNDED_OWNERS,
    owner_storage::RECORDS,
};
use core::mem::{align_of, offset_of, size_of};
use sha2::{Digest, Sha256};

pub(in crate::native_artifact) fn fingerprint(target: [u8; 8], work_policy: u64) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"mech.compact-runtime.abi.v1\0");
    hash.update(1u64.to_le_bytes());
    hash.update(target);
    let mut word = |v: usize| hash.update((v as u64).to_le_bytes());
    // Adapter, argument, status and view revisions, in transcript order.
    for revision in [1, 1, 1, 1] {
        word(revision);
    }
    macro_rules! layout {
        ($ty:ty; $($field:ident),*) => {{
            word(size_of::<$ty>());
            word(align_of::<$ty>());
            $(word(offset_of!($ty, $field));)*
        }}
    }
    layout!(Heap<'static>; parallel_peak_workers, parallel_batches, first_owner, owner_storage,
        owner_loan, registry, counters, scratch_audit, scratch_poison);
    layout!(Counters; parallel_peak_payload_upper_bound, payload_requests, requested_payload_bytes,
        initialized_bytes_copied, zeroed_bytes);
    #[cfg(test)]
    for offset in [
        offset_of!(Counters, mapped_payload_requests),
        offset_of!(Counters, mapped_payload_bytes),
        offset_of!(Counters, live_mapped_payload_bytes),
    ] {
        word(offset)
    }
    word(offset_of!(Counters, live_payload_bytes));
    word(offset_of!(Counters, peak_payload_bytes));
    layout!(Owner; references, slot, data, capacity, stride, alignment_and_mapping);
    layout!(View;);
    for index in 0..6 {
        word(index * size_of::<u64>())
    }
    layout!(OwnerStorage; records);
    for value in [RECORDS, BOUNDED_OWNERS, 1] {
        word(value)
    }
    hash.update(work_policy.to_le_bytes());
    hash.finalize().into()
}
