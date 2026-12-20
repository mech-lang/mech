//! A block writer can either finish the stream or pass its exact
//! output state to a stored interval and a final independent parser.
use super::super::super::{
    cursor_progress::{interval::Interval, sliding::blocks::Blocks as Sliding},
    match_blocks::project,
};
use super::super::{Action, Primitive, affine, bounded, direct};
use super::*;

pub(in super::super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    parent: u32,
    blocks: &Sliding,
    planning: &Planning,
    intervals: &BTreeMap<u32, Interval>,
    suffixes: &BTreeMap<u32, direct::Report>,
) -> Report {
    let mut writers = BTreeMap::new();
    let result = (|| {
        let missing = (
            blocks.reset.site,
            "each sliding token writer needs the current block result and limits",
        );
        let producer = tail(shape, blocks.block).ok_or(missing)?;
        let current = |v, at| {
            project(shape, v) == Some((producer.result(), 3))
                && shape.definition_precedes(producer.exit(), at)
        };
        let end = shape
            .plan()
            .iterations()
            .iter()
            .find_map(|cycle| {
                let super::super::Loop::Tail(writer) = cycle else {
                    return None;
                };
                let init = writer.initialize();
                if writer.parent() != Some(parent) {
                    return None;
                }
                let seed = shape.pack(writer.seed(), init)?;
                if !matches!(seed.len(), 11 | 13)
                    || !current(seed[7], init)
                    || project(shape, seed[5]) != Some((producer.result(), 5))
                {
                    return None;
                }
                Some(seed[5])
            })
            .ok_or(missing)?;
        writers = relative::writers(
            shape,
            Some(parent),
            blocks.port,
            [blocks.begin, end],
            blocks.maximum,
            blocks.fields,
            current,
        );
        if writers.len() != 2 {
            return Err(missing);
        }
        let geometry = Traversal {
            port: blocks.port,
            begin: blocks.begin,
            end,
            last: blocks.final_bit,
            minimum_advance: blocks.minimum_advance,
            maximum_span: blocks.maximum_span,
            prefix: 1,
            token_limit: blocks.tokens,
            match_width: blocks.minimum,
            direct: None,
        };
        let mut joined = traverse(shape, dag, parent, &geometry, planning, &writers)?;
        let outer = tail(shape, parent).ok_or(missing)?;
        let init = outer.initialize();
        let seed = shape.pack(outer.seed(), init).ok_or(missing)?;
        let (_, choice, [begin, length]) = shape
            .boolean_selection(*seed.get(10).ok_or(missing)?, init)
            .ok_or(missing)?;
        let (id, interval) = intervals
            .iter()
            .find(|(_, i)| {
                i.port == blocks.port
                    && i.selected == choice
                    && i.begin == begin
                    && i.length == length
            })
            .ok_or(missing)?;
        let suffix = suffixes
            .iter()
            .find_map(|(&id, suffix)| {
                let body = tail(shape, id)?;
                let init = body.initialize();
                let seed = shape.pack(body.seed(), init)?;
                (seed.get(5..7)? == [interval.end, interval.length]
                    && shape.true_edge_precedes(interval.entry, init))
                .then_some(suffix)
            })
            .ok_or((
                interval.entry,
                "missing direct parser of the trailing interval",
            ))?;
        finish(shape, dag, planning, *id, interval, &mut joined, suffix)?;
        Ok(joined)
    })();
    Report { writers, result }
}

fn stored(shape: &Shape<'_, '_>, id: u32) -> Option<(u32, stored_writer::WriteStep)> {
    shape.plan().blocks().iter().enumerate().find_map(|(i,b)|{
        if b.iteration()!=Some(id) || !matches!(b.action(),Action::LibraryCall{template,..} if template.primitive()==Primitive::SequenceAppendSublist){return None;}
        let at=i as u32;
        Some((at,stored_writer::standalone(shape,id,at)?))
    })
}

