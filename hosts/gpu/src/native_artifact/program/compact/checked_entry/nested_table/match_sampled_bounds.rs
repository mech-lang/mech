//! Bind sampled acceptance and its forward/backward reads to the current block.

use super::super::{
    huffman_tree::scalar,
    match_blocks::{Geometry, project},
    repeat_scan::offset,
};
use super::{
    ActionProof, CompactPortKind, Missing, Op, Primitive, Region, RowFact, RowVersion, Shape, Site,
    Value, WorkDag, WriterScope, binary, cover_actions, header_runs::branches, local_scope,
    match_history_keys, match_history_seed, match_refill, operands_for, record, row_fact, tail,
    version,
};
use serde::Serialize;
use std::collections::BTreeMap;

const ACTIVATE: &str = "sampled matching needs the current clipped block and refilled history";
const BOUNDS: &str = "sampled matching needs its current accepted distance and guarded match span";
const READ: &str = "sampled matching must read the current paired bytes at their proved positions";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    pub(in super::super) parser: u32,
    activation: Site,
    pub(super) input: RowFact,
    input_length: RowVersion,
    refilled_history: RowFact,
    pub(super) history: match_history_keys::Certificate,
    current_word: Value,
    candidate_word: Value,
    maximum_distance: u64,
    pub(super) position: Value,
    candidate: Value,
    pub(super) cut: Value,
    pub(super) raw_length: RowVersion,
    accepted_length: RowVersion,
    pub(super) maximum_length: u64,
    pub(super) minimum_length: u64,
    backward_limit: Value,
    previous_end: Value,
    pub(super) token_write: Site,
    pub(in super::super) deferred: Option<InactiveDeferred>,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &match_history_seed::Certificate,
    refill: &match_refill::Certificate,
) -> Result<Certificate, Missing> {
    let start = (blocks.header, ACTIVATE);
    let mut entries = blocks
        .sampled_backwards
        .values()
        .filter_map(|proof| proof.as_ref().ok());
    let first = entries.next().ok_or(start)?;
    if entries.next().is_some() {
        return Err(start);
    }
    let parser = first.parser;
    let caller = tail(shape, blocks.iteration).ok_or(start)?;
    let sampled = tail(shape, parser).ok_or(start)?;
    let activation = sampled.initialize();
    let entry = (activation, ACTIVATE);
    let &[
        source,
        history,
        tokens,
        covered,
        cursor,
        origin,
        length,
        _,
        last,
        _,
    ] = shape.pack(sampled.seed(), activation).ok_or(entry)?
    else {
        return Err(entry);
    };
    if sampled.parent() != Some(blocks.iteration)
        || [cursor, origin, last] != [blocks.begin; 3]
        || length != blocks.length
        || !shape.same_row(caller.carrier(), 0, source, activation)
        || !shape.same_row(
            caller.carrier(),
            blocks.reset.next_lane as u32,
            tokens,
            activation,
        )
        || !shape.invariant_lane(sampled, 0)
        || shape.u64(covered) != Some(0)
        || history != refill.joined.row.value
        || !shape.definition_precedes(refill.joined.row.at, activation)
        || seed.caller != blocks.iteration
    {
        return Err(entry);
    }

    let at = first.write;
    let bad = (at, BOUNDS);
    let range = first.forward_range.as_ref().ok_or(bad)?;
    let word_body = tail(shape, range.word_extension).ok_or(bad)?;
    let byte_body = tail(shape, range.byte_extension).ok_or(bad)?;
    let back = tail(shape, first.extension).ok_or(bad)?;
    let [position, extra] = binary(shape, first.start, Op::U64Sub, at).ok_or(bad)?;
    let [packed, entry] = binary(shape, first.distance, Op::U64WrappingSub, at).ok_or(bad)?;
    let (history_key, packed_position) =
        match_history_keys::packed(shape, packed, at).ok_or(bad)?;
    let distance_at = shape.site(first.distance).ok_or(bad)?;
    let (read, [_, selector]) =
        operands_for(shape, entry, Primitive::MatrixScalarAccess, distance_at).ok_or(bad)?;
    let history = match_history_keys::derive(shape, dag, blocks, seed, parser, read, history_key)?;
    let first_visit = (word_body.initialize(), BOUNDS);
    let &[input, current, candidate, initial, limit] = shape
        .pack(word_body.seed(), word_body.initialize())
        .ok_or(first_visit)?
    else {
        return Err(first_visit);
    };
    let start_length = shape.u64(initial).ok_or(first_visit)?;
    let maximum = shape.u64(limit).ok_or(first_visit)?;
    if extra != first.extra
        || packed_position != position
        || current != position
        || !shape.same_row(sampled.carrier(), 0, input, word_body.initialize())
        || binary(shape, candidate, Op::U64WrappingSub, word_body.initialize())
            != Some([position, first.distance])
        || start_length != 8
        || maximum != range.maximum_accepted
        || range.minimum_accepted != 4
        || range.maximum_distance >= (1 << 32)
        || word_body.parent() != Some(parser)
        || byte_body.parent() != Some(range.word_extension)
        || back.parent() != Some(parser)
    {
        return Err(first_visit);
    }

    let (forward_guard, _) = branches(shape, parser)
        .find(|&(site, predicate)| {
            binary(shape, predicate, Op::U64Lt, site) == Some([position, first.forward_cut])
                && shape.true_edge_precedes(site, read)
        })
        .ok_or(bad)?;
    let (distance_guard, _) = branches(shape, parser)
        .find(|&(site, predicate)| {
            let Some([adjusted, cap]) = binary(shape, predicate, Op::U64Lt, site) else {
                return false;
            };
            let Some([distance, one]) = binary(shape, adjusted, Op::U64WrappingSub, site) else {
                return false;
            };
            distance == first.distance
                && shape.u64(one) == Some(1)
                && shape.u64(cap) == Some(range.maximum_distance)
                && shape.true_edge_precedes(site, word_body.initialize())
        })
        .ok_or(bad)?;
    let (word_test, [current_word, prior_word]) =
        first_pair(shape, parser, word_body.initialize()).ok_or(bad)?;
    if match_history_keys::key(shape, current_word, word_test) != Some(history_key) {
        return Err(bad);
    }

    let mut actions = BTreeMap::new();
    record(
        &mut actions,
        read,
        ActionProof::Read {
            row: history.row.row,
            result: version(entry, read),
            selector,
            length_guard: None,
        },
    )?;
    let mut paired = Reads {
        shape,
        input: blocks.input,
        actions: &mut actions,
    };
    paired.word(current_word, word_test, input, position, forward_guard)?;
    paired.word(prior_word, word_test, input, candidate, distance_guard)?;

    let words = extension_words(
        shape,
        range.word_extension,
        word_body,
        byte_body.initialize(),
        &mut paired,
    )?;
    let bytes = extension_bytes(shape, range.byte_extension, byte_body, &mut paired)?;
    let backward = extension_back(shape, first.extension, back, &mut paired)?;
    if words.seed != input || bytes.seed != words.carried || backward.seed != input {
        return Err(first_visit);
    }

    // The sampled cut leaves a full match beyond the current cursor. The
    // paired history reads start earlier and share that upper bound.
    let word_visits = (maximum.checked_sub(start_length).ok_or(bad)?) / 8;
    let byte_visits = (maximum - start_length) % 8;
    // The backward budget is also capped by the previous match end and
    // by the distance from this cursor to the start of the input.
    let back_visits = maximum - range.minimum_accepted;
    let scopes = [
        (range.word_extension, word_body, word_visits),
        (range.byte_extension, byte_body, byte_visits),
        (first.extension, back, back_visits),
    ]
    .map(|(id, tail, active)| {
        local_scope(dag, id, tail.header(), tail.latch(), tail.parent(), active)
    })
    .to_vec();
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[range.word_extension, first.extension])),
        &mut actions,
    )?;
    Ok(Certificate {
        parser,
        activation,
        input: blocks.input,
        input_length: seed.input_length,
        refilled_history: refill.joined,
        history,
        current_word,
        candidate_word: prior_word,
        maximum_distance: range.maximum_distance,
        position,
        candidate,
        cut: first.forward_cut,
        raw_length: version(first.raw_length, at),
        accepted_length: version(first.length, at),
        minimum_length: range.minimum_accepted,
        maximum_length: maximum,
        backward_limit: first.limit,
        previous_end: first.previous_end,
        token_write: at,
        deferred: inactive_deferred(shape, blocks, parser, sampled),
        scopes,
        actions,
    })
}

