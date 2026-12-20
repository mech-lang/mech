//! Direct windows begin with fresh history and tokens. Reuse the dense
//! probe, conditional deferred lookup and current history update proofs.
use super::super::super::{
    cursor_progress::Guards, match_blocks,
    scanned_cursor::induction::resources::scan_values::Transport,
};
use super::super::{Action, CompactPortKind, Loop, RowExtent, row_fact};
use super::{
    ActionProof, Certificate, DenseWindow, Flow, HistoryRows, Missing, Op, Primitive, Probe, Reads,
    Region, RowFact, Shape, Site, Value, VisitDomain, WorkDag, WorkOp, WriterScope,
    backing_requests, binary, branches, certify_pairs, cover_actions, finish, local_scope,
    match_history_keys, operands_for, record, record_update, tail, verify_deferred_choice, version,
};
use std::collections::BTreeMap;

pub(in super::super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    guards: &Guards,
) -> BTreeMap<u32, Result<Certificate, Missing>> {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(index, block)| {
            let id = block.iteration()?;
            let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            if body.parent().is_some()
                || !matches!(block.action(), Action::LibraryCall {template, ..}
            if template.primitive() == Primitive::SequenceAppend)
            {
                return None;
            }
            let init = body.initialize();
            let &[_, _, _, _, _, _, _, _, _, _, mode] = shape.pack(body.seed(), init)? else {
                return None;
            };
            if shape.boolean(mode) != Some(false) {
                return None;
            }
            let result = match_blocks::direct(shape, id, index as Site)
                .and_then(|window| prove(shape, dag, guards, &window));
            Some((id, result))
        })
        .collect()
}

