//! Initialized row extents survive identity transport and successful indexed
//! replacement. Track the reached leaves and replacement results separately.

use super::{
    Action, CompactPortKind, Place, Primitive, Shape, Site, SourceValue as Value, WorkDag, WorkOp,
    admission, bound_scalar,
    scan_values::{Transport, available},
};
use crate::native_artifact::program::compact::checked_entry::production_entry::{
    RowExtent, RowFact, RowVersion,
};
use mech_core::{DimensionExpr, SchemaBody};
use mech_engine::native_artifact::{NativeCollectionSource, NativeControlLoop};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Proof {
    pub row: RowFact,
    pub alternatives: Vec<RowVersion>,
    pub replacements: Vec<RowVersion>,
}

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn kind(shape: &Shape<'_, '_>, value: Value) -> Option<CompactPortKind> {
    admission::LayoutDomain::UnsignedRows.row(
        shape
            .plan()
            .values()
            .get(value.get() as usize)?
            .definition()
            .body(),
    )
}

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn empty(
    graph: &mut WorkDag,
    shape: &Shape<'_, '_>,
    result: RowVersion,
    element: Value,
    amount: Value,
) -> Option<RowFact> {
    let kind = kind(shape, result.value)?;
    if shape.kind(element) != admission::element(kind) {
        return None;
    }
    let capacity = bound_scalar(graph, shape, amount, result.at, 0)?;
    Some(RowFact { row: result, kind, extent: exact(graph, 0, Some(capacity)) })
}

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn reserve(
    graph: &mut WorkDag,
    shape: &Shape<'_, '_>,
    source: RowFact,
    result: RowVersion,
    amount: Value,
) -> Option<RowFact> {
    if kind(shape, result.value) != Some(source.kind) || source.row.at != result.at {
        return None;
    }
    let additional = bound_scalar(graph, shape, amount, result.at, 0)?;
    let request = graph.binary(WorkOp::Add, source.extent.upper, additional)?;
    Some(RowFact {
        row: result,
        kind: source.kind,
        extent: RowExtent { reservation: Some(request), ..source.extent },
    })
}

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn derive(
    graph: &mut WorkDag,
    transport: &Transport<'_, '_>,
    row: RowVersion,
    start: Place,
    known: &BTreeMap<u32, RowFact>,
) -> Option<Proof> {
    let kind = kind(transport.shape, row.value)?;
    let proof = derive_field(graph, transport, kind, start, known)?;
    Some(Proof {
        row: RowFact {
            row,
            kind,
            extent: proof.extent,
        },
        alternatives: proof.alternatives,
        replacements: proof.replacements,
    })
}

/// Follow the current row through both Tail edges and preserve a single exact seed.
pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn from_seed(
    graph: &mut WorkDag,
    shape: &Shape<'_, '_>,
    row: RowVersion,
    seed: RowFact,
) -> Option<Proof> {
    seed.extent.exact?;
    let transport = Transport::new(shape);
    let known = BTreeMap::from([(seed.row.value.get(), seed)]);
    let proof = derive(
        graph,
        &transport,
        row,
        Place::value(row.value, row.at),
        &known,
    )?;
    (proof.row.kind == seed.kind
        && proof.alternatives.iter().all(|root| root.value == seed.row.value))
        .then_some(proof)
}

pub(super) struct FieldProof {
    pub extent: RowExtent,
    pub alternatives: Vec<RowVersion>,
    pub replacements: Vec<RowVersion>,
}

pub(super) fn derive_field(
    graph: &mut WorkDag,
    transport: &Transport<'_, '_>,
    kind: CompactPortKind,
    start: Place,
    known: &BTreeMap<u32, RowFact>,
) -> Option<FieldProof> {
    trace_field(graph, transport, kind, start, known, None)
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact::checked_entry::nested_table) struct MapSource {
    pub input: RowVersion,
    pub finish: Site,
}

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn mapped_input(
    graph: &mut WorkDag,
    transport: &Transport<'_, '_>,
    row: RowVersion,
    known: &BTreeMap<u32, RowFact>,
    maps: &BTreeMap<u32, MapSource>,
) -> Option<RowFact> {
    let kind = CompactPortKind::U16Row;
    let proof = trace_field(graph, transport, kind, Place::value(row.value, row.at), known, Some(maps))?;
    Some(RowFact { row, kind, extent: proof.extent })
}

