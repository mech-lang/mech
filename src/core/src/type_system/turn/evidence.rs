//! Evidence is local to a control-flow path. Record guards and selectors as
//! dependencies just like extents, contents and storage versions.

use crate::DimensionLifetime;
use std::collections::BTreeMap;
use std::sync::Arc;

type Version = Arc<DimensionLifetime>;

/// A new version uses allocation identity so two divergent writes on different
/// branches cannot accidentally receive the same version. Cloning creates a
/// branch with shared proofs until one of its supporting components changes.
#[derive(Clone, Debug)]
pub struct Evidence<F, C> {
    versions: BTreeMap<C, Version>,
    proofs: BTreeMap<F, BTreeMap<C, Version>>,
}

impl<F, C> Default for Evidence<F, C> {
    fn default() -> Self {
        Self {
            versions: BTreeMap::new(),
            proofs: BTreeMap::new(),
        }
    }
}

impl<F: Ord, C: Ord> Evidence<F, C> {
    /// Advance only the components that actually changed. For example, a
    /// content update can preserve an independent width witness.
    pub fn update(&mut self, component: C, lifetime: DimensionLifetime) {
        self.versions.insert(component, Arc::new(lifetime));
    }

    pub fn record(
        &mut self,
        fact: F,
        dependencies: impl IntoIterator<Item = C>,
    ) -> Result<(), String> {
        let mut snapshot = BTreeMap::new();
        for key in dependencies {
            let version = self
                .versions
                .get(&key)
                .ok_or("missing evidence dependency")?;
            snapshot.insert(key, version.clone());
        }
        self.proofs.insert(fact, snapshot);
        Ok(())
    }

    pub fn holds(&self, fact: &F) -> bool {
        self.proofs
            .get(fact)
            .is_some_and(|deps| agrees(deps, &self.versions))
    }

    /// Merge a second incoming path. Only recompute facts lost at a merge
    /// when the protected operation is reached.
    pub fn join(&mut self, incoming: &Self) {
        self.versions.retain(|key, version| {
            let Some(other) = incoming.versions.get(key) else {
                return false;
            };
            if !Arc::ptr_eq(version, other) {
                // The selection itself can be live even when both alternatives
                // happen to be constants.
                *version = Arc::new(DimensionLifetime::Turn);
            }
            true
        });
        self.proofs.retain(|fact, deps| {
            agrees(deps, &self.versions)
                && incoming
                    .proofs
                    .get(fact)
                    .is_some_and(|other| deps.len() == other.len() && agrees(deps, other))
        });
    }

    pub fn next_turn(&mut self) {
        self.versions
            .retain(|_, lifetime| **lifetime != DimensionLifetime::Turn);
        self.proofs.retain(|_, deps| agrees(deps, &self.versions));
    }
}

fn agrees<C: Ord>(deps: &BTreeMap<C, Version>, versions: &BTreeMap<C, Version>) -> bool {
    deps.iter()
        .all(|(key, saved)| versions.get(key).is_some_and(|now| Arc::ptr_eq(saved, now)))
}
