//! Locate uncovered full-entry actions using the typed local writer proofs.

use super::{
    Action, Branch, CompactPortKind, Loop, Primitive, Shape, Term,
    latest_write::Place,
    level6_scopes,
    reduced_literal_entry::{ActionProof, InitializerBudget, Stage, cover_counted_initializer, frame_or_scalar, loop_action},
    scanned_cursor::induction::resources::{scan_rows, scan_selectors, scan_values::Transport},
    shapes::Site,
    writer_resources::{JoinedPublication, ReadBound, WriterEffect, current_length_guard},
};
use super::super::{
    production_entry::{RowExtent, RowFact, RowVersion},
    production_spans::SourceSpan,
};
use crate::native_artifact::program::compact_invocation::production_work::{Op, WorkDag};
use mech_engine::native_artifact::{NativeCollectionSource, NativeMatchValue};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Coverage<'a> {
    actions: BTreeMap<Site, &'a ActionProof>,
    writer: BTreeMap<Site, &'a WriterEffect>,
    publications: BTreeSet<Site>,
    code_tables: BTreeMap<u32, Option<u64>>,
    code_spans: BTreeMap<Site, (SourceSpan, RowFact)>,
    token_resets: BTreeMap<Site, &'a super::match_blocks::Reset>,
    token_selectors: BTreeMap<Site, u64>,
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

    pub(super) fn matched_codes(&mut self, geometry: &'a super::match_blocks::Geometry) {
        self.token_resets.insert(geometry.reset.site, &geometry.reset);
        for read in geometry.writers.values().filter_map(|result| result.as_ref().ok())
            .flat_map(|writer| &writer.coded_reads)
        {
            let extent = Some(read.initialized);
            let known = self.code_tables.entry(read.collection).or_insert(extent);
            if *known != extent {
                *known = None;
            }
        }
    }

    pub(super) fn token_selectors(&mut self, selectors: BTreeMap<Site, u64>) {
        self.token_selectors.extend(selectors);
    }

    pub(super) fn assembled_codes(&mut self, span: SourceSpan, result: RowFact) {
        self.code_spans.insert(span.site, (span, result));
    }

    pub(super) fn publication(&mut self, publication: &'a JoinedPublication) {
        self.writer(core::slice::from_ref(&publication.optional_byte));
        self.publications.insert(publication.returned.row.at);
    }

    pub(super) fn report(
        &self, shape: &Shape<'_, '_>, scopes: &level6_scopes::Coverage, dag: &mut WorkDag,
        phase_reads: &BTreeSet<Site>, phase_writes: &BTreeMap<Site, (CompactPortKind, u64)>,
    ) -> serde_json::Value {
        let mut covered = 0;
        let mut missing = Vec::new();
        let mut by_operation = BTreeMap::new();
        let mut current_rows = BTreeMap::new();
        let mut capacity_actions = BTreeMap::new();
        let rows = Transport::new(shape);
        let zero_actions = zero_initializers(dag, &rows, &self.actions);
        let mut computed_actions = BTreeMap::new();
        let mut computed_rows = Vec::new();
        for (&collection, &length) in &self.code_tables {
            let Some(length) = length else { continue };
            let Some(builder) = shape.plan().collections().get(collection as usize) else { continue };
            if self.actions.contains_key(&builder.finish()) || zero_actions.contains_key(&builder.finish()) {
                continue;
            }
            let &[iteration] = builder.generators() else { continue };
            let Loop::Collection(cursor) = &shape.plan().iterations()[iteration as usize] else { continue };
            let NativeCollectionSource::U64Range(range) = cursor.source() else { continue };
            let Ok(kind) = super::super::collection::verify_builder(shape.plan(), collection) else { continue };
            if !scopes.covers(iteration) {
                continue;
            }
            let Some(bytes) = kind.element_bytes().and_then(|width| length.checked_mul(width)) else { continue };
            let extent = dag.constant(length);
            let finished = RowFact {
                row: RowVersion { value: builder.output(), at: builder.finish() },
                kind,
                extent: RowExtent {
                    exact: Some(extent), minimum: length, upper: extent, reservation: None,
                },
            };
            computed_rows.push(finished);
            for (at, stage) in [(range.prepare(), Stage::Prepare), (builder.begin(), Stage::Begin),
                (cursor.body(), Stage::Element), (builder.push(), Stage::Push), (builder.finish(), Stage::Finish)] {
                computed_actions.insert(at, ActionProof::Collection {
                    cursor: iteration, collection, stage, finished,
                    copy_bytes: matches!(stage, Stage::Push).then(|| dag.constant(bytes)),
                });
            }
        }
        let mut known = BTreeMap::<u32, Option<RowFact>>::new();
        for fact in self.actions.values().copied().chain(zero_actions.values()).filter_map(action_result)
            .chain(self.writer.values().filter_map(|effect| effect.result))
            .chain(computed_rows)
            .chain(self.code_spans.values().map(|(_, row)| *row))
            .chain(self.token_resets.values().flat_map(|reset| [reset.seed, reset.result]))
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
                    || self.writer.contains_key(&site) || zero_actions.contains_key(&site) || computed_actions.contains_key(&site)
                    || self.code_spans.contains_key(&site) || self.token_resets.contains_key(&site)
                    || match action {
                        Action::Initialize { iteration } | Action::Latch { iteration } => {
                            scopes.covers(*iteration) && loop_action(shape, site, *iteration).is_some()
                        }
                        _ => frame_or_scalar(shape, site).is_some(),
                    }
            };
            if proved {
                covered += 1;
            } else if !complete && let Some(proof) = RowAction::derive(dag, &rows, &known, site, phase_reads, phase_writes, self.token_selectors.get(&site).copied()) {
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
            "computed_actions": computed_actions, "code_spans": self.code_spans, "token_resets": self.token_resets,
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
    PhaseRead,
    PhaseReplacement { maximum_copy_bytes: u64 },
}

impl RowAction {
    fn derive(
        dag: &mut WorkDag, rows: &Transport<'_, '_>, known: &BTreeMap<u32, RowFact>, site: Site,
        phase_reads: &BTreeSet<Site>, phase_writes: &BTreeMap<Site, (CompactPortKind, u64)>,
        token_selector: Option<u64>,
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
            let phase = match template.primitive() {
                Primitive::MatrixScalarAccess if phase_reads.contains(&site) => Some(SelectorBound::PhaseRead),
                Primitive::MatrixIndexedReplace => phase_writes.get(&site).and_then(|&(kind, maximum_copy_bytes)| {
                    (current.row.kind == kind && scan_rows::kind(shape, *output) == Some(kind))
                        .then_some(SelectorBound::PhaseReplacement { maximum_copy_bytes })
                }),
                _ => None,
            };
            let initialized = token_selector.map(|maximum| scan_selectors::Range { minimum: 1, maximum })
                .or_else(|| scan_selectors::range(rows, selector, site, None))
                .filter(|range| range.minimum > 0 && range.maximum <= current.row.extent.minimum)
                .map(SelectorBound::Initialized);
            Some(phase.or(initialized).or_else(|| {
                current_length_guard(shape, site, row, selector).map(SelectorBound::CurrentLength)
            })?)
        } else {
            None
        };
        Some(Self { current, result: RowVersion { value: *output, at: site }, selector, bound })
    }
}
