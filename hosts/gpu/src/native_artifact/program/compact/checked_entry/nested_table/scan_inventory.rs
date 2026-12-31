//! Source diagnostics are rendered from the same typed inventory that records
//! known effects and the exact rows at unproved operations.

use super::{
    Action, CompactPortKind, Expr, Extents, Primitive, RowVersion, Site, SourceValue, Visits,
    WorkDag, member_scopes, scan_effects::{Change, Collection, Effect, PhaseInitialization, Stage}, scan_ownership::Ownership,
};
use crate::native_artifact::program::compact::checked_entry::{production_entry::{RowFact, RowVersion as ProductionRow}, production_spans::SourceSpan};
use crate::native_artifact::program::compact::checked_entry::production_reads::{InitializedSelector, SourceRead};
use mech_engine::native_artifact::{NativeMatchOrigin, NativeProgramArtifactPlan};
use crate::native_artifact::program::compact::checked_entry::provenance::SourceAppend;
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Row {
    pub version: RowVersion,
    pub kind: CompactPortKind,
}

impl Row {
    pub fn report(self) -> Value {
        json!({"value":self.version.value, "kind":format!("{:?}", self.kind), "element_bytes":self.kind.element_bytes()})
    }
}

pub(in crate::native_artifact::program::compact::checked_entry) enum ActionRef {
    Collection {
        action: Action,
        collection: u32,
        result: Option<Row>,
    },
    Library {
        operation: Primitive,
        operands: Vec<SourceValue>,
        rows: Vec<Row>,
        result: Option<Row>,
    },
    CollectionRead {
        generator: u32,
        source: Option<Row>,
        element: SourceValue,
    },
    Publication(Vec<Row>),
    Unsupported(Action),
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum Obligation {
    ScanPremises,
    SelectorAndInitializedRow,
    CurrentRowProjection,
    CurrentRowLength,
    BackingRequest,
    GrowthAndCopy,
    InitializedReset,
    CollectionLifecycle,
    CollectionElement,
    CurrentPublicResult,
    UnsupportedEffect,
}

impl ActionRef {
    fn obligation(&self, premises: bool) -> Obligation {
        if !premises {
            return Obligation::ScanPremises;
        }
        match self {
            Self::Collection { .. } => Obligation::CollectionLifecycle,
            Self::CollectionRead { .. } => Obligation::CollectionElement,
            Self::Publication(_) => Obligation::CurrentPublicResult,
            Self::Unsupported(_) => Obligation::UnsupportedEffect,
            Self::Library { operation, .. } => match operation {
                Primitive::MatrixScalarAccess | Primitive::MatrixIndexedReplace => {
                    Obligation::SelectorAndInitializedRow
                }
                Primitive::RecordFieldAccess | Primitive::MatrixConversion => Obligation::CurrentRowProjection,
                Primitive::SequenceLength => Obligation::CurrentRowLength,
                Primitive::SequenceReserve | Primitive::SequenceWithCapacity => {
                    Obligation::BackingRequest
                }
                Primitive::SequenceAppend
                | Primitive::SequenceAppendLeBytes
                | Primitive::SequenceAppendSublist => Obligation::GrowthAndCopy,
                Primitive::SequenceClear => Obligation::InitializedReset,
                _ => Obligation::UnsupportedEffect,
            },
        }
    }

    fn report(&self) -> Value {
        match self {
            Self::Collection {
                action,
                collection,
                result,
            } => {
                json!({"operation":format!("{action:?}"), "collection":collection, "row":result.map(Row::report)})
            }
            Self::Library {
                operation,
                operands,
                rows,
                result,
            } => json!({"operation":format!("{operation:?}"), "operands":operands,
                       "rows":rows.iter().copied().map(Row::report).collect::<Vec<_>>(), "result":result.map(Row::report)}),
            Self::CollectionRead {
                generator,
                source,
                element,
            } => json!({
                "operation":"CollectionElementRead", "iteration":generator,
                "row":source.map(Row::report), "element":element,
            }),
            Self::Unsupported(action) => json!({"operation":format!("{action:?}")}),
            Self::Publication(results) => {
                json!({"operation":"publication", "results":results.iter().copied().map(Row::report).collect::<Vec<_>>()})
            }
        }
    }
}

pub(in crate::native_artifact::program::compact::checked_entry) struct EffectAt {
    pub site: Site,
    pub parent: Option<u32>,
    pub source: NativeMatchOrigin,
    pub action: ActionRef,
    pub bound: Option<Effect>,
}

impl EffectAt {
    fn needs_bound(&self) -> bool {
        self.bound.as_ref().is_none_or(Effect::extent_only)
    }

