//! Close both scan variants over one carry. Each match is wholly
//! inside the selected part of the public loan. A phase may run past
//! its soft limit, but must either reach it or fill its token row.
use super::super::super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::super::super::{
    huffman_tree::scalar,
    match_blocks::Reset,
    reduced_literal_entry::{ActionProof, match_sampled_complete::bounded_append},
};
use super::super::{fill::Fill, indexed_blocks, operands_for};
use crate::native_artifact::compact_runtime::RelativeFields;
use super::phase::Phase;
use super::*;
use crate::native_artifact::program::compact_invocation::production_work::Op as WorkOp;

#[path = "sliding_tokens.rs"]
mod tokens;

#[derive(Serialize)]
pub(in super::super::super) struct Blocks {
    pub(in super::super::super) fields: RelativeFields,
    pub(in super::super::super) minimum: u64,
    pub(in super::super::super) maximum: u64,
    pub(in super::super::super) scopes: Vec<WriterScope>,
    pub(in super::super::super) reset: Reset,
    pub(in super::super::super) actions: BTreeMap<Site, ActionProof>,
    pub(in super::super::super) port: usize,
    pub(in super::super::super) begin: Value,
    pub(in super::super::super) end: Value,
    pub(in super::super::super) length: Value,
    pub(in super::super::super) final_bit: Value,
    pub(in super::super::super) block: u32,
    pub(in super::super::super) minimum_advance: u64,
    pub(in super::super::super) maximum_span: u64,
    pub(in super::super::super) tokens: Expr,
    pub(super) ready: Value,
    pub(super) result: Value,
    pub(super) full: u32,
    pub(super) tail: u32,
}

pub(in super::super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    routes: &BTreeMap<u32, Result<Route, Missing>>,
    phases: &BTreeMap<u32, Result<Phase, Missing>>,
    fills: &BTreeMap<u32, Fill>,
    intervals: &BTreeMap<u32, Interval>,
) -> BTreeMap<u32, Result<Blocks, Missing>> {
    let check = Check {
        shape: rows.shape,
        rows,
        guards,
    };
    routes
        .values()
        .filter_map(|r| {
            let r = r.as_ref().ok()?;
            if r.reserve == 0 {
                return None;
            }
            let other = routes.values().filter_map(|v| v.as_ref().ok()).find(|v| {
                v.reserve == 0
                    && v.block == r.block
                    && v.public == r.public
                    && v.extent == r.extent
                    && v.root == r.root
            })?;
            let [full, tail] =
                [r, other].map(|p| phases.get(&p.phase).and_then(|p| p.as_ref().ok()));
            let interval = intervals.values().find(|p| {
                p.port == r.port
                    && check
                        .tail(r.root)
                        .and_then(|root| rows.shape.boolean_selection(r.extent, root.initialize()))
                        .is_some_and(|(_, test, _)| test == p.selected)
            })?;
            Some((
                r.root,
                check.block(dag, [r, other], [full?, tail?], fills, interval),
            ))
        })
        .collect()
}

impl Check<'_, '_> {
    // If the decodable window is clipped before the final four
    // bytes, its prepared frontier must be beyond position+1.
    fn prepared_limit(
        &self,
        body: &Tail,
        phase: &Tail,
        position: Value,
        end: Value,
        limit: Value,
        fills: &BTreeMap<u32, Fill>,
    ) -> Option<(Value, Value)> {
        let shape = self.shape;
        let init = phase.initialize();
        let (gate, test, [(bounded, used), (raw, _)]) = shape.conditional_copies(limit, init)?;
        let [inside, clipped] = binary(shape, test, Op::BoolAnd, gate)?;
        let [cursor, last] = binary(shape, inside, Op::U64Lt, gate)?;
        let [through, maximum] = binary(shape, clipped, Op::U64Lt, gate)?;
        let (ready, 2) = project(shape, through)? else {
            return None;
        };
        let (choice, condition, [amount, earlier]) = shape.boolean_selection(bounded, used)?;
        let frontier = saturating_sub(shape, earlier, 1, choice)?;
        if binary(shape, condition, Op::U64Lt, choice)? != [amount, earlier]
            || amount != raw
            || maximum != last
            || project(shape, frontier) != Some((ready, 2))
            || cursor != position
            || saturating_sub(shape, last, 4, gate)? != end
        {
            return None;
        }
        let (edge, test, [(result, hit), (prior, no)]) = shape.conditional_copies(ready, gate)?;
        let &[_, _, old] = shape.pack(prior, no)? else {
            return None;
        };
        let [live, waiting] = binary(shape, test, Op::BoolAnd, edge)?;
        let [probe, start] = binary(shape, waiting, Op::U64Ge, edge)?;
        if binary(shape, live, Op::U64Lt, edge)? != [position, last]
            || old != start
            || shape.lane(body.carrier(), old) != Some(3)
        {
            return None;
        }
        let (clip, test, [after, cap]) = shape.boolean_selection(probe, edge)?;
        if binary(shape, test, Op::U64Lt, clip)? != [after, cap]
            || !add_is(shape, after, position, 1, clip)
            || saturating_sub(shape, cap, 1, clip)? != last
        {
            return None;
        }
        fills.iter().find_map(|(&id, fill)| {
            let outer = self.tail(id)?;
            let &[_, _, start, _, request, length] =
                shape.pack(outer.seed(), outer.initialize())?
            else {
                return None;
            };
            let (result, hit) = shape.identity_before(result, hit, Some(outer.result()));
            let &[_, _, returned] = shape.pack(outer.returned(), outer.finish())? else {
                return None;
            };
            (outer.parent() == phase.parent()
                && outer.result() == result
                && shape.definition_precedes(outer.exit(), hit)
                && [start, request, length] == [old, probe, end]
                && fill.reserve == 4
                && returned == fill.stop
                && shape.branch_edge_precedes(
                    fill.continuation.branch,
                    !fill.continuation.taken,
                    outer.finish(),
                )
                && binary(
                    shape,
                    shape.branch(fill.continuation.branch)?.0,
                    Op::U64Lt,
                    fill.continuation.branch,
                )? == [shape.pack(outer.next(), outer.latch())?[4], fill.stop])
            .then_some(())
        })?;
        Some((ready, raw))
    }

