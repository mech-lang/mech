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
    scans,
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
    countdowns: Vec<Countdown>,
    scan_ports: Vec<usize>,
    allowance: u64,
    pub sites: LoopSites,
    scoped_owners: Vec<(usize, usize, usize)>,
}
struct Generator {
    cursor: CollectionProgress,
    parent: Option<usize>,
    builder: usize,
    extent: GeneratorExtent,
}
#[derive(Clone, Copy)]
enum GeneratorExtent {
    Entry(Extent),
    ScanRange { maximum: u64, origin: u32 },
}
impl GeneratorExtent {
    fn words(self) -> [u64; 6] {
        match self {
            Self::Entry(extent) => extent.words(),
            Self::ScanRange { maximum, .. } => [5, 0, 0, 0, 0, maximum],
        }
    }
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
        tails: &[u32],
        scan_mode: bool,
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
        let root = tails.len();
        for (index, generator) in plan.iterations().iter().enumerate() {
            let header = generator.as_ref().header();
            if !graph.contains_key(&header) {
                continue;
            }
            let id = index as u32;
            if tails.contains(&id)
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
        let mut tail_order = tails.to_vec();
        if scan_mode {
            tail_order = scans::order(plan, &regions, tails, &graph)?;
        }
        let passes = tail_order
            .iter()
            .map(|&id| Pass::new(&facts, layout, actions, id, &graph, &cut_edges))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|(s, r)| err(s, r))?;
        let countdowns = passes
            .iter()
            .map(Pass::prove)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|(s, r)| err(s, r))?;
        let pass_for = |id| {
            tail_order
                .iter()
                .position(|&tail| tail == id)
                .map(|i| &passes[i])
        };
        let boundary = |parent| {
            if let Some(pass) = pass_for(parent) {
                let tail = pass.tail;
                (tail.body(), tail.latch(), tail.finish())
            } else {
                let cursor = cursors[&parent].0;
                (cursor.body, cursor.latch, cursor.exit)
            }
        };
        let tail_activations: BTreeMap<_, BTreeSet<_>> = tail_order
            .iter()
            .map(|&id| {
                (
                    id,
                    graph
                        .keys()
                        .copied()
                        .filter(|&site| facts.lexical_ancestor(Some(id), at(site).iteration()))
                        .collect(),
                )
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
        for &id in &tail_order {
            if regions.parents[&id].is_some() {
                return Err(err(
                    pass_for(id).unwrap().tail.header(),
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
            if !scan_mode && root != 0 && depth < 2 {
                return Err(err(
                    cursor.initialize,
                    "checked collection is outside the enclosing Tail's repeating region",
                ));
            }
            let enclosing_pass = declared.and_then(|parent| {
                std::iter::successors(Some(parent), |id| regions.parents[id]).find_map(pass_for)
            });
            let extent = if scan_mode && declared.is_none() {
                let (maximum, origin) = scans::range(&facts, layout, actions, cursor, &passes)
                    .map_err(|(s, r)| err(s, r))?;
                GeneratorExtent::ScanRange { maximum, origin }
            } else {
                GeneratorExtent::Entry(
                    extent::resolve(
                        &facts,
                        layout,
                        cursor,
                        LayoutDomain::UnsignedRows,
                        enclosing_pass,
                    )
                    .map_err(|(s, r)| err(s, r))?,
                )
            };
            extents.insert(id, extent);
            depths.insert(id, depth as u64);
        }
        let mut order: Vec<_> = cursors.keys().copied().collect();
        if scan_mode {
            order.sort_unstable_by_key(|id| {
                cursors[id]
                    .1
                    .and_then(|parent| tail_order.iter().position(|&tail| tail == parent))
                    .unwrap_or(root)
            });
        } else {
            order.sort_unstable_by_key(|id| (depths[id], *id));
        }
        let indices: BTreeMap<_, _> = order
            .iter()
            .enumerate()
            .map(|(i, &id)| (id, i + root))
            .chain(tail_order.iter().enumerate().map(|(i, &id)| (id, i)))
            .collect();
        let mut builders = Vec::new();
        let mut owners = BTreeMap::new();
        let mut assigned = BTreeSet::new();
        let mut pushes = BTreeMap::new();
        let mut controls = BTreeSet::new();
        for pass in &passes {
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
        let latches: BTreeSet<_> = passes.iter().map(|p| p.tail.latch()).collect();
        for site in latches
            .iter()
            .copied()
            .chain(graph.keys().copied().filter(|site| !latches.contains(site)))
        {
            let pass = if scan_mode {
                at(site).iteration().and_then(|id| {
                    std::iter::successors(Some(id), |id| regions.parents.get(id).copied().flatten())
                        .find_map(pass_for)
                })
            } else {
                passes.first()
            };
            let edges = &graph[&site];
            let recipe = &actions[site as usize];
            if !(controls.contains(&site) && matches!(recipe, Recipe::None)) {
                collection::body_operation(plan, site as usize, recipe, LayoutDomain::UnsignedRows)
                    .map_err(|reason| err(site, reason))?;
            } else if pass.is_none_or(|p| site != p.tail.latch() && site != p.tail.initialize()) {
                continue;
            }
            for &value in &flow.uses[site as usize] {
                for &owner_lane in &layout.ty(value).owners {
                    let lane = owner_lane
                        .checked_sub(ARRAY_OWNER)
                        .ok_or_else(|| err(site, "unsupported row lane"))?;
                    let Some(finish) = extent::row_origin(&facts, layout, value, lane, site, pass)
                        .map_err(|(s, r)| err(s, r))?
                    else {
                        continue;
                    };
                    let index = *finishes.get(&finish).ok_or_else(|| {
                        err(site, "row originates at an uncertified builder finish")
                    })?;
                    let builder = &builders[index];
                    let parent = cursors[&order[builder.first - root]].1;
                    if pass.is_some_and(|p| site == p.tail.latch() || site == p.tail.finish()) {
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
                        let region = tail_activations
                            .get(&parent)
                            .unwrap_or(&regions.blocks[&parent]);
                        verify_child_use(site, finish, body, region, &graph, &cut_edges)
                            .map_err(|reason| err(site, reason))?;
                    }
                }
            }
            if (scan_mode || root == 0)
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
                    || cursors[&order[builder.first - root]].1.is_some()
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
        if (scan_mode || root == 0) && exported.is_none() {
            return Err(invalid("checked composition has no published builder"));
        }
        let scan_ports = if scan_mode {
            let exported = exported.expect("verified export");
            if builders.len() != root + 1
                || order.len() != builders.len()
                || builders[exported].first != builders[exported].last
                || builders.iter().any(|b| b.kind != CompactPortKind::U8)
            {
                return Err(invalid(
                    "checked scans require exactly one byte builder per scan and one exported byte range",
                ));
            }
            passes
                .iter()
                .zip(&countdowns)
                .map(|(pass, proof)| {
                    let mut child = order
                        .iter()
                        .copied()
                        .filter(|id| cursors[id].1 == Some(proof.iteration));
                    let Some(id) = child.next().filter(|_| child.next().is_none()) else {
                        return Err(err(
                            pass.tail.header(),
                            "checked scan requires one private child cursor",
                        ));
                    };
                    let GeneratorExtent::Entry(Extent::Row(port)) = extents[&id] else {
                        return Err(err(
                            cursors[&id].0.initialize,
                            "checked scan child must borrow a stable public row",
                        ));
                    };
                    let builder = &plan.collections()[cursors[&id].2 as usize];
                    scans::accumulator(
                        &facts, layout, actions, pass, proof, builder, &graph, &cut_edges,
                    )
                    .map_err(|(s, r)| err(s, r))?;
                    Ok(port)
                })
                .collect::<Result<Vec<_>, Error>>()?
        } else {
            Vec::new()
        };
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
        for (id, pass) in tail_order.into_iter().zip(&passes) {
            sites.add_countdown(id, pass.tail.header(), pass.tail.latch())?;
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
            countdowns,
            scan_ports,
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

    pub(in crate::native_artifact::program::compact) fn countdowns(&self) -> &[Countdown] {
        &self.countdowns
    }

    pub fn is_scan_composition(&self) -> bool {
        !self.scan_ports.is_empty()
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
        let tail = self.countdowns.iter().enumerate().map(|(i, proof)| {
            let [tag, payload] = proof.seed.words();
            [
                0,
                u64::MAX,
                4,
                tag,
                payload,
                self.scan_ports.get(i).map_or(0, |p| *p as u64 + 1),
                0,
                0,
            ]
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
        let loops: Vec<_> = tail.chain(collections).collect();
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
            && !self.countdowns.is_empty()
        {
            let describe = |proof: &Countdown| {
                serde_json::json!({
                    "iteration": proof.iteration, "carrier_lane": proof.lane,
                    "seed": proof.seed.words(), "checked_updates": proof.updates,
                })
            };
            if self.is_scan_composition() {
                report["scan_composition"] = serde_json::json!({
                    "scans": self.countdowns.iter().zip(&self.scan_ports).map(|(proof, port)| {
                        let mut info = describe(proof);
                        info["input_port"] = (*port).into();
                        let (header, latch, _) = self.sites.composition.as_ref().unwrap().cycles[&proof.iteration];
                        info["source_backedge"] = serde_json::json!([latch, header]);
                        info["bound"] = serde_json::json!({"seed_plus_terminal_visit":proof.seed.words()[1] + 1, "initialized_length_port":port});
                        info
                    }).collect::<Vec<_>>(),
                    "scoped_child_owners":self.scoped_owners, "exported_builder":exported,
                    "range_origin":self.cursors.iter().find_map(|cursor| match cursor.extent {
                        GeneratorExtent::ScanRange { origin, .. } => Some(origin),
                        _ => None,
                    }),
                });
            } else {
                report["countdown"] = describe(&self.countdowns[0]);
            }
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