fn finish(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    planning: &Planning,
    id: u32,
    interval: &Interval,
    joined: &mut Joined,
    suffix: &direct::Report,
) -> Result<(), Missing> {
    let at = interval.entry;
    let bad = (
        at,
        "the selected interval and its suffix must continue the latest output state",
    );
    let [island, rest] = interval.scopes.as_slice() else {
        return Err(bad);
    };
    if island.source != id {
        return Err(bad);
    }
    let (start, first) = stored(shape, id).ok_or(bad)?;
    let (last, second) = stored(shape, rest.source).ok_or(bad)?;
    let out = joined.output.result;
    let init = tail(shape, rest.source).ok_or(bad)?.initialize();
    if !shape.definition_precedes(out.at, at)
        || !shape.definition_precedes(first.exit, init)
        || [first.begin, first.end, second.begin, second.end]
            != [interval.begin, interval.end, interval.end, interval.length]
        || [first.final_flag, second.final_flag].map(|v| shape.u64(v)) != [Some(0), Some(1)]
    {
        return Err((
            start,
            "stored intervals must consume adjoining spans with the correct terminal bits",
        ));
    }
    if state_frame(shape, first.state_seed) != Some(out.value) {
        return Err((
            start,
            "the stored interval must use the three projections of the preceding block",
        ));
    }
    if state_frame(shape, second.state_seed) != Some(first.result) {
        return Err((
            last,
            "the stored suffix must use the three projections of the stored interval",
        ));
    }
    let n = dag
        .row_length(interval.port, CompactPortKind::U8)
        .ok_or(bad)?;
    let one = dag.constant(1);
    let chunks = dag
        .with_constant(WorkOp::FloorDivide, n, first.chunk)
        .and_then(|v| dag.binary(WorkOp::Add, v, one))
        .ok_or(bad)?;
    let span = affine(dag, n, 1, chunks, stored_writer::MAXIMUM_HEADER_BYTES).ok_or(bad)?;
    let carried = dag
        .binary(WorkOp::Add, joined.output.initialized.upper, span)
        .ok_or(bad)?;
    let mut compressed = Vec::new();
    for (&writer_id, writer) in &suffix.writers {
        let writer = writer.as_ref().map_err(|&err| err)?;
        let body = tail(shape, writer_id).ok_or(bad)?;
        if !shape.definition_precedes(first.exit, body.initialize())
            || !shape.true_edge_precedes(at, body.initialize())
        {
            return Err((
                body.initialize(),
                "the stored interval must precede the suffix writer on the selected edge",
            ));
        }
        compressed.push(
            output::header(
                shape,
                body,
                writer,
                second.state_seed[0],
                &planning.header_length_writers,
                None,
            )
            .ok_or((
                body.initialize(),
                "suffix headers must extend the preceding stored interval",
            ))?,
        );
    }
    let (rate, overhead) = output::growth(&compressed, suffix.minimum).ok_or(bad)?;
    let coded = affine(dag, n, rate, one, overhead).ok_or(bad)?;
    let suffix_bytes = dag.binary(WorkOp::Maximum, span, coded).ok_or(bad)?;
    let upper = dag.binary(WorkOp::Add, carried, suffix_bytes).ok_or(bad)?;
    let extent = bounded(upper);
    let resolver = Resolver::new(shape);
    let LiteralPublication::SharedFlush {
        other_streams,
        final_append,
        ..
    } = literal_publication(shape, &resolver, dag, frame(out.value, out.at), extent)
        .map_err(|at| (at, "hybrid result must reach the optional final byte"))?
    else {
        return Err(bad);
    };
    let bad = (
        final_append.site,
        "the other stream at the public flush must be this interval's suffix",
    );
    let [other] = other_streams.as_slice() else {
        return Err(bad);
    };
    if !shape.true_edge_precedes(at, other.frame.at) {
        return Err(bad);
    }
    direct::joined(
        shape,
        &resolver,
        other_streams,
        &suffix.writers,
        Some((rest.source, second.result)),
    )
    .ok_or((
        second.exit,
        "suffix must return exactly the stored result and both alternative writers",
    ))?;
    let token_limit = dag
        .with_constant(WorkOp::FloorDivide, n, suffix.minimum)
        .ok_or(bad)?;
    let effects = &mut joined.effects;
    standalone::chunks(shape, dag, start, &first, n, bounded(carried), effects)?;
    standalone::chunks(shape, dag, last, &second, n, extent, effects)?;
    effects.extend(matched::emit(
        shape,
        dag,
        planning,
        matched::Encoding {
            writers: &suffix.writers,
            compressed: &compressed,
            input: exact(n, 0),
            initialized: extent,
            block_bytes: n,
            token_limit,
            at,
        },
    )?);
    effects.push(final_append);
    Ok(())
}
