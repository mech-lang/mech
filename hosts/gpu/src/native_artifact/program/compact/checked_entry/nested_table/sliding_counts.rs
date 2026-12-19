//! Recover the exact frequency and observation changes of an interior scan.
//! A consumer must still certify the live history, row extents and interval.
use super::super::super::{
    huffman_tree::{add_left, scalar},
    reduced_literal_entry::match_histogram::row_increment,
    stored_writer::operands_for,
};
use super::{phase::Phase, *};
use mech_core::ValueData;

#[derive(Serialize)]
pub(super) struct Counts {
    seek_literal: Site,
    deferred_literal: Site,
    match_buckets: [Site; 2],
    interior_edge: Site,
    #[serde(skip)]
    pub(super) symbols: Symbols,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    phase: &Phase,
    body: &Tail,
    seek: &Tail,
    lazy: &Tail,
    clipped: &Tail,
) -> Result<Counts, Missing> {
    let seek_literal = seek_counts(shape, phase, body, seek, lazy).ok_or((
        seek.latch(),
        "the interior seek must count the byte it skips and pass its latest frequency row",
    ))?;
    let [deferred_literal, interior_edge] = deferred_counts(shape, lazy, clipped).ok_or((
        lazy.latch(),
        "an interior deferral must count one literal and carry it to the next position",
    ))?;
    let (match_buckets, symbols) = match_counts(shape, phase, lazy).ok_or((
        lazy.finish(),
        "the accepted token must count its actual length and distance symbols",
    ))?;
    Ok(Counts {
        seek_literal,
        deferred_literal,
        match_buckets,
        symbols,
        interior_edge,
    })
}

fn seek_counts(
    shape: &Shape<'_, '_>,
    phase: &Phase,
    body: &Tail,
    seek: &Tail,
    lazy: &Tail,
) -> Option<Site> {
    let args = shape.pack(seek.seed(), seek.initialize())?;
    let latch = seek.latch();
    let &[_, _, _, frequency, _, _, _] = shape.pack(seek.next(), latch)? else {
        return None;
    };
    let &[last_row, last_position, _] = shape.pack(seek.returned(), seek.finish())? else {
        return None;
    };
    let (at, row) = literal(shape, seek, frequency, latch, 4)?;
    let (_, _, [_, (miss, miss_at)]) = shape.conditional_copies(phase.result, phase.count)?;
    let &[_, _, _, _, counted, observations, _] = shape.pack(miss, miss_at)? else {
        return None;
    };
    let start = lazy.initialize();
    let seed = shape.pack(lazy.seed(), start)?;
    let [old, skipped] = binary(shape, seed[6], Op::U64Add, start)?;
    let [after, before] = binary(shape, skipped, Op::U64Sub, start)?;
    let [floor, one] = binary(shape, args[6], Op::U64Sub, seek.initialize())?;
    (shape.lane(seek.carrier(), row) == Some(3)
        && shape.lane(seek.carrier(), last_row) == Some(3)
        && shape.lane(seek.carrier(), last_position) == Some(4)
        && shape.lane(body.carrier(), args[3]) == Some(5)
        && shape.lane(body.carrier(), args[0]) == Some(0)
        && shape.lane(body.carrier(), seed[0]) == Some(0)
        && shape.lane(body.carrier(), old) == Some(6)
        && shape.lane(body.carrier(), floor) == Some(11)
        && shape.u64(one) == Some(1)
        && shape.invariant_lane(body, 11)
        && shape.invariant_lane(seek, 6)
        && before == phase.position
        && project(shape, after) == Some((seek.result(), 1))
        && project(shape, seed[5]) == Some((seek.result(), 0))
        && shape.packed_source(counted, miss_at) == shape.packed_source(seed[5], start)
        && shape.packed_source(observations, miss_at) == shape.packed_source(seed[6], start))
    .then_some(at)
}