#[derive(Serialize)]
pub(in super::super) struct InactiveDeferred {
    pub(in super::super) parser: u32,
    pub(super) initialize: Site,
    input_guard: Site,
    pub(in super::super) probe: Site,
    short_maximum: u64,
    pub(in super::super) children: Vec<u32>,
}

fn inactive_deferred(
    shape: &Shape<'_, '_>,
    blocks: &Geometry,
    parser: u32,
    sampled: &super::Tail,
) -> Option<InactiveDeferred> {
    let paths = blocks.parser_paths.as_ref()?.as_ref().ok()?;
    let next = paths
        .alternatives
        .iter()
        .find(|path| path.first == [parser])?
        .last?;
    let dense = blocks.dense.get(&next)?.as_ref().ok()?;
    let tail = tail(shape, next)?;
    let initialize = tail.initialize();
    let seed = shape.pack(tail.seed(), initialize)?;
    if tail.parent() != Some(blocks.iteration)
        || project(shape, *seed.get(1)?) != Some((sampled.result(), 0))
        || !shape.definition_precedes(sampled.exit(), initialize)
        || dense.deferred_match.is_empty()
    {
        return None;
    }
    let (probe, short_maximum, input_guard) = branches(shape, next).find_map(|(at, test)| {
        if !dense
            .deferred_match
            .iter()
            .all(|arm| shape.true_edge_precedes(at, arm.probe_length.at))
        {
            return None;
        }
        let length_limit = |value| {
            let [length, cap] = binary(shape, value, Op::U64Le, at)?;
            let lane = shape.lane(tail.carrier(), length)?;
            (seed.get(lane as usize) == Some(&blocks.length) && shape.invariant_lane(tail, lane))
                .then_some(shape.u64(cap)?)
        };
        let short = match_history_keys::conjunct(shape, test, at, &length_limit, 0)?;
        let input_guard =
            match_history_keys::long_branch(shape, blocks, initialize, short.checked_add(1)?)?;
        Some((at, short, input_guard))
    })?;
    let nested = shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .map(|(id, child)| (id as u32, child.as_ref()));
    let direct: Vec<_> = nested
        .clone()
        .filter_map(|(id, child)| {
            (child.parent() == Some(next) && shape.true_edge_precedes(probe, child.initialize()))
                .then_some(id)
        })
        .collect();
    let children = nested
        .filter_map(|(id, _)| {
            direct
                .iter()
                .any(|&root| shape.facts.lexical_ancestor(Some(root), Some(id)))
                .then_some(id)
        })
        .collect();
    Some(InactiveDeferred {
        parser: next,
        initialize,
        input_guard,
        probe,
        short_maximum,
        children,
    })
}

