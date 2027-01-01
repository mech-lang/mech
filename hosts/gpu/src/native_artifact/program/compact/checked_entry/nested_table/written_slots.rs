//! A populated prefix of a fixed-size token row. The count and the
//! exact token row must be projections of the same completed block.
use super::super::super::cursor_progress::medium::Blocks;
use super::super::{packing, project};
use super::*;

pub(in super::super::super) fn derive(
    shape: &Shape<'_, '_>,
    parent: u32,
    blocks: &Blocks,
) -> BTreeMap<u32, Result<Writer, Missing>> {
    let resolver = Resolver::new(shape);
    let Some(Loop::Tail(producer)) = shape.plan().iterations().get(blocks.block as usize) else {
        return BTreeMap::new();
    };
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(i, cycle)| {
            let Loop::Tail(body) = cycle else { return None };
            if body.parent() != Some(parent) {
                return None;
            }
            let init = body.initialize();
            let seed = shape.pack(body.seed(), init)?;
            if seed.len() != 11 || project(shape, seed[7]) != Some((producer.result(), 2)) {
                return None;
            }
            let id = i as u32;
            let proof = (|| {
                let (rank, count) = shape.rank_guard(id, body)?;
                if shape.lane(body.carrier(), rank) != Some(9)
                    || shape.lane(body.carrier(), count) != Some(10)
                    || seed[4] != blocks.begin
                    || project(shape, seed[5]) != Some((producer.result(), 3))
                    || project(shape, seed[10]) != Some((producer.result(), 0))
                    || shape.borrowed_row(seed[3], init)
                        != Some(shape.plan().inputs()[blocks.port].value())
                    || !shape.definition_precedes(producer.exit(), init)
                {
                    return None;
                }
                let cached = cache(shape, blocks)?;
                prove(
                    shape,
                    &resolver,
                    Encoding::Slots([blocks.begin, seed[5]], cached),
                    id,
                    body,
                    rank,
                    count,
                    seed[7],
                )
            })()
            .ok_or((
                init,
                "preallocated token writer needs its current prefix, recipes and ordered gaps",
            ));
            Some((id, proof))
        })
        .collect()
}

#[derive(Clone, Copy)]
pub(super) struct Cache {
    pub layout: packing::Layout,
    table: Value,
    maximum: u64,
    slot_maximum: u64,
}

fn cache(shape: &Shape<'_, '_>, blocks: &Blocks) -> Option<Cache> {
    let at = blocks.tokens.site;
    let [word, cache] = binary(shape, blocks.tokens.token, Op::U64BitOr, at)?;
    let [_, low] = binary(shape, word, Op::U64BitOr, at)?;
    let [shifted, _] = binary(shape, low, Op::U64BitOr, at)?;
    let [gap, _] = binary(shape, shifted, Op::U64ShlWrap, at)?;
    let [length, offset] = binary(shape, cache, Op::U64BitOr, at)?;
    let [recipe, bits] = binary(shape, length, Op::U64ShlWrap, at)?;
    let [slot, by] = binary(shape, offset, Op::U64ShlWrap, at)?;
    let layout = packing::Layout {
        lower: blocks.tokens.lower,
        recipe: blocks.tokens.cache_shift,
        slot: shape.u64(by)?,
    };
    let slot_maximum = packing::slot_bound(shape, slot, gap, at, packing::HALF_RANGE)?;
    if shape.u64(bits)? != layout.recipe || layout.recipe >= layout.slot
        || layout.slot >= u64::from(u64::BITS)
        || slot_maximum > u64::MAX >> layout.slot
    {
        return None;
    }
    let &[key] = super::super::super::huffman_tree::scalar(shape, recipe, Op::U32ToU64, at)? else {
        return None;
    };
    let (table, index, _) = shape.guarded_integer(key, shape.site(recipe)?, Kind::U32)?;
    let [max, _, _] = packing::masked_extent(shape, table, blocks.maximum, 0)?;
    (max <= layout.recipe_mask() && index == blocks.tokens.length)
        .then_some(Cache { layout, table, maximum: blocks.maximum, slot_maximum })
}

pub(super) fn ordinary(
    shape: &Shape<'_, '_>,
    id: u32,
    more: Value,
    token: Value,
    words: Value,
    cache: Cache,
) -> Option<Vec<OrdinaryRead>> {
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
        let ordinal = if row == words {
            add_one(shape, selector, at)?
        } else {
            selector
        };
        let (route, maximum_selector, initialized) =
            if let Some([recipe, mask]) = binary(shape, ordinal, Op::U64BitAnd, at) {
                if row != words
                    || !masked_token(shape, recipe, token, cache.layout.recipe, cache.layout.recipe_mask(), at)
                {
                    return None;
                }
                let [_, symbol, _] = packing::masked_extent(
                    shape, cache.table, cache.maximum, shape.u64(mask)?,
                )?;
                (0, symbol.checked_add(1)?, None)
            } else {
                let [base, slot] = binary(shape, ordinal, Op::U64WrappingAdd, at)?;
                let [packed, shift] = binary(shape, slot, Op::U64ShrWrap, at)?;
                if packed != token || shape.u64(shift)? != cache.layout.slot {
                    return None;
                }
                let base = shape.u64(base)?;
                let last = base.checked_add(cache.slot_maximum)?;
                if row == words {
                    (1, last.checked_add(1)?, None)
                } else {
                    let size = packing::row_length(shape, row)?;
                    if base == 0 || size < last {
                        return None;
                    }
                    (2, last, Some(size))
                }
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
