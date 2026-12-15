//! Batch pure, indexed breadth-first searches. Only verified layer observations
//! are fused. Other graph storage and initial states use the ordinary loop.
use super::{
    Action, CountKeyKind, End, Flow, Id, IntCC, Loop, MemFlags, NativeStructuralObservation,
    NativeStructuralStep, P, Plan, Result, Scalar, Term, U64, ValueData, backend, library,
    pair_index, pair_set, types, unrestricted_row, word_set, word_set_cardinality,
};
use crate::native_artifact::program::prepare::collection_reductions::{after, identity_source};
use cranelift_codegen::ir::InstBuilder;
use mech_engine::native_artifact::{
    NativeProgramCollection, NativeProgramFacts, NativeScalarOp, NativeTailLoop,
};

#[derive(Clone, Copy)]
pub(super) struct Search {
    expansion: pair_index::Expansion,
    continuation: u32,
    result: SearchResult,
}

impl Search {
    pub(super) fn relation(self) -> Id {
        self.expansion.source
    }
}

#[derive(Clone, Copy)]
enum SearchResult {
    ProbeDistances,
    LastLayerSum,
}

struct LayerStep {
    expansion: pair_index::Expansion,
    next: Id,
    seen: Id,
}

struct Path<'p> {
    plan: &'p Plan,
    site: u32,
}

impl<'p> Path<'p> {
    fn jump_after(&mut self, site: u32) -> Option<()> {
        self.site = after(self.plan, site)?;
        Some(())
    }

    fn take(&mut self) -> Option<&'p Action> {
        let site = self.site;
        self.jump_after(site)?;
        Some(self.plan.blocks().get(site as usize)?.action())
    }

    fn project(&mut self, carrier: Id, field: u32) -> Option<Id> {
        let Action::Structural {
            source,
            path,
            observation,
            output,
        } = self.take()?
        else {
            return None;
        };
        (*source == carrier
            && matches!(path.as_ref(), [NativeStructuralStep::TupleItem { ordinal }] if *ordinal == field)
            && matches!(observation, NativeStructuralObservation::U64 | NativeStructuralObservation::CanonicalValue))
            .then_some(*output)
    }

    fn library(&mut self, operation: P) -> Option<(&'p [Id], Id)> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.take()?
        else {
            return None;
        };
        // Set operations infer their bounds from the operands. Enforce
        // cardinality separately where the plan materializes collections.
        (template.primitive() == operation).then_some((operands.as_ref(), *output))
    }

    fn primitive(&mut self, operation: NativeScalarOp) -> Option<(&'p [Id], Id)> {
        let Action::Scalar(Scalar::Primitive {
            op,
            operands,
            output,
        }) = self.take()?
        else {
            return None;
        };
        (*op == operation).then_some((operands.as_ref(), *output))
    }

    fn collection(&self) -> Option<&'p NativeProgramCollection> {
        let Action::CollectionBegin { collection } =
            self.plan.blocks().get(self.site as usize)?.action()
        else {
            return None;
        };
        self.plan.collections().get(*collection as usize)
    }

    fn empty_test(&mut self, value: Id) -> Option<Id> {
        let ([source, empty], output) = self.library(P::SetSubset)? else {
            return None;
        };
        if *source != value || !empty_set(self.plan, *empty) {
            return None;
        }
        Some(output)
    }
}

fn constant(plan: &Plan, id: Id) -> Option<&ValueData> {
    plan.constants()
        .iter()
        .find(|constant| constant.value() == id)
        .map(|constant| constant.constant().data())
}

fn open_set(plan: &Plan, value: Id) -> bool {
    matches!(
        word_set_cardinality(plan.values()[value.get() as usize].definition()),
        Ok(None)
    )
}

fn empty_set(plan: &Plan, value: Id) -> bool {
    matches!(constant(plan, value), Some(ValueData::Set(set)) if set.elements().is_empty())
}

fn pair_matches(operands: &[Id], a: Id, b: Id) -> bool {
    operands == [a, b] || operands == [b, a]
}

