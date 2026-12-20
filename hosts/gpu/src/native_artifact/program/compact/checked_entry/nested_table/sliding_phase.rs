//! Return the latest history, token row and match end on every
//! deferral edge. On a literal-only step the miss test must keep
//! seeking until the phase limit. A continuing phase therefore
//! consumes at least the minimum width proved for every probe.
use super::super::super::huffman_tree::scalar;
use super::super::operands_for;

use crate::native_artifact::compact_runtime::RelativeFields;
use super::probe::Probe;
use super::*;
use crate::native_artifact::program::compact_invocation::production_work::Op as WorkOp;

#[derive(Serialize)]
pub(in super::super::super) struct Phase {
    pub(in super::super::super) scope: WriterScope,
    pub(in super::super) seek: u32,
    pub(super) rejection: (Value, Value),
    pub(in super::super) result: Value,
    pub(in super::super) limit: Value,
    pub(in super::super) position: Value,
    pub(in super::super) tokens: Value,
    pub(in super::super) count: Site,
    pub(in super::super) cap: u64,
    pub(in super::super) appends: Vec<Site>,
    pub(super) fields: RelativeFields,
    pub(super) minimum: u64,
    pub(super) maximum: u64,
    pub(super) maximum_overrun: u64,
    counts: Option<Result<super::counts::Counts, Missing>>,
}

impl Phase {
    pub(super) fn symbols(&self, window: usize) -> Option<Vec<u16>> {
        self.counts
            .as_ref()?
            .as_ref()
            .ok()?
            .symbols
            .materialize(self.minimum, self.maximum, window)
    }
}

pub(in super::super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    routes: &BTreeMap<u32, Result<Route, Missing>>,
    probes: &BTreeMap<u32, Result<Probe, Missing>>,
) -> BTreeMap<u32, Result<Phase, Missing>> {
    let check = Check {
        shape: rows.shape,
        rows,
        guards,
    };
    routes
        .iter()
        .filter_map(|(&seek, result)| {
            let route = result.as_ref().ok()?;
            Some((route.phase, check.phase(dag, route, probes, seek)))
        })
        .collect()
}

