//! Source certificate for ordinary collection activations.
use super::{
    super::{
        flow::Flow,
        layout::{ARRAY_OWNER, Layout},
        owner_flow::OwnerFlow,
        recipes::Recipe,
    },
    admission::LayoutDomain,
    bounded::refuse,
    collection::{self, SingleCollection},
    countdown::{Countdown, Pass},
    extent, invalid, loop_regions,
    provenance::LoopSites,
};
use crate::native_artifact::{
    CompactPortKind, NativeCompileError as Error,
    program::{
        compact_invocation::{collection_work::Extent, composition_work::metadata_work},
        prepare::collection_progress::CollectionProgress,
    },
};
use mech_engine::native_artifact::{
    NativeControlLoop as Loop, NativeIterationTerminator as Term, NativeMatchTerminator as Branch,
    NativeProgramArtifactPlan as Plan,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct CollectionForest {
    cursors: Vec<Generator>,
    builders: Vec<Builder>,
    exported: Option<usize>,
    countdown: Option<Countdown>,
    allowance: u64,
    pub sites: LoopSites,
    scoped_owners: Vec<(usize, usize, usize)>,
}
struct Generator {
    cursor: CollectionProgress,
    parent: Option<usize>,
    builder: usize,
    extent: Extent,
}
struct Builder {
    id: u32,
    kind: CompactPortKind,
    first: usize,
    last: usize,
    begin: u32,
    push: u32,
    finish: u32,
    output: u32,
    parent_collection: Option<u32>,
}

fn verify_child_use(
    site: u32,
    finish: u32,
    body: u32,
    region: &BTreeSet<u32>,
    graph: &BTreeMap<u32, Vec<u32>>,
    cut_edges: &BTreeSet<(u32, u32)>,
) -> Result<(), &'static str> {
    if !region.contains(&site) {
        return Err("checked child row descriptor escapes its activation");
    }
    let mut visited = BTreeSet::new();
    let mut pending = vec![body];
    while let Some(next) = pending.pop() {
        if next == finish || !visited.insert(next) || !region.contains(&next) {
            continue;
        }
        if next == site {
            return Err("child row use can bypass the current activation's finish");
        }
        pending.extend(
            graph[&next]
                .iter()
                .copied()
                .filter(|to| !cut_edges.contains(&(next, *to))),
        );
    }
    Ok(())
}

