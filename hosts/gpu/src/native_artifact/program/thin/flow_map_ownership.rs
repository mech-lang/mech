//! Private root tail slots can keep one map through a sequence of updates.
//! Reads of the preceding version must finish before each selected update.
use super::{
    Action, Flow, Helper, Id, Loop, P, Plan, Read, Result, S, Scalar, Scope, Value, backend, maps, width,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{NativeProgramFacts, NativeStructuralStep, NativeTailLoop};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
struct Lane {
    offset: usize,
    copy_seed: bool,
    storage: Option<Value>,
    coordinate_view: Option<maps::CoordinateView>,
}

pub(super) struct Edits {
    lanes: Vec<Vec<Lane>>,
    updates: BTreeSet<u32>,
    coordinate_reads: Vec<Option<maps::CoordinateView>>,
    coordinate_updates: BTreeMap<u32, maps::CoordinateView>,
}

fn owned_map_kind(body: &S) -> bool {
    maps::payload(body).is_some() || maps::coordinate_map(body)
}

fn map_update(primitive: P) -> bool {
    matches!(primitive, P::MapInsert | P::MapReplace)
}

impl Edits {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>, builder: &mut FunctionBuilder<'_>) -> Self {
        let plan = facts.plan();
        let mut edits = Self {
            lanes: vec![Vec::new(); plan.iterations().len()],
            updates: BTreeSet::new(),
            coordinate_reads: vec![None; plan.values().len()],
            coordinate_updates: BTreeMap::new(),
        };
        for (iteration, control) in plan.iterations().iter().enumerate() {
            let Loop::Tail(tail) = control else { continue };
            // Each root iteration has a single entry, so a returned version
            // can continue borrowing its owned slot after the loop finishes.
            if tail.parent().is_some() {
                continue;
            }
            let S::Tuple(fields) = plan.values()[tail.carrier().get() as usize]
                .definition()
                .body()
            else {
                continue;
            };
            if !fields.iter().any(owned_map_kind) {
                continue;
            }
            let Some(packs) = packs(facts, tail.next(), Read::LoopNext(iteration as u32)) else {
                continue;
            };
            let mut offset = 0;
            for (field, body) in fields.iter().enumerate() {
                let Ok(lanes) = width(body) else { break };
                if owned_map_kind(body)
                    && let Some(proof) = prove(facts, tail, iteration as u32, field, &packs)
                    && !proof.updates.is_empty()
                {
                    let coordinate_view = maps::coordinate_word_map(body).then(|| maps::CoordinateView::new(builder));
                    if let Some(view) = coordinate_view {
                        for alias in proof.old {
                            edits.coordinate_reads[alias as usize] = Some(view);
                        }
                        edits.coordinate_updates.extend(proof.updates.iter().map(|&id| (id, view)));
                    }
                    edits.lanes[iteration].push(Lane {
                        offset,
                        copy_seed: !unique_seed(facts, tail.seed(), iteration as u32, field),
                        storage: None,
                        coordinate_view,
                    });
                    edits.updates.extend(proof.updates);
                    for (child, offset) in proof.borrowed_lanes {
                        if !edits.owns_lane(child, offset) {
                            edits.lanes[child].push(Lane { offset, copy_seed: false, storage: None, coordinate_view: None });
                        }
                    }
                }
                offset += lanes;
            }
        }
        edits
    }

    pub(super) fn updates(&self, output: Id) -> bool {
        self.updates.contains(&output.get())
    }

    pub(super) fn coordinate_read(&self, map: Id) -> Option<maps::CoordinateView> {
        self.coordinate_reads[map.get() as usize]
    }

    pub(super) fn coordinate_update(&self, output: Id) -> Option<maps::CoordinateView> {
        self.coordinate_updates.get(&output.get()).copied()
    }

    pub(super) fn owns_lane(&self, iteration: usize, lane: usize) -> bool {
        self.lanes[iteration]
            .iter()
            .any(|field| field.offset == lane)
    }
}

fn unique_seed(facts: &NativeProgramFacts<'_>, seed: Id, iteration: u32, field: usize) -> bool {
    let Some(constructors) = packs(facts, seed, Read::LoopSeed(iteration)) else {
        return false;
    };
    let [(site, fields)] = constructors.as_slice() else {
        return false;
    };
    let Some(&mut_value) = fields.get(field) else {
        return false;
    };
    if fields.iter().filter(|&&field| field == mut_value).count() != 1 {
        return false;
    }
    let (mut value, mut reader) = (mut_value, *site);
    let mut seen = BTreeSet::new();
    while seen.insert(value.get()) {
        if facts.read_roles(value).ok() != Some(&[Read::Action(reader)]) {
            return false;
        }
        let Ok([definition]) = facts.definition_sites(value.get()) else {
            return false;
        };
        let Some(site) = definition.site() else {
            return false;
        };
        match facts.plan().blocks()[site as usize].action() {
            Action::Scalar(Scalar::Copy { source, .. }) => {
                value = *source;
                reader = site;
            }
            Action::LibraryCall { template, .. } => {
                return definition.iteration().is_none() && template.primitive() == P::MapNew;
            }
            _ => return false,
        }
    }
    false
}

