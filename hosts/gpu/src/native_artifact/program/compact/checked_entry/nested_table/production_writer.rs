//! Carry the writer's source rows and scope bounds into normal selection.

#[path = "full_writer.rs"]
mod full;
pub(super) use full::Full;

use super::super::{
    invalid,
    production_entry::{ProductionEntry, RowFact, RowVersion, Source, verify_buffer_recipe},
    production_reads::SourceRead,
    production_spans::SourceSpan,
    provenance::{LoopSites, SourceAppend},
    resources::production::Loop,
};
use super::{
    Planning, Shape,
    reduced_literal_entry::{self as literal, ActionProof, Backing, Stage, stored},
    writer_resources::{EffectKind, WriterEffect, WriterScope},
};
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::program::compact::recipes::Recipe;
use crate::native_artifact::program::compact_invocation::production_work::{Expr, WorkDag};
use mech_engine::native_artifact::{NativeCollectionPrimitive as Primitive, NativeProgramArtifactPlan};
use std::{collections::BTreeMap, sync::Arc};

pub(in crate::native_artifact::program::compact::checked_entry) enum Certificate {
    Literal(literal::Candidate),
    Stored(stored::Candidate),
    Full(Box<Full>),
}

fn verify_capacity_request(
    actions: &[Recipe], result: RowVersion, requested: mech_engine::native_artifact::NativeMatchValue,
) -> Result<(), NativeCompileError> {
    match actions.get(result.at as usize) {
        Some(Recipe::Buffer { operation: Primitive::SequenceWithCapacity, operands, output })
            if matches!(operands.as_ref(), [_, capacity] if *capacity == requested)
                && *output == result.value => Ok(()),
        _ => Err(invalid("prepared allocation changed its certified capacity request")),
    }
}

impl Certificate {
    pub(super) fn admit(shape: &Shape<'_, '_>, planning: &Planning) -> Option<ProductionEntry> {
        let mut dag = WorkDag::default();
        let writer = if let Ok(writer) = literal::derive(shape, &mut dag, planning) {
            Self::Literal(writer)
        } else {
            dag = WorkDag::default();
            Self::Stored(stored::derive(shape, &mut dag, planning).ok()?)
        };
        if let Self::Literal(proof) = &writer {
            let collapsed = proof.writer.scopes.iter().find(|scope| scope.source == proof.empty_tokens.iteration)?;
            if dag.constant_value(collapsed.active) != Some(0) {
                return None;
            }
            if proof.writer.scopes.iter().any(|scope| matches!(scope.domain,
                super::writer_resources::VisitDomain::PerAncestorVisit(ancestor) if ancestor == collapsed.source)) {
                return None;
            }
        }
        Some(ProductionEntry {
            dag,
            source: Source::Writer(Arc::new(writer)),
        })
    }

    pub(super) fn complete(writer: Full, dag: WorkDag) -> ProductionEntry {
        ProductionEntry { dag, source: Source::Writer(Arc::new(Self::Full(Box::new(writer)))) }
    }

    fn backing(&self) -> &BTreeMap<u32, Backing> {
        match self {
            Self::Literal(writer) => &writer.backing,
            Self::Stored(writer) => &writer.backing,
            Self::Full(writer) => &writer.backing,
        }
    }

    fn scopes(&self) -> &[WriterScope] {
        match self {
            Self::Literal(writer) => &writer.writer.scopes,
            Self::Stored(writer) => &writer.writer.scopes,
            Self::Full(_) => &[],
        }
    }

    fn collapsed_scope(&self) -> Option<WriterScope> {
        let Self::Literal(proof) = self else { return None };
        self.scopes().iter().find(|scope| scope.source == proof.empty_tokens.iteration).copied()
    }