fn deferred_counts(shape: &Shape<'_, '_>, lazy: &Tail, clipped: &Tail) -> Option<[Site; 2]> {
    let latch = lazy.latch();
    let id = shape.scope(lazy.header())?;
    let next = shape.pack(lazy.next(), latch)?;
    let (decision, defer) =
        branches(shape, id).find(|(edge, _)| shape.true_edge_precedes(*edge, latch))?;
    let (_, [(update, did), (keep, _)]) = shape.values_selected_by(next[5], defer, latch)?;
    let (at, row) = literal(shape, lazy, update, did, 7)?;
    let (interior, _) = branches(shape, id).find(|(edge, predicate)| {
        let Some([position, limit]) = binary(shape, *predicate, Op::U64Lt, *edge) else {
            return false;
        };
        position == next[7]
            && shape.lane(lazy.carrier(), limit) == Some(10)
            && shape.true_edge_precedes(*edge, latch)
            && shape.branch_edge_precedes(*edge, false, clipped.initialize())
    })?;
    let old = add_left(shape, next[6], 1, latch)?;
    (row == keep
        && shape.lane(lazy.carrier(), row) == Some(5)
        && shape.lane(lazy.carrier(), old) == Some(6)
        && shape.invariant_lane(lazy, 10)
        && shape.true_edge_precedes(decision, interior))
    .then_some([at, interior])
}

fn literal(
    shape: &Shape<'_, '_>,
    body: &Tail,
    output: Value,
    use_site: Site,
    position_lane: u32,
) -> Option<(Site, Value)> {
    let (at, row, symbol) = row_increment(shape, output, use_site)?;
    let &[byte] = scalar(shape, symbol, Op::U8ToU64, at)? else {
        return None;
    };
    let (read, [input, selector]) = operands_for(shape, byte, Primitive::MatrixScalarAccess, at)?;
    let position = add_left(shape, selector, 1, read)?;
    (shape.kind(byte) == Some(Kind::U8)
        && shape.lane(body.carrier(), input) == Some(0)
        && shape.lane(body.carrier(), position) == Some(position_lane))
    .then_some((at, row))
}

fn match_counts(shape: &Shape<'_, '_>, phase: &Phase, lazy: &Tail) -> Option<([Site; 2], Symbols)> {
    let id = shape.scope(lazy.header())?;
    let (_, defer) =
        branches(shape, id).find(|(edge, _)| shape.true_edge_precedes(*edge, lazy.latch()))?;
    let (returned, at) = shape.identity_before(lazy.returned(), lazy.finish(), None);
    let (_, [_, (accept, used)]) = shape.values_selected_by(returned, defer, at)?;
    let &[_, _, _, written, counted, observations, end] = shape.pack(accept, used)? else {
        return None;
    };
    let (append, [_, token]) = operands_for(shape, written, Primitive::SequenceAppend, used)?;
    if Some(&append) != phase.appends.first() {
        return None;
    }
    let [_, length] = binary(shape, end, Op::U64Add, used)?;
    let [_, low] = binary(shape, token, Op::U64BitOr, append)?;
    let [offset, _] = binary(shape, low, Op::U64BitOr, append)?;
    let [distance, _] = binary(shape, offset, Op::U64ShlWrap, append)?;
    let (offset_write, intermediate, offset_symbol) = row_increment(shape, counted, used)?;
    let (length_write, row, length_symbol) = row_increment(shape, intermediate, offset_write)?;
    let old = add_left(shape, observations, 1, used)?;
    if shape.lane(lazy.carrier(), row) != Some(5) || shape.lane(lazy.carrier(), old) != Some(6) {
        return None;
    }
    let (length_base, lengths) = length_bucket(shape, length_symbol, length, length_write)?;
    let (parameters, offsets) = offset_bucket(shape, offset_symbol, distance, offset_write)?;
    Some((
        [length_write, offset_write],
        Symbols {
            length_base,
            lengths,
            parameters,
            offsets,
        },
    ))
}

