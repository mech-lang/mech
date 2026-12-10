//! Locate uncovered full-entry actions using the typed local writer proofs.

use super::{
    Action, Branch, Loop, Primitive, Shape, Term,
    latest_write::Place,
    level6_scopes,
    reduced_literal_entry::{ActionProof, cover_initializer, frame_or_scalar, loop_action},
    scanned_cursor::induction::resources::{scan_rows, scan_selectors, scan_values::Transport},
    shapes::Site,
    writer_resources::{JoinedPublication, ReadBound, WriterEffect, current_length_guard},
};
use super::super::production_entry::RowVersion;
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use mech_engine::native_artifact::{NativeCollectionSource, NativeMatchValue};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Coverage<'a> {
    actions: BTreeMap<Site, &'a ActionProof>,
    writer: BTreeMap<Site, &'a WriterEffect>,
    publications: BTreeSet<Site>,
}

impl<'a> Coverage<'a> {
    pub(super) fn include(&mut self, actions: &'a BTreeMap<Site, ActionProof>) {
        self.actions.extend(actions.iter().map(|(&site, proof)| (site, proof)));
    }

    pub(super) fn include_many(
        &mut self,
        layers: impl IntoIterator<Item = &'a BTreeMap<Site, ActionProof>>,
    ) {
        for actions in layers {
            self.include(actions);
        }
    }

    pub(super) fn writer(&mut self, writer: &'a [WriterEffect]) {
        self.writer.extend(writer.iter().map(|effect| (effect.site, effect)));
    }

    pub(super) fn publication(&mut self, publication: &'a JoinedPublication) {
        self.writer(core::slice::from_ref(&publication.optional_byte));
        self.publications.insert(publication.returned.row.at);
    }

    pub(super) fn report(
        &self, shape: &Shape<'_, '_>, scopes: &level6_scopes::Coverage, dag: &mut WorkDag,
    ) -> serde_json::Value {
        let mut covered = 0;
        let mut missing = Vec::new();
        let mut by_operation = BTreeMap::new();
        let mut current_rows = BTreeMap::new();
        let mut zero_actions = BTreeMap::new();
        let mut zero_scopes = Vec::new();
        for (id, builder) in shape.plan().collections().iter().enumerate() {
            if self.actions.contains_key(&builder.finish()) {
                continue;
            }
            let &[generator] = builder.generators() else { continue };
            let Loop::Collection(cursor) = &shape.plan().iterations()[generator as usize] else { continue };
            let NativeCollectionSource::U64Range(range) = cursor.source() else { continue };
            let Term::Scalar(Branch::Jump(next)) = shape.term(builder.finish()) else { continue };
            let Some(kind) = scan_rows::kind(shape, builder.output()) else { continue };
            let Some(last) = shape.u64(range.operands()[1]) else { continue };
            let Some(initializer) = shape.zero_row(id, kind, builder.parent(), next, last) else { continue };
            let mut local = BTreeMap::new();
            if cover_initializer(shape, dag, &mut zero_scopes, &mut local, &initializer, kind).is_ok() {
                zero_actions.extend(local);
            }
        }
        let rows = Transport::new(shape);
        for (site, block) in shape.plan().blocks().iter().enumerate() {
            let site = site as Site;
            if shape.facts.is_reachable(site) != Ok(true) {
                continue;
            }
            let action = block.action();
            let complete = block.terminator() == Term::Scalar(Branch::Complete);
            let inactive = scopes.inactive_at(shape, site);
            let proved = inactive || if complete {
                self.publications.contains(&site)
            } else {
                self.actions.get(&site).is_some_and(|proof| !matches!(proof, ActionProof::Writer))
                    || self.writer.contains_key(&site) || zero_actions.contains_key(&site)
                    || match action {
                        Action::Initialize { iteration } | Action::Latch { iteration } => {
                            scopes.covers(*iteration) && loop_action(shape, site, *iteration).is_some()
                        }
                        _ => frame_or_scalar(shape, site).is_some(),
                    }
            };
            if proved {
                covered += 1;
            } else if !complete && let Some(proof) = RowAction::derive(dag, &rows, site) {
                current_rows.insert(site, proof);
                covered += 1;
            } else {
                let operation = match action {
                    Action::LibraryCall { template, .. } => format!("{:?}", template.primitive()),
                    _ if complete => "PublicResult".into(),
                    _ => format!("{action:?}").split([' ', '{', '(']).next().unwrap_or_default().to_owned(),
                };
                *by_operation.entry(operation.clone()).or_insert(0) += 1;
                missing.push(serde_json::json!({
                    "site": site, "operation": operation, "scope": block.iteration(), "source": block.origin(),
                }));
            }
        }
        serde_json::json!({
            "covered": covered, "uncovered": missing, "uncovered_by_operation": by_operation,
            "current_rows": current_rows, "zero_actions": zero_actions,
        })
    }
}

#[derive(Serialize)]
struct RowAction {
    current: scan_rows::Proof,
    result: RowVersion,
    selector: Option<NativeMatchValue>,
    bound: Option<SelectorBound>,
}

#[derive(Serialize)]
enum SelectorBound {
    Initialized(scan_selectors::Range),
    CurrentLength(ReadBound),
}

impl RowAction {
    fn derive(dag: &mut WorkDag, rows: &Transport<'_, '_>, site: Site) -> Option<Self> {
        let shape = rows.shape;
        let Action::LibraryCall { template, operands, output } = shape.action(site) else { return None };
        let (row, selector) = match (template.primitive(), operands.as_ref()) {
            (Primitive::SequenceLength, &[row]) => (row, None),
            (Primitive::MatrixScalarAccess, &[row, selector])
            | (Primitive::MatrixIndexedReplace, &[row, _, selector]) => (row, Some(selector)),
            _ => return None,
        };
        let current = scan_rows::derive(dag, rows, RowVersion { value: row, at: site },
            Place::value(row, site), &BTreeMap::new())?;
        let bound = if let Some(selector) = selector {
            let initialized = scan_selectors::range(rows, selector, site, None)
                .filter(|range| range.minimum > 0 && range.maximum <= current.row.extent.minimum)
                .map(SelectorBound::Initialized);
            Some(initialized.or_else(|| {
                current_length_guard(shape, site, row, selector).map(SelectorBound::CurrentLength)
            })?)
        } else {
            None
        };
        Some(Self { current, result: RowVersion { value: *output, at: site }, selector, bound })
    }
}
