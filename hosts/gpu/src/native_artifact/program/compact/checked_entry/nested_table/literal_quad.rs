//! Bound the stride-four literal payload of the empty-token block caller.
use super::{
    Action, Loop, Missing, Op, Primitive, Scalar, Tail, Value, header_runs,
    huffman_tree::{binary, scalar},
    latest_write::{Place, Resolver},
    phases,
    shapes::{Shape, Site},
    stored_writer::{self, byte_literal as byte, operands_for as operation_value},
};
use mech_core::{ValueData, snapshot::SequenceView};
use mech_engine::native_artifact::{NativeStructuralObservation, NativeStructuralStep};
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "paired_literal_gap.rs"]
pub(super) mod pair;
#[path = "literal_split.rs"]
pub(super) mod split;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) parent: u32,
    pub(super) outer: u32,
    input: Value,
    begin: Value,
    end: Value,
    pub(super) stride: u64,
    maximum_span: u64,
    maximum_visits: u64,
    pub(super) codebook_minimum_elements: u64,
    #[serde(skip)]
    pub(super) codebook_maximum_elements: u64,
    pub(super) full_input_reads: Vec<Site>,
    pub(super) partial_input_reads: Vec<Site>,
    pub(super) full_code_reads: Vec<Site>,
    pub(super) partial_code_reads: Vec<Site>,
    pub(super) append: Site,
    current_prefix: Value,
    appended_prefix: Value,
    returned_state: Value,
    pub(super) next_prefix_append: Site,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) split: Option<split::Split>,
    pub(super) maximum_bytes_per_visit: u64,
    maximum_byte_growth: u64,
    #[serde(skip)]
    pub(super) terminal_guard: Value,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    stored: &BTreeMap<u32, stored_writer::Proof>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    headers: &BTreeMap<u32, Result<header_runs::Proof, Missing>>,
) -> BTreeMap<u32, Proof> {
    if stored.is_empty() {
        return BTreeMap::new();
    }
    let resolver = Resolver::new(shape);
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(at, block)| {
            let at = at as Site;
            let id = block.iteration()?;
            let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            let ([prefix, _, width], output) =
                operation(shape, at, Primitive::SequenceAppendLeBytes)?;
            if byte(shape, width) != Some(8) || shape.facts.is_reachable(at) != Ok(true) {
                return None;
            }
            let body = body(shape, id, tail, at, prefix)?;
            let parent = tail.parent()?;
            let Loop::Tail(token) = &shape.plan().iterations()[parent as usize] else {
                return None;
            };
            let outer = token.parent()?;
            let (span, caller) = stored
                .values()
                .filter(|proof| proof.parent == outer)
                .find_map(|proof| Some((proof, caller(shape, tail, token, parent, proof)?)))?;
            let [minimum_codewords, maximum_codewords] =
                codebook(shape, &resolver, phases, headers, token, caller.words)?;
            if minimum_codewords <= (1 << u8::BITS) {
                return None;
            }
            let reads = reads(shape, id, at, &body)?;
            let maximum_visits = span.maximum_payload_bytes.div_ceil(4);
            Some((
                id,
                Proof {
                    header: tail.header(),
                    backedge: [tail.latch(), tail.header()],
                    parent,
                    outer,
                    input: span.input,
                    begin: span.start,
                    end: span.end,
                    stride: 4,
                    maximum_span: span.maximum_payload_bytes,
                    maximum_visits,
                    codebook_minimum_elements: minimum_codewords,
                    codebook_maximum_elements: maximum_codewords,
                    full_input_reads: reads.full_input,
                    partial_input_reads: reads.partial_input,
                    full_code_reads: reads.full_words,
                    partial_code_reads: reads.partial_words,
                    append: at,
                    current_prefix: prefix,
                    appended_prefix: output,
                    returned_state: tail.result(),
                    next_prefix_append: caller.next_prefix_append,
                    split: caller.split,
                    maximum_bytes_per_visit: 8,
                    maximum_byte_growth: maximum_visits.checked_mul(8)?,
                    terminal_guard: caller.terminal_guard,
                },
            ))
        })
        .collect()
}

struct Caller {
    words: Value,
    next_prefix_append: Site,
    split: Option<split::Split>,
    terminal_guard: Value,
}

