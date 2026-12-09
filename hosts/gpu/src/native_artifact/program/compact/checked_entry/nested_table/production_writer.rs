//! Carry the writer's source rows and scope bounds into normal selection.

use super::super::{
    invalid,
    production_entry::{ProductionEntry, RowFact, Source, verify_buffer_recipe},
    provenance::LoopSites,
    resources::production::{Loop, Visits},
};
use super::{
    Planning, Shape,
    reduced_literal_entry::{self as literal, Backing, stored},
    writer_resources::{VisitDomain, WriterScope},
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

    pub fn empty_allocation(&self) -> Option<RowFact> {
        match self {
            Self::Literal(proof) => Some(proof.empty_tokens.initial),
            Self::Stored(_) => None,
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
        let allocations = self.empty_allocation().map(|row| row.row.at).into_iter().collect();
        LoopSites::production(cycles, blocks, allocations)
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
