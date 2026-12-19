//! Source-side effects of the ordinary byte writers. Selected lowering must
//! bind those effects to the actual views, counts and owner transitions.
use super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::{
    Action, Branch, CompactPortKind, Loop, Missing, Op, Primitive, Tail, Term, Value, header_runs,
    huffman_tree::binary,
    latest_write::{Place, Resolver},
    literal_quad, literal_terminal,
    shapes::{Shape, Site},
    stored_writer,
};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use header_runs::precode::writer as header_lengths;
#[path = "writer_reduced_stored.rs"]
pub(super) mod reduced_stored;
#[path = "writer_standalone.rs"]
pub(super) mod standalone;
#[path = "writer_direct.rs"]
pub(super) mod direct;
#[path = "writer_publication.rs"]
pub(super) mod publication;
#[path = "writer_regular.rs"]
pub(super) mod regular;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Serialize)]
pub(super) enum VisitDomain {
    PerActivation,
    WholeCall,
    PerAncestorVisit(u32),
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct WriterScope {
    pub(super) source: u32,
    pub(super) header: Site,
    pub(super) latch: Site,
    pub(super) parent: Option<u32>,
    pub(super) active: Expr,
    pub(super) terminal: Expr,
    pub(super) domain: VisitDomain,
}

impl WriterScope {
    pub(super) fn budget(
        self,
        dag: &mut WorkDag,
    ) -> Option<super::super::resources::production::Loop> {
        use super::super::resources::production::{Loop, Visits};
        let maximum = dag.binary(WorkOp::Add, self.active, self.terminal)?;
        let visits = match self.domain {
            VisitDomain::PerActivation => Visits::PerActivation(maximum),
            VisitDomain::WholeCall => Visits::WholeCall(maximum),
            VisitDomain::PerAncestorVisit(scope) => Visits::PerAncestorVisit { scope, visits: maximum },
        };
        Some(Loop { parent: self.parent, visits })
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub(super) struct InputSpan {
    /// Current row at the use, whose initialized length is the public length.
    pub(super) row: RowFact,
    /// Zero-based start and exclusive end from the caller's clipped interval.
    pub(super) begin: Value,
    pub(super) end: Value,
    pub(super) maximum_bytes: Expr,
    pub(super) whole_call_maximum_bytes: Expr,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub(super) enum ReadBound {
    /// The existing clipped interval, quad stride and partial-arm guards
    /// establish a one-based selector inside this span.
    Clipped(InputSpan),
    Initialized {
        maximum_selector: u64,
    },
    /// The producer certified this many written tokens in the current row.
    PopulatedPrefix { count: RowVersion, guard: Site },
    /// This branch proves ordinal < length of this exact row at the read.
    CurrentLength {
        length: RowVersion,
        guard: Site,
    },
}

#[derive(Clone, Copy, Debug, Serialize)]
pub(super) enum EffectKind {
    Reserve {
        additional: Value,
        requested: Expr,
    },
    AppendByte {
        byte: Value,
    },
    AppendLe {
        word: Value,
        count: Value,
    },
    AppendSpan {
        source: InputSpan,
        start: Value,
        count: Value,
    },
    Read {
        selector: Value,
        bound: ReadBound,
    },
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct WriterEffect {
    pub(super) site: Site,
    pub(super) scope: Option<u32>,
    pub(super) kind: EffectKind,
    pub(super) current: RowFact,
    pub(super) result: Option<RowFact>,
    /// A possible replacement copies the current initialized prefix.
    pub(super) copy_bytes: Option<Expr>,
    pub(super) initialized_bytes: Expr,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(super) struct FrameRow {
    pub(super) frame: RowVersion,
    pub(super) field: usize,
}

#[derive(Serialize)]
pub(super) struct LiteralResources {
    #[serde(skip)]
    ports: [usize; 2],
    pub(super) scopes: Vec<WriterScope>,
    pub(super) effects: Vec<WriterEffect>,
    pub(super) blocks: Expr,
    pub(super) initial: RowFact,
    pub(super) carried: RowFact,
    pub(super) stored_return: FrameRow,
    pub(super) compressed_return: FrameRow,
    pub(super) block_result: FrameRow,
    pub(super) returned: FrameRow,
    pub(super) extent: RowExtent,
    pub(super) stored_growth: Expr,
    pub(super) fixed_growth: Option<Expr>,
    pub(super) dynamic_growth: Option<Expr>,
    pub(super) publication: LiteralPublication,
}

#[derive(Serialize)]
pub(super) struct ReturnAlternative {
    pub(super) source: RowVersion,
    pub(super) fields: Vec<usize>,
}

#[derive(Serialize)]
pub(super) enum LiteralPublication {
    Returned {
        result: RowFact,
    },
    /// The required shape of the common final byte also holds along the
    /// literal path. An extent for each other incoming stream is still needed.
    SharedFlush {
        literal: FrameRow,
        other_streams: Vec<FrameRow>,
        other_returns: Vec<ReturnAlternative>,
        guard: Site,
        final_append: WriterEffect,
        no_byte: RowFact,
        returned: RowFact,
    },
}

pub(super) fn derive_literal(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    outer: u32,
    prefix: &literal_terminal::Prefix,
    stored: &BTreeMap<u32, stored_writer::Proof>,
    quads: &BTreeMap<u32, literal_quad::Proof>,
    terminals: &BTreeMap<u32, literal_terminal::Terminal>,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
    items: &BTreeMap<u32, header_runs::writer::Proof>,
) -> Result<LiteralResources, Missing> {
    let outer_tail = tail(shape, outer).ok_or((prefix.header, "literal writer has no caller"))?;
    let store = stored
        .get(&prefix.stored_writer)
        .filter(|store| store.parent == outer)
        .ok_or((prefix.header, "literal writer has no current stored arm"))?;
    let terminal = terminals
        .get(&prefix.token_terminal)
        .ok_or((prefix.header, "literal writer has no terminal proof"))?;
    let quad = quads
        .get(&terminal.literal_quad)
        .filter(|quad| quad.parent == prefix.token_terminal && quad.outer == outer)
        .ok_or((
            terminal.header,
            "literal terminal has no current quad proof",
        ))?;
    let missing = (
        prefix.header,
        "literal writer recurrence has an unproved extent or source row",
    );
    let n = dag
        .row_length(prefix.input_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let p = dag
        .row_length(prefix.initial_prefix_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let last = dag
        .with_constant(WorkOp::SaturatingSubtract, n, 1)
        .ok_or(missing)?;
    let active = dag
        .with_constant(
            WorkOp::FloorDivide,
            last,
            prefix.minimum_nonterminal_advance,
        )
        .ok_or(missing)?;
    let zero = dag.constant(0);
    let one = dag.constant(1);
    let blocks = dag.binary(WorkOp::Add, active, one).ok_or(missing)?;
    let mut scopes = vec![
        scope(outer, outer_tail, active, one, VisitDomain::WholeCall),
        scope(
            prefix.stored_writer,
            tail(shape, prefix.stored_writer).ok_or(missing)?,
            zero,
            dag.constant(store.visits),
            VisitDomain::PerActivation,
        ),
        scope(
            prefix.token_terminal,
            tail(shape, prefix.token_terminal).ok_or(missing)?,
            zero,
            blocks,
            VisitDomain::WholeCall,
        ),
        scope(
            terminal.literal_quad,
            tail(shape, terminal.literal_quad).ok_or(missing)?,
            dag.with_constant(WorkOp::FloorDivide, n, quad.stride)
                .ok_or(missing)?,
            blocks,
            VisitDomain::WholeCall,
        ),
    ];

    // The clipped spans are disjoint, and every writer extends the current
    // initialized prefix. The quads contribute at most (N + (stride-1)*B)
    // times their per-byte factor. Header and terminal bounds are per block.
    let per_byte = quad.maximum_bytes_per_visit / quad.stride;
    let rounding = per_byte.checked_mul(quad.stride - 1).ok_or(missing)?;
    let suffix = rounding
        .checked_add(terminal.maximum_byte_growth)
        .ok_or(missing)?;
    let stored_growth = affine(dag, n, 1, blocks, store.maximum_header_bytes).ok_or(missing)?;
    let fixed_growth = match prefix.fixed_header_append {
        Some(_) => Some(
            affine(
                dag,
                n,
                per_byte,
                blocks,
                suffix
                    .checked_add(prefix.fixed_maximum_header_growth)
                    .ok_or(missing)?,
            )
            .ok_or(missing)?,
        ),
        None => None,
    };
    let dynamic_growth = match prefix.dynamic_maximum_header_growth {
        Some(overhead) => Some(
            affine(
                dag,
                n,
                per_byte,
                blocks,
                suffix.checked_add(overhead).ok_or(missing)?,
            )
            .ok_or(missing)?,
        ),
        None => None,
    };
    // Use the per-block envelope: collapsing the whole-call totals with a
    // maximum alone would be wrong when different blocks choose different arms.
    let growth = affine(
        dag,
        n,
        prefix.maximum_growth_per_input_byte,
        blocks,
        prefix.maximum_growth_per_block,
    )
    .ok_or(missing)?;
    let peak = dag.binary(WorkOp::Add, p, growth).ok_or(missing)?;
    let extent = bounded(peak);
    let resolver = Resolver::new(shape);
    let reserve = initial_reserve(shape, &resolver, dag, outer_tail, store, n, p).ok_or((
        outer_tail.initialize(),
        "literal prefix reserve must preserve the borrowed length and use a proved request",
    ))?;
    let initial = reserve.result.ok_or(missing)?;
    let mut effects = vec![reserve];

    let cap = dag.constant(store.maximum_payload_bytes);
    let span_bytes = dag.binary(WorkOp::Minimum, n, cap).ok_or(missing)?;
    let input = |value, at| InputSpan {
        row: row(value, at, CompactPortKind::U8, exact(n, 0)),
        begin: store.start,
        end: store.end,
        maximum_bytes: span_bytes,
        whole_call_maximum_bytes: n,
    };
    stored_effects(shape, dag, store, extent, input, &mut effects)?;

    if let Some(fixed) = prefix.fixed_header_append {
        append(
            shape,
            dag,
            &mut effects,
            fixed,
            extent,
            prefix.fixed_maximum_header_growth,
        )?;
    }
    if let Some(id) = prefix.dynamic_header_writer {
        let proof = lengths
            .get(&id)
            .ok_or((prefix.header, "literal dynamic arm has no header sequence"))?;
        let items_proof = items.get(&proof.item_writer).ok_or((
            proof.header,
            "literal dynamic arm has no precode item sequence",
        ))?;
        let length_tail = tail(shape, id).ok_or((proof.header, "invalid precode length scope"))?;
        let item_tail = tail(shape, proof.item_writer)
            .ok_or((items_proof.header, "invalid precode item scope"))?;
        if length_tail.parent() != Some(outer) || item_tail.parent() != Some(outer) {
            return Err((proof.header, "literal precode phases changed caller"));
        }
        scopes.extend([
            scope(
                id,
                length_tail,
                dag.constant(proof.maximum_active_visits),
                one,
                VisitDomain::PerActivation,
            ),
            scope(
                proof.item_writer,
                item_tail,
                dag.constant(items_proof.maximum_items),
                one,
                VisitDomain::PerActivation,
            ),
        ]);
        for (site, bytes) in proof
            .flush_appends
            .into_iter()
            .zip(proof.maximum_flush_bytes)
        {
            append(shape, dag, &mut effects, site, extent, bytes)?;
        }
        append(
            shape,
            dag,
            &mut effects,
            items_proof.append,
            extent,
            items_proof.maximum_append_bytes,
        )?;
        for (site, kind, elements) in [
            (
                proof.width_reads[0],
                CompactPortKind::U8,
                items_proof.frequencies,
            ),
            (
                proof.width_reads[1],
                CompactPortKind::U32Row,
                items_proof.physical_code_elements,
            ),
            (
                items_proof.item_reads[0],
                CompactPortKind::U32Row,
                items_proof.physical_item_elements,
            ),
            (
                items_proof.item_reads[1],
                CompactPortKind::U32Row,
                items_proof.physical_code_elements,
            ),
            (
                items_proof.item_reads[2],
                CompactPortKind::U8,
                items_proof.frequencies,
            ),
        ] {
            let (source, selector) = read_operands(shape, site)?;
            let guard = current_length_guard(shape, site, source, selector).ok_or((
                site,
                "literal precode read must check the initialized length of its current row",
            ))?;
            let elements = dag.constant(elements);
            effects.push(read(
                shape,
                dag,
                site,
                row(source, site, kind, bounded(elements)),
                selector,
                guard,
            ));
        }
    }

    for &site in quad
        .full_input_reads
        .iter()
        .chain(&quad.partial_input_reads)
        .chain(quad.split.iter().map(|arms| &arms.input_read))
    {
        let (value, selector) = read_operands(shape, site)?;
        let span = input(value, site);
        effects.push(read(
            shape,
            dag,
            site,
            span.row,
            selector,
            ReadBound::Clipped(span),
        ));
    }
    let words = dag.constant(quad.codebook_maximum_elements);
    let codebook = RowExtent {
        exact: (quad.codebook_minimum_elements == quad.codebook_maximum_elements).then_some(words),
        minimum: quad.codebook_minimum_elements,
        ..bounded(words)
    };
    for (site, maximum_selector) in quad
        .full_code_reads
        .iter()
        .chain(&quad.partial_code_reads)
        .chain(quad.split.iter().map(|arms| &arms.code_read))
        .map(|&site| (site, 1 << u8::BITS))
        .chain([(terminal.end_symbol, terminal.end_selector)])
    {
        let (source, selector) = read_operands(shape, site)?;
        let current = row(source, site, CompactPortKind::U32Row, codebook);
        effects.push(read(
            shape,
            dag,
            site,
            current,
            selector,
            ReadBound::Initialized { maximum_selector },
        ));
    }
    append(
        shape,
        dag,
        &mut effects,
        quad.append,
        extent,
        quad.maximum_bytes_per_visit,
    )?;
    // The three continuations are mutually exclusive. Each writes at
    // most one accumulator word before the common terminal flush.
    if let Some(arms) = &quad.split {
        for site in [arms.single_append, arms.empty_append] {
            append(shape, dag, &mut effects, site, extent, 8)?;
        }
    }
    append(shape, dag, &mut effects, terminal.end_symbol_append, extent, 8)?;
    append(
        shape,
        dag,
        &mut effects,
        terminal.final_flush,
        extent,
        terminal.maximum_byte_growth - 8,
    )?;

    let carried = row(
        prefix.carried_prefix,
        outer_tail.latch(),
        CompactPortKind::U8,
        extent,
    );
    let result = frame(prefix.returned, outer_tail.exit());
    let publication = literal_publication(shape, &resolver, dag, result, extent).map_err(|at| {
        (
            at,
            "literal writer output must reach the exact returned public prefix",
        )
    })?;
    if let LiteralPublication::SharedFlush { other_streams, final_append, .. } = &publication
        && other_streams.is_empty()
    {
        effects.push(*final_append);
    }
    effects.sort_unstable_by_key(|effect| effect.site);
    if effects.windows(2).any(|pair| pair[0].site == pair[1].site) {
        return Err(missing);
    }
    Ok(LiteralResources {
        ports: [prefix.input_port, prefix.initial_prefix_port],
        scopes,
        effects,
        blocks,
        initial,
        carried,
        stored_return: frame(
            store.result,
            tail(shape, prefix.stored_writer).ok_or(missing)?.exit(),
        ),
        compressed_return: frame(
            terminal.returned,
            tail(shape, prefix.token_terminal).ok_or(missing)?.exit(),
        ),
        block_result: frame(prefix.block_result, outer_tail.finish()),
        returned: result,
        extent,
        stored_growth,
        fixed_growth,
        dynamic_growth,
        publication,
    })
}

fn stored_effects(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    store: &stored_writer::Proof,
    extent: RowExtent,
    input: impl Fn(Value, Site) -> InputSpan,
    effects: &mut Vec<WriterEffect>,
) -> Result<(), Missing> {
    for (site, bytes) in store.header_appends.into_iter().zip([1, 1, 2, 2]) {
        append(shape, dag, effects, site, extent, bytes)?;
    }
    let (operands, result) = operation(shape, store.payload, Primitive::SequenceAppendSublist)
        .ok_or((
            store.payload,
            "stored writer has no certified input span copy",
        ))?;
    let &[old, source, start, count] = operands else {
        return Err((store.payload, "stored writer span operands changed"));
    };
    let source = input(source, store.payload);
    effects.push(write(
        shape,
        store.payload,
        old,
        result,
        extent,
        extent,
        source.maximum_bytes,
        EffectKind::AppendSpan {
            source,
            start,
            count,
        },
    ));
    Ok(())
}

fn tail<'p>(shape: &Shape<'_, 'p>, id: u32) -> Option<&'p Tail> {
    let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
        return None;
    };
    Some(tail)
}

fn scope(
    source: u32,
    tail: &Tail,
    active: Expr,
    terminal: Expr,
    domain: VisitDomain,
) -> WriterScope {
    WriterScope {
        source,
        header: tail.header(),
        latch: tail.latch(),
        parent: tail.parent(),
        active,
        terminal,
        domain,
    }
}

fn affine(dag: &mut WorkDag, n: Expr, per_byte: u64, blocks: Expr, per_block: u64) -> Option<Expr> {
    let per_byte = dag.constant(per_byte);
    let per_block = dag.constant(per_block);
    let payload = dag.binary(WorkOp::Multiply, n, per_byte)?;
    let overhead = dag.binary(WorkOp::Multiply, blocks, per_block)?;
    dag.binary(WorkOp::Add, payload, overhead)
}

fn row(value: Value, at: Site, kind: CompactPortKind, extent: RowExtent) -> RowFact {
    RowFact {
        row: RowVersion { value, at },
        kind,
        extent,
    }
}

fn frame(value: Value, at: Site) -> FrameRow {
    FrameRow {
        frame: RowVersion { value, at },
        field: 0,
    }
}

#[path = "writer_match_effects.rs"]
pub(super) mod matched;

fn bounded(upper: Expr) -> RowExtent {
    RowExtent {
        exact: None,
        minimum: 0,
        upper,
        reservation: None,
    }
}

fn exact(length: Expr, minimum: u64) -> RowExtent {
    RowExtent {
        exact: Some(length),
        minimum,
        ..bounded(length)
    }
}

fn operation<'p>(
    shape: &Shape<'_, 'p>,
    site: Site,
    expected: Primitive,
) -> Option<(&'p [Value], Value)> {
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    (template.primitive() == expected).then_some((operands.as_ref(), *output))
}

pub(super) fn write(
    shape: &Shape<'_, '_>,
    site: Site,
    old: Value,
    result: Value,
    before: RowExtent,
    after: RowExtent,
    initialized_bytes: Expr,
    kind: EffectKind,
) -> WriterEffect {
    WriterEffect {
        site,
        scope: shape.scope(site),
        kind,
        current: row(old, site, CompactPortKind::U8, before),
        result: Some(row(result, site, CompactPortKind::U8, after)),
        copy_bytes: Some(before.upper),
        initialized_bytes,
    }
}

pub(super) fn append(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    effects: &mut Vec<WriterEffect>,
    site: Site,
    extent: RowExtent,
    bytes: u64,
) -> Result<(), Missing> {
    let missing = (
        site,
        "literal write must append on the current initialized prefix",
    );
    let (old, result, kind) = append_operands(shape, site).ok_or(missing)?;
    effects.push(write(
        shape,
        site,
        old,
        result,
        extent,
        extent,
        dag.constant(bytes),
        kind,
    ));
    Ok(())
}

fn append_operands(shape: &Shape<'_, '_>, site: Site) -> Option<(Value, Value, EffectKind)> {
    if let Some((&[before, byte], output)) = operation(shape, site, Primitive::SequenceAppend) {
        return Some((before, output, EffectKind::AppendByte { byte }));
    }
    let (&[before, word, count], output) =
        operation(shape, site, Primitive::SequenceAppendLeBytes)?
    else {
        return None;
    };
    Some((before, output, EffectKind::AppendLe { word, count }))
}

fn read_operands(shape: &Shape<'_, '_>, site: Site) -> Result<(Value, Value), Missing> {
    match operation(shape, site, Primitive::MatrixScalarAccess) {
        Some((&[row, selector], _)) => Ok((row, selector)),
        _ => Err((site, "literal read operation or selector changed")),
    }
}

fn read(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    site: Site,
    current: RowFact,
    selector: Value,
    bound: ReadBound,
) -> WriterEffect {
    WriterEffect {
        site,
        scope: shape.scope(site),
        kind: EffectKind::Read { selector, bound },
        current,
        result: None,
        copy_bytes: None,
        initialized_bytes: dag.constant(0),
    }
}

pub(super) fn current_length_guard(
    shape: &Shape<'_, '_>,
    read: Site,
    row: Value,
    selector: Value,
) -> Option<ReadBound> {
    let (at, args) = shape
        .primitive(selector, Op::U64WrappingAdd)
        .or_else(|| shape.primitive(selector, Op::U64Add))?;
    if !shape.definition_precedes(at, read) {
        return None;
    }
    header_runs::branches(shape, shape.scope(read)?).find_map(|(guard, test)| {
        let [ordinal, length] = binary(shape, test, Op::U64Lt, guard)?;
        let (length_at, [measured]) =
            stored_writer::operands_for(shape, length, Primitive::SequenceLength, guard)?;
        (row == measured && shape.plus_one(args, ordinal) && shape.true_edge_precedes(guard, read))
            .then_some(ReadBound::CurrentLength {
                length: RowVersion {
                    value: length,
                    at: length_at,
                },
                guard,
            })
    })
}

fn initial_reserve(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    dag: &mut WorkDag,
    outer: &Tail,
    store: &stored_writer::Proof,
    n: Expr,
    p: Expr,
) -> Option<WriterEffect> {
    let seed = *shape
        .pack(outer.seed(), outer.initialize())?
        .get(store.parent_prefix_lane)?;
    let (at, [old, additional]) =
        stored_writer::operands_for(shape, seed, Primitive::SequenceReserve, outer.initialize())?;
    if shape.borrowed_row(old, at)? != store.initial_prefix {
        return None;
    }
    let request = if let Some(additional) = shape.u64(additional) {
        dag.constant(additional)
    } else {
        let [overhead, length] = binary(shape, additional, Op::U64Add, at)?;
        let (use_length, [input]) =
            stored_writer::operands_for(shape, length, Primitive::SequenceLength, at)?;
        if shape.borrowed_row(input, use_length)? != store.input {
            return None;
        }
        let [factor, blocks] = binary(shape, overhead, Op::U64Mul, at)?;
        let (guard, test, [one, rounded]) = shape.boolean_selection(blocks, at)?;
        let [compared, zero] = binary(shape, test, Op::U64Eq, guard)?;
        let [biased, divisor] = binary(shape, rounded, Op::U64Div, guard)?;
        let [size, bias] = binary(shape, biased, Op::U64Add, guard)?;
        if compared != rounded
            || size != length
            || shape.u64(one) != Some(1)
            || shape.u64(zero) != Some(0)
        {
            return None;
        }
        let bias = dag.constant(shape.u64(bias)?);
        let biased = dag.binary(WorkOp::Add, n, bias)?;
        let rounded = dag.with_constant(WorkOp::FloorDivide, biased, shape.u64(divisor)?)?;
        let one = dag.constant(1);
        let blocks = dag.binary(WorkOp::Maximum, one, rounded)?;
        let factor = dag.constant(shape.u64(factor)?);
        let overhead = dag.binary(WorkOp::Multiply, factor, blocks)?;
        dag.binary(WorkOp::Add, overhead, n)?
    };
    let requested = dag.binary(WorkOp::Add, p, request)?;
    let before = exact(p, 0);
    let after = RowExtent {
        reservation: Some(requested),
        ..before
    };
    let result = resolver.resolve(Place::value(seed, outer.initialize()));
    if !result.fields.is_empty() || result.value != seed {
        return None;
    }
    Some(write(
        shape,
        at,
        old,
        seed,
        before,
        after,
        dag.constant(0),
        EffectKind::Reserve {
            additional,
            requested,
        },
    ))
}

fn completion(shape: &Shape<'_, '_>) -> Option<Site> {
    let mut complete = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let site = site as Site;
            (block.terminator() == Term::Scalar(Branch::Complete)
                && shape.facts.is_reachable(site) == Ok(true))
            .then_some(site)
        });
    let at = complete.next()?;
    if complete.next().is_some() {
        return None;
    }
    Some(at)
}

fn literal_publication(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    dag: &mut WorkDag,
    literal: FrameRow,
    extent: RowExtent,
) -> Result<LiteralPublication, Site> {
    let output = shape.plan().outputs()[0].value();
    let at = completion(shape).ok_or(literal.frame.at)?;
    let output_place = resolver.resolve(Place::value(output, at));
    if is_field(&output_place, literal)
        && shape.definition_precedes(literal.frame.at, output_place.at)
    {
        return Ok(LiteralPublication::Returned {
            result: row(output, at, CompactPortKind::U8, extent),
        });
    }
    // Independently flushed writers may be nested under several public
    // choices. Retain every sibling for the final publication join.
    let mut pending = vec![output_place];
    let mut visited = std::collections::BTreeSet::new();
    let mut final_flush = None;
    let mut other_returns = Vec::new();
    while let Some(alternative) = pending.pop() {
        let stream = resolver.resolve(alternative);
        if !visited.insert((stream.value.get(), stream.at, stream.fields.clone())) {
            return Err(stream.at);
        }
        if let Some(flush) = public_flush(
            shape,
            resolver,
            dag,
            stream.clone(),
            literal,
            extent,
            output,
            at,
        ) {
            if final_flush.replace(flush).is_some() {
                return Err(stream.at);
            }
        } else if stream.fields.is_empty()
            && shape.scope(stream.at).is_none()
            && let Some(arms) = resolver.copies(&stream)
        {
            pending.extend(arms.into_iter().rev());
        } else {
            other_returns.push(ReturnAlternative {
                source: RowVersion {
                    value: stream.value,
                    at: stream.at,
                },
                fields: stream.fields,
            });
        }
    }
    let mut final_flush = final_flush.ok_or(at)?;
    if let LiteralPublication::SharedFlush {
        other_returns: pending,
        ..
    } = &mut final_flush
    {
        *pending = other_returns;
    }
    Ok(final_flush)
}

fn public_flush(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    dag: &mut WorkDag,
    result: Place,
    literal: FrameRow,
    extent: RowExtent,
    output: Value,
    complete: Site,
) -> Option<LiteralPublication> {
    if !result.fields.is_empty() || shape.scope(result.at).is_some() {
        return None;
    }
    let [a, b] = resolver.copies(&result)?.try_into().ok()?;
    let split = |append: Place, unchanged: Place| {
        let at = shape.site(append.value)?;
        let (&[before, byte], updated) = operation(shape, at, Primitive::SequenceAppend)? else {
            return None;
        };
        let (stream, 0) = shape.frame_projection(before)? else {
            return None;
        };
        if updated != append.value
            || !shape.definition_precedes(at, append.at)
            || shape.frame_projection(unchanged.value) != Some((stream, 0))
            || !shape.definition_precedes(shape.site(unchanged.value)?, unchanged.at)
        {
            return None;
        }
        Some((append, unchanged, stream, before, byte, at))
    };
    let (append, unchanged, stream, before, byte, at) =
        split(a.clone(), b.clone()).or_else(|| split(b, a))?;
    let [word] = super::huffman_tree::scalar(shape, byte, Op::U64ToU8, at)?
        .try_into()
        .ok()?;
    let [word, mask] = binary(shape, word, Op::U64BitAnd, at)?;
    if shape.u64(mask) != Some(255) || shape.frame_projection(word) != Some((stream, 1)) {
        return None;
    }
    let guard = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(branch, _)| {
            let branch = branch as Site;
            let (test, _, _) = shape.branch(branch)?;
            let [count, zero] = binary(shape, test, Op::U64Gt, branch)?;
            if shape.u64(zero) != Some(0) || shape.frame_projection(count) != Some((stream, 2)) {
                return None;
            }
            let (selected, [(yes, yes_at), (no, no_at)]) =
                shape.values_selected_by(result.value, test, result.at)?;
            (selected == branch
                && (yes, yes_at) == (append.value, append.at)
                && (no, no_at) == (unchanged.value, unchanged.at))
                .then_some(branch)
        })?;

    let mut literal_present = false;
    let mut other_streams = Vec::new();
    let frame_at_use = resolver.resolve(Place::field(stream, 0, shape.site(before)?));
    let streams = resolver
        .copies(&frame_at_use)
        .unwrap_or_else(|| vec![frame_at_use]);
    for arm in streams {
        let place = resolver.resolve(arm);
        let &[field] = place.fields.as_slice() else {
            return None;
        };
        if is_field(&place, literal) {
            if literal_present || !shape.definition_precedes(literal.frame.at, place.at) {
                return None;
            }
            literal_present = true;
        } else {
            other_streams.push(FrameRow {
                frame: RowVersion {
                    value: place.value,
                    at: place.at,
                },
                field,
            });
        }
    }
    if !literal_present {
        return None;
    }
    let one = dag.constant(1);
    let peak = dag.binary(WorkOp::Add, extent.upper, one)?;
    let after = bounded(peak);
    Some(LiteralPublication::SharedFlush {
        literal,
        other_streams,
        other_returns: Vec::new(),
        guard,
        final_append: write(
            shape,
            at,
            before,
            append.value,
            extent,
            after,
            one,
            EffectKind::AppendByte { byte },
        ),
        no_byte: row(unchanged.value, unchanged.at, CompactPortKind::U8, extent),
        returned: row(output, complete, CompactPortKind::U8, after),
    })
}

fn is_field(place: &Place, expected: FrameRow) -> bool {
    place.value == expected.frame.value && place.fields == [expected.field]
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct JoinedPublication {
    pub(super) compressed: [FrameRow; 2],
    pub(super) stored: FrameRow,
    pub(super) guard: Site,
    pub(super) optional_byte: WriterEffect,
    pub(super) unchanged: RowFact,
    pub(super) returned: RowFact,
}

/// Join only the exact alternatives found at the public return. The selected
/// publication must still bind the surviving view and physical owner.
pub(super) fn join_publication(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    literal: &LiteralResources,
    matched: &super::match_blocks::output::MatchOutput,
    stored: &standalone::StandaloneStored,
) -> Result<JoinedPublication, Missing> {
    let LiteralPublication::SharedFlush {
        literal: literal_row,
        other_streams,
        other_returns,
        guard,
        final_append,
        no_byte,
        returned,
    } = &literal.publication
    else {
        return Err((
            literal.returned.frame.at,
            "shared publication requires the conditional final byte",
        ));
    };
    let missing = (
        returned.row.at,
        "public output requires every exact stored, literal, and match alternative",
    );
    let [matched_stream] = other_streams.as_slice() else {
        return Err(missing);
    };
    let [bypass] = other_returns.as_slice() else {
        return Err(missing);
    };
    if matched_stream.frame.value != matched.result.value
        || matched_stream.field != matched.field
        || !shape.definition_precedes(matched.result.at, matched_stream.frame.at)
        || bypass.source != stored.returned.frame
        || bypass.fields != [stored.returned.field]
        || literal.initial.row != matched.initial.row
        || literal.initial.extent.exact != matched.initial.extent.exact
        || matched.prefix_port != stored.prefix_port
    {
        return Err(missing);
    }
    let before = dag
        .binary(
            WorkOp::Maximum,
            literal.extent.upper,
            matched.initialized.upper,
        )
        .ok_or(missing)?;
    let after = dag
        .binary(WorkOp::Add, before, final_append.initialized_bytes)
        .ok_or(missing)?;
    let all = dag
        .binary(WorkOp::Maximum, after, stored.extent.upper)
        .ok_or(missing)?;
    let output = final_append.result.ok_or(missing)?;
    let optional_byte = WriterEffect {
        site: final_append.site,
        scope: final_append.scope,
        kind: final_append.kind,
        current: RowFact {
            extent: bounded(before),
            ..final_append.current
        },
        result: Some(RowFact {
            extent: bounded(after),
            ..output
        }),
        copy_bytes: Some(before),
        initialized_bytes: final_append.initialized_bytes,
    };
    Ok(JoinedPublication {
        compressed: [*literal_row, *matched_stream],
        stored: stored.returned,
        guard: *guard,
        optional_byte,
        unchanged: RowFact {
            extent: bounded(before),
            ..*no_byte
        },
        returned: RowFact {
            extent: bounded(all),
            ..*returned
        },
    })
}
