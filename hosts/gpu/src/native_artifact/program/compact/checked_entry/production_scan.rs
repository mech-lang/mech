//! A scan may enter physical selection after its source obligations close.

use super::{
    invalid,
    nested_table::{ScanInventory, ScanVisits},
    production_entry::{ProductionEntry, RowFact, RowVersion, Source, verify_buffer_recipe},
    production_spans::SourceSpan,
    provenance::LoopSites,
    resources::production::{Loop, Visits},
};
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::program::compact::recipes::Recipe;
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use std::{collections::BTreeMap, sync::Arc};

pub(super) struct ScanCertificate {
    inventory: ScanInventory,
}

impl ScanCertificate {
    pub fn admit(inventory: ScanInventory) -> Option<ProductionEntry> {
        if inventory.source_gap().is_some() {
            return None;
        }
        let dag = inventory.graph.as_ref()?.clone();
        Some(ProductionEntry {
            dag,
            source: Source::Scan(Arc::new(Self { inventory })),
        })
    }

    pub fn owns_backing(&self) -> bool {
        self.inventory.ownership.owns_backing()
    }

    pub fn publication(&self) -> Option<RowVersion> {
        self.inventory.publication()
    }

    pub fn scope_at(&self, header: u32) -> Option<u32> {
        self.inventory.loops.iter().find(|scope| scope.header == header).map(|scope| scope.id)
    }

    pub fn materialized_collections(&self) -> impl Iterator<Item = (u32, u32, Option<u32>, RowFact)> {
        self.inventory.materialized_collections()
    }

    pub fn spans(&self) -> impl Iterator<Item = SourceSpan> + '_ {
        self.inventory.spans()
    }

    pub fn sites(
        &self,
        actions: &[Recipe],
        blocks: usize,
    ) -> Result<LoopSites, NativeCompileError> {
        for obligation in &self.inventory.ownership.buffer_calls {
            verify_buffer_recipe(actions, obligation.site, obligation.source, obligation.payload, obligation.result)?;
        }
        let cycles = self.inventory.loops.iter().map(|scope| {
            (scope.id, (scope.header as usize, scope.latch as usize, scope.parent))
        }).collect();
        let allocations = self.materialized_collections().map(|(_, header, _, _)| header).collect();
        LoopSites::production(cycles, blocks, allocations)
    }

    pub fn budgets(&self, dag: &mut WorkDag) -> Result<BTreeMap<u32, Loop>, NativeCompileError> {
        self.inventory.loops.iter().map(|scope| {
            if scope.phase_certificate.as_ref().is_some_and(|phase| {
                phase.phase_visits.is_some() || phase.aggregate_parent.is_some()
            }) {
                return Err(invalid("selected scan phase awaits its activation binding"));
            }
            let visits = match scope.visits.ok_or_else(|| invalid("scan scope lost its visit bound"))? {
                ScanVisits::PerActivation { maximum } => Visits::PerActivation(dag.constant(maximum)),
                ScanVisits::WholeCall { expression } => Visits::WholeCall(expression),
            };
            Ok((scope.id, Loop { parent: scope.parent, visits }))
        }).collect()
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "whole_entry": {
                "source_certificate": "closed_row_scan",
                "selected_code": "pending",
                "scopes": self.inventory.loops.len(),
                "effects": self.inventory.effects.len(),
            },
        })
    }
}
