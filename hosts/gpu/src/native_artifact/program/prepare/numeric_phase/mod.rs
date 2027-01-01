//! Whole nested Tail inventory for one native numeric phase.
//! This uses canonical loop ancestry and the actual CFG, without source names.
//! Every declared backedge is cut for per-traversal validation; any remaining
//! cycle, unsupported child, activation, or external edge declines the phase.
//! Proved synchronous collection summaries retain their exact cold entry.
use mech_engine::native_artifact::NativeScalarOp;
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeControlLoop, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativePreparedLibraryCall, NativeProgramArtifactPlan as Plan,
    NativeProgramFacts, NativeScalarAggregates, NativeScalarKind, NativeTailLoop,
};
use std::collections::{BTreeMap, BTreeSet};
mod atoms;
mod bounds;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod captured_windows;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod clipped_progress;
mod cold;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod complete_columns;
pub(in crate::native_artifact) mod fixed_state;
pub(in crate::native_artifact) mod flow;
pub(in crate::native_artifact) use fixed_state::{StateTrips, fixed_state_trips};
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) use fixed_state::{VectorWrite, overwrites_vector};
mod homes;
mod intervals;
pub(in crate::native_artifact) mod map_banks;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod post_write;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod pointwise;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod projection_consumers;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod paired_maps;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod masks;
pub(in crate::native_artifact) mod matrix_maps;
mod reductions;
mod schedule;
pub(in crate::native_artifact) use reductions::{Fold, FoldBudget, Reduction};
mod words;
pub(in crate::native_artifact) use bounds::Bound;
#[cfg(feature = "canonical-native-program")]
mod countdown;
pub(in crate::native_artifact) use cold::Child as ColdChild;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) use countdown::unit_append_countdown;
pub(in crate::native_artifact) use homes::boundary_work;
pub(in crate::native_artifact) use schedule::Schedule;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::native_artifact) enum Coverage {
    Complete,
    ScalarCold,
    Intervals,
    Fueled,
    /// Current-funded Tail descendants with exact exits before non-Tail work.
    Hybrid,
}

/// Candidate source comparison. A bounded-trip proof must additionally prove
/// recurrence, entry seed, the selected edge and an invariant opposite operand.
/// Merely identifying this coordinate never removes a source check.
#[derive(Debug)]
pub(in crate::native_artifact) struct Guard {
    pub site: usize,
    pub predicate: u32,
    pub field: usize,
    /// The compared value is the current field plus this checked constant.
    /// Wrapping affine comparisons do not establish an ordered upper bound.
    pub offset: u64,
    pub other: u32,
    pub op: NativeScalarOp,
    pub yes: u32,
    pub no: u32,
}

#[derive(Debug)]
pub(in crate::native_artifact) struct Loop {
    pub iteration: u32,
    pub header: usize,
    pub latch: usize,
    pub initialize: usize,
    pub finish: usize,
    pub exit: usize,
    pub parent: Option<u32>,
    pub sites: Vec<usize>,
}

#[derive(Debug)]
pub(in crate::native_artifact) struct Forest {
    pub loops: Vec<Loop>,
    pub reductions: Vec<Reduction>,
    pub maps: Vec<matrix_maps::MatrixMap>,
    pub cold: Vec<ColdChild>,
    pub sites: BTreeSet<usize>,
    /// A current traversal order, cutting each declared latch backedge.
    pub order: Vec<usize>,
    /// Actual native exits; unlike a summary, these have no native successor.
    pub stops: BTreeSet<usize>,
    /// The complete root traversal paid before a partial interval starts.
    pub prepaid_sites: BTreeSet<usize>,
    pub checked_children: bool,
}