fn caller(
    shape: &Shape<'_, '_>,
    child: &Tail,
    token: &Tail,
    token_id: u32,
    span: &stored_writer::Proof,
) -> Option<Caller> {
    let outer_id = span.parent;
    let Loop::Tail(outer) = &shape.plan().iterations()[outer_id as usize] else {
        return None;
    };
    shape.tail_geometry(token_id, token)?;
    let init = token.initialize();
    let &[
        old_prefix,
        old_bits,
        old_count,
        input,
        begin,
        end,
        position,
        tokens,
        words,
        index,
        count,
    ] = shape.pack(token.seed(), init)?
    else {
        return None;
    };
    if begin != span.start
        || position != begin
        || end != span.end
        || shape.u64(index) != Some(0)
        || shape.borrowed_row(input, init)? != span.input
        || shape.lane(outer.carrier(), begin).is_none()
    {
        return None;
    }
    let end_defs = shape
        .facts
        .definition_sites(end.get())
        .ok()?
        .iter()
        .map(|def| def.site())
        .collect::<Option<Vec<_>>>()?;
    if !shape.definition_precedes(shape.site(begin)?, init)
        || !shape.current_precedes(&end_defs, init, Some(outer_id))
    {
        return None;
    }
    let (measure, [measured]) = operation_value(shape, count, Primitive::SequenceLength, init)?;
    let lane = shape.lane(outer.carrier(), tokens)?;
    if measured != tokens
        || !shape.invariant_lane(outer, lane)
        || !shape.definition_precedes(shape.site(tokens)?, measure)
    {
        return None;
    }
    let seed = shape.pack(outer.seed(), outer.initialize())?;
    let (_, [_element, _capacity]) = operation_value(
        shape,
        *seed.get(lane as usize)?,
        Primitive::SequenceWithCapacity,
        outer.initialize(),
    )?;
    let (rank, count) = shape.rank_guard(token_id, token)?;
    let carrier = token.carrier();
    if shape.lane(carrier, rank) != Some(9) || shape.lane(carrier, count) != Some(10) {
        return None;
    }
    let more = header_runs::branches(shape, token_id).find_map(|(site, test)| {
        (binary(shape, test, Op::U64Lt, site) == Some([rank, count])
            && shape.true_edge_precedes(site, token.latch()))
        .then_some(test)
    })?;
    if !dominates_edge(shape, token_id, more, false, token.finish()) {
        return None;
    }
    let child_init = child.initialize();
    let &[prefix, bits, bitcount, loan, from, to, codebook] =
        shape.pack(child.seed(), child_init)?
    else {
        return None;
    };
    let roles = [prefix, bits, bitcount, loan, from, codebook];
    if roles
        .into_iter()
        .zip([0, 1, 2, 3, 6, 8])
        .any(|(v, ordinal)| shape.lane(carrier, v) != Some(ordinal))
    {
        return None;
    }
    let (_, [_, (unchanged_end, _)]) = shape.values_selected_by(to, more, child_init)?;
    if shape.lane(carrier, unchanged_end) != Some(5) {
        return None;
    }
    let enter = header_runs::branches(shape, token_id).find_map(|(site, test)| {
        (binary(shape, test, Op::U64Lt, site) == Some([from, to])
            && shape.true_edge_precedes(site, child_init))
        .then_some(test)
    })?;
    // The child runs only for the nonempty span on the sole token exit
    // visit. Its entire byte/bit frame reaches the caller's accumulator.
    let next_prefix_append =
        shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .find_map(|(site, block)| {
                let site = site as Site;
                if block.iteration() != Some(token_id) {
                    return None;
                }
                let ([write_prefix, _, width], _) =
                    operation(shape, site, Primitive::SequenceAppendLeBytes)?;
                if byte(shape, width) != Some(8) {
                    return None;
                }
                let (frame, 0) = shape.frame_projection(write_prefix)? else {
                    return None;
                };
                let (_, [(active, at), (idle, inactive)]) =
                    shape.values_selected_by(frame, enter, shape.site(write_prefix)?)?;
                let unchanged = shape.pack(idle, inactive)?;
                if active != child.result()
                    || !shape.definition_precedes(child.exit(), at)
                    || unchanged != [prefix, bits, bitcount]
                {
                    return None;
                }
                Some(site)
            });
    let (next_prefix_append, split) = match next_prefix_append {
        Some(append) => (append, None),
        None => {
            let split = split::derive(shape, token_id, token, child, enter)?;
            (split.run_append, Some(split))
        }
    };
    // The three initial fields must refer to a single header result or to
    // the explicit carried row and bit state of the reduced caller.
    let all_from_header = shape
        .frame_projection(old_prefix)
        .is_some_and(|(frame, ordinal)| {
            ordinal == 0
                && shape.frame_projection(old_bits) == Some((frame, 1))
                && shape.frame_projection(old_count) == Some((frame, 2))
        });
    if !all_from_header
        && [old_prefix, old_bits, old_count]
            .into_iter()
            .zip([1, 2, 3])
            .any(|(value, lane)| shape.lane(outer.carrier(), value) != Some(lane))
    {
        return None;
    }
    Some(Caller {
        words,
        next_prefix_append,
        split,
        terminal_guard: more,
    })
}

