//! A bounded search can return its unspent attempts in the high
//! bits of a candidate. Each recursive step must decrease that count,
//! including when an inner traversal skips several rejected nodes.
use super::super::{latest_write::Resolver, writer_scope_coverage::Coverage};
use super::{Guard, Guards, Loop, Op, Place, Site, Tail, Transport, Value, binary};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[path = "tagged_attempts.rs"]
pub(super) mod tagged;

#[derive(Serialize)]
pub(in super::super) struct Countdown {
    pub(in super::super) initial: u64,
    pub(super) rank: Value,
    pub(super) guard: Guard,
    pub(super) decrement: Site,
    pub(in super::super) nested: BTreeMap<u32, Walk>,
}

#[derive(Serialize)]
pub(in super::super) struct Walk {
    rank: Value,
    decrement: Site,
    guard: Guard,
    pub(super) returns: Vec<Site>,
    // Zero denotes an untagged Tail with an immediate terminal exit.
    pub(in super::super) transitions: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) middle: Option<Guard>,
}

struct Search<'a, 'p> {
    rows: &'a Transport<'a, 'p>,
    guards: &'a Guards,
    resolver: Resolver<'a, 'p>,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    scopes: &Coverage,
) -> BTreeMap<u32, Countdown> {
    let shape = rows.shape;
    let search = Search {
        rows,
        guards,
        resolver: Resolver::new(shape),
    };
    scopes
        .uncovered(shape)
        .into_iter()
        .filter_map(|(id, _)| {
            let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            let proof = search.outer(id, tail)?;
            Some((id, proof))
        })
        .collect()
}

impl Search<'_, '_> {
    fn decrement(&self, id: u32, tail: &Tail, value: Value) -> Option<(Value, Site, Guard)> {
        let shape = self.rows.shape;
        let [before, one] = binary(shape, value, Op::U64WrappingSub, tail.latch())
            .or_else(|| binary(shape, value, Op::U64Sub, tail.latch()))?;
        if shape.u64(one) != Some(1) {
            return None;
        }
        let at = shape.site(value)?;
        let gate = self
            .guards
            .within(Some(id))
            .find(|g| {
                g.minimum(shape, before).is_some_and(|m| m >= 2)
                    && g.reaches(shape, at)
                    && g.reaches(shape, tail.latch())
            })
            .or_else(|| self.forwarded(id, tail, before, at))?;
        Some((before, at, gate))
    }

    fn outer(&self, id: u32, tail: &Tail) -> Option<Countdown> {
        let shape = self.rows.shape;
        shape.tail_geometry(id, tail)?;
        let seed = shape.pack(tail.seed(), tail.initialize())?;
        let next = shape.pack(tail.next(), tail.latch())?;
        next.iter().enumerate().find_map(|(lane, &value)| {
            let initial = shape.u64(*seed.get(lane)?)?;
            let (before, decrement, guard) = self.decrement(id, tail, value)?;
            if initial == 0 {
                return None;
            }
            let mut nested = BTreeMap::new();
            let rank = if shape.lane(tail.carrier(), before) == Some(lane as u32) {
                before
            } else {
                let (shifted, masked) =
                    if let Some([word, mask]) = binary(shape, before, Op::U64BitAnd, decrement) {
                        if shape.u64(mask) != Some(255) || initial > 255 {
                            return None;
                        }
                        (word, true)
                    } else {
                        (before, false)
                    };
                let [found, shift] = binary(shape, shifted, Op::U64ShrWrap, decrement)?;
                if shape.u64(shift) != Some(16) || initial > u64::MAX >> 16 {
                    return None;
                }
                let mut rank = None;
                for leaf in self.alternatives(Place::value(found, shape.site(shifted)?))? {
                    if shape.u64(leaf.value) == Some(0) {
                        continue;
                    }
                    let &(child, body) = self.resolver.tails.get(&leaf.value.get())?;
                    if body.parent() != Some(id) || !shape.definition_precedes(body.exit(), leaf.at)
                    {
                        return None;
                    }
                    let (counter, walk) = self.inner(child, body, masked).or_else(|| {
                        if masked {
                            return None;
                        }
                        self.tagged(child, body)
                    })?;
                    if shape.lane(tail.carrier(), counter) != Some(lane as u32)
                        || rank.replace(counter).is_some_and(|known| known != counter)
                        || nested.insert(child, walk).is_some()
                    {
                        return None;
                    }
                }
                rank?
            };
            Some(Countdown {
                initial,
                rank,
                guard,
                decrement,
                nested,
            })
        })
    }

    fn inner(&self, id: u32, body: &Tail, masked: bool) -> Option<(Value, Walk)> {
        let shape = self.rows.shape;
        shape.tail_geometry(id, body)?;
        let init = body.initialize();
        let seed = shape.pack(body.seed(), init)?;
        let next = shape.pack(body.next(), body.latch())?;
        let (lane, (rank, decrement, guard)) = next.iter().enumerate().find_map(|(i, &v)| {
            let step = self.decrement(id, body, v)?;
            (shape.lane(body.carrier(), step.0) == Some(i as u32)).then_some((i, step))
        })?;
        let mut returns = Vec::new();
        for result in self.alternatives(Place::value(body.returned(), body.finish()))? {
            if shape.u64(result.value) == Some(0) {
                continue;
            }
            let [first, low] = binary(shape, result.value, Op::U64BitOr, result.at)?;
            let [_, shift] = binary(shape, first, Op::U64ShlWrap, result.at)?;
            let (packed, used) = match shape.u64(shift)? {
                24 if masked => (low, shape.site(result.value)?),
                16 => (result.value, result.at),
                _ => return None,
            };
            let [counter, ordinal] = binary(shape, packed, Op::U64BitOr, used)?;
            let [remaining, shift] = binary(shape, counter, Op::U64ShlWrap, used)?;
            // The node cannot contribute bits to the attempt field.
            if remaining != rank
                || shape.u64(shift) != Some(16)
                || self
                    .guards
                    .ceiling(self.rows, ordinal, shape.site(packed)?)?
                    > u64::from(u16::MAX)
            {
                return None;
            }
            returns.push(shape.site(packed)?);
        }
        if returns.is_empty() {
            return None;
        }
        Some((
            *seed.get(lane)?,
            Walk {
                rank,
                decrement,
                guard,
                returns,
                transitions: 0,
                middle: None,
            },
        ))
    }

    fn alternatives(&self, value: Place) -> Option<Vec<Place>> {
        let mut leaves = Vec::new();
        let mut seen = BTreeSet::new();
        let mut pending = vec![value];
        while let Some(value) = pending.pop() {
            let place = self.resolver.resolve(value);
            if !place.fields.is_empty() || !seen.insert((place.value.get(), place.at)) {
                return None;
            }
            if let Some(arms) = self.resolver.copies(&place) {
                pending.extend(arms);
            } else {
                leaves.push(place);
            }
        }
        Some(leaves)
    }
}
