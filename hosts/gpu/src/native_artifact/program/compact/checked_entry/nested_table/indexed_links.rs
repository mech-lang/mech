//! At a live cursor p the first distance is at most p. For the
//! next link, q = p - d is a valid slot. If its link is admitted,
//! d + link[q] <= d + q = p. A rejected link cannot wrap the sum
//! back into the admitted half of a word.
use super::super::super::Scalar;
use super::super::{attempts::Countdown, index::distances::Distances};
use super::*;

#[derive(Serialize)]
pub(in super::super) struct Chain {
    pub(in super::super) position: Value,
    pub(in super::super) selected: Value,
    pub(in super::super) found: Value,
    index: u32,
    first: Site,
    entry: Guard,
    reads: Vec<Site>,
}

pub(in super::super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    attempts: &BTreeMap<u32, Countdown>,
    distances: &BTreeMap<u32, Distances>,
    scans: &mut BTreeMap<u32, Result<Indexed, Missing>>,
) {
    let check = Check {
        shape: rows.shape,
        rows,
        guards,
    };
    for proof in scans.values_mut().filter_map(|p| p.as_mut().ok()) {
        for &id in proof.endings.keys() {
            let Some(attempt) = attempts.get(&id) else {
                continue;
            };
            let Some(chain) = distances
                .iter()
                .find_map(|(&index, entry)| check.chain(proof, id, attempt, index, entry))
            else {
                continue;
            };
            let access = proof.reads[&chain.first];
            for &at in &chain.reads {
                proof.reads.insert(
                    at,
                    Access {
                        offset: 1,
                        guard: chain.entry,
                        ..access
                    },
                );
            }
            proof.chains.insert(id, chain);
        }
    }
}

impl Check<'_, '_> {
    fn chain(
        &self,
        proof: &Indexed,
        id: u32,
        attempt: &Countdown,
        index: u32,
        entry: &Distances,
    ) -> Option<Chain> {
        let shape = self.shape;
        let Loop::Tail(body) = &shape.plan().iterations()[id as usize] else {
            return None;
        };
        let Loop::Tail(epoch) = &shape.plan().iterations()[index as usize] else {
            return None;
        };
        let init = body.initialize();
        let latch = body.latch();
        let &[links, _, cursor, _, initial, _, _, _, _, _] = shape.pack(body.seed(), init)? else {
            return None;
        };
        let &[table, _, position, _, next, _, _, _, _, _] = shape.pack(body.next(), latch)? else {
            return None;
        };
        if !shape.invariant_lane(body, 0)
            || shape.lane(body.carrier(), table) != Some(0)
            || shape.lane(body.carrier(), position) != Some(2)
            || shape.lane(body.carrier(), attempt.rank) != Some(5)
        {
            return None;
        }
        for source in self.rows.sources_until(
            Place::value(links, init),
            |p| p.value == entry.result,
            |_| Some(()),
        )? {
            if !source.fields.is_empty()
                || source.value != epoch.result()
                || !self.rows.available(epoch.exit(), source.at)
            {
                return None;
            }
        }
        let bound = self.guards.within(body.parent()).find(|g| {
            g.lower == initial
                && g.strict
                && shape.u64(g.upper) == Some(entry.window)
                && g.reaches(shape, init)
        })?;
        let (_, _, [(word, at), (absent, _)]) = shape.conditional_copies(initial, init)?;
        if shape.u64(absent)? < entry.window {
            return None;
        }
        let (first, row, slot) = self.link(word, at)?;
        let access = proof.reads.get(&first)?;
        if row != links
            || !add_is(shape, slot, cursor, 1, first)
            || access.kind != CompactPortKind::U16Row
            || access.offset != 1
        {
            return None;
        }
        // The remaining count was already traced through every child
        // and every terminal packet by the countdown certificate.
        let [found, bits] = binary(
            shape,
            attempt.guard.upper,
            Op::U64ShrWrap,
            attempt.guard.comparison,
        )?;
        if shape.u64(bits)? != 16 || attempt.nested.is_empty() {
            return None;
        }
        let (chosen, read, selected) = self.follow(entry.window, next, position, table, latch)?;
        if chosen != selected
            || binary(shape, selected, Op::U64BitAnd, read)
                .is_none_or(|[packet, mask]| packet != found || shape.u64(mask) != Some(65535))
        {
            return None;
        }
        let mut reads = vec![read];

        for (&child, walk) in &attempt.nested {
            let Loop::Tail(inner) = &shape.plan().iterations()[child as usize] else {
                return None;
            };
            let seed = shape.pack(inner.seed(), inner.initialize())?;
            let carried = shape.pack(inner.next(), inner.latch())?;
            let d = seed.len().checked_sub(2)?;
            if !matches!(d, 4 | 6)
                || seed.len() != carried.len()
                || seed[0] != table
                || seed[2] != position
                || shape.lane(body.carrier(), seed[d]) != Some(4)
                || walk.transitions != 0
                || [0, 2].into_iter().any(|k| !shape.invariant_lane(inner, k))
            {
                return None;
            }
            let (gap, load, prior) = self.follow(
                entry.window,
                carried[d],
                carried[2],
                carried[0],
                inner.latch(),
            )?;
            if gap != prior || shape.lane(inner.carrier(), gap) != Some(d as u32) {
                return None;
            }
            for &site in &walk.returns {
                let Action::Scalar(Scalar::Primitive {
                    op: Op::U64BitOr,
                    operands,
                    ..
                }) = shape.action(site)
                else {
                    return None;
                };
                if operands.get(1) != Some(&gap) {
                    return None;
                }
            }

            reads.push(load);
        }
        Some(Chain {
            index,
            position,
            selected,
            found,
            first,
            entry: bound,
            reads,
        })
    }

    fn link(&self, value: Value, at: Site) -> Option<(Site, Value, Value)> {
        let shape = self.shape;
        let &[load] = scalar(shape, value, Op::U16ToU64, at)? else {
            return None;
        };
        let (read, [row, slot]) = operands_for(
            shape,
            load,
            Primitive::MatrixScalarAccess,
            shape.site(value)?,
        )?;
        Some((read, row, slot))
    }

    fn follow(
        &self,
        window: u64,
        output: Value,
        position: Value,
        table: Value,
        used: Site,
    ) -> Option<(Value, Site, Value)> {
        let shape = self.shape;
        let leaves = self.rows.sources_until(
            Place::value(output, used),
            |p| {
                shape
                    .conditional_copies(p.value, p.at)
                    .is_some_and(|(edge, test, _)| binary(shape, test, Op::U64Lt, edge).is_some())
            },
            |_| Some(()),
        )?;
        let mut result = None;
        for place in leaves {
            if !place.fields.is_empty() {
                return None;
            }
            if shape.u64(place.value) == Some(0) {
                continue;
            }
            let (gate, test, [(sum, _), (zero, _)]) =
                shape.conditional_copies(place.value, place.at)?;
            let [value, limit] = binary(shape, test, Op::U64Lt, gate)?;
            if shape.u64(zero)? != 0 || value != sum || shape.u64(limit)? != window {
                return None;
            }
            let [step, distance] = binary(shape, sum, Op::U64WrappingAdd, gate)?;
            let (read, row, slot) = self.link(step, gate)?;
            let [prior, one] = binary(shape, slot, Op::U64WrappingAdd, read)?;
            let [current, gap] = binary(shape, prior, Op::U64WrappingSub, read)?;
            if row != table
                || current != position
                || shape.u64(one)? != 1
                || result.replace((distance, read, gap)).is_some()
            {
                return None;
            }
        }
        result
    }
}
