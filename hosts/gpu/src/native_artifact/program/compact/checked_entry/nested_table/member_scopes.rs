//! Reuse local phase and header certificates in both entry resource domains.

use super::{Planning, shapes::Initializer};
use serde::Serialize;

#[derive(Clone, Serialize)]
pub(super) struct Scope {
    pub maximum: u64,
    pub phase_visits: Option<Vec<u64>>,
    pub aggregate_parent: Option<u32>,
}

impl Scope {
    fn local(maximum: u64) -> Self {
        Self {
            maximum,
            phase_visits: None,
            aggregate_parent: None,
        }
    }

    fn correlated(visits: &[u64]) -> Option<Self> {
        Some(Self {
            maximum: *visits.iter().max()?,
            phase_visits: Some(visits.to_vec()),
            aggregate_parent: None,
        })
    }

    fn initializer(init: &Initializer, visits: &[u64]) -> Option<Self> {
        Some(Self {
            maximum: init.visits.checked_add(1)?,
            phase_visits: Some(visits.to_vec()),
            aggregate_parent: None,
        })
    }
}

pub(super) fn derive(proofs: &Planning, id: u32) -> Option<Scope> {
    if let Some(row) = proofs
        .phases
        .values()
        .filter_map(|result| result.as_ref().ok())
        .flat_map(|phase| &phase.rows)
        .find(|row| row.initializer.cursor == id)
    {
        return Scope::initializer(&row.initializer, &row.visits);
    }
    if let Some(proof) = proofs
        .huffman_lengths
        .values()
        .find(|proof| proof.initializer.cursor == id)
    {
        return Scope::initializer(&proof.initializer, &proof.initializer_visits);
    }
    if let Some(proof) = proofs
        .huffman_starts
        .values()
        .find(|proof| proof.initializer.cursor == id)
    {
        return Some(Scope::local(proof.initializer.visits.checked_add(1)?));
    }
    for (&header, proof) in proofs
        .header_runs
        .iter()
        .filter_map(|(id, proof)| Some((id, proof.as_ref().ok()?)))
    {
        if let Some(row) = proof.initializers.iter().find(|row| row.cursor == id) {
            let maximum = row.visits.checked_add(1)?;
            let visits = proof
                .visits
                .iter()
                .map(|&v| if v == 0 { 0 } else { maximum })
                .collect::<Vec<_>>();
            return Scope::initializer(row, &visits);
        }
        if proof.search.iteration == id {
            let mut scope = Scope::correlated(&proof.search.visits_per_header)?;
            scope.aggregate_parent = Some(header);
            return Some(scope);
        }
    }
    if let Some(proof) = proofs.phase_gathers.get(&id).and_then(|p| p.as_ref().ok()) {
        return Scope::correlated(&proof.visits);
    }
    if let Some(proof) = proofs.huffman_trees.get(&id).and_then(|p| p.as_ref().ok()) {
        return Scope::correlated(&proof.visits);
    }
    if let Some(sort) = proofs.phase_sorts.get(&id) {
        return Some(Scope {
            maximum: sort.visits,
            phase_visits: sort.visits_by_gap.clone(),
            aggregate_parent: None,
        });
    }
    if let Some(proof) = proofs.huffman_lengths.get(&id) {
        return Scope::correlated(&proof.visits);
    }
    if let Some(proof) = proofs
        .huffman_lengths
        .values()
        .find(|proof| proof.clamp.tail == id)
    {
        return Some(Scope::local(proof.clamp.maximum_visits));
    }
    if let Some(proof) = proofs.huffman_widths.get(&id) {
        return Scope::correlated(&proof.visits);
    }
    if let Some(proof) = proofs
        .huffman_widths
        .values()
        .find(|proof| proof.symbols.tail == id)
    {
        return Some(Scope::local(proof.symbols.visits));
    }
    if let Some(proof) = proofs.huffman_starts.get(&id) {
        return Scope::correlated(&proof.visits);
    }
    if let Some(proof) = proofs.huffman_canonical.get(&id) {
        return Scope::correlated(&proof.visits);
    }
    if let Some(proof) = proofs.huffman_trims.get(&id) {
        return Some(Scope::local(proof.visits));
    }
    if let Some(proof) = proofs.header_runs.get(&id).and_then(|p| p.as_ref().ok()) {
        return Scope::correlated(&proof.visits);
    }
    if let Some(proof) = proofs.header_precode.get(&id) {
        return Scope::correlated(&proof.visits);
    }
    if let Some(proof) = proofs.header_prices.get(&id) {
        return Some(Scope::local(proof.visits));
    }
    let phase = proofs.phases.get(&id)?.as_ref().ok()?;
    Some(Scope::local(phase.body_visits))
}
