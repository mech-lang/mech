//! Selectors formed from the low ten bits of gathered keys. Unused
//! scratch slots were initialized to zero. A guarded read or a zero
//! fallback therefore retains the alphabet bound, even for a singleton.
use super::super::{
    huffman_tree::add_left,
    latest_write::{Place, Resolver},
};
use super::{Action, Alphabets, Loop, Op, Primitive, Shape, Site, Value, binary, scalar};
use std::collections::BTreeSet;

fn alphabet(shape: &Shape<'_, '_>, tables: &Alphabets, read: Site) -> Option<u64> {
    // Follow the checked read through the call frame, stopping at
    // its producer. Unpacking past a Tail result loses the identity
    // of the gather that established the low-bit range.
    let Action::LibraryCall { operands, .. } = shape.action(read) else {
        return None;
    };
    let resolver = Resolver::new(shape);
    let mut source = resolver.resolve(Place::value(*operands.first()?, read));
    // Read-only input keys can also be carried unchanged across the
    // code assignment loop. Rebind at its actual entry before looking
    // for the producer.
    if let Some(id) = shape.scope(read)
        && let Loop::Tail(tail) = &shape.plan().iterations()[id as usize]
        && source.value == tail.carrier()
    {
        let lane = *source.fields.first()?;
        if !shape.invariant_lane(tail, lane.try_into().ok()?) {
            return None;
        }
        source = resolver.resolve(Place {
            value: tail.seed(),
            fields: source.fields.clone(),
            at: tail.initialize(),
        });
    }
    let &(id, tail) = resolver.tails.get(&source.value.get())?;
    let proof = tables.gathers.get(&id)?;
    (source.fields == [0]
        && proof.active == source.value
        && shape.definition_precedes(tail.exit(), source.at))
    .then_some(proof.symbols)
}

fn symbol(shape: &Shape<'_, '_>, tables: &Alphabets, value: Value, at: Site) -> Option<u64> {
    let mut pending = vec![(value, at)];
    let mut visited = BTreeSet::new();
    let mut maximum = 0;
    // The two conditions of a degenerate table select a single symbol
    // or its alternate. Check every incoming value independently.
    while let Some((value, at)) = pending.pop() {
        if !visited.insert((value.get(), at)) {
            return None;
        }
        if let Some(n) = shape.u64(value) {
            maximum = maximum.max(n);
            continue;
        }
        if let Some((_, _, arms)) = shape.conditional_copies(value, at) {
            pending.extend(arms);
            continue;
        }
        let [wide, mask] = binary(shape, value, Op::U64BitAnd, at)?;
        let &[key] = scalar(shape, wide, Op::U32ToU64, at)? else {
            return None;
        };
        if shape.u64(mask)? != 1023 {
            return None;
        }
        let at = shape.site(wide)?;
        let (_, _, read) = shape.guarded_u32(key, at).or_else(|| {
            let (_, _, [(loaded, used), (zero, _)]) = shape.conditional_copies(key, at)?;
            shape.is_zero_u32(zero).then_some(())?;
            shape.guarded_u32(loaded, used)
        })?;
        maximum = maximum.max(alphabet(shape, tables, read)?.checked_sub(1)?);
    }
    Some(maximum)
}

fn index(shape: &Shape<'_, '_>, tables: &Alphabets, selector: Value, at: Site) -> Option<u64> {
    let slot = add_left(shape, selector, 1, at)?;
    let (site, &[base, ordinal]) = shape.primitive(slot, Op::U64WrappingAdd)? else {
        return None;
    };
    if !shape.definition_precedes(site, at) {
        return None;
    }
    let offset = shape.u64(base).or_else(|| {
        let Loop::Tail(tail) = &shape.plan().iterations()[shape.scope(at)? as usize] else {
            return None;
        };
        let lane = shape.lane(tail.carrier(), base)?;
        if !shape.invariant_lane(tail, lane) || !shape.definition_precedes(shape.site(base)?, site)
        {
            return None;
        }
        shape.u64(
            *shape
                .pack(tail.seed(), tail.initialize())?
                .get(lane as usize)?,
        )
    })?;
    let maximum = symbol(shape, tables, ordinal, site)?;
    offset.checked_add(maximum)?.checked_add(1)
}

pub(super) fn bounds(shape: &Shape<'_, '_>, tables: &mut Alphabets) {
    if tables.gathers.is_empty() {
        return;
    }
    for (i, block) in shape.plan().blocks().iter().enumerate() {
        let Action::LibraryCall {
            template, operands, ..
        } = block.action()
        else {
            continue;
        };
        if !matches!(
            template.primitive(),
            Primitive::MatrixIndexedReplace | Primitive::MatrixScalarAccess
        ) {
            continue;
        }
        let at = i as Site;
        if let Some(&selector) = operands.last()
            && let Some(upper) = index(shape, tables, selector, at)
        {
            tables.selectors.insert(at, upper);
        }
    }
}
