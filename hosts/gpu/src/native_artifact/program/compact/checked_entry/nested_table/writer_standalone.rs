//! Stored-only public return, before the optional common compressed flush.
use super::*;

#[derive(Serialize)]
pub(in super::super) struct StandaloneStored {
    pub(in super::super) input_port: usize,
    pub(in super::super) prefix_port: usize,
    pub(in super::super) scope: WriterScope,
    pub(in super::super) effects: Vec<WriterEffect>,
    pub(in super::super) absent: FrameRow,
    pub(in super::super) populated: FrameRow,
    pub(in super::super) returned: FrameRow,
    pub(in super::super) extent: RowExtent,
}

/// Find the direct row projection of the stored branch even when the
/// compressed arms flush separately. The other alternatives still need
/// their own writer and publication certificates.
pub(in super::super) fn direct_return(shape: &Shape<'_, '_>) -> Option<ReturnAlternative> {
    let [output] = shape.plan().outputs() else { return None };
    let complete = completion(shape)?;
    let resolver = Resolver::new(shape);
    let result = resolver.resolve(Place::value(output.value(), complete));
    if !result.fields.is_empty() {
        return None;
    }
    let mut branches = resolver.copies(&result)?.into_iter().filter_map(|arm| {
        let row = resolver.resolve(arm);
        (row.fields == [0] && shape.scope(row.at).is_none()).then_some(ReturnAlternative {
            source: RowVersion { value: row.value, at: row.at },
            fields: row.fields,
        })
    });
    let direct = branches.next()?;
    branches.next().is_none().then_some(direct)
}