impl Check<'_, '_> {
    fn phase(
        &self,
        dag: &mut WorkDag,
        route: &Route,
        probes: &BTreeMap<u32, Result<Probe, Missing>>,
        seek: u32,
    ) -> Result<Phase, Missing> {
        let shape = self.shape;
        let bad = (
            route.gate.branch,
            "the seek must exhaust the literal interval or carry a nonzero match",
        );
        let parent = route.phase;
        let body = self.tail(parent).ok_or(bad)?;
        let search = self.tail(seek).ok_or(bad)?;
        let latch = body.latch();
        shape.tail_geometry(parent, body).ok_or(bad)?;
        let next = shape.pack(body.next(), latch).ok_or(bad)?;
        if next.len() != 12
            || ![0, 8, 9, 10]
                .into_iter()
                .all(|i| shape.invariant_lane(body, i))
        {
            return Err(bad);
        }
        let result = shape.packed_source(body.returned(), body.finish());
        for (field, &value) in next[1..8].iter().enumerate() {
            if project(shape, value) != Some((result, field)) {
                return Err(bad);
            }
        }
        let args = shape.pack(search.seed(), search.initialize()).ok_or(bad)?;
        let position = args[4];
        let limit = args[5];
        let (edge, active) = branches(shape, parent)
            .find(|(edge, _)| {
                shape.true_edge_precedes(*edge, latch)
                    && shape.branch_edge_precedes(*edge, false, body.finish())
            })
            .ok_or(bad)?;
        let [remaining, space] = binary(shape, active, Op::BoolAnd, edge).ok_or(bad)?;
        let [at, stop] = binary(shape, remaining, Op::U64Lt, edge).ok_or(bad)?;
        let [size, maximum] = binary(shape, space, Op::U64Lt, edge).ok_or(bad)?;
        let (count, [row]) =
            operands_for(shape, size, Primitive::SequenceLength, edge).ok_or(bad)?;
        let cap = shape.u64(maximum).ok_or(bad)?;
        if limit != stop
            || project(shape, at) != Some((result, 6))
            || project(shape, row) != Some((result, 3))
            || cap == 0
        {
            return Err(bad);
        }
        let (choice, test, [(hit, yes), (empty, no)]) =
            shape.conditional_copies(result, count).ok_or(bad)?;
        let [distance, zero] = binary(shape, test, Op::U64Ne, choice).ok_or(bad)?;
        let [source, mask] = binary(shape, distance, Op::U64BitAnd, choice).ok_or(bad)?;
        let &[_, _, _, tokens, _, _, exhausted] = shape.pack(empty, no).ok_or(bad)? else {
            return Err(bad);
        };
        if shape.lane(body.carrier(), tokens) != Some(4)
            || shape.u64(zero) != Some(0)
            || shape.u64(mask) != Some(u64::from(u16::MAX))
            || project(shape, source) != Some((search.result(), 2))
            || project(shape, exhausted) != Some((search.result(), 1))
            || !shape.definition_precedes(search.exit(), choice)
        {
            return Err(bad);
        }
        let mut chain = route.scopes.iter().skip(1);
        let first = chain.next().ok_or(bad)?;
        let lazy = self.tail(first.source).ok_or(bad)?;
        let start = lazy.initialize();
        let input = shape.pack(lazy.seed(), start).ok_or(bad)?;
        let &[.., n, d] = input else { return Err(bad) };
        let [word, bits] = binary(shape, n, Op::U64ShrWrap, start).ok_or(bad)?;
        if project(shape, word) != Some((search.result(), 2))
            || shape.u64(bits) != Some(16)
            || d != distance
            || project(shape, input[7]) != Some((search.result(), 1))
            || input[4] != tokens
            || input[8] != next[8]
            || input[9] != next[10]
            || !shape.true_edge_precedes(choice, start)
            || hit != lazy.result()
            || !shape.definition_precedes(lazy.exit(), yes)
        {
            return Err(bad);
        }
        let mut appends = Vec::new();
        let mut current = first;
        let mut score = None;
        let mut packing = None;
        loop {
            let id = current.source;
            let next = chain.next();
            let proof = probes.get(&id).and_then(|r| r.as_ref().ok()).ok_or(bad)?;
            let (append, gain, fields) = self.accept(id, proof, next.map(|scope|scope.source))
                .ok_or((current.latch,"deferral must advance once and acceptance must append its current ordered token"))?;
            // The same potential must order successive deferrals,
            // including a transition to a clipped continuation.
            if score.replace(gain).is_some_and(|prior| prior != gain)
                || packing.replace(fields).is_some_and(|prior| prior != fields)
            {
                return Err(bad);
            }
            appends.push(append);
            let Some(follow) = next else { break };
            current = follow;
        }
        let origin = probes.get(&seek).and_then(|r| r.as_ref().ok()).ok_or(bad)?;
        let maximum = origin.maximum;
        let mut minimum = origin.minimum;
        for scope in &route.scopes {
            let probe = probes
                .get(&scope.source)
                .and_then(|r| r.as_ref().ok())
                .ok_or(bad)?;
            if probe.maximum != maximum {
                return Err(bad);
            }
            minimum = minimum.min(probe.minimum);
        }
        let (weight, margin) = score.ok_or(bad)?;
        let maximum_overrun = overrun(maximum, weight, margin).ok_or(bad)?;
        let length = dag.row_length(route.port, CompactPortKind::U8).ok_or(bad)?;
        let active = dag
            .with_constant(WorkOp::FloorDivide, length, minimum)
            .ok_or(bad)?;
        let mut proof = Phase {
            scope: scope(parent, body, active, dag),
            seek,
            rejection: self.miss(search, route).ok_or(bad)?,
            result,
            limit,
            position,
            tokens,
            count,
            cap,
            appends,
            minimum,
            maximum,
            fields: packing.ok_or(bad)?,
            maximum_overrun,
            counts: None,
        };
        if route.reserve != 0
            && let Some(clipped) = route
                .scopes
                .get(2)
                .and_then(|scope| self.tail(scope.source))
        {
            proof.counts = Some(super::counts::derive(
                shape, &proof, body, search, lazy, clipped,
            ));
        }
        Ok(proof)
    }

