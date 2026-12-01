//! Dense storage inventory for every prepared call, including cold fallbacks.
use mech_engine::native_artifact::{NativePreparedLibraryCall, NativeProgramArtifactPlan};
use std::num::NonZeroUsize;

#[derive(Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, rename = "mech.native.image.Layout")]
pub(in crate::native_artifact) struct Layout {
    slots: Box<[Option<NonZeroUsize>]>,
    repeated: Box<[bool]>,
}
impl Layout {
    /// Recomputed from the same validated plan and factories on image load.
    /// Storage classification grants no permission to visit or invoke a site.
    pub(in crate::native_artifact) fn derive(
        plan: &NativeProgramArtifactPlan,
        calls: &[Option<NativePreparedLibraryCall>],
    ) -> Result<Self, &'static str> {
        if calls.len() != plan.blocks().len() {
            return Err("call cache inventory differs from program blocks");
        }
        let count = calls.iter().filter(|call| call.is_some()).count();
        if count == 0 {
            return Ok(Self::default());
        }
        let mut slots = Vec::with_capacity(calls.len());
        let mut repeated = Vec::with_capacity(count);
        for (call, block) in calls.iter().zip(plan.blocks()) {
            let slot = if call.is_some() {
                let next = repeated
                    .len()
                    .checked_add(1)
                    .ok_or("call cache index overflows")?;
                repeated.push(block.iteration().is_some());
                NonZeroUsize::new(next)
            } else {
                None
            };
            slots.push(slot);
        }
        Ok(Self {
            slots: slots.into_boxed_slice(),
            repeated: repeated.into_boxed_slice(),
        })
    }
    #[inline]
    pub(in crate::native_artifact) fn slot(&self, site: usize) -> Option<usize> {
        self.slots.get(site)?.map(|slot| slot.get() - 1)
    }
    pub(in crate::native_artifact) fn len(&self) -> usize {
        self.repeated.len()
    }
    pub(in crate::native_artifact) fn repeated(&self) -> &[bool] {
        &self.repeated
    }
}

/// Physical cache owners are derived from the validated logical inventory.
/// A one-shot call needs no mutable state. When repeated sites already form
/// a prefix, their logical ordinals are also their dense physical indices.
#[derive(Debug)]
pub(in crate::native_artifact) struct Owners {
    count: usize,
    mixed: Box<[Option<NonZeroUsize>]>,
}

impl Owners {
    pub(in crate::native_artifact) fn derive(layout: &Layout) -> Self {
        let flags = layout.repeated();
        let count = flags.iter().filter(|&&repeated| repeated).count();
        let mixed = if flags[..count].iter().all(|&repeated| repeated) {
            Box::default()
        } else {
            let mut next = 0;
            flags
                .iter()
                .map(|&repeated| {
                    if repeated {
                        next += 1;
                        NonZeroUsize::new(next)
                    } else {
                        None
                    }
                })
                .collect()
        };
        Self { count, mixed }
    }

    pub(in crate::native_artifact) fn len(&self) -> usize {
        self.count
    }

    pub(in crate::native_artifact) fn index(&self, ordinal: usize) -> Option<usize> {
        if self.mixed.is_empty() {
            (ordinal < self.count).then_some(ordinal)
        } else {
            self.mixed.get(ordinal)?.map(|value| value.get() - 1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_repeated_call_sites_acquire_distinct_owners() {
        for mask in 0..64 {
            let flags: Box<[_]> = (0..6).map(|i| mask & (1 << i) != 0).collect();
            let layout = Layout {
                slots: Box::default(),
                repeated: flags,
            };
            let owners = Owners::derive(&layout);
            let mut next = 0;
            for (ordinal, &repeated) in layout.repeated().iter().enumerate() {
                if repeated {
                    assert_eq!(owners.index(ordinal), Some(next));
                    next += 1;
                } else {
                    assert_eq!(owners.index(ordinal), None);
                }
            }
            assert_eq!(owners.len(), next);
            assert_eq!(owners.index(6), None);
        }
    }
}
