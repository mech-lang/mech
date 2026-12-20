//! The low word counts observations. Literal steps add their exact
//! width and a whole match adds one. The preceding block proof caps
//! all consumed spans below 2^32, so only a match changes the high word.
use super::super::super::huffman_tree::add_is;
use super::*;

impl Check<'_, '_> {
    pub(super) fn count(
        &self,
        dag: &mut WorkDag,
        m: &Matches,
        outer: &Tail,
        body: &Tail,
        phase: &Tail,
        n: Expr,
    ) -> Option<(TokenSlots, u64)> {
        let shape = self.shape;
        let lazy = self.tail(m.lazy)?;
        let seek = self.tail(m.seek)?;
        let seed = shape.pack(body.seed(), body.initialize())?;
        let next = shape.pack(body.next(), body.latch())?;
        let returned = shape.pack(body.returned(), body.finish())?;
        let entry = shape.pack(phase.seed(), phase.initialize())?;
        let progress = shape.pack(phase.next(), phase.latch())?;
        let initial = shape.pack(lazy.seed(), lazy.initialize())?;
        let carried = shape.pack(lazy.next(), lazy.latch())?;
        let output = shape.pack(lazy.returned(), lazy.finish())?;
        let root = shape.pack(outer.next(), outer.latch())?;
        // Every lane below is bound to a complete seed or returned frame.
        if [
            seed.len(),
            next.len(),
            returned.len(),
            entry.len(),
            progress.len(),
            initial.len(),
            carried.len(),
            output.len(),
            root.len(),
        ] != [14, 14, 6, 10, 10, 10, 10, 6, 10]
        {
            return None;
        }
        if shape.u64(seed[3])? != 0
            || shape.u64(seed[6])? != 0
            || shape.lane(outer.carrier(), seed[2]) != Some(5)
            || project(shape, root[5]) != Some((body.result(), 3))
            || shape.lane(body.carrier(), entry[2]) != Some(2)
            || project(shape, next[2]) != Some((phase.result(), 3))
            || project(shape, returned[3]) != Some((phase.result(), 3))
            || project(shape, progress[2]) != Some((m.result, 3))
            || project(shape, progress[3]) != Some((m.result, 0))
        {
            return None;
        }
        let [high, observations] = binary(shape, entry[3], Op::U64BitOr, phase.initialize())?;
        let [used, shift] = binary(shape, high, Op::U64ShlWrap, phase.initialize())?;
        let [total, by] = binary(shape, next[3], Op::U64ShrWrap, body.latch())?;
        let [low, mask] = binary(shape, next[6], Op::U64BitAnd, body.latch())?;
        if shape.lane(body.carrier(), used) != Some(3)
            || shape.lane(body.carrier(), observations) != Some(6)
            || shape.u64(shift)? != 32
            || shape.u64(by)? != 32
            || shape.u64(mask)? != u64::from(u32::MAX)
            || [total, low]
                .into_iter()
                .any(|v| project(shape, v) != Some((phase.result(), 0)))
        {
            return None;
        }
        let [count, literals] = binary(shape, initial[3], Op::U64WrappingAdd, lazy.initialize())?;
        let [found, before] = binary(shape, literals, Op::U64Sub, lazy.initialize())?;
        let (_, _, [_, (empty, at)]) =
            shape.conditional_copies(m.result, shape.site(progress[5])?)?;
        let &[same, _, _, tokens, _, _] = shape.pack(empty, at)? else {
            return None;
        };
        if shape.lane(phase.carrier(), count) != Some(3)
            || before != m.cursor
            || project(shape, found) != Some((seek.result(), 2))
            || same != initial[3]
            || tokens != initial[2]
            || shape.lane(phase.carrier(), tokens) != Some(2)
            || !shape.invariant_lane(lazy, 2)
            || !shape.invariant_lane(lazy, 6)
            || shape.lane(phase.carrier(), initial[6]) != Some(6)
            || !shape.invariant_lane(phase, 6)
        {
            return None;
        }
        let (gate, live) = branches(shape, shape.scope(phase.header())?).find(|(site, _)| {
            shape.true_edge_precedes(*site, phase.latch())
                && shape.branch_edge_precedes(*site, false, phase.finish())
        })?;
        let [inside, space] = binary(shape, live, Op::BoolAnd, gate)?;
        let [at, end] = binary(shape, inside, Op::U64Lt, gate)?;
        let [new, ceiling] = binary(shape, space, Op::U64Lt, gate)?;
        let maximum = shape.u64(ceiling)?;
        let capacity = maximum >> 32;
        if maximum != capacity << 32
            || capacity == 0
            || end != m.limit
            || project(shape, at) != Some((m.result, 5))
            || project(shape, new) != Some((m.result, 0))
        {
            return None;
        }
        let (updated, [row, token, selector]) = operands_for(
            shape,
            output[3],
            Primitive::MatrixIndexedReplace,
            lazy.finish(),
        )?;
        let [old, unit] = binary(shape, output[0], Op::U64WrappingAdd, updated)?;
        let [incremented, bits] = binary(shape, selector, Op::U64ShrWrap, updated)?;
        if shape.u64(unit)? != (1 << 32) + 1
            || incremented != output[0]
            || shape.u64(bits)? != 32
            || shape.lane(lazy.carrier(), old) != Some(3)
            || !add_is(shape, carried[3], old, 1, lazy.latch())
            || shape.lane(lazy.carrier(), row) != Some(2)
        {
            return None;
        }
        let [fields, slot] = binary(shape, token, Op::U64BitOr, updated)?;
        let [high, low] = binary(shape, fields, Op::U64BitOr, updated)?;
        let [rank, width] = binary(shape, high, Op::U64ShlWrap, updated)?;
        let [position, begin] = binary(shape, rank, Op::U64Sub, updated)?;
        let [offset, length] = binary(shape, low, Op::U64BitOr, updated)?;
        let [distance, by] = binary(shape, offset, Op::U64ShlWrap, updated)?;
        let [_, cache] = binary(shape, slot, Op::U64ShlWrap, updated)?;
        let lower = crate::native_artifact::compact_runtime::RelativeFields::new(
            shape.u64(by)?, shape.u64(width)?,
        )?;
        let cache_shift = shape.u64(cache)?;
        if [position, length, distance] != [m.position, m.length, m.distance]
            || shape.lane(lazy.carrier(), begin) != Some(6)
            || m.maximum > lower.length_mask()
            || cache_shift <= lower.shifts()[1] || cache_shift >= u64::from(u64::BITS)
        {
            return None;
        }
        // One slot per three input bytes suffices for four-byte matches.
        // The size of the actual initialized row is checked at the write.
        let upper = dag.with_constant(WorkOp::FloorDivide, n, 3)?;
        let cap = dag.constant(capacity);
        let extent = dag.binary(WorkOp::Minimum, upper, cap)?;
        Some((
            TokenSlots {
                lower,
                cache_shift,
                site: updated,
                extent,
                token,
                position,
                length,
                count: next[3],
            },
            capacity,
        ))
    }
}