impl CollectionForest {
    pub fn derive(
        plan: &Plan,
        flow: &Flow,
        layout: &Layout,
        actions: &[Recipe],
        output: CompactPortKind,
        tail: Option<u32>,
    ) -> Result<Self, Error> {
        let facts = plan.facts();
        let at = |site: u32| &plan.blocks()[site as usize];
        let err = |site, why| refuse(plan, site as usize, why);
        let dominates = |a, b| facts.strictly_dominates(a, b) == Ok(true);
        let graph: BTreeMap<_, _> = flow
            .successors
            .iter()
            .enumerate()
            .filter(|(s, _)| flow.reachable[*s])
            .map(|(s, edges)| (s as u32, edges.iter().map(|&t| t as u32).collect()))
            .collect();
        let mut cursors = BTreeMap::new();
        let mut cuts = BTreeMap::new();
        let mut cut_edges = BTreeSet::new();
        let mut extents = BTreeMap::new();
        let root = usize::from(tail.is_some());
        for (index, generator) in plan.iterations().iter().enumerate() {
            let header = generator.as_ref().header();
            if !graph.contains_key(&header) {
                continue;
            }
            let id = index as u32;
            if Some(id) == tail
                && let Loop::Tail(tail) = generator
            {
                cuts.insert(id, (tail.header(), tail.latch()));
                cut_edges.insert((tail.latch(), tail.header()));
                continue;
            }
            let Loop::Collection(generator) = generator else {
                return Err(err(
                    header,
                    "additional control loop in checked collection composition",
                ));
            };
            let cursor = CollectionProgress::derive(&facts, id).map_err(|(s, r)| err(s, r))?;
            cuts.insert(id, (cursor.header, cursor.latch));
            cut_edges.insert((cursor.latch, cursor.header));
            cursors.insert(id, (cursor, generator.parent(), generator.collection()));
        }
        let regions = loop_regions::verify(plan.entry(), &graph, &cuts).map_err(invalid)?;
        let pass = tail
            .map(|id| Pass::new(&facts, layout, actions, id, &graph, &cut_edges))
            .transpose()
            .map_err(|(s, r)| err(s, r))?;
        let countdown = pass
            .as_ref()
            .map(Pass::prove)
            .transpose()
            .map_err(|(s, r)| err(s, r))?;
        let boundary = |parent| {
            if Some(parent) == tail {
                let tail = pass.as_ref().expect("checked Tail").tail;
                (tail.body(), tail.latch(), tail.finish())
            } else {
                let cursor = cursors[&parent].0;
                (cursor.body, cursor.latch, cursor.exit)
            }
        };
        let tail_activation: BTreeSet<_> = graph
            .keys()
            .copied()
            .filter(|&site| {
                tail.is_some_and(|id| facts.lexical_ancestor(Some(id), at(site).iteration()))
            })
            .collect();
        let containing = |site| {
            regions
                .blocks
                .iter()
                .filter(|(_, blocks)| blocks.contains(&site))
                .min_by_key(|(_, blocks)| blocks.len())
                .map(|(&id, _)| id)
        };
        // Exhaustive scalar matches can retain a rejecting arm in the
        // canonical graph. It cannot bypass a latch on a normal path.
        let mut reaches_completion = BTreeSet::new();
        let mut pending: Vec<_> = graph
            .keys()
            .copied()
            .filter(|&site| at(site).terminator() == Term::Scalar(Branch::Complete))
            .collect();
        while let Some(site) = pending.pop() {
            if reaches_completion.insert(site) {
                pending.extend(facts.predecessors(site).map_err(invalid)?.iter().copied());
            }
        }
        let mut depths = BTreeMap::new();
        if let Some(id) = tail {
            if regions.parents[&id].is_some() {
                return Err(err(
                    pass.as_ref().unwrap().tail.header(),
                    "checked Tail is not the root control region",
                ));
            }
            depths.insert(id, 1);
        }
        for (&id, &(cursor, declared, _)) in &cursors {
            if declared != regions.parents[&id] || containing(cursor.initialize) != declared {
                return Err(err(
                    cursor.initialize,
                    "checked collection loop parent differs from its control region",
                ));
            }
            if !dominates(cursor.initialize, cursor.header)
                || !dominates(cursor.header, cursor.body)
            {
                return Err(err(
                    cursor.header,
                    "checked collection initialization or body bypasses its header",
                ));
            }
            // A normal path through a visit must reach its latch. In the
            // natural region all other loop exits are internal child exits.
            for &site in &regions.blocks[&id] {
                if site != cursor.header
                    && graph[&site].iter().any(|target| {
                        reaches_completion.contains(target) && !regions.blocks[&id].contains(target)
                    })
                {
                    return Err(err(
                        site,
                        "checked collection visit exits without its latch",
                    ));
                }
            }
            let depth = std::iter::successors(Some(id), |id| regions.parents[id]).count();
            if tail.is_some() && depth < 2 {
                return Err(err(
                    cursor.initialize,
                    "checked collection is outside the enclosing Tail's repeating region",
                ));
            }
            let extent = extent::resolve(
                &facts,
                layout,
                cursor,
                LayoutDomain::UnsignedRows,
                pass.as_ref(),
            )
            .map_err(|(s, r)| err(s, r))?;
            extents.insert(id, extent);
            depths.insert(id, depth as u64);
        }
        let mut order: Vec<_> = cursors.keys().copied().collect();
        order.sort_unstable_by_key(|id| (depths[id], *id));
        let indices: BTreeMap<_, _> = order
            .iter()
            .enumerate()
            .map(|(i, &id)| (id, i + root))
            .chain(tail.map(|id| (id, 0)))
            .collect();
        let mut builders = Vec::new();
        let mut owners = BTreeMap::new();
        let mut assigned = BTreeSet::new();
        let mut pushes = BTreeMap::new();
        let mut controls = BTreeSet::new();
        if let Some(pass) = &pass {
            controls.extend([pass.tail.initialize(), pass.tail.latch()]);
        }
        let mut finishes = BTreeMap::new();
        let mut enclosing_depth = 0u64;
        let mut scoped_owners = Vec::new();
        let output_value = plan.outputs()[0].value().get();
        let mut exported = None;
        for (id, builder) in plan.collections().iter().enumerate() {
            if !graph.contains_key(&builder.begin()) {
                continue;
            }
            let id = id as u32;
            let kind = collection::verify_builder(plan, id)?;
            let generators = builder.generators();
            let Some((&first, rest)) = generators.split_first() else {
                return Err(err(
                    builder.begin(),
                    "checked collection builder has no generator",
                ));
            };
            let last = *rest.last().unwrap_or(&first);
            let mut enclosing = builder.parent();
            for &id_of_loop in generators {
                let &(cursor, parent, collection) = cursors.get(&id_of_loop).ok_or_else(|| {
                    err(
                        builder.begin(),
                        "checked builder names an uncertified generator",
                    )
                })?;
                if !assigned.insert(id_of_loop)
                    || collection != id
                    || parent != enclosing
                    || !dominates(builder.begin(), cursor.initialize)
                {
                    return Err(err(
                        cursor.initialize,
                        "checked generator does not belong to the builder's declared chain",
                    ));
                }
                enclosing = Some(id_of_loop);
                let source = SingleCollection::unsigned(cursor, id, kind);
                let controls_here = [cursor.initialize, cursor.body, cursor.latch];
                controls.extend(controls_here);
                if let Loop::Collection(g) = &plan.iterations()[id_of_loop as usize]
                    && let mech_engine::native_artifact::NativeCollectionSource::U64Range(range) =
                        g.source()
                    && collection::control_action(&facts, source, range.prepare())
                {
                    controls.insert(range.prepare());
                }
            }
            let parent = builder.parent();
            if containing(builder.begin()) != parent
                || containing(builder.finish()) != parent
                || containing(builder.push()) != Some(last)
                || !dominates(builder.begin(), builder.finish())
                || !dominates(cursors[&first].0.exit, builder.finish())
            {
                return Err(err(
                    builder.finish(),
                    "checked collection begin, push, or finish escapes its activation",
                ));
            }
            let enclosing_boundary = parent.map(boundary);
            let mut visited = BTreeSet::new();
            let mut pending = vec![builder.begin()];
            while let Some(site) = pending.pop() {
                if site == builder.finish() || !visited.insert(site) {
                    continue;
                }
                if enclosing_boundary
                    .is_some_and(|(_, latch, finish)| site == latch || site == finish)
                    || at(site).terminator() == Term::Scalar(Branch::Complete)
                {
                    return Err(err(
                        site,
                        "checked collection activation has a normal path that bypasses finish",
                    ));
                }
                pending.extend(
                    graph[&site]
                        .iter()
                        .copied()
                        .filter(|next| !cut_edges.contains(&(site, *next))),
                );
            }
            controls.extend([builder.begin(), builder.push(), builder.finish()]);
            let index = builders.len();
            finishes.insert(builder.finish(), index);
            owners.insert(id, index);
            pushes.insert(
                builder.push(),
                (index, kind.element_bytes().expect("checked width")),
            );
            if let Some(parent) = parent {
                enclosing_depth = enclosing_depth
                    .checked_add(depths[&parent])
                    .ok_or_else(|| invalid("collection depth overflow"))?;
                let (_, latch, finish) = boundary(parent);
                let slot = layout.slot(builder.output().get()) + ARRAY_OWNER;
                scoped_owners.push((slot, latch as usize, finish as usize));
            }
            builders.push(Builder {
                id,
                first: indices[&first],
                last: indices[&last],
                kind,
                begin: builder.begin(),
                push: builder.push(),
                finish: builder.finish(),
                output: builder.output().get(),
                parent_collection: builder.parent_collection(),
            });
        }
        if assigned.len() != order.len() {
            return Err(invalid(
                "checked collection forest has an unassigned cursor",
            ));
        }
        let latch = pass.as_ref().map(|p| p.tail.latch());
        for site in latch
            .into_iter()
            .chain(graph.keys().copied().filter(|&site| Some(site) != latch))
        {
            let edges = &graph[&site];
            let recipe = &actions[site as usize];
            if !(controls.contains(&site) && matches!(recipe, Recipe::None)) {
                collection::body_operation(plan, site as usize, recipe, LayoutDomain::UnsignedRows)
                    .map_err(|reason| err(site, reason))?;
            } else if pass
                .as_ref()
                .is_none_or(|p| site != p.tail.latch() && site != p.tail.initialize())
            {
                continue;
            }
            for &value in &flow.uses[site as usize] {
                for &owner_lane in &layout.ty(value).owners {
                    let lane = owner_lane
                        .checked_sub(ARRAY_OWNER)
                        .ok_or_else(|| err(site, "unsupported row lane"))?;
                    let Some(finish) =
                        extent::row_origin(&facts, layout, value, lane, site, pass.as_ref())
                            .map_err(|(s, r)| err(s, r))?
                    else {
                        continue;
                    };
                    let index = *finishes.get(&finish).ok_or_else(|| {
                        err(site, "row originates at an uncertified builder finish")
                    })?;
                    let builder = &builders[index];
                    let parent = cursors[&order[builder.first - root]].1;
                    if pass
                        .as_ref()
                        .is_some_and(|p| site == p.tail.latch() || site == p.tail.finish())
                    {
                        return Err(err(
                            site,
                            "checked private child descriptor crosses the Tail boundary",
                        ));
                    }
                    if !dominates(finish, site) {
                        return Err(err(site, "row use must follow its finished builder"));
                    }
                    if let Some(parent) = parent {
                        let (body, _, _) = boundary(parent);
                        let region = if Some(parent) == tail {
                            &tail_activation
                        } else {
                            &regions.blocks[&parent]
                        };
                        verify_child_use(site, finish, body, region, &graph, &cut_edges)
                            .map_err(|reason| err(site, reason))?;
                    }
                }
            }
            if tail.is_none()
                && edges.is_empty()
                && at(site).terminator() == Term::Scalar(Branch::Complete)
            {
                let finish = extent::row_origin(&facts, layout, output_value, 0, site, None)
                    .map_err(|(s, r)| err(s, r))?
                    .ok_or_else(|| {
                        err(
                            site,
                            "checked composition must publish an owned builder result",
                        )
                    })?;
                let index = *finishes
                    .get(&finish)
                    .ok_or_else(|| err(site, "publication names an uncertified builder"))?;
                let builder = &builders[index];
                if builder.kind != output
                    || cursors[&order[builder.first]].1.is_some()
                    || !dominates(finish, site)
                    || exported.replace(index).is_some_and(|old| old != index)
                {
                    return Err(err(
                        site,
                        "checked composition must publish one exact entry-level builder",
                    ));
                }
            }
        }
        if tail.is_none() && exported.is_none() {
            return Err(invalid("checked composition has no published builder"));
        }
        let depth = depths
            .values()
            .try_fold(0u64, |sum, &d| sum.checked_add(d))
            .ok_or_else(|| invalid("collection depth overflow"))?;
        let allowance = metadata_work(
            (order.len() + root) as u64,
            builders.len() as u64,
            depth,
            enclosing_depth,
        )
        .ok_or_else(|| invalid("collection metadata work overflow"))?;
        let mut sites = LoopSites::composition(&cursors, pushes, actions.len())?;
        if let Some(pass) = &pass {
            sites.add_countdown(tail.unwrap(), pass.tail.header(), pass.tail.latch())?;
        }
        let cursors = order
            .into_iter()
            .map(|id| {
                let (cursor, parent, owner) = cursors[&id];
                Generator {
                    cursor,
                    parent: parent.map(|p| indices[&p]),
                    builder: owners[&owner],
                    extent: extents[&id],
                }
            })
            .collect();
        Ok(Self {
            cursors,
            builders,
            exported,
            countdown,
            allowance,
            sites,
            scoped_owners,
        })
    }