    fn physical_scope(&self, scope: Option<u32>) -> Option<u32> {
        if let Self::Full(writer) = self {
            return scope.and_then(|id| writer.collapsed_scopes.get(&id).copied().unwrap_or(Some(id)));
        }
        match self.collapsed_scope() {
            Some(collapsed) if scope == Some(collapsed.source) => collapsed.parent,
            _ => scope,
        }
    }

    fn physical_scopes(&self) -> impl Iterator<Item = WriterScope> + '_ {
        let collapsed = self.collapsed_scope().map(|scope| scope.source);
        self.scopes().iter().copied().filter(move |scope| Some(scope.source) != collapsed)
            .map(|mut scope| {
                scope.parent = self.physical_scope(scope.parent);
                scope
            })
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn striped_index(&self) -> Option<super::StripedIndexProof> {
        let Self::Full(proof) = self else { return None };
        proof.striped_index
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn prepared_scan(&self) -> Option<&super::PreparedScan> {
        let Self::Full(proof) = self else { return None };
        proof.prepared_scan()
    }

    pub(in crate::native_artifact::program::compact::checked_entry) fn history_packets(
        &self,
    ) -> std::collections::BTreeMap<u32, (usize, crate::native_artifact::compact_runtime::HistoryLayout)> {
        match self {
            Self::Full(proof) => proof.history_packets(),
            Self::Literal(_) | Self::Stored(_) => Default::default(),
        }
    }

    pub fn owns_backing(&self) -> bool {
        !self.backing().is_empty()
    }

    pub fn publication(&self) -> RowVersion {
        match self {
            Self::Literal(writer) => writer.result.row,
            Self::Stored(writer) => writer.writer.result.row,
            Self::Full(writer) => writer.publication.returned().row,
        }
    }

    fn scope_bindings(&self) -> BTreeMap<u32, (usize, usize, Option<u32>)> {
        match self {
            Self::Full(writer) => writer.scopes.clone(),
            _ => self.physical_scopes().map(|scope| {
                (scope.source, (scope.header as usize, scope.latch as usize, scope.parent))
            }).collect(),
        }
    }

    pub fn scope_at(&self, header: u32) -> Option<u32> {
        match self {
            Self::Full(writer) => writer.scopes.iter().find_map(|(&id, &(entry, _, _))| (entry == header as usize).then_some(id)),
            _ => self.physical_scopes().find(|scope| scope.header == header).map(|scope| scope.source),
        }
    }

    pub fn empty_allocations(&self) -> impl Iterator<Item = (Option<u32>, RowFact)> + '_ {
        let reduced = match self {
            Self::Literal(proof) => Some((None, proof.empty_tokens.initial)),
            _ => None,
        };
        let actions = self.actions().iter().filter_map(|(site, action)| {
            let Self::Full(_) = self else { return None };
            let (ActionProof::Allocate { result } | ActionProof::AllocateObserved { result, .. }) = action
                else { return None };
            Some((self.backing().get(site)?.scope, *result))
        });
        reduced.into_iter().chain(actions)
    }

    pub fn observed_request(&self, site: u32) -> bool {
        matches!(self.actions().get(&site), Some(ActionProof::AllocateObserved { .. }))
    }

    fn effects(&self) -> &[WriterEffect] {
        match self {
            Self::Literal(writer) => &writer.writer.effects,
            Self::Stored(writer) => &writer.writer.effects,
            Self::Full(writer) => &writer.effects,
        }
    }