pub(super) fn codebook(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    headers: &BTreeMap<u32, Result<header_runs::Proof, Missing>>,
    token: &Tail,
    words: Value,
) -> Option<[u64; 2]> {
    let init = token.initialize();
    let fixed = |value, at| {
        // A one-shot writer reserves the fixed codebook in its own
        // activation. A repeated writer must preserve the outer lane.
        let (reserved, before) = if let Some(id) = token.parent() {
            let Loop::Tail(outer) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            let lane = shape.lane(outer.carrier(), value)?;
            if !shape.invariant_lane(outer, lane) || !shape.definition_precedes(shape.site(value)?, at)
            {
                return None;
            }
            let seed = shape.pack(outer.seed(), outer.initialize())?;
            (*seed.get(lane as usize)?, outer.initialize())
        } else {
            (value, at)
        };
        let (_, [constant, _]) =
            operation_value(shape, reserved, Primitive::SequenceReserve, before)?;
        let table = shape
            .plan()
            .constants()
            .iter()
            .find(|entry| entry.value() == constant)?
            .constant();
        let ValueData::Matrix(matrix) = table.data() else {
            return None;
        };
        let count = match matrix.elements() {
            SequenceView::U32(words) => words.len(),
            SequenceView::Values(words)
                if words.iter().all(|word| matches!(word, ValueData::U32(_))) =>
            {
                words.len()
            }
            _ => return None,
        };
        u64::try_from(count).ok()
    };
    if let Some(count) = fixed(words, init) {
        return Some([count, count]);
    }
    let (_, select, [standard, packed]) = shape.boolean_selection(words, init)?;
    let (_, [(_, fixed_at), (_, dynamic_at)]) = shape.values_selected_by(words, select, init)?;
    let literal_count = fixed(standard, fixed_at)?;
    let field = resolver.resolve(Place::value(packed, dynamic_at));
    let &(alphabet, builder) = resolver.tails.get(&field.value.get())?;
    let phase = phases.get(&alphabet)?.as_ref().ok()?;
    if phase.body_visits != 3 || !shape.definition_precedes(builder.exit(), field.at) {
        return None;
    }
    let returned = header_runs::writer::visit_source(
        shape,
        resolver,
        phase,
        2,
        field.copy_from(builder.returned(), builder.finish()),
    )?;
    let &[lane] = returned.fields.as_slice() else {
        return None;
    };
    if returned.value != builder.carrier() {
        return None;
    }
    let carried = *shape.pack(builder.next(), builder.latch())?.get(lane)?;
    let combined = header_runs::writer::visit_source(
        shape,
        resolver,
        phase,
        1,
        Place::value(carried, builder.latch()),
    )?;
    let append = shape.site(combined.value)?;
    if !combined.fields.is_empty() || !shape.definition_precedes(append, combined.at) {
        return None;
    }
    let count = headers.iter().find_map(|(&id, proof)| {
        let proof = proof.as_ref().ok()?;
        let (site, count) = proof.assembled_codebook();
        (site == append
            && shape.plan().iterations()[id as usize].as_ref().parent() == Some(alphabet))
        .then_some(count)
    })?;
    Some([literal_count.min(count), literal_count.max(count)])
}

#[derive(Serialize)]
pub(super) struct RunEffects {
    pub(super) append: Site,
    pub(super) input: Vec<Site>,
    pub(super) codes: Vec<Site>,
}

pub(super) fn checked_run(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<RunEffects> {
    shape.plan().blocks().iter().enumerate().find_map(|(site, block)| {
        let site = site as Site;
        if block.iteration() != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
            return None;
        }
        let ([prefix, _, width], _) = operation(shape, site, Primitive::SequenceAppendLeBytes)?;
        if byte(shape, width) != Some(8) {
            return None;
        }
        let body = body(shape, id, tail, site, prefix)?;
        let reads = reads(shape, id, site, &body)?;
        Some(RunEffects {
            append: site,
            input: reads.full_input.into_iter().chain(reads.partial_input).collect(),
            codes: reads.full_words.into_iter().chain(reads.partial_words).collect(),
        })
    })
}

struct Body {
    input: Value,
    position: Value,
    remaining: Value,
    full: Value,
    codebook: Value,
    projections: [Site; 3],
}