fn trace_field(
    graph: &mut WorkDag,
    transport: &Transport<'_, '_>,
    kind: CompactPortKind,
    start: Place,
    known: &BTreeMap<u32, RowFact>,
    maps: Option<&BTreeMap<u32, MapSource>>,
) -> Option<FieldProof> {
    let shape = transport.shape;
    let mut pending = vec![start];
    let mut seen = BTreeSet::new();
    let mut alternatives = BTreeMap::new();
    let mut replacements = BTreeMap::new();
    let mut extent = None;
    while let Some(place) = pending.pop() {
        if !seen.insert((place.value.get(), place.at, place.fields.clone())) {
            continue;
        }
        for source in transport.sources(place)? {
            if !source.fields.is_empty() || self::kind(shape, source.value) != Some(kind) {
                return None;
            }
            let version = RowVersion {
                value: source.value,
                at: source.at,
            };
            // Only the extent is carried through a verified, one-for-one
            // map. Its result is a distinct owner. Following both Tail
            // edges must still lead to initialized seeds outside the cycle.
            if let Some(map) = maps.and_then(|maps| maps.get(&source.value.get())) {
                if !transport.available(map.finish, source.at) {
                    return None;
                }
                pending.push(Place::value(map.input.value, map.input.at));
                continue;
            }
            let actual = if let Some(row) = known.get(&source.value.get()) {
                if row.kind != kind || !transport.available(row.row.at, source.at) {
                    return None;
                }
                row.extent
            } else if let Some(port) = shape
                .plan()
                .inputs()
                .iter()
                .position(|input| input.value() == source.value)
            {
                let length = graph.row_length(port, kind)?;
                RowExtent {
                    exact: Some(length),
                    minimum: 0,
                    upper: length,
                    reservation: None,
                }
            } else if let Some(extent) = initialized(graph, shape, source.value, source.at, kind) {
                extent
            } else {
                let definition = shape.site(source.value)?;
                if !transport.available(definition, source.at) {
                    return None;
                }
                let Action::LibraryCall {
                    template,
                    operands,
                    output,
                } = shape.action(definition)
                else {
                    return None;
                };
                if *output != source.value {
                    return None;
                }
                match (template.primitive(), operands.as_ref()) {
                    (Primitive::MatrixIndexedReplace, &[old, word, selector])
                        if self::kind(shape, old) == Some(kind)
                            && shape.kind(word) == admission::element(kind)
                            && shape.kind(selector) == Some(super::Kind::U64) =>
                    {
                        replacements.insert(
                            (source.value.get(), definition),
                            RowVersion {
                                value: source.value,
                                at: definition,
                            },
                        );
                        pending.push(Place::value(old, definition));
                        continue;
                    }
                    (Primitive::SequenceReserve, &[old, _])
                        if self::kind(shape, old) == Some(kind) =>
                    {
                        // A capacity request is never an initialized-length seed.
                        pending.push(Place::value(old, definition));
                        continue;
                    }
                    (Primitive::SequenceClear, &[old]) if self::kind(shape, old) == Some(kind) => {
                        exact(graph, 0, None)
                    }
                    (Primitive::SequenceWithCapacity, &[_, amount]) => {
                        let reservation = bound_scalar(graph, shape, amount, definition, 0)?;
                        exact(graph, 0, Some(reservation))
                    }
                    _ => return None,
                }
            };
            alternatives.insert((source.value.get(), source.at), version);
            extent = Some(match extent {
                None => actual,
                Some(previous) => merge(graph, previous, actual)?,
            });
        }
    }
    Some(FieldProof {
        extent: extent?,
        alternatives: alternatives.into_values().collect(),
        replacements: replacements.into_values().collect(),
    })
}