fn first_pair(shape: &Shape<'_, '_>, id: u32, into: Site) -> Option<(Site, [Value; 2])> {
    branches(shape, id).find_map(|(at, condition)| {
        let [difference, zero] = binary(shape, condition, Op::U64Eq, at)?;
        (shape.u64(zero) == Some(0) && shape.true_edge_precedes(at, into))
            .then_some((at, binary(shape, difference, Op::U64BitXor, at)?))
    })
}

/// Validate the little-endian packing tree once. The caller binds each
/// one-based lane to its own initialized read and branch evidence.
pub(in super::super) fn packed_lanes(
    shape: &Shape<'_, '_>,
    word: Value,
    at: Site,
    mask: u8,
    mut byte: impl FnMut(Value, u64) -> Result<(), Missing>,
) -> Result<(), Missing> {
    let mut loaded = 0_u8;
    let mut pending = vec![(word, 0_u64)];
    while let Some((value, lane)) = pending.pop() {
        let bad = (shape.site(value).unwrap_or(at), READ);
        if let Some([a, b]) = binary(shape, value, Op::U64BitOr, at) {
            pending.extend([(a, lane), (b, lane)]);
        } else if let Some([data, shift]) = binary(shape, value, Op::U64ShlWrap, at) {
            let by = shape
                .u64(shift)
                .filter(|bits| bits % 8 == 0 && *bits < 64)
                .ok_or(bad)?;
            pending.push((data, lane + by / 8));
        } else {
            let flag = 1_u8
                .checked_shl(u32::try_from(lane).map_err(|_| bad)?)
                .ok_or(bad)?;
            if loaded & flag != 0 {
                return Err(bad);
            }
            byte(value, lane + 1)?;
            loaded |= flag;
        }
    }
    (loaded == mask).then_some(()).ok_or((at, READ))
}

pub(super) struct Reads<'a, 'p, 'o> {
    pub(super) shape: &'a Shape<'a, 'p>,
    pub(super) input: RowFact,
    pub(super) actions: &'o mut BTreeMap<Site, ActionProof>,
}

