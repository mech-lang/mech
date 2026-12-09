//! Compose the sparse sampler's outer visits with the certified inner repeat loop.

use super::super::{
    latest_write::{Place, Resolver},
    repeat_scan,
};
use super::{
    Action, ActionProof, Backing, CompactPortKind, Missing, Op, Planning, Primitive, Region,
    RowFact, RowVersion, Scalar, Shape, Site, Value, VisitDomain, WorkDag, WriterScope,
    backing_requests, binary, cover_actions, cover_initializer, exact, length, local_scope,
    operands_for, operation, record, row_fact, tail, version,
};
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
    returned: RowVersion,
    table: RowFact,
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
    let returned = (
        outer.finish(),
        "sparse repeat controller must return the current sampled result",
    );
    let (test, _, _) = shape.branch(proof.continuation).ok_or(returned)?;
    let [sample, _] = binary(shape, test, Op::BoolAnd, proof.continuation).ok_or(returned)?;
    let result = Resolver::new(shape).resolve(Place::value(outer.returned(), outer.finish()));
    if inner.parent() != Some(proof.parent)
        || sample != inner.result()
        || ![outer.latch(), outer.finish()]
            .into_iter()
            .all(|at| shape.current_precedes(&[inner.exit()], at, Some(proof.parent)))
        || !shape.branch_edge_precedes(proof.continuation, false, outer.finish())
        || result.value != sample
        || !result.fields.is_empty()
        || !shape.definition_precedes(inner.exit(), result.at)
        || !matches!(shape.action(outer.exit()), Action::Scalar(Scalar::Copy { source, output })
            if (*source, *output) == (outer.returned(), outer.result()))
    {
        return Err(returned);
    }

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
    let mut scopes = vec![
        WriterScope {
            source: proof.parent,
            header: outer.header(),
            latch: outer.latch(),
            parent: None,
            active: dag.constant(visits),
            terminal: dag.constant(1),
            domain: VisitDomain::PerActivation,
        },
        local_scope(
            dag,
            id,
            inner.header(),
            inner.latch(),
            inner.parent(),
            proof.active_visits,
        ),
    ];
    let mut actions = BTreeMap::new();
    let table = cover_initializer(
        shape,
        dag,
        &mut scopes,
        &mut actions,
        &proof.initializer,
        CompactPortKind::U32Row,
    )?;
    record_input(shape, inner, proof, input, &mut actions)?;
    history(shape, dag, proof, table, &mut actions)?;
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[proof.parent])),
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
        entry_guard: proof.entry_guard,
        continuation: proof.continuation,
        dispatch,
        input,
        input_length: version(proof.input_length, length_at),
        inner_result: version(sample, inner.exit()),
        returned: version(outer.result(), outer.exit()),
        table,
        scopes,
        actions,
        backing,
    })
}

fn record_input(
    shape: &Shape<'_, '_>,
    inner: &super::Tail,
    proof: &repeat_scan::Proof,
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
    proof: &repeat_scan::Proof,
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