// Match canonical boolean dispatch, including the pair of literal arms
// produced for a Bool match. Its final rejection is unreachable.
pub(super) fn boolean_arms(plan: &Plan, pc: u32, value: Id) -> Option<(u32, u32)> {
    let block = plan.blocks().get(pc as usize)?;
    if !matches!(block.action(), Action::Scalar(Scalar::None)) {
        return None;
    }
    match block.terminator() {
        Term::Scalar(End::Branch { condition, yes, no }) if condition == value => Some((yes, no)),
        Term::Scalar(End::LiteralBranch {
            left,
            right,
            yes,
            no,
        }) if left == value => {
            let Some(ValueData::Bool(first)) = constant(plan, right) else {
                return None;
            };
            let second = plan.blocks().get(no as usize)?;
            if !matches!(second.action(), Action::Scalar(Scalar::None)) {
                return None;
            }
            let Term::Scalar(End::LiteralBranch {
                left,
                right,
                yes: alternate,
                no: reject,
            }) = second.terminator()
            else {
                return None;
            };
            let rejection = plan.blocks().get(reject as usize)?;
            if left != value
                || !matches!(constant(plan, right), Some(ValueData::Bool(other)) if other != first)
                || !matches!(rejection.action(), Action::Scalar(Scalar::None))
                || !matches!(rejection.terminator(), Term::Scalar(End::Reject))
            {
                return None;
            }
            Some(if *first {
                (yes, alternate)
            } else {
                (alternate, yes)
            })
        }
        _ => None,
    }
}

fn copies_to(plan: &Plan, mut pc: u32, mut from: Id, to: Id, end: u32) -> bool {
    for _ in 0..16 {
        if pc == end {
            return from == to;
        }
        let Some(block) = plan.blocks().get(pc as usize) else {
            return false;
        };
        match block.action() {
            Action::Scalar(Scalar::None) => {}
            Action::Scalar(Scalar::Copy { source, output }) if *source == from => from = *output,
            _ => return false,
        }
        let Term::Scalar(End::Jump(next)) = block.terminator() else {
            return false;
        };
        pc = next;
    }
    false
}

pub(super) fn seed_operands<'p>(
    facts: &NativeProgramFacts<'p>,
    tail: &NativeTailLoop,
    fields: usize,
) -> Option<&'p [Id]> {
    let plan = facts.plan();
    let [definition] = facts.definition_sites(tail.seed().get()).ok()? else {
        return None;
    };
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks().get(definition.site()? as usize)?.action()
    else {
        return None;
    };
    (template.primitive() == P::CompositePack(fields) && *output == tail.seed())
        .then_some(operands.as_ref())
}

pub(super) fn root_continuation(plan: &Plan, tail: &NativeTailLoop) -> Option<u32> {
    if tail.parent().is_some() {
        return None;
    }
    let exit = plan.blocks().get(tail.exit() as usize)?;
    if !matches!(exit.action(), Action::Scalar(Scalar::Copy { source, output })
        if *source == tail.returned() && *output == tail.result())
    {
        return None;
    }
    let Term::Scalar(End::Jump(continuation)) = exit.terminator() else {
        return None;
    };
    Some(continuation)
}

fn indexed_layer(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    path: &mut Path<'_>,
    frontier: Id,
    visited: Id,
    expansions: &[Option<pair_index::Expansion>],
) -> Option<LayerStep> {
    let plan = path.plan;
    let adjacent = path.collection()?;
    let [outer, _] = adjacent.generators() else {
        return None;
    };
    let expansion = expansions[*outer as usize]?;
    if expansion.frontier != frontier
        || expansion.membership != visited
        || !open_set(plan, adjacent.output())
    {
        return None;
    }
    let relation = plan
        .collections()
        .iter()
        .find(|item| item.output() == expansion.source)?;
    if facts.strictly_dominates(relation.finish(), tail.initialize()) != Ok(true) {
        return None;
    }

    path.jump_after(adjacent.finish())?;
    let (operands, next) = path.library(P::SetDifference)?;
    if operands != [adjacent.output(), visited] {
        return None;
    }
    let (operands, seen) = path.library(P::SetUnion)?;
    pair_matches(operands, visited, next).then_some(LayerStep {
        expansion,
        next,
        seen,
    })
}

fn arm_entry(plan: &Plan, site: u32) -> Option<u32> {
    let block = plan.blocks().get(site as usize)?;
    if matches!(block.action(), Action::Scalar(Scalar::None)) {
        return after(plan, site);
    }
    Some(site)
}