impl Reads<'_, '_, '_> {
    fn word(
        &mut self,
        word: Value,
        at: Site,
        input: Value,
        base: Value,
        guard: Site,
    ) -> Result<(), Missing> {
        self.prefix(word, at, input, base, guard, 8)
    }

    pub(super) fn prefix(
        &mut self,
        word: Value,
        at: Site,
        input: Value,
        base: Value,
        guard: Site,
        width: u8,
    ) -> Result<(), Missing> {
        self.prefix_on(word, at, input, base, (guard, true), width)
    }

    pub(super) fn prefix_on(
        &mut self,
        mut word: Value,
        at: Site,
        input: Value,
        base: Value,
        edge: (Site, bool),
        width: u8,
    ) -> Result<(), Missing> {
        let bad = (at, READ);
        let mask = match width {
            8 => u8::MAX,
            4 => {
                let &[small] = scalar(self.shape, word, Op::U32ToU64, at).ok_or(bad)? else {
                    return Err(bad);
                };
                word = self.narrow_source(small, at)?;
                0b1111
            }
            _ => return Err(bad),
        };
        self.packed(word, at, input, base, edge, mask)
    }

    pub(super) fn prefix32(
        &mut self,
        word: Value,
        at: Site,
        input: Value,
        base: Value,
        guard: Site,
    ) -> Result<(), Missing> {
        let packed = self.narrow_source(word, at)?;
        self.packed(packed, at, input, base, (guard, true), 0b1111)
    }

    fn narrow_source(&self, value: Value, at: Site) -> Result<Value, Missing> {
        let bad = (at, READ);
        let &[packed] = scalar(self.shape, value, Op::U64ToU32, at).ok_or(bad)? else {
            return Err(bad);
        };
        Ok(packed)
    }

    fn packed(
        &mut self,
        word: Value,
        at: Site,
        input: Value,
        base: Value,
        edge: (Site, bool),
        mask: u8,
    ) -> Result<(), Missing> {
        let shape = self.shape;
        packed_lanes(shape, word, at, mask, |value, one| {
            self.byte_on(value, at, input, base, one, edge)
        })
    }

    fn byte(
        &mut self,
        wide: Value,
        at: Site,
        input: Value,
        base: Value,
        one: u64,
        guard: Site,
    ) -> Result<(), Missing> {
        self.byte_on(wide, at, input, base, one, (guard, true))
    }

    fn byte_on(
        &mut self,
        wide: Value,
        at: Site,
        input: Value,
        base: Value,
        one: u64,
        (guard, taken): (Site, bool),
    ) -> Result<(), Missing> {
        let bad = (self.shape.site(wide).unwrap_or(at), READ);
        let &[byte] = scalar(self.shape, wide, Op::U8ToU64, at).ok_or(bad)? else {
            return Err(bad);
        };
        let (site, [row, selector]) =
            operands_for(self.shape, byte, Primitive::MatrixScalarAccess, at).ok_or(bad)?;
        if row != input
            || !self.shape.branch_edge_precedes(guard, taken, site)
            || offset(self.shape, selector, base, site) != Some(one)
        {
            return Err((site, READ));
        }
        record(
            self.actions,
            site,
            ActionProof::SpanRead {
                row: row_fact(row, site, CompactPortKind::U8, self.input.extent),
                result: version(byte, site),
                selector,
                word: base,
                one_based_offset: one,
                guard,
                guard_taken: taken,
            },
        )
    }

    fn first_byte(&self, value: Value, at: Site) -> Option<(Site, Value)> {
        if let Some([lower, _]) = binary(self.shape, value, Op::U64BitOr, at) {
            self.first_byte(lower, at)
        } else {
            let &[byte] = scalar(self.shape, value, Op::U8ToU64, at)? else {
                return None;
            };
            let (site, [_, selector]) =
                operands_for(self.shape, byte, Primitive::MatrixScalarAccess, at)?;
            let [base, one] = binary(self.shape, selector, Op::U64Add, at)
                .or_else(|| binary(self.shape, selector, Op::U64WrappingAdd, at))?;
            (self.shape.u64(one) == Some(1)).then_some((site, base))
        }
    }
}

pub(super) struct Transported {
    pub(super) seed: Value,
    pub(super) carried: Value,
}

