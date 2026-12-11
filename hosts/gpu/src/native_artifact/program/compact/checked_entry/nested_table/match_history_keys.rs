//! Relate each live packed history entry to the hash slot that contains it.

use super::super::{
    huffman_tree::scalar,
    latest_write::Place,
    match_blocks::Geometry,
    scanned_cursor::induction::resources::{scan_rows, scan_values::Transport},
};
use super::{
    CompactPortKind, Missing, Op, Primitive, RowVersion, Shape, Site, Value, WorkDag, binary,
    header_runs::branches, match_history_seed, operation, tail,
};
use serde::Serialize;

const BAD: &str = "match history must retain the packed key in its own live hash bucket";
const LOW_WORD: u64 = u32::MAX as u64;
const WORD_SPACE: u64 = LOW_WORD + 1;

#[derive(Serialize)]
pub(super) struct Certificate {
    pub(super) row: scan_rows::Proof,
    key: Value,
    pub(super) selector: Value,
    pub(super) width: Option<u32>,
    factor: u64,
    pub(super) long_guard: Option<Site>,
    #[serde(skip_serializing_if = "Option::is_none")]
    query_width: Option<RowVersion>,
    writes: Vec<Write>,
}

impl Certificate {
    pub(super) fn recognizes(&self, site: Site, selector: Value) -> bool {
        self.writes
            .iter()
            .any(|write| (write.site, write.selector) == (site, selector))
    }
}

#[derive(Serialize)]
struct Write {
    site: Site,
    payload_key: Value,
    selector: Value,
    width: Option<RowVersion>,
    long_guard: Option<Site>,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &match_history_seed::Certificate,
    parser: u32,
    read: Site,
    expected_key: Value,
) -> Result<Certificate, Missing> {
    let probe = Probe { parser, read, key: expected_key, latest: None };
    let certificate = policy_lookup(shape, dag, blocks, seed, probe)?;
    certificate.width.is_some().then_some(certificate).ok_or((read, BAD))
}

pub(super) struct Probe {
    pub(super) parser: u32,
    pub(super) read: Site,
    pub(super) key: Value,
    /// The just-indexed row, when this probe follows another in the same visit.
    pub(super) latest: Option<Value>,
}

pub(super) fn policy_lookup(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    seed: &match_history_seed::Certificate,
    probe: Probe,
) -> Result<Certificate, Missing> {
    let Probe { parser, read, key: expected_key, latest } = probe;
    let missing = (read, BAD);
    let ([row, selector], _) =
        operation(shape, read, Primitive::MatrixScalarAccess).ok_or(missing)?;
    let owner = tail(shape, blocks.iteration).ok_or(missing)?;
    let parser_tail = tail(shape, parser).ok_or(missing)?;
    let (source_width, widths, large_from) = seed.hash_policy();
    if parser == blocks.iteration
        || !shape.facts.lexical_ancestor(Some(blocks.iteration), Some(parser))
        || shape.scope(read) != Some(parser)
        || !latest.map_or_else(|| shape.same_row(parser_tail.carrier(), 1, row, read), |current| row == current)
        || !shape.invariant_lane(owner, 10)
    {
        return Err(missing);
    }
    let long_guard = long_write(shape, blocks, read, large_from);
    let [minimum_width, _, large_width] = widths;
    let hash = slot(shape, selector, read).ok_or(missing)?;
    let shift = 32_u32.checked_sub(large_width).ok_or(missing)?;
    let transport = Transport::new(shape);
    let width = Width {
        shape,
        blocks,
        transport,
        policy: source_width,
        large: large_width,
        shift,
        large_from,
    };
    let bucket = 1_u64 << 32_u32.checked_sub(minimum_width).ok_or(missing)?;
    let (lineage, writes, query_width) = lineage(
        shape, dag, read, row, seed.history, &hash, expected_key, bucket,
        |shift, site| width.check(shift, site),
    )?;
    Ok(Certificate {
        row: lineage,
        key: expected_key,
        selector,
        width: long_guard.map(|_| large_width),
        factor: hash.factor,
        long_guard,
        query_width: if long_guard.is_none() { query_width } else { None },
        writes,
    })
}