    fn block(
        &self,
        dag: &mut WorkDag,
        routes: [&Route; 2],
        phases: [&Phase; 2],
        fills: &BTreeMap<u32, Fill>,
        interval: &Interval,
    ) -> Result<Blocks, Missing> {
        let shape = self.shape;
        let [r, t] = routes;
        let [a, b] = phases;
        let bad = (
            a.scope.header,
            "sliding phases must share the same input, origin, stop and token row",
        );
        let outer = self.tail(r.root).ok_or(bad)?;
        let body = self.tail(r.block).ok_or(bad)?;
        let full = self.tail(r.phase).ok_or(bad)?;
        let tail = self.tail(t.phase).ok_or(bad)?;
        shape.tail_geometry(r.root, outer).ok_or(bad)?;
        shape.tail_geometry(r.block, body).ok_or(bad)?;
        let init = outer.initialize();
        let entry = body.initialize();
        let latch = body.latch();
        let bad = (
            entry,
            "expected complete carrier, continuation and terminal frames for both sliding loops",
        );
        let seed = shape.pack(outer.seed(), init).ok_or(bad)?;
        let carry = shape.pack(outer.next(), outer.latch()).ok_or(bad)?;
        let args = shape.pack(body.seed(), entry).ok_or(bad)?;
        let next = shape.pack(body.next(), latch).ok_or(bad)?;
        let out = shape.pack(body.returned(), body.finish()).ok_or(bad)?;
        let start = shape.pack(full.seed(), full.initialize()).ok_or(bad)?;
        if [
            seed.len(),
            carry.len(),
            args.len(),
            next.len(),
            out.len(),
            start.len(),
        ] != [12, 12, 16, 16, 6, 12]
            || shape.pack(tail.seed(), tail.initialize()) != Some(start)
            || a.cap != b.cap
            || a.maximum != b.maximum
            || a.fields != b.fields
            || outer.parent().is_some()
            || shape.u64(seed[9]) != Some(0)
            || seed[10] != r.extent
        {
            return Err((
                init,
                "sliding phases must share their origin, cap, public extent and every input lane",
            ));
        }
        if ![0, 10, 11]
            .into_iter()
            .all(|l| shape.invariant_lane(outer, l))
            || ![0, 10, 11, 12]
                .into_iter()
                .all(|l| shape.invariant_lane(body, l))
        {
            return Err((
                latch,
                "the block origin, input and soft stop must remain invariant",
            ));
        }
        if start[8] != next[10]
            || start[10] != next[12]
            || [start[4], start[7], next[10], next[11], next[12]]
                .map(|v| shape.lane(body.carrier(), v))
                != [4, 9, 10, 11, 12].map(Some)
        {
            return Err(bad);
        }
        let [begin, soft, length] = [args[10], args[11], args[12]];
        let [position, base, stop, end] = [start[7], next[10], next[11], next[12]];
        let bad = (
            entry,
            "sliding block needs a clipped soft limit from the current origin",
        );
        let (early, near, [(entire, _), (cut, used)]) =
            shape.conditional_copies(soft, entry).ok_or(bad)?;
        let [remaining, threshold] = binary(shape, near, Op::U64Lt, early).ok_or(bad)?;
        let [from, step] = binary(shape, cut, Op::U64Add, used).ok_or(bad)?;
        let [span, width] = [
            shape.u64(threshold).ok_or(bad)?,
            shape.u64(step).ok_or(bad)?,
        ];
        self.initial(args[9], begin, length, entry).ok_or((
            entry,
            "only the first nonempty block may consume a seed byte",
        ))?;
        if shape.lane(outer.carrier(), begin) != Some(9)
            || length != carry[10]
            || entire != length
            || from != begin
            || binary(shape, remaining, Op::U64Sub, early) != Some([length, begin])
            || width == 0
            || span < width
            || span
                .checked_add(a.maximum_overrun)
                .is_none_or(|n| n > a.fields.position_limit())
        {
            return Err(bad);
        }
        let (ready, raw) = self
            .prepared_limit(body, full, position, end, start[9], fills)
            .ok_or((
                full.initialize(),
                "prepared frontier must leave room to advance the current phase",
            ))?;
        indexed_blocks::limits(
            shape,
            self.guards,
            body,
            full,
            base,
            position,
            stop,
            end,
            raw,
        )
        .ok_or((
            full.initialize(),
            "sliding observation bound lost its forward position",
        ))?;
        let bad = (
            latch,
            "the selected position must be the one carried out of this block",
        );
        let (result, 6) = project(shape, next[9]).ok_or(bad)? else {
            return Err(bad);
        };
        let use_site = shape.site(next[9]).ok_or(bad)?;
        let (fork, [(left, yes), (right, no)]) = branches(shape, r.block)
            .find_map(|(edge, test)| {
                if !shape.true_edge_precedes(edge, full.initialize())
                    || !shape.branch_edge_precedes(edge, false, tail.initialize())
                {
                    return None;
                }
                shape.values_selected_by(result, test, use_site)
            })
            .ok_or((
                use_site,
                "both clipped phase results must reach the same join",
            ))?;
        if !shape.true_edge_precedes(fork, full.initialize())
            || !shape.branch_edge_precedes(fork, false, tail.initialize())
        {
            return Err(bad);
        }
        if left != full.result()
            || right != tail.result()
            || !shape.definition_precedes(full.exit(), yes)
            || !shape.definition_precedes(tail.exit(), no)
            || project(shape, out[5]) != Some((result, 6))
            || project(shape, carry[9]) != Some((body.result(), 5))
        {
            return Err((
                body.finish(),
                "the block must return exactly the selected phase position",
            ));
        }
        let (split, count) = self
            .split(r.block, body, result, base, stop, a.cap)
            .ok_or((
                body.finish(),
                "sliding split needs a positive span or the token cap",
            ))?;
        let minimum = a.minimum.min(b.minimum);
        let minimum_advance = width.min(split).min(a.cap.checked_mul(minimum).ok_or(bad)?);
        let (last, final_bit) = self
            .final_bit(outer, r.root, body, length, carry[11], interval)
            .ok_or((
                outer.finish(),
                "sliding termination must use this block and the selected interval",
            ))?;
        let bad = (count, "the block and token budgets must fit the work graph");
        let bytes = dag.row_length(r.port, CompactPortKind::U8).ok_or(bad)?;
        let available = dag
            .with_constant(WorkOp::SaturatingSubtract, bytes, 1)
            .ok_or(bad)?;
        let active = dag
            .with_constant(WorkOp::FloorDivide, available, minimum_advance)
            .ok_or(bad)?;
        let one = dag.constant(1);
        let blocks = dag.binary(WorkOp::Add, active, one).ok_or(bad)?;
        let visits = dag.binary(WorkOp::Add, blocks, bytes).ok_or(bad)?;
        let matches = dag
            .with_constant(WorkOp::FloorDivide, bytes, minimum)
            .ok_or(bad)?;
        let calls = dag.binary(WorkOp::Add, matches, visits).ok_or(bad)?;
        let mut scopes = vec![
            scope(r.root, outer, active, dag),
            scope(r.block, body, bytes, dag),
        ];
        scopes[1].terminal = blocks;
        for (route, phase) in routes.into_iter().zip(phases) {
            scopes.push(WriterScope {
                active: matches,
                terminal: visits,
                ..phase.scope
            });
            scopes.extend(route.scopes.iter().enumerate().map(|(i, s)| WriterScope {
                active: bytes,
                terminal: if i == 0 { calls } else { matches },
                ..*s
            }));
        }
        for s in &mut scopes {
            s.domain = VisitDomain::WholeCall;
        }
        let cap = dag.constant(a.cap);
        let tokens = dag.binary(WorkOp::Minimum, matches, cap).ok_or(bad)?;
        let mut actions = BTreeMap::new();
        let reset = self.tokens(
            dag,
            outer,
            last,
            body,
            result,
            count,
            phases,
            tokens,
            interval,
            &mut actions,
        )?;
        Ok(Blocks {
            minimum,
            maximum: a.maximum,
            fields: a.fields,
            scopes,
            reset,
            actions,
            port: r.port,
            begin,
            end: carry[9],
            length,
            final_bit,
            block: r.block,
            minimum_advance,
            maximum_span: span.checked_add(a.maximum_overrun).ok_or(bad)?,
            tokens,
            ready,
            result,
            full: r.phase,
            tail: t.phase,
        })
    }
}