pub(super) fn extension_words(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &super::Tail,
    remainder: Site,
    read: &mut Reads<'_, '_, '_>,
) -> Result<Transported, Missing> {
    let latch = tail.latch();
    let bad = (latch, READ);
    let &[input, pos, prior, advance, maximum] = shape.pack(tail.next(), latch).ok_or(bad)? else {
        return Err(bad);
    };
    let [rank, progress] = binary(shape, advance, Op::U64WrappingAdd, latch).ok_or(bad)?;
    let (tested, [difference, zero]) = equality(shape, id, latch).ok_or(bad)?;
    if shape.u64(zero) != Some(0) {
        return Err(bad);
    }
    let (guard, [(word, at), (empty, _)]) = branches(shape, id)
        .find_map(|(site, test)| {
            let [end, cap] = binary(shape, test, Op::U64Le, site)?;
            if cap != maximum
                || binary(shape, end, Op::U64WrappingAdd, site)? != [rank, progress]
                || !shape.branch_edge_precedes(site, false, remainder)
            {
                return None;
            }
            shape.values_selected_by(difference, test, tested)
        })
        .ok_or(bad)?;
    let [left, right] = binary(shape, word, Op::U64BitXor, at).ok_or(bad)?;
    if shape.u64(empty) != Some(0) {
        return Err(bad);
    }
    for (value, current) in [(left, pos), (right, prior)] {
        let (_, base) = read.first_byte(value, at).ok_or(bad)?;
        if binary(shape, base, Op::U64WrappingAdd, at) != Some([current, rank]) {
            return Err(bad);
        }
        read.word(value, at, input, base, guard)?;
    }
    let seed = *shape
        .pack(tail.seed(), tail.initialize())
        .ok_or(bad)?
        .first()
        .ok_or(bad)?;
    Ok(Transported {
        seed,
        carried: input,
    })
}

pub(super) fn extension_bytes(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &super::Tail,
    read: &mut Reads<'_, '_, '_>,
) -> Result<Transported, Missing> {
    let latch = tail.latch();
    let bad = (latch, READ);
    let &[input, pos, prior, advance, maximum] = shape.pack(tail.next(), latch).ok_or(bad)? else {
        return Err(bad);
    };
    let [rank, _] = binary(shape, advance, Op::U64WrappingAdd, latch).ok_or(bad)?;
    let (gate, [a, b]) = equality(shape, id, latch).ok_or(bad)?;
    let (guard, _) = branches(shape, id)
        .find(|&(site, test)| {
            binary(shape, test, Op::U64Lt, site) == Some([rank, maximum])
                && shape.true_edge_precedes(site, gate)
        })
        .ok_or(bad)?;
    for (value, current) in [(a, pos), (b, prior)] {
        let (_, base) = read.first_byte(value, gate).ok_or(bad)?;
        if binary(shape, base, Op::U64WrappingAdd, gate) != Some([current, rank]) {
            return Err(bad);
        }
        read.byte(value, gate, input, base, 1, guard)?;
    }
    let seed = *shape
        .pack(tail.seed(), tail.initialize())
        .ok_or(bad)?
        .first()
        .ok_or(bad)?;
    Ok(Transported {
        seed,
        carried: input,
    })
}

fn equality(shape: &Shape<'_, '_>, id: u32, into: Site) -> Option<(Site, [Value; 2])> {
    branches(shape, id).find_map(|(at, test)| {
        let values = binary(shape, test, Op::U64Eq, at)?;
        shape.true_edge_precedes(at, into).then_some((at, values))
    })
}

fn extension_back(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &super::Tail,
    read: &mut Reads<'_, '_, '_>,
) -> Result<Transported, Missing> {
    let latch = tail.latch();
    let bad = (latch, READ);
    let &[input, previous, distance, remainder, _] = shape.pack(tail.next(), latch).ok_or(bad)?
    else {
        return Err(bad);
    };
    let [available, _] = binary(shape, remainder, Op::U64Sub, latch).ok_or(bad)?;
    let (same, predicate) = branches(shape, id)
        .find(|&(site, _)| shape.true_edge_precedes(site, latch))
        .ok_or(bad)?;
    let (guard, [expected, _]) = branches(shape, id)
        .find_map(|(site, test)| {
            let [current, zero] = binary(shape, test, Op::U64Ne, site)?;
            let (actual, sources) = shape.values_selected_by(predicate, test, same)?;
            (current == available && shape.u64(zero) == Some(0) && actual == site)
                .then_some((actual, sources))
        })
        .ok_or(bad)?;
    let [a, b] = binary(shape, expected.0, Op::U64Eq, expected.1).ok_or(bad)?;
    let (_, left) = read.first_byte(a, expected.1).ok_or(bad)?;
    let (_, right) = read.first_byte(b, expected.1).ok_or(bad)?;
    if previous != left
        || binary(shape, right, Op::U64WrappingSub, expected.1) != Some([previous, distance])
    {
        return Err(bad);
    }
    read.byte(a, expected.1, input, left, 1, guard)?;
    read.byte(b, expected.1, input, right, 1, guard)?;
    let seed = *shape
        .pack(tail.seed(), tail.initialize())
        .ok_or(bad)?
        .first()
        .ok_or(bad)?;
    Ok(Transported {
        seed,
        carried: input,
    })
}
