//! Tie each search to the last completed fill. The initial cursor is
//! positive whenever a fill can run. A request is at most cursor+1,
//! and the aligned fill crosses it by at most one tile. Monotone
//! cursors therefore exclude a ring wrap at every cursor below one epoch.
use super::super::super::{Branch, Term, huffman_tree::scalar};
use super::super::{fill::Fill, operands_for};
use super::*;
use super::{blocks::Blocks, phase::Phase, probe::Probe};
use std::collections::BTreeSet;

#[path = "sliding_epoch.rs"]
mod epoch;
#[path = "sliding_queries.rs"]
mod queries;
pub(in crate::native_artifact::program::compact) use queries::Query;
pub(in crate::native_artifact::program::compact) use super::counts::Sample;
#[path = "sliding_links.rs"]
pub(in super::super::super) mod links;
#[path = "sliding_updates.rs"]
mod updates;
use updates::Update;
use crate::native_artifact::compact_runtime::HistoryLayout;

#[derive(Serialize)]
pub(in super::super::super) struct History {
    layout: HistoryLayout,
    port: usize,
    public: Value,
    seed: [Site; 2],
    pub(in super::super::super) fills: BTreeSet<u32>,
    links: BTreeMap<u32, Value>,
    #[serde(skip)]
    pub(in super::super::super) epoch: Option<EpochHistory>,
}

// All participating fills must implement the same insertion and rebase.
// A partial match still has the existing serial history proof.
#[derive(Serialize)]
pub(in super::super::super) struct EpochHistory {
    layout: HistoryLayout,
    port: usize,
    seed_writes: [Site; 2],
    fills: BTreeMap<u32, epoch::FillProof>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in crate::native_artifact::program::compact) prepared_scan: Option<PreparedScan>,
}

/// A complete prepared phase over the same input and history as the caller.
/// Its source carry supplies all twelve inputs and returns a seven-field step.
#[derive(Clone, Serialize)]
pub(in crate::native_artifact::program::compact) struct PreparedScan {
    pub layout: HistoryLayout,
    pub port: usize,
    pub iteration: u32,
    pub initialize: Site,
    pub header: Site,
    pub stop: Site,
    pub seed: Value,
    pub carrier: Value,
    pub result: Value,
    pub maximum: u64,
    #[serde(skip)]
    pub symbols: Vec<u16>,
    pub sample: Sample,
    pub token_limit: u64,
    pub overrun: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queries: Option<[Query; 2]>,
}

impl EpochHistory {
    pub(in super::super::super) fn bind_prepared_scan(
        &mut self,
        shape: &Shape<'_, '_>,
        planning: &super::super::super::Planning,
        block: &Blocks,
        phases: &BTreeMap<u32, Result<Phase, Missing>>,
        routes: &BTreeMap<u32, Result<Route, Missing>>,
        probes: &BTreeMap<u32, Result<Probe, Missing>>,
        links: &BTreeMap<u32, Result<links::Chain, Missing>>,
    ) {
        self.prepared_scan = (|| {
            let phase = phases.get(&block.full)?.as_ref().ok()?;
            let route = routes.get(&phase.seek)?.as_ref().ok()?;
            let Loop::Tail(body) = &shape.plan().iterations()[block.full as usize] else {
                return None;
            };
            let init = body.initialize();
            let fields = shape.pack(body.seed(), init)?;
            let source = shape.plan().inputs().get(self.port)?;
            if fields.len() != 12
                || route.reserve != phase.maximum
                || route.port != self.port
                || route.public != source.value()
                || shape.borrowed_row(fields[0], init) != Some(source.value())
                || !route.scopes.iter().all(|scope| {
                    probes.get(&scope.source).and_then(|probe| probe.as_ref().ok())
                        .and_then(|probe| links.get(&probe.search))
                        .is_some_and(Result::is_ok)
                })
            {
                return None;
            }
            shape.tail_geometry(block.full, body)?;
            let Term::Scalar(Branch::Jump(stop)) = shape.term(body.exit()) else {
                return None;
            };
            Some(PreparedScan {
                layout: self.layout,
                port: self.port,
                iteration: block.full,
                initialize: init,
                header: body.header(),
                stop,
                seed: body.seed(),
                carrier: body.carrier(),
                result: body.result(),
                maximum: phase.maximum,
                symbols: phase.symbols(self.layout.window)?,
                sample: super::counts::sample(shape, planning, block.block, route.public)
                    .or_else(|| { eprintln!("compact-stage: sample declined"); None })?,
                token_limit: phase.cap,
                overrun: phase.maximum_overrun,
                queries: queries::derive(shape, phase, route, probes).or_else(|| { eprintln!("compact-stage: decisions declined"); None }),
            })
        })();
    }

    pub(in super::super::super) fn packet_headers(&self) -> impl Iterator<Item = (u32, (usize, HistoryLayout))> + '_ {
        self.fills.values().map(|fill| (fill.header, (fill.port, self.layout)))
    }
}

