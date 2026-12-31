//! Compose the sparse sampler's outer visits with the certified inner repeat loop.

use super::super::{
    latest_write::{Place, Resolver},
    repeat_scan,
};
use super::{
    Action, ActionProof, Backing, CompactPortKind, Loop, Missing, Op, Planning, Primitive, Region,
    RowFact, RowVersion, Scalar, Shape, Site, Tail, Value, VisitDomain, WorkDag, WriterScope,
    backing_requests, binary, cover_actions, cover_initializer, exact, length, local_scope,
    match_block_screening::{Activation, Span},
    operands_for, operation, record, row_fact,
    screening_samples::clipped_visits,
    tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, Op as WorkOp};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    entry_guard: Site,
    continuation: Site,
    dispatch: RowVersion,
    input: RowFact,
    input_length: RowVersion,
    inner_result: RowVersion,
    pub(super) returned: RowVersion,
    table: RowFact,
    #[serde(skip_serializing_if = "Option::is_none")]
    window: Option<WindowSpan>,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super) backing: BTreeMap<Site, Backing>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    id: u32,
) -> Result<Certificate, Missing> {
    let missing = (
        shape.plan().entry(),
        "sparse repeat controller needs its certified child",
    );
    let inner = tail(shape, id).ok_or(missing)?;
    let proof = plan
        .repeat_scans
        .get(&id)
        .ok_or(missing)?
        .as_ref()
        .map_err(|&e| e)?;
    let outer = tail(shape, proof.parent)
        .filter(|outer| outer.parent().is_none())
        .ok_or(missing)?;

    let route = (
        proof.entry_guard,
        "sparse repeat decision must select the current result on the checked length edge",
    );
    let (range, _, _) = shape.branch(proof.entry_guard).ok_or(route)?;
    let dispatch = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration().is_some() {
                return None;
            }
            let (test, _, _) = shape.branch(site)?;
            let (guard, [(current, at), (fallback, _)]) =
                shape.values_selected_by(test, range, site)?;
            (guard == proof.entry_guard
                && current == outer.result()
                && shape.boolean(fallback) == Some(false)
                && shape.definition_precedes(outer.exit(), at))
            .then_some(version(test, site))
        })
        .ok_or(route)?;

    let bound = (
        outer.initialize(),
        "sparse repeat controller must measure its actual public row",
    );
    let (length_at, [loan]) = operands_for(
        shape,
        proof.input_length,
        Primitive::SequenceLength,
        proof.entry_guard,
    )
    .ok_or(bound)?;
    if shape.borrowed_row(loan, length_at) != Some(proof.input) {
        return Err(bound);
    }
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|input| input.value() == proof.input)
        .ok_or(bound)?;
    let n = dag.row_length(port, CompactPortKind::U8).ok_or(bound)?;
    let input = row_fact(
        proof.input,
        length_at,
        CompactPortKind::U8,
        exact(n, 0, None),
    );
    let visits = proof.maximum_windows.checked_sub(1).ok_or(bound)?;
    let active = dag.constant(visits);
    certify(
        shape,
        dag,
        outer,
        inner,
        [proof.parent, id],
        &proof.scan,
        Controller {
            entry_guard: proof.entry_guard,
            continuation: proof.continuation,
            dispatch,
            input,
            input_length: version(proof.input_length, length_at),
            active,
            window: None,
        },
    )
}

#[derive(Serialize)]
struct WindowSpan {
    activation: Activation,
    begin: Value,
    end: Value,
    final_start: RowVersion,
    reserve: u64,
    width: u64,
    step: u64,
}

