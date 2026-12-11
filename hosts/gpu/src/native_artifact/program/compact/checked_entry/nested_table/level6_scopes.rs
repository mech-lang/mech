//! Collect the Level 6 writer's typed scope budgets without flattening phase visits.
use super::{
    Decision, Planning, Shape, match_blocks::Geometry, member_scopes,
    writer_resources::{VisitDomain, WriterScope},
};
use super::super::resources::production::{Loop, Visits};
use crate::native_artifact::program::compact_invocation::production_work::{Op, WorkDag};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Serialize)]
pub(super) struct Coverage {
    scopes: BTreeMap<u32, Loop>,
    conflicts: BTreeSet<u32>,
    inactive: BTreeMap<u32, u32>,
    empty_token_edges: BTreeSet<u32>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    constant_false_edges: BTreeSet<u32>,
    pub(super) terminal_scopes: BTreeMap<u32, Option<u32>>,
}

impl Coverage {
    pub(super) fn include(
        &mut self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        scopes: impl IntoIterator<Item = WriterScope>,
    ) {
        for scope in scopes {
            let Some(source) = shape.plan().iterations().get(scope.source as usize) else {
                self.conflicts.insert(scope.source);
                continue;
            };
            let source = source.as_ref();
            if (scope.header, scope.latch, scope.parent) != (source.header(), source.latch(), source.parent())
                || matches!(scope.domain, VisitDomain::PerAncestorVisit(ancestor)
                    if !shape.facts.lexical_ancestor(Some(ancestor), scope.parent))
            {
                self.conflicts.insert(scope.source);
                continue;
            }
            self.record(scope.source, scope.budget(dag));
        }
    }

    pub(super) fn correlate_fills(
        &mut self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        fill: &super::level6_progress::fill::Fill,
    ) {
        let Some(joined) = fill.whole_call(dag) else {
            self.conflicts.insert(fill.scopes[0].source);
            return;
        };
        for local in fill.scopes {
            if self.scopes.get(&local.source).copied() != local.budget(dag) {
                self.conflicts.insert(local.source);
                return;
            }
        }
        for local in fill.scopes {
            self.scopes.remove(&local.source);
        }
        self.include(shape, dag, joined);
    }

    /// Preserve stronger phase-correlated budgets supplied by existing proofs.
    pub(super) fn include_counted(
        &mut self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        id: u32,
        length: u64,
    ) {
        if self.covers(id) {
            return;
        }
        let cursor = shape.plan().iterations()[id as usize].as_ref();
        let scope = WriterScope {
            source: id,
            header: cursor.header(),
            latch: cursor.latch(),
            parent: cursor.parent(),
            active: dag.constant(length),
            terminal: dag.constant(1),
            domain: VisitDomain::PerActivation,
        };
        self.include(shape, dag, [scope]);
    }

    pub(super) fn include_terminal(
        &mut self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        child: u32,
        parent: u32,
        visits: u64,
    ) {
        let entry = shape.plan().iterations()[child as usize].as_ref();
        self.record(child, (entry.parent() == Some(parent)).then(|| Loop {
            parent: Some(parent),
            visits: Visits::PerAncestorActivation { scope: parent, visits: dag.constant(visits) },
        }));
    }

    pub(super) fn include_match(&mut self, shape: &Shape<'_, '_>, dag: &mut WorkDag, geometry: &Geometry) {
        let terminal = dag.constant(1);
        self.include(shape, dag, [WriterScope {
            source: geometry.iteration,
            header: geometry.header,
            latch: geometry.latch,
            parent: None,
            active: geometry.active_blocks,
            terminal,
            domain: VisitDomain::WholeCall,
        }]);
        for boundary in &geometry.searches {
            let active = dag.constant(boundary.active_visits);
            let terminal = dag.constant(boundary.terminal_visits);
            self.include(shape, dag, [WriterScope {
                source: boundary.iteration,
                header: boundary.header,
                latch: boundary.latch,
                parent: Some(boundary.parent),
                active,
                terminal,
                domain: VisitDomain::PerActivation,
            }]);
        }
    }

