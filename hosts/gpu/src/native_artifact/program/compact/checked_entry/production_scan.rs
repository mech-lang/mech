//! A scan may enter physical selection after its source obligations close.

use super::{
    invalid,
    nested_table::{PhaseInitialization, ScanInventory, ScanVisits},
    production_entry::{ProductionEntry, RowFact, RowVersion, Source, verify_buffer_recipe},
    production_spans::SourceSpan,
    provenance::LoopSites,
    resources::production::{Loop, Visits},
};
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::program::compact::recipes::Recipe;
use crate::native_artifact::program::compact_invocation::production_work::{Expr, WorkDag};
use mech_engine::native_artifact::NativeProgramArtifactPlan;
use std::{collections::BTreeMap, sync::Arc};

pub(super) struct ScanCertificate {
    inventory: ScanInventory,
    source_parents: BTreeMap<u32, Option<u32>>,
}

impl ScanCertificate {
    pub fn admit(inventory: ScanInventory, plan: &NativeProgramArtifactPlan) -> Option<ProductionEntry> {
        if inventory.source_gap().is_some() {
            return None;
        }
        let dag = inventory.graph.as_ref()?.clone();
        let facts = plan.facts();
        let mut graph = BTreeMap::new();
        for site in 0..u32::try_from(plan.blocks().len()).ok()? {
            if facts.is_reachable(site).ok()? {
                graph.insert(site, facts.successors(site).ok()?.into_iter().flatten().collect());
            }
        }
        let cuts = inventory.loops.iter()
            .map(|scope| (scope.id, (scope.header, scope.latch)))
            .collect();
        let source_parents = super::loop_regions::verify(plan.entry(), &graph, &cuts).ok()?.parents;
        let source_scopes = inventory.loops.iter().map(|scope| (scope.id, scope)).collect::<BTreeMap<_, _>>();
        for scope in &inventory.loops {
            let mut lexical = scope.parent;
            while lexical != source_parents[&scope.id] {
                // A loop in the terminal arm may execute after the enclosing
                // backedge is no longer reachable. Its source entry must
                // still come through each enclosing activation it exits.
                let ancestor = source_scopes.get(&lexical?)?;
                if !facts.strictly_dominates(ancestor.header, scope.header).ok()? {
                    return None;
                }
                lexical = ancestor.parent;
            }
        }
        Some(ProductionEntry {
            dag,
            source: Source::Scan(Arc::new(Self { inventory, source_parents })),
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

    pub fn materialized_collections(
        &self,
    ) -> impl Iterator<Item = (u32, u32, Option<u32>, RowFact, Option<&PhaseInitialization>)> {
        self.inventory.materialized_collections()
            .map(|(id, header, _, row, phase)| (id, header, self.source_parents[&id], row, phase))
    }

    pub fn spans(&self) -> impl Iterator<Item = SourceSpan> + '_ {
        self.inventory.spans()
    }

    pub fn direct_writables(&self) -> impl Iterator<Item = (u32, Option<u32>, u8, Expr, bool)> + '_ {
        self.inventory.direct_writables()
    }

    pub fn empty_allocations(&self) -> impl Iterator<Item = (Option<u32>, RowFact)> + '_ {
        self.inventory.empty_allocations()
    }