/// Backwards walk from the loop carrier. Every value in this path
/// is used exclusively to transport its constructor to that backedge.
fn packs<'a>(
    facts: &NativeProgramFacts<'a>,
    next: Id,
    use_site: Read,
) -> Option<Vec<(u32, &'a [Id])>> {
    let mut pending = vec![(next, use_site)];
    let mut visited = BTreeSet::new();
    let mut packs = Vec::new();
    while let Some((value, read)) = pending.pop() {
        if !visited.insert(value.get()) || facts.read_roles(value).ok()? != [read] {
            return None;
        }
        let definitions = facts.definition_sites(value.get()).ok()?;
        if definitions.is_empty() {
            return None;
        }
        for definition in definitions {
            let site = definition.site()?;
            match facts.plan().blocks()[site as usize].action() {
                Action::Scalar(Scalar::Copy { source, .. }) => {
                    pending.push((*source, Read::Action(site)));
                }
                Action::LibraryCall {
                    template, operands, ..
                } if matches!(template.primitive(), P::CompositePack(_)) => {
                    packs.push((site, operands.as_ref()));
                }
                _ => return None,
            }
        }
    }
    Some(packs)
}

struct MapProof {
    old: BTreeSet<u32>,
    updates: Vec<u32>,
    borrowed_lanes: BTreeSet<(usize, usize)>,
}

/// Follow an otherwise unused carrier into a synchronous, read-only child.
/// The caller treats its initializer as a read of the current map version.
fn read_only_child(
    facts: &NativeProgramFacts<'_>,
    mut seed: Id,
    parent: u32,
    field: usize,
) -> Option<(u32, usize, u32)> {
    let plan = facts.plan();
    let mut seen = BTreeSet::new();
    let child = loop {
        if !seen.insert(seed.get()) {
            return None;
        }
        match facts.read_roles(seed).ok()? {
            [Read::LoopSeed(child)] => break *child,
            [Read::Action(site)] => {
                let Action::Scalar(Scalar::Copy { source, output }) = plan.blocks()[*site as usize].action() else {
                    return None;
                };
                if *source != seed {
                    return None;
                }
                seed = *output;
            }
            _ => return None,
        }
    };
    let Loop::Tail(tail) = plan.iterations().get(child as usize)? else {
        return None;
    };
    if tail.parent() != Some(parent) || tail.seed() != seed {
        return None;
    }
    let S::Tuple(fields) = plan.values()[tail.carrier().get() as usize].definition().body() else {
        return None;
    };
    if !maps::coordinate_map(fields.get(field)?) {
        return None;
    }
    let offset = fields[..field].iter().try_fold(0usize, |offset, body| {
        offset.checked_add(width(body).ok()?)
    })?;
    let packs = packs(facts, tail.next(), Read::LoopNext(child))?;
    let proof = prove(facts, tail, child, field, &packs)?;
    proof.updates.is_empty().then_some((child, offset, tail.initialize()))
}

