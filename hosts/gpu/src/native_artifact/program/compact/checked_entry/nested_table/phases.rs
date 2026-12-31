//! Visit-dependent bounds for a Tail that advances through a finite ordinal domain.
use super::{
    Action, Branch, CompactPortKind, Loop, Missing, Op, Primitive, Scalar, Tail, Term, Value,
    shapes::{Initializer, Shape, Site},
};
use mech_engine::native_artifact::NativeCollectionSource as Source;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const RANK: &str = "checked phase Tail requires a zero seed and a guarded unit advance";
const ROWS: &str = "checked phase Tail requires matching finite zero-row bounds on every visit";

// This recognizer specializes a small finite set of phase selections. It does
// no per-element analysis of the ranges built inside those phases.
const MAX_PHASES: u64 = 16;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    phase_lane: u32,
    guard: Site,
    increment: Site,
    pub(super) body_visits: u64,
    backedge_visits: u64,
    pub(super) rows: Vec<Row>,
    emitted_elements: u64,
    filter_evaluations: u64,
    collection_terminal_visits: u64,
    #[serde(skip)]
    activations: Vec<BTreeSet<Site>>,
}

#[derive(Serialize)]
pub(super) struct Row {
    pub(super) initializer: Initializer,
    pub(super) lengths: Vec<u64>,
    pub(super) visits: Vec<u64>,
}

struct SeedRow {
    builder: usize,
    prepare: Site,
    definitions: BTreeMap<Site, u64>,
}

pub(super) fn derive(shape: &Shape<'_, '_>) -> BTreeMap<u32, Result<Proof, Missing>> {
    let mut rows = BTreeMap::<_, Vec<_>>::new();
    for (builder, collection) in shape.plan().collections().iter().enumerate() {
        let Some(parent) = collection.parent() else {
            continue;
        };
        let [cursor] = collection.generators() else {
            continue;
        };
        if !matches!(shape.plan().iterations()[parent as usize], Loop::Tail(_)) {
            continue;
        }
        let Loop::Collection(cursor) = &shape.plan().iterations()[*cursor as usize] else {
            continue;
        };
        let Source::U64Range(range) = cursor.source() else {
            continue;
        };
        let [start, end] = *range.operands();
        if shape.u64(start) != Some(0)
            || range.template().primitive() != Primitive::RangeInclusive
            || shape.facts.is_reachable(range.prepare()) != Ok(true)
        {
            continue;
        }
        let Ok(defs) = shape.facts.definition_sites(end.get()) else {
            continue;
        };
        if defs.len() < 2
            || super::collection::verify_builder(shape.plan(), builder as u32).ok()
                != Some(CompactPortKind::U32Row)
        {
            continue;
        }
        let Some(definitions) = defs
            .iter()
            .map(|definition| {
                let site = definition.site()?;
                let Action::Scalar(Scalar::Copy { source, output }) = shape.action(site) else {
                    return None;
                };
                (*output == end).then_some((site, shape.u64(*source)?))
            })
            .collect::<Option<BTreeMap<_, _>>>()
        else {
            continue;
        };
        rows.entry(parent).or_default().push(SeedRow {
            builder,
            prepare: range.prepare(),
            definitions,
        });
    }
    rows.into_iter()
        .map(|(id, rows)| {
            let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
                unreachable!()
            };
            (id, prove(shape, id, tail, &rows))
        })
        .collect()
}

