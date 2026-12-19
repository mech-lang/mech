//! A live predecessor never exceeds the position being compared.
//! The first gap comes from that position's ring slot. Each following
//! gap adds the link at position-gap. A rejected sum can survive in a
//! suffix state only until the next Read guard, before reaching Choose.
use super::super::super::super::{
    latest_write::Resolver, scanned_cursor::induction::resources::path_matches::payload_field,
};
use super::super::super::{
    Scalar,
    attempts::{Countdown, Walk, tagged::packed},
};
use super::*;

#[derive(Serialize)]
pub(in super::super::super::super) struct Chain {
    initial: Site,
    successor: Site,
    transitions: Vec<Site>,
    pub(in super::super::super::super) reads: BTreeMap<Site, Access>,
}

pub(in super::super::super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    histories: &BTreeMap<u32, Result<History, Missing>>,
    probes: &BTreeMap<u32, Result<Probe, Missing>>,
    attempts: &BTreeMap<u32, Countdown>,
) -> BTreeMap<u32, Result<Chain, Missing>> {
    let shape = rows.shape;
    let check = Check {
        shape,
        rows,
        guards,
    };
    let resolver = Resolver::new(shape);
    histories
        .values()
        .filter_map(|h| h.as_ref().ok())
        .flat_map(|h| h.links.iter().map(move |(&id, &v)| (h, id, v)))
        .filter_map(|(history, id, v)| {
            let p = probes.get(&id)?.as_ref().ok()?;
            let attempt = attempts.get(&p.search)?;
            let length = dag.row_length(history.port, CompactPortKind::U8)?;
            Some((
                p.search,
                check.chain(
                    history.layout,
                    &resolver,
                    p,
                    v,
                    attempt,
                    history.public,
                    length,
                ),
            ))
        })
        .collect()
}

fn link(
    layout: HistoryLayout,
    shape: &Shape<'_, '_>,
    table: Value,
    gap: Value,
    position: Value,
    at: Site,
) -> Option<Site> {
    let &[read] = scalar(shape, gap, Op::U16ToU64, at)? else {
        return None;
    };
    let (site, [row, index]) =
        operands_for(shape, read, Primitive::MatrixScalarAccess, shape.site(gap)?)?;
    (table == row && updates::slot(shape, index, site, 1, layout.bank as u64 - 1)? == position)
        .then_some(site)
}

fn sum(
    layout: HistoryLayout,
    shape: &Shape<'_, '_>,
    value: Value,
    at: Site,
    table: Value,
    position: Value,
) -> Option<(Site, Value, Value)> {
    let [gap, step] = binary(shape, value, Op::U64WrappingAdd, at)?;
    let &[read] = scalar(shape, step, Op::U16ToU64, at)? else {
        return None;
    };
    let (site, [row, index]) = operands_for(
        shape,
        read,
        Primitive::MatrixScalarAccess,
        shape.site(step)?,
    )?;
    let prior = updates::slot(shape, index, site, 1, layout.bank as u64 - 1)?;
    (row == table && binary(shape, prior, Op::U64WrappingSub, site)? == [position, gap])
        .then_some((site, gap, prior))
}

fn clipped(
    layout: HistoryLayout,
    shape: &Shape<'_, '_>,
    value: Value,
    at: Site,
    table: Value,
    position: Value,
) -> Option<(Site, Value, Value)> {
    let (gate, test, [(next, _), (end, _)]) = shape.conditional_copies(value, at)?;
    let [total, limit] = binary(shape, test, Op::U64Lt, gate)?;
    if total != next || shape.u64(limit)? != layout.window as u64 || shape.u64(end)? != 0 {
        return None;
    }
    sum(layout, shape, total, gate, table, position)
}