// Compile the source's two table expressions over the reachable domains.
// A tally lane dedicates nine bits to its index. Reject missing entries,
// arithmetic overflow or a symbol that would alias a count bit.
pub(super) struct Symbols {
    length_base: u64,
    lengths: Vec<u8>,
    parameters: [u64; 7],
    offsets: Vec<u8>,
}

impl Symbols {
    pub(super) fn materialize(&self, maximum: u64, window: usize) -> Option<Vec<u16>> {
        if !(3..(1 << 9)).contains(&maximum) || window > (1 << (u16::BITS - 1)) {
            return None;
        }
        let fit = |v: u64| (v < 1 << 9).then_some(v as u16);
        let mut symbols = vec![0; 3];
        for length in 3..=maximum as usize {
            symbols.push(fit(self
                .length_base
                .checked_add(u64::from(*self.lengths.get(length)?))?)?);
        }
        let [base, subtract, by, shift, bits, bias, width] = self.parameters;
        if by >= u64::BITS.into() || shift >= u64::BITS.into() {
            return None;
        }
        symbols.push(0);
        for distance in 1..window as u64 {
            let narrow = u64::from(u32::try_from(distance & width).ok()?);
            let group = (bias.wrapping_sub(narrow) & bits) >> shift;
            let index = distance
                .checked_sub(subtract)?
                .checked_shr(group.try_into().ok()?)?;
            let extra = group.checked_mul(1u64 << by)?;
            let slot = *self.offsets.get(usize::try_from(index).ok()?)?;
            symbols.push(fit(base
                .checked_add(extra)?
                .checked_add(u64::from(slot))?)?);
        }
        Some(symbols)
    }
}

fn length_bucket(
    shape: &Shape<'_, '_>,
    symbol: Value,
    length: Value,
    at: Site,
) -> Option<(u64, Vec<u8>)> {
    let [base, slot] = binary(shape, symbol, Op::U64WrappingAdd, at)?;
    let &[byte] = scalar(shape, slot, Op::U8ToU64, at)? else {
        return None;
    };
    let (table, index, _) = shape.guarded_integer(byte, at, Kind::U8)?;
    let values = byte_table(shape, table)?;
    (index == length).then_some((shape.u64(base)?, values))
}

fn offset_bucket(
    shape: &Shape<'_, '_>,
    symbol: Value,
    distance: Value,
    at: Site,
) -> Option<([u64; 7], Vec<u8>)> {
    let [base, slot] = binary(shape, symbol, Op::U64WrappingAdd, at)?;
    let [word, extra] = binary(shape, slot, Op::U64WrappingAdd, at)?;
    let &[byte] = scalar(shape, word, Op::U8ToU64, at)? else {
        return None;
    };
    let (table, index, _) = shape.guarded_integer(byte, at, Kind::U8)?;
    let [offset, group] = binary(shape, index, Op::U64ShrWrap, at)?;
    let [raw, one] = binary(shape, offset, Op::U64WrappingSub, at)?;
    let [shifted, by] = binary(shape, extra, Op::U64ShlWrap, at)?;
    let [mask, shift] = binary(shape, group, Op::U64ShrWrap, at)?;
    let [difference, bits] = binary(shape, mask, Op::U64BitAnd, at)?;
    let [bias, wide] = binary(shape, difference, Op::U64WrappingSub, at)?;
    let &[narrow] = scalar(shape, wide, Op::U32ToU64, at)? else {
        return None;
    };
    let &[masked] = scalar(shape, narrow, Op::U64ToU32, at)? else {
        return None;
    };
    let [source, width] = binary(shape, masked, Op::U64BitAnd, at)?;
    let values = byte_table(shape, table)?;
    let parameters = [base, one, by, shift, bits, bias, width].map(|n| shape.u64(n));
    let [
        Some(a),
        Some(b),
        Some(c),
        Some(d),
        Some(e),
        Some(f),
        Some(g),
    ] = parameters
    else {
        return None;
    };
    (raw == distance && source == distance && shifted == group)
        .then_some(([a, b, c, d, e, f, g], values))
}