    fn report(&self, premises: bool) -> Value {
        json!({
            "site":self.site, "parent":self.parent, "source": self.source, "effect":self.action.report(),
            "proven_extent": self.bound.as_ref().map(Effect::report),
            "unresolved": self.needs_bound().then(|| self.action.obligation(premises)),
        })
    }
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Scope {
    pub id: u32,
    pub header: Site,
    pub latch: Site,
    pub parent: Option<u32>,
    pub source: NativeMatchOrigin,
    pub visits: Option<Visits>,
    pub invocation_visits: Option<Expr>,
    pub phase_certificate: Option<Phase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) observation_snapshot: Option<super::scan_snapshots::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) parse_passes: Option<super::parse_passes::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) parse_path: Option<super::parse_path::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) cache_group: Option<super::path_matches::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) path_lengths: Option<super::path_lengths::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) path_tally: Option<super::path_tally::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) stored_block: Option<super::scan_stored_block::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) precode_lengths: Option<super::scan_header::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) precode_items: Option<super::scan_header_items::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) payload: Option<super::scan_payload::Proof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) partial_literals: Option<super::scan_payload_tail::Proof>,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Phase {
    pub maximum: u64,
    pub phase_visits: Option<Vec<u64>>,
    pub aggregate_parent: Option<u32>,
}

impl From<&member_scopes::Scope> for Phase {
    fn from(scope: &member_scopes::Scope) -> Self {
        Self {
            maximum: scope.maximum,
            phase_visits: scope.phase_visits.clone(),
            aggregate_parent: scope.aggregate_parent,
        }
    }
}

#[derive(Serialize)]
#[serde(tag = "class", rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact::checked_entry) enum SourceGap {
    EntryPremises,
    HostValues,
    Scope { scope: u32, site: Site },
    Effect { site: Site, obligation: Obligation },
    Ownership { site: Site },
    Publication,
}

pub(in crate::native_artifact::program::compact::checked_entry) struct Inventory {
    pub graph: Option<WorkDag>,
    pub extents: Option<Extents>,
    pub loops: Vec<Scope>,
    pub effects: Vec<EffectAt>,
    pub ownership: Ownership,
    pub host_values: bool,
}

fn replacement(effect: &EffectAt) -> Option<(RowFact, ProductionRow, ProductionRow, Expr)> {
    match effect.bound.as_ref()? {
        Effect::Indexed(proof) => Some((proof.initialized.row, proof.selector, proof.result?, proof.copied)),
        Effect::KnownIndex(proof) => Some((proof.row, proof.selector, proof.result?.row, proof.copied)),
        _ => None,
    }
}

