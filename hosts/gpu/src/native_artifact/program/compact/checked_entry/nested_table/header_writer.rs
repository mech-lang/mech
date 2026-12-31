//! Bind the packed precode producer to the byte-emitting item traversal.
use super::super::{
    Action, Kind, Loop, Missing, Op, Primitive, Scalar, Tail, Value, huffman_codes,
    huffman_lengths,
    huffman_tree::{add_is, binary, scalar},
    huffman_widths,
    latest_write::{Place, Resolver},
    phases,
    shapes::{Shape, Site},
};
use super::{branches, tuple_source};
use mech_core::{ValueData, snapshot::SequenceView};
use mech_engine::native_artifact::{NativeStructuralObservation, NativeStructuralStep};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(in super::super) struct Proof {
    pub(in super::super) header: Site,
    backedge: [Site; 2],
    producer: u32,
    alphabet: u32,
    pub(in super::super) maximum_items: u64,
    pub(in super::super) maximum_visits: u64,
    item_row: Value,
    item_count: Value,
    codeword_row: Value,
    extra_widths: Value,
    pub(in super::super) frequencies: u64,
    pub(in super::super) item_reads: [Site; 3],
    #[serde(skip)]
    pub(in super::super) physical_item_elements: u64,
    #[serde(skip)]
    pub(in super::super) physical_code_elements: u64,
    pub(in super::super) append: Site,
    seed_prefix: Value,
    carried_prefix: Value,
    returned_prefix: Value,
    result: Value,
    pub(super) maximum_item_bits: u64,
    maximum_pending_bits: u64,
    pub(in super::super) maximum_append_bytes: u64,
    pub(super) maximum_total_append_bytes: u64,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    headers: &BTreeMap<u32, Result<super::Proof, Missing>>,
    canonical: &BTreeMap<u32, huffman_codes::Canonical>,
    widths: &BTreeMap<u32, huffman_widths::Proof>,
    lengths: &BTreeMap<u32, huffman_lengths::Proof>,
) -> BTreeMap<u32, Proof> {
    if headers.is_empty() {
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
            let Action::LibraryCall {
                template,
                output,
                operands,
            } = block.action()
            else {
                return None;
            };
            let &[row, word, width] = operands.as_ref() else {
                return None;
            };
            if template.primitive() != Primitive::SequenceAppendLeBytes
                || shape.facts.is_reachable(at) != Ok(true)
            {
                return None;
            }
            let init = tail.initialize();
            let &[prefix, bits, count, items, number, words, extras, rank] =
                shape.pack(tail.seed(), init)?
            else {
                return None;
            };
            let [alphabet, producer] = producer(
                shape,
                &resolver,
                phases,
                headers,
                [items, number, words],
                init,
            )?;
            let header = headers.get(&producer)?.as_ref().ok()?;
            let maximum_items = header.logical_width_bounds[1];
            if maximum_items > header.initializers[1].yields || shape.u64(rank) != Some(0) {
                return None;
            }
            let frequencies = header.initializers[0].yields;
            let extra_bits = verify_extras(shape, tail, extras, frequencies)?;
            let [_, mask] = binary(shape, shape.packed_source(count, init), Op::U64BitAnd, init)?;
            if shape.u64(mask) != Some(7) {
                return None;
            }
            let (frame, 0) = shape.frame_projection(prefix)? else {
                return None;
            };
            if shape.frame_projection(bits) != Some((frame, 1))
                || shape.frame_projection(count) != Some((frame, 2))
            {
                return None;
            }
            let reads = body(shape, id, tail, at, [row, word, width, *output])?;
            // The canonical code has the producer's bounded width or is a
            // width-one degenerate code. The extra field uses at most seven bits.
            let width_source = canonical.get(&header.codes.canonical)?.width_source;
            let count_walk = widths.get(&width_source)?.count_walk;
            let counts = lengths.get(&count_walk)?;
            let normal = *counts.depth_limits.get(2)?;
            let physical_code_elements = *counts.maximum_slots.get(2)?;
            if physical_code_elements < frequencies {
                return None;
            }
            let maximum_item_bits = normal.max(1).checked_add(extra_bits)?;
            let maximum_pending_bits = 7 + maximum_item_bits;
            let maximum_append_bytes = maximum_pending_bits / 8;
            let maximum_total_append_bytes =
                (7 + maximum_items.checked_mul(maximum_item_bits)?) / 8;
            Some((
                id,
                Proof {
                    header: tail.header(),
                    backedge: [tail.latch(), tail.header()],
                    producer,
                    alphabet,
                    maximum_items,
                    maximum_visits: maximum_items + 1,
                    item_row: items,
                    item_count: number,
                    codeword_row: words,
                    extra_widths: extras,
                    frequencies,
                    item_reads: reads,
                    physical_item_elements: header.initializers[1].yields,
                    physical_code_elements,
                    append: at,
                    seed_prefix: prefix,
                    carried_prefix: row,
                    returned_prefix: *output,
                    result: tail.result(),
                    maximum_item_bits,
                    maximum_pending_bits,
                    maximum_append_bytes,
                    maximum_total_append_bytes,
                },
            ))
        })
        .collect()
}

