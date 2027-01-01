//! Entry-bounded, checked U64 countdowns independent of append traversal.
use super::{
    super::{
        layout::{Layout, LayoutKind, Type},
        recipes::Recipe,
    },
    admission::LayoutDomain,
    extent::{self, Goal, Origin, Refusal, Trace},
};
use crate::native_artifact::program::compact_invocation::collection_work::Atom;
use mech_core::ValueData;
use mech_engine::native_artifact::{
    NativeControlLoop as Loop, NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeIterationValueScope as Scope, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as Value, NativeProgramFacts as Facts,
    NativeScalarOp as Op, NativeTailLoop,
};
use std::collections::{BTreeMap, BTreeSet};

type Graph = BTreeMap<u32, Vec<u32>>;
type Conditions = BTreeMap<u32, bool>;

#[derive(Clone, Debug)]
pub(in crate::native_artifact::program::compact) struct Countdown {
    pub iteration: u32,
    pub seed: Atom,
    pub lane: usize,
    pub updates: BTreeSet<u32>,
}

pub(super) struct Pass<'a, 'p> {
    facts: &'a Facts<'p>,
    layout: &'a Layout,
    actions: &'a [Recipe],
    pub tail: &'p NativeTailLoop,
    id: u32,
    incoming: Graph,
    conditions: BTreeMap<u32, Conditions>,
    edges: BTreeMap<(u32, u32), Conditions>,
}

impl<'a, 'p> Pass<'a, 'p> {
    pub fn new(
        facts: &'a Facts<'p>,
        layout: &'a Layout,
        actions: &'a [Recipe],
        id: u32,
        graph: &Graph,
        cuts: &BTreeSet<(u32, u32)>,
    ) -> Result<Self, Refusal> {
        let plan = facts.plan();
        let Loop::Tail(tail) = &plan.iterations()[id as usize] else {
            unreachable!("requested a Tail pass")
        };
        let header = tail.header();
        let invalid = (
            header,
            "checked countdown has inconsistent canonical Tail edges",
        );
        if graph.get(&tail.initialize()).map(Vec::as_slice) != Some(&[header])
            || graph.get(&header).map(Vec::as_slice) != Some(&[tail.body()])
            || graph.get(&tail.latch()).map(Vec::as_slice) != Some(&[header])
            || graph.get(&tail.finish()).map(Vec::as_slice) != Some(&[tail.exit()])
            || facts
                .predecessors(header)
                .map_err(|r| (header, r))?
                .iter()
                .any(|site| *site != tail.initialize() && *site != tail.latch())
        {
            return Err(invalid);
        }
        let mut pass = Self {
            facts,
            layout,
            actions,
            tail,
            id,
            incoming: graph.keys().map(|&site| (site, Vec::new())).collect(),
            conditions: BTreeMap::from([(plan.entry(), BTreeMap::new())]),
            edges: BTreeMap::new(),
        };
        for (&site, next) in graph {
            let edges = pass.branch_conditions(site);
            for &target in next {
                if cuts.contains(&(site, target)) {
                    continue;
                }
                pass.incoming.get_mut(&target).ok_or(invalid)?.push(site);
                if let Some(conditions) = edges.get(&target) {
                    pass.edges.insert((site, target), conditions.clone());
                }
            }
        }
        let mut degree: BTreeMap<_, _> = pass
            .incoming
            .iter()
            .map(|(&site, from)| (site, from.len()))
            .collect();
        let mut ready: Vec<_> = degree
            .iter()
            .filter_map(|(&site, &n)| (n == 0).then_some(site))
            .collect();
        let mut visited = 0;
        while let Some(site) = ready.pop() {
            visited += 1;
            for &next in &graph[&site] {
                if cuts.contains(&(site, next)) {
                    continue;
                }
                if let Some(mut known) = pass.conditions.get(&site).cloned()
                    && pass.edges.get(&(site, next)).is_none_or(|edge| {
                        if conflicts(&known, edge) {
                            return false;
                        }
                        known.extend(edge);
                        true
                    })
                {
                    pass.conditions
                        .entry(next)
                        .and_modify(|old| old.retain(|k, v| known.get(k) == Some(v)))
                        .or_insert(known);
                }
                let remaining = degree.get_mut(&next).expect("canonical target");
                *remaining -= 1;
                if *remaining == 0 {
                    ready.push(next);
                }
            }
        }
        if visited != graph.len() || !pass.conditions.contains_key(&tail.latch()) {
            return Err((
                header,
                "checked countdown has no certified acyclic latch path",
            ));
        }
        Ok(pass)
    }