pub(super) fn derive_in_block(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    span: Span,
    activation: Activation,
    dispatch: RowVersion,
) -> Result<Certificate, Missing> {
    let parent = activation.scope;
    let entry = (
        activation.guard,
        "sparse repeat controller must start at its current guarded block span",
    );
    let outer = tail(shape, parent)
        .filter(|outer| {
            outer.parent() == Some(span.owner)
                && activation.parent == span.owner
                && outer.initialize() == activation.initialize
                && shape.true_edge_precedes(activation.guard, activation.initialize)
        })
        .ok_or(entry)?;
    let (id, inner, scan) = current_scan(shape, parent, outer)?;
    let windows = repeat_scan::clipped_windows(shape, parent, outer, inner, &scan).ok_or((
        outer.latch(),
        "sparse repeat controller needs the current sample and a clipped forward step",
    ))?;
    let last = windows.limit;
    let last_at = shape.site(last).ok_or(entry)?;
    let [end, trailing] = binary(shape, last, Op::U64Sub, outer.initialize()).ok_or(entry)?;
    let reserve = shape.u64(trailing).ok_or(entry)?;
    if windows.input != span.input.row.value
        || windows.start != span.begin
        || end != span.end
        || reserve > activation.minimum_bytes
        || reserve < scan.required_trailing_bytes().ok_or(entry)?
        || !shape.true_edge_precedes(activation.guard, last_at)
    {
        return Err(entry);
    }
    let bound = (
        outer.header(),
        "sparse repeat visit bound exceeds the checked range",
    );
    let remaining = dag
        .with_constant(WorkOp::SaturatingSubtract, span.maximum_bytes, reserve)
        .ok_or(bound)?;
    let active = clipped_visits(dag, remaining, windows.step).ok_or(bound)?;
    certify(
        shape,
        dag,
        outer,
        inner,
        [parent, id],
        &scan,
        Controller {
            entry_guard: activation.guard,
            continuation: windows.continuation,
            dispatch,
            input: span.input,
            input_length: span.length,
            active,
            window: Some(WindowSpan {
                activation,
                begin: span.begin,
                end: span.end,
                final_start: version(last, last_at),
                reserve,
                width: scan.active_visits,
                step: windows.step,
            }),
        },
    )
}

fn current_scan<'p>(
    shape: &Shape<'_, 'p>,
    parent: u32,
    outer: &Tail,
) -> Result<(u32, &'p Tail, repeat_scan::ScanProof), Missing> {
    let missing = (
        outer.initialize(),
        "sparse repeat controller needs one current window scan",
    );
    let mut children = shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, child)| {
            let Loop::Tail(child) = child else {
                return None;
            };
            let id = id as u32;
            (child.parent() == Some(parent) && repeat_scan::candidate(shape, id, child))
                .then_some((id, child))
        });
    let (id, inner) = children.next().ok_or(missing)?;
    if children.next().is_some() {
        return Err(missing);
    }
    let mut writes = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let site = site as Site;
            (block.iteration() == Some(id)
                && shape.facts.is_reachable(site) == Ok(true)
                && matches!(block.action(), Action::LibraryCall { template, .. }
                if template.primitive() == Primitive::MatrixIndexedReplace))
            .then_some(site)
        });
    let row = (
        inner.header(),
        "sparse repeat window needs one current initialized row replacement",
    );
    let write = writes.next().ok_or(row)?;
    if writes.next().is_some() {
        return Err(row);
    }
    Ok((id, inner, repeat_scan::prove_scan(shape, id, inner, write)?))
}

struct Controller {
    entry_guard: Site,
    continuation: Site,
    dispatch: RowVersion,
    input: RowFact,
    input_length: RowVersion,
    active: Expr,
    window: Option<WindowSpan>,
}

