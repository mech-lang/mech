//! A scan may enter physical selection after its source obligations close.

use super::{
    invalid,
    nested_table::{ScanInventory, ScanVisits},
    production_entry::{ProductionEntry, Source},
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

    pub fn sites(
        &self,
        actions: &[Recipe],
        blocks: usize,
    ) -> Result<LoopSites, NativeCompileError> {
        for obligation in &self.inventory.ownership.buffer_calls {
            let site = obligation.site as usize;
            let Some(Recipe::Buffer { operands, output, .. }) = actions.get(site) else {
                return Err(invalid("prepared scan lost a certified buffer action"));
            };
            if *output != obligation.result.value
                || obligation.source.is_some_and(|row| operands.first() != Some(&row.value))
                || obligation.payload.is_some_and(|row| operands.get(1) != Some(&row.value))
            {
                return Err(invalid("prepared scan changed a certified current row binding"));
            }
        }
        let cycles = self.inventory.loops.iter().map(|scope| {
            (scope.id, (scope.header as usize, scope.latch as usize, scope.parent))
        }).collect();
        LoopSites::production(cycles, blocks)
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