fn byte_table(shape: &Shape<'_, '_>, value: Value) -> Option<Vec<u8>> {
    let constant = shape
        .plan()
        .constants()
        .iter()
        .find(|c| c.value() == value)?;
    let ValueData::Matrix(matrix) = constant.constant().data() else {
        return None;
    };
    let values = matrix.elements();
    (0..values.len())
        .map(|i| match values.value_at(i)? {
            ValueData::U8(byte) => Some(byte),
            _ => None,
        })
        .collect()
}


// A private invocation of the source's sampling function. Identifiers
// refer to the checked program, including the original immutable row.
// No worker-local substitute for the row or the scalar result is built.
#[derive(Clone, Serialize)]
pub(in crate::native_artifact::program::compact) struct Sample {
    pub tail: u32,
    pub sum: u32,
    pub cutoff: u64,
    pub short: u64,
    pub limit: u64,
    pub mark: u8,
    pub first: u64,
    pub end: u64,
    pub seed: u64,
    pub table: u32,
    pub length: u64,
    pub otherwise: u64,
}

pub(super) fn sample(
    shape: &Shape<'_, '_>,
    planning: &super::super::super::Planning,
    block: u32,
    input: Value,
) -> Option<Sample> {
    use super::super::super::Decision;
    let Loop::Tail(body) = shape.plan().iterations().get(block as usize)? else { return None };
    let init = body.initialize();
    let args = shape.pack(body.seed(), init)?;
    let &[.., initial, _, terminal] = args else { return None };
    eprintln!("compact-stage: sample initial {initial:?} terminal {terminal:?}");
    let (choice, condition, [(sampled, then), _]) = shape.conditional_copies(initial, init)?;
    eprintln!("compact-stage: sample select {condition:?} {sampled:?}");
    if condition != terminal { return None; }
    let sampled = shape.packed_source(sampled, then);
    let (gate, test, [(short, _), (read, at)]) = shape.conditional_copies(sampled, choice)?;
    eprintln!("compact-stage: sample branch {test:?} read {read:?}");
    let [count, cutoff] = binary(shape, test, Op::U64Lt, gate)?;
    let [stop, begin] = binary(shape, count, Op::U64Sub, gate)?;
    eprintln!("compact-stage: sample span {stop:?} {begin:?} vs {:?} {:?}", args[11],args[10]);
    if [stop, begin] != [args[11],args[10]] { return None; }
    let (index, branch, table, length, otherwise) = guarded_choice(shape, shape.packed_source(read, at), at)?;
    eprintln!("compact-stage: sample index {index:?} in {:?}, definitions {:?}",body.parent(),shape.facts.definition_sites(index.get()).ok().map(|defs|defs.iter().filter_map(|d|d.site()).map(|s|(s,shape.action(s))).collect::<Vec<_>>()));
    let (sum, reduction) = planning.reductions.iter().find_map(|(&id, r)| {
        let Loop::Tail(t) = shape.plan().iterations().get(id as usize)? else { return None };
        if t.parent() != body.parent() {
            return None;
        }
        let (source, frontier) = shape.identity_before(index, branch, Some(t.result()));
        eprintln!("compact-stage: sample candidate {id} result {:?} from {:?}, resolved {:?} {:?}",t.result(),source,shape.packed_source(t.result(),branch),shape.packed_source(index,branch));
        (source == t.result() && shape.definition_precedes(t.exit(), frontier))
            .then_some((id, r.as_ref().ok()?))
    })?;
    eprintln!("compact-stage: sample reduction {sum} {:?}",reduction.sampled_from());
    let (first, end, seed) = reduction.interval()?;
    let tail = reduction.sampled_from()?;
    let Decision::Certified(proof) = planning.decisions.get(&tail)? else { return None };
    let Loop::Tail(scan) = shape.plan().iterations().get(tail as usize)? else { return None };
    let args = shape.pack(scan.seed(), scan.initialize())?;
    eprintln!("compact-stage: sample args {args:?}");
    let (extent, limit, _) = shape.clipped_limit(*args.get(proof.cap_lane as usize)?, scan.parent(), scan.initialize())?;
    let Action::LibraryCall {operands, ..} = shape.action(proof.write) else { return None };
    let &[_, mark, _] = operands.as_ref() else { return None };
    eprintln!("compact-stage: sample extent {extent:?} {count:?} mark {:?} source {:?} expected {input:?} edge {} cap {} vs {limit}",shape.u8(mark),proof.input,shape.branch_edge_precedes(gate, false,scan.initialize()),proof.cap);
    if args.get(proof.start_lane as usize) != Some(&begin)
        || extent != count || proof.input != input || proof.parent != body.parent()
        || proof.seed != 0 || first > end || end > u64::from(u8::MAX) + 1
        || proof.initializer.yields < end || limit != proof.cap
        || !shape.branch_edge_precedes(gate, false, scan.initialize())
    { return None; }
    Some(Sample {tail, sum, cutoff: shape.u64(cutoff)?, short: shape.u64(short)?,
        limit, mark: shape.u8(mark)?, first, end, seed, table: table.get(), length, otherwise})
}

