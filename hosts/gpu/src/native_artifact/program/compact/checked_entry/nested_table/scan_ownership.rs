//! Logical ownership requests from the same-plan buffer and frame analyses.
//! The source cannot authorize the lowerer's physical backing or consume flag.
use super::{
    Bounds, RowFact, RowVersion, Shape, Site,
    scan_effects::{Change, Effect},
    scan_frame_owners,
    scan_inventory::EffectAt,
};
use mech_engine::native_artifact::{NativeMatchOrigin, NativeMatchValue};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Ownership {
    pub buffer_calls: Vec<BufferCall>,
    builder_allocations: Vec<Site>,
    pub unresolved: Vec<Unresolved>,
    pub frames: scan_frame_owners::Ledger,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct BufferCall {
    pub site: Site,
    pub source: Option<RowVersion>,
    pub result: RowVersion,
    pub payload: Option<RowVersion>,
    pub last_use_candidates: Vec<NativeMatchValue>,
    pub may_acquire_backing: bool,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Unresolved {
    pub site: Site,
    pub source: NativeMatchOrigin,
    pub reason: Missing,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum Missing {
    BufferCallIdentity,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    effects: &[EffectAt],
    bounds: Option<&mut Bounds>,
) -> Ownership {
    let calls = shape.facts.unsigned_buffer_calls();
    let mut buffer_calls = Vec::new();
    let mut unresolved = Vec::new();
    for effect in effects {
        let Some((source, result, payload)) = effect.bound.as_ref().and_then(sources) else {
            continue;
        };
        let site = effect.site;
        let Some(call) = calls
            .get(site as usize)
            .and_then(Option::as_ref)
            .filter(|call| {
                call.site() == site
                    && call.source() == source.map(|row| row.value)
                    && call.sublist() == payload.map(|row| row.value)
            })
        else {
            unresolved.push(Unresolved {
                site,
                source: effect.source,
                reason: Missing::BufferCallIdentity,
            });
            continue;
        };
        buffer_calls.push(BufferCall {
            site,
            source,
            result,
            payload,
            last_use_candidates: call.owned_source_slots().to_vec(),
            may_acquire_backing: !matches!(&effect.bound, Some(Effect::Buffer(buffer))
                if matches!(buffer.change, Change::Clear)),
        });
    }
    let mut known = bounds
        .as_ref()
        .map(|bounds| bounds.known_rows.clone())
        .unwrap_or_default();
    for bound in effects.iter().filter_map(|site| site.bound.as_ref()) {
        if let Some(after) = after(bound) {
            known.insert(after.row.value.get(), after);
        }
    }
    let publication: BTreeSet<_> = effects
        .iter()
        .filter_map(|effect| {
            matches!(effect.bound, Some(Effect::Publication(_))).then_some(effect.site)
        })
        .collect();
    let frames = scan_frame_owners::derive(shape, bounds, &known, &publication);
    let builder_allocations = effects
        .iter()
        .filter_map(|effect| match &effect.bound {
            Some(Effect::Collection(collection))
                if matches!(collection.stage, super::Stage::Begin) =>
            {
                Some(effect.site)
            }
            _ => None,
        })
        .collect();
    Ownership {
        buffer_calls,
        builder_allocations,
        unresolved,
        frames,
    }
}

fn sources(effect: &Effect) -> Option<(Option<RowVersion>, RowVersion, Option<RowVersion>)> {
    match effect {
        Effect::Indexed(proof) => Some((Some(proof.initialized.row.row), proof.result?, None)),
        Effect::KnownIndex(proof) => Some((Some(proof.row.row), proof.result?.row, None)),
        Effect::Buffer(buffer) => {
            let payload = match buffer.change {
                Change::Span(span) => Some(span.row),
                _ => None,
            };
            Some((buffer.before.map(|row| row.row), buffer.after.row, payload))
        }
        _ => None,
    }
}

fn after(effect: &Effect) -> Option<RowFact> {
    match effect {
        Effect::Indexed(proof) => Some(RowFact {
            row: proof.result?,
            ..proof.initialized.row
        }),
        Effect::KnownIndex(proof) => proof.result,
        Effect::Buffer(buffer) => Some(buffer.after),
        Effect::Collection(collection) if matches!(collection.stage, super::Stage::Finish) => {
            Some(collection.row)
        }
        _ => None,
    }
}

impl Ownership {
    /// The source may acquire backing on these operations. A later physical
    /// consume decision can avoid a copy without changing the heap ABI.
    pub fn owns_backing(&self) -> bool {
        !self.builder_allocations.is_empty()
            || self
                .buffer_calls
                .iter()
                .any(|call| call.may_acquire_backing)
    }

    pub(super) fn first_unresolved(&self) -> Option<Site> {
        self.unresolved
            .iter()
            .map(|entry| entry.site)
            .chain(self.frames.unresolved_sites())
            .min()
    }
}