impl Forest {
    pub(in crate::native_artifact) fn candidate_guards(
        &self,
        facts: &NativeProgramFacts<'_>,
        frames: &NativeBufferFrames,
        aggregates: &NativeScalarAggregates,
    ) -> Vec<(u32, Vec<Guard>)> {
        let plan = facts.plan();
        let resolver = atoms::Resolver {
            plan,
            facts,
            frames,
            aggregates,
            forest: self,
        };
        self.loops
            .iter()
            .map(|loop_| {
                let NativeControlLoop::Tail(tail) = &plan.iterations()[loop_.iteration as usize]
                else {
                    unreachable!("Tail forest")
                };
                let words = words::Words {
                    plan,
                    facts,
                    frames,
                    aggregates,
                    tail,
                    iteration: loop_.iteration,
                };
                let guards = loop_
                    .sites
                    .iter()
                    .flat_map(|&site| {
                        let operands = match plan.blocks()[site].terminator() {
                            Term::Scalar(Branch::Branch { condition, .. }) => vec![condition],
                            Term::Scalar(Branch::LiteralBranch { left, right, .. }) => {
                                vec![left, right]
                            }
                            _ => Vec::new(),
                        };
                        operands
                            .into_iter()
                            .filter_map(|condition| {
                                let (no, yes) =
                                    facts.boolean_branch_edges(site as u32, condition)?;
                                let mut predicate = condition;
                                while let Some(source) = facts.unique_identity_copy(predicate) {
                                    predicate = source;
                                }
                                let [definition] = facts.definition_sites(predicate.get()).ok()?
                                else {
                                    return None;
                                };
                                let at = definition.site()? as usize;
                                if plan.blocks()[at].iteration() != Some(loop_.iteration) {
                                    return None;
                                }
                                let Action::Scalar(Scalar::Primitive {
                                    op,
                                    operands,
                                    output,
                                }) = plan.blocks()[at].action()
                                else {
                                    return None;
                                };
                                if *output != predicate
                                    || operands.len() != 2
                                    || !matches!(
                                        op,
                                        NativeScalarOp::U64Eq
                                            | NativeScalarOp::U64Ne
                                            | NativeScalarOp::U64Lt
                                            | NativeScalarOp::U64Le
                                            | NativeScalarOp::U64Gt
                                            | NativeScalarOp::U64Ge
                                    )
                                    || plan.values()[operands[0].get() as usize].scalar_kind()
                                        != Some(NativeScalarKind::U64)
                                {
                                    return None;
                                }
                                let (field, offset) =
                                    if let Some(field) = words.carrier(operands[0].get()) {
                                        (field, 0)
                                    } else {
                                        let [definition] =
                                            facts.definition_sites(operands[0].get()).ok()?
                                        else {
                                            return None;
                                        };
                                        let at = definition.site()? as usize;
                                        if plan.blocks()[at].iteration() != Some(loop_.iteration) {
                                            return None;
                                        }
                                        let Action::Scalar(Scalar::Primitive {
                                            op: NativeScalarOp::U64Add,
                                            operands: add,
                                            output,
                                        }) = plan.blocks()[at].action()
                                        else {
                                            return None;
                                        };
                                        if *output != operands[0] || add.len() != 2 {
                                            return None;
                                        }
                                        let atoms::Atom::Constant(offset) =
                                            resolver.atom(atoms::Atom::Scalar(add[1].get()))?
                                        else {
                                            return None;
                                        };
                                        (words.carrier(add[0].get())?, offset)
                                    };
                                Some(Guard {
                                    site,
                                    predicate: predicate.get(),
                                    field,
                                    offset,
                                    other: operands[1].get(),
                                    op: *op,
                                    yes,
                                    no,
                                })
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect();
                (loop_.iteration, guards)
            })
            .collect()
    }

    /// This is an effect inventory, not permission to borrow a view. The
    /// enclosing numeric proof must still establish every array's provenance
    /// and current version. Fixed-size descendant writes use the same checked
    /// operation vocabulary and first-change factory as root writes.
    pub(in crate::native_artifact) fn validate_child_actions(
        &self,
        plan: &Plan,
        frames: &NativeBufferFrames,
        aggregates: &NativeScalarAggregates,
        calls: &[Option<NativePreparedLibraryCall>],
    ) -> Result<usize, &'static str> {
        let mut reads = 0;
        for child in self.loops.iter().skip(1) {
            for &site in &child.sites {
                if self.stops.contains(&site) {
                    continue;
                }
                if let Some(reduction) = self.reductions.iter().find(|r| r.entry as usize == site) {
                    reads += reduction.region.reads.len();
                    continue;
                }
                if let Some(map) = self.maps.iter().find(|r| r.entry as usize == site) {
                    reads += map.region.reads.len();
                    continue;
                }
                if frames.action(site).is_some() || aggregates.action(site).is_some() {
                    continue;
                }
                match plan.blocks()[site].action() {
                    Action::Scalar(Scalar::None | Scalar::Primitive { .. }) => {}
                    Action::Scalar(Scalar::Copy { source, output })
                        if plan.values()[output.get() as usize].scalar_kind().is_some()
                            || plan.values()[source.get() as usize].definition()
                                == plan.values()[output.get() as usize].definition() => {}
                    Action::LibraryCall { template, .. } => {
                        let call = calls
                            .get(site)
                            .and_then(Option::as_ref)
                            .filter(|call| call.template() == template)
                            .ok_or("numeric child lacks its exact selected factory")?;
                        if super::readonly_numeric::scalar_read(call) {
                            reads += 1;
                        } else if !call.supports_unsigned_matrix_length()
                            && !super::readonly_numeric::scalar_write(call)
                        {
                            return Err("numeric child has a mutation or unsupported effect");
                        }
                    }
                    _ => return Err("numeric child has an unsupported state action"),
                }
            }
        }
        Ok(reads)
    }

    pub(in crate::native_artifact) fn derive(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::numeric_maps::Layout,
        root: &NativeTailLoop,
    ) -> Result<Self, &'static str> {
        Self::derive_inventory(facts, numeric_maps, root, None, Coverage::Complete, false)
    }

    pub(in crate::native_artifact) fn with_cold_children(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::numeric_maps::Layout,
        root: &NativeTailLoop,
    ) -> Result<Self, &'static str> {
        Self::derive_inventory(facts, numeric_maps, root, None, Coverage::ScalarCold, false)
    }

    pub(in crate::native_artifact) fn intervals(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::numeric_maps::Layout,
        root: &NativeTailLoop,
    ) -> Result<Self, &'static str> {
        Self::derive_inventory(facts, numeric_maps, root, None, Coverage::Intervals, false)
    }