fn producer(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    headers: &BTreeMap<u32, Result<super::Proof, Missing>>,
    seeds: [Value; 3],
    init: Site,
) -> Option<[u32; 2]> {
    let sources = seeds.map(|arg| resolver.resolve(Place::value(arg, init)));
    producer_from_build(shape, resolver, phases, headers, sources)
}

pub(in super::super) fn producer_from_build(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    headers: &BTreeMap<u32, Result<super::Proof, Missing>>,
    [items, count, words]: [Place; 3],
) -> Option<[u32; 2]> {
    let &(alphabet, traversal) = resolver.tails.get(&items.value.get())?;
    let phase = phases.get(&alphabet)?.as_ref().ok()?;
    if phase.body_visits != 3
        || ![&items, &count, &words].iter().all(|place| {
            place.value == traversal.result()
                && shape.definition_precedes(traversal.exit(), place.at)
        })
    {
        return None;
    }
    let [final_items, final_count, final_words] = [items, count, words].map(|place| {
        visit_source(
            shape,
            resolver,
            phase,
            2,
            place.copy_from(traversal.returned(), traversal.finish()),
        )
    });
    let [final_items, final_count, final_words] = [final_items?, final_count?, final_words?];
    let item_lane = carrier_field(traversal, &final_items)?;
    let count_lane = carrier_field(traversal, &final_count)?;
    let next = shape.pack(traversal.next(), traversal.latch())?;
    let items = visit_source(
        shape,
        resolver,
        phase,
        1,
        Place::value(*next.get(item_lane)?, traversal.latch()),
    )?;
    let count = visit_source(
        shape,
        resolver,
        phase,
        1,
        Place::value(*next.get(count_lane)?, traversal.latch()),
    )?;
    let &(producer, tokens) = resolver.tails.get(&items.value.get())?;
    let header = headers.get(&producer)?.as_ref().ok()?;
    if items.fields != [1]
        || count.fields != [2]
        || items.value != count.value
        || tokens.parent() != Some(alphabet)
        || !phase.reaches(1, tokens.exit())
        || !shape.definition_precedes(tokens.exit(), items.at)
        || !shape.definition_precedes(tokens.exit(), count.at)
        || !final_words.fields.is_empty()
        || final_words.value != header.codes.selected_code
    {
        return None;
    }
    Some([alphabet, producer])
}

fn carrier_field(tail: &Tail, place: &Place) -> Option<usize> {
    let &[lane] = place.fields.as_slice() else {
        return None;
    };
    (place.value == tail.carrier()).then_some(lane)
}

pub(in super::super) fn visit_source(
    shape: &Shape<'_, '_>,
    resolver: &Resolver<'_, '_>,
    phase: &phases::Proof,
    visit: u64,
    mut place: Place,
) -> Option<Place> {
    let mut seen = BTreeSet::new();
    loop {
        place = resolver.resolve(place);
        if !seen.insert((place.value.get(), place.at, place.fields.clone())) {
            return None;
        }
        let definitions = shape.facts.definition_sites(place.value.get()).ok()?;
        if definitions.len() < 2 {
            return Some(place);
        }
        let sites = definitions
            .iter()
            .map(|def| def.site())
            .collect::<Option<Vec<_>>>()?;
        // The caller's current-visit union of definitions must dominate the
        // use. The proved phase then leaves exactly one reaching copy.
        let candidates = sites
            .iter()
            .filter(|&&site| phase.reaches(visit, site))
            .copied()
            .collect::<Vec<_>>();
        let &[site] = candidates.as_slice() else {
            return Some(place);
        };
        let Action::Scalar(Scalar::Copy { source, output }) = shape.action(site) else {
            return Some(place);
        };
        if *output != place.value
            || !shape.current_precedes(&sites, place.at, shape.scope(place.at))
        {
            return None;
        }
        place = place.copy_from(*source, site);
    }
}

