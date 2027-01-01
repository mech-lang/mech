//! Sequential countdown summaries for an exported byte range.
use super::{
    super::{layout::Layout, recipes::Recipe},
    admission::LayoutDomain,
    bounded::refuse,
    countdown::{Countdown, Pass},
    extent::{self, Goal, Origin, Refusal, Trace},
    invalid,
    loop_regions::Regions,
};
use crate::native_artifact::{
    NativeCompileError,
    program::{
        compact_invocation::collection_work::Atom,
        prepare::collection_progress::{CollectionProgress, range_maximum},
    },
};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive, NativeCollectionSource, NativeControlLoop as Loop,
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeMatchValue as Value,
    NativeProgramArtifactPlan as Plan, NativeProgramCollection, NativeProgramFacts as Facts,
    NativeScalarKind, NativeScalarOp,
};
use std::collections::{BTreeMap, BTreeSet};

type Graph = BTreeMap<u32, Vec<u32>>;

pub(super) fn order(
    plan: &Plan,
    regions: &Regions<u32>,
    tails: &[u32],
    graph: &Graph,
) -> Result<Vec<u32>, NativeCompileError> {
    let facts = plan.facts();
    let tail = |id: u32| match &plan.iterations()[id as usize] {
        Loop::Tail(tail) => tail,
        _ => unreachable!("scan Tail"),
    };
    let mut prior = BTreeMap::new();
    for &id in tails {
        let scan = tail(id);
        let region = &regions.blocks[&id];
        if regions.parents[&id].is_some()
            || facts.strictly_dominates(scan.initialize(), scan.exit()) != Ok(true)
            || facts.strictly_dominates(scan.finish(), scan.exit()) != Ok(true)
            || region.contains(&scan.finish())
            || region.contains(&scan.exit())
            || graph[&scan.exit()].is_empty()
        {
            return Err(refuse(
                plan,
                scan.header() as usize,
                "checked scan must have a unique outermost entry and exit",
            ));
        }
        let predecessors = tails
            .iter()
            .filter(|&&other| {
                other != id
                    && facts.strictly_dominates(tail(other).exit(), scan.initialize()) == Ok(true)
            })
            .count();
        if prior.insert(predecessors, id).is_some() {
            return Err(invalid(
                "checked scans must execute sequentially on successful paths",
            ));
        }
    }
    Ok(prior.into_values().collect())
}

/// Follow only unguarded scalar transports with one definition. A source join
/// that can deliver different values is deliberately outside this rule.
fn origin(
    facts: &Facts<'_>,
    actions: &[Recipe],
    mut key: Trace,
    frontier: u32,
    stop: impl Fn(Trace) -> bool,
    reason: &'static str,
) -> Result<(Trace, Option<u32>), Refusal> {
    let mut seen = BTreeSet::new();
    let mut at = frontier;
    while seen.insert(key) {
        if stop(key) {
            return Ok((key, None));
        }
        let [def] = facts.definition_sites(key.value).map_err(|r| (at, r))? else {
            return Err((at, reason));
        };
        let Some(site) = def.site() else {
            return Ok((key, None));
        };
        if facts.strictly_dominates(site, at) != Ok(true) {
            return Err((at, reason));
        }
        let Some(next) = key.transport(&actions[site as usize]) else {
            return Ok((key, Some(site)));
        };
        key = next;
        at = site;
    }
    Err((at, reason))
}

fn scalar(value: Value) -> Trace {
    Trace {
        value: value.get(),
        lane: 0,
        width: 1,
        goal: Goal::Endpoint,
    }
}

fn addition(plan: &Plan, key: Trace, site: u32) -> Option<[Value; 2]> {
    let Action::Scalar(Scalar::Primitive {
        op: NativeScalarOp::U64Add,
        operands,
        output,
    }) = plan.blocks()[site as usize].action()
    else {
        return None;
    };
    (key.lane == 0 && key.value == output.get()).then_some(())?;
    operands.as_ref().try_into().ok()
}

