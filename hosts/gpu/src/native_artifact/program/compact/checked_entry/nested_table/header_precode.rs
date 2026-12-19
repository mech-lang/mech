//! Trim the precode's widths in the initialized permutation order.
use super::super::{
    Kind, Loop, Missing, Op, Tail, Value, huffman_codes,
    huffman_tree::binary,
    phases,
    shapes::{Shape, Site},
};
use super::{Proof as Header, branches, effects, selection};
use mech_core::{DimensionExpr, SchemaBody, ValueData, snapshot::SequenceView};
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "header_length_writer.rs"]
pub(in super::super) mod writer;

#[derive(Serialize)]
pub(in super::super) struct Proof {
    pub(in super::super) header: Site,
    backedge: [Site; 2],
    pub(in super::super) visits: Vec<u64>,
    result_bounds: [u64; 2],
    permutation: Value,
    permutation_read: Site,
    codeword_read: Site,
    maximum_row_reads: u64,
    #[serde(skip)]
    maximum_code_width: u64,
}

impl Proof {
    pub(in super::super) fn writer_domain(&self) -> (Value, [u64; 2], u64) {
        (self.permutation, self.result_bounds, self.maximum_code_width)
    }
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    phases: &BTreeMap<u32, Result<phases::Proof, Missing>>,
    headers: &BTreeMap<u32, Result<Header, Missing>>,
) -> BTreeMap<u32, Proof> {
    let parents: BTreeMap<_, _> = headers
        .iter()
        .filter_map(|(&id, result)| {
            let parent = shape.plan().iterations()[id as usize].as_ref().parent()?;
            Some((parent, result.as_ref().ok()?))
        })
        .collect();
    if parents.is_empty() {
        return BTreeMap::new();
    }
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, loop_)| {
            let Loop::Tail(tail) = loop_ else { return None };
            let owner = tail.parent()?;
            let header = parents.get(&owner)?;
            let phase = phases.get(&owner)?.as_ref().ok()?;
            let Loop::Tail(parent) = &shape.plan().iterations()[owner as usize] else {
                return None;
            };
            let id = id as u32;
            let proof = prove(shape, id, tail, parent, phase, header)?;
            Some((id, proof))
        })
        .collect()
}

fn prove(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    parent: &Tail,
    phase: &phases::Proof,
    header: &Header,
) -> Option<Proof> {
    let init = tail.initialize();
    let &[words, permutation, number] = shape.pack(tail.seed(), init)? else {
        return None;
    };
    let permutation_lane = shape.lane(parent.carrier(), permutation)?;
    if shape.packed_source(words, init) != header.codes.selected_code
        || shape.u64(number) != Some(header.codes.frequencies)
        || !shape.invariant_lane(parent, permutation_lane)
    {
        return None;
    }
    let active: Vec<_> = (0..phase.body_visits)
        .map(|visit| phase.reaches(visit, init))
        .collect();
    if active != [false, false, true] {
        return None;
    }
    let supplied_permutation = *shape
        .pack(parent.seed(), parent.initialize())?
        .get(permutation_lane as usize)?;
    // The full parser passes the same permutation through its plan loop.
    let permutation = shape.row_origin(supplied_permutation, parent.initialize(), |row, _| {
        is_permutation(shape, row, header.codes.frequencies)
    })?;

    check_trim(
        shape,
        id,
        tail,
        permutation,
        &active,
        header.codes.precode_width_bound.max(1),
        header.codes.frequencies,
    )
}

pub(in super::super) fn direct(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    permutation: Value,
    frequencies: u64,
) -> Option<Proof> {
    if !is_permutation(shape, permutation, frequencies) {
        return None;
    }
    check_trim(shape, id, tail, permutation, &[true], 7, frequencies)
}