    pub fn direct_writables(
        &self,
    ) -> impl Iterator<Item = (u32, Option<u32>, u8, Expr)> + '_ {
        let writer = self.effects().iter().filter_map(|effect| {
            if !matches!(effect.kind, EffectKind::Reserve { .. }
                | EffectKind::AppendByte { .. } | EffectKind::AppendLe { .. })
            {
                return None;
            }
            Some((effect.site, self.physical_scope(effect.scope), u8::try_from(effect.current.kind.element_bytes()?).ok()?,
                effect.copy_bytes?))
        });
        let managed = self.actions().iter().filter_map(move |(&site, action)| {
            if let ActionProof::Collection { cursor, stage: Stage::Push, finished, copy_bytes: Some(copy), .. } = action
                && let Self::Full(writer) = self
                && writer.scopes.contains_key(cursor)
            {
                let width = u8::try_from(finished.kind.element_bytes()?).ok()?;
                return Some((site, Some(*cursor), width, *copy));
            }
            let (row, copy) = match action {
                ActionProof::Replace { row, copy_bytes, .. }
                | ActionProof::ReplaceWithinExtent { row, copy_bytes, .. }
                    if matches!(self, Self::Full(_)) || row.kind == crate::native_artifact::CompactPortKind::U8 => (row, copy_bytes),
                ActionProof::Reserve { row, copy_bytes, .. }
                | ActionProof::AppendElement { row, copy_bytes, .. } => (row, copy_bytes),
                _ => return None,
            };
            let scope = self.physical_scope(self.backing().get(&site)?.scope);
            Some((site, scope, u8::try_from(row.kind.element_bytes()?).ok()?, *copy))
        });
        writer.chain(managed)
    }

    pub fn spans(&self) -> impl Iterator<Item = SourceSpan> + '_ {
        let assembled = match self {
            Self::Full(writer) => writer.assembled.as_slice(),
            _ => &[],
        };
        self.effects().iter().filter_map(|effect| {
            let EffectKind::AppendSpan { source, start, count } = effect.kind else { return None };
            Some(SourceSpan {
                site: effect.site,
                scope: self.physical_scope(effect.scope),
                previous: effect.current.row,
                payload: source.row.row,
                start,
                count,
                result: effect.result?.row,
                width: u8::try_from(effect.current.kind.element_bytes()?).ok()?,
                maximum_bytes: source.maximum_bytes,
                maximum_prefix_bytes: effect.copy_bytes?,
            })
        }).chain(assembled.iter().copied())
    }

    pub fn materialized_collections(&self) -> impl Iterator<Item = (u32, u32, Option<u32>, RowFact)> {
        self.actions().values().filter_map(|action| {
            let ActionProof::Collection { cursor, stage: Stage::Finish, finished, .. } = action else {
                return None;
            };
            let (header, parent) = match self {
                Self::Full(writer) => {
                    let &(header, _, parent) = writer.scopes.get(cursor)?;
                    (u32::try_from(header).ok()?, parent)
                }
                _ => {
                    let scope = self.physical_scopes().find(|scope| scope.source == *cursor)?;
                    (scope.header, scope.parent)
                }
            };
            Some((*cursor, header, parent, *finished))
        })
    }

    fn actions(&self) -> &BTreeMap<u32, ActionProof> {
        match self {
            Self::Literal(writer) => &writer.actions,
            Self::Stored(writer) => &writer.actions,
            Self::Full(writer) => &writer.actions,
        }
    }

    pub fn sites(
        &self,
        actions: &[Recipe],
        plan: &NativeProgramArtifactPlan,
    ) -> Result<LoopSites, NativeCompileError> {
        for (&site, backing) in self.backing() {
            if let Some(ActionProof::AllocateObserved { result, requested }) = self.actions().get(&site) {
                verify_capacity_request(actions, result.row, *requested)?;
            }
            verify_buffer_recipe(
                actions,
                site,
                backing.source,
                backing.payload,
                backing.result,
            )?;
        }
        for effect in self.effects() {
            let (operation, expected) = match effect.kind {
                EffectKind::Reserve { additional, .. } => (Primitive::SequenceReserve,
                    vec![effect.current.row.value, additional]),
                EffectKind::AppendByte { byte } => (Primitive::SequenceAppend,
                    vec![effect.current.row.value, byte]),
                EffectKind::AppendLe { word, count } => (Primitive::SequenceAppendLeBytes,
                    vec![effect.current.row.value, word, count]),
                EffectKind::AppendSpan { source, start, count } => (Primitive::SequenceAppendSublist,
                    vec![effect.current.row.value, source.row.row.value, start, count]),
                EffectKind::Read { .. } => continue,
            };
            if !matches!(actions.get(effect.site as usize),
                Some(Recipe::Buffer { operation: actual, operands, output })
                    if *actual == operation && operands.as_ref() == expected.as_slice()
                        && Some(*output) == effect.result.map(|row| row.row.value))
            {
                return Err(invalid("prepared writer changed the exact certified effect operands"));
            }
        }
        let cycles = self.scope_bindings();
        let allocations = self.empty_allocations().map(|(_, row)| row.row.at)
            .chain(self.materialized_collections().map(|(_, header, _, _)| header)).collect();
        let mut sites = LoopSites::production(cycles, plan.blocks().len(), allocations)?;
        if let Some(collapsed) = self.collapsed_scope() {
            sites.collapsed_scopes.insert(collapsed.source, collapsed.parent);
        }
        if let Self::Literal(proof) = self {
            let facts = plan.facts();
            for &site in &proof.empty_tokens.inactive_edges {
                let (no, yes) = facts.boolean_branch_edges(site, proof.empty_tokens.guard)
                    .filter(|(no, yes)| no != yes)
                    .ok_or_else(|| invalid("literal traversal changed its certified token branch"))?;
                sites.inactive_branches.insert(site, (no, yes));
            }
        }
        use crate::native_artifact::program::codegen::numeric_words::has_linear_order;
        let action_reads = self.actions().iter().filter_map(|(&site, action)| {
            let (row, result, selector) = match action {
                ActionProof::Read { row, result, selector, .. }
                | ActionProof::SpanRead { row, result, selector, .. } => (row, result, *selector),
                _ => return None,
            };
            Some((site, *row, selector, result.value))
        });
        let writer_reads = self.effects().iter().filter_map(|effect| {
            let EffectKind::Read { selector, .. } = effect.kind else {
                return None;
            };
            let mech_engine::native_artifact::NativeIterationAction::LibraryCall { output, .. } =
                plan.blocks()[effect.site as usize].action()
            else {
                return None;
            };
            Some((effect.site, effect.current, selector, *output))
        });
        for (site, row, selector, output) in action_reads.chain(writer_reads) {
            let schema = plan.values()[row.row.value.get() as usize].definition().body();
            let width = row.kind.element_bytes().and_then(|width| u8::try_from(width).ok())
                .ok_or_else(|| invalid("writer read lacks a scalar element width"))?;
            let read = SourceRead {
                site,
                scope: self.physical_scope(plan.blocks()[site as usize].iteration()),
                row: row.row,
                selector: RowVersion { value: selector, at: site },
                output,
                width,
                linear: has_linear_order(schema),
                fixed_initialized: None,
                initialized_selector: None,
            };
            read.verify_recipe(actions)?;
            if super::super::production_marks::indexed_read(site).is_none()
                || sites.reads.insert(site, read).is_some()
            {
                return Err(invalid("writer read lacks one production site identity"));
            }
        }
        if let Self::Full(writer) = self {
            sites.inactive_branches = writer.inactive_branches.clone();
            sites.collapsed_scopes = writer.collapsed_scopes.clone();
            for (&site, action) in &writer.actions {
                if let ActionProof::MappedElement { cursor, input, element } = action {
                    let width = input.kind.element_bytes().and_then(|width| u8::try_from(width).ok())
                        .ok_or_else(|| invalid("mapped element has no scalar storage width"))?;
                    sites.bind_collection_read(plan, site, *cursor, input.row.value, *element, width)?;
                    continue;
                }
                let ActionProof::Collection { cursor, collection, stage: Stage::Push, finished, .. } = action
                else { continue };
                let builder = &plan.collections()[*collection as usize];
                if builder.push() != site
                    || builder.generators() != [*cursor]
                    || builder.output() != finished.row.value
                    || builder.finish() != finished.row.at
                    || !matches!(plan.blocks()[site as usize].action(),
                        mech_engine::native_artifact::NativeIterationAction::CollectionPush { collection: actual, .. }
                            if actual == collection)
                {
                    return Err(invalid("selected builder changed its certified push or result"));
                }
            }
            for &(read, incoming) in &writer.indexed {
                if let Some(incoming) = incoming {
                    read.verify_replacement(actions, incoming)?;
                    if sites.replacements.insert(read.site, read).is_some() {
                        return Err(invalid("complete writer selected the same replacement twice"));
                    }
                } else {
                    read.verify_recipe(actions)?;
                    if sites.reads.insert(read.site, read).is_some() {
                        return Err(invalid("complete writer selected the same read twice"));
                    }
                }
            }
        }
        for (&site, action) in self.actions() {
            let (row, result, selector, maximum) = match action {
                ActionProof::Replace { row, result, selector, maximum_selector, .. } => {
                    (row, result, *selector, Some(*maximum_selector))
                }
                ActionProof::ReplaceWithinExtent { row, result, selector, .. } => {
                    (row, result, *selector, None)
                }
                _ => continue,
            };
            if sites.replacements.contains_key(&site)
                || !matches!(self, Self::Full(_)) && row.kind != crate::native_artifact::CompactPortKind::U8
            {
                continue;
            }
            let width = row.kind.element_bytes().and_then(|width| u8::try_from(width).ok())
                .filter(|width| matches!(width, 1 | 2 | 4 | 8))
                .ok_or_else(|| invalid("prepared indexed replacement lacks its scalar width"))?;
            let Some(Recipe::Buffer {
                operation: mech_engine::native_artifact::NativeCollectionPrimitive::MatrixIndexedReplace,
                operands, ..
            }) = actions.get(site as usize) else {
                return Err(invalid("prepared indexed replacement lost its original operation"));
            };
            let &[_, word, _] = operands.as_ref() else {
                return Err(invalid("prepared indexed replacement changed its source packet"));
            };
            let schema = plan.values()[row.row.value.get() as usize].definition().body();
            let read = SourceRead {
                site,
                scope: self.physical_scope(plan.blocks()[site as usize].iteration()),
                row: row.row,
                selector: RowVersion { value: selector, at: site },
                output: result.row.value,
                width,
                linear: has_linear_order(schema),
                fixed_initialized: None,
                initialized_selector: maximum.and_then(|maximum| {
                    super::super::production_reads::InitializedSelector::prove(1, maximum, row.extent.minimum)
                }),
            };
            read.verify_replacement(actions, word)?;
            if super::super::production_marks::indexed_read(site).is_none() {
                return Err(invalid("prepared indexed replacement lacks its selected identity"));
            }
            sites.replacements.insert(site, read);
        }
        sites.scalar_appends.extend(self.effects().iter().filter_map(|effect| {
            matches!(effect.kind, EffectKind::AppendByte { .. } | EffectKind::AppendLe { .. })
                .then_some(effect.site)
        }));
        if let Self::Full(_) = self {
            for (&site, action) in self.actions() {
                let ActionProof::AppendElement { row, result, element, .. } = action else { continue };
                let Some(width @ (1 | 2 | 4 | 8)) = row.kind.element_bytes() else { continue };
                if row.kind != result.kind {
                    return Err(invalid("prepared append changed its row type"));
                }
                sites.bind_element_append(actions, site, SourceAppend {
                    scope: self.physical_scope(plan.blocks()[site as usize].iteration()),
                    row: row.row.value,
                    element: element.value,
                    output: result.row.value,
                    width: u8::try_from(width).map_err(|_| invalid("append width overflows"))?,
                })?;
            }
        }
        sites.direct_writables.extend(self.direct_writables().map(|(site, ..)| site));
        sites.retirements.extend(self.spans().map(|span| span.site));
        sites.retirements.extend(sites.reads.keys().copied());
        sites.retirements.extend(sites.replacements.keys().copied());
        sites.retirements.extend(self.actions().iter().filter_map(|(&site, action)| {
            (!matches!(action, ActionProof::Inactive { .. })).then_some(site)
        }));
        Ok(sites)
    }

    pub fn budgets(&self, dag: &mut WorkDag) -> Result<BTreeMap<u32, Loop>, NativeCompileError> {
        if let Self::Full(writer) = self {
            return Ok(writer.budgets.clone());
        }
        self.physical_scopes().map(|scope| {
            let budget = scope.budget(dag)
                .ok_or_else(|| invalid("stored/literal scope lost its active and terminal bound"))?;
            Ok((scope.source, budget))
        }).collect()
    }

    pub fn report(&self) -> serde_json::Value {
        use serde_json::json;
        let (source, actions, certificate) = match self {
            Self::Literal(proof) => (
                "closed_stored_literal_writer",
                proof.actions.len(),
                json!(proof),
            ),
            Self::Stored(proof) => ("closed_stored_writer", proof.actions.len(), json!(proof)),
            Self::Full(proof) => return proof.report(),
        };
        serde_json::json!({
            "whole_entry": {
                "source_certificate": source,
                "selected_code": "pending",
                "scopes": self.scopes().len(),
                "reachable_actions": actions,
            },
            "production_writer": certificate,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_engine::native_artifact::NativeMatchValue;
    use serde::de::value::{Error, U32Deserializer};

    #[test]
    fn scalar_append_requires_the_certified_operands_and_result_once() {
        let [row, element, output, other] = [0, 1, 2, 3].map(|ordinal| {
            // SAFETY: the values are local identities in a synthetic recipe.
            unsafe { NativeMatchValue::from_build_owned_image_reader(U32Deserializer::<Error>::new(ordinal)) }
                .unwrap()
        });
        let mut sites = LoopSites::production(BTreeMap::from([(1, (0, 2, None))]), 3, Default::default()).unwrap();
        let expected = SourceAppend { scope: Some(1), row, element, output, width: 8 };
        let recipe = |operation, row, element, output| Recipe::Buffer {
            operation, operands: Box::new([row, element]), output,
        };
        let append = Primitive::SequenceAppend;
        for wrong in [
            recipe(Primitive::SequenceReserve, row, element, output),
            recipe(append, other, element, output),
            recipe(append, row, other, output),
            recipe(append, row, element, other),
        ] {
            assert!(sites.bind_element_append(&[wrong], 0, expected).is_err());
        }
        let actions = [recipe(append, row, element, output)];
        assert!(sites.bind_element_append(&actions, 0, SourceAppend { width: 0, ..expected }).is_err());
        assert!(!sites.scalar_append(0));
        sites.bind_element_append(&actions, 0, expected).unwrap();
        assert!(sites.scalar_append(0));
        assert!(sites.bind_element_append(&actions, 0, expected).is_err());
    }

    #[test]
    fn observed_allocation_requires_the_original_request_and_result() {
        let [element, requested, value, other] = [0, 1, 2, 3].map(|ordinal| {
            // SAFETY: These ordinals only identify words in this local recipe.
            unsafe { NativeMatchValue::from_build_owned_image_reader(U32Deserializer::<Error>::new(ordinal)) }
                .unwrap()
        });
        let result = RowVersion { at: 0, value };
        let verify = |operation, capacity, output| {
            let recipe = Recipe::Buffer { operation, operands: Box::new([element, capacity]), output };
            verify_capacity_request(&[recipe], result, requested).is_ok()
        };
        assert!(verify(Primitive::SequenceWithCapacity, requested, value));
        assert!(!verify(Primitive::SequenceWithCapacity, other, value));
        assert!(!verify(Primitive::SequenceWithCapacity, requested, other));
        assert!(!verify(Primitive::SequenceReserve, requested, value));
    }
}