impl Inventory {
    pub fn indexed_reads<'a>(
        &'a self,
        plan: &'a NativeProgramArtifactPlan,
    ) -> impl Iterator<Item = SourceRead> + 'a {
        use crate::native_artifact::program::codegen::numeric_words::has_linear_order;
        self.effects.iter().filter_map(|effect| {
            let ActionRef::Library { operation: Primitive::MatrixScalarAccess, operands, .. } =
                &effect.action
            else {
                return None;
            };
            let &[source, index] = operands.as_slice() else { return None; };
            let (row, selector, kind, extent, initialized_selector) = match effect.bound.as_ref()? {
                Effect::Indexed(proof) if proof.result.is_none() => {
                    let row = proof.initialized.row;
                    let bound = InitializedSelector::prove(proof.range.minimum, proof.range.maximum, row.extent.minimum);
                    (row.row, proof.selector, row.kind, Some(row.extent), bound)
                }
                Effect::KnownIndex(proof) if proof.result.is_none() => {
                    (proof.row.row, proof.selector, proof.row.kind, Some(proof.row.extent), None)
                }
                Effect::GuardedRead { row, selector, kind, .. } => (*row, *selector, *kind, None, None),
                _ => return None,
            };
            let fixed_initialized = extent.and_then(|extent| {
                let count = self.graph.as_ref()?.constant_value(extent.exact?)?;
                (count == extent.minimum).then_some(count)
            });
            if [row.value, selector.value] != [source, index] {
                return None;
            }
            let Action::LibraryCall { output, .. } =
                plan.blocks().get(effect.site as usize)?.action()
            else {
                return None;
            };
            let schema = plan.values().get(source.get() as usize)?.definition().body();
            Some(SourceRead {
                site: effect.site,
                scope: effect.parent,
                row: ProductionRow { value: source, at: effect.site },
                selector: ProductionRow { value: index, at: effect.site },
                output: *output,
                width: u8::try_from(kind.element_bytes()?).ok()?,
                linear: has_linear_order(schema),
                fixed_initialized,
                initialized_selector,
            })
        })
    }

    pub fn collection_reads(
        &self,
    ) -> impl Iterator<Item = (u32, u32, SourceValue, SourceValue, u8)> + '_ {
        self.effects.iter().filter_map(|effect| {
            let ActionRef::CollectionRead { generator, source: Some(source), element } = &effect.action else {
                return None;
            };
            let Effect::CollectionRead { generator: cursor, input, element: current, .. } = effect.bound.as_ref()? else {
                return None;
            };
            if generator != cursor || input.row.value != source.version.value || current.value != *element {
                return None;
            }
            Some((effect.site, *generator, source.version.value, *element,
                u8::try_from(source.kind.element_bytes()?).ok()?))
        })
    }

    pub fn indexed_replacements<'a>(
        &'a self,
        plan: &'a NativeProgramArtifactPlan,
    ) -> impl Iterator<Item = (SourceRead, SourceValue)> + 'a {
        use crate::native_artifact::program::codegen::numeric_words::has_linear_order;
        self.effects.iter().filter_map(|effect| {
            let ActionRef::Library { operation: Primitive::MatrixIndexedReplace, operands, .. } = &effect.action
            else { return None };
            let &[source, word, index] = operands.as_slice() else { return None };
            let (row, selector, output, _) = replacement(effect)?;
            if [row.row, selector] != [ProductionRow { value: source, at: effect.site }, ProductionRow { value: index, at: effect.site }]
                || output.at != effect.site
            {
                return None;
            }
            let schema = plan.values().get(source.get() as usize)?.definition().body();
            let fixed_initialized = row.extent.exact.and_then(|exact| self.graph.as_ref()?.constant_value(exact))
                .filter(|&count| count == row.extent.minimum);
            let initialized_selector = match effect.bound.as_ref()? {
                Effect::Indexed(proof) => InitializedSelector::prove(
                    proof.range.minimum, proof.range.maximum, row.extent.minimum,
                ),
                _ => None,
            };
            Some((SourceRead {
                site: effect.site, scope: effect.parent,
                row: row.row, selector, output: output.value,
                width: u8::try_from(row.kind.element_bytes()?).ok()?, linear: has_linear_order(schema),
                fixed_initialized,
                initialized_selector,
            }, word))
        })
    }

    pub fn spans(&self) -> impl Iterator<Item = SourceSpan> + '_ {
        self.effects.iter().filter_map(|effect| {
            let Some(Effect::Buffer(change)) = &effect.bound else { return None };
            let Change::Span(span) = change.change else { return None };
            Some(SourceSpan {
                site: effect.site,
                scope: effect.parent,
                previous: change.before?.row,
                payload: span.row,
                start: span.start.value,
                count: span.length.value,
                result: change.after.row,
                width: u8::try_from(change.after.kind.element_bytes()?).ok()?,
                maximum_bytes: span.maximum_bytes,
                maximum_prefix_bytes: change.copied,
            })
        })
    }

    pub fn element_appends(&self) -> impl Iterator<Item = (Site, SourceAppend)> + '_ {
        self.effects.iter().filter_map(|effect| {
            let Effect::Buffer(proof) = effect.bound.as_ref()? else { return None };
            let Change::Append { elements: 1, .. } = proof.change else { return None };
            let ActionRef::Library { operation: Primitive::SequenceAppend, operands, .. } = &effect.action
                else { return None };
            let &[row, element] = operands.as_slice() else { return None };
            let before = proof.before?;
            if before.row.value != row || before.kind != proof.after.kind {
                return None;
            }
            Some((effect.site, SourceAppend {
                scope: effect.parent,
                row,
                element,
                output: proof.after.row.value,
                width: u8::try_from(before.kind.element_bytes()?).ok()?,
            }))
        })
    }

    pub fn direct_writables(&self) -> impl Iterator<Item = (u32, Option<u32>, u8, Expr, bool)> + '_ {
        self.effects.iter().filter_map(|effect| {
            if let Some((row, _, _, copied)) = replacement(effect) {
                return Some((effect.site, effect.parent, u8::try_from(row.kind.element_bytes()?).ok()?, copied, false));
            }
            if let Some(Effect::Collection(builder)) = &effect.bound
                && matches!(builder.stage, Stage::Push)
                && matches!(builder.family, Collection::MatchTable)
            {
                let width = u8::try_from(builder.row.kind.element_bytes()?).ok()?;
                return Some((effect.site, effect.parent, width, builder.maximum_copy_bytes, false));
            }
            let Some(Effect::Buffer(proof)) = &effect.bound else { return None };
            let ActionRef::Library { operation, .. } = &effect.action else { return None };
            let width = u8::try_from(proof.before?.kind.element_bytes()?).ok()?;
            let scalar = match (proof.change, operation) {
                (Change::Reserve { .. }, Primitive::SequenceReserve) => false,
                (Change::Append { .. }, Primitive::SequenceAppend) if matches!(width, 1 | 2 | 4 | 8) => true,
                (Change::Append { .. }, Primitive::SequenceAppendLeBytes) if width == 1 => true,
                _ => return None,
            };
            Some((effect.site, effect.parent, width, proof.copied, scalar))
        })
    }

    pub fn empty_allocations(&self) -> impl Iterator<Item = (Option<u32>, RowFact)> + '_ {
        self.effects.iter().filter_map(|effect| {
            let Some(Effect::Buffer(proof)) = &effect.bound else { return None };
            if !matches!(proof.change, Change::Capacity { .. }) || proof.before.is_some() {
                return None;
            }
            Some((effect.parent, proof.after))
        })
    }

    pub fn materialized_collections(
        &self,
    ) -> impl Iterator<Item = (u32, u32, Option<u32>, RowFact, Option<&PhaseInitialization>)> {
        let finished: std::collections::BTreeMap<_, _> = self.effects.iter().filter_map(|effect| {
            let Some(Effect::Collection(lifecycle)) = &effect.bound else { return None };
            if matches!(lifecycle.stage, Stage::Finish)
                && matches!(lifecycle.family, Collection::ZeroInitializer | Collection::Cache)
            {
                Some((lifecycle.collection, (lifecycle.row, lifecycle.phase.as_ref())))
            } else {
                None
            }
        }).collect();
        self.effects.iter().filter_map(move |effect| {
            let Some(Effect::Collection(lifecycle)) = &effect.bound else { return None };
            if !matches!(lifecycle.stage, Stage::Push) { return None; }
            let &(row, phase) = finished.get(&lifecycle.collection)?;
            let id = effect.parent?;
            let scope = self.loops.iter().find(|scope| scope.id == id)?;
            match phase {
                Some(phase) if lifecycle.phase.as_ref() == Some(phase)
                    && scope.parent == Some(phase.scope)
                    && row.extent.upper == lifecycle.initialized_total => {}
                None if row.extent.exact == Some(lifecycle.initialized_total) => {}
                _ => return None,
            }
            Some((id, scope.header, scope.parent, row, phase))
        })
    }

    pub fn publication(&self) -> Option<ProductionRow> {
        self.effects.iter().find_map(|effect| match (&effect.action, &effect.bound) {
            (ActionRef::Publication(rows), Some(Effect::Publication(_))) if rows.len() == 1 => {
                Some(ProductionRow {
                    value: rows[0].version.value,
                    at: effect.site,
                })
            }
            _ => None,
        })
    }

    pub fn source_gap(&self) -> Option<SourceGap> {
        if self.graph.is_none() || self.extents.is_none() {
            return Some(SourceGap::EntryPremises);
        }
        if self.host_values {
            return Some(SourceGap::HostValues);
        }
        if let Some(scope) = self
            .loops
            .iter()
            .find(|scope| scope.visits.is_none() || scope.invocation_visits.is_none())
        {
            return Some(SourceGap::Scope {
                scope: scope.id,
                site: scope.header,
            });
        }
        if let Some(effect) = self.effects.iter().find(|effect| effect.needs_bound()) {
            return Some(SourceGap::Effect {
                site: effect.site,
                obligation: effect.action.obligation(true),
            });
        }
        if let Some(site) = self.ownership.first_unresolved() {
            return Some(SourceGap::Ownership { site });
        }
        let publishes = self
            .effects
            .iter()
            .filter(|effect| matches!(effect.bound, Some(Effect::Publication(_))))
            .count();
        (publishes != 1).then_some(SourceGap::Publication)
    }

    pub fn report(&self) -> Value {
        let premises = self.extents.is_some();
        let unresolved: Vec<_> = self
            .effects
            .iter()
            .filter(|effect| effect.needs_bound())
            .map(|effect| effect.report(premises))
            .collect();
        let source_gap = self.source_gap();
        json!({
            "status": if source_gap.is_some() { "source obligations remain" } else { "source resource and transport obligations discharged" },
            "source_gap":source_gap,
            "extents":self.extents,
            "expressions":self.graph.as_ref().map(WorkDag::records),
            "first_unresolved_loop":self.loops.iter().find(|scope| scope.invocation_visits.is_none()),
            "first_unresolved_effect":unresolved.first(),
            "unresolved_effects":unresolved,
            "loops":self.loops,
            "effects":self.effects.iter().map(|effect| effect.report(premises)).collect::<Vec<_>>(),
            "first_unresolved_ownership":self.ownership.first_unresolved(),
            "owns_backing":self.ownership.owns_backing(),
            "ownership":self.ownership,
            "selected_code":"pending",
        })
    }
}