    pub(super) fn include_match_writers(
        &mut self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        geometry: &Geometry,
    ) {
        let Some(tokens) = &geometry.token_budget else { return };
        let terminal = dag.constant(1);
        // The disjoint literal gaps share the block's full-quad budget.
        // Every gap can also take one partial or empty terminal visit.
        let Some(quads) = dag.with_constant(Op::FloorDivide, geometry.block_bytes, 4)
        else { return };
        for writer in geometry.writers.values().filter_map(|result| result.as_ref().ok()) {
            self.include(shape, dag, [WriterScope {
                source: writer.iteration,
                header: writer.header,
                latch: writer.latch,
                parent: Some(geometry.iteration),
                active: tokens.per_block_tokens,
                terminal,
                domain: VisitDomain::PerActivation,
            }]);
            if let Some(run) = shape.plan().iterations().get(writer.literal_run as usize) {
                let run = run.as_ref();
                self.include(shape, dag, [WriterScope {
                    source: writer.literal_run,
                    header: run.header(),
                    latch: run.latch(),
                    parent: Some(writer.iteration),
                    active: quads,
                    terminal: tokens.per_block_literal_runs,
                    domain: VisitDomain::PerAncestorVisit(geometry.iteration),
                }]);
            }
            for read in &writer.coded_reads {
                let Some(collection) = shape.plan().collections().get(read.collection as usize)
                else { continue };
                let &[cursor] = collection.generators() else { continue };
                let Some(generator) = shape.plan().iterations().get(cursor as usize)
                else { continue };
                let generator = generator.as_ref();
                let active = dag.constant(read.initialized);
                self.include(shape, dag, [WriterScope {
                    source: cursor,
                    header: generator.header(),
                    latch: generator.latch(),
                    parent: Some(geometry.iteration),
                    active,
                    terminal,
                    domain: VisitDomain::PerActivation,
                }]);
            }
        }
    }

    pub(super) fn include_phases(&mut self, shape: &Shape<'_, '_>, dag: &mut WorkDag, planning: &Planning) {
        for (id, source) in shape.plan().iterations().iter().enumerate() {
            let id = id as u32;
            let Some(member) = member_scopes::derive(planning, id) else { continue };
            let parent = source.as_ref().parent();
            let visits = phase_visits(dag, shape, planning, parent, &member);
            self.record(id, visits.map(|visits| Loop { parent, visits }));
        }
    }

    pub(super) fn include_writer_members(
        &mut self,
        shape: &Shape<'_, '_>,
        dag: &mut WorkDag,
        planning: &Planning,
    ) {
        let mut local = |id, maximum| {
            if self.scopes.contains_key(&id) {
                return;
            }
            let limit = shape.plan().iterations().get(id as usize).map(|iteration| Loop {
                parent: iteration.as_ref().parent(),
                visits: Visits::PerActivation(dag.constant(maximum)),
            });
            self.record(id, limit);
        };

        for (&id, decision) in &planning.decisions {
            if let Decision::Certified(proof) = decision {
                local(id, proof.work.total_visits);
                if let Some(visits) = proof.initializer.visits.checked_add(1) {
                    local(proof.initializer.cursor, visits);
                }
            }
        }
        for (&id, proof) in &planning.reductions {
            if let Ok(proof) = proof {
                local(id, proof.visits());
            }
        }
        for (&id, proof) in &planning.tallies {
            if let Ok(proof) = proof {
                local(id, proof.visits);
                if let Some(visits) = proof.initializer.visits.checked_add(1) {
                    local(proof.initializer.cursor, visits);
                }
            }
        }
        for (&id, proof) in &planning.header_length_writers {
            local(id, proof.maximum_visits);
        }
        for (&id, proof) in &planning.header_item_writers {
            local(id, proof.maximum_visits);
        }
    }

    /// The checked literal caller's token count is zero for the current carried
    /// row. Only scopes entirely behind its positive coded-token test are dead.
    pub(super) fn include_inactive_literal(
        &mut self,
        shape: &Shape<'_, '_>,
        parent: u32,
        proof: &super::literal_terminal::Prefix,
    ) {
        let Some(guard) = proof.inactive_coded_branch else { return };
        self.include_inactive_edge(shape, Some(parent), guard);
    }

