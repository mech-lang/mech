//! The low half accumulates (match length - 1). A phase begins with
//! zero there and consumes at most the bounded input, so no carry can
//! enter the high half. Each whole match increments that half once.
use super::super::{Primitive, operands_for};
use super::*;

impl Check<'_, '_> {
    pub(super) fn tally(
        &self,
        seeks: &BTreeMap<u32, Seek>,
        proof: &Phase,
        include: &mut impl FnMut(u32, &Tail, Expr, Expr),
        n: Expr,
        visits: Expr,
    ) -> Option<()> {
        let shape = self.shape;
        let seek = self.tail(proof.seek)?;
        let (value, used) = shape.identity_before(seek.returned(), seek.finish(), None);
        let test = shape.branch(seeks.get(&proof.seek)?.guard.branch)?.0;
        let (gate, [_, (empty, at)]) = shape.values_selected_by(value, test, used)?;
        let &[tallied, limit, _] = shape.pack(empty, at)? else {
            return None;
        };
        let (id, body) = seeks.iter().find_map(|(&id, s)| {
            let tail = self.tail(id)?;
            (s.scope.parent == Some(proof.seek) && tail.result() == tallied).then_some((id, tail))
        })?;
        let &[_, _, start, end] = shape.pack(body.seed(), body.initialize())? else {
            return None;
        };
        if !shape.branch_edge_precedes(gate, false, body.initialize())
            || !shape.definition_precedes(body.exit(), at)
            || start != seeks.get(&proof.seek)?.cursor
            || end != limit
            || shape.lane(body.carrier(), seeks.get(&id)?.cursor) != Some(2)
            || shape.lane(body.carrier(), seeks.get(&id)?.limit) != Some(3)
        {
            return None;
        }
        include(id, body, n, visits);
        Some(())
    }

    pub(super) fn slots(
        &self,
        outer: &Tail,
        body: &Tail,
        phase: &Tail,
        proof: &Phase,
        extent: Expr,
    ) -> Option<TokenSlots> {
        let shape = self.shape;
        let init = phase.initialize();
        let latch = phase.latch();
        let &[_, _, prefix, packed, _, _, _, _, _] = shape.pack(phase.seed(), init)? else {
            return None;
        };
        let [used, bits] = binary(shape, packed, Op::U64ShlWrap, init)?;
        let block = shape.pack(body.seed(), body.initialize())?;
        let next = shape.pack(body.next(), body.latch())?;
        let carry = shape.pack(outer.next(), outer.latch())?;
        let &[count, _, tokens, _] = shape.pack(body.returned(), body.finish())? else {
            return None;
        };
        let [counts, shift] = binary(shape, count, Op::U64ShrWrap, body.finish())?;
        if shape.u64(bits)? != 32
            || shape.u64(shift)? != 32
            || shape.u64(*block.get(3)?)? != 0
            || shape.lane(body.carrier(), used) != Some(3)
            || shape.lane(body.carrier(), prefix) != Some(2)
            || shape.lane(outer.carrier(), *block.get(2)?) != Some(5)
            || project(shape, *carry.get(5)?) != Some((body.result(), 2))
            || count != *next.get(3)?
            || project(shape, counts) != Some((phase.result(), 0))
            || project(shape, tokens) != Some((phase.result(), 2))
            || project(shape, *next.get(2)?) != Some((phase.result(), 2))
        {
            return None;
        }
        let &[_, _, again, after, _, _, _, _, _] = shape.pack(phase.next(), latch)? else {
            return None;
        };
        if project(shape, again) != Some((proof.result, 2))
            || project(shape, after) != Some((proof.result, 0))
        {
            return None;
        }
        let (_, _, [(matched, yes), (empty, no)]) =
            shape.conditional_copies(proof.result, shape.site(again)?)?;
        let &[same, _, row, _] = shape.pack(empty, no)? else {
            return None;
        };
        let &[total, _, _, advance] = shape.pack(matched, yes)? else {
            return None;
        };
        let [base, addition] = binary(shape, total, Op::U64WrappingAdd, yes)?;
        let [length, unit] = binary(shape, addition, Op::U64WrappingAdd, yes)?;
        let [_, width] = binary(shape, advance, Op::U64WrappingAdd, yes)?;
        if length != width
            || shape.u64(unit)? != u64::from(u32::MAX)
            || base != same
            || shape.lane(phase.carrier(), base) != Some(3)
            || shape.lane(phase.carrier(), row) != Some(2)
        {
            return None;
        }
        let (site, [source, token, selector]) =
            operands_for(shape, proof.recorded, Primitive::MatrixIndexedReplace, yes)?;
        let [prior, one] = binary(shape, selector, Op::U64WrappingAdd, site)?;
        if source != row
            || shape.u64(one)? != 1
            || binary(shape, prior, Op::U64ShrWrap, site)? != [base, shift]
        {
            return None;
        }
        let [word, cache] = binary(shape, token, Op::U64BitOr, site)?;
        let [high, low] = binary(shape, word, Op::U64BitOr, site)?;
        let [distance, confirmed] = binary(shape, low, Op::U64BitOr, site)?;
        let [position, by] = binary(shape, high, Op::U64ShlWrap, site)?;
        let [gap, nine] = binary(shape, distance, Op::U64ShlWrap, site)?;
        let [packet, mask] = binary(shape, gap, Op::U64BitAnd, site)?;
        let lazy = self.tail(proof.lazy)?;
        if project(shape, position) != Some((lazy.result(), 1))
            || project(shape, packet) != Some((lazy.result(), 2))
            || shape.u64(by)? != 24
            || shape.u64(nine)? != 9
            || shape.u64(mask)? != 65535
            || confirmed != length
        {
            return None;
        }
        for value in binary(shape, cache, Op::U64BitOr, site)? {
            let [_, bits] = binary(shape, value, Op::U64ShlWrap, site)?;
            if !(40..64).contains(&shape.u64(bits)?) {
                return None;
            }
        }
        Some(TokenSlots {
            site,
            extent,
            token,
            position,
            length,
            count,
        })
    }
}