pub(super) fn observe_probes(
    plan: &Plan,
    site: u32,
    builders: &[Option<library::CanonicalSetBuilder>],
    unions: &[Option<library::TaggedSetUnion>],
    depth: Id,
    frontier: Id,
    pending: Id,
    prior: Id,
) -> Option<(Id, Id, u32)> {
    let mut path = Path { plan, site };
    let (operands, found) = path.library(P::SetIntersection)?;
    if !pair_matches(operands, frontier, pending) {
        return None;
    }

    // The only observation of a layer is a tagged pair for each pending
    // vertex it contains. Both comprehensions have existing pure witnesses.
    let measured = path.collection()?;
    let [measured_iteration] = measured.generators() else {
        return None;
    };
    let Some(library::CanonicalSetBuilder::Copy { source: merged, .. }) =
        builders[*measured_iteration as usize]
    else {
        return None;
    };
    path.jump_after(measured.begin())?;
    let tagged = path.collection()?;
    let [tagged_iteration] = tagged.generators() else {
        return None;
    };
    if !matches!(
        builders[*tagged_iteration as usize],
        Some(library::CanonicalSetBuilder::TaggedUnion)
    ) || after(plan, tagged.begin())
        != Some(
            plan.iterations()[*tagged_iteration as usize]
                .as_ref()
                .initialize(),
        )
    {
        return None;
    }
    path.jump_after(tagged.finish())?;
    let (_, joined) = path.library(P::SetUnion)?;
    let join = unions[joined.get() as usize]?;
    if joined != merged
        || join.prior != prior
        || join.keys != found
        || join.tag != depth
        || join.tag_first
        || path.site
            != plan.iterations()[*measured_iteration as usize]
                .as_ref()
                .initialize()
    {
        return None;
    }
    path.jump_after(measured.finish())?;
    let (operands, remaining) = path.library(P::SetDifference)?;
    if operands != [pending, found] {
        return None;
    }

    Some((measured.output(), remaining, path.site))
}

fn probe_loop(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    builders: &[Option<library::CanonicalSetBuilder>],
    unions: &[Option<library::TaggedSetUnion>],
    expansions: &[Option<pair_index::Expansion>],
) -> Option<Search> {
    let plan = facts.plan();
    let continuation = root_continuation(plan, tail)?;
    let [depth, initial, visited, probes, prior] = seed_operands(facts, tail, 5)? else {
        return None;
    };
    let kind = |id: Id| plan.values()[id.get() as usize].definition().body();
    if !matches!(constant(plan, *depth), Some(ValueData::U64(0)))
        || ![*initial, *visited, *probes]
            .iter()
            .all(|&id| word_set(kind(id)))
        || !pair_set(kind(*prior))
        || !empty_set(plan, *prior)
        || !pair_set(kind(tail.result()))
        || !open_set(plan, tail.result())
    {
        return None;
    }

    let mut path = Path {
        plan,
        site: after(plan, tail.body())?,
    };
    let depth = path.project(tail.carrier(), 0)?;
    let frontier = path.project(tail.carrier(), 1)?;
    let visited = path.project(tail.carrier(), 2)?;
    let pending = path.project(tail.carrier(), 3)?;
    let prior = path.project(tail.carrier(), 4)?;
    let (measured, remaining, site) = observe_probes(
        plan, path.site, builders, unions, depth, frontier, pending, prior,
    )?;
    path.site = site;

    let LayerStep {
        expansion,
        next,
        seen,
    } = indexed_layer(facts, tail, &mut path, frontier, visited, expansions)?;
    let next_empty = path.empty_test(next)?;
    let remaining_empty = path.empty_test(remaining)?;
    let (operands, done) = path.primitive(NativeScalarOp::BoolOr)?;
    if !pair_matches(operands, next_empty, remaining_empty) {
        return None;
    }
    let (finished, continuing) = boolean_arms(plan, path.site, done)?;
    if !copies_to(
        plan,
        finished,
        measured,
        tail.returned(),
        tail.finish(),
    ) {
        return None;
    }
    path.site = arm_entry(plan, continuing)?;
    let ([previous, one], next_depth) = path.primitive(NativeScalarOp::U64Add)? else {
        return None;
    };
    if *previous != depth || !matches!(constant(plan, *one), Some(ValueData::U64(1))) {
        return None;
    }
    let (args, packed) = path.library(P::CompositePack(5))?;
    if args != [next_depth, next, seen, remaining, measured]
        || !copies_to(plan, path.site, packed, tail.next(), tail.latch())
    {
        return None;
    }
    Some(Search {
        expansion,
        continuation,
        result: SearchResult::ProbeDistances,
    })
}

