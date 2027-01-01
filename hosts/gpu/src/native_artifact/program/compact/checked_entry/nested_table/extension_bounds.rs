//! A length-table selector may come from a clipped prefix or an actual
//! word/byte extension. Prove the bound on every incoming alternative.
use super::super::{
    huffman_tree::{add_left, scalar},
    latest_write::Resolver,
    match_blocks,
};
use super::{Guards, Op, Place, Shape, Site, Transport, Value, binary};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Serialize)]
pub(in super::super) struct Bound {
    pub(in super::super) maximum: u64,
    extensions: BTreeSet<u32>,
}

/// The number of equal leading bytes is bounded by the bit width even
/// for a zero XOR word. Clipping can only reduce this value.
fn prefix(shape: &Shape<'_, '_>, length: Value, at: Site) -> Option<u64> {
    let (branch, test, [width, trailing]) = shape.boolean_selection(length, at)?;
    if binary(shape, test, Op::U64Lt, branch)? != [width, trailing] {
        return None;
    }
    let [zeros, shift] = binary(shape, trailing, Op::U64ShrWrap, branch)?;
    let &[_] = scalar(shape, zeros, Op::U64Ctz, branch)? else {
        return None;
    };
    (shape.u64(shift) == Some(3)).then_some(8)
}

pub(in super::super) fn selector(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    index: Value,
    at: Site,
) -> Option<Bound> {
    let shape = rows.shape;
    let length = add_left(shape, index, 1, at)?;
    let used = shape.site(index)?;
    if shape.u64(length).is_some() || shape.scope(at).is_none() {
        return None;
    }
    let resolver = Resolver::new(shape);
    let mut seen = BTreeSet::new();
    let mut pending = vec![Place::value(length, used)];
    let mut maximum = 0;
    let mut extensions = BTreeSet::new();
    while let Some(value) = pending.pop() {
        let place = resolver.resolve(value);
        if !place.fields.is_empty() || !seen.insert((place.value.get(), place.at)) {
            return None;
        }
        if let Some(n) = shape
            .u64(place.value)
            .or_else(|| prefix(shape, place.value, place.at))
        {
            maximum = maximum.max(n);
        } else if let Some(&(id, body)) = resolver.tails.get(&place.value.get()) {
            if body.parent() != shape.scope(at) || !shape.definition_precedes(body.exit(), place.at)
            {
                return None;
            }
            let init = body.initialize();
            let &[_, _, _, start, cap] = shape.pack(body.seed(), init)? else {
                return None;
            };
            let initial = prefix(shape, start, init)?;
            let limit = guards.ceiling(rows, cap, init)?;
            // The test forms rank + 8 before comparing against the cap.
            let upper = initial.max(limit);
            upper.checked_add(8)?;
            match_blocks::extend_words(shape, &resolver, id, body)?;
            extensions.insert(id);
            maximum = maximum.max(upper);
        } else {
            pending.extend(resolver.copies(&place)?);
        }
    }
    if extensions.is_empty() {
        return None;
    }
    Some(Bound {
        maximum: maximum.checked_add(1)?,
        extensions,
    })
}