    pub(super) fn include_inactive_edge(
        &mut self,
        shape: &Shape<'_, '_>,
        parent: Option<u32>,
        guard: u32,
    ) {
        if shape.scope(guard) != parent {
            return;
        }
        for (id, source) in shape.plan().iterations().iter().enumerate() {
            let source = source.as_ref();
            // A child header is in its own activation. Verify the parent's
            // entry edge and the child's only ways into the header separately.
            let inactive_parent = source.parent()
                .is_some_and(|parent| self.inactive.get(&parent) == Some(&guard));
            let starts_under_guard = source.parent() == parent
                && shape.true_edge_precedes(guard, source.initialize());
            if (inactive_parent || starts_under_guard)
                && shape.facts.predecessors(source.header()).is_ok_and(|edges| {
                    edges.len() == 2 && edges.contains(&source.initialize()) && edges.contains(&source.latch())
                })
            {
                self.inactive.insert(id as u32, guard);
            }
        }
    }

    pub(super) fn include_empty_tokens(&mut self, shape: &Shape<'_, '_>, proof: &super::reduced_literal_entry::EmptyTokens) {
        self.empty_token_edges.extend(proof.inactive_edges.iter().copied());
        let scope = shape.plan().iterations()[proof.iteration as usize].as_ref();
        self.terminal_scopes.insert(proof.iteration, scope.parent());
    }

    fn record(&mut self, id: u32, value: Option<Loop>) {
        match value {
            Some(value) if self.scopes.get(&id).is_none_or(|previous| previous == &value) => {
                self.scopes.insert(id, value);
            }
            _ => {
                self.conflicts.insert(id);
            }
        }
    }

    pub(super) fn covers(&self, iteration: u32) -> bool {
        self.scopes.contains_key(&iteration) && !self.conflicts.contains(&iteration)
    }

    pub(super) fn include_false_comparison(&mut self, shape:&Shape<'_, '_>, edge:u32) {
        let Some((test,_,_))=shape.branch(edge) else{return};
        let Some([a,b])=super::huffman_tree::binary(shape,test,super::Op::U64Ge,edge) else{return};
        if let (Some(a),Some(b))=(shape.u64(a),shape.u64(b)) && a<b {
            self.constant_false_edges.insert(edge);
        }
    }

    pub(super) fn inactive_at(&self, shape: &Shape<'_, '_>, site: u32) -> Option<u32> {
        shape.scope(site).and_then(|scope| self.inactive.get(&scope).copied())
            .or_else(|| self.inactive.values().chain(&self.empty_token_edges).chain(&self.constant_false_edges)
                .copied().find(|&edge| shape.true_edge_precedes(edge, site)))
    }

    pub(super) fn active_budgets(&self) -> impl Iterator<Item = (u32, Loop)> + '_ {
        self.scopes.iter().filter_map(|(&id, &budget)| {
            (!self.inactive.contains_key(&id) && !self.conflicts.contains(&id)).then_some((id, budget))
        })
    }

    pub(super) fn uncovered(&self, shape: &Shape<'_, '_>) -> Vec<(u32, u32)> {
        shape.plan().iterations().iter().enumerate().filter_map(|(id, loop_)| {
            let id = id as u32;
            let header = loop_.as_ref().header();
            (shape.facts.is_reachable(header) != Ok(false)
                && !self.inactive.contains_key(&id)
                && (!self.scopes.contains_key(&id) || self.conflicts.contains(&id)))
                .then_some((id, header))
        }).collect()
    }
}

fn phase_visits(
    dag: &mut WorkDag,
    shape: &Shape<'_, '_>,
    planning: &Planning,
    parent: Option<u32>,
    member: &member_scopes::Scope,
) -> Option<Visits> {
    let phase = if let Some(aggregate) = member.aggregate_parent {
        (parent == Some(aggregate)).then_some(())?;
        shape.plan().iterations().get(aggregate as usize)?.as_ref().parent()
    } else {
        parent
    };
    if let Some(counts) = &member.phase_visits {
        let phase = phase?;
        let activation = member_scopes::derive(planning, phase)?;
        if counts.len() as u64 != activation.maximum
            || counts.iter().any(|&count| count > member.maximum)
        {
            return None;
        }
        let total = counts.iter().try_fold(0_u64, |sum, &count| sum.checked_add(count))?;
        return Some(Visits::PerAncestorActivation { scope: phase, visits: dag.constant(total) });
    }
    Some(match member.aggregate_parent {
        Some(aggregate) => Visits::PerAncestorActivation { scope: aggregate, visits: dag.constant(member.maximum) },
        None => Visits::PerActivation(dag.constant(member.maximum)),
    })
}
