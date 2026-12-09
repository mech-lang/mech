//! Complete source coverage for the reduced sampled stored-block writer.

use super::super::{
    Planning,
    writer_resources::reduced_stored::{self, Resources},
};
use super::{ActionProof, Backing, Coverage, EntryShape, Missing, Shape, Site, cover_entry};
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super::super) struct Candidate {
    pub(in super::super) writer: Resources,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
) -> Result<Candidate, Missing> {
    let miss = (
        shape.plan().entry(),
        "expected one stored child and its sampled outer traversal",
    );
    let mut choices = plan.stored_writers.iter();
    let (&child, store) = choices.next().ok_or(miss)?;
    if choices.next().is_some() {
        return Err(miss);
    }
    let mut writer = reduced_stored::derive(shape, dag, child, store)?;
    let entry = EntryShape {
        root: writer.root,
        input_port: writer.input_port,
        result: writer.result,
        scopes: &mut writer.scopes,
        effects: &writer.effects,
        inactive_edges: &[],
    };
    let Coverage { actions, backing } = cover_entry(shape, dag, plan, entry, BTreeMap::new())?;
    Ok(Candidate {
        writer,
        actions,
        backing,
    })
}