pub(super) fn range(
    facts: &Facts<'_>,
    layout: &Layout,
    actions: &[Recipe],
    cursor: CollectionProgress,
    passes: &[Pass<'_, '_>],
) -> Result<(u64, u32), Refusal> {
    let plan = facts.plan();
    let Loop::Collection(generator) = &plan.iterations()[cursor.iteration as usize] else {
        unreachable!("collection cursor");
    };
    let reason = "checked scan export requires an exclusive range from zero to the checked sum of the scan results";
    let NativeCollectionSource::U64Range(range) = generator.source() else {
        return Err((cursor.initialize, reason));
    };
    let [start, end] = *range.operands();
    let site = range.prepare();
    if range.template().primitive() != NativeCollectionPrimitive::RangeExclusive
        || extent::trace_from(facts, layout, scalar(start), site, LayoutDomain::Bytes)
            != Ok(Origin::Entry(Atom::Literal(0)))
    {
        return Err((site, reason));
    }
    let mut results = BTreeMap::new();
    for pass in passes {
        let result = pass.tail.result().get();
        if plan.values()[result as usize].scalar_kind() != Some(NativeScalarKind::U64) {
            return Err((
                pass.tail.exit(),
                "checked scan must return a scalar U64 total",
            ));
        }
        results.insert(result, pass.tail.exit());
    }
    let mut used = BTreeSet::new();
    let mut additions = BTreeSet::new();
    let mut pending = vec![(scalar(end), site)];
    while let Some((value, at)) = pending.pop() {
        let (key, definition) = origin(
            facts,
            actions,
            value,
            at,
            |key| key.lane == 0 && results.contains_key(&key.value),
            reason,
        )?;
        if let Some(&exit) = results.get(&key.value) {
            if key.lane != 0
                || !used.insert(key.value)
                || facts.strictly_dominates(exit, at) != Ok(true)
            {
                return Err((at, reason));
            }
        } else {
            let definition = definition.ok_or((at, reason))?;
            let [left, right] = addition(plan, key, definition).ok_or((definition, reason))?;
            if !additions.insert(definition) || additions.len() >= passes.len() {
                return Err((definition, reason));
            }
            pending.extend([(scalar(left), definition), (scalar(right), definition)]);
        }
    }
    if used.len() != results.len() {
        return Err((site, reason));
    }
    Ok((range_maximum(), site))
}

pub(super) fn accumulator(
    facts: &Facts<'_>,
    layout: &Layout,
    actions: &[Recipe],
    pass: &Pass<'_, '_>,
    rank: &Countdown,
    builder: &NativeProgramCollection,
    graph: &Graph,
    cuts: &BTreeSet<(u32, u32)>,
) -> Result<(), Refusal> {
    let tail = pass.tail;
    let reason = "checked scan accumulator must add the finished child length exactly once to the previous total";
    let Atom::Literal(seed) = rank.seed else {
        return Err((tail.initialize(), "checked scan rank needs a literal seed"));
    };
    if seed.checked_add(1).is_none() {
        return Err((
            tail.initialize(),
            "checked scan seed plus its terminal visit overflows",
        ));
    }
    let (result, site) = origin(
        facts,
        actions,
        scalar(tail.returned()),
        tail.finish(),
        |_| false,
        reason,
    )?;
    let site = site.ok_or((tail.finish(), reason))?;
    let operands = addition(facts.plan(), result, site).ok_or((site, reason))?;
    let carrier = |key: Trace| key.value == tail.carrier().get();
    let mut previous = None;
    let mut child_length = false;
    for value in operands {
        let (key, action) = origin(facts, actions, scalar(value), site, carrier, reason)?;
        if carrier(key) {
            if previous.replace(key).is_some() || key.lane == rank.lane {
                return Err((site, reason));
            }
        } else if let Some(action) = action
            && let Recipe::Length { source, output } = &actions[action as usize]
            && key.value == output.get()
            && extent::row_origin(facts, layout, source.get(), 0, action, Some(pass))?
                == Some(builder.finish())
            && facts.strictly_dominates(builder.finish(), action) == Ok(true)
            && !child_length
        {
            child_length = true;
        } else {
            return Err((site, reason));
        }
    }
    let previous = previous.filter(|_| child_length).ok_or((site, reason))?;
    let entry = Trace {
        value: tail.seed().get(),
        ..previous
    };
    if extent::trace_from(facts, layout, entry, tail.initialize(), LayoutDomain::Bytes)
        != Ok(Origin::Entry(Atom::Literal(0)))
    {
        return Err((
            tail.initialize(),
            "checked scan accumulator must start at zero",
        ));
    }
    let next = Trace {
        value: tail.next().get(),
        ..previous
    };
    let reaches_update = |key| key == result;
    if origin(facts, actions, next, tail.latch(), reaches_update, reason)? != (result, None)
        || facts.strictly_dominates(site, tail.latch()) != Ok(true)
    {
        return Err((tail.latch(), reason));
    }
    // Dominance from the entry alone can describe an earlier visit. Cut the
    // backedges and check that each current visit reaches the update before
    // either successful exit.
    let mut pending = vec![tail.body()];
    let mut visited = BTreeSet::new();
    while let Some(here) = pending.pop() {
        if here == site || !visited.insert(here) {
            continue;
        }
        if here == tail.latch() || here == tail.finish() {
            return Err((here, reason));
        }
        pending.extend(
            graph[&here]
                .iter()
                .copied()
                .filter(|&next| !cuts.contains(&(here, next))),
        );
    }
    Ok(())
}