    pub fn sites(
        &self,
        actions: &[Recipe],
        plan: &NativeProgramArtifactPlan,
    ) -> Result<LoopSites, NativeCompileError> {
        for obligation in &self.inventory.ownership.buffer_calls {
            verify_buffer_recipe(actions, obligation.site, obligation.source, obligation.payload, obligation.result)?;
        }
        let certified_scopes = self.inventory.loops.iter().map(|scope| scope.id).collect::<std::collections::BTreeSet<_>>();
        let cycles = self.inventory.loops.iter().map(|scope| {
            (scope.id, (scope.header as usize, scope.latch as usize, self.source_parents[&scope.id]))
        }).collect();
        let allocations = self.materialized_collections().map(|(_, header, _, _, _)| header)
            .chain(self.empty_allocations().map(|(_, row)| row.row.at)).collect();
        let mut sites = LoopSites::production(cycles, plan.blocks().len(), allocations)?;
        for (site, _, _, _, scalar) in self.direct_writables() {
            sites.direct_writables.insert(site);
            if scalar {
                sites.scalar_appends.insert(site);
            }
        }
        // A scalar action or the exit edge of a loop can end the last use of
        // a carried row. The ordinary owner flow decides whether that happens;
        // selected validation still checks the exact owner and release path.
        let facts = plan.facts();
        for (site, block) in plan.blocks().iter().enumerate() {
            let site = u32::try_from(site).map_err(|_| invalid("scan retirement site overflows"))?;
            let reachable = facts.is_reachable(site).map_err(invalid)?;
            if reachable && block.iteration().is_none_or(|scope| certified_scopes.contains(&scope)) {
                sites.retirements.insert(site);
            }
        }
        for (replacement, word) in self.inventory.indexed_replacements(plan) {
            replacement.verify_replacement(actions, word)?;
            if super::production_marks::indexed_read(replacement.site).is_none()
                || sites.replacements.insert(replacement.site, replacement).is_some()
            {
                return Err(invalid("indexed replacement lacks one production site identity"));
            }
        }
        for (site, generator, source, element, width) in self.inventory.collection_reads() {
            use mech_engine::native_artifact::{NativeCollectionSource, NativeControlLoop, NativeIterationAction};
            let NativeControlLoop::Collection(cursor) = &plan.iterations()[generator as usize] else {
                return Err(invalid("production selected collection read lost its cursor"));
            };
            if !matches!(plan.blocks()[site as usize].action(), NativeIterationAction::CollectionElement { iteration } if *iteration == generator)
                || !matches!(cursor.source(), NativeCollectionSource::Value(value) if *value == source)
                || cursor.element() != Some(element)
                || !matches!(width, 1 | 2 | 4 | 8)
                || sites.collection_reads.insert(site, (generator, source, element, width)).is_some()
            {
                return Err(invalid("production collection read changed its current row or cursor"));
            }
        }
        for read in self.inventory.indexed_reads(plan) {
            read.verify_recipe(actions)?;
            if super::production_marks::indexed_read(read.site).is_none()
                || sites.reads.insert(read.site, read).is_some()
            {
                return Err(invalid("indexed read lacks one production site identity"));
            }
        }
        Ok(sites)
    }

    pub fn budgets(&self, dag: &mut WorkDag) -> Result<BTreeMap<u32, Loop>, NativeCompileError> {
        let scopes: BTreeMap<_, _> = self.inventory.loops.iter().map(|scope| (scope.id, scope)).collect();
        self.inventory.loops.iter().map(|scope| {
            let visits = match scope.visits.ok_or_else(|| invalid("scan scope lost its visit bound"))? {
                ScanVisits::PerActivation { maximum } => {
                    let phase = scope.phase_certificate.as_ref().filter(|phase| phase.maximum == maximum);
                    let shared = phase.and_then(|phase| phase.aggregate_parent);
                    let enclosing = if let Some(parent) = shared {
                        if scope.parent != Some(parent) {
                            return Err(invalid("shared scan visits lack their certified parent"));
                        }
                        scopes.get(&parent).and_then(|parent| parent.parent)
                    } else {
                        scope.parent
                    };
                    if let Some(phases) = phase.and_then(|phase| phase.phase_visits.as_ref()) {
                        let parent = enclosing.and_then(|id| scopes.get(&id)).ok_or_else(|| invalid("scan phase lacks its parent activation"))?;
                        let Some(ScanVisits::PerActivation { maximum: activations }) = parent.visits else {
                            return Err(invalid("scan phase parent requires a local visit bound"));
                        };
                        if phases.len() as u64 != activations || phases.iter().any(|&visits| visits > maximum) {
                            return Err(invalid("scan phase visits differ from the certified parent domain"));
                        }
                        let total = phases.iter().try_fold(0_u64, |sum, &visits| sum.checked_add(visits))
                            .ok_or_else(|| invalid("scan phase visit counts overflow"))?;
                        Visits::PerAncestorActivation { scope: parent.id, visits: dag.constant(total) }
                    } else if let Some(parent) = shared {
                        Visits::PerAncestorActivation { scope: parent, visits: dag.constant(maximum) }
                    } else {
                        Visits::PerActivation(dag.constant(maximum))
                    }
                }
                ScanVisits::WholeCall { expression } => Visits::WholeCall(expression),
            };
            Ok((scope.id, Loop { parent: self.source_parents[&scope.id], visits }))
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
