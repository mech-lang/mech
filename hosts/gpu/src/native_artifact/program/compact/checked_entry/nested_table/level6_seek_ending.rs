//! In a search for a longer match, the last four-byte comparison
//! ends one byte beyond the current best. Both the seed and backedge
//! must put the unpacked best strictly below the available span.
use super::*;

#[derive(Clone, Copy, Serialize)]
pub(super) struct Ending {
    entry: Guard,
    backedge: Guard,
    best: Value,
    displacement: Value,
}

impl Seek {
    pub(super) fn ending(
        &self,
        shape: &Shape<'_, '_>,
        guards: &Guards,
        body: &Tail,
        selector: Value,
        at: Site,
    ) -> Option<Access> {
        let init = body.initialize();
        let latch = body.latch();
        let scope = shape.scope(at)?;
        shape.tail_geometry(scope, body)?;
        let seed = shape.pack(body.seed(), init)?;
        let next = shape.pack(body.next(), latch)?;
        let &[_, _, position, _, _, nice, _, _, _, packet] = next else {
            return None;
        };
        let &[_, _, start, _, available, ceiling, _, _, _, initial] = seed else {
            return None;
        };
        if start != self.cursor
            || shape.lane(body.carrier(), position) != Some(2)
            || shape.lane(body.carrier(), nice) != Some(5)
            || !shape.invariant_lane(body, 2)
            || !shape.invariant_lane(body, 5)
        {
            return None;
        }
        self.active(shape, guards, init)?;
        let bound = guards.within(body.parent()).find(|g| {
            g.upper == available
                && g.minimum(shape, available).is_some_and(|w| w >= 4)
                && self.remaining(shape, available, g.comparison)
                && g.reaches(shape, init)
        })?;
        if shape.clipped_limit(ceiling, body.parent(), init)?.0 != available {
            return None;
        }
        let [floor, bits] = binary(shape, initial, Op::U64ShlWrap, init)?;
        let shift = shape.u64(bits)?;
        if shift >= 64 {
            return None;
        }
        let entry = guards.within(body.parent()).find(|g| {
            g.strict && g.lower == floor && g.upper == ceiling && g.reaches(shape, init)
        })?;
        let backedge = guards.within(Some(scope)).find(|g| {
            g.strict
                && g.upper == nice
                && g.reaches(shape, latch)
                && binary(shape, g.lower, Op::U64ShrWrap, g.comparison) == Some([packet, bits])
        })?;
        let (base, offset, used) = address(shape, selector, at)?;
        let [cursor, delta] = binary(shape, base, Op::U64WrappingAdd, used)?;
        if cursor != position || offset == 0 || offset > 4 {
            return None;
        }
        let edge = shape.site(base)?;
        let (check, test, [(zero, _), (difference, site)]) =
            shape.conditional_copies(delta, edge)?;
        let [best, width] = binary(shape, test, Op::U64Lt, check)?;
        let [record, by] = binary(shape, best, Op::U64ShrWrap, check)?;
        if shape.u64(zero)? != 0
            || shape.u64(width)? != 3
            || shape.u64(by)? != shift
            || shape.lane(body.carrier(), record) != Some(9)
            || binary(shape, difference, Op::U64Sub, site) != Some([best, width])
        {
            return None;
        }
        Some(Access {
            offset,
            bound,
            linked: None,
            ending: Some(Ending {
                entry,
                backedge,
                best,
                displacement: delta,
            }),
        })
    }
}
