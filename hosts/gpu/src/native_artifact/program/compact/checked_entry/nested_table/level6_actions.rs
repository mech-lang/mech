//! Locate uncovered full-entry actions using the typed local writer proofs.

use super::{
    Action, Branch, Loop, Primitive, Shape, Term,
    latest_write::Place,
    level6_scopes,
    reduced_literal_entry::{ActionProof, InitializerBudget, Stage, cover_counted_initializer, frame_or_scalar, loop_action},
    scanned_cursor::induction::resources::{scan_rows, scan_selectors, scan_values::Transport},
    shapes::Site,
    writer_resources::{JoinedPublication, ReadBound, WriterEffect, current_length_guard},
};
use super::super::production_entry::{RowExtent, RowFact, RowVersion};
use crate::native_artifact::program::compact_invocation::production_work::{Op, WorkDag};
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
        let mut capacity_actions = BTreeMap::new();
        let rows = Transport::new(shape);
        let zero_actions = zero_initializers(dag, &rows, &self.actions);
        let mut known = BTreeMap::<u32, Option<RowFact>>::new();
        for fact in self.actions.values().copied().chain(zero_actions.values()).filter_map(action_result)
            .chain(self.writer.values().filter_map(|effect| effect.result))
        {
            let entry = known.entry(fact.row.value.get()).or_insert(Some(fact));
            if *entry != Some(fact) {
                *entry = None;
            }
        }
        let known = known.into_iter().filter_map(|(value, fact)| Some((value, fact?))).collect();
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
            } else if !complete && let Some(proof) = RowAction::derive(dag, &rows, &known, site) {
                current_rows.insert(site, proof);
                covered += 1;
            } else if !complete && let Some(proof) = capacity_action(dag, &rows, &known, site) {
                capacity_actions.insert(site, proof);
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
            "current_rows": current_rows, "zero_actions": zero_actions, "capacity_actions": capacity_actions,
        })
    }
}

fn capacity_action(
    dag: &mut WorkDag, rows: &Transport<'_, '_>, known: &BTreeMap<u32, RowFact>, site: Site,
) -> Option<ActionProof> {
    let shape = rows.shape;
    let Action::LibraryCall { template, operands, output } = shape.action(site) else { return None };
    let result = RowVersion { value: *output, at: site };
    match (template.primitive(), operands.as_ref()) {
        (Primitive::SequenceWithCapacity, &[element, amount]) => {
            let result = scan_rows::empty(dag, shape, result, element, amount)?;
            Some(ActionProof::Allocate { result })
        }
        (Primitive::SequenceReserve, &[value, amount]) => {
            let row = scan_rows::derive(dag, rows, RowVersion { value, at: site }, Place::value(value, site), known)?.row;
            let result = scan_rows::reserve(dag, shape, row, result, amount)?;
            let width = dag.constant(row.kind.element_bytes()?);
            let copy_bytes = dag.binary(Op::Multiply, row.extent.upper, width)?;
            Some(ActionProof::Reserve { row, result, copy_bytes })
        }
        _ => None,
    }
}

fn action_result(action: &ActionProof) -> Option<RowFact> {
    match action {
        ActionProof::Allocate { result } | ActionProof::Reserve { result, .. }
        | ActionProof::Replace { result, .. } | ActionProof::ReplaceWithinExtent { result, .. }
        | ActionProof::AppendElement { result, .. }
        | ActionProof::Collection { stage: Stage::Finish, finished: result, .. } => Some(*result),
        _ => None,
    }
}

fn zero_initializers(
    dag: &mut WorkDag,
    rows: &Transport<'_, '_>,
    known: &BTreeMap<Site, &ActionProof>,
) -> BTreeMap<Site, ActionProof> {
    let shape = rows.shape;
    let mut actions = BTreeMap::new();
    let mut scopes = Vec::new();
    for (id, builder) in shape.plan().collections().iter().enumerate() {
        if known.contains_key(&builder.finish()) {
            continue;
        }
        let &[generator] = builder.generators() else { continue };
        let Loop::Collection(cursor) = &shape.plan().iterations()[generator as usize] else { continue };
        let NativeCollectionSource::U64Range(range) = cursor.source() else { continue };
        let Term::Scalar(Branch::Jump(next)) = shape.term(builder.finish()) else { continue };
        let Some(kind) = scan_rows::kind(shape, builder.output()) else { continue };
        let limit = range.operands()[1];
        let Some(limits) = scan_selectors::range(rows, limit, range.prepare(), None) else { continue };
        let Some(initializer) = shape.bounded_zero_row(
            id, kind, builder.parent(), next, limit, limits.maximum,
        ) else { continue };
        let Some(inclusive) = initializer.yields.checked_sub(limits.maximum) else { continue };
        let Some(minimum) = limits.minimum.checked_add(inclusive) else { continue };
        let upper = dag.constant(initializer.yields);
        let budget = InitializerBudget {
            extent: RowExtent {
                exact: (minimum == initializer.yields).then_some(upper),
                minimum, upper, reservation: None,
            },
            visits: dag.constant(initializer.visits),
            copy_bytes: dag.constant(initializer.maximum_copy_bytes_per_push),
        };
        let mut local = BTreeMap::new();
        if cover_counted_initializer(shape, dag, &mut scopes, &mut local, &initializer, kind, budget).is_ok() {
            actions.extend(local);
        }
    }
    actions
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
    fn derive(
        dag: &mut WorkDag, rows: &Transport<'_, '_>, known: &BTreeMap<u32, RowFact>, site: Site,
    ) -> Option<Self> {
        let shape = rows.shape;
        let Action::LibraryCall { template, operands, output } = shape.action(site) else { return None };
        let (row, selector) = match (template.primitive(), operands.as_ref()) {
            (Primitive::SequenceLength, &[row]) => (row, None),
            (Primitive::MatrixScalarAccess, &[row, selector])
            | (Primitive::MatrixIndexedReplace, &[row, _, selector]) => (row, Some(selector)),
            _ => return None,
        };
        let current = scan_rows::derive(dag, rows, RowVersion { value: row, at: site },
            Place::value(row, site), known)?;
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
