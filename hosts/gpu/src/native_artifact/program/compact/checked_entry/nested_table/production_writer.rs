//! Carry the writer's source rows and scope bounds into normal selection.

use super::super::{
    invalid,
    production_entry::verify_buffer_recipe,
    provenance::LoopSites,
    resources::production::{Loop, Visits},
};
use super::{reduced_literal_entry::Candidate, writer_resources::VisitDomain};
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::program::compact::recipes::Recipe;
use crate::native_artifact::program::compact_invocation::production_work::{Op, WorkDag};
use std::collections::BTreeMap;

impl Candidate {
    pub fn owns_backing(&self) -> bool {
        !self.backing.is_empty()
    }

    pub fn sites(
        &self,
        actions: &[Recipe],
        blocks: usize,
    ) -> Result<LoopSites, NativeCompileError> {
        for (&site, backing) in &self.backing {
            verify_buffer_recipe(
                actions,
                site,
                backing.source,
                backing.payload,
                backing.result,
            )?;
        }
        let cycles = self
            .writer
            .scopes
            .iter()
            .map(|scope| {
                (
                    scope.source,
                    (scope.header as usize, scope.latch as usize, scope.parent),
                )
            })
            .collect();
        LoopSites::production(cycles, blocks)
    }

    pub fn budgets(&self, dag: &mut WorkDag) -> Result<BTreeMap<u32, Loop>, NativeCompileError> {
        self.writer
            .scopes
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
        serde_json::json!({
            "whole_entry": {
                "source_certificate": "closed_stored_literal_writer",
                "selected_code": "pending",
                "scopes": self.writer.scopes.len(),
                "reachable_actions": self.actions.len(),
            },
            "production_writer": self,
        })
    }
}