fn prove(shape: &Shape<'_, '_>, id: u32, tail: &Tail, rows: &[SeedRow]) -> Result<Proof, Missing> {
    let rank_error = (tail.header(), RANK);
    let row_error = (tail.header(), ROWS);
    shape.tail_geometry(id, tail).ok_or(rank_error)?;
    let seed = shape
        .pack(tail.seed(), tail.initialize())
        .ok_or(rank_error)?;
    let next = shape.pack(tail.next(), tail.latch()).ok_or(rank_error)?;
    let (phase_lane, rank, increment, guard, limit) = next
        .iter()
        .enumerate()
        .find_map(|(ordinal, &value)| {
            let (increment, args) = shape.primitive(value, Op::U64Add)?;
            let rank = args
                .iter()
                .copied()
                .find(|&arg| shape.lane(tail.carrier(), arg) == Some(ordinal as u32))?;
            if !shape.plus_one(args, rank)
                || shape.u64(*seed.get(ordinal)?) != Some(0)
                || !shape.definition_precedes(increment, tail.latch())
            {
                return None;
            }
            shape
                .plan()
                .blocks()
                .iter()
                .enumerate()
                .find_map(|(site, block)| {
                    let site = site as Site;
                    if block.iteration() != Some(id) {
                        return None;
                    }
                    let (test, _, _) = shape.branch(site)?;
                    let (comparison, &[left, bound]) = shape.primitive(test, Op::U64Lt)? else {
                        return None;
                    };
                    let limit = shape.u64(bound)?;
                    (left == rank
                        && limit > 0
                        && limit < MAX_PHASES
                        && shape.definition_precedes(comparison, site)
                        && shape.true_edge_precedes(site, tail.latch()))
                    .then_some((ordinal as u32, rank, increment, site, limit))
                })
        })
        .ok_or(rank_error)?;

    let body_visits = limit.checked_add(1).ok_or(rank_error)?;
    let activations = (0..body_visits)
        .map(|phase| {
            let sites = visit(shape, id, tail, rank, phase).ok_or(rank_error)?;
            if sites.contains(&tail.latch()) != (phase < limit)
                || sites.contains(&tail.finish()) != (phase == limit)
            {
                return Err(rank_error);
            }
            Ok(sites)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut proved_rows = Vec::<Row>::new();
    for row in rows {
        let producers: Vec<_> = row.definitions.keys().copied().collect();
        if !shape.current_precedes(&producers, row.prepare, Some(id)) {
            return Err(row_error);
        }
        let ends = activations
            .iter()
            .map(|sites| {
                if !sites.contains(&row.prepare) {
                    return Err(row_error);
                }
                let mut lengths = row
                    .definitions
                    .iter()
                    .filter_map(|(at, &n)| sites.contains(at).then_some(n));
                let first = lengths.next().ok_or(row_error)?;
                if lengths.any(|n| n != first) {
                    return Err(row_error);
                }
                Ok(first)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut initializer = None;
        let mut lengths = Vec::new();
        let mut visits = Vec::new();
        for last in ends {
            let row = shape
                .zero_row(row.builder, CompactPortKind::U32Row, Some(id), guard, last)
                .ok_or(row_error)?;
            if row.yields != last || row.filter_sites != [1, 1] {
                return Err(row_error);
            }
            lengths.push(row.yields);
            visits.push(row.visits.checked_add(1).ok_or(row_error)?);
            if initializer
                .as_ref()
                .is_none_or(|old: &Initializer| old.yields < row.yields)
            {
                initializer = Some(row);
            }
        }
        if proved_rows
            .first()
            .is_some_and(|previous| previous.lengths != lengths)
        {
            return Err(row_error);
        }
        proved_rows.push(Row {
            initializer: initializer.ok_or(row_error)?,
            lengths,
            visits,
        });
    }
    let emitted_elements = sum(proved_rows
        .iter()
        .flat_map(|row| row.lengths.iter().copied()))
    .ok_or(row_error)?;
    let collection_terminal_visits =
        sum(proved_rows.iter().map(|row| row.visits.len() as u64)).ok_or(row_error)?;
    let total_visits = sum(proved_rows
        .iter()
        .flat_map(|row| row.visits.iter().copied()))
    .ok_or(row_error)?;
    let filter_evaluations = total_visits
        .checked_sub(collection_terminal_visits)
        .ok_or(row_error)?;
    Ok(Proof {
        header: tail.header(),
        backedge: [tail.latch(), tail.header()],
        phase_lane,
        guard,
        increment,
        body_visits,
        backedge_visits: limit,
        rows: proved_rows,
        emitted_elements,
        filter_evaluations,
        collection_terminal_visits,
        activations,
    })
}

impl Proof {
    pub(super) fn phase_lane(&self) -> u32 {
        self.phase_lane
    }

    pub(super) fn reaches(&self, phase: u64, site: Site) -> bool {
        self.activations[phase as usize].contains(&site)
    }

    pub(super) fn constants(
        &self,
        shape: &Shape<'_, '_>,
        value: Value,
        use_site: Site,
    ) -> Option<Vec<u64>> {
        if let Some(literal) = shape.u64(value) {
            return Some(vec![literal; self.activations.len()]);
        }
        let defs = shape.facts.definition_sites(value.get()).ok()?;
        let definitions = defs
            .iter()
            .map(|def| {
                let site = def.site()?;
                let Action::Scalar(Scalar::Copy { source, output }) = shape.action(site) else {
                    return None;
                };
                (*output == value).then_some((site, shape.u64(*source)?))
            })
            .collect::<Option<Vec<_>>>()?;
        let sites: Vec<_> = definitions.iter().map(|(site, _)| *site).collect();
        if !shape.current_precedes(&sites, use_site, shape.scope(use_site)) {
            return None;
        }
        self.activations
            .iter()
            .map(|activation| {
                if !activation.contains(&use_site) {
                    return None;
                }
                let mut choices = definitions
                    .iter()
                    .filter_map(|&(site, value)| activation.contains(&site).then_some(value));
                let first = choices.next()?;
                choices.all(|value| value == first).then_some(first)
            })
            .collect()
    }
}

fn sum(values: impl Iterator<Item = u64>) -> Option<u64> {
    values.into_iter().try_fold(0_u64, u64::checked_add)
}

fn visit(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    rank: Value,
    phase: u64,
) -> Option<BTreeSet<Site>> {
    let mut pending = vec![tail.body()];
    let mut visited = BTreeSet::new();
    while let Some(site) = pending.pop() {
        if !shape.facts.lexical_ancestor(Some(id), shape.scope(site)) {
            return None;
        }
        if !visited.insert(site) || site == tail.latch() || site == tail.finish() {
            continue;
        }
        let word = |value| {
            if value == rank {
                Some(phase)
            } else {
                shape.u64(value)
            }
        };
        let truth = |value| {
            shape.boolean(value).or_else(|| {
                for op in [
                    Op::U64Eq,
                    Op::U64Ne,
                    Op::U64Lt,
                    Op::U64Le,
                    Op::U64Gt,
                    Op::U64Ge,
                ] {
                    if let Some((at, &[left, right])) = shape.primitive(value, op)
                        && at != site
                        && shape.definition_precedes(at, site)
                    {
                        let (a, b) = (word(left)?, word(right)?);
                        return match op {
                            Op::U64Eq => Some(a == b),
                            Op::U64Ne => Some(a != b),
                            Op::U64Lt => Some(a < b),
                            Op::U64Le => Some(a <= b),
                            Op::U64Gt => Some(a > b),
                            Op::U64Ge => Some(a >= b),
                            _ => None,
                        };
                    }
                }
                None
            })
        };
        let chosen = match shape.term(site) {
            Term::Scalar(Branch::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => word(left)
                .zip(word(right))
                .map(|(a, b)| a == b)
                .or_else(|| truth(left).zip(truth(right)).map(|(a, b)| a == b))
                .map(|taken| if taken { yes } else { no }),
            Term::Scalar(Branch::Branch { condition, yes, no }) => {
                truth(condition).map(|taken| if taken { yes } else { no })
            }
            Term::Scalar(Branch::Complete) => return None,
            _ => None,
        };
        for next in shape.facts.successors(site).ok()?.into_iter().flatten() {
            if chosen.is_none_or(|selected| selected == next) && !shape.is_backedge(site, next) {
                pending.push(next);
            }
        }
    }
    Some(visited)
}
