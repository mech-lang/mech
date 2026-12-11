//! A lazy probe starts on the position returned by a bounded seek. A
//! nonzero next packet establishes that the previous edge had enough
//! bytes both to inspect the next position and to advance one byte.
use super::super::super::{header_runs::branches, match_blocks::project};
use super::*;

#[derive(Serialize)]
pub(super) struct Lookahead {
    pub(super) source: u32,
    cursor: Value,
    pub(super) remaining: Value,
    decision: Site,
    deferred: Guard,
}

pub(super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    id: u32,
    body: &Tail,
    seeks: &BTreeMap<u32, Seek>,
) -> Option<Seek> {
    let shape = rows.shape;
    let init = body.initialize();
    let latch = body.latch();
    let &[_, input, initial, _, _] = shape.pack(body.seed(), init)? else {
        return None;
    };
    let &[_, _, after, length, packet] = shape.pack(body.next(), latch)? else {
        return None;
    };
    let (record, field) = project(shape, initial)?;
    let (source, seek_body, seek) = seeks.iter().find_map(|(&i, s)| {
        let Loop::Tail(tail) = &shape.plan().iterations()[i as usize] else {
            return None;
        };
        (tail.result() == record && tail.parent() == body.parent()).then_some((i, tail, s))
    })?;
    shape.tail_geometry(id, body)?;
    let [cursor, one] = binary(shape, after, Op::U64WrappingAdd, latch)?;
    if shape.u64(one) != Some(1)
        || shape.lane(body.carrier(), cursor) != Some(2)
        || shape.lane(body.carrier(), length) != Some(3)
        || !shape.invariant_lane(body, 3)
        || shape.borrowed_row(input, init) != Some(seek.public)
        || shape
            .row_origin(length, latch, |v, _| v == seek.length)
            .is_none()
        || !shape.definition_precedes(seek_body.exit(), shape.site(initial)?)
        || !shape.definition_precedes(shape.site(initial)?, init)
    {
        return None;
    }
    // The found alternative is inside the seek. On an exhausted
    // seek the returned position is the independently bounded stop.
    let leaves = rows.sources_until(
        Place::field(seek_body.returned(), field, seek_body.finish()),
        |p| p.fields.is_empty() && shape.lane(seek_body.carrier(), p.value).is_some(),
        |p| (shape.scope(p.at) == Some(source)).then_some(()),
    )?;
    for leaf in leaves {
        if !leaf.fields.is_empty() {
            return None;
        }
        if leaf.value == seek.cursor {
            seek.active(shape, guards, leaf.at)?;
        } else {
            bounded(rows, Place::value(leaf.value, leaf.at), seek.length)?;
        }
    }
    let (decision, gate) = branches(shape, id).find_map(|(site, condition)| {
        shape.true_edge_precedes(site, latch).then_some(())?;
        let (test, live, [_, (fallback, _)]) = shape.conditional_copies(condition, site)?;
        if shape.boolean(fallback) != Some(false) {
            return None;
        }
        let [masked, zero] = binary(shape, live, Op::U64Ne, test)?;
        let [value, mask] = binary(shape, masked, Op::U64BitAnd, test)?;
        if shape.u64(zero) != Some(0) || value != packet || shape.u64(mask) != Some(65535) {
            return None;
        }
        let (branch, _, [_, (absent, _)]) = shape.conditional_copies(value, shape.site(masked)?)?;
        (shape.u64(absent) == Some(0)).then_some((site, branch))
    })?;
    let deferred = guards.within(Some(id)).find(|guard| {
        guard.branch == gate
            && guard.taken
            && guard.minimum(shape, guard.upper).is_some_and(|w| w > 1)
            && binary(shape, guard.upper, Op::U64WrappingSub, guard.comparison)
                == Some([length, cursor])
    })?;
    let room = deferred.minimum(shape, deferred.upper)?.checked_sub(1)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == seek.public)?;
    let scope = WriterScope {
        source: id,
        header: body.header(),
        latch,
        parent: body.parent(),
        active: dag.row_length(port, CompactPortKind::U8)?,
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    };
    let mut proof = Seek {
        public: seek.public,
        length: seek.length,
        limit: length,
        cursor: after,
        room,
        guard: deferred,
        scope,
        reads: BTreeMap::new(),
        lookahead: Some(Lookahead {
            source,
            cursor,
            remaining: deferred.upper,
            deferred,
            decision,
        }),
    };
    proof.collect_reads(shape, guards);
    Some(proof)
}

impl Lookahead {
    pub(super) fn deferred_byte(
        &self,
        shape: &Shape<'_, '_>,
        body: &Tail,
        selector: Value,
        at: Site,
    ) -> Option<Access> {
        // A tally on the way to the latch must itself be on the
        // successful deferral edge. A latch dominator alone is not enough.
        if !add_is(shape, selector, self.cursor, 1, at) {
            return None;
        }
        if !shape.true_edge_precedes(self.decision, body.latch())
            || !shape.true_edge_precedes(self.decision, at)
        {
            return None;
        }
        Some(Access {
            offset: 1,
            bound: self.deferred,
            linked: None,
            ending: None,
        })
    }
}
