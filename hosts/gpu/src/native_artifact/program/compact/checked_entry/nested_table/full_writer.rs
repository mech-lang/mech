//! Complete source certificate for the joined literal, stored and match writer.
use super::super::super::{
    production_entry::RowVersion,
    production_reads::{InitializedSelector, SourceRead},
    production_spans::SourceSpan,
    resources::production::{Loop, Visits},
};
use super::super::{
    Missing, Shape,
    writer_action_coverage::{Assessment, SelectorBound},
    cursor_progress::sliding::history::{EpochHistory, PreparedScan},
    writer_scope_coverage,
    reduced_literal_entry::{ActionProof, Backing, backing_requests_with},
    writer_resources::{WriterEffect, publication::Publication},
};
use crate::native_artifact::program::{
    codegen::numeric_words::has_linear_order,
    compact_invocation::production_work::{Op, WorkDag},
};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeIterationAction as Action,
    NativeMatchValue as Value,
};
use std::collections::BTreeMap;

pub(in crate::native_artifact::program::compact::checked_entry) struct Full {
    pub(super) scopes: BTreeMap<u32, (usize, usize, Option<u32>)>,
    pub(super) budgets: BTreeMap<u32, Loop>,
    pub(super) actions: BTreeMap<u32, ActionProof>,
    pub(super) effects: Vec<WriterEffect>,
    pub(super) backing: BTreeMap<u32, Backing>,
    pub(super) indexed: Vec<(SourceRead, Option<Value>)>,
    pub(super) assembled: Vec<SourceSpan>,
    pub(super) collapsed_scopes: BTreeMap<u32, Option<u32>>,
    pub(super) inactive_branches: BTreeMap<u32, (u32, u32)>,
    epoch_histories: BTreeMap<u32, EpochHistory>,
    pub(super) striped_index: Option<super::super::StripedIndexProof>,
    pub(super) publication: Publication,
}