    pub(in crate::native_artifact) fn fueled(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::numeric_maps::Layout,
        root: &NativeTailLoop,
    ) -> Result<Self, &'static str> {
        Self::derive_inventory(facts, numeric_maps, root, None, Coverage::Fueled, false)
    }

    pub(in crate::native_artifact) fn hybrid(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::numeric_maps::Layout,
        root: &NativeTailLoop,
    ) -> Result<Self, &'static str> {
        Self::derive_inventory(facts, numeric_maps, root, None, Coverage::Hybrid, false)
    }

    pub fn successors(&self, plan: &Plan, site: usize) -> Vec<usize> {
        if self.stops.contains(&site) {
            Vec::new()
        } else if let Some(reduction) = self.reductions.iter().find(|r| r.entry as usize == site) {
            vec![reduction.after as usize]
        } else if let Some(map) = self.maps.iter().find(|r| r.entry as usize == site) {
            vec![map.after as usize]
        } else {
            cold::successors(&self.cold, plan, site)
        }
    }

    /// Exact synchronous source stops supplied by another same-plan proof.
    pub(super) fn guarded_intervals(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::numeric_maps::Layout,
        root: &NativeTailLoop,
        stops: BTreeSet<usize>,
    ) -> Result<Self, &'static str> {
        if stops.is_empty() {
            // A closed FSM may cover every state. Keep complete reachability,
            // finish/backedge validation and ordinary child inventory intact.
            Self::derive_inventory(facts, numeric_maps, root, None, Coverage::Complete, true)
        } else {
            Self::derive_inventory(facts, numeric_maps, root, Some(stops), Coverage::Intervals, false)
        }
    }

    /// Complete summary inventory, ending before exact ordinary terminal
    /// constructors. No descendant map/fold becomes an unproved cold child.
    pub(super) fn terminal_constructors(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::numeric_maps::Layout,
        root: &NativeTailLoop,
        stops: BTreeSet<usize>,
    ) -> Result<Self, &'static str> {
        if stops.is_empty() {
            return Err("terminal phase lacks an exact constructor stop");
        }
        Self::derive_inventory(facts, numeric_maps, root, Some(stops), Coverage::Complete, true)
    }

    fn derive_inventory(
        facts: &NativeProgramFacts<'_>,
        numeric_maps: &super::numeric_maps::Layout,
        root: &NativeTailLoop,
        guarded_stops: Option<BTreeSet<usize>>,
        mode: Coverage,
        guarded_shapes: bool,
    ) -> Result<Self, &'static str> {
        let plan = facts.plan();
        let terminal = mode == Coverage::Complete && guarded_stops.is_some();
        let root_id = plan
            .iterations()
            .iter()
            .position(|loop_| {
                matches!(loop_, NativeControlLoop::Tail(tail) if tail.header() == root.header())
            })
            .ok_or("numeric phase root is absent")? as u32;
        let mut members = BTreeSet::from([root_id]);
        let mut candidates = Vec::new();
        let mut map_candidates = Vec::new();
        if matches!(
            mode,
            Coverage::Complete | Coverage::Fueled | Coverage::Hybrid
        ) {
            // Both kinds of child belong to the same validated source inventory.
            for region in &numeric_maps.regions {
                if region.reduction.is_some() {
                    candidates.extend(Reduction::from_region(plan, region));
                } else {
                    map_candidates.extend(matrix_maps::candidate(facts, region, guarded_shapes));
                }
            }
        }
        let cold = if mode == Coverage::ScalarCold {
            cold::children(plan, root_id)?
        } else {
            Vec::new()
        };
        let (mut stops, prepaid_sites) = if let Some(stops) = guarded_stops {
            let prepaid = if terminal {
                BTreeSet::new()
            } else {
                plan.blocks()
                    .iter()
                    .enumerate()
                    .filter_map(|(site, block)| {
                        (block.iteration() == Some(root_id)).then_some(site)
                    })
                    .collect()
            };
            (stops, prepaid)
        } else if mode == Coverage::Intervals {
            intervals::boundaries(plan, root_id)?
        } else {
            (BTreeSet::new(), BTreeSet::new())
        };
        while matches!(
            mode,
            Coverage::Complete | Coverage::Fueled | Coverage::Hybrid
        ) {
            let before = members.len();
            for (id, loop_) in plan.iterations().iter().enumerate() {
                if loop_
                    .as_ref()
                    .parent()
                    .is_some_and(|p| members.contains(&p))
                {
                    if !matches!(loop_, NativeControlLoop::Tail(_)) {
                        if candidates.iter().any(|r| r.region.iteration == id as u32)
                            || map_candidates
                                .iter()
                                .any(|r| r.region.iteration == id as u32)
                        {
                            continue;
                        }
                        if mode == Coverage::Hybrid {
                            continue;
                        }
                        return Err("numeric phase contains a non-Tail child");
                    }
                    members.insert(id as u32);
                }
            }
            if members.len() == before {
                break;
            }
        }
        let mut reductions = candidates
            .into_iter()
            .filter(|r| {
                plan.iterations()[r.region.iteration as usize]
                    .as_ref()
                    .parent()
                    .is_some_and(|p| members.contains(&p))
            })
            .collect::<Vec<_>>();
        let mut maps = map_candidates
            .into_iter()
            .filter(|r| {
                plan.iterations()[r.region.iteration as usize]
                    .as_ref()
                    .parent()
                    .is_some_and(|p| members.contains(&p))
            })
            .collect::<Vec<_>>();
        if mode == Coverage::Hybrid {
            // Keep synchronous Tail calls inside the same owner/fuel region.
            // A Collection owns hidden builder/progress state and must begin
            // ordinarily, even when nested inside an otherwise native child.
            for (site, block) in plan.blocks().iter().enumerate() {
                if !block
                    .iteration()
                    .is_some_and(|owner| members.contains(&owner))
                {
                    continue;
                }
                let child = match block.action() {
                    Action::Initialize { iteration } | Action::PrepareU64Range { iteration } => {
                        Some(*iteration)
                    }
                    Action::CollectionBegin { collection } => plan
                        .iterations()
                        .iter()
                        .position(|child| {
                            matches!(child, NativeControlLoop::Collection(loop_)
                                if loop_.collection() == *collection)
                        })
                        .map(|n| n as u32),
                    _ => None,
                };
                if child.is_some_and(|child| {
                    !members.contains(&child)
                        && !reductions.iter().any(|r| r.region.iteration == child)
                        && !maps.iter().any(|r| r.region.iteration == child)
                }) {
                    stops.insert(site);
                }
            }
        }
        let successors = |site| {
            if stops.contains(&site) {
                Vec::new()
            } else if let Some(reduction) = reductions.iter().find(|r| r.entry as usize == site) {
                vec![reduction.after as usize]
            } else if let Some(map) = maps.iter().find(|r| r.entry as usize == site) {
                vec![map.after as usize]
            } else {
                cold::successors(&cold, plan, site)
            }
        };
        let mut sites = BTreeSet::new();
        let mut pending = vec![root.header()];
        while let Some(site) = pending.pop() {
            if site == root.exit() || !sites.insert(site as usize) {
                continue;
            }
            let block = &plan.blocks()[site as usize];
            if !block.iteration().is_some_and(|id| members.contains(&id))
                || plan.activation_boundary() == Some(site)
            {
                return Err("numeric phase crosses an external iteration or activation");
            }
            if !matches!(
                block.terminator(),
                Term::TailHeader { .. }
                    | Term::Scalar(
                        Branch::Jump(_)
                            | Branch::Branch { .. }
                            | Branch::LiteralBranch { .. }
                            | Branch::Reject
                            | Branch::IntegrityFailure
                    )
            ) {
                return Err("numeric phase has an unsupported terminator");
            }
            pending.extend(successors(site as usize).into_iter().map(|s| s as u32));
        }
        let mut loops = Vec::new();
        for iteration in members {
            let NativeControlLoop::Tail(tail) = &plan.iterations()[iteration as usize] else {
                unreachable!("only Tail descendants were admitted");
            };
            if [tail.header(), tail.latch(), tail.finish()]
                .iter()
                .any(|s| {
                    !sites.contains(&(*s as usize))
                        && ((mode != Coverage::Intervals && !terminal) || *s == tail.header())
                })
                || (iteration != root_id
                    && [tail.initialize(), tail.exit()]
                        .iter()
                        .any(|s| !sites.contains(&(*s as usize))))
            {
                return Err("numeric phase has an incomplete nested invocation");
            }
            loops.push(Loop {
                iteration,
                header: tail.header() as usize,
                latch: tail.latch() as usize,
                initialize: tail.initialize() as usize,
                finish: tail.finish() as usize,
                exit: tail.exit() as usize,
                parent: tail.parent(),
                sites: if mode == Coverage::Intervals {
                    &prepaid_sites
                } else {
                    &sites
                }
                .iter()
                .copied()
                .filter(|&s| plan.blocks()[s].iteration() == Some(iteration))
                .collect(),
            });
        }
        let backedges = loops
            .iter()
            .map(|loop_| (loop_.latch, loop_.header))
            .collect::<BTreeSet<_>>();
        let mut incoming = sites
            .iter()
            .map(|&s| (s, 0usize))
            .collect::<BTreeMap<_, _>>();
        for &site in &sites {
            for next in successors(site) {
                if next != root.exit() as usize && !backedges.contains(&(site, next)) {
                    *incoming
                        .get_mut(&next)
                        .ok_or("numeric phase has an unaccounted outgoing edge")? += 1;
                }
            }
        }
        let mut ready = incoming
            .iter()
            .filter_map(|(&s, &n)| (n == 0).then_some(s))
            .collect::<Vec<_>>();
        let mut order = Vec::new();
        while let Some(site) = ready.pop() {
            order.push(site);
            for next in successors(site) {
                if next == root.exit() as usize || backedges.contains(&(site, next)) {
                    continue;
                }
                let count = incoming.get_mut(&next).unwrap();
                *count -= 1;
                if *count == 0 {
                    ready.push(next);
                }
            }
        }
        if order.len() != sites.len() {
            return Err("numeric phase has an undeclared cycle");
        }
        stops.retain(|site| sites.contains(site));
        reductions.retain(|r| sites.contains(&(r.entry as usize)));
        maps.retain(|r| sites.contains(&(r.entry as usize)));
        if mode == Coverage::Intervals && stops.is_empty() {
            return Err("numeric interval has no reachable cold boundary");
        }
        Ok(Self {
            loops,
            reductions,
            maps,
            cold,
            sites,
            order,
            stops,
            prepaid_sites,
            checked_children: matches!(mode, Coverage::Fueled | Coverage::Hybrid),
        })
    }
}