    fn miss(&self, body: &Tail, route: &Route) -> Option<(Value, Value)> {
        let shape = self.shape;
        let (site, test) = branches(shape, route.scopes.first()?.source).find(|(site, _)| {
            shape.true_edge_precedes(*site, body.latch())
                && shape.branch_edge_precedes(*site, false, body.finish())
        })?;
        let [more, reject] = binary(shape, test, Op::BoolAnd, site)?;
        let [miss, _] = binary(shape, reject, Op::BoolOr, site)?;
        let [value, zero] = binary(shape, miss, Op::U64Eq, site)?;
        let [word, mask] = binary(shape, value, Op::U64BitAnd, site)?;
        (binary(shape, more, Op::U64Lt, site)? == [route.cursor, route.limit]
            && shape.u64(zero)? == 0
            && shape.u64(mask)? == u64::from(u16::MAX)
            && word == route.word)
            .then_some((reject, test))
    }

    fn gain(
        &self,
        body: &Tail,
        test: Value,
        branch: Site,
        n: Value,
        d: Value,
    ) -> Option<(u64, u64)> {
        let shape = self.shape;
        let (gate, live, [(better, at), (absent, _)]) = shape.conditional_copies(test, branch)?;
        let [long, hit] = binary(shape, live, Op::BoolAnd, gate)?;
        let [length, old] = binary(shape, long, Op::U64Ge, gate)?;
        let [distance, zero] = binary(shape, hit, Op::U64Ne, gate)?;
        let [score, threshold] = binary(shape, better, Op::U64Gt, at)?;
        let [base, bonus] = binary(shape, score, Op::U64Add, at)?;
        let [factor, delta] = binary(shape, base, Op::U64Mul, at)?;
        let [prior, margin] = binary(shape, threshold, Op::U64Add, at)?;
        let &[current] = scalar(shape, prior, Op::U64Clz, at)? else {
            return None;
        };
        let rank = shape
            .pack(body.next(), body.latch())?
            .len()
            .checked_sub(2)? as u32;
        let carries = if [length, distance] == [n, d] {
            true
        } else {
            let (source, 3) = project(shape, n)? else {
                return None;
            };
            project(shape, length) == Some((source, 3))
                && project(shape, d) == Some((source, 4))
                && project(shape, distance) == Some((source, 4))
        };
        (carries
            && !shape.boolean(absent)?
            && shape.u64(zero)? == 0
            && shape.lane(body.carrier(), old) == Some(rank)
            && shape.lane(body.carrier(), current) == Some(rank + 1)
            && binary(shape, delta, Op::U64Sub, at)? == [length, old]
            && scalar(shape, bonus, Op::U64Clz, at)? == [distance])
        .then_some((shape.u64(factor)?, shape.u64(margin)?))
    }