impl Full {
    pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn derive(
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        coverage: &writer_scope_coverage::Coverage,
        mut assessment: Assessment,
        publication: Publication,
    ) -> Result<Self, Missing> {
        let plan = shape.plan();
        let returned = publication.returned().row;
        if !assessment.complete() || !coverage.uncovered(shape).is_empty() {
            return Err((
                plan.entry(),
                "full writer has unproved source actions or scopes",
            ));
        }
        if !matches!(plan.outputs(), [port] if port.value() == returned.value)
            || !matches!(assessment.actions.get(&returned.at), Some(ActionProof::PublicResult(row)) if *row == returned)
            || assessment
                .actions
                .values()
                .filter(|action| matches!(action, ActionProof::PublicResult(_)))
                .count()
                != 1
        {
            return Err((returned.at, "full writer lacks an exact joined publication"));
        }
        let source_scopes = plan.iterations().iter().enumerate().map(|(id, scope)| {
            let scope = scope.as_ref();
            (id as u32, (scope.header(), scope.latch(), scope.parent()))
        }).collect();
        let source_parents = super::super::super::loop_regions::source_parents(plan, source_scopes)
            .map_err(|reason| (plan.entry(), reason))?;
        let collapsed_scopes = coverage.terminal_scopes.clone();
        let physical = |scope: Option<u32>| {
            scope.and_then(|id| collapsed_scopes.get(&id).copied().unwrap_or(Some(id)))
        };
        let mut budgets = BTreeMap::new();
        let mut scopes = BTreeMap::new();
        for (id, mut budget) in coverage.active_budgets() {
            if collapsed_scopes.contains_key(&id) {
                continue;
            }
            let source = plan.iterations()[id as usize].as_ref();
            if source.parent() != budget.parent
                || matches!(budget.visits, Visits::PerAncestorActivation { scope, .. } | Visits::PerAncestorVisit { scope, .. } if collapsed_scopes.contains_key(&scope))
            {
                return Err((
                    source.header(),
                    "full writer scope changed its activation parent",
                ));
            }
            let parent = source_parents.get(&id)
                .ok_or((source.header(), "certified writer scope has no reachable backedge"))?;
            budget.parent = physical(*parent);
            if let Visits::PerAncestorActivation { scope, visits } | Visits::PerAncestorVisit { scope, visits } = budget.visits {
                let mut ancestors = std::iter::successors(budget.parent, |id| {
                    physical(source_parents.get(id).copied().flatten())
                });
                if !ancestors.by_ref().take(source_parents.len()).any(|id| id == scope) {
                    let enclosing = plan.iterations().get(scope as usize)
                        .ok_or((source.header(), "writer phase budget names an unknown ancestor"))?.as_ref();
                    if source_parents.get(&scope).copied().map(physical) != Some(budget.parent)
                        || !shape.facts.lexical_ancestor(Some(scope), source.parent())
                        || shape.facts.strictly_dominates(enclosing.header(), source.header()) != Ok(true)
                    {
                        return Err((source.header(), "writer phase budget lost its source ancestor"));
                    }
                    // This terminal loop is a natural sibling of its lexical
                    // ancestor. Its visits are a subset of one lexical activation,
                    // so the former aggregate also bounds each selected entry.
                    budget.visits = Visits::PerActivation(visits);
                }
            }
            scopes.insert(
                id,
                (
                    source.header() as usize,
                    source.latch() as usize,
                    budget.parent,
                ),
            );
            budgets.insert(id, budget);
        }
        if budgets.values().any(|budget| {
            budget
                .parent
                .is_some_and(|parent| !budgets.contains_key(&parent))
        }) {
            return Err((plan.entry(), "full writer scope lost its physical parent"));
        }

        let striped_index = assessment.striped_index();
        let epoch_histories = assessment.take_epoch_histories();
        let mut actions = assessment.actions;
        actions.extend(assessment.capacity_actions);
        let mut inactive_branches = BTreeMap::new();
        for action in actions.values() {
            if let ActionProof::AllocateObserved { result, requested } = action {
                let at = result.row.at;
                if !matches!(shape.action(at), Action::LibraryCall { template, operands, output }
                    if template.primitive() == Primitive::SequenceWithCapacity
                    && operands.get(1) == Some(requested) && *output == result.row.value)
                {
                    return Err((at, "conditional allocation lost its original request"));
                }
            }
            let ActionProof::Inactive { guard } = action else {
                continue;
            };
            let (_, no, yes) = shape
                .branch(*guard)
                .filter(|(_, no, yes)| no != yes)
                .ok_or((*guard, "full writer inactive branch lost its original edge"))?;
            inactive_branches.insert(*guard, (no, yes));
        }
        let mut indexed = Vec::new();
        for (site, proof) in assessment.current_rows {
            let Some(selector) = proof.selector else {
                actions.insert(
                    site,
                    ActionProof::Length {
                        row: proof.current.row,
                        result: proof.result,
                    },
                );
                continue;
            };
            let row = proof.current.row;
            let Some(width) = row
                .kind
                .element_bytes()
                .and_then(|width| u8::try_from(width).ok())
            else {
                return Err((
                    site,
                    "full writer indexed access has no scalar element width",
                ));
            };
            let Some(bound) = proof.bound else {
                return Err((
                    site,
                    "full writer indexed access has no current selector bound",
                ));
            };
            let incoming = match shape.action(site) {
                Action::LibraryCall {
                    template, operands, ..
                } if template.primitive() == Primitive::MatrixIndexedReplace => {
                    operands.get(1).copied()
                }
                _ => None,
            };
            let initialized_selector = match &bound {
                SelectorBound::Initialized(range) => {
                    InitializedSelector::prove(range.minimum, range.maximum, row.extent.minimum)
                }
                _ => None,
            };
            let fixed_initialized = row
                .extent
                .exact
                .and_then(|extent| dag.constant_value(extent))
                .filter(|&initialized| initialized == row.extent.minimum);
            let schema = plan.values()[row.row.value.get() as usize]
                .definition()
                .body();
            indexed.push((
                SourceRead {
                    site,
                    scope: physical(shape.scope(site)),
                    row: row.row,
                    selector: RowVersion {
                        value: selector,
                        at: site,
                    },
                    output: proof.result.value,
                    width,
                    linear: has_linear_order(schema),
                    fixed_initialized,
                    initialized_selector,
                },
                incoming,
            ));
            if incoming.is_some() {
                let copy_bytes = match bound {
                    SelectorBound::PhaseReplacement { maximum_copy_bytes } => {
                        dag.constant(maximum_copy_bytes)
                    }
                    _ => {
                        let width = dag.constant(u64::from(width));
                        dag.binary(Op::Multiply, row.extent.upper, width)
                            .ok_or((site, "full writer replacement copy bounds overflow"))?
                    }
                };
                actions.insert(
                    site,
                    ActionProof::ReplaceWithinExtent {
                        row,
                        result: super::super::super::production_entry::RowFact {
                            row: proof.result,
                            ..row
                        },
                        selector,
                        maximum_selector: row.extent.upper,
                        copy_bytes,
                    },
                );
            }
        }

        let effects = assessment.writer.into_values().collect::<Vec<_>>();
        let assembled = assessment
            .code_spans
            .values()
            .map(|(span, _)| *span)
            .collect::<Vec<_>>();
        let other_backings = assembled
            .iter()
            .map(|span| {
                (
                    span.site,
                    Some(span.previous),
                    span.result,
                    Some(span.payload),
                )
            })
            .chain(
                assessment
                    .token_resets
                    .values()
                    .map(|reset| (reset.site, Some(reset.source), reset.result.row, None)),
            );
        let backing = backing_requests_with(shape, &effects, &actions, other_backings)?;
        Ok(Self {
            scopes,
            budgets,
            actions,
            effects,
            backing,
            indexed,
            assembled,
            collapsed_scopes,
            inactive_branches,
            striped_index,
            epoch_histories,
            publication,
        })
    }

    pub(super) fn prepared_scan(&self) -> Option<&PreparedScan> {
        let mut scans = self.epoch_histories.values().filter_map(|epoch| epoch.prepared_scan.as_ref());
        let scan = scans.next()?;
        scans.next().is_none().then_some(scan)
    }

    pub(super) fn history_packets(&self) -> BTreeMap<u32, (usize, crate::native_artifact::compact_runtime::HistoryLayout)> {
        self.epoch_histories.values().flat_map(EpochHistory::packet_headers).collect()
    }

    pub(super) fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "whole_entry": {
                "source_certificate": "closed_joined_writer",
                "selected_code": "pending",
                "scopes": self.scopes.len(),
                "terminal_scopes": self.collapsed_scopes,
                "row_actions": self.actions.len(),
                "writer_effects": self.effects.len(),
                "indexed_actions": self.indexed.len(),
            },
            "epoch_histories": self.epoch_histories,
            "publication": self.publication,
        })
    }
}
