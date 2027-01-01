//! Bind the match caller's current input to its sampled boundary controllers.

use super::super::match_blocks::Geometry;
use super::{
    ActionProof, Backing, Missing, Planning, Region, Shape, Site, VisitDomain, WorkDag,
    WriterScope, backing_requests, cover_actions, cover_sampling, samplers_with_parent, tail,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    owner: u32,
    boundary: Option<u32>,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    geometry: &Geometry,
    boundary: Option<u32>,
) -> Result<Certificate, Missing> {
    let bad = (
        geometry.header,
        "match sampling requires the actual boundary controller and its sampled children",
    );
    let owner = geometry.iteration;
    let current = boundary.unwrap_or(owner);
    let mut scopes = Vec::new();
    if let Some(id) = boundary {
        let proof = geometry
            .searches
            .iter()
            .find(|entry| entry.iteration == id && entry.parent == owner)
            .ok_or(bad)?;
        let span = tail(shape, id).ok_or(bad)?;
        if (span.header(), span.latch(), span.parent()) != (proof.header, proof.latch, Some(owner))
        {
            return Err(bad);
        }
        scopes.push(WriterScope {
            source: id,
            header: proof.header,
            latch: proof.latch,
            parent: Some(owner),
            active: dag.constant(proof.active_visits),
            terminal: dag.constant(proof.terminal_visits),
            domain: VisitDomain::PerActivation,
        });
    }
    let samplers = samplers_with_parent(plan, Some(current));
    if samplers.is_empty() {
        return Err(bad);
    }
    let mut actions = BTreeMap::new();
    cover_sampling(
        shape,
        dag,
        plan,
        samplers,
        geometry.input,
        &mut scopes,
        &mut actions,
    )?;
    let regions: Vec<_> = scopes.iter().map(|scope| scope.source).collect();
    if boundary.is_none() {
        for &child in plan.decisions.keys().chain(plan.reductions.keys()) {
            if let Some(scope) = tail(shape, child).filter(|scope| scope.parent() == Some(owner))
                && !regions.contains(&child)
            {
                return Err((
                    scope.header(),
                    "match sample must reduce and transport its current owned row",
                ));
            }
        }
    }
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&regions)),
        &mut actions,
    )
    .map_err(|(site, _)| (site, "match sampling has an uncovered action or scope"))?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        owner,
        boundary,
        scopes,
        actions,
        backing,
    })
}
