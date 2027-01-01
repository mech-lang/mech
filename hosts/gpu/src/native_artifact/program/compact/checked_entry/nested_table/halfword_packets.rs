//! A nonzero low halfword publishes a real backward match. Bound
//! both kinds of search before using the packed length as progress.
//! The caller supplies a floor of at least three for the wide search.
use super::super::{Missing, huffman_tree::add_is, latest_write::Resolver, match_blocks};
use super::{
    Guard, Guards, Loop, Op, Place, Shape, Site, Tail, Transport, Value, binary, chain::Search,
    seek::Seek,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Packet {
    pub(in super::super) maximum_span: u64,
    pub(super) maximum: u64,
    pub(super) wide: u32,
    pub(super) narrow: u32,
    pub(super) floor: Value,
    pub(super) position: Value,
    pub(super) available: Value,
    wide_extension: u32,
    byte_extension: u32,
    improvement: Guard,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    seeks: &BTreeMap<u32, Seek>,
    searches: &BTreeMap<u32, Search>,
) -> BTreeMap<u32, Result<Packet, Missing>> {
    let shape = rows.shape;
    let verify = Check {
        shape,
        guards,
        rows,
        resolver: Resolver::new(shape),
    };
    searches
        .iter()
        .filter_map(|(&id, chain)| {
            let seek = seeks.get(&chain.parent)?;
            Some((chain.parent, verify.packet(seek, id, chain)))
        })
        .collect()
}

struct Check<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    rows: &'a Transport<'a, 'p>,
    guards: &'a Guards,
    resolver: Resolver<'a, 'p>,
}

