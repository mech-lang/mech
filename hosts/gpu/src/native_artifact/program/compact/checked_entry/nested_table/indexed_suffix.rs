//! A suffix query needs the four bytes ending just beyond the best
//! match. The floor and every continued best are below the same
//! clipped maximum. The link row is shorter by three positions.
use super::super::fill::saturating_sub;
use super::*;

#[derive(Serialize)]
pub(in super::super) struct Ending {
    comparison: Site,
    entry: Guard,
    backedge: Guard,
    best: Value,
    cap: Value,
}

impl Check<'_, '_> {
    pub(super) fn endings(
        &self,
        proof: &mut Indexed,
        parent: u32,
        cursor: Value,
        length: Value,
        bytes: Expr,
        links: Expr,
    ) {
        let shape = self.shape;
        for (i, cycle) in shape.plan().iterations().iter().enumerate() {
            let Loop::Tail(body) = cycle else { continue };
            let id = i as u32;
            if body.parent() != Some(parent) {
                continue;
            }
            let Some(ending) = self.ending(proof, parent, id, body, cursor, length) else {
                continue;
            };
            let mut found = false;
            for (j, block) in shape.plan().blocks().iter().enumerate() {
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
                let &[_, selector] = operands.as_ref() else {
                    continue;
                };
                if template.primitive() != Primitive::MatrixScalarAccess {
                    continue;
                }
                let (kind, extent, max) = match shape.kind(*output) {
                    Some(Kind::U8) => (CompactPortKind::U8, bytes, 4),
                    Some(Kind::U16) => (CompactPortKind::U16Row, links, 1),
                    _ => continue,
                };
                let at = j as Site;
                let Some((base, offset, used)) = seek::address(shape, selector, at) else {
                    continue;
                };
                let Some([position, delta]) = binary(shape, base, Op::U64WrappingAdd, used) else {
                    continue;
                };
                if offset == 0
                    || offset > max
                    || shape.lane(body.carrier(), position) != Some(2)
                    || saturating_sub(shape, delta, 3, used) != Some(ending.best)
                {
                    continue;
                }
                proof.reads.insert(
                    at,
                    Access {
                        offset,
                        guard: ending.entry,
                        kind,
                        length: extent,
                    },
                );
                found = true;
            }
            if found {
                proof.endings.insert(id, ending);
            }
        }
    }

    fn ending(
        &self,
        proof: &Indexed,
        parent: u32,
        id: u32,
        body: &Tail,
        cursor: Value,
        length: Value,
    ) -> Option<Ending> {
        let shape = self.shape;
        let init = body.initialize();
        let latch = body.latch();
        let &[_, _, start, _, _, _, floor, _, maximum, nice] = shape.pack(body.seed(), init)?
        else {
            return None;
        };
        let &[_, _, _, _, _, _, next, _, _, limit] = shape.pack(body.next(), latch)? else {
            return None;
        };
        if start != cursor
            || shape.lane(body.carrier(), limit) != Some(9)
            || ![2, 8, 9].into_iter().all(|i| shape.invariant_lane(body, i))
        {
            return None;
        }
        shape.tail_geometry(id, body)?;
        let comparison = proof.reads.iter().find_map(|(&at, access)| {
            (access.kind == CompactPortKind::U8
                && access.offset == 4
                && shape.scope(at) == Some(parent)
                && shape.definition_precedes(at, init))
            .then_some(at)
        })?;
        let (cap, _, test) = shape.clipped_limit(maximum, Some(parent), init)?;
        if binary(shape, cap, Op::U64WrappingSub, test)? != [length, cursor]
            || shape.clipped_limit(nice, Some(parent), init)?.0 != maximum
        {
            return None;
        }
        let entry = self
            .guards
            .within(Some(parent))
            .find(|g| g.strict && g.lower == floor && g.upper == nice && g.reaches(shape, init))?;
        let backedge = self
            .guards
            .within(Some(id))
            .find(|g| g.strict && g.lower == next && g.upper == limit && g.reaches(shape, latch))?;
        let best = shape.plan().blocks().iter().find_map(|b| {
            let Action::Structural { output, .. } = b.action() else {
                return None;
            };
            (b.iteration() == Some(id) && shape.lane(body.carrier(), *output) == Some(6))
                .then_some(*output)
        })?;
        Some(Ending {
            comparison,
            entry,
            backedge,
            best,
            cap,
        })
    }
}
