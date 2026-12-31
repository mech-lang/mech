use super::super::{flow::Flow, layout::Layout, recipes::Recipe};
use super::{bounded::refuse, provenance::LoopSites};
use crate::native_artifact::NativeCompileError;
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeCollectionPrimitive as Op, NativeIterationAction as Action,
    NativeProgramArtifactPlan as Plan, NativeScalarAggregateAction as Aggregate, NativeTailLoop,
};
use std::collections::{BTreeSet, VecDeque};

type Lane = (u32, usize);
#[derive(Clone, Default, Eq, PartialEq)]
struct State {
    owned: BTreeSet<Lane>,
    current: BTreeSet<Lane>,
    // Sets of possible per-traversal counts. A join can carry both zero and one.
    spans: u8,
    // Union of possible phases; a rule must hold for every incoming path.
    phases: u8,
}
const BEFORE: u8 = 1;
const INSIDE: u8 = 2;
const AFTER: u8 = 4;
const NO_SPAN: u8 = 1;
const ONE_SPAN: u8 = 2;

impl State {
    fn meet(&mut self, other: &Self) -> bool {
        let before = (
            self.owned.len(),
            self.current.len(),
            self.spans,
            self.phases,
        );
        self.owned.retain(|l| other.owned.contains(l));
        self.current.retain(|l| other.current.contains(l));
        self.spans |= other.spans;
        self.phases |= other.phases;
        before
            != (
                self.owned.len(),
                self.current.len(),
                self.spans,
                self.phases,
            )
    }
    fn transport(&mut self, output: u32, lanes: &[usize], source: impl Fn(usize) -> Option<Lane>) {
        let moves: Vec<_> = lanes
            .iter()
            .map(|&lane| {
                let src = source(lane);
                (
                    lane,
                    src.is_some_and(|s| self.owned.contains(&s)),
                    src.is_some_and(|s| self.current.contains(&s)),
                )
            })
            .collect();
        for (lane, owned, current) in moves {
            let l = (output, lane);
            self.owned.remove(&l);
            self.current.remove(&l);
            if owned {
                self.owned.insert(l);
            }
            if current {
                self.current.insert(l);
            }
        }
    }
}
pub(super) fn check(
    plan: &Plan,
    flow: &Flow,
    layout: &Layout,
    actions: &[Recipe],
    tail: &NativeTailLoop,
    sites: &LoopSites,
    prefix_port: Option<usize>,
    fixed_growth: &[(usize, u64)],
) -> Result<[u64; 2], NativeCompileError> {
    let mut states = vec![None; actions.len()];
    let mut initial = State {
        spans: NO_SPAN,
        phases: BEFORE,
        ..Default::default()
    };
    if let Some(port) = prefix_port {
        let value = plan.inputs()[port].value().get();
        let [owner] = layout.ty(value).owners.as_slice() else {
            return Err(refuse(
                plan,
                flow.entry,
                "prefix requires one byte owner lane",
            ));
        };
        initial.current.insert((value, *owner));
    }
    states[flow.entry] = Some(initial);
    let mut todo = VecDeque::from([flow.entry]);
    let mut carrier_lane = None;
    while let Some(s) = todo.pop_front() {
        let mut st = states[s].clone().unwrap();
        let err = |r| refuse(plan, s, r);
        let lanes = |v: u32| layout.ty(v).owners.as_slice();
        match &actions[s] {
            Recipe::Aggregate(Aggregate::Copy { source, output }) => {
                st.transport(output.get(), lanes(output.get()), |l| {
                    Some((source.get(), l))
                })
            }
            Recipe::Aggregate(Aggregate::Pack { output, words }) => {
                st.transport(output.get(), lanes(output.get()), |l| {
                    match words.get(l)? {
                        Word::Field(v, i) => Some((v.get(), *i)),
                        _ => None,
                    }
                })
            }
            Recipe::Aggregate(Aggregate::Project {
                source,
                output,
                offset,
                ..
            }) => st.transport(output.get(), lanes(output.get()), |l| {
                Some((source.get(), offset + l))
            }),
            // The bounded classifier checked the element kind and the two
            // open axes. Preserve both a loan and a stale alias as such.
            Recipe::Buffer {
                operation: Op::MatrixConversion,
                operands,
                output,
            } => {
                let [source] = operands.as_ref() else {
                    return Err(err("bounded row view requires one source"));
                };
                st.transport(output.get(), lanes(output.get()), |l| {
                    Some((source.get(), l))
                });
            }
            Recipe::Buffer {
                operands,
                output,
                operation,
            } => {
                let inside = plan.blocks()[s].iteration() == Some(sites.iteration);
                if (inside && st.phases != INSIDE) || (!inside && st.phases & INSIDE != 0) {
                    return Err(err("mutation crosses its certified execution phase"));
                }
                let mut owned = true;
                if Some(s as u32) != sites.constructor() {
                    let [lane] = lanes(operands[0].get()) else {
                        return Err(err("bounded append requires one U8 owner lane"));
                    };
                    let src = (operands[0].get(), *lane);
                    if !st.current.contains(&src)
                        || (prefix_port.is_none() && !st.owned.contains(&src))
                    {
                        return Err(err("mutation must extend the current owned accumulator"));
                    }
                    if *operation == Op::SequenceReserve {
                        owned = st.owned.contains(&src);
                    }
                }
                if sites.spans.contains(&(s as u32)) {
                    if st.phases != INSIDE || st.spans != NO_SPAN {
                        return Err(err("multiple payload spans on a traversal path"));
                    }
                    st.spans = ONE_SPAN;
                }
                let [l] = lanes(output.get()) else {
                    return Err(err("bounded mutation result lacks a U8 owner lane"));
                };
                st.current.clear();
                st.current.insert((output.get(), *l));
                st.owned.remove(&(output.get(), *l));
                if owned {
                    st.owned.insert((output.get(), *l));
                }
            }
            _ => {}
        }
        match plan.blocks()[s].action() {
            action @ (Action::Initialize { .. } | Action::Latch { .. }) => {
                let init = matches!(action, Action::Initialize { .. });
                let src = if init { tail.seed() } else { tail.next() }.get();
                if (init && st.phases != BEFORE) || (!init && st.phases != INSIDE) {
                    return Err(err("unexpected initialization or latch phase"));
                }
                if !init && st.spans != ONE_SPAN {
                    return Err(err(
                        "continuing traversal must append exactly one payload span",
                    ));
                }
                if init {
                    let mut current = lanes(src)
                        .iter()
                        .filter(|&&l| st.current.contains(&(src, l)));
                    carrier_lane = current.next().copied();
                    if carrier_lane.is_none() || current.next().is_some() {
                        return Err(err("tail seed must carry exactly one current accumulator"));
                    }
                }
                if !carrier_lane.is_some_and(|l| {
                    st.current.contains(&(src, l))
                        && ((init && prefix_port.is_some()) || st.owned.contains(&(src, l)))
                }) {
                    return Err(err("tail backedge must carry the latest owned accumulator"));
                }
                let dst = tail.carrier().get();
                st.transport(dst, lanes(dst), |l| Some((src, l)));
                st.spans = NO_SPAN;
                st.phases = INSIDE;
            }
            _ => {}
        }
        if s == tail.finish() as usize {
            if st.phases != INSIDE || st.spans != ONE_SPAN {
                return Err(err("normal traversal must append exactly one payload span"));
            }
            st.phases = AFTER;
        }
        if flow.complete[s] {
            if st.phases & INSIDE != 0 || (prefix_port.is_none() && st.phases != AFTER) {
                return Err(err(
                    "bounded result must follow the certified traversal finish",
                ));
            }
            let result = flow.outputs[0];
            let [l] = lanes(result) else {
                return Err(err("bounded result requires one byte owner"));
            };
            if !st.owned.contains(&(result, *l)) || !st.current.contains(&(result, *l)) {
                return Err(err(
                    "bounded result must publish the latest owned accumulator",
                ));
            }
        }
        for &child in &flow.successors[s] {
            if let Some(old) = &mut states[child] {
                if old.meet(&st) {
                    todo.push_back(child)
                }
            } else {
                states[child] = Some(st.clone());
                todo.push_back(child)
            }
        }
    }
    // A growth site contributes once to each region in which it can execute.
    // Count after convergence so revisiting a block never double-counts a site.
    let mut growth = [0u64; 2];
    for &(site, bytes) in fixed_growth {
        let phases = states[site].as_ref().expect("reachable mutation").phases;
        for (total, region) in growth.iter_mut().zip([BEFORE | AFTER, INSIDE]) {
            if phases & region != 0 {
                *total = total
                    .checked_add(bytes)
                    .ok_or_else(|| refuse(plan, site, "fixed accumulator growth overflow"))?;
            }
        }
    }
    Ok(growth)
}