fn body(shape: &Shape<'_, '_>, id: u32, tail: &Tail, append: Site, prefix: Value) -> Option<Body> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let finish = tail.finish();
    let carrier = tail.carrier();
    let &[bytes, bitbuf, bitcount, input, advance, end, codebook] =
        shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    let [position, stride] = binary(shape, advance, Op::U64WrappingAdd, latch)?;
    if shape.u64(stride) != Some(4)
        || [prefix, input, position, end, codebook]
            .into_iter()
            .zip([0, 3, 4, 5, 6])
            .any(|(v, ordinal)| shape.lane(carrier, v) != Some(ordinal))
    {
        return None;
    }
    let (full, remaining) = header_runs::branches(shape, id).find_map(|(site, predicate)| {
        let [remaining, stride] = binary(shape, predicate, Op::U64Ge, site)?;
        (shape.u64(stride) == Some(4)
            && binary(shape, remaining, Op::U64WrappingSub, site) == Some([end, position]))
        .then_some((predicate, remaining))
    })?;
    let more = header_runs::branches(shape, id).find_map(|(site, test)| {
        let [quad, within] = binary(shape, test, Op::BoolAnd, site)?;
        (quad == full
            && binary(shape, within, Op::U64Lt, site) == Some([advance, end])
            && shape.true_edge_precedes(site, latch))
        .then_some(test)
    })?;
    if !dominates_edge(shape, id, more, false, finish) {
        return None;
    }
    let (state, 0) = shape.frame_projection(bytes)? else {
        return None;
    };
    if shape.frame_projection(bitbuf) != Some((state, 1))
        || shape.frame_projection(bitcount) != Some((state, 2))
        || shape.packed_source(tail.returned(), finish) != state
        || !matches!(shape.action(tail.exit()),Action::Scalar(Scalar::Copy{source,output}) if (*source,*output)==(tail.returned(),tail.result()))
    {
        return None;
    }
    let use_site = shape.site(bytes)?;
    let writing = accumulation(shape, id, append, state, use_site)?;
    if shape.lane(carrier, writing.bits) != Some(1) || shape.lane(carrier, writing.count) != Some(2)
    {
        return None;
    }
    Some(Body {
        input,
        position,
        remaining,
        full,
        codebook,
        projections: [use_site, shape.site(bitbuf)?, shape.site(bitcount)?],
    })
}

pub(super) struct Accumulation {
    pub(super) prefix: Value,
    pub(super) bits: Value,
    pub(super) count: Value,
    pub(super) code: Value,
    pub(super) width: Value,
}

pub(super) fn accumulation(
    shape: &Shape<'_, '_>,
    id: u32,
    append: Site,
    state: Value,
    use_site: Site,
) -> Option<Accumulation> {
    let ([prefix, word, octets], updated) =
        operation(shape, append, Primitive::SequenceAppendLeBytes)?;
    if byte(shape, octets) != Some(8) {
        return None;
    }
    let flush = header_runs::branches(shape, id).find_map(|(site, test)| {
        let [total, limit] = binary(shape, test, Op::U64Ge, site)?;
        (shape.u64(limit) == Some(64) && shape.true_edge_precedes(site, append))
            .then_some((test, total, limit))
    })?;
    let (test, total, limit) = flush;
    let (_, [(written, where_written), (idle, where_idle)]) =
        shape.values_selected_by(state, test, use_site)?;
    let &[out, remnant, remainder] = shape.pack(written, where_written)? else {
        return None;
    };
    let [old_bits, shifted] = binary(shape, word, Op::U64BitOr, append)?;
    let [code, old_count] = binary(shape, shifted, Op::U64ShlWrap, append)?;
    let [count, width] = binary(shape, total, Op::U64WrappingAdd, append)?;
    let [remnant_code, shift] = binary(shape, remnant, Op::U64ShrWrap, where_written)?;
    if out != updated
        || !shape.definition_precedes(append, where_written)
        || shape.pack(idle, where_idle)? != [prefix, word, total]
        || count != old_count
        || remnant_code != code
        || binary(shape, shift, Op::U64WrappingSub, where_written)? != [limit, old_count]
        || binary(shape, remainder, Op::U64WrappingSub, where_written)? != [total, limit]
    {
        return None;
    }
    Some(Accumulation {
        prefix,
        bits: old_bits,
        count: old_count,
        code,
        width,
    })
}

#[derive(Default)]
struct Reads {
    full_input: Vec<Site>,
    partial_input: Vec<Site>,
    full_words: Vec<Site>,
    partial_words: Vec<Site>,
}