fn guarded_choice(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, Site, Value, u64, u64)> {
    let (branch, test, [(fallback, _), (read, read_at)]) = shape.conditional_copies(value, at)?;
    let [index, stop] = binary(shape, test, Op::U64Ge, branch)?;
    let default = shape.u64(fallback)?;
    let original = index;
    let index = shape.packed_source(index, branch);
    let read = shape.packed_source(read, read_at);
    let (loaded, loaded_at) = if let Some((guard, predicate, [(loaded, then), (miss, _)])) =
        shape.conditional_copies(read, read_at)
    {
        let [current, length] = binary(shape, predicate, Op::U64Lt, guard)?;
        let Action::LibraryCall { template, operands, .. } = shape.action(shape.site(length)?) else {
            return None;
        };
        let &[table] = operands.as_ref() else { return None };
        let table = shape.packed_source(table, guard);
        if template.primitive() != Primitive::SequenceLength || shape.u64(miss)? != 0
            || shape.packed_source(current, guard) != index
        {
            return None;
        }
        (shape.packed_source(loaded, then), (then, Some(table)))
    } else {
        (read, (read_at, None))
    };
    let &[byte] = scalar(shape, loaded, Op::U8ToU64, loaded_at.0)? else { return None };
    let (table, ordinal) = if let Some((table, ordinal, _)) = shape.guarded_integer(byte, loaded_at.0, Kind::U8) {
        (table, ordinal)
    } else {
        let site = shape.site(byte)?;
        let Action::LibraryCall { template, operands, .. } = shape.action(site) else { return None };
        let &[row, at] = operands.as_ref() else { return None };
        let [base, one] = binary(shape, at, Op::U64Add, site)?;
        if template.primitive() != Primitive::MatrixScalarAccess || shape.u64(one)? != 1 {
            return None;
        }
        (shape.packed_source(row, site), shape.packed_source(base, site))
    };
    let length = byte_table(shape, table)?.len() as u64;
    if index != ordinal || loaded_at.1.is_some_and(|guarded| guarded != table)
        || length != shape.u64(stop)? || length == 0
    {
        return None;
    }
    Some((original, branch, table, length, default))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_nonstandard_tables_and_rejects_out_of_domain_lookups() {
        let mut source = Symbols {
            lengths: vec![6; 131],
            offsets: vec![2; 1 << 14],
            length_base: 303,
            parameters: [333, 1, 0, 0, 0, 0, 0],
        };
        let table = source.materialize(130, 1 << 14).unwrap();
        assert_eq!((table[130], table[131 + 111]), (309, 335));
        assert!(source.materialize(131, 1 << 14).is_none());
        source.offsets.truncate(10);
        assert!(source.materialize(130, 1 << 14).is_none());
        source.length_base = 511;
        assert!(source.materialize(130, 8).is_none());
    }
}