fn certify(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    outer: &Tail,
    inner: &Tail,
    [parent, id]: [u32; 2],
    scan: &repeat_scan::ScanProof,
    source: Controller,
) -> Result<Certificate, Missing> {
    let returned = (
        outer.finish(),
        "sparse repeat controller must return the current sampled result",
    );
    let (test, _, _) = shape.branch(source.continuation).ok_or(returned)?;
    let [sample, _] = binary(shape, test, Op::BoolAnd, source.continuation).ok_or(returned)?;
    let result = Resolver::new(shape).resolve(Place::value(outer.returned(), outer.finish()));
    if inner.parent() != Some(parent)
        || sample != inner.result()
        || ![outer.latch(), outer.finish()]
            .into_iter()
            .all(|at| shape.current_precedes(&[inner.exit()], at, Some(parent)))
        || !shape.branch_edge_precedes(source.continuation, false, outer.finish())
        || result.value != sample
        || !result.fields.is_empty()
        || !shape.definition_precedes(inner.exit(), result.at)
        || !matches!(shape.action(outer.exit()), Action::Scalar(Scalar::Copy { source, output })
            if (*source, *output) == (outer.returned(), outer.result()))
    {
        return Err(returned);
    }

    let mut scopes = vec![
        WriterScope {
            source: parent,
            header: outer.header(),
            latch: outer.latch(),
            parent: outer.parent(),
            active: source.active,
            terminal: dag.constant(1),
            domain: VisitDomain::PerActivation,
        },
        local_scope(
            dag,
            id,
            inner.header(),
            inner.latch(),
            inner.parent(),
            scan.active_visits,
        ),
    ];
    let mut actions = BTreeMap::new();
    let table = cover_initializer(
        shape,
        dag,
        &mut scopes,
        &mut actions,
        &scan.initializer,
        CompactPortKind::U32Row,
    )?;
    record_input(shape, inner, scan, source.input, &mut actions)?;
    history(shape, dag, scan, table, &mut actions)?;
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[parent])),
        &mut actions,
    )
    .map_err(|(site, _)| {
        (
            site,
            "sparse repeat controller has an uncovered action or scope",
        )
    })?;
    let backing = backing_requests(shape, &[], &actions)?;
    Ok(Certificate {
        entry_guard: source.entry_guard,
        continuation: source.continuation,
        dispatch: source.dispatch,
        input: source.input,
        input_length: source.input_length,
        inner_result: version(sample, inner.exit()),
        returned: version(outer.result(), outer.exit()),
        table,
        window: source.window,
        scopes,
        actions,
        backing,
    })
}

fn record_input(
    shape: &Shape<'_, '_>,
    inner: &Tail,
    proof: &repeat_scan::ScanProof,
    input: RowFact,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    for &site in &proof.input_reads {
        let missing = (site, "sparse repeat lookup lost its certified byte window");
        let ([row, selector], result) =
            operation(shape, site, Primitive::MatrixScalarAccess).ok_or(missing)?;
        let offset =
            repeat_scan::offset(shape, selector, proof.input_position, site).ok_or(missing)?;
        if shape.borrowed_row(row, site) != Some(input.row.value)
            || ![1, 2, 3, 4].contains(&offset)
            || !shape.true_edge_precedes(proof.input_guard, site)
            || shape.lane(inner.carrier(), row).is_none()
        {
            return Err(missing);
        }
        record(
            actions,
            site,
            ActionProof::SpanRead {
                row: row_fact(row, site, CompactPortKind::U8, input.extent),
                result: version(result, site),
                selector,
                word: proof.input_position,
                one_based_offset: offset,
                guard: proof.input_guard,
                guard_taken: true,
            },
        )?;
    }
    Ok(())
}

fn history(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    proof: &repeat_scan::ScanProof,
    table: RowFact,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    let read = proof.history_read;
    let write = proof.history_write;
    let missing = (
        read,
        "sparse repeat history must use the current initialized row",
    );
    let ([read_row, read_selector], word) =
        operation(shape, read, Primitive::MatrixScalarAccess).ok_or(missing)?;
    let ([write_row, _, write_selector], changed) =
        operation(shape, write, Primitive::MatrixIndexedReplace).ok_or(missing)?;
    let (test, _, _) = shape.branch(proof.history_guard).ok_or(missing)?;
    let [_, measured] = binary(shape, test, Op::U64Lt, proof.history_guard).ok_or(missing)?;
    let (measure, [source]) = operands_for(
        shape,
        measured,
        Primitive::SequenceLength,
        proof.history_guard,
    )
    .ok_or(missing)?;
    let at = |row: Value, site| row_fact(row, site, CompactPortKind::U32Row, table.extent);
    if shape.packed_source(source, measure) != write_row
        || shape.packed_source(read_row, read) != write_row
    {
        return Err(missing);
    }
    record(
        actions,
        measure,
        length(
            source,
            measured,
            measure,
            CompactPortKind::U32Row,
            table.extent,
        ),
    )?;
    record(
        actions,
        read,
        ActionProof::Read {
            row: at(read_row, read),
            result: version(word, read),
            selector: read_selector,
            length_guard: Some(proof.history_guard),
        },
    )?;
    record(
        actions,
        write,
        ActionProof::Replace {
            row: at(write_row, write),
            result: at(changed, write),
            selector: write_selector,
            maximum_selector: proof.history_slot_maximum.checked_add(1).ok_or(missing)?,
            copy_bytes: dag.constant(proof.history_copy_bytes),
        },
    )
}
