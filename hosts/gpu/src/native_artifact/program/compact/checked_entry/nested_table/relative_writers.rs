//! Token writers with a relative position in the high bits. The
//! producer has established disjoint match intervals for this very row.
use super::super::super::{
    Tail, huffman_tree::scalar, cursor_progress::regular::Blocks, match_blocks::packing,
};
use super::{
    Action, Kind, Loop, Op, OrdinaryRead, Primitive, Resolver, RowVersion, Shape, Site, Value,
    Writer, add_one, binary, branches, edge, literal_quad, masked_token, operands_for,
};
use std::collections::BTreeMap;

pub(in super::super::super) fn derive(
    shape: &Shape<'_, '_>,
    parent: u32,
    blocks: &Blocks,
) -> BTreeMap<u32, Result<Writer, super::Missing>> {
    let geometry = &blocks.geometry;
    writers(
        shape,
        Some(parent),
        geometry.port,
        [geometry.begin, geometry.end],
        geometry.width,
        |row, _| row == blocks.tokens,
    )
}

/// Bind the count and the writer lane to the same certified producer.
/// Separate projections of a returned frame may name the same field.
pub(in super::super::super) fn writers(
    shape: &Shape<'_, '_>,
    parent: Option<u32>,
    port: usize,
    interval: [Value; 2],
    maximum: u64,
    current: impl Fn(Value, Site) -> bool,
) -> BTreeMap<u32, Result<Writer, super::Missing>> {
    let resolver = Resolver::new(shape);
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(index, cycle)| {
            let Loop::Tail(tail) = cycle else { return None };
            let id = index as u32;
            if tail.parent() != parent {
                return None;
            }
            let init = tail.initialize();
            let seed = shape.pack(tail.seed(), init)?;
            if !matches!(seed.len(), 11 | 13) {
                return None;
            }
            let (rank, count) = shape.rank_guard(id, tail)?;
            let (_, [tokens]) =
                operands_for(shape, *seed.last()?, Primitive::SequenceLength, init)?;
            if !current(tokens, init) {
                return None;
            }
            let proof = (|| {
                if seed[7] != tokens
                    || shape.lane(tail.carrier(), rank)? as usize != seed.len() - 2
                    || shape.lane(tail.carrier(), count)? as usize != seed.len() - 1
                    || shape.borrowed_row(seed[3], init)? != shape.plan().inputs()[port].value()
                {
                    return None;
                }
                super::prove(
                    shape,
                    &resolver,
                    super::Encoding::Relative(interval, maximum),
                    id,
                    tail,
                    rank,
                    count,
                    tokens,
                )
            })()
            .ok_or((
                tail.header(),
                "relative token writer lost its counted input, literal span or code lookup",
            ));
            Some((id, proof))
        })
        .collect()
}

pub(super) fn gap(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    input: Value,
    words: Value,
    end: Value,
) -> Option<(u32, Value, literal_quad::split::Split)> {
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .find_map(|(index, cycle)| {
            let Loop::Tail(child) = cycle else {
                return None;
            };
            if child.parent() != Some(id) {
                return None;
            }
            let init = child.initialize();
            let seed = shape.pack(child.seed(), init)?;
            let &[_, _, _, source, position, stop, table] = seed else {
                return None;
            };
            if [source, stop, table] != [input, end, words]
                || [seed[0], seed[1], seed[2], position]
                    .into_iter()
                    .zip([0, 1, 2, 6])
                    .any(|(v, lane)| shape.lane(tail.carrier(), v) != Some(lane))
            {
                return None;
            }
            let entered = branches(shape, id).find_map(|(site, test)| {
                (binary(shape, test, Op::U64Lt, site)? == [position, end]
                    && shape.true_edge_precedes(site, init))
                .then_some(test)
            })?;
            let split = literal_quad::split::derive(shape, id, tail, child, entered)?;
            Some((index as u32, position, split))
        })
}

pub(super) fn slot(shape: &Shape<'_, '_>, ordinal: Value, token: Value, at: Site) -> bool {
    let Some((decision, test, _)) = shape.boolean_selection(ordinal, at) else {
        return false;
    };
    let Some([distance, _]) = binary(shape, test, Op::U64Le, decision) else {
        return false;
    };
    masked_token(shape, distance, token, 9, 65535, decision)
        && packing::slot_formula(shape, ordinal, distance, at)
}

pub(super) fn ordinary(
    shape: &Shape<'_, '_>,
    id: u32,
    more: Value,
    token: Value,
    words: Value,
    relative: bool,
    maximum: u64,
) -> Option<Vec<OrdinaryRead>> {
    let distance_slot = |index, at| {
        if relative {
            slot(shape, index, token, at)
        } else {
            binary(shape, index, Op::U64ShrWrap, at)
                .is_some_and(|[word, by]| word == token && shape.u64(by) == Some(57))
        }
    };
    let mut reads = [None, None, None];
    for (index, block) in shape.plan().blocks().iter().enumerate() {
        let at = index as Site;
        if block.iteration() != Some(id) {
            continue;
        }
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = block.action()
        else {
            continue;
        };
        let &[row, selector] = operands.as_ref() else {
            continue;
        };
        if template.primitive() != Primitive::MatrixScalarAccess
            || shape.kind(*output) != Some(Kind::U32)
            || !edge(shape, id, more, true, at)
        {
            continue;
        }
        let (route, maximum_selector, initialized) = if row == words {
            let ordinal = add_one(shape, selector, at)?;
            if let Some([wide, mask]) = binary(shape, ordinal, Op::U64BitAnd, at) {
                let &[key] = scalar(shape, wide, Op::U32ToU64, at)? else {
                    return None;
                };
                let (recipes, length, _) = shape.guarded_u32(key, shape.site(wide)?)?;
                if shape.u64(mask)? != 511 || !masked_token(shape, length, token, 0, 511, at) {
                    return None;
                }
                let [_, symbol, _] = packing::recipe_extent(shape, recipes, maximum)?;
                (0, symbol.checked_add(1)?, None)
            } else {
                let [base, index] = binary(shape, ordinal, Op::U64WrappingAdd, at)?;
                if !distance_slot(index, at) {
                    return None;
                }
                (1, shape.u64(base)?.checked_add(packing::MAX_SLOT + 1)?, None)
            }
        } else if let Some([base, index]) = binary(shape, selector, Op::U64WrappingAdd, at)
            && distance_slot(index, at)
        {
            let [_, _, size] = packing::recipe_extent(shape, row, maximum)?;
            let base = shape.u64(base)?;
            let last = base.checked_add(packing::MAX_SLOT)?;
            if base == 0 || size < last { return None; }
            (2, last, Some(size))
        } else {
            // The guarded length recipe load has an independent current-length proof.
            continue;
        };
        let proof = OrdinaryRead {
            current: RowVersion { value: row, at },
            selector,
            maximum_selector,
            initialized,
        };
        if reads[route].replace(proof).is_some() {
            return None;
        }
    }
    reads.into_iter().collect()
}