pub(in super::super) fn body(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    append: Site,
    [prefix, packed, octets, updated]: [Value; 4],
) -> Option<[Site; 3]> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let finish = tail.finish();
    let carrier = tail.carrier();
    let (rank, number) = shape.rank_guard(id, tail)?;
    let &[bytes, bits, count, items, bound, words, extras, advanced] =
        shape.pack(tail.next(), latch)?
    else {
        return None;
    };
    if [prefix, items, bound, words, extras, rank]
        .into_iter()
        .zip([0, 3, 4, 5, 6, 7])
        .any(|(value, lane)| shape.lane(carrier, value) != Some(lane))
        || bound != number
        || !add_is(shape, advanced, rank, 1, latch)
    {
        return None;
    }
    let (active, predicate) = branches(shape, id).find(|&(guard, test)| {
        binary(shape, test, Op::U64Lt, guard) == Some([rank, number])
            && shape.true_edge_precedes(guard, append)
    })?;
    if !branches(shape, id)
        .any(|(guard, test)| test == predicate && shape.true_edge_precedes(guard, latch))
        || !branches(shape, id).any(|(guard, test)| {
            test == predicate && shape.branch_edge_precedes(guard, false, finish)
        })
    {
        return None;
    }
    let (state, 0) = shape.frame_projection(bytes)? else {
        return None;
    };
    if shape.frame_projection(bits) != Some((state, 1))
        || shape.frame_projection(count) != Some((state, 2))
        || shape.packed_source(tail.returned(), finish) != state
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if (*source, *output) == (tail.returned(), tail.result()))
    {
        return None;
    }
    let (_, [(changed, changed_at), (idle, idle_at)]) =
        shape.values_selected_by(state, predicate, shape.site(bytes)?)?;
    let &[unchanged, old_bits, old_count] = shape.pack(idle, idle_at)? else {
        return None;
    };
    let &[result, remainder, remainder_count] = shape.pack(changed, changed_at)? else {
        return None;
    };
    if unchanged != prefix
        || result != updated
        || !shape.definition_precedes(append, changed_at)
        || shape.lane(carrier, old_bits) != Some(1)
        || shape.lane(carrier, old_count) != Some(2)
    {
        return None;
    }
    let reads = packing(
        shape,
        append,
        [packed, octets, remainder, remainder_count],
        [old_bits, old_count, rank],
        [items, words, extras],
        changed_at,
    )?;
    let projections = [shape.site(bytes)?, shape.site(bits)?, shape.site(count)?];
    if !writer_effects(
        shape,
        id,
        active,
        append,
        reads,
        [items, words, extras],
        projections,
    ) {
        return None;
    }
    Some(reads)
}

fn packing(
    shape: &Shape<'_, '_>,
    at: Site,
    [word, octets, leftover, leftover_count]: [Value; 4],
    [bits, count, rank]: [Value; 3],
    [items, words, extras]: [Value; 3],
    returned: Site,
) -> Option<[Site; 3]> {
    let &[octets] = scalar(shape, octets, Op::U64ToU8, at)? else {
        return None;
    };
    let quotient = with_literal(shape, octets, Op::U64BitAnd, 255, at)?;
    let total = with_literal(shape, quotient, Op::U64ShrWrap, 3, at)?;
    let [first, extra] = binary(shape, total, Op::U64Add, at)?;
    let [from_count, width] = binary(shape, first, Op::U64Add, at)?;
    let [first_word, shifted_extra] = binary(shape, word, Op::U64BitOr, at)?;
    let [from_bits, shifted_code] = binary(shape, first_word, Op::U64BitOr, at)?;
    let [code, offset] = binary(shape, shifted_code, Op::U64ShlWrap, at)?;
    let [field, next_offset] = binary(shape, shifted_extra, Op::U64ShlWrap, at)?;
    let codeword = with_literal(shape, code, Op::U64BitAnd, 65535, at)?;
    let item = with_literal(shape, field, Op::U64ShrWrap, 5, at)?;
    let [before, distance] = binary(shape, leftover, Op::U64ShrWrap, returned)?;
    let distance = with_literal(shape, distance, Op::U64BitAnd, 255, returned)?;
    if from_count != count
        || from_bits != bits
        || before != word
        || with_literal(shape, offset, Op::U64BitAnd, 255, at)? != count
        || with_literal(shape, next_offset, Op::U64BitAnd, 255, at)? != first
        || with_literal(shape, width, Op::U64ShrWrap, 16, at)? != codeword
        || with_literal(shape, distance, Op::U64ShlWrap, 3, returned)? != quotient
        || with_literal(shape, leftover_count, Op::U64BitAnd, 7, returned)? != total
    {
        return None;
    }
    let (item_row, item_index, item_read) = widened_read(shape, item, Kind::U32, at)?;
    let (word_row, word_index, word_read) = widened_read(shape, codeword, Kind::U32, at)?;
    let (extra_row, extra_index, extra_read) = widened_read(shape, extra, Kind::U8, at)?;
    if item_row != items
        || item_index != rank
        || word_row != words
        || extra_row != extras
        || word_index != extra_index
        || with_literal(shape, word_index, Op::U64BitAnd, 31, at)? != item
    {
        return None;
    }
    Some([item_read, word_read, extra_read])
}

