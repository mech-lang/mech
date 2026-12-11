//! A private tail-carried set can accumulate the same elements its difference
//! rejects on the next visit. No other reader can observe the old set.
use super::{
    Action, Flow, Helper, Id, Loop, NativeStructuralStep, P, Plan, Read, Result, S, Scalar, Value,
    backend, width, word_set, word_set_cardinality,
};
use crate::native_artifact::program::prepare::collection_reductions::after;
use mech_engine::ComprehensionKind;
use mech_engine::native_artifact::{NativeProgramFacts, NativeTailLoop};

#[derive(Clone, Copy)]
pub(super) struct Difference {
    pub(super) membership: Id,
    pub(super) producer: Option<Id>,
}

#[derive(Clone, Copy)]
struct Carrier {
    lane: usize,
    storage: Option<Value>,
}

pub(super) struct Edits {
    carriers: Vec<Option<Carrier>>,
    differences: Vec<Option<Difference>>,
    unions: Vec<Option<Id>>,
    collectors: Vec<Option<Id>>,
}

impl Edits {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>) -> Self {
        let plan = facts.plan();
        let values = plan.values().len();
        let mut edits = Self {
            carriers: vec![None; plan.iterations().len()],
            differences: vec![None; values],
            unions: vec![None; values],
            collectors: vec![None; values],
        };
        for (site, block) in plan.blocks().iter().enumerate() {
            let Some(iteration) = block.iteration() else {
                continue;
            };
            let Loop::Tail(tail) = &plan.iterations()[iteration as usize] else {
                continue;
            };
            if edits.carriers[iteration as usize].is_some() {
                continue;
            }
            let Some((difference, union, membership, lane, producer)) =
                update(facts, tail, iteration, site as u32)
            else {
                continue;
            };
            edits.carriers[iteration as usize] = Some(Carrier {
                lane,
                storage: None,
            });
            edits.differences[difference.get() as usize] = Some(Difference {
                membership,
                producer,
            });
            edits.unions[union.get() as usize] = Some(membership);
            if let Some(producer) = producer {
                edits.collectors[producer.get() as usize] = Some(membership);
            }
        }
        edits
    }

    pub(super) fn difference(&self, output: Id) -> Option<Difference> {
        self.differences[output.get() as usize]
    }

    pub(super) fn union(&self, output: Id) -> Option<Id> {
        self.unions[output.get() as usize]
    }

    pub(super) fn collecting(&self, output: Id) -> Option<Id> {
        self.collectors[output.get() as usize]
    }

    pub(super) fn owns_lane(&self, iteration: usize, lane: usize) -> bool {
        self.carriers[iteration].is_some_and(|carrier| carrier.lane == lane)
    }
}

fn update(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    iteration: u32,
    site: u32,
) -> Option<(Id, Id, Id, usize, Option<Id>)> {
    let plan = facts.plan();
    let Action::LibraryCall {
        template,
        operands,
        output: difference,
    } = plan.blocks()[site as usize].action()
    else {
        return None;
    };
    let &[input, membership] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != P::SetDifference || !word_set(template.output().body()) {
        return None;
    }
    let union_site = after(plan, site)?;
    let union_block = &plan.blocks()[union_site as usize];
    let Action::LibraryCall {
        template,
        operands,
        output: union,
    } = union_block.action()
    else {
        return None;
    };
    let same_update = operands.as_ref() == [membership, *difference]
        || operands.as_ref() == [*difference, membership];
    if template.primitive() != P::SetUnion
        || union_block.iteration() != Some(iteration)
        || !word_set(template.output().body())
        || !same_update
        || facts.read_roles(membership).ok()? != [Read::Action(site), Read::Action(union_site)]
    {
        return None;
    }

    let definition = facts.definition_sites(membership.get()).ok()?;
    let [definition] = definition else {
        return None;
    };
    let projection = definition.site()?;
    let block = &plan.blocks()[projection as usize];
    let Action::Structural { source, path, .. } = block.action() else {
        return None;
    };
    let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
        return None;
    };
    if *source != tail.carrier() || block.iteration() != Some(iteration) {
        return None;
    }
    let S::Tuple(fields) = plan.values()[source.get() as usize].definition().body() else {
        return None;
    };
    let field = usize::try_from(*ordinal).ok()?;
    if !word_set(fields.get(field)?) || !facts.read_roles(*source).ok()?.iter().all(|read| {
        let Read::Action(site) = *read else { return false };
        site == projection || matches!(plan.blocks()[site as usize].action(),
            Action::Structural { source: peer, path, .. } if *peer == *source
                && matches!(path.as_ref(), [NativeStructuralStep::TupleItem { ordinal: other }, ..] if other != ordinal))
    }) {
        return None;
    }

    let (pack, arguments) = tail_arguments(facts, tail.next(), iteration)?;
    if arguments.get(field) != Some(union)
        || arguments.iter().filter(|&value| value == union).count() != 1
        || facts.read_roles(*union).ok()? != [Read::Action(pack)]
    {
        return None;
    }
    let lane = fields[..field].iter().try_fold(0_usize, |lanes, schema| {
        lanes.checked_add(width(schema).ok()?)
    })?;
    let producer = plan
        .collections()
        .iter()
        .find(|collection| {
            collection.kind() == ComprehensionKind::Set
                && collection.output() == input
                && collection.parent() == Some(iteration)
                && facts
                    .read_roles(input)
                    .is_ok_and(|reads| reads == [Read::Action(site)])
                && matches!(
                    word_set_cardinality(plan.values()[input.get() as usize].definition()),
                    Ok(None)
                )
                && facts.strictly_dominates(projection, collection.begin()) == Ok(true)
        })
        .map(|_| input);
    Some((*difference, *union, membership, lane, producer))
}

fn tail_arguments<'a>(
    facts: &NativeProgramFacts<'a>,
    mut value: Id,
    iteration: u32,
) -> Option<(u32, &'a [Id])> {
    let plan = facts.plan();
    let mut read = Read::LoopNext(iteration);
    for _ in 0..16 {
        if facts.read_roles(value).ok()? != [read] {
            return None;
        }
        let [definition] = facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        let site = definition.site()?;
        match plan.blocks()[site as usize].action() {
            Action::Scalar(Scalar::Copy { source, .. }) => {
                value = *source;
                read = Read::Action(site);
            }
            Action::LibraryCall {
                template, operands, ..
            } if matches!(template.primitive(), P::CompositePack(_)) => {
                return Some((site, operands.as_ref()));
            }
            _ => return None,
        }
    }
    None
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_memberships(&mut self) -> Result<()> {
        let zero = self.iconst(0);
        for carrier in self.seen_sets.carriers.iter_mut().flatten() {
            carrier.storage = Some(self.body.handle(Helper::Zeroed, &[zero])?);
        }
        Ok(())
    }

    pub(super) fn seed_membership(&mut self, iteration: u32, lanes: &mut [Value]) -> Result<()> {
        if let Some(carrier) = self.seen_sets.carriers[iteration as usize] {
            let storage = carrier
                .storage
                .ok_or_else(|| backend("missing thin membership buffer"))?;
            let seed = &mut lanes[carrier.lane];
            let status = self.call("mech_thin_flow_seed_membership", &[storage, *seed])?;
            self.check_status(status);
            *seed = storage;
        }
        Ok(())
    }
}