fn check_trim(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    permutation: Value,
    active: &[bool],
    maximum_code_width: u64,
    frequencies: u64,
) -> Option<Proof> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let &[words, carried, next] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let [rank, one] = binary(shape, next, Op::U64Sub, latch)?;
    if shape.lane(tail.carrier(), words) != Some(0)
        || shape.lane(tail.carrier(), carried) != Some(1)
        || shape.lane(tail.carrier(), rank) != Some(2)
        || shape.u64(one) != Some(1)
        || shape.packed_source(tail.returned(), tail.finish()) != rank
    {
        return None;
    }
    let (predicate, more, zero, floor) = branches(shape, id).find_map(|(site, test)| {
        let [more, zero] = binary(shape, test, Op::BoolAnd, site)?;
        let [source, limit] = binary(shape, more, Op::U64Gt, site)?;
        let floor = shape.u64(limit)?;
        (source == rank
            && (1..=frequencies).contains(&floor)
            && shape.true_edge_precedes(site, latch))
        .then_some((test, more, zero, floor))
    })?;
    if !branches(shape, id).any(|(site, test)| {
        test == predicate && shape.branch_edge_precedes(site, false, tail.finish())
    }) {
        return None;
    }

    let zero_at = shape.site(zero)?;
    let [last, zero] = binary(shape, zero, Op::U64Eq, latch)?;
    let (width_guard, _, [(width, use_site), (one, _)]) =
        selection(shape, last, zero_at, |test, _| test == more)?;
    let (source, symbol, codeword_read) =
        huffman_codes::shifted_u32_read(shape, width, 16, use_site)?;
    let (widen, &[selected]) = shape.primitive(symbol, Op::U8ToU64)? else {
        return None;
    };
    let (permutation_guard, _, [(entry, entry_at), (otherwise, _)]) =
        selection(shape, selected, widen, |test, _| test == more)?;
    let (perm_row, ordinal, permutation_read) = shape.guarded_integer(entry, entry_at, Kind::U8)?;
    if source != words
        || perm_row != carried
        || shape.u64(one) != Some(1)
        || shape.u64(zero) != Some(0)
        || !shape.is_zero_u8(otherwise)
        || !binary(shape, ordinal, Op::U64Sub, permutation_read)
            .is_some_and(|[previous, amount]| previous == rank && shape.u64(amount) == Some(1))
        || !shape.true_edge_precedes(width_guard, codeword_read)
        || !shape.true_edge_precedes(permutation_guard, permutation_read)
        || !effects(
            shape,
            id,
            &[permutation_read, codeword_read],
            &[],
            None,
            None,
        )
        || shape
            .plan()
            .iterations()
            .iter()
            .any(|loop_| loop_.as_ref().parent() == Some(id))
    {
        return None;
    }

    // Each active visit decreases the rank by one. The final visit at
    // the proved floor performs neither of the two guarded reads.
    let visits = active
        .iter()
        .map(|&visit| if visit { frequencies - floor + 1 } else { 0 })
        .collect();
    Some(Proof {
        header: tail.header(),
        backedge: [latch, tail.header()],
        visits,
        result_bounds: [floor, frequencies],
        permutation,
        permutation_read,
        codeword_read,
        maximum_row_reads: 2 * (frequencies - floor),
        maximum_code_width,
    })
}

fn is_permutation(shape: &Shape<'_, '_>, row: Value, frequencies: u64) -> bool {
    if !(1..=super::SYMBOL_CAPACITY).contains(&frequencies) {
        return false;
    }
    let Some(constant) = shape.plan().constants().iter().find(|c| c.value() == row) else {
        return false;
    };
    let value = constant.constant();
    let schema = shape.plan().values()[row.get() as usize].definition();
    if !matches!(schema.closed_body(value.shape()), Ok(SchemaBody::Matrix { dimensions, .. })
        if dimensions.as_ref() == [DimensionExpr::Constant(1), DimensionExpr::Constant(frequencies)])
    {
        return false;
    }
    let ValueData::Matrix(matrix) = value.data() else {
        return false;
    };
    let add = |used, i| (i < frequencies).then(|| used | 1_u64 << i);
    let used = match matrix.elements() {
        SequenceView::U8(values) => values
            .iter()
            .try_fold(0, |used, &i| add(used, u64::from(i))),
        SequenceView::Values(values) => values.iter().try_fold(0, |used, value| {
            let ValueData::U8(i) = value else { return None };
            add(used, u64::from(*i))
        }),
        _ => None,
    };
    used == Some((1_u64 << frequencies) - 1)
}
