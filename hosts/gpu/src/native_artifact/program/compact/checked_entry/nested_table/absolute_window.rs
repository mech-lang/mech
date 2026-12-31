//! A single bounded input can use a short history with absolute match
//! positions. Bind every priced candidate to the position whose bytes
//! it compares and to a dictionary which only contains earlier heads.
use super::super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::super::{
    Action, CompactPortKind, Kind, Missing,
    header_runs::branches,
    huffman_tree::{add_is, scalar},
    latest_write::Resolver,
    match_blocks::{self, project},
    reduced_literal_entry::{ActionProof, match_sampled_complete::bounded_append},
    writer_resources::{VisitDomain, WriterScope},
};
use super::{
    Guards, Loop, Op, Place, Primitive, Shape, Site, Tail, Transport, Value, adaptive, binary,
    operands_for, repeat_scan, scan_selectors,
};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};
use candidate::{Probe, Reads};
use history::Horizon;
use crate::native_artifact::compact_runtime::RelativeFields;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[path = "packed_candidate.rs"]
mod candidate;
#[path = "absolute_history.rs"]
mod history;
#[path = "lookahead_step.rs"]
mod step;

struct Check<'a, 'p> {
    partition: history::Partition,
    rows: &'a Transport<'a, 'p>,
    guards: &'a Guards,
    resolver: Resolver<'a, 'p>,
}

#[derive(Serialize)]
pub(in super::super) struct Proof {
    pub(in super::super) fields: RelativeFields,
    pub(in super::super) minimum: u64,
    pub(in super::super) maximum: u64,
    pub(in super::super) port: usize,
    pub(in super::super) length: Value,
    pub(in super::super) result: RowVersion,
    pub(in super::super) tokens: Expr,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
    probes: Vec<Probe>,
    position: Value,
    chosen: Value,
    end: Value,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
) -> BTreeMap<u32, Result<Proof, Missing>> {
    let rows = Transport::new(shape);
    let verify = Check {
        partition: history::Partition::default(),
        rows: &rows,
        guards,
        resolver: Resolver::new(shape),
    };
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(i, block)| {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                return None;
            };
            let id = block.iteration()?;
            let body = verify.tail(id)?;
            if template.primitive() != Primitive::SequenceAppend
                || body.parent().is_some()
                || shape.pack(body.seed(), body.initialize())?.len() != 5
            {
                return None;
            }
            let &[old, word] = operands.as_ref() else {
                return None;
            };
            if shape.kind(word) != Some(Kind::U64) {
                return None;
            }
            Some((
                id,
                verify.prove(dag, id, body, i as Site, [old, word, *output]),
            ))
        })
        .collect()
}

