//! Exact identities for collection extents and publication.
use super::{
    super::{
        layout::Layout,
        recipes::{self, Recipe},
    },
    admission::{LayoutDomain, port_in},
    countdown::Pass,
};
use crate::native_artifact::program::{
    compact_invocation::collection_work::{Atom, Extent},
    prepare::collection_progress::{CollectionProgress, range_maximum},
};
use mech_core::{IntegerWidth, SchemaBody, ValueData};
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeCollectionPrimitive as Primitive,
    NativeCollectionSource as Source, NativeControlLoop as Loop, NativeMatchValue as Value,
    NativeProgramFacts as Facts, NativeProgramProducerRole as Producer,
    NativeScalarAggregateAction as Aggregate,
};
use std::collections::BTreeSet;

pub(super) type Refusal = (u32, &'static str);
const ROW_SOURCE: &str = "checked collection source must trace to one public U8 row";
const RANGE_SOURCE: &str =
    "checked collection requires a public U8 row or a selected unstepped U64 range";
const ENDPOINT: &str =
    "checked range endpoint must trace to a U64 literal, public U64, or public U8 length";
const AMBIGUOUS: &str = "checked collection extent has different reaching origins";
const RESULT: &str = "checked collection must publish its own finished byte row";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Goal {
    Row,
    Endpoint,
    Publication(u32),
    UseRow,
}
impl Goal {
    fn refusal(self, domain: LayoutDomain) -> &'static str {
        match self {
            Self::UseRow => {
                "checked composition row must trace to an admitted public loan or finished builder"
            }
            Self::Row if domain == LayoutDomain::Bytes => ROW_SOURCE,
            Self::Row => "checked collection source must trace to one public unsigned row",
            Self::Endpoint if domain == LayoutDomain::Bytes => ENDPOINT,
            Self::Endpoint => {
                "checked range endpoint must trace to a U64 literal, public U64, or public unsigned row length"
            }
            Self::Publication(_) if domain == LayoutDomain::Bytes => RESULT,
            Self::Publication(_) => "checked collection must publish its own finished unsigned row",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Origin {
    Entry(Atom),
    Finish(u32),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct Trace {
    pub value: u32,
    pub lane: usize,
    pub width: usize,
    pub goal: Goal,
}
impl Trace {
    fn from(layout: &Layout, value: Value, goal: Goal) -> Self {
        Self {
            value: value.get(),
            lane: 0,
            width: layout.ty(value.get()).words,
            goal,
        }
    }

    pub(super) fn transport(self, recipe: &Recipe) -> Option<Self> {
        let through = |source: Value, lane| {
            Some(Self {
                value: source.get(),
                lane,
                ..self
            })
        };
        match recipe {
            Recipe::Aggregate(Aggregate::Copy { source, output }) if output.get() == self.value => {
                through(*source, self.lane)
            }
            Recipe::Aggregate(Aggregate::Project {
                source,
                output,
                offset,
                guards,
            })
            | Recipe::Aggregate(Aggregate::Observe {
                source,
                output,
                offset,
                guards,
                ordinal: None,
            }) if output.get() == self.value && guards.is_empty() => {
                through(*source, offset.checked_add(self.lane)?)
            }
            Recipe::Aggregate(Aggregate::Pack { output, words }) if output.get() == self.value => {
                let lanes = words.get(self.lane..self.lane.checked_add(self.width)?)?;
                match *lanes.first()? {
                    Word::Scalar(value) if self.width == 1 => through(value, 0),
                    Word::Field(value, first)
                        if lanes.iter().enumerate().all(|(i, word)| {
                            matches!(word, Word::Field(v, lane)
                            if *v == value && first.checked_add(i) == Some(*lane))
                        }) =>
                    {
                        through(value, first)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn follow(self, recipe: &Recipe, layout: &Layout) -> Option<Self> {
        match recipe {
            Recipe::Length { source, output }
                if self.goal == Goal::Endpoint && output.get() == self.value =>
            {
                Some(Self::from(layout, *source, Goal::Row))
            }
            _ => self.transport(recipe),
        }
    }
}

fn trace(
    facts: &Facts<'_>,
    layout: &Layout,
    value: Value,
    goal: Goal,
    frontier: u32,
    domain: LayoutDomain,
) -> Result<Origin, Refusal> {
    trace_from(
        facts,
        layout,
        Trace::from(layout, value, goal),
        frontier,
        domain,
    )
}

pub(super) fn trace_from(
    facts: &Facts<'_>,
    layout: &Layout,
    initial: Trace,
    frontier: u32,
    domain: LayoutDomain,
) -> Result<Origin, Refusal> {
    trace_with_pass(facts, layout, initial, frontier, domain, None)
}

fn trace_with_pass(
    facts: &Facts<'_>,
    layout: &Layout,
    initial: Trace,
    frontier: u32,
    domain: LayoutDomain,
    countdown: Option<&Pass<'_, '_>>,
) -> Result<Origin, Refusal> {
    let plan = facts.plan();
    let mut origin = None;
    let mut active = BTreeSet::new();
    let mut done = BTreeSet::new();
    let mut pending = vec![(initial, frontier, false)];
    while let Some((key, at, leave)) = pending.pop() {
        if leave {
            active.remove(&key);
            done.insert(key);
            continue;
        }
        if done.contains(&key) {
            continue;
        }
        let refuse = |site| (site, key.goal.refusal(domain));
        let width = layout.ty(key.value).words;
        if key
            .lane
            .checked_add(key.width)
            .is_none_or(|end| end > width)
            || !active.insert(key)
        {
            return Err(refuse(at));
        }
        pending.push((key, at, true));
        if let Some(pass) = countdown
            && key.value == pass.tail.carrier().get()
        {
            let seed = pass.invariant(key).ok_or((
                at,
                "checked Tail child row or extent changes across the latch",
            ))?;
            pending.push((seed, pass.tail.initialize(), false));
            continue;
        }
        let whole = key.lane == 0 && key.width == width;
        let body = plan.values()[key.value as usize].definition().body();
        let mut found = false;
        for def in facts.definition_sites(key.value).map_err(|r| (at, r))? {
            // Begin creates a private builder. It does not initialize the public value.
            if def.role() == Producer::CollectionBuilder {
                continue;
            }
            let site = def.site().unwrap_or(at);
            if def.site().is_some() && !facts.is_reachable(site).map_err(|r| (site, r))? {
                continue;
            }
            found = true;
            let terminal = match def.role() {
                Producer::Input if whole => {
                    let (index, input) = plan
                        .inputs()
                        .iter()
                        .enumerate()
                        .find(|(_, input)| input.value().get() == key.value)
                        .ok_or_else(|| refuse(site))?;
                    Origin::Entry(match key.goal {
                        Goal::Endpoint
                            if body == &SchemaBody::UnsignedInteger(IntegerWidth::W64) =>
                        {
                            Atom::Input(index)
                        }
                        Goal::Row | Goal::UseRow
                            if port_in(input.ty().definition(), domain)
                                .is_ok_and(|p| p.admits_row()) =>
                        {
                            Atom::Length(index)
                        }
                        _ => return Err(refuse(site)),
                    })
                }
                Producer::Constant if key.goal == Goal::Endpoint && whole => {
                    let value = plan
                        .constants()
                        .iter()
                        .find_map(|c| {
                            if c.value().get() == key.value
                                && let ValueData::U64(value) = c.constant().data()
                            {
                                Some(*value)
                            } else {
                                None
                            }
                        })
                        .ok_or_else(|| refuse(site))?;
                    Origin::Entry(Atom::Literal(value))
                }
                Producer::MaterializedCollection
                    if (key.goal == Goal::Publication(site) || key.goal == Goal::UseRow)
                        && whole =>
                {
                    Origin::Finish(site)
                }
                _ if def.site().is_some() => {
                    let recipe =
                        recipes::derive(plan, layout, site as usize).map_err(|_| refuse(site))?;
                    // A private row remains private when opened at a tuple
                    // boundary. Only follow its owner for use confinement.
                    // This cannot certify an extent, publication or mutation.
                    let next = if key.goal == Goal::UseRow
                        && whole
                        && domain.row(body).is_some()
                        && let Some((source, output)) =
                            super::bounded::opened_row(plan, site as usize, &recipe)
                        && output.get() == key.value
                        && layout.ty(source.get()).words == width
                    {
                        Trace::from(layout, source, key.goal)
                    } else {
                        key.follow(&recipe, layout).ok_or_else(|| refuse(site))?
                    };
                    pending.push((next, site, false));
                    continue;
                }
                _ => return Err(refuse(site)),
            };
            if origin.replace(terminal).is_some_and(|old| old != terminal) {
                return Err((site, AMBIGUOUS));
            }
        }
        if !found {
            return Err(refuse(at));
        }
    }
    origin.ok_or((frontier, initial.goal.refusal(domain)))
}

pub(super) fn resolve(
    facts: &Facts<'_>,
    layout: &Layout,
    proof: CollectionProgress,
    domain: LayoutDomain,
    countdown: Option<&Pass<'_, '_>>,
) -> Result<Extent, Refusal> {
    let plan = facts.plan();
    let Loop::Collection(generator) = &plan.iterations()[proof.iteration as usize] else {
        unreachable!("local collection proof")
    };
    let range_source = if domain == LayoutDomain::Bytes {
        RANGE_SOURCE
    } else {
        "checked collection requires a public unsigned row or a selected unstepped U64 range"
    };
    match generator.source() {
        Source::Value(value) => {
            let Some(kind) = domain.row(plan.values()[value.get() as usize].definition().body())
            else {
                return Err((proof.initialize, range_source));
            };
            let Origin::Entry(Atom::Length(port)) = trace_with_pass(
                facts,
                layout,
                Trace::from(layout, *value, Goal::Row),
                proof.initialize,
                domain,
                countdown,
            )?
            else {
                unreachable!("row identity proof")
            };
            if domain.row(plan.inputs()[port].ty().definition().body()) != Some(kind) {
                return Err((
                    proof.initialize,
                    "checked collection source element kind differs from its public row",
                ));
            }
            Ok(Extent::Row(port))
        }
        Source::U64Range(cursor) => {
            let endpoint = |value| match trace_with_pass(
                facts,
                layout,
                Trace::from(layout, value, Goal::Endpoint),
                cursor.prepare(),
                domain,
                countdown,
            )? {
                Origin::Entry(atom) => Ok(atom),
                Origin::Finish(_) => unreachable!("range endpoint proof"),
            };
            let [start, end] = *cursor.operands();
            let inclusive = match cursor.template().primitive() {
                Primitive::RangeInclusive => true,
                Primitive::RangeExclusive => false,
                _ => return Err((cursor.prepare(), range_source)),
            };
            Ok(Extent::Range {
                start: endpoint(start)?,
                end: endpoint(end)?,
                inclusive,
                maximum: range_maximum(),
            })
        }
    }
}

pub(super) fn publication(
    facts: &Facts<'_>,
    layout: &Layout,
    result: Value,
    finish: u32,
    domain: LayoutDomain,
) -> Result<(), Refusal> {
    trace(
        facts,
        layout,
        result,
        Goal::Publication(finish),
        finish,
        domain,
    )
    .map(|_| ())
}

pub(super) fn row_origin(
    facts: &Facts<'_>,
    layout: &Layout,
    value: u32,
    lane: usize,
    site: u32,
    countdown: Option<&Pass<'_, '_>>,
) -> Result<Option<u32>, Refusal> {
    let initial = Trace {
        value,
        lane,
        width: super::super::layout::ARRAY_WORDS,
        goal: Goal::UseRow,
    };
    match trace_with_pass(
        facts,
        layout,
        initial,
        site,
        LayoutDomain::UnsignedRows,
        countdown,
    )? {
        Origin::Entry(Atom::Length(_)) => Ok(None),
        Origin::Finish(finish) => Ok(Some(finish)),
        _ => unreachable!("proved row identity"),
    }
}