    fn constant(&self, value: Value) -> Option<&ValueData> {
        self.facts
            .plan()
            .constants()
            .iter()
            .find(|c| c.value() == value)
            .map(|c| c.constant().data())
    }

    fn branch_conditions(&self, site: u32) -> BTreeMap<u32, Conditions> {
        let (value, yes, no, truth) = match self.facts.plan().blocks()[site as usize].terminator() {
            Term::Scalar(Branch::Branch { condition, yes, no }) => (condition, yes, no, true),
            Term::Scalar(Branch::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => match (self.constant(left), self.constant(right)) {
                (_, Some(ValueData::Bool(b))) => (left, yes, no, *b),
                (Some(ValueData::Bool(b)), _) => (right, yes, no, *b),
                _ => return BTreeMap::new(),
            },
            _ => return BTreeMap::new(),
        };
        if yes == no {
            return BTreeMap::new();
        }
        [(yes, truth), (no, !truth)]
            .into_iter()
            .map(|(target, truth)| (target, self.boolean_facts(value, truth)))
            .collect()
    }

    fn boolean_facts(&self, value: Value, truth: bool) -> Conditions {
        let plan = self.facts.plan();
        let mut result = Conditions::new();
        let mut pending = vec![(value, truth)];
        while let Some((value, truth)) = pending.pop() {
            let key = value.get();
            let Scope::Immutable { iteration } = plan.value_scopes()[key as usize] else {
                continue;
            };
            if iteration.is_some_and(|id| id != self.id) || result.contains_key(&key) {
                continue;
            }
            result.insert(key, truth);
            let Ok([def]) = self.facts.definition_sites(key) else {
                continue;
            };
            let Some(site) = def.site() else { continue };
            match plan.blocks()[site as usize].action() {
                Action::Scalar(Scalar::Copy { source, .. }) => pending.push((*source, truth)),
                Action::Scalar(Scalar::Primitive { op, operands, .. }) => {
                    match (*op, operands.as_ref()) {
                        (Op::BoolNot, [v]) => pending.push((*v, !truth)),
                        (Op::BoolAnd, [a, b]) if truth => pending.extend([(*a, true), (*b, true)]),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        result
    }

    fn reaching(&self, value: u32, frontier: u32) -> Option<BTreeSet<u32>> {
        let mut required = self.conditions.get(&frontier)?.clone();
        let latch = &self.conditions[&self.tail.latch()];
        if conflicts(&required, latch) {
            return None;
        }
        required.extend(latch);
        let producers: BTreeSet<_> = self
            .facts
            .definition_sites(value)
            .ok()?
            .iter()
            .filter_map(|def| def.site())
            .collect();
        let mut found = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut pending = vec![(None, frontier)];
        while let Some((site, next)) = pending.pop() {
            if let Some(site) = site {
                if self
                    .edges
                    .get(&(site, next))
                    .is_some_and(|edge| conflicts(&required, edge))
                    || self
                        .conditions
                        .get(&site)
                        .is_none_or(|known| conflicts(&required, known))
                {
                    continue;
                }
                if !seen.insert(site) {
                    continue;
                }
                if producers.contains(&site) {
                    found.insert(site);
                    continue;
                }
            }
            let here = site.unwrap_or(frontier);
            let predecessors = self.incoming.get(&here)?;
            if predecessors.is_empty() {
                return None;
            }
            pending.extend(predecessors.iter().map(|&p| (Some(p), here)));
        }
        (!found.is_empty()).then_some(found)
    }

    fn proves(
        &self,
        start: Trace,
        frontier: u32,
        carrier: Trace,
        decrease: bool,
        updates: &mut BTreeSet<u32>,
    ) -> bool {
        let mut explored = BTreeSet::new();
        let mut pending = vec![(start, frontier, decrease)];
        let plan = self.facts.plan();
        while let Some((lane, frontier, decrease)) = pending.pop() {
            if !explored.insert((lane, frontier, decrease)) {
                continue;
            }
            if lane == carrier {
                if decrease {
                    return false;
                }
                continue;
            }
            let Some(sites) = self.reaching(lane.value, frontier) else {
                return false;
            };
            for site in sites {
                if let Some(source) = lane.transport(&self.actions[site as usize]) {
                    pending.push((source, site, decrease));
                    continue;
                }
                if decrease
                    && lane.lane == 0
                    && lane.width == 1
                    && plan.blocks()[site as usize].iteration() == Some(self.id)
                    && let Action::Scalar(Scalar::Primitive {
                        op: Op::U64Sub,
                        operands,
                        output,
                    }) = plan.blocks()[site as usize].action()
                    && let [from, stride] = operands.as_ref()
                    && output.get() == lane.value
                    && extent::trace_from(
                        self.facts,
                        self.layout,
                        Trace {
                            value: stride.get(),
                            ..lane
                        },
                        site,
                        LayoutDomain::UnsignedRows,
                    ) == Ok(Origin::Entry(Atom::Literal(1)))
                {
                    updates.insert(site);
                    pending.push((
                        Trace {
                            value: from.get(),
                            ..lane
                        },
                        site,
                        false,
                    ));
                } else {
                    return false;
                }
            }
        }
        true
    }

    fn carrier_trace(&self, lane: usize) -> Trace {
        Trace {
            value: self.tail.carrier().get(),
            lane,
            width: 1,
            goal: Goal::Endpoint,
        }
    }

    fn updates(&self, carrier: Trace) -> Option<BTreeSet<u32>> {
        let mut updates = BTreeSet::new();
        (self.proves(
            Trace {
                value: self.tail.next().get(),
                ..carrier
            },
            self.tail.latch(),
            carrier,
            true,
            &mut updates,
        ) && !updates.is_empty())
        .then_some(updates)
    }

    pub fn prove(&self) -> Result<Countdown, Refusal> {
        let mut missing = (
            self.tail.latch(),
            "checked Tail requires a carried U64 lane that decrements exactly once on every successful latch",
        );
        let mut lanes = Vec::new();
        unsigned_lanes(self.layout.ty(self.tail.carrier().get()), 0, &mut lanes);
        for lane in lanes {
            if let Some(updates) = self.updates(self.carrier_trace(lane)) {
                if let Some(seed) = resolve_seed(self.facts, self.layout, self.tail, lane) {
                    return Ok(Countdown {
                        iteration: self.id,
                        seed,
                        lane,
                        updates,
                    });
                }
                missing = (
                    self.tail.initialize(),
                    "checked Tail rank seed must be a literal, entry U64 or entry row length",
                );
            }
        }
        Err(missing)
    }

    pub fn inventory(&self) -> serde_json::Value {
        use serde_json::json;
        let mut local = false;
        let lanes: Vec<_> = seed_lanes(self.facts, self.layout, self.tail)
            .into_iter()
            .map(|(lane, seed)| {
                let carrier = self.carrier_trace(lane);
                let updates = self.updates(carrier);
                local |= updates.is_some();
                json!({
                    "lane": lane, "entry_seed": seed.map(Atom::words),
                    "checked_update_sites": updates,
                    "reaching_latch_origins": self.latch_origins(carrier),
                })
            })
            .collect();
        let missing = self
            .prove()
            .err()
            .map(|(site, reason)| json!({"site":site,"reason":reason}));
        json!({"local_progress":local,"first_missing":missing,"lanes":lanes})
    }

    fn latch_origins(&self, carrier: Trace) -> BTreeMap<u32, String> {
        let plan = self.facts.plan();
        let mut result = BTreeMap::new();
        let mut pending = vec![(
            Trace {
                value: self.tail.next().get(),
                ..carrier
            },
            self.tail.latch(),
        )];
        let mut seen = BTreeSet::new();
        while let Some((trace, frontier)) = pending.pop() {
            if !seen.insert((trace, frontier)) {
                continue;
            }
            if trace == carrier {
                result.insert(self.tail.header(), "unchanged carrier lane".into());
            } else if let Some(sites) = self.reaching(trace.value, frontier) {
                for site in sites {
                    if let Some(source) = trace.transport(&self.actions[site as usize]) {
                        pending.push((source, site));
                    } else {
                        result.insert(site, format!("{:?}", plan.blocks()[site as usize].action()));
                    }
                }
            } else {
                result.insert(
                    frontier,
                    format!("no local reaching definition for value {}", trace.value),
                );
            }
        }
        result
    }

    pub fn invariant(&self, carrier: Trace) -> Option<Trace> {
        if carrier.value != self.tail.carrier().get() {
            return None;
        }
        let next = Trace {
            value: self.tail.next().get(),
            ..carrier
        };
        let seed = Trace {
            value: self.tail.seed().get(),
            ..carrier
        };
        if self.proves(
            next,
            self.tail.latch(),
            carrier,
            false,
            &mut BTreeSet::new(),
        ) {
            return Some(seed);
        }
        let entry = |key, site| match extent::trace_from(
            self.facts,
            self.layout,
            key,
            site,
            LayoutDomain::UnsignedRows,
        ) {
            Ok(Origin::Entry(atom)) => Some(atom),
            _ => None,
        };
        let original = entry(seed, self.tail.initialize())?;
        (entry(next, self.tail.latch()) == Some(original)).then_some(seed)
    }
}

fn conflicts(a: &Conditions, b: &Conditions) -> bool {
    a.iter()
        .any(|(key, value)| b.get(key).is_some_and(|other| other != value))
}

pub(super) fn seed_lanes(
    facts: &Facts<'_>,
    layout: &Layout,
    tail: &NativeTailLoop,
) -> Vec<(usize, Option<Atom>)> {
    let mut lanes = Vec::new();
    unsigned_lanes(layout.ty(tail.carrier().get()), 0, &mut lanes);
    lanes
        .into_iter()
        .map(|lane| (lane, resolve_seed(facts, layout, tail, lane)))
        .collect()
}

fn resolve_seed(
    facts: &Facts<'_>,
    layout: &Layout,
    tail: &NativeTailLoop,
    lane: usize,
) -> Option<Atom> {
    let trace = Trace {
        value: tail.seed().get(),
        lane,
        width: 1,
        goal: Goal::Endpoint,
    };
    match extent::trace_from(
        facts,
        layout,
        trace,
        tail.initialize(),
        LayoutDomain::UnsignedRows,
    ) {
        Ok(Origin::Entry(seed)) => Some(seed),
        _ => None,
    }
}

fn unsigned_lanes(ty: &Type, offset: usize, lanes: &mut Vec<usize>) {
    match &ty.kind {
        LayoutKind::Scalar {
            bytes: 8,
            signed: false,
            float: false,
        } => lanes.push(offset),
        LayoutKind::Product(fields) => {
            for field in fields {
                unsigned_lanes(&field.ty, offset + field.offset, lanes);
            }
        }
        _ => {}
    }
}