impl History {
    fn include(&mut self, update: Update) {
        self.fills.insert(update.id);
        self.epoch = self
            .epoch
            .take()
            .zip(update.replay)
            .filter(|(history, fill)| {
                history.port == fill.port && history.fills.values().all(|prior| prior.same_keys(fill))
            })
            .map(|(mut history, fill)| {
                history.fills.insert(update.id, fill);
                history
            });
    }
}

fn fields(shape: &Shape<'_, '_>, values: &[Value], frame: Value) -> bool {
    values
        .iter()
        .enumerate()
        .all(|(i, &v)| project(shape, v) == Some((frame, i)))
}
fn lanes(shape: &Shape<'_, '_>, values: &[Value], body: &Tail, start: u32) -> bool {
    values
        .iter()
        .zip(start..)
        .all(|(&v, i)| shape.lane(body.carrier(), v) == Some(i))
}

pub(in super::super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    blocks: &BTreeMap<u32, Result<Blocks, Missing>>,
    routes: &BTreeMap<u32, Result<Route, Missing>>,
    phases: &BTreeMap<u32, Result<Phase, Missing>>,
    probes: &BTreeMap<u32, Result<Probe, Missing>>,
    fills: &BTreeMap<u32, Fill>,
) -> BTreeMap<u32, Result<History, Missing>> {
    let check = Check {
        shape: rows.shape,
        rows,
        guards,
    };
    blocks
        .iter()
        .filter_map(|(&id, b)| {
            let b = b.as_ref().ok()?;
            Some((id, check.history(id, b, routes, phases, probes, fills)))
        })
        .collect()
}