impl Check<'_, '_> {
    fn chain(
        &self,
        layout: HistoryLayout,
        resolver: &Resolver<'_, '_>,
        probe: &Probe,
        links: Value,
        attempt: &Countdown,
        public: Value,
        length: Expr,
    ) -> Result<Chain, Missing> {
        let shape = self.shape;
        let bad = (
            probe.order,
            "a live distance must start at the current long-distance slot",
        );
        let body = self.tail(probe.search).ok_or(bad)?;
        let init = body.initialize();
        let seed = shape.pack(body.seed(), init).ok_or(bad)?;
        let next = shape.pack(body.next(), body.latch()).ok_or(bad)?;
        let [row, position, distance] = [next[0], next[2], next[4]];
        let initial = link(layout, shape, links, seed[4], probe.position, init).ok_or(bad)?;
        let guard = self
            .guards
            .within(body.parent())
            .find(|g| {
                g.lower == seed[4]
                    && g.strict
                    && shape.u64(g.upper) == Some(layout.window as u64)
                    && g.reaches(shape, init)
            })
            .ok_or(bad)?;
        if seed[0] != links
            || ![0, 1, 2]
                .into_iter()
                .all(|lane| shape.invariant_lane(body, lane))
            || shape.borrowed_row(seed[1], init) != Some(public)
            || shape.lane(body.carrier(), attempt.rank) != Some(5)
            || shape.scalar_record_field(distance) != Some((probe.frame, 2))
            || attempt.nested.is_empty()
        {
            return Err(bad);
        }
        let bad = (
            body.latch(),
            "continued search must follow the same returned predecessor",
        );
        let (_, _, [(active, yes), (miss, no)]) = shape
            .conditional_copies(probe.frame, shape.site(distance).ok_or(bad)?)
            .ok_or(bad)?;
        let &[_, _, follow] = shape.pack(active, yes).ok_or(bad)? else {
            return Err(bad);
        };
        if shape
            .pack(miss, no)
            .and_then(|args| args.get(2))
            .and_then(|&v| shape.u64(v))
            != Some(0)
        {
            return Err(bad);
        }
        let (_, _, [(value, at), (zero, _)]) = shape
            .conditional_copies(follow, shape.site(active).ok_or(bad)?)
            .ok_or(bad)?;
        let (successor, selected, _) =
            clipped(layout, shape, value, at, row, position).ok_or(bad)?;
        let [found, bits] = binary(shape, selected, Op::U64BitAnd, successor).ok_or(bad)?;
        let Action::Scalar(Scalar::Primitive { operands, .. }) = shape.action(attempt.decrement)
        else {
            return Err(bad);
        };
        let [packet, shift] =
            binary(shape, operands[0], Op::U64ShrWrap, attempt.decrement).ok_or(bad)?;
        if shape.u64(zero) != Some(0)
            || selected != probe.selected
            || found != packet
            || shape.u64(bits) != Some(65535)
            || shape.u64(shift) != Some(16)
        {
            return Err(bad);
        }
        let mut chain = Chain {
            initial,
            successor,
            transitions: Vec::new(),
            reads: BTreeMap::new(),
        };
        for (&id, walk) in &attempt.nested {
            let tail = self.tail(id).ok_or(bad)?;
            let (edge, prior) = self
                .walk(layout, resolver, tail, walk, row, position, body)
                .ok_or((
                    tail.latch(),
                    "tagged predecessor state lost its current distance or ring slot",
                ))?;
            chain.transitions.push(edge);
            for (i, block) in shape.plan().blocks().iter().enumerate() {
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
                if template.primitive() != Primitive::MatrixScalarAccess
                    || shape.kind(*output) != Some(Kind::U8)
                {
                    continue;
                }
                let &[input, index] = operands.as_ref() else {
                    continue;
                };
                if input != next[1] {
                    continue;
                }
                let at = i as Site;
                let Some((base, offset, used)) = seek::address(shape, index, at) else {
                    continue;
                };
                let current = if prior.is_some() {
                    payload_field(shape, tail.carrier(), 1, 2, base, used)
                } else {
                    binary(shape, base, Op::U64WrappingSub, used).is_some_and(|[p, g]| {
                        p == position && payload_field(shape, tail.carrier(), 0, 0, g, used)
                    })
                };
                if current && (1..=4).contains(&offset) {
                    chain.reads.insert(
                        at,
                        Access {
                            guard: guard.branch,
                            offset,
                            length,
                        },
                    );
                }
            }
        }
        Ok(chain)
    }

    fn walk(
        &self,
        layout: HistoryLayout,
        resolver: &Resolver<'_, '_>,
        tail: &Tail,
        walk: &Walk,
        table: Value,
        position: Value,
        body: &Tail,
    ) -> Option<(Site, Option<Value>)> {
        let shape = self.shape;
        let (0, seed, at) = packed(shape, tail.seed(), tail.initialize())? else {
            return None;
        };
        let &[start, _] = shape.pack(seed, at)? else {
            return None;
        };
        let choose = walk.transitions == 2;
        if choose {
            let (gate, test, [sentinel, gap]) = shape.boolean_selection(start, at)?;
            let [distance, zero] = binary(shape, test, Op::U64Eq, gate)?;
            let upper = walk.middle?;
            if distance != gap
                || shape.u64(zero)? != 0
                || shape.u64(sentinel)? != layout.window as u64
                || !upper.strict
                || shape.u64(upper.upper)? != layout.window as u64
                || shape.lane(body.carrier(), gap) != Some(4)
            {
                return None;
            }
        } else if walk.transitions != 1 || shape.lane(body.carrier(), start) != Some(4) {
            return None;
        }
        let field =
            |tag, lane, value, site| payload_field(shape, tail.carrier(), tag, lane, value, site);
        let mut advance = None;
        let mut carried = false;
        for arm in resolver.copies(&Place::value(tail.next(), tail.latch()))? {
            // The countdown has already checked every zero and Done arm.
            let Some((tag, value, used)) = packed(shape, arm.value, arm.at) else {
                continue;
            };
            match (choose, tag) {
                (true, 1) => {
                    let &[d, _, at, total, _] = shape.pack(value, used)? else {
                        return None;
                    };
                    let (site, gap, prior) = sum(layout, shape, total, used, table, position)?;
                    if d != gap
                        || prior != at
                        || !field(0, 0, gap, site)
                        || advance.replace((site, Some(at))).is_some()
                    {
                        return None;
                    }
                }
                (true, 0) => {
                    let &[next, _] = shape.pack(value, used)? else {
                        return None;
                    };
                    if !field(1, 3, next, used) {
                        return None;
                    }
                    carried = true;
                }
                (false, 0) => {
                    let &[next, _] = shape.pack(value, used)? else {
                        return None;
                    };
                    let (site, gap, _) = clipped(layout, shape, next, used, table, position)?;
                    if !field(0, 0, gap, site) || advance.replace((site, None)).is_some() {
                        return None;
                    }
                    carried = true;
                }
                _ => {}
            }
        }
        carried.then_some(advance?)
    }
}