fn with_literal(
    shape: &Shape<'_, '_>,
    value: Value,
    op: Op,
    literal: u64,
    at: Site,
) -> Option<Value> {
    let [source, actual] = binary(shape, value, op, at)?;
    (shape.u64(actual) == Some(literal)).then_some(source)
}

fn widened_read(
    shape: &Shape<'_, '_>,
    value: Value,
    kind: Kind,
    at: Site,
) -> Option<(Value, Value, Site)> {
    let op = match kind {
        Kind::U32 => Op::U32ToU64,
        Kind::U8 => Op::U8ToU64,
        _ => return None,
    };
    let &[source] = scalar(shape, value, op, at)? else {
        return None;
    };
    let widen = shape.site(value)?;
    let (row, cursor, read) = shape.guarded_integer(source, widen, kind)?;
    Some((
        tuple_source(shape, row, read),
        tuple_source(shape, cursor, read),
        read,
    ))
}

pub(in super::super) fn verify_extras(
    shape: &Shape<'_, '_>,
    tail: &Tail,
    row: Value,
    frequencies: u64,
) -> Option<u64> {
    let (row, _) = shape.row_source(row, tail)?;
    let constant = shape
        .plan()
        .constants()
        .iter()
        .find(|c| c.value() == row)?
        .constant();
    let ValueData::Matrix(matrix) = constant.data() else {
        return None;
    };
    // Only the width bound matters for the packing and append proofs.
    // The source owns the alphabet, ordering and value of each entry.
    let count = usize::try_from(frequencies).ok()?;
    let maximum = match matrix.elements() {
        SequenceView::U8(values) if values.len() == count => *values.iter().max()?,
        SequenceView::Values(values) if values.len() == count => {
            values.iter().try_fold(0, |max, value| {
                let ValueData::U8(width) = value else { return None };
                Some(std::cmp::max(max, *width))
            })?
        }
        _ => return None,
    };
    (u32::from(maximum) < u8::BITS).then_some(u64::from(maximum))
}

fn writer_effects(
    shape: &Shape<'_, '_>,
    id: u32,
    active: Site,
    append: Site,
    reads: [Site; 3],
    rows: [Value; 3],
    projections: [Site; 3],
) -> bool {
    let mut lengths = BTreeSet::new();
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration() != Some(id) || shape.facts.is_reachable(site) != Ok(true) {
            continue;
        }
        match block.action() {
            Action::Scalar(_) => (),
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
            Action::Latch { iteration } if *iteration == id => (),
            Action::LibraryCall {
                template, operands, ..
            } => match template.primitive() {
                Primitive::CompositePack(2 | 3 | 8) => (),
                Primitive::RecordFieldAccess if projections.contains(&site) => (),
                Primitive::SequenceLength if shape.true_edge_precedes(active, site) => {
                    let &[row] = operands.as_ref() else {
                        return false;
                    };
                    let row = tuple_source(shape, row, site);
                    if !rows.contains(&row) || !lengths.insert(row.get()) {
                        return false;
                    }
                }
                Primitive::MatrixScalarAccess
                    if reads.contains(&site) && shape.true_edge_precedes(active, site) =>
                {
                    ()
                }
                Primitive::SequenceAppendLeBytes
                    if site == append && shape.true_edge_precedes(active, site) =>
                {
                    ()
                }
                _ => return false,
            },
            _ => return false,
        }
    }
    lengths.len() == rows.len()
}