    fn accept(&self, id: u32, probe: &Probe, following: Option<u32>) -> Option<(Site, (u64, u64), RelativeFields)> {
        let shape = self.shape;
        let body = self.tail(id)?;
        let latch = body.latch();
        let next = shape.pack(body.next(), latch)?;
        let &[.., n, d] = next else { return None };
        if ![0, 8, 9].into_iter().all(|i| shape.invariant_lane(body, i)) {
            return None;
        }
        let (decision, defer) =
            branches(shape, id).find(|(site, _)| shape.true_edge_precedes(*site, latch))?;
        let gain = self.gain(body, defer, decision, n, d)?;
        let (frame, used) = shape.identity_before(body.returned(), body.finish(), None);
        let (accepted, at, tokens) = if let Some(child) = following {
            let follow = self.tail(child)?;
            let init = follow.initialize();
            let seed = shape.pack(follow.seed(), init)?;
            let (edge, [(result, arm), accepted]) = shape.values_selected_by(frame, defer, used)?;
            let (result, arm) = shape.identity_before(result, arm, Some(follow.result()));
            if follow.parent() != Some(id)
                || result != follow.result()
                || !shape.definition_precedes(follow.exit(), arm)
                || !shape.true_edge_precedes(edge, init)
                || seed.len() != 12
                || next.len() != 13
                || seed[..10] != next[..10]
                || seed[10..] != [n, d]
                || probe::pair(shape, n, d, latch) != Some(probe.word)
                || !add_is(shape, next[7], probe.cursor, 1, latch)
                || !add_is(
                    shape,
                    probe.position,
                    probe.cursor,
                    1,
                    self.tail(probe.search)?.initialize(),
                )
                || !shape.invariant_lane(body, 4)
            {
                return None;
            }
            (accepted.0, accepted.1, next[4])
        } else {
            let (record, 3) = project(shape, n)? else {
                return None;
            };
            let (literal, 3) = project(shape, next[4])? else {
                return None;
            };
            let (_, [(fresh, arm), _]) =
                shape.values_selected_by(literal, defer, shape.site(next[4])?)?;
            let step = shape.pack(fresh, arm)?;
            let old = *step.get(3)?;
            if project(shape, d) != Some((record, 4))
                || project(shape, next[7]) != Some((literal, 6))
                || shape.lane(body.carrier(), old) != Some(4)
                || !add_is(shape, *step.get(6)?, probe.cursor, 1, arm)
                || !add_is(
                    shape,
                    probe.position,
                    probe.cursor,
                    1,
                    self.tail(probe.search)?.initialize(),
                )
            {
                return None;
            }
            (frame, used, old)
        };
        let &[_, _, _, written, _, _, end] = shape.pack(accepted, at)? else {
            return None;
        };
        let (append, [row, token]) = operands_for(shape, written, Primitive::SequenceAppend, at)?;
        let [position, length] = binary(shape, end, Op::U64Add, at)?;
        let [high, low] = binary(shape, token, Op::U64BitOr, append)?;
        let [relative, by] = binary(shape, high, Op::U64ShlWrap, append)?;
        let [current, begin] = binary(shape, relative, Op::U64Sub, append)?;
        let [offset, count] = binary(shape, low, Op::U64BitOr, append)?;
        let [gap, bits] = binary(shape, offset, Op::U64ShlWrap, append)?;
        let fields = RelativeFields::new(shape.u64(bits)?, shape.u64(by)?)?;
        let rank = next.len().checked_sub(2)? as u32;
        (row == tokens
            && position == current
            && position == probe.cursor
            && count == length
            && shape.lane(body.carrier(), begin) == Some(8)
            && shape.lane(body.carrier(), length) == Some(rank)
            && shape.lane(body.carrier(), gap) == Some(rank + 1)
            && probe.maximum <= fields.length_mask())
            .then_some((append, gain, fields))
    }
}

// P(n,d) = weight*n + clz(d) increases by at least margin + 1
// on each true edge. Check both source additions, then bound the
// entire chain and the final accepted span. No score is executed here.
fn overrun(maximum: u64, weight: u64, margin: u64) -> Option<u64> {
    let bits = u64::from(u64::BITS);
    margin.checked_add(bits)?;
    let range = maximum.checked_mul(weight)?.checked_add(bits)?;
    maximum.checked_add(range.checked_div(margin.checked_add(1)?)?)
}

#[cfg(test)]
mod tests {
    use super::overrun;

    #[test]
    fn rank_uses_the_selected_score_and_refuses_overflow() {
        assert_eq!(overrun(116, 7, 5), Some(116 + (116 * 7 + 64) / 6));
        assert_eq!(overrun(12, 0, 0), Some(76));
        assert_eq!(overrun(2, u64::MAX, 0), None);
        assert_eq!(overrun(1, 1, u64::MAX - 1), None);
    }
}