/// A mutable logical row may have several current alternatives. For each
/// transport segment, walk the incoming paths up to its actual producers.
/// An intervening replacement or rebase makes the earlier version stale.
pub(super) fn current(
    transport: &Transport<'_, '_>,
    start: Place,
    updates: &BTreeSet<Site>,
) -> Option<()> {
    current_until(transport, start, updates, |_| false)
}

pub(super) fn current_until(
    transport: &Transport<'_, '_>,
    start: Place,
    updates: &BTreeSet<Site>,
    retains: impl Fn(&Place) -> bool,
) -> Option<()> {
    let shape = transport.shape;
    transport.sources_until(start, &retains, |place| {
        if retains(place) {
            return Some(());
        }
        let definitions = shape.facts.definition_sites(place.value.get()).ok()?;
        let sites: Vec<_> = definitions.iter().filter_map(|def| def.site()).collect();
        if sites.is_empty() {
            return Some(());
        }
        let mut ancestors = BTreeSet::new();
        let mut pending = vec![place.at];
        while let Some(site) = pending.pop() {
            if sites.contains(&site) || !ancestors.insert(site) {
                continue;
            }
            if site != place.at && updates.contains(&site) {
                return None;
            }
            pending.extend(shape.facts.predecessors(site).ok()?.iter().copied().filter(
                |&previous| {
                    shape.facts.is_reachable(previous) == Ok(true)
                        && !shape.is_backedge(previous, site)
                },
            ));
        }
        Some(())
    })?;
    Some(())
}

fn initialized(
    graph: &mut WorkDag,
    shape: &Shape<'_, '_>,
    value: Value,
    at: Site,
    kind: CompactPortKind,
) -> Option<RowExtent> {
    let plan = shape.plan();
    if let Some(constant) = plan.constants().iter().find(|c| c.value() == value) {
        let ty = plan.values()[value.get() as usize].definition();
        let SchemaBody::Matrix { dimensions, .. } =
            ty.closed_body(constant.constant().shape()).ok()?
        else {
            return None;
        };
        let &[DimensionExpr::Constant(1), DimensionExpr::Constant(count)] = dimensions.as_ref()
        else {
            return None;
        };
        return Some(exact(graph, count, None));
    }
    let (id, builder) = plan
        .collections()
        .iter()
        .enumerate()
        .find(|(_, builder)| builder.output() == value)?;
    if !available(shape, builder.finish(), at) {
        return None;
    }
    let &[generator] = builder.generators() else {
        return None;
    };
    let NativeControlLoop::Collection(cursor) = plan.iterations().get(generator as usize)? else {
        return None;
    };
    let NativeCollectionSource::U64Range(range) = cursor.source() else {
        return None;
    };
    let end = shape.u64(range.operands()[1])?;
    let proof = shape.zero_row(id, kind, builder.parent(), at, end)?;
    Some(exact(graph, proof.yields, None))
}

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn exact(
    graph: &mut WorkDag,
    minimum: u64,
    reservation: Option<super::Expr>,
) -> RowExtent {
    let length = graph.constant(minimum);
    RowExtent {
        exact: Some(length),
        minimum,
        upper: length,
        reservation,
    }
}

pub(super) fn merge(graph: &mut WorkDag, a: RowExtent, b: RowExtent) -> Option<RowExtent> {
    let exact = if a.exact == b.exact { a.exact } else { None };
    let minimum = a.minimum.min(b.minimum);
    let upper = graph.binary(WorkOp::Maximum, a.upper, b.upper)?;
    let reservation = match (a.reservation, b.reservation) {
        (Some(a), Some(b)) => Some(graph.binary(WorkOp::Maximum, a, b)?),
        _ => None,
    };
    Some(RowExtent {
        exact,
        minimum,
        upper,
        reservation,
    })
}