fn lookup(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    history: RowFact,
    bits: u32,
    probe: &Probe<'_>,
    latest: Option<Value>,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<match_history_keys::Certificate, Missing> {
    let keys = match_history_keys::fixed_lookup(
        shape,
        dag,
        history,
        bits,
        match_history_keys::Probe {
            parser: shape.scope(probe.read).ok_or((probe.read, super::PROBE))?,
            read: probe.read,
            key: probe.key,
            latest,
        },
    )?;
    record(
        actions,
        probe.read,
        ActionProof::Read {
            row: keys.row.row,
            result: version(probe.entry, probe.read),
            selector: probe.selector,
            length_guard: None,
        },
    )?;
    Ok(keys)
}

fn prove(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    guards: &Guards,
    window: &DenseWindow,
) -> Result<Certificate, Missing> {
    let parser = window.parser;
    let bad = (
        window.header,
        "direct dense parser needs a bounded public interval and fresh rows",
    );
    let body = tail(shape, parser).ok_or(bad)?;
    let init = body.initialize();
    let &[loan, initial, empty, _, _, _, _, length, hash_bits, _, _] =
        shape.pack(body.seed(), init).ok_or(bad)?
    else {
        return Err(bad);
    };
    let (measure, [measured]) =
        operands_for(shape, length, Primitive::SequenceLength, init).ok_or(bad)?;
    let public = shape.borrowed_row(measured, measure).ok_or(bad)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == public)
        .ok_or(bad)?;
    let (allocated, [zero, _]) =
        operands_for(shape, empty, Primitive::SequenceWithCapacity, init).ok_or(bad)?;
    let bits = u32::try_from(shape.u64(hash_bits).ok_or(bad)?).map_err(|_| bad)?;
    let seed = shape.zero_initializer(initial, body, CompactPortKind::U64Row)?;
    if shape.borrowed_row(loan, init) != Some(public)
        || shape.u64(zero) != Some(0)
        || bits == 0
        || bits > 32
        || seed.yields != 1_u64 << bits
        || shape.scope(allocated).is_some()
    {
        return Err(bad);
    }
    let maximum = guards
        .ceiling(&Transport::new(shape), length, init)
        .filter(|&n| n <= window.fields.position_limit())
        .ok_or((init, "relative match positions need a bounded end"))?;
    let n = dag.row_length(port, CompactPortKind::U8).ok_or(bad)?;
    let exact = |amount, minimum| RowExtent {
        exact: Some(amount),
        upper: amount,
        minimum,
        reservation: None,
    };
    let input = row_fact(public, measure, CompactPortKind::U8, exact(n, 0));
    let history = row_fact(
        initial,
        seed.finish,
        CompactPortKind::U64Row,
        exact(dag.constant(seed.yields), seed.yields),
    );
    let &[source, _, _, _, _, _, _, length, width, stop, mode] =
        shape.pack(body.next(), body.latch()).ok_or(bad)?
    else {
        return Err(bad);
    };
    let [first] = window.first_match.as_slice() else {
        return Err(bad);
    };
    let [second] = window.deferred_match.as_slice() else {
        return Err(bad);
    };
    let first = Probe::inspect(shape, first, source)?;
    let second = Probe::inspect(shape, second, source)?;
    let active = branches(shape, parser)
        .find_map(|(site, test)| {
            (binary(shape, test, Op::U64Lt, site) == Some([window.cursor, stop])
                && shape.true_edge_precedes(site, first.read)
                && shape.true_edge_precedes(site, second.read))
            .then_some(site)
        })
        .ok_or(bad)?;
    if first.position != window.cursor || shape.u64(first.arm.floor) != Some(0) {
        return Err(bad);
    }
    let choice = verify_deferred_choice(shape, window, &second, Some(mode))?;
    let mut actions = BTreeMap::new();
    let mut scopes = Vec::new();
    // The table starts zeroed. At either lookup, every possible update
    // stores a packed word in the bucket selected by that same key.
    // The hash separation proof rules out a borrowing distance.
    let first_keys = lookup(shape, dag, history, bits, &first, None, &mut actions)?;
    let first_idle = certify_pairs(
        body,
        first.limit,
        first.arm.floor,
        source,
        [first.position, first.candidate],
        active,
        &mut Reads {
            shape,
            input,
            actions: &mut actions,
        },
    )?;
    first.extensions(shape, dag, input, 8, true, &mut scopes, &mut actions)?;
    let rows = HistoryRows::derive(dag, input, first_keys.row.row).ok_or(bad)?;
    let flow = Flow::new(shape, parser, window.write, &first_keys, rows);
    let update = record_update(
        shape,
        &flow,
        &first_keys,
        &second,
        [mode, length, first.position, first.key],
        &mut actions,
    )?;
    let second_keys = lookup(
        shape,
        dag,
        history,
        bits,
        &second,
        Some(update.row.value),
        &mut actions,
    )?;
    let second_idle = second.prefix(
        shape,
        input,
        [mode, first.limit.comparison.current],
        choice.probe,
        &mut actions,
    )?;
    second.extensions(shape, dag, input, 7, true, &mut scopes, &mut actions)?;
    let cap = dag.constant(maximum);
    let bytes = dag.binary(WorkOp::Minimum, n, cap).ok_or(bad)?;
    let count = dag
        .with_constant(WorkOp::FloorDivide, bytes, 4)
        .ok_or(bad)?;
    let result = finish::InteriorResult {
        shape,
        encoding: finish::Encoding::Relative(count),
        window,
        body,
        choice: &choice,
        flow: &flow,
        rows,
        indexed: update.row,
        history: first_keys.row.row.row,
        word: first.limit.comparison.current,
    }
    .prove(dag, active, [source, length, width], &mut actions)?;
    let slow = tail(shape, result.reindex.slow).ok_or(bad)?;
    scopes.push(local_scope(
        dag,
        result.reindex.slow,
        slow.header(),
        slow.latch(),
        slow.parent(),
        2,
    ));
    scopes.push(WriterScope {
        source: parser,
        header: body.header(),
        latch: body.latch(),
        parent: None,
        active: bytes,
        terminal: dag.constant(1),
        domain: VisitDomain::WholeCall,
    });
    let mut inactive = result.reindex.inactive.clone();
    inactive.extend([first_idle, second_idle]);
    cover_actions(
        shape,
        &scopes,
        &inactive,
        Some(Region::loops(&[parser])),
        &mut actions,
    )?;
    let backing = backing_requests(shape, &[], &actions)?;
    let (width, distance) = window.bounds().ok_or(bad)?;
    if width > window.fields.length_mask() || distance > window.fields.distance_mask() {
        return Err(bad);
    }
    Ok(Certificate {
        fields: window.fields,
        minimum: window.minimum().ok_or(bad)?,
        maximum: width,
        activation: init,
        incoming: history,
        predecessors: None,
        active,
        ordinary: first.finish(first_keys, first_idle),
        deferred: second.finish(second_keys, second_idle),
        choice,
        indexed: update.row,
        index_write: update.site,
        result,
        scopes,
        actions,
        backing,
    })
}