    pub fn validate_owners(&self, owners: &OwnerFlow) -> Result<(), Error> {
        for &(slot, latch, exit) in &self.scoped_owners {
            if !owners.family_dead_at(slot, latch) || !owners.family_dead_at(slot, exit) {
                return Err(invalid(
                    "checked child builder owner remains live beyond its activation",
                ));
            }
        }
        Ok(())
    }

    pub(in crate::native_artifact::program::compact) fn countdown(&self) -> Option<&Countdown> {
        self.countdown.as_ref()
    }

    pub fn allowance(&self) -> u64 {
        self.allowance
    }

    pub fn records(
        &self,
        pass: u64,
        copies: &BTreeMap<usize, u64>,
        mut observation: Option<&mut serde_json::Value>,
    ) -> Vec<u8> {
        let tail = self.countdown.as_ref().map(|proof| {
            let [tag, payload] = proof.seed.words();
            [0, u64::MAX, 4, tag, payload, 0, 0, 0]
        });
        let collections = self.cursors.iter().map(|g| {
            let e = g.extent.words();
            [
                g.parent.map_or(0, |p| p as u64 + 1),
                g.builder as u64,
                e[0],
                e[1],
                e[2],
                e[3],
                e[4],
                e[5],
            ]
        });
        let loops: Vec<_> = tail.into_iter().chain(collections).collect();
        let exported = self.exported.map_or(u64::MAX, |id| id as u64);
        let builders: Vec<_> = self
            .builders
            .iter()
            .enumerate()
            .map(|(i, b)| {
                [
                    b.first as u64,
                    b.last as u64,
                    b.kind as u64,
                    copies.get(&i).copied().unwrap_or(0),
                ]
            })
            .collect();
        if let Some(report) = observation.as_deref_mut() {
            report["collection_composition"] = serde_json::json!({
                "F":pass, "P":self.allowance, "Cs":0, "exported":exported,
                "loops":loops, "builders":builders,
                "canonical_iterations":self.cursors.iter().map(|g| g.cursor.iteration).collect::<Vec<_>>(),
                "canonical_builders":self.builders.iter().map(|b| serde_json::json!({
                    "id":b.id,"begin":b.begin,"push":b.push,"finish":b.finish,
                    "finished_value":b.output,"parent_collection":b.parent_collection,
                })).collect::<Vec<_>>(),
            });
        }
        if let Some(report) = observation
            && let Some(proof) = &self.countdown
        {
            report["countdown"] = serde_json::json!({
                "iteration": proof.iteration, "carrier_lane": proof.lane,
                "seed": proof.seed.words(), "checked_updates": proof.updates,
            });
        }
        [
            loops.len() as u64,
            builders.len() as u64,
            exported,
            pass,
            self.allowance,
        ]
        .into_iter()
        .chain(loops.into_iter().flatten())
        .chain(builders.into_iter().flatten())
        .flat_map(u64::to_le_bytes)
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn child_descriptor_cannot_escape_its_enclosing_activation() {
        // The enclosing cursor runs 1 -> 2 -> 3 -> 4 -> 5 -> 1.
        // The child is finished at 3 and site 6 is the enclosing exit.
        let mut graph = BTreeMap::from([
            (0, vec![1]),
            (1, vec![2, 6]),
            (2, vec![3]),
            (3, vec![4]),
            (4, vec![5]),
            (5, vec![1]),
            (6, vec![]),
        ]);
        let regions = loop_regions::verify(0, &graph, &BTreeMap::from([(0, (1, 5))])).unwrap();
        let region = &regions.blocks[&0];
        let cut_edges = BTreeSet::from([(5, 1)]);
        assert_eq!(
            verify_child_use(4, 3, 2, region, &graph, &cut_edges),
            Ok(())
        );
        assert_eq!(
            verify_child_use(6, 3, 2, region, &graph, &cut_edges),
            Err("checked child row descriptor escapes its activation")
        );
        graph.get_mut(&2).unwrap().push(4);
        assert_eq!(
            verify_child_use(4, 3, 2, region, &graph, &cut_edges),
            Err("child row use can bypass the current activation's finish")
        );
    }
}