/// A replacement before more child work needs a first-change funding envelope.
/// Growing children still decline: their capacity contract is separate.
pub(in crate::native_artifact) fn mutation_needs_funding(
    plan: &Plan,
    forest: &Forest,
    actions: &[(usize, super::numeric_plan::Operation)],
) -> Result<bool, &'static str> {
    let latches = forest
        .loops
        .iter()
        .map(|l| l.latch)
        .collect::<BTreeSet<_>>();
    let child_entries = forest
        .loops
        .iter()
        .skip(1)
        .map(|l| l.initialize)
        .collect::<BTreeSet<_>>();
    let mut funding = false;
    for &(site, ref action) in actions {
        if !action.replaces() && !action.grows() {
            continue;
        }
        if plan.blocks()[site].iteration() != Some(forest.loops[0].iteration) {
            if action.grows() {
                return Err("phase child grows a buffer");
            }
            funding = true;
        }
        let mut seen = BTreeSet::new();
        let mut pending = vec![site];
        while let Some(at) = pending.pop() {
            if child_entries.contains(&at) {
                if action.grows() {
                    return Err("phase child follows a growing mutation bridge");
                }
                funding = true;
            }
            if !seen.insert(at) || latches.contains(&at) {
                continue;
            }
            pending.extend(
                forest
                    .successors(plan, at)
                    .into_iter()
                    .filter(|s| forest.sites.contains(s)),
            );
        }
    }
    Ok(funding)
}
