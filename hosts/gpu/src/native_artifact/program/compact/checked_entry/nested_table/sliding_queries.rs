//! Read-only cuts through the original full-window search and lazy probe.
use super::super::super::super::{Branch, Scalar, Term};
use super::{phase::Phase, probe::Probe, *};

#[derive(Clone, Serialize)]
pub(in crate::native_artifact::program::compact) struct Query {
    pub decision: u32,
    pub scope: u32,
    pub start: Site,
    pub stop: Site,
    pub inputs: Vec<u32>,
    pub output: u32,
}

/// The prefix projects the current frame without changing any lane.
fn projections(
    shape: &Shape<'_, '_>,
    scope: u32,
    body: &Tail,
    width: usize,
) -> Option<(Site, Vec<Value>)> {
    let mut fields = vec![None; width];
    let mut at = body.body();
    let mut seen = BTreeSet::new();
    while shape.scope(at) == Some(scope) && seen.insert(at) {
        match shape.action(at) {
            Action::Scalar(Scalar::None) => {}
            Action::Structural { output, .. } => {
                let i = shape.lane(body.carrier(), *output)? as usize;
                if fields.get_mut(i)?.replace(*output).is_some() {
                    return None;
                }
            }
            _ => return Some((at, fields.into_iter().collect::<Option<_>>()?)),
        }
        let Term::Scalar(Branch::Jump(next)) = shape.term(at) else { return None };
        at = next;
    }
    None
}

fn join(shape: &Shape<'_, '_>, word: Value, scope: u32) -> Option<Site> {
    let [a, b] = shape.facts.definition_sites(word.get()).ok()? else { return None };
    let edge = |at| {
        if shape.scope(at) != Some(scope) {
            return None;
        }
        let Action::Scalar(Scalar::Copy { output, .. }) = shape.action(at) else { return None };
        let Term::Scalar(Branch::Jump(to)) = shape.term(at) else { return None };
        (*output == word && shape.scope(to) == Some(scope)).then_some(to)
    };
    let (a, b) = (edge(a.site()?)?, edge(b.site()?)?);
    (a == b).then_some(a)
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    phase: &Phase,
    route: &Route,
    probes: &BTreeMap<u32, Result<Probe, Missing>>,
) -> Option<[Query; 2]> {
    let [seek, lazy, ..] = route.scopes.as_slice() else { return None };
    if seek.source != phase.seek || seek.parent != lazy.parent {
        return None;
    }
    let tail = |scope: u32| {
        let Loop::Tail(body) = shape.plan().iterations().get(scope as usize)? else { return None };
        Some(body)
    };
    let seek_body = tail(seek.source)?;
    let lazy_body = tail(lazy.source)?;
    let primary = probes.get(&seek.source)?.as_ref().ok()?;
    let lookahead = probes.get(&lazy.source)?.as_ref().ok()?;
    let (_, seek_fields) = projections(shape, seek.source, seek_body, 7)?;
    let (lazy_start, lazy_fields) = projections(shape, lazy.source, lazy_body, 13)?;
    let seek_stop = join(shape, primary.word, seek.source)?;
    let (inside, test, _) = shape.conditional_copies(primary.word, seek_stop)?;
    let (_, _, seek_start) = shape.branch(inside)?;
    if binary(shape, test, Op::U64Lt, inside)? != [route.cursor, route.limit]
        || seek_fields[4] != primary.position
        || lazy_fields[7] != lookahead.cursor
        || shape.borrowed_row(seek_fields[0], seek_start) != Some(route.public)
        || shape.borrowed_row(lazy_fields[0], lazy_start) != Some(route.public)
        || [primary.cap, lookahead.cap].map(|v| shape.u64(v)) != [Some(route.reserve); 2]
        || !shape.true_edge_precedes(inside, seek_start)
    {
        return None;
    }
    // Complete both query cuts at the actual source decision, after
    // its producing action. The host must not reconstruct a predicate.
    let (miss, test) = phase.rejection;
    let reject_at = shape.site(test)?;
    let (edge, defer) = branches(shape, lazy.source)
        .find(|(branch, _)| shape.true_edge_precedes(*branch, lazy_body.latch()))?;
    let (branch, _, _) = shape.conditional_copies(defer, edge)?;
    let lazy_stop = join(shape, defer, lazy.source)?;
    if !shape.definition_precedes(join(shape, lookahead.word, lazy.source)?, branch)
        || !shape.definition_precedes(seek_stop, reject_at) {
        return None;
    }
    let make = |scope, start, stop, values: Vec<Value>, word: Value, flag: Value| Query {
        decision: flag.get(),
        scope,
        start,
        stop,
        inputs: values.into_iter().map(Value::get).collect(),
        output: word.get(),
    };
    Some([
        make(seek.source, seek_start, reject_at,
             [0, 1, 2, 4, 6, 5].map(|i| seek_fields[i]).to_vec(), primary.word, miss),
        make(lazy.source, lazy_start, lazy_stop,
             [0, 2, 3, 7, 11, 12].map(|i| lazy_fields[i]).to_vec(), lookahead.word, defer),
    ])
}
