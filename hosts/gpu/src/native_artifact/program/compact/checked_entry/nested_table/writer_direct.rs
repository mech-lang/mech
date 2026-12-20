//! Match rows consumed by a single adaptive writer. All incoming
//! streams must belong to this same invocation of the parser.
use super::super::{
    Planning,
    fixed_alphabets::Alphabets,
    cursor_progress::short,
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
use crate::native_artifact::compact_runtime::RelativeFields;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(in super::super) struct Report {
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(super) minimum: u64,
    pub(super) writers: BTreeMap<u32, Result<Writer, Missing>>,
    pub(in super::super) histogram: Option<[WriterScope; 2]>,
    pub(in super::super) result: Result<Joined, Missing>,
}

#[derive(Serialize)]
pub(in super::super) struct Joined {
    pub(in super::super) effects: Vec<WriterEffect>,
    headers: Vec<CompressedOutput>,
    pub(super) stored: FrameRow,
    #[serde(skip)]
    pub(super) ports: [usize; 2],
    #[serde(skip)]
    pub(super) final_append: WriterEffect,
    initialized: RowExtent,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parser: u32,
    certificate: &match_dense_interior::Certificate,
    planning: &Planning,
    spans: &BTreeMap<u32, FullSpan>,
    intervals: &BTreeMap<u32, super::super::cursor_progress::interval::Interval>,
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
    let bytes = dag.row_length(port, CompactPortKind::U8)?;
    let minimum = certificate.minimum;
    let token_limit = dag.with_constant(WorkOp::FloorDivide, bytes, minimum)?;
    consume(
        shape,
        dag,
        planning,
        spans,
        body,
        [begin, end],
        port,
        full_span,
        token_limit,
        minimum,
        certificate.maximum,
        certificate.fields,
        None,
    )
}

pub(in super::super) fn short_stream(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parser: u32,
    proof: &short::Proof,
    planning: &Planning,
    spans: &BTreeMap<u32, FullSpan>,
    alphabet: &Alphabets,
) -> Option<Report> {
    let body = tail(shape, parser)?;
    if proof.result.value != body.result() || proof.result.at != body.exit() {
        return None;
    }
    let begin = *shape.pack(body.seed(), body.initialize())?.get(3)?;
    if shape.u64(begin) != Some(0) {
        return None;
    }
    consume(
        shape,
        dag,
        planning,
        spans,
        body,
        [begin, proof.length],
        proof.port,
        true,
        proof.tokens,
        proof.minimum,
        proof.maximum,
        proof.fields,
        Some(alphabet),
    )
}

fn consume(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    planning: &Planning,
    spans: &BTreeMap<u32, FullSpan>,
    body: &super::Tail,
    [begin, end]: [super::Value; 2],
    port: usize,
    full_span: bool,
    token_limit: super::Expr,
    minimum: u64,
    maximum: u64,
    fields: RelativeFields,
    direct: Option<&Alphabets>,
) -> Option<Report> {
    let public = shape.plan().inputs()[port].value();
    let resolve = Resolver::new(shape);
    let current = |tokens, at| {
        let result = resolve.resolve(Place::value(tokens, at));
        result.value == body.result()
            && result.fields == [1]
            && shape.definition_precedes(body.exit(), result.at)
    };
    let writers = relative::writers(shape, None, port, [begin, end], maximum, fields, current);
    let missing = (
        body.exit(),
        "a direct window must return the latest stored or compressed output",
    );
    let mut result = Err(missing);
    for span in spans
        .values()
        .filter(|span| full_span && span.input_port == port)
    {
        result = join(
            shape,
            dag,
            planning,
            span,
            &writers,
            token_limit,
            minimum,
            direct,
        );
        if result.is_ok() {
            break;
        }
    }
    let bytes = dag.row_length(port, CompactPortKind::U8)?;
    let histogram = if direct.is_none() {
        match_histogram::direct_visits(shape, dag, public, [begin, end], bytes, fields, current)
    } else {
        None
    };
    // Traversal counts depend only on the certified parser row and
    // ordered gaps. The carried prefix is a separate write obligation.
    let full = dag.with_constant(WorkOp::FloorDivide, bytes, 4)?;
    let one = dag.constant(1);
    let runs = dag.binary(WorkOp::Add, token_limit, one)?;
    let mut scopes = Vec::new();
    for (&id, writer) in &writers {
        let Ok(writer) = writer else { continue };
        let body = tail(shape, id)?;
        let gap = tail(shape, writer.literal_run)?;
        scopes.push(scope(id, body, token_limit, one, VisitDomain::WholeCall));
        scopes.push(scope(
            writer.literal_run,
            gap,
            full,
            runs,
            VisitDomain::WholeCall,
        ));
    }
    Some(Report {
        minimum,
        scopes,
        writers,
        histogram,
        result,
    })
}

pub(super) fn joined(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    inputs: Vec<FrameRow>,
    expected: &BTreeMap<u32, Result<Writer, Missing>>,
    stored: Option<(u32, super::Value)>,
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
                || (stored != Some((id, place.value))
                    && expected.get(&id)?.as_ref().ok()?.output.value != place.value)
                || !reached.insert(id)
            {
                return None;
            }
        } else {
            pending.extend(resolve.copies(&place)?);
        }
    }
    (!expected.is_empty() && reached.len() == expected.len() + usize::from(stored.is_some()))
        .then_some(())
}

fn join(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    planning: &Planning,
    stored: &FullSpan,
    writers: &BTreeMap<u32, Result<Writer, Missing>>,
    token_limit: super::Expr,
    minimum: u64,
    direct: Option<&Alphabets>,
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
                direct,
            )
            .ok_or((
                body.initialize(),
                "single-block headers must extend the reserved output",
            ))?,
        );
    }
    let (rate, overhead) = output::growth(&headers, minimum).ok_or(missing)?;
    let growth = affine(dag, n, rate, one, overhead).ok_or(missing)?;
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
    joined(shape, &resolve, other_streams, writers, None).ok_or(missing)?;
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
            token_limit,
            at,
        },
    )?;
    effects.push(final_append);
    Ok(Joined {
        effects,
        headers,
        stored: stored.result,
        ports: [stored.input_port, stored.prefix_port],
        final_append,
        initialized,
    })
}
