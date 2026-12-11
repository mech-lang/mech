//! Match rows consumed by a single adaptive writer. All incoming
//! streams must belong to this same invocation of the parser.
use super::super::{
    Planning,
    match_blocks::{
        consumers::{Writer, relative},
        output::{self, CompressedOutput},
    },
    reduced_literal_entry::{match_dense_interior, match_histogram},
};
use super::{
    CompactPortKind, FrameRow, LiteralPublication, Missing, Place, Resolver, RowExtent, Serialize,
    Shape, VisitDomain, WorkDag, WorkOp, WriterEffect, WriterScope, affine, bounded, exact,
    literal_publication, matched, scope, standalone::FullSpan, tail,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(in super::super) struct Report {
    pub(in super::super) scopes: Vec<WriterScope>,
    writers: BTreeMap<u32, Result<Writer, Missing>>,
    pub(in super::super) histogram: Option<[WriterScope; 2]>,
    pub(in super::super) result: Result<Joined, Missing>,
}

#[derive(Serialize)]
pub(in super::super) struct Joined {
    pub(in super::super) effects: Vec<WriterEffect>,
    headers: Vec<CompressedOutput>,
    stored: FrameRow,
    initialized: RowExtent,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parser: u32,
    certificate: &match_dense_interior::Certificate,
    planning: &Planning,
    spans: &BTreeMap<u32, FullSpan>,
    intervals: &BTreeMap<u32, super::super::level6_progress::interval::Interval>,
) -> Option<Report> {
    let body = tail(shape, parser)?;
    let init = body.initialize();
    let &[source, _, _, _, _, begin, end, _, _, _, _] = shape.pack(body.seed(), init)? else {
        return None;
    };
    if body.result() != certificate.direct_result()?.value {
        return None;
    }
    let public = shape.borrowed_row(source, init)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == public)?;
    let full_span = shape.u64(begin) == Some(0);
    if !full_span
        && !intervals.values().any(|span| {
            span.port == port
                && span.end == begin
                && span.length == end
                && shape.true_edge_precedes(span.entry, init)
        })
    {
        return None;
    }
    let resolve = Resolver::new(shape);
    let current = |tokens, at| {
        let result = resolve.resolve(Place::value(tokens, at));
        result.value == body.result()
            && result.fields == [1]
            && shape.definition_precedes(body.exit(), result.at)
    };
    let writers = relative::writers(shape, None, port, [begin, end], current);
    let missing = (
        body.exit(),
        "a direct window must return the latest stored or compressed output",
    );
    let mut result = Err(missing);
    for span in spans
        .values()
        .filter(|span| full_span && span.input_port == port)
    {
        result = join(shape, dag, planning, span, &writers);
        if result.is_ok() {
            break;
        }
    }
    let bytes = dag.row_length(port, CompactPortKind::U8)?;
    let histogram =
        match_histogram::direct_visits(shape, dag, public, [begin, end], bytes, current);
    // Traversal counts depend only on the certified parser row and
    // ordered gaps. The carried prefix is a separate write obligation.
    let full = dag.with_constant(WorkOp::FloorDivide, bytes, 4)?;
    let one = dag.constant(1);
    let runs = dag.binary(WorkOp::Add, full, one)?;
    let mut scopes = Vec::new();
    for (&id, writer) in &writers {
        let Ok(writer) = writer else { continue };
        let body = tail(shape, id)?;
        let gap = tail(shape, writer.literal_run)?;
        scopes.push(scope(id, body, full, one, VisitDomain::WholeCall));
        scopes.push(scope(
            writer.literal_run,
            gap,
            full,
            runs,
            VisitDomain::WholeCall,
        ));
    }
    Some(Report {
        scopes,
        writers,
        histogram,
        result,
    })
}

fn joined(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    inputs: Vec<FrameRow>,
    expected: &BTreeMap<u32, Result<Writer, Missing>>,
) -> Option<()> {
    let mut pending = inputs
        .into_iter()
        .map(|arm| Place::field(arm.frame.value, arm.field, arm.frame.at))
        .collect::<Vec<_>>();
    let mut reached = BTreeSet::new();
    let mut seen = BTreeSet::new();
    while let Some(place) = pending.pop() {
        let place = resolve.resolve(place);
        if place.fields != [0] || !seen.insert((place.value.get(), place.at)) {
            return None;
        }
        if let Some(&(id, writer)) = resolve.tails.get(&place.value.get()) {
            if !shape.definition_precedes(writer.exit(), place.at)
                || expected.get(&id)?.as_ref().ok()?.output.value != place.value
                || !reached.insert(id)
            {
                return None;
            }
        } else {
            pending.extend(resolve.copies(&place)?);
        }
    }
    (!reached.is_empty() && reached.len() == expected.len()).then_some(())
}

fn join(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    planning: &Planning,
    stored: &FullSpan,
    writers: &BTreeMap<u32, Result<Writer, Missing>>,
) -> Result<Joined, Missing> {
    let at = stored.result.frame.at;
    let missing = (
        at,
        "single-block tokens require their reserved prefix and all shared headers",
    );
    let n = dag
        .row_length(stored.input_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let p = dag
        .row_length(stored.prefix_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let one = dag.constant(1);
    // Each token replaces at least four bytes. The same literal-gap,
    // match, terminal and dynamic-header envelope as the block writer
    // applies once, with a separate bound on the stored alternative.
    let growth = affine(dag, n, 4, one, 597).ok_or(missing)?;
    let compressed = dag.binary(WorkOp::Add, p, growth).ok_or(missing)?;
    let initialized = bounded(
        dag.binary(WorkOp::Maximum, compressed, stored.extent.upper)
            .ok_or(missing)?,
    );
    let resolve = Resolver::new(shape);
    let LiteralPublication::SharedFlush {
        other_streams,
        final_append,
        ..
    } = literal_publication(shape, &resolve, dag, stored.result, initialized)
        .map_err(|at| (at, "the stored frame must reach the current optional flush"))?
    else {
        return Err(missing);
    };
    joined(shape, &resolve, other_streams, writers).ok_or(missing)?;
    let full = dag
        .with_constant(WorkOp::FloorDivide, n, 4)
        .ok_or(missing)?;
    let mut headers = Vec::new();
    for (&id, writer) in writers {
        let writer = writer.as_ref().map_err(|&err| err)?;
        let body = tail(shape, id).ok_or(missing)?;
        headers.push(
            output::header(
                shape,
                body,
                writer,
                stored.prefix,
                &planning.header_length_writers,
            )
            .ok_or((
                body.initialize(),
                "single-block headers must extend the reserved output",
            ))?,
        );
    }
    let mut effects = matched::emit(
        shape,
        dag,
        planning,
        matched::Encoding {
            writers,
            compressed: &headers,
            input: exact(n, 0),
            initialized,
            block_bytes: n,
            token_limit: full,
            at,
        },
    )?;
    effects.push(final_append);
    Ok(Joined {
        effects,
        headers,
        stored: stored.result,
        initialized,
    })
}
