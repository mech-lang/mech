//! Carry the writer's source rows and scope bounds into normal selection.

use super::super::{
    invalid,
    production_entry::{ProductionEntry, RowFact, RowVersion, Source, verify_buffer_recipe},
    production_spans::SourceSpan,
    provenance::LoopSites,
    resources::production::{Loop, Visits},
};
use super::{
    Planning, Shape,
    reduced_literal_entry::{self as literal, ActionProof, Backing, Stage, stored},
    writer_resources::{EffectKind, VisitDomain, WriterScope},
};
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::program::compact::recipes::Recipe;
use crate::native_artifact::program::compact_invocation::production_work::{Op, WorkDag};
use std::{collections::BTreeMap, sync::Arc};

pub(in crate::native_artifact::program::compact::checked_entry) enum Certificate {
    Literal(literal::Candidate),
    Stored(stored::Candidate),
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
        Some(ProductionEntry {
            dag,
            source: Source::Writer(Arc::new(writer)),
        })
    }

    fn backing(&self) -> &BTreeMap<u32, Backing> {
        match self {
            Self::Literal(writer) => &writer.backing,
            Self::Stored(writer) => &writer.backing,
        }
    }

    fn scopes(&self) -> &[WriterScope] {
        match self {
            Self::Literal(writer) => &writer.writer.scopes,
            Self::Stored(writer) => &writer.writer.scopes,
        }
    }

    pub fn owns_backing(&self) -> bool {
        !self.backing().is_empty()
    }

    pub fn publication(&self) -> RowVersion {
        match self {
            Self::Literal(writer) => writer.result.row,
            Self::Stored(writer) => writer.writer.result.row,
        }
    }

    pub fn scope_at(&self, header: u32) -> Option<u32> {
        self.scopes().iter().find(|scope| scope.header == header).map(|scope| scope.source)
    }

    pub fn empty_allocation(&self) -> Option<RowFact> {
        match self {
            Self::Literal(proof) => Some(proof.empty_tokens.initial),
            Self::Stored(_) => None,
        }
    }

    pub fn spans(&self) -> impl Iterator<Item = SourceSpan> + '_ {
        let effects = match self {
            Self::Literal(writer) => &writer.writer.effects,
            Self::Stored(writer) => &writer.writer.effects,
        };
        effects.iter().filter_map(|effect| {
            let EffectKind::AppendSpan { source, start, count } = effect.kind else { return None };
            Some(SourceSpan {
                site: effect.site,
                scope: effect.scope,
                previous: effect.current.row,
                payload: source.row.row,
                start,
                count,
                result: effect.result?.row,
                width: u8::try_from(effect.current.kind.element_bytes()?).ok()?,
                maximum_bytes: source.maximum_bytes,
                maximum_prefix_bytes: effect.copy_bytes?,
            })
        })
    }

    pub fn materialized_collections(&self) -> impl Iterator<Item = (u32, u32, Option<u32>, RowFact)> {
        self.actions().values().filter_map(|action| {
            let ActionProof::Collection { cursor, stage: Stage::Finish, finished, .. } = action else {
                return None;
            };
            let scope = self.scopes().iter().find(|scope| scope.source == *cursor)?;
            Some((scope.source, scope.header, scope.parent, *finished))
        })
    }

    fn actions(&self) -> &BTreeMap<u32, ActionProof> {
        match self {
            Self::Literal(writer) => &writer.actions,
            Self::Stored(writer) => &writer.actions,
        }
    }

    pub fn sites(
        &self,
        actions: &[Recipe],
        blocks: usize,
    ) -> Result<LoopSites, NativeCompileError> {
        for (&site, backing) in self.backing() {
            verify_buffer_recipe(
                actions,
                site,
                backing.source,
                backing.payload,
                backing.result,
            )?;
        }
        let cycles = self
            .scopes()
            .iter()
            .map(|scope| {
                (
                    scope.source,
                    (scope.header as usize, scope.latch as usize, scope.parent),
                )
            })
            .collect();
        let allocations = self.empty_allocation().map(|row| row.row.at).into_iter()
            .chain(self.materialized_collections().map(|(_, header, _, _)| header)).collect();
        let mut sites = LoopSites::production(cycles, blocks, allocations)?;
        sites.retirements.extend(self.actions().iter().filter_map(|(&site, action)| {
            (!matches!(action, ActionProof::Inactive { .. })).then_some(site)
        }));
        Ok(sites)
    }

    pub fn budgets(&self, dag: &mut WorkDag) -> Result<BTreeMap<u32, Loop>, NativeCompileError> {
        self.scopes()
            .iter()
            .map(|scope| {
                let maximum = dag
                    .binary(Op::Add, scope.active, scope.terminal)
                    .ok_or_else(|| {
                        invalid("stored/literal scope lost its active and terminal bound")
                    })?;
                let visits = match scope.domain {
                    VisitDomain::PerActivation => Visits::PerActivation(maximum),
                    VisitDomain::WholeCall => Visits::WholeCall(maximum),
                    VisitDomain::PerAncestorActivation(scope) => Visits::PerAncestorActivation { scope, visits: maximum },
                };
                Ok((
                    scope.source,
                    Loop {
                        parent: scope.parent,
                        visits,
                    },
                ))
            })
            .collect()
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