pub(super) fn fixed_lookup(
    shape: &Shape<'_, '_>, dag: &mut WorkDag, history: super::RowFact, bits: u32, probe: Probe,
) -> Result<Certificate, Missing> {
    let Probe {parser, read, key, latest} = probe;
    let missing = (read, BAD);
    let ([row, selector], _) = operation(shape, read, Primitive::MatrixScalarAccess).ok_or(missing)?;
    let owner = tail(shape, parser).ok_or(missing)?;
    if shape.scope(read) != Some(parser)
        || !latest.map_or_else(|| shape.same_row(owner.carrier(), 1, row, read), |current| row == current)
        || bits == 0 || bits > 32 || history.extent.minimum < 1_u64 << bits
    {
        return Err(missing);
    }
    let hash = slot(shape, selector, read).ok_or(missing)?;
    let transport = Transport::new(shape);
    let check = |shift, at| {
        let [total, width] = binary(shape, shift, Op::U64WrappingSub, at)?;
        let leaves = transport.sources(Place::value(width, at))?;
        (shape.u64(total)? == 32 && !leaves.is_empty()
            && leaves.iter().all(|leaf| leaf.fields.is_empty() && shape.u64(leaf.value) == Some(u64::from(bits)))
        ).then_some((None, None))
    };
    let (row, writes, query_width) = lineage(
        shape, dag, read, row, history, &hash, key, 1_u64 << (32 - bits), check,
    )?;
    Ok(Certificate {
        row, key, selector, width: Some(bits), factor: hash.factor,
        long_guard: None, query_width, writes,
    })
}

fn lineage(
    shape: &Shape<'_, '_>, dag: &mut WorkDag, read: Site, row: Value,
    history: super::RowFact, hash: &Slot, expected_key: Value, bucket: u64,
    check: impl Fn(Value, Site) -> Option<(Option<RowVersion>, Option<Site>)>,
) -> Result<(scan_rows::Proof, Vec<Write>, Option<RowVersion>), Missing> {
    let missing = (read, BAD);
    // Subtracting a larger packed position borrows one from the key. For a
    // small positive distance that would make the keys adjacent modulo 2^32.
    // Adjacent keys separate by either factor or its complement and cannot
    // occur in the same bucket. A zero seed has no position to borrow from.
    let (query_width, _) = check(hash.shift, read).ok_or(missing)?;
    if hash.key != expected_key
        || hash.factor < bucket
        || WORD_SPACE
            .checked_sub(hash.factor)
            .is_none_or(|gap| gap < bucket)
    {
        return Err(missing);
    }
    let lineage =
        scan_rows::from_seed(dag, shape, super::version(row, read), history).ok_or(missing)?;
    if lineage.row.kind != CompactPortKind::U64Row {
        return Err(missing);
    }
    let writes = lineage
        .replacements
        .iter()
        .map(|step| {
            let site = step.at;
            let bad = (site, BAD);
            let ([_, payload, selector], _) =
                operation(shape, site, Primitive::MatrixIndexedReplace).ok_or(bad)?;
            let hash_write = slot(shape, selector, site).ok_or(bad)?;
            let (payload_key, _) = packed(shape, payload, site).ok_or(bad)?;
            if hash_write.factor != hash.factor || payload_key != hash_write.key {
                return Err(bad);
            }

            let (width, long_guard) = check(hash_write.shift, site).ok_or(bad)?;
            Ok(Write {
                site,
                payload_key,
                selector,
                width,
                long_guard,
            })
        })
        .collect::<Result<_, Missing>>()?;
    Ok((lineage, writes, query_width))
}

struct Width<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    blocks: &'a Geometry,
    transport: Transport<'a, 'p>,
    policy: RowVersion,
    large: u32,
    shift: u32,
    large_from: u64,
}

impl Width<'_, '_> {
    fn check(&self, shift: Value, site: Site) -> Option<(Option<RowVersion>, Option<Site>)> {
        let shape = self.shape;
        let long = || long_write(shape, self.blocks, site, self.large_from);
        if shape.u64(shift) == Some(self.shift.into()) {
            return Some((None, Some(long()?)));
        }
        let [total, used] = binary(shape, shift, Op::U64WrappingSub, site)?;
        if shape.u64(total) != Some(32) {
            return None;
        }
        let sources = self.transport.sources_until(
            Place::value(used, site),
            |place| place.fields.is_empty() && place.value == self.policy.value,
            |_| Some(()),
        )?;
        let mut guarded = None;
        for value in sources {
            if !value.fields.is_empty() {
                return None;
            }
            if value.value == self.policy.value
                && self.transport.available(self.policy.at, value.at)
            {
                continue;
            }
            if shape.u64(value.value) != Some(self.large.into()) {
                return None;
            }
            guarded = Some(long()?);
        }
        Some((
            Some(super::version(used, shape.site(used).unwrap_or(site))),
            guarded,
        ))
    }
}