impl Check<'_, '_> {
    fn history(
        &self,
        id: u32,
        b: &Blocks,
        routes: &BTreeMap<u32, Result<Route, Missing>>,
        phases: &BTreeMap<u32, Result<Phase, Missing>>,
        probes: &BTreeMap<u32, Result<Probe, Missing>>,
        fills: &BTreeMap<u32, Fill>,
    ) -> Result<History, Missing> {
        let shape = self.shape;
        let bad = (
            b.reset.site,
            "the sliding history must have an initialized seed and a monotone frontier",
        );
        let outer = self.tail(id).ok_or(bad)?;
        let block = self.tail(b.block).ok_or(bad)?;
        let initial = shape.pack(outer.seed(), outer.initialize()).ok_or(bad)?;
        let (layout, seed, slots) = updates::seed(shape, outer, initial).ok_or((
            outer.initialize(),
            "expected seeded heads, zero links and the first live frontier",
        ))?;
        let next = shape.pack(outer.next(), outer.latch()).ok_or(bad)?;
        let start = shape.pack(block.seed(), block.initialize()).ok_or(bad)?;
        let again = shape.pack(block.next(), block.latch()).ok_or(bad)?;
        let returned = shape.pack(block.returned(), block.finish()).ok_or(bad)?;
        if !fields(shape, &next[4..7], block.result())
            || !lanes(shape, &start[1..4], outer, 4)
            || !fields(shape, &again[1..4], b.result)
            || !fields(shape, &returned[..3], b.result)
        {
            return Err(bad);
        }
        let mut proof = History {
            layout,
            port: b.port,
            public: shape.plan().inputs()[b.port].value(),
            seed,
            fills: BTreeSet::new(),
            links: BTreeMap::new(),
            epoch: slots.map(|seed_writes| EpochHistory {
                layout,
                port: b.port,
                seed_writes,
                fills: BTreeMap::new(),
                prepared_scan: None,
            }),
        };
        let first = self.tail(b.full).ok_or(bad)?;
        let update = self.preparation(layout, fills, block, b.ready, first.initialize(), None)?;
        proof.include(update);
        for phase in [b.full, b.tail] {
            let p = phases
                .get(&phase)
                .and_then(|r| r.as_ref().ok())
                .ok_or(bad)?;
            let r = routes
                .get(&p.seek)
                .and_then(|r| r.as_ref().ok())
                .ok_or(bad)?;
            let body = self.tail(phase).ok_or(bad)?;
            let start = shape.pack(body.seed(), body.initialize()).ok_or(bad)?;
            let (_, _, [_, (miss, no)]) = shape.conditional_copies(p.result, p.count).ok_or(bad)?;
            let empty = shape.pack(miss, no).ok_or(bad)?;
            let seek = self.tail(p.seek).ok_or(bad)?;
            let args = shape.pack(seek.seed(), seek.initialize()).ok_or(bad)?;
            let carried = shape.pack(seek.next(), seek.latch()).ok_or(bad)?;
            if !fields(shape, &start[1..4], b.ready)
                || !lanes(shape, &empty[..3], body, 1)
                || shape.lane(body.carrier(), args[1]) != Some(2)
                || !shape.invariant_lane(seek, 1)
            {
                return Err(bad);
            }
            proof.links.insert(p.seek, carried[1]);
            let mut parent = body;
            for scope in r.scopes.iter().skip(1) {
                let lazy = self.tail(scope.source).ok_or(bad)?;
                let args = shape.pack(lazy.seed(), lazy.initialize()).ok_or(bad)?;
                let next = shape.pack(lazy.next(), lazy.latch()).ok_or(bad)?;
                let probe = probes
                    .get(&scope.source)
                    .and_then(|r| r.as_ref().ok())
                    .ok_or(bad)?;
                let bad = (
                    lazy.latch(),
                    "a deferred probe and its accepted result must carry the same latest history",
                );
                if !lanes(shape, &args[1..4], parent, 1) {
                    return Err(bad);
                }
                let (result, at) = shape.identity_before(lazy.returned(), lazy.finish(), None);
                let link = if args.len() == 13 {
                    let (_, defer) = branches(shape, scope.source)
                        .find(|(edge, _)| shape.true_edge_precedes(*edge, lazy.latch()))
                        .ok_or(bad)?;
                    let (_, [_, (accept, end)]) =
                        shape.values_selected_by(result, defer, at).ok_or(bad)?;
                    let out = shape.pack(accept, end).ok_or(bad)?;
                    if !lanes(shape, &next[1..4], lazy, 1) || !lanes(shape, &out[..3], lazy, 1) {
                        return Err(bad);
                    }
                    next[2]
                } else {
                    let (record, 3) = project(shape, next[10]).ok_or(bad)? else {
                        return Err(bad);
                    };
                    let (state, 6) = project(shape, next[7]).ok_or(bad)? else {
                        return Err(bad);
                    };
                    let out = shape.pack(result, at).ok_or(bad)?;
                    let (_, defer) = branches(shape, scope.source)
                        .find(|(edge, _)| shape.true_edge_precedes(*edge, lazy.latch()))
                        .ok_or(bad)?;
                    let (_, [(fresh, used), _]) = shape
                        .values_selected_by(state, defer, shape.site(next[7]).ok_or(bad)?)
                        .ok_or(bad)?;
                    let step = shape.pack(fresh, used).ok_or(bad)?;
                    if !fields(shape, &out[..3], record)
                        || !fields(shape, &step[..3], record)
                        || !fields(shape, &next[1..4], state)
                    {
                        return Err(bad);
                    }
                    let (_, _, [(live, yes), (bypass, no)]) = shape
                        .conditional_copies(record, shape.site(next[10]).ok_or(bad)?)
                        .ok_or(bad)?;
                    let empty = shape.pack(bypass, no).ok_or(bad)?;
                    let (_, _, [(hit, at), (miss, other)]) =
                        shape.conditional_copies(live, yes).ok_or(bad)?;
                    let good = shape.pack(hit, at).ok_or(bad)?;
                    let stale = shape.pack(miss, other).ok_or(bad)?;
                    let (ready, 0) = project(shape, good[0]).ok_or(bad)? else {
                        return Err(bad);
                    };
                    if !lanes(shape, &empty[..3], lazy, 1)
                        || !fields(shape, &good[..3], ready)
                        || !fields(shape, &stale[..3], ready)
                    {
                        return Err(bad);
                    }
                    let update = self.preparation(
                        layout,
                        fills,
                        lazy,
                        ready,
                        shape.site(good[0]).ok_or(bad)?,
                        Some(probe.position),
                    )?;
                    proof.include(update);
                    good[1]
                };
                proof.links.insert(scope.source, link);
                parent = lazy;
            }
        }
        Ok(proof)
    }

    fn preparation(
        &self,
        layout: HistoryLayout,
        fills: &BTreeMap<u32, Fill>,
        parent: &Tail,
        ready: Value,
        at: Site,
        look: Option<Value>,
    ) -> Result<Update, Missing> {
        let shape = self.shape;
        let bad = (
            at,
            "the prepared frame must advance the same history or preserve all three lanes",
        );
        let (edge, _, [(result, hit), (same, no)]) =
            shape.conditional_copies(ready, at).ok_or(bad)?;
        let prior = shape.pack(same, no).ok_or(bad)?;
        let (&id, fill) = fills
            .iter()
            .find(|(id, _)| self.tail(**id).is_some_and(|body| body.result() == result))
            .ok_or(bad)?;
        let call = self.tail(id).ok_or(bad)?;
        let init = call.initialize();
        let args = shape.pack(call.seed(), init).ok_or(bad)?;
        let update = self.update(id, fill, layout)?;
        if call.parent() != shape.scope(parent.header())
            || prior != update.seed
            || !lanes(shape, prior, parent, 1)
            || !shape.true_edge_precedes(edge, init)
            || !shape.definition_precedes(call.exit(), hit)
            || look.is_some_and(|position| {
                args[4] != position || shape.lane(parent.carrier(), args[5]) != Some(9)
            })
        {
            return Err(bad);
        }
        Ok(update)
    }
}