fn prove(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    iteration: u32,
    field: usize,
    packs: &[(u32, &[Id])],
) -> Option<MapProof> {
    let plan = facts.plan();
    let mut pending = Vec::new();
    for &read in facts.read_roles(tail.carrier()).ok()? {
        let Read::Action(site) = read else {
            return None;
        };
        let Action::Structural {
            source,
            path,
            output,
            ..
        } = plan.blocks()[site as usize].action()
        else {
            return None;
        };
        let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
            return None;
        };
        if *source != tail.carrier() {
            return None;
        }
        if *ordinal as usize == field {
            pending.push(*output);
        }
    }

    let mut old = BTreeSet::new();
    let mut read_sites = BTreeSet::new();
    let mut writes = BTreeSet::new();
    let mut borrowed_lanes = BTreeSet::new();
    while let Some(value) = pending.pop() {
        if !old.insert(value.get()) {
            continue;
        }
        let [_] = facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        for &read in facts.read_roles(value).ok()? {
            match read {
                Read::Action(site) => match plan.blocks()[site as usize].action() {
                    Action::Scalar(Scalar::Copy { source, output }) if *source == value => {
                        if tail.parent().is_none()
                            && site == tail.exit()
                            && *source == tail.returned()
                            && *output == tail.result()
                        {
                            // The private root slot outlives this loop. A published
                            // result can keep it once the final version is known.
                            read_sites.insert(tail.finish());
                            continue;
                        }
                        if tail.parent().is_some()
                            && plan.value_scopes()[output.get() as usize]
                                != (Scope::Immutable { iteration: Some(iteration) })
                        {
                            return None;
                        }
                        pending.push(*output);
                    }
                    Action::LibraryCall {
                        template, operands, ..
                    } if operands.first() == Some(&value)
                        && matches!(
                            template.primitive(),
                            P::MapKeyAccess | P::MapContainsKey | P::MapInsert | P::MapReplace
                        ) =>
                    {
                        if map_update(template.primitive()) {
                            writes.insert(site);
                        }
                        read_sites.insert(site);
                    }
                    Action::LibraryCall { .. }
                        if packs.iter().any(|&(pack, arguments)| {
                            pack == site
                                && arguments.get(field) == Some(&value)
                                && arguments
                                    .iter()
                                    .filter(|&&operand| operand == value)
                                    .count()
                                    == 1
                        }) =>
                    {
                        read_sites.insert(site);
                    }
                    Action::LibraryCall { template, operands, output }
                        if tail.parent().is_none()
                            && matches!(template.primitive(), P::CompositePack(_))
                            && maps::coordinate_map(plan.values()[value.get() as usize].definition().body()) =>
                    {
                        let mut fields = operands.iter().enumerate().filter(|(_, operand)| **operand == value);
                        let (field, _) = fields.next()?;
                        if fields.next().is_some() {
                            return None;
                        }
                        // An invariant child argument may be captured
                        // directly. Its old pack then projects only the other
                        // fields. The direct reads are validated separately.
                        let unused = facts.read_roles(*output).ok()?.iter().all(|read| {
                            matches!(read, Read::Action(site)
                                if matches!(plan.blocks()[*site as usize].action(),
                                    Action::Structural { source, path, .. } if source == output
                                        && matches!(path.as_ref(), [NativeStructuralStep::TupleItem { ordinal }]
                                            if *ordinal as usize != field)))
                        });
                        if unused {
                            read_sites.insert(site);
                        } else {
                            let (child, offset, initialize) = read_only_child(facts, *output, iteration, field)?;
                            borrowed_lanes.insert((child as usize, offset));
                            read_sites.insert(initialize);
                        }
                    }
                    _ => return None,
                },
                Read::LoopReturned(owner) if owner == iteration && tail.parent().is_none() => {
                    read_sites.insert(tail.finish());
                }
                _ => return None,
            }
        }
    }

    let mut updates = Vec::new();
    for &(site, arguments) in packs {
        let mut argument = *arguments.get(field)?;
        let mut reader = site;
        if old.contains(&argument.get()) {
            continue;
        }
        let mut visited = BTreeSet::new();
        loop {
            if !visited.insert(argument.get())
                || facts.read_roles(argument).ok()? != [Read::Action(reader)]
            {
                return None;
            }
            let [definition] = facts.definition_sites(argument.get()).ok()? else {
                return None;
            };
            let site = definition.site()?;
            if definition.iteration() != Some(iteration) {
                return None;
            }
            match plan.blocks()[site as usize].action() {
                Action::Scalar(Scalar::Copy { source, .. }) => {
                    argument = *source;
                    reader = site;
                }
                Action::LibraryCall { output, .. } if writes.remove(&site) => {
                    updates.push((site, output.get()));
                    break;
                }
                _ => return None,
            }
        }
    }

    if !writes.is_empty() {
        return None;
    }
    let mut seen = vec![false; plan.blocks().len()];
    let mut follow = Vec::new();
    for &(site, _) in &updates {
        seen.fill(false);
        follow.extend(facts.successors(site).ok()?.into_iter().flatten());
        while let Some(next) = follow.pop() {
            if next == tail.latch() || core::mem::replace(&mut seen[next as usize], true) {
                continue;
            }
            if read_sites.contains(&next) {
                return None;
            }
            follow.extend(facts.successors(next).ok()?.into_iter().flatten());
        }
    }
    Some(MapProof {
        old,
        updates: updates.into_iter().map(|(_, output)| output).collect(),
        borrowed_lanes,
    })
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_private_maps(&mut self) -> Result<()> {
        let zero = self.iconst(0);
        for lane in self
            .private_maps
            .lanes
            .iter_mut()
            .flatten()
            .filter(|lane| lane.copy_seed)
        {
            lane.storage = Some(self.body.handle(Helper::Zeroed, &[zero])?);
        }
        Ok(())
    }

    pub(super) fn seed_private_maps(&mut self, iteration: u32, lanes: &mut [Value]) -> Result<()> {
        for lane in self.private_maps.lanes[iteration as usize].clone() {
            let source = &mut lanes[lane.offset];
            if lane.copy_seed {
                let storage = lane.storage.ok_or_else(|| backend("missing thin private map slot"))?;
                let status = self.call("mech_thin_flow_copy_words", &[storage, *source])?;
                self.check_status(status);
                *source = storage;
            }
            if let Some(view) = lane.coordinate_view {
                self.capture_coordinate_view(view, *source)?;
            }
        }
        Ok(())
    }
}