pub(super) fn key(shape: &Shape<'_, '_>, mut value: Value, mut at: Site) -> Option<Value> {
    loop {
        value = shape.packed_source(value, at);
        if let Some(&[source]) = scalar(shape, value, Op::U32ToU64, at)
            .or_else(|| scalar(shape, value, Op::U64ToU32, at))
        {
            at = shape.site(value)?;
            value = source;
        } else if let Some([source, mask]) = binary(shape, value, Op::U64BitAnd, at)
            && shape.u64(mask) == Some(LOW_WORD)
        {
            at = shape.site(value)?;
            value = source;
        } else {
            return Some(value);
        }
    }
}

pub(super) fn packed(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, Value)> {
    let [upper, lower] = binary(shape, value, Op::U64BitOr, at)?;
    let [word, shift] = binary(shape, upper, Op::U64ShlWrap, at)?;
    let [position, mask] = binary(shape, lower, Op::U64BitAnd, at)?;
    (shape.u64(shift) == Some(32) && shape.u64(mask) == Some(LOW_WORD))
        .then_some((key(shape, word, at)?, position))
}

struct Slot {
    key: Value,
    factor: u64,
    shift: Value,
}

fn slot(shape: &Shape<'_, '_>, selector: Value, at: Site) -> Option<Slot> {
    let [hash, one] = binary(shape, selector, Op::U64WrappingAdd, at)
        .or_else(|| binary(shape, selector, Op::U64Add, at))?;
    let [mixed, shift] = binary(shape, hash, Op::U64ShrWrap, at)?;
    let [product, mask] = binary(shape, mixed, Op::U64BitAnd, at)?;
    let [input, factor] = binary(shape, product, Op::U64WrappingMul, at)?;
    // The multiplication consumes a zero-extended 32-bit key.
    scalar(shape, input, Op::U32ToU64, at)?;
    (shape.u64(one) == Some(1) && shape.u64(mask) == Some(LOW_WORD)).then_some(Slot {
        key: key(shape, input, at)?,
        factor: shape.u64(factor)?,
        shift,
    })
}

fn long_write(shape: &Shape<'_, '_>, blocks: &Geometry, site: Site, lower: u64) -> Option<Site> {
    let mut id = shape.scope(site)?;
    let mut current = site;
    while id != blocks.iteration {
        let outer = tail(shape, id)?;
        id = outer.parent()?;
        current = outer.initialize();
    }
    long_branch(shape, blocks, current, lower)
}

pub(super) fn long_branch(
    shape: &Shape<'_, '_>,
    blocks: &Geometry,
    site: Site,
    lower: u64,
) -> Option<Site> {
    branches(shape, blocks.iteration).find_map(|(at, condition)| {
        if !shape.true_edge_precedes(at, site) {
            return None;
        }
        let lower_bound = |value| {
            if let Some([length, limit]) = binary(shape, value, Op::U64Gt, at) {
                (length == blocks.length).then_some(shape.u64(limit)?.checked_add(1)?)
            } else if let Some([length, limit]) = binary(shape, value, Op::U64Ge, at) {
                (length == blocks.length).then_some(shape.u64(limit)?)
            } else {
                None
            }
            .filter(|&bound| bound >= lower)
        };
        conjunct(shape, condition, at, &lower_bound, 0).map(|_| at)
    })
}

pub(in super::super) fn conjunct<T>(
    shape: &Shape<'_, '_>,
    predicate: Value,
    at: Site,
    extract: &impl Fn(Value) -> Option<T>,
    depth: u8,
) -> Option<T> {
    if let Some(found) = extract(predicate) {
        return Some(found);
    }
    if depth == 8 {
        return None;
    }
    binary(shape, predicate, Op::BoolAnd, at)?
        .into_iter()
        .find_map(|part| conjunct(shape, part, at, extract, depth + 1))
}