impl<'a, 'p> Check<'a, 'p> {
    fn shape(&self) -> &'a Shape<'a, 'p> {
        self.rows.shape
    }

    fn tail(&self, id: u32) -> Option<&'p Tail> {
        let Loop::Tail(tail) = &self.shape().plan().iterations()[id as usize] else {
            return None;
        };
        Some(tail)
    }

    fn leaves(&self, start: Place) -> Option<Vec<Place>> {
        let mut pending = vec![start];
        let mut result = Vec::new();
        let mut seen = BTreeSet::new();
        while let Some(place) = pending.pop() {
            let place = self.resolver.resolve(place);
            if !seen.insert((place.value.get(), place.at, place.fields.clone())) {
                continue;
            }
            if let Some(arms) = self.resolver.copies(&place) {
                pending.extend(arms);
            } else {
                result.push(place)
            }
        }
        (!result.is_empty()).then_some(result)
    }

    fn skipped_keys(&self, parent: u32, end: Value) -> Option<(u32, &'p Tail)> {
        let shape = self.shape();
        let mut children = shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .filter_map(|(i, cycle)| {
                let Loop::Tail(tail) = cycle else { return None };
                (tail.parent() == Some(parent)
                    && matches!(shape.pack(tail.seed(), tail.initialize())?,
                        &[_, _, _, stop, _] if stop == end))
                .then_some((i as u32, tail))
            });
        let result = children.next()?;
        children.next().is_none().then_some(result)
    }

    fn edge(&self, id: u32, test: Value, taken: bool, at: Site) -> Option<Site> {
        let shape = self.shape();
        branches(shape, id).find_map(|(site, guard)| {
            (guard == test && shape.branch_edge_precedes(site, taken, at)).then_some(site)
        })
    }

    fn prove(
        &self,
        dag: &mut WorkDag,
        id: u32,
        body: &Tail,
        append: Site,
        [old, word, updated]: [Value; 3],
    ) -> Result<Proof, Missing> {
        let shape = self.shape();
        let bad = (
            append,
            "short parser requires an empty token row, fresh history and a bounded loan",
        );
        shape.tail_geometry(id, body).ok_or(bad)?;
        let init = body.initialize();
        let latch = body.latch();
        let &[loan, history, empty, zero, length] = shape.pack(body.seed(), init).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[input, counted, tokens, end, limit] = shape.pack(body.next(), latch).ok_or(bad)?
        else {
            return Err(bad);
        };
        let (measure, [measured]) =
            operands_for(shape, length, Primitive::SequenceLength, init).ok_or(bad)?;
        let public = shape.borrowed_row(measured, measure).ok_or(bad)?;
        let port = shape
            .plan()
            .inputs()
            .iter()
            .position(|p| p.value() == public)
            .ok_or(bad)?;
        let (_, [element, _]) =
            operands_for(shape, empty, Primitive::SequenceWithCapacity, init).ok_or(bad)?;
        let cap = self.guards.ceiling(self.rows, length, init).ok_or(bad)?;
        if shape.u64(zero) != Some(0)
            || shape.u64(element) != Some(0)
            || cap > 1 << 11
            || shape.borrowed_row(loan, init) != Some(public)
            || ![0, 4].into_iter().all(|i| shape.invariant_lane(body, i))
            || shape.lane(body.carrier(), old) != Some(2)
            || shape.pack(body.returned(), body.finish()) != Some(&[counted, tokens][..])
        {
            return Err(bad);
        }
        self.initial_history(history, body).ok_or((
            init,
            "short dictionary requires an initialized head partition",
        ))?;
        let bad = (
            latch,
            "short parser must seek from the current cursor and return the current position",
        );
        let (seek_id, seek) = shape
            .plan()
            .iterations()
            .iter()
            .enumerate()
            .find_map(|(i, cycle)| {
                let Loop::Tail(child) = cycle else {
                    return None;
                };
                if child.parent() != Some(id) {
                    return None;
                }
                let &[source, heads, from, n] = shape.pack(child.seed(), child.initialize())?
                else {
                    return None;
                };
                (source == input
                    && n == limit
                    && shape.lane(body.carrier(), heads) == Some(1)
                    && shape.lane(body.carrier(), from) == Some(3))
                .then_some((i as u32, child))
            })
            .ok_or(bad)?;
        let &[_, _, rank] = shape.pack(seek.returned(), seek.finish()).ok_or(bad)? else {
            return Err(bad);
        };
        let (more, position, threshold) = branches(shape, id)
            .find_map(|(site, test)| {
                let [span, threshold] = binary(shape, test, Op::U64Ge, site)?;
                let threshold = shape.u64(threshold)?;
                let [n, pos] = binary(shape, span, Op::U64Sub, site)?;
                (n == limit
                    && threshold > 0
                    && project(shape, pos) == Some((seek.result(), 2))
                    && shape.definition_precedes(seek.exit(), shape.site(pos)?)
                    && shape.true_edge_precedes(site, latch))
                .then_some((test, pos, threshold))
            })
            .ok_or(bad)?;
        self.edge(id, more, false, body.finish()).ok_or(bad)?;
        let mut probes = self.seek(seek_id, seek, rank, threshold)?;
        let bad = (
            append,
            "short token must use the positive selected candidate at its scored position",
        );
        let (gate, found, [yes, no]) = shape.boolean_selection(tokens, latch).ok_or(bad)?;
        let [test, nonzero] = binary(shape, found, Op::BoolAnd, gate).ok_or(bad)?;
        let [score, z] = binary(shape, nonzero, Op::U64Ne, gate).ok_or(bad)?;
        let (chosen, 2) = shape.scalar_record_field(score).ok_or(bad)? else {
            return Err(bad);
        };
        if test != more
            || shape.u64(z) != Some(0)
            || [yes, no] != [updated, old]
            || !shape.true_edge_precedes(gate, append)
        {
            return Err(bad);
        }
        let [start, packed] = binary(shape, word, Op::U64BitOr, append).ok_or(bad)?;
        let [at, shift] = binary(shape, start, Op::U64ShlWrap, append).ok_or(bad)?;
        let [distance_bits, len] = binary(shape, packed, Op::U64BitOr, append).ok_or(bad)?;
        let [distance, by] = binary(shape, distance_bits, Op::U64ShlWrap, append).ok_or(bad)?;
        let [base, low] = binary(shape, distance, Op::U64WrappingSub, append).ok_or(bad)?;
        let [data, mask] = binary(shape, low, Op::U64BitAnd, append).ok_or(bad)?;
        let [same, eleven] = binary(shape, len, Op::U64ShrWrap, append).ok_or(bad)?;
        let &[word32] = scalar(shape, data, Op::U32ToU64, append).ok_or(bad)? else {
            return Err(bad);
        };
        let fields = RelativeFields::new(shape.u64(by).ok_or(bad)?, shape.u64(shift).ok_or(bad)?)
            .ok_or(bad)?;
        if cap > fields.position_limit()
            || [base, mask, eleven].map(|v| shape.u64(v)) != [2047, 2047, 11].map(Some)
            || shape.scalar_record_field(at) != Some((chosen, 1))
            || data != same
            || shape.scalar_record_field(word32) != Some((chosen, 0))
        {
            return Err(bad);
        }
        let (skip_id, skip) = self.skipped_keys(id, end).ok_or((
            latch,
            "short cursor lacks a unique skip traversal to its selected end",
        ))?;
        let skip_init = skip.initialize();
        let &[skip_input, heads, clipped, stop, skip_end] =
            shape.pack(skip.seed(), skip_init).ok_or(bad)?
        else {
            return Err(bad);
        };
        let (_, [(matched, used), (unmatched, _)]) =
            shape.values_selected_by(end, found, skip_init).ok_or(bad)?;
        let [origin, width] = binary(shape, matched, Op::U64Add, used).ok_or(bad)?;
        if [skip_input, stop, skip_end] != [input, end, limit]
            || unmatched != clipped
            || width != len
            || shape.scalar_record_field(origin) != Some((chosen, 1))
        {
            return Err(bad);
        }
        let (lookahead, look) = self.skip(dag, skip_id, skip, position, heads, clipped, seek)?;
        self.choices(
            id,
            chosen,
            position,
            limit,
            lookahead,
            look,
            seek,
            gate,
            &mut probes,
        )?;
        self.after_skip(skip, counted, latch)
            .ok_or((latch, "a literal tally changed the head partition"))?;
        let bytes = dag.row_length(port, CompactPortKind::U8).ok_or(bad)?;
        let max = dag.constant(cap);
        let bound = dag.binary(WorkOp::Minimum, max, bytes).ok_or(bad)?;
        // The candidate must be nonzero, and its selected byte count
        // covers both the equal low field and the clipped width.
        let minimum = probes.iter().map(|p| p.minimum).min().ok_or(bad)?;
        let maximum = probes.iter().map(|p| p.maximum).max().ok_or(bad)?;
        if minimum == 0 || minimum > threshold || maximum > fields.length_mask() {
            return Err(bad);
        }
        let full = dag
            .with_constant(WorkOp::FloorDivide, bound, minimum)
            .ok_or(bad)?;
        let one = dag.constant(1);
        let calls = dag.binary(WorkOp::Add, bound, one).ok_or(bad)?;
        let mut actions = BTreeMap::new();
        // Every accepted score covers at least the proven minimum at or after
        // the last cursor. Seeking only skips bytes before that position.
        bounded_append(dag, append, full, [old, updated, word], &mut actions)?;
        let mut reads = Reads {
            shape,
            input: RowExtent {
                exact: Some(bytes),
                upper: bytes,
                minimum: 0,
                reservation: None,
            },
            actions: &mut actions,
        };
        self.reads(&mut reads, &probes, public, id, seek_id)?;
        self.tally(&mut reads, id, public, position, chosen, found)
            .ok_or((latch, "short literal gap lost its selected match endpoint"))?;
        let scope = |source, t: &Tail, terminal| WriterScope {
            source,
            header: t.header(),
            latch: t.latch(),
            parent: t.parent(),
            active: bound,
            terminal,
            domain: VisitDomain::WholeCall,
        };
        Ok(Proof {
            minimum,
            maximum,
            fields,
            port,
            length,
            result: RowVersion {
                value: body.result(),
                at: body.exit(),
            },
            tokens: full,
            probes,
            position,
            chosen,
            end,
            actions,
            scopes: vec![scope(id, body, one), scope(seek_id, seek, calls)],
        })
    }
}