fn last_layer_sum(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    expansions: &[Option<pair_index::Expansion>],
) -> Option<Search> {
    let plan = facts.plan();
    let continuation = root_continuation(plan, tail)?;
    let [initial, visited] = seed_operands(facts, tail, 2)? else {
        return None;
    };
    let schema = |id: Id| plan.values()[id.get() as usize].definition();
    if !word_set(schema(*initial).body())
        || !word_set(schema(*visited).body())
        || schema(tail.result()).body() != &U64
    {
        return None;
    }

    let mut path = Path {
        plan,
        site: after(plan, tail.body())?,
    };
    let frontier = path.project(tail.carrier(), 0)?;
    let visited = path.project(tail.carrier(), 1)?;
    let LayerStep {
        expansion,
        next,
        seen,
    } = indexed_layer(facts, tail, &mut path, frontier, visited, expansions)?;
    let done = path.empty_test(next)?;
    let (finished, continuing) = boolean_arms(plan, path.site, done)?;

    path.site = arm_entry(plan, continuing)?;
    let (args, packed) = path.library(P::CompositePack(2))?;
    if args != [next, seen] || !copies_to(plan, path.site, packed, tail.next(), tail.latch()) {
        return None;
    }

    path.site = arm_entry(plan, finished)?;
    let Action::CollectionBegin { collection } = plan.blocks().get(path.site as usize)?.action()
    else {
        return None;
    };
    let row = path.collection()?;
    let input = row.output();
    if identity_source(plan, *collection)? != frontier
        || !unrestricted_row(schema(input), CountKeyKind::U64)
    {
        return None;
    }
    path.jump_after(row.finish())?;
    let (args, sum) = path.library(P::Sum)?;
    if args != [input]
        || schema(sum).body() != &U64
        || !copies_to(plan, path.site, sum, tail.returned(), tail.finish())
    {
        return None;
    }
    Some(Search {
        expansion,
        continuation,
        result: SearchResult::LastLayerSum,
    })
}

pub(super) fn searches(
    facts: &NativeProgramFacts<'_>,
    builders: &[Option<library::CanonicalSetBuilder>],
    unions: &[Option<library::TaggedSetUnion>],
    expansions: &[Option<pair_index::Expansion>],
) -> Vec<Option<Search>> {
    let plan = facts.plan();
    if cfg!(feature = "thin-general") {
        return vec![None; plan.iterations().len()];
    }
    plan.iterations()
        .iter()
        .map(|item| {
            let Loop::Tail(tail) = item else { return None };
            probe_loop(facts, tail, builders, unions, expansions)
                .or_else(|| last_layer_sum(facts, tail, expansions))
        })
        .collect()
}

impl Flow<'_, '_, '_> {
    pub(super) fn try_search(&mut self, search: Search, tail: &NativeTailLoop) -> Result<()> {
        let index = self.expansion_index(search.expansion)?;
        let result = tail.result();
        let seed = self.get(tail.seed());
        let (status, target) = match search.result {
            SearchResult::ProbeDistances => {
                let &[(0, target)] = self.result_buffers[result.get() as usize].as_slice() else {
                    return Ok(());
                };
                let [_, initial, seen, probes, _] = seed.as_slice() else {
                    return Err(backend("invalid thin distance search seed"));
                };
                let status = self.call(
                    "mech_thin_flow_probe_distances",
                    &[target, index, *initial, *seen, *probes],
                )?;
                (status, Some(target))
            }
            SearchResult::LastLayerSum => {
                let [initial, seen] = seed.as_slice() else {
                    return Err(backend("invalid thin final layer search seed"));
                };
                let status = self.call(
                    "mech_thin_flow_last_layer_sum",
                    &[self.scratch, index, *initial, *seen],
                )?;
                (status, None)
            }
        };

        let fallback = self.body.b.create_block();
        let finished = self.body.b.create_block();
        let declined = self.body.b.ins().icmp_imm(IntCC::Equal, status, -1);
        self.body
            .b
            .ins()
            .brif(declined, fallback, &[], finished, &[]);
        self.body.b.switch_to_block(finished);
        if target.is_none() {
            // The native helper uses status 2 for the checked U64 sum.
            let overflow = self.body.b.ins().icmp_imm(IntCC::Equal, status, 2);
            self.body.reject(overflow, self.body.overflow);
        }
        self.check_status(status);
        let value = target.unwrap_or_else(|| {
            self.body
                .b
                .ins()
                .load(types::I64, MemFlags::trusted(), self.scratch, 0)
        });
        self.write(result, &[value])?;
        self.body
            .b
            .ins()
            .jump(self.blocks[search.continuation as usize], &[]);
        self.body.b.switch_to_block(fallback);
        Ok(())
    }
}