impl<'a, 'p> Check<'a, 'p> {
    fn tail(&self, id: u32) -> Option<&'p Tail> {
        let Loop::Tail(body) = &self.shape.plan().iterations()[id as usize] else {
            return None;
        };
        Some(body)
    }

    fn packet(&self, seek: &Seek, wide: u32, chain: &Search) -> Result<Packet, Missing> {
        let shape = self.shape;
        let bad = (
            seek.scope.header,
            "packed match must use the same cursor and the current remaining span",
        );
        let body = self.tail(wide).ok_or(bad)?;
        let init = body.initialize();
        let seed = shape.pack(body.seed(), init).ok_or(bad)?;
        let available = seed[4];
        let position = seed[2];
        let [floor, bits] = binary(shape, seed[9], Op::U64ShlWrap, init).ok_or(bad)?;
        if position != seek.cursor
            || shape.u64(bits) != Some(16)
            || !seek.remaining(shape, available, init)
            || !seek.ending_proved(shape, wide)
            || seek.room < 4
        {
            return Err(bad);
        }
        let (wide_extension, improvement, maximum) = self.wide(body, wide, chain).ok_or((
            init,
            "a wider packet must use its own positive ordinal and a clipped match extension",
        ))?;
        let mut narrow = shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .filter_map(|(i, cycle)| {
                let Loop::Tail(inner) = cycle else {
                    return None;
                };
                if inner.parent() != Some(chain.parent) || i as u32 == wide {
                    return None;
                }
                let &[_, _, pos, _, room, _, _, _, _, distance] =
                    shape.pack(inner.seed(), inner.initialize())?
                else {
                    return None;
                };
                (pos == position && room == available && shape.u64(distance) == Some(0))
                    .then_some((i as u32, inner))
            });
        let (narrow_id, inner) = narrow.next().ok_or(bad)?;
        if narrow.next().is_some() {
            return Err(bad);
        }
        let byte_extension = self.narrow(narrow_id, inner, seek).ok_or((
            inner.initialize(),
            "a short remaining span must advance within its byte cap with a live predecessor",
        ))?;
        Ok(Packet {
            maximum_span: chain.maximum_span,
            maximum,
            wide,
            narrow: narrow_id,
            floor,
            position,
            available,
            wide_extension,
            byte_extension,
            improvement,
        })
    }

    // Both the next and final packet may retain the old value. Every
    // other leaf must be the same strictly improving packed candidate.
    fn update(&self, body: &Tail, old: Value, next: Value) -> Option<(Value, Site)> {
        let mut result = None;
        for (value, at) in [(next, body.latch()), (body.returned(), body.finish())] {
            let leaves = self.rows.sources_until(
                Place::value(value, at),
                |p| p.fields.is_empty() && p.value == old,
                |_| Some(()),
            )?;
            for leaf in leaves {
                if !leaf.fields.is_empty() {
                    return None;
                }
                if leaf.value == old {
                    continue;
                }
                let site = self.shape.site(leaf.value)?;
                if !self.shape.definition_precedes(site, leaf.at)
                    || result
                        .replace((leaf.value, site))
                        .is_some_and(|(v, _)| v != leaf.value)
                {
                    return None;
                }
            }
        }
        result
    }

    fn wide(&self, body: &Tail, id: u32, chain: &Search) -> Option<(u32, Guard, u64)> {
        let shape = self.shape;
        let latch = body.latch();
        let next = shape.pack(body.next(), latch)?;
        let (old, site) = shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .find_map(|(i, block)| {
                if block.iteration() != Some(id) {
                    return None;
                }
                let super::Action::Structural { output, .. } = block.action() else {
                    return None;
                };
                (shape.lane(body.carrier(), *output) == Some(9)).then_some((*output, i as Site))
            })?;
        let (value, write) = self.update(body, old, next[9])?;
        let (_, &[high, distance]) = shape.primitive(value, Op::U64BitOr)? else {
            return None;
        };
        let [width, by] = binary(shape, high, Op::U64ShlWrap, write)?;
        let [position, prior] = binary(shape, distance, Op::U64WrappingSub, write)?;
        let [ordinal, one] = binary(shape, prior, Op::U64WrappingSub, write)?;
        let [found, mask] = binary(shape, ordinal, Op::U64BitAnd, write)?;
        let improvement = self.guards.within(Some(id)).find(|g| {
            g.upper == width
                && g.strict
                && g.reaches(shape, write)
                && binary(shape, g.lower, Op::U64ShrWrap, g.comparison) == Some([old, by])
        })?;
        if !shape.definition_precedes(site, write)
            || shape.u64(by)? != 16
            || position != chain.position
            || found != chain.candidate
            || shape.u64(mask)? != 65535
            || shape.u64(one)? != 1
            || !self
                .guards
                .within(Some(id))
                .any(|g| g.strict && g.upper == found && g.reaches(shape, write))
        {
            return None;
        }
        let (test, exact, [(small, _), (large, used)]) = shape.conditional_copies(width, write)?;
        let [interim, eight] = binary(shape, exact, Op::U64Lt, test)?;
        if small != interim || shape.u64(eight)? != 8 {
            return None;
        }
        let &(extension, child) = self.resolver.tails.get(&large.get())?;
        let init = child.initialize();
        let &[_, at, previous, start, limit] = shape.pack(child.seed(), init)? else {
            return None;
        };
        let (available, cap, _) = shape.clipped_limit(limit, Some(id), init)?;
        if child.parent() != Some(id)
            || !shape.definition_precedes(child.exit(), used)
            || at != position
            || previous != prior
            || available != chain.reserve
            || !(12..(1 << 9)).contains(&cap)
        {
            return None;
        }
        // The best is below min(available,nice). Either eight prefix
        // bytes fit or the start is best+1 and bounded by twelve.
        let (edge, _, [(long, arm), (short, _)]) = shape.conditional_copies(start, init)?;
        if shape.u64(short)? != 8
            || !add_is(shape, long, improvement.lower, 1, arm)
            || !self.guards.within(Some(id)).any(|g| {
                g.branch == edge
                    && g.taken
                    && g.lower == improvement.lower
                    && shape.u64(g.upper).is_some_and(|n| n <= 11)
            })
        {
            return None;
        }
        match_blocks::extend_words(shape, &self.resolver, extension, child)?;
        Some((extension, improvement, cap))
    }

    fn narrow(&self, id: u32, body: &Tail, seek: &Seek) -> Option<u32> {
        let shape = self.shape;
        shape.tail_geometry(id, body)?;
        let latch = body.latch();
        let init = body.initialize();
        let seed = shape.pack(body.seed(), init)?;
        let &[_, _, position, _, room, _, cutoff, _, best, offset] =
            shape.pack(body.next(), latch)?
        else {
            return None;
        };
        seek.active(shape, self.guards, init)?;
        if ![2, 4, 6].into_iter().all(|i| shape.invariant_lane(body, i))
            || !matches!(super::fill::saturating_difference(shape, seed[6], init)?,
                (origin, span) if origin == seek.cursor && span < 1 << (u16::BITS - 1))
            || !self.guards.within(body.parent()).any(|g| {
                g.lower == seed[4]
                    && g.strict
                    && shape.u64(g.upper).is_some_and(|n| n <= 8)
                    && g.reaches(shape, init)
            })
        {
            return None;
        }
        let returned = shape.packed_source(body.returned(), body.finish());
        let [high, low] = binary(shape, returned, Op::U64BitOr, body.finish())?;
        let [length, by] = binary(shape, high, Op::U64ShlWrap, body.finish())?;
        if length != best || low != offset || shape.u64(by)? != 16 {
            return None;
        }
        let (gate, test, [(width, _), (old, _)]) = shape.conditional_copies(best, latch)?;
        let (_, [(distance, at), (previous, _)]) = shape.values_selected_by(offset, test, latch)?;
        if shape.lane(body.carrier(), old) != Some(8)
            || shape.lane(body.carrier(), previous) != Some(9)
            || binary(shape, test, Op::U64Gt, gate)? != [width, old]
        {
            return None;
        }
        let (edge, _, [(extended, site), (zero, _)]) = shape.conditional_copies(width, gate)?;
        let &(extension, child) = self.resolver.tails.get(&extended.get())?;
        let begin = child.initialize();
        let &[_, pos, prior, start, limit] = shape.pack(child.seed(), begin)? else {
            return None;
        };
        let [node, one] = binary(shape, prior, Op::U64WrappingSub, begin)?;
        if child.parent() != Some(id)
            || !shape.definition_precedes(child.exit(), site)
            || binary(shape, distance, Op::U64WrappingSub, at)? != [position, prior]
            || pos != position
            || limit != room
            || shape.u64(one)? != 1
            || shape.u64(start)? != 4
            || shape.u64(zero)? != 0
            || !shape.true_edge_precedes(edge, begin)
            || !self.guards.within(Some(id)).any(|g| {
                g.upper == node && g.lower == cutoff && g.strict && g.reaches(shape, begin)
            })
            || !self
                .guards
                .within(Some(id))
                .any(|g| g.lower == node && g.upper == position && g.reaches(shape, begin))
        {
            return None;
        }
        match_blocks::extend_byte(shape, extension, child)?;
        Some(extension)
    }
}
