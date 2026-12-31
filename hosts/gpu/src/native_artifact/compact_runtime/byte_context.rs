//! Each context owns at most one idle, fully charged registry. Active
//! invocations never share owner records, scratch or transaction state.
use super::{Heap, OwnerRegistry, OwnerStorage};
use mech_core::ManagedMemoryBudget;
use std::{
    ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

/// Reusable setup for checked byte calls with a shared live-memory limit.
/// Retained results and overlapping calls charge this same account.
pub struct CompactByteContext {
    budget: ManagedMemoryBudget,
    idle: AtomicPtr<OwnerRegistry>,
}

impl CompactByteContext {
    pub fn new(bytes: u64) -> Self {
        Self {
            budget: ManagedMemoryBudget::new(bytes),
            idle: AtomicPtr::new(ptr::null_mut()),
        }
    }

    pub(in crate::native_artifact) fn budget(&self) -> &ManagedMemoryBudget {
        &self.budget
    }

    pub(in crate::native_artifact) fn checkout<'a>(
        &self,
        storage: &'a mut OwnerStorage,
        private_numeric_scratch: bool,
    ) -> Result<Heap<'a>, u64> {
        let raw = self.idle.swap(ptr::null_mut(), Ordering::Acquire);
        if raw.is_null() {
            return Heap::try_with_private_scratch(storage, &self.budget, private_numeric_scratch);
        }
        // SAFETY: only recycle publishes pointers, each from Box::into_raw.
        // The exchange takes exclusive ownership after all cleanup writes.
        let mut registry = unsafe { Box::from_raw(raw) };
        registry.private_numeric_scratch = private_numeric_scratch;
        let mut heap = Heap::with_owner_storage(storage);
        heap.registry.get_or_insert_with(|| registry);
        Ok(heap)
    }

    pub(in crate::native_artifact) fn recycle(&self, mut heap: Heap<'_>) {
        // This transaction has already transferred its output reservation.
        // Discard every remaining owner and cached transform before sharing.
        heap.discard_private();
        let registry = heap.registry.take_registry().expect("checked registry");
        let raw = Box::into_raw(registry);
        if self
            .idle
            .compare_exchange(ptr::null_mut(), raw, Ordering::Release, Ordering::Relaxed)
            .is_err()
        {
            // SAFETY: failed publication leaves this the sole owner.
            heap.registry.get_or_insert_with(|| unsafe { Box::from_raw(raw) });
        }
    }
}

impl Drop for CompactByteContext {
    fn drop(&mut self) {
        let raw = *self.idle.get_mut();
        if !raw.is_null() {
            // SAFETY: exclusive access prevents any concurrent checkout.
            // Heap drops the backing before its infrastructure reservation.
            let mut heap = Heap::new();
            heap.registry.get_or_insert_with(|| unsafe { Box::from_raw(raw) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;

    #[test]
    fn retained_registry_is_charged_and_distinct_from_the_returned_payload() {
        let context = CompactByteContext::new(1 << 18);
        let budget = context.budget().clone();
        let initial = budget.used_bytes();
        let mut storage = OwnerStorage::default();
        let mut heap = context.checkout(&mut storage, true).unwrap();
        let registry = budget.used_bytes() - initial;
        assert_eq!(registry, size_of::<OwnerRegistry>() as u64);
        let mut bytes = heap.allocate(31, 1, 1, true).unwrap();
        bytes[1] = 31;
        bytes[4] = 31;
        // SAFETY: this fresh live owner backs exactly this initialized view.
        unsafe { (*(bytes[5] as *mut super::super::Owner)).references = 1 };
        let output = unsafe { heap.take_u8_owned(bytes) }.unwrap();
        let _private = heap.allocate(1024, 4, 4, true).unwrap();
        context.recycle(heap);
        assert_eq!(budget.used_bytes(), initial + registry + 31);
        let address = context.idle.load(Ordering::Acquire);
        let heap = context.checkout(&mut storage, false).unwrap();
        assert_eq!(
            heap.registry.as_ref().unwrap() as *const _,
            address.cast_const()
        );
        assert!(!heap.registry.as_ref().unwrap().private_numeric_scratch);
        context.recycle(heap);
        drop(context);
        assert_eq!(budget.used_bytes(), initial + 31);
        assert_eq!(output.as_slice(), &[0; 31]);
        drop(output);
        assert_eq!(budget.used_bytes(), initial);
    }

    #[test]
    fn overlapping_call_cannot_use_another_invocations_reservation() {
        let context = CompactByteContext::new(size_of::<OwnerRegistry>() as u64);
        let mut first = OwnerStorage::default();
        let mut second = OwnerStorage::default();
        let heap = context.checkout(&mut first, true).unwrap();
        assert!(context.checkout(&mut second, true).is_err());
        context.recycle(heap);
        let mut heap = context.checkout(&mut second, true).unwrap();
        assert!(heap.allocate(1, 1, 1, true).is_err());
        drop(heap);
        assert_eq!(context.budget().used_bytes(), 0);
    }

    #[test]
    fn simultaneous_checkouts_are_disjoint_and_only_one_is_retained() {
        let context = CompactByteContext::new(1 << 18);
        let budget = context.budget().clone();
        let start = budget.used_bytes();
        let step = Barrier::new(2);
        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| {
                    let mut storage = OwnerStorage::default();
                    let mut heap = context.checkout(&mut storage, true).unwrap();
                    heap.allocate(17, 1, 1, true).unwrap();
                    step.wait();
                    let used = budget.used_bytes();
                    step.wait();
                    context.recycle(heap);
                    assert_eq!(used, start + 2 * (size_of::<OwnerRegistry>() as u64 + 17));
                });
            }
        });
        assert_eq!(
            budget.used_bytes(),
            start + size_of::<OwnerRegistry>() as u64
        );
        drop(context);
        assert_eq!(budget.used_bytes(), start);
    }
}