fn reads(shape: &Shape<'_, '_>, id: u32, append: Site, body: &Body) -> Option<Reads> {
    let mut reads = Reads::default();
    let mut full = Vec::new();
    let mut partial = Vec::new();
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration() != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
            continue;
        }
        match block.action() {
            Action::Scalar(_) => (),
            Action::Latch { iteration } if *iteration == id => (),
            Action::Structural {
                path, observation, ..
            } if matches!(path.as_ref(), [NativeStructuralStep::TupleItem { .. }])
                && matches!(
                    observation,
                    NativeStructuralObservation::CanonicalValue | NativeStructuralObservation::U64
                ) =>
            {
                ()
            }
            Action::LibraryCall {
                template, operands, ..
            } => match template.primitive() {
                Primitive::SequenceAppendLeBytes if site == append => (),
                Primitive::CompositePack(2 | 3 | 7) => (),
                Primitive::RecordFieldAccess if body.projections.contains(&site) => (),
                Primitive::MatrixScalarAccess => {
                    let &[row, selector] = operands.as_ref() else {
                        return None;
                    };
                    let full_arm = dominates_edge(shape, id, body.full, true, site);
                    if !full_arm && !dominates_edge(shape, id, body.full, false, site) {
                        return None;
                    }
                    if row == body.input {
                        let offset = read_offset(shape, selector, body.position, site)?;
                        if full_arm {
                            full.push(offset);
                            reads.full_input.push(site);
                        } else {
                            if offset > 1
                                && !header_runs::branches(shape, id).any(|(guard, test)| {
                                    binary(shape, test, Op::U64Ge, guard).is_some_and(|[v, n]| {
                                        v == body.remaining && shape.u64(n) == Some(offset)
                                    }) && shape.true_edge_precedes(guard, site)
                                })
                            {
                                return None;
                            }
                            partial.push(offset);
                            reads.partial_input.push(site);
                        }
                    } else if row == body.codebook && byte_selector(shape, selector, site) {
                        if full_arm {
                            reads.full_words.push(site);
                        } else {
                            reads.partial_words.push(site);
                        }
                    } else {
                        return None;
                    }
                }
                _ => return None,
            },
            _ => return None,
        }
    }
    full.sort_unstable();
    partial.sort_unstable();
    (full == [1, 2, 3, 4]
        && partial == [1, 2, 3]
        && reads.full_words.len() == 4
        && reads.partial_words.len() == 3)
        .then_some(reads)
}

fn read_offset(
    shape: &Shape<'_, '_>,
    mut value: Value,
    position: Value,
    mut use_site: Site,
) -> Option<u64> {
    let mut offset: u64 = 0;
    while value != position {
        let [part, amount] = binary(shape, value, Op::U64Add, use_site)
            .or_else(|| binary(shape, value, Op::U64WrappingAdd, use_site))?;
        let add = shape.u64(amount)?;
        if add == 0 {
            return None;
        }
        offset = offset.checked_add(add)?;
        if offset > 4 {
            return None;
        }
        use_site = shape.site(value)?;
        value = part;
    }
    Some(offset)
}

fn byte_selector(shape: &Shape<'_, '_>, selector: Value, at: Site) -> bool {
    let Some([symbol, one]) = binary(shape, selector, Op::U64WrappingAdd, at) else {
        return false;
    };
    if shape.u64(one) != Some(1) {
        return false;
    }
    if binary(shape, symbol, Op::U64BitAnd, at)
        .is_some_and(|[_, mask]| shape.u64(mask) == Some(255))
    {
        return true;
    }
    if scalar(shape, symbol, Op::U8ToU64, at).is_some() {
        return true;
    }
    let Some([word, shift]) = binary(shape, symbol, Op::U64ShrWrap, at) else {
        return false;
    };
    shape.u64(shift) == Some(24)
        && shape
            .primitive(word, Op::U32ToU64)
            .is_some_and(|(site, _)| shape.definition_precedes(site, at))
}

fn operation<const N: usize>(
    shape: &Shape<'_, '_>,
    site: Site,
    op: Primitive,
) -> Option<([Value; N], Value)> {
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    (template.primitive() == op).then_some((operands.as_ref().try_into().ok()?, *output))
}

fn dominates_edge(shape: &Shape<'_, '_>, id: u32, test: Value, truth: bool, at: Site) -> bool {
    header_runs::branches(shape, id)
        .any(|(site, predicate)| predicate == test && shape.branch_edge_precedes(site, truth, at))
}