pub(in super::super) fn derive_standalone(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    returned: &ReturnAlternative,
) -> Result<StandaloneStored, Missing> {
    let start = returned.source;
    let missing = (
        start.at,
        "standalone stored arm must carry its reserved prefix through the empty or clipped path",
    );
    if returned.fields != [0] {
        return Err(missing);
    }
    let resolve = Resolver::new(shape);
    let (guard, absent, populated, length) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, _)| {
            let site = site as Site;
            if shape.scope(site) != shape.scope(start.at) {
                return None;
            }
            let (test, _, _) = shape.branch(site)?;
            let [length, zero] = binary(shape, test, Op::U64Eq, site)?;
            let (_, [absent, populated]) = shape.values_selected_by(start.value, test, start.at)?;
            (shape.u64(zero) == Some(0)).then_some((site, absent, populated, length))
        })
        .ok_or(missing)?;
    let (length_at, [input]) =
        stored_writer::operands_for(shape, length, Primitive::SequenceLength, guard)
            .ok_or(missing)?;
    let loan = |row, at| {
        let port = shape.borrowed_row(row, at)?;
        shape
            .plan()
            .inputs()
            .iter()
            .position(|input| input.value() == port)
    };
    let input_port = loan(input, length_at).ok_or(missing)?;
    let place = resolve.resolve(Place::value(populated.0, populated.1));
    let &(id, tail) = resolve.tails.get(&place.value.get()).ok_or(missing)?;
    if !place.fields.is_empty() || !shape.definition_precedes(tail.exit(), place.at) {
        return Err(missing);
    }
    let (payload, step) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            if block.iteration() != Some(id) {
                return None;
            }
            let site = site as Site;
            Some((site, stored_writer::standalone(shape, id, site)?))
        })
        .ok_or(missing)?;
    let init = tail.initialize();
    let end = step.end == length
        || binary(shape, step.end, Op::U64Add, init)
            .is_some_and(|[from, remaining]| shape.u64(from) == Some(0) && remaining == length);
    if !end
        || loan(step.input, init) != Some(input_port)
        || [step.begin, step.bits, step.count].map(|value| shape.u64(value)) != [Some(0); 3]
        || shape.u64(step.final_flag) != Some(1)
        || !shape.branch_edge_precedes(guard, false, init)
    {
        return Err(missing);
    }
    let absent_writes = empty_path(shape, absent, step.initial_prefix).ok_or(missing)?;
    let (reserve_at, [before, request]) = stored_writer::operands_for(
        shape,
        step.initial_prefix,
        Primitive::SequenceReserve,
        guard,
    )
    .ok_or(missing)?;
    let prefix_port = loan(before, reserve_at).ok_or(missing)?;
    let [size, overhead] = binary(shape, request, Op::U64Add, reserve_at).ok_or(missing)?;
    let [five, count] = binary(shape, overhead, Op::U64Mul, reserve_at).ok_or(missing)?;
    let [rounded, one] = binary(shape, count, Op::U64Add, reserve_at).ok_or(missing)?;
    let [measured, divisor] = binary(shape, rounded, Op::U64Div, reserve_at).ok_or(missing)?;
    if size != length
        || measured != length
        || [five, one, divisor].map(|value| shape.u64(value))
            != [Some(5), Some(1), Some(step.chunk)]
    {
        return Err(missing);
    }
    let n = dag
        .row_length(input_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let p = dag
        .row_length(prefix_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let zero = dag.constant(0);
    let one = dag.constant(1);
    let last = dag
        .with_constant(WorkOp::SaturatingSubtract, n, 1)
        .ok_or(missing)?;
    let active = dag
        .with_constant(WorkOp::FloorDivide, last, step.chunk)
        .ok_or(missing)?;
    let visits = dag.binary(WorkOp::Add, active, one).ok_or(missing)?;
    let growth = affine(dag, n, 1, visits, stored_writer::MAXIMUM_HEADER_BYTES).ok_or(missing)?;
    let rounded = dag
        .with_constant(WorkOp::FloorDivide, n, step.chunk)
        .ok_or(missing)?;
    let reserved_visits = dag.binary(WorkOp::Add, rounded, one).ok_or(missing)?;
    let reserve_growth = affine(dag, n, 1, reserved_visits, 5).ok_or(missing)?;
    let requested = dag.binary(WorkOp::Add, p, reserve_growth).ok_or(missing)?;
    let peak = dag.binary(WorkOp::Add, p, growth).ok_or(missing)?;
    let exact_prefix = exact(p, 0);
    let reserved = RowExtent {
        reservation: Some(requested),
        ..exact_prefix
    };
    let mut effects = vec![write(
        shape,
        reserve_at,
        before,
        step.initial_prefix,
        exact_prefix,
        reserved,
        zero,
        EffectKind::Reserve {
            additional: request,
            requested,
        },
    )];
    let mut previous = reserved;
    for (site, bytes) in absent_writes.into_iter().zip([1, 4]) {
        let bytes = dag.constant(bytes);
        let extent = dag
            .binary(WorkOp::Add, previous.upper, bytes)
            .ok_or(missing)?;
        let extent = exact(extent, 0);
        let (before, result, kind) = append_operands(shape, site).ok_or(missing)?;
        effects.push(write(
            shape, site, before, result, previous, extent, bytes, kind,
        ));
        previous = extent;
    }
    let extent = bounded(peak);
    chunks(shape, dag, payload, &step, n, extent, &mut effects)?;
    Ok(StandaloneStored {
        input_port,
        prefix_port,
        scope: scope(id, tail, active, one, VisitDomain::WholeCall),
        effects,
        absent: frame(absent.0, absent.1),
        populated: frame(step.result, step.exit),
        returned: frame(returned.source.value, returned.source.at),
        extent,
    })
}

pub(super) fn chunks(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    payload: Site,
    step: &stored_writer::WriteStep,
    n: Expr,
    extent: RowExtent,
    effects: &mut Vec<WriterEffect>,
) -> Result<(), Missing> {
    let missing = (payload, "stored chunks need the exact clipped count and current row");
    let id = shape.scope(payload).ok_or(missing)?;
    for (site, bytes) in step.headers.into_iter().zip([1, 1, 2, 2]) {
        append(shape, dag, effects, site, extent, bytes)?;
    }
    let (operands, result) =
        operation(shape, payload, Primitive::SequenceAppendSublist).ok_or(missing)?;
    let &[old, source, start, count] = operands else {
        return Err(missing);
    };
    let chunk = dag.constant(step.chunk);
    let span_bytes = dag.binary(WorkOp::Minimum, n, chunk).ok_or(missing)?;
    let (_, [end, cursor]) = shape
        .clipped_limit(count, Some(id), payload)
        .and_then(|(remaining, _, _)| {
            binary(shape, remaining, Op::U64Sub, payload).map(|pair| (remaining, pair))
        })
        .ok_or(missing)?;
    // `end` is carried invariant and `cursor` is this chunk's zero-based start.
    if cursor != start {
        return Err(missing);
    }
    let span = InputSpan {
        row: row(source, payload, CompactPortKind::U8, exact(n, 0)),
        begin: start,
        end,
        maximum_bytes: span_bytes,
        whole_call_maximum_bytes: n,
    };
    effects.push(write(
        shape,
        payload,
        old,
        result,
        extent,
        extent,
        span_bytes,
        EffectKind::AppendSpan {
            source: span,
            start,
            count,
        },
    ));
    Ok(())
}

#[derive(Serialize)]
pub(in super::super) struct FullSpan {
    pub(super) input_port: usize,
    pub(super) prefix_port: usize,
    pub(super) prefix: Value,
    pub(super) result: FrameRow,
    pub(super) extent: RowExtent,
    pub(in super::super) scope: WriterScope,
    pub(in super::super) effects: Vec<WriterEffect>,
}

/// A separately flushed stored arm starts with the reserved public
/// prefix. The reserve action must independently prove the capacity
/// request. It cannot contribute any initialized bytes.
pub(in super::super) fn full_spans(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
) -> BTreeMap<u32, FullSpan> {
    shape.plan().blocks().iter().enumerate().filter_map(|(index, block)| {
        let id = block.iteration()?;
        let site = index as Site;
        if !matches!(block.action(), Action::LibraryCall { template, .. }
            if template.primitive() == Primitive::SequenceAppendSublist) {
            return None;
        }
        let step = stored_writer::standalone(shape, id, site)?;
        let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else { return None };
        let init = tail.initialize();
        let (measure, [measured]) =
            stored_writer::operands_for(shape, step.end, Primitive::SequenceLength, init)?;
        let (reserve, [before, _]) =
            stored_writer::operands_for(shape, step.initial_prefix, Primitive::SequenceReserve, init)?;
        let input = shape.borrowed_row(measured, measure)?;
        let prefix = shape.borrowed_row(before, reserve)?;
        if shape.borrowed_row(step.input, init) != Some(input)
            || [step.begin, step.bits, step.count].map(|value| shape.u64(value)) != [Some(0); 3]
            || shape.u64(step.final_flag) != Some(1)
        {
            return None;
        }
        let port = |value| shape.plan().inputs().iter().position(|p| p.value() == value);
        let input_port = port(input)?;
        let prefix_port = port(prefix)?;
        let n = dag.row_length(input_port, CompactPortKind::U8)?;
        let p = dag.row_length(prefix_port, CompactPortKind::U8)?;
        let one = dag.constant(1);
        let last = dag.with_constant(WorkOp::SaturatingSubtract, n, 1)?;
        let active = dag.with_constant(WorkOp::FloorDivide, last, step.chunk)?;
        let visits = dag.binary(WorkOp::Add, active, one)?;
        let growth = affine(dag, n, 1, visits, stored_writer::MAXIMUM_HEADER_BYTES)?;
        let extent = bounded(dag.binary(WorkOp::Add, p, growth)?);
        let mut effects = Vec::new();
        chunks(shape, dag, site, &step, n, extent, &mut effects).ok()?;
        Some((id, FullSpan {
            input_port,
            prefix_port,
            prefix: step.initial_prefix,
            result: frame(step.result, step.exit),
            extent,
            scope: scope(id, tail, active, one, VisitDomain::WholeCall),
            effects,
        }))
    }).collect()
}

fn empty_path(shape: &Shape<'_, '_>, (frame, at): (Value, Site), seed: Value) -> Option<[Site; 2]> {
    let &[final_row, bits, count] = shape.pack(frame, at)? else {
        return None;
    };
    let (word_at, [header, word, width]) =
        stored_writer::operands_for(shape, final_row, Primitive::SequenceAppendLeBytes, at)?;
    let (header_at, [before, flag]) =
        stored_writer::operands_for(shape, header, Primitive::SequenceAppend, word_at)?;
    (before == seed
        && [bits, count].map(|v| shape.u64(v)) == [Some(0); 2]
        && shape.u64(word) == Some(0xffff0000)
        && stored_writer::byte_literal(shape, width) == Some(4)
        && shape.u8(flag) == Some(1))
    .then_some([header_at, word_at])
}
