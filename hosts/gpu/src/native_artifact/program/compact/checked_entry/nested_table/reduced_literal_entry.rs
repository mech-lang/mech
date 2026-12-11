//! Whole-source resource candidate for a stored/literal traversal with an empty
//! token row. Managed transfers still require checked selected ownership.
use super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::{
    Action, Branch, CompactPortKind, Decision, Loop, Missing, Op, Planning, Primitive, Proof,
    Scalar, Tail, Term, Value, admission, header_runs,
    huffman_tree::binary,
    shapes::{Shape, Site},
    stored_writer::operands_for,
    writer_resources::{
        self, EffectKind, LiteralPublication, LiteralResources, VisitDomain, WriterEffect,
        WriterScope,
    },
};
use crate::native_artifact::program::compact_invocation::production_work::{Expr, WorkDag};
use mech_core::{ValueData, snapshot::SequenceView};
use mech_engine::native_artifact::{NativeBufferFrameAction, NativeCollectionSource};
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "match_block_screening.rs"]
pub(super) mod match_block_screening;
#[path = "match_dense_continuation.rs"]
pub(super) mod match_dense_continuation;
#[path = "match_dense_interior.rs"]
pub(super) mod match_dense_interior;
#[path = "match_entry_samples.rs"]
pub(super) mod match_entry_samples;
#[path = "match_histogram.rs"]
pub(super) mod match_histogram;
#[path = "match_history_keys.rs"]
mod match_history_keys;
pub(super) use match_history_keys::conjunct;
#[path = "match_history_seed.rs"]
pub(super) mod match_history_seed;
#[path = "match_parser_dispatch.rs"]
pub(super) mod match_parser_dispatch;
#[path = "match_parser_pricing.rs"]
pub(super) mod match_parser_pricing;
#[path = "match_refill.rs"]
pub(super) mod match_refill;
#[path = "match_sampled_bounds.rs"]
pub(super) mod match_sampled_bounds;
#[path = "match_sampled_complete.rs"]
pub(super) mod match_sampled_complete;
#[path = "match_stored_resources.rs"]
pub(super) mod match_stored_resources;
#[path = "match_wide_resources.rs"]
pub(super) mod match_wide_resources;
#[path = "screening_anchors.rs"]
pub(super) mod screening_anchors;
#[path = "screening_repeat.rs"]
pub(super) mod screening_repeat;
#[path = "screening_samples.rs"]
pub(super) mod screening_samples;
#[path = "screening_words.rs"]
pub(super) mod screening_words;
#[path = "screening_store.rs"]
pub(super) mod screening_store;
#[path = "reduced_stored_entry.rs"]
pub(super) mod stored;

struct EntryShape<'a> {
    root: u32,
    input_port: usize,
    result: RowFact,
    scopes: &'a mut Vec<WriterScope>,
    effects: &'a [WriterEffect],
    inactive_edges: &'a [Site],
}

struct Coverage {
    actions: BTreeMap<Site, ActionProof>,
    backing: BTreeMap<Site, Backing>,
}

#[derive(Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Candidate {
    pub(super) root: u32,
    pub(super) writer: LiteralResources,
    pub(super) result: RowFact,
    pub(super) empty_tokens: EmptyTokens,
    pub(super) actions: BTreeMap<Site, ActionProof>,
    pub(super) backing: BTreeMap<Site, Backing>,
}

#[derive(Serialize)]
pub(super) struct EmptyTokens {
    pub(super) initial: RowFact,
    pub(super) current: RowFact,
    pub(super) count: RowVersion,
    pub(super) rank: Value,
    pub(super) iteration: u32,
    pub(super) guard: Value,
    pub(super) inactive_edges: Vec<Site>,
}

/// Original source operands and last-use candidates. Layout selection decides
/// whether an operation can actually reuse or consume the old backing.
#[derive(Serialize)]
pub(super) struct Backing {
    pub(super) scope: Option<u32>,
    pub(super) source: Option<RowVersion>,
    pub(super) result: RowVersion,
    pub(super) payload: Option<RowVersion>,
    pub(super) retirement_candidates: Vec<Value>,
}

#[derive(Clone, Serialize)]
pub(super) enum ActionProof {
    Scalar,
    ScalarFrame,
    ManagedFrame(NativeBufferFrameAction),
    RowAlias {
        from: RowVersion,
        into: RowVersion,
    },
    Loop {
        iteration: u32,
        carry: Option<[RowVersion; 2]>,
    },
    Writer,
    PublicResult(RowVersion),
    Inactive {
        guard: Site,
    },
    Length {
        row: RowFact,
        result: RowVersion,
    },
    Read {
        row: RowFact,
        result: RowVersion,
        selector: Value,
        length_guard: Option<Site>,
    },
    SpanRead {
        row: RowFact,
        result: RowVersion,
        selector: Value,
        word: Value,
        one_based_offset: u64,
        guard: Site,
        guard_taken: bool,
    },
    Replace {
        row: RowFact,
        result: RowFact,
        selector: Value,
        maximum_selector: u64,
        copy_bytes: Expr,
    },
    ReplaceWithinExtent {
        row: RowFact,
        result: RowFact,
        selector: Value,
        maximum_selector: Expr,
        copy_bytes: Expr,
    },
    AppendElement {
        row: RowFact,
        result: RowFact,
        element: RowVersion,
        copy_bytes: Expr,
    },
    Reserve {
        row: RowFact,
        result: RowFact,
        copy_bytes: Expr,
    },
    Allocate {
        result: RowFact,
    },
    /// The reservation is a maximum. Track the exact capacity selected
    /// by the source branch through the lowerer's allocation observation.
    AllocateObserved {
        result: RowFact,
        requested: Value,
    },
    MappedElement {
        cursor: u32,
        input: RowFact,
        element: Value,
    },
    Collection {
        cursor: u32,
        collection: u32,
        stage: Stage,
        finished: RowFact,
        copy_bytes: Option<Expr>,
    },
}

#[derive(Clone, Copy, Serialize)]
pub(super) enum Stage {
    Prepare,
    Begin,
    Element,
    Push,
    Finish,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
) -> Result<Candidate, Missing> {
    let miss = (
        shape.plan().entry(),
        "expected one stored/literal root with an empty token row",
    );
    let mut roots = plan.literal_prefixes.iter();
    let (&root, prefix) = roots.next().ok_or(miss)?;
    if roots.next().is_some() || prefix.dynamic_header_writer.is_some() {
        return Err(miss);
    }
    let mut writer = writer_resources::derive_literal(
        shape,
        dag,
        root,
        prefix,
        &plan.stored_writers,
        &plan.literal_quads,
        &plan.literal_terminals,
        &plan.header_length_writers,
        &plan.header_item_writers,
    )?;
    let LiteralPublication::Returned { result } = writer.publication else {
        return Err((
            prefix.header,
            "stored/literal traversal has no exact direct publication",
        ));
    };
    let outer = tail(shape, root).ok_or(miss)?;
    if outer.parent().is_some() {
        return Err(miss);
    }
    let terminal = &plan.literal_terminals[&prefix.token_terminal];
    let quad = &plan.literal_quads[&terminal.literal_quad];
    let token = tail(shape, prefix.token_terminal).ok_or(miss)?;
    let token_seed = shape.pack(token.seed(), token.initialize()).ok_or(miss)?;
    let empty_tokens = empty_tokens(
        shape,
        dag,
        outer,
        token,
        prefix.token_terminal,
        quad.terminal_guard,
    )?;
    let mut actions = BTreeMap::new();
    for (site, proof) in [
        (
            empty_tokens.initial.row.at,
            ActionProof::Allocate {
                result: empty_tokens.initial,
            },
        ),
        (
            empty_tokens.count.at,
            ActionProof::Length {
                row: empty_tokens.current,
                result: empty_tokens.count,
            },
        ),
    ] {
        record(&mut actions, site, proof)?;
    }
    let codebook = outer_seed(shape, outer, token_seed[8], token.initialize()).ok_or(miss)?;
    static_reserve(shape, dag, codebook, outer.initialize(), &mut actions)?;
    let Coverage { actions, backing } = cover_entry(
        shape,
        dag,
        plan,
        EntryShape {
            root,
            input_port: prefix.input_port,
            result,
            scopes: &mut writer.scopes,
            effects: &writer.effects,
            inactive_edges: &empty_tokens.inactive_edges,
        },
        actions,
    )?;
    Ok(Candidate {
        root,
        writer,
        result,
        empty_tokens,
        actions,
        backing,
    })
}

fn cover_entry(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    entry: EntryShape<'_>,
    mut actions: BTreeMap<Site, ActionProof>,
) -> Result<Coverage, Missing> {
    let miss = (
        shape.plan().entry(),
        "stored or literal traversal has no measured public input",
    );
    if !matches!(shape.plan().outputs(), [output] if output.value() == entry.result.row.value) {
        return Err((entry.result.row.at, "writer must cover the sole public row"));
    }
    for effect in entry.effects {
        record(&mut actions, effect.site, ActionProof::Writer)?;
    }
    record(
        &mut actions,
        entry.result.row.at,
        ActionProof::PublicResult(entry.result.row),
    )?;
    let input = shape
        .plan()
        .inputs()
        .get(entry.input_port)
        .ok_or(miss)?
        .value();
    let input_length = dag
        .row_length(entry.input_port, CompactPortKind::U8)
        .ok_or(miss)?;
    let input_extent = exact(input_length, 0, None);
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration().is_none()
            && let Some(([row], output)) = operation(shape, site, Primitive::SequenceLength)
            && shape.borrowed_row(row, site) == Some(input)
        {
            record(
                &mut actions,
                site,
                length(row, output, site, CompactPortKind::U8, input_extent),
            )?;
        }
    }
    cover_sampling(
        shape,
        dag,
        plan,
        samplers_with_parent(plan, Some(entry.root)),
        row_fact(
            input,
            shape.plan().entry(),
            CompactPortKind::U8,
            input_extent,
        ),
        entry.scopes,
        &mut actions,
    )?;
    cover_actions(
        shape,
        entry.scopes,
        entry.inactive_edges,
        None,
        &mut actions,
    )?;
    let backing = backing_requests(shape, entry.effects, &actions)?;
    Ok(Coverage { actions, backing })
}

fn samplers_with_parent(plan: &Planning, parent: Option<u32>) -> BTreeMap<u32, &Proof> {
    plan.decisions
        .iter()
        .filter_map(|(&id, decision)| match decision {
            Decision::Certified(proof) if proof.parent == parent => Some((id, proof)),
            _ => None,
        })
        .collect()
}

fn cover_sampling(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    samplers: BTreeMap<u32, &Proof>,
    input: RowFact,
    scopes: &mut Vec<WriterScope>,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    for (&id, &sampler) in &samplers {
        let scope = tail(shape, id).ok_or((sampler.header, "missing sampler scope"))?;
        sampler_proof(
            shape,
            dag,
            scopes,
            actions,
            id,
            scope,
            sampler,
            input.row.value,
            input.extent,
        )?;
    }
    for (&id, reduction) in &plan.reductions {
        let Ok(reduction) = reduction else { continue };
        let Some(sampler) = reduction.sampled_from().and_then(|id| samplers.get(&id)) else {
            continue;
        };
        let Some(scope) = tail(shape, id).filter(|scope| scope.parent() == sampler.parent) else {
            continue;
        };
        let initialized = dag.constant(sampler.initializer.yields);
        let extent = exact(initialized, sampler.initializer.yields, None);
        let bad = (
            reduction.header,
            "sampler reduction has no unique initialized-row read",
        );
        let read = one_operation(shape, id, Primitive::MatrixScalarAccess).ok_or(bad)?;
        let ([row, selector], result) =
            operation(shape, read, Primitive::MatrixScalarAccess).ok_or(bad)?;
        let guard = length_read(shape, read, row, selector, extent, actions)?;
        if guard.is_none() && reduction.visits().saturating_sub(1) > sampler.initializer.yields {
            return Err(bad);
        }
        record(
            actions,
            read,
            read_proof(row, result, selector, read, extent, guard),
        )?;
        scopes.push(local_scope(
            dag,
            id,
            scope.header(),
            scope.latch(),
            scope.parent(),
            reduction.visits() - 1,
        ));
    }
    Ok(())
}

struct Region<'a> {
    roots: &'a [u32],
    edge: Option<Site>,
}

impl<'a> Region<'a> {
    fn loops(roots: &'a [u32]) -> Self {
        Self { roots, edge: None }
    }

    fn scope(&self, shape: &Shape<'_, '_>, id: Option<u32>) -> bool {
        self.roots
            .iter()
            .any(|&root| shape.facts.lexical_ancestor(Some(root), id))
    }

    fn edge_precedes(&self, shape: &Shape<'_, '_>, site: Site) -> bool {
        self.edge
            .is_some_and(|guard| shape.true_edge_precedes(guard, site))
    }

    fn site(&self, shape: &Shape<'_, '_>, site: Site) -> bool {
        self.scope(shape, shape.scope(site))
            || self.edge_precedes(shape, site)
            || self.roots.iter().any(|&root| {
                let iteration = shape.plan().iterations()[root as usize].as_ref();
                site == iteration.initialize() || site == iteration.exit()
            })
    }
}

fn cover_actions(
    shape: &Shape<'_, '_>,
    scopes: &[WriterScope],
    inactive_edges: &[Site],
    region: Option<Region<'_>>,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    let scopes: BTreeMap<_, _> = scopes.iter().map(|scope| (scope.source, scope)).collect();
    for (id, iteration) in shape.plan().iterations().iter().enumerate() {
        let id = id as u32;
        let iteration = iteration.as_ref();
        if region.as_ref().is_some_and(|region| {
            !region.scope(shape, Some(id)) && !region.edge_precedes(shape, iteration.initialize())
        }) {
            continue;
        }
        if shape
            .facts
            .is_reachable(iteration.header())
            .map_err(|reason| (iteration.header(), reason))?
            && !scopes.contains_key(&id)
        {
            return Err((
                iteration.header(),
                "stored/literal traversal has an uncovered iteration",
            ));
        }
    }
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if region
            .as_ref()
            .is_some_and(|region| !region.site(shape, site))
        {
            continue;
        }
        if !shape
            .facts
            .is_reachable(site)
            .map_err(|reason| (site, reason))?
            || actions.contains_key(&site)
        {
            continue;
        }
        let action = if let Some(guard) = inactive_edges
            .iter()
            .copied()
            .find(|&guard| shape.true_edge_precedes(guard, site))
        {
            ActionProof::Inactive { guard }
        } else {
            match block.action() {
                Action::Initialize { iteration } | Action::Latch { iteration }
                    if scopes.contains_key(iteration) =>
                {
                    loop_action(shape, site, *iteration).ok_or((
                        site,
                        "stored/literal loop action lost its carrier or canonical edge",
                    ))?
                }
                _ => frame_or_scalar(shape, site)
                    .ok_or((site, "stored/literal traversal has an uncovered action"))?,
            }
        };
        if shape.term(site) == Term::Scalar(Branch::Complete)
            && !matches!(action, ActionProof::Inactive { .. })
        {
            return Err((
                site,
                "stored/literal traversal has a second public completion",
            ));
        }
        record(actions, site, action)?;
    }
    Ok(())
}

fn backing_requests(
    shape: &Shape<'_, '_>,
    effects: &[WriterEffect],
    actions: &BTreeMap<Site, ActionProof>,
) -> Result<BTreeMap<Site, Backing>, Missing> {
    backing_requests_with(shape, effects, actions, std::iter::empty())
}

pub(super) fn backing_requests_with(
    shape: &Shape<'_, '_>,
    effects: &[WriterEffect],
    actions: &BTreeMap<Site, ActionProof>,
    additional: impl IntoIterator<Item = (Site, Option<RowVersion>, RowVersion, Option<RowVersion>)>,
) -> Result<BTreeMap<Site, Backing>, Missing> {
    let plain = actions.iter().filter_map(|(&site, action)| match action {
        ActionProof::Allocate { result } | ActionProof::AllocateObserved { result, .. } => {
            Some((site, None, result.row, None))
        }
        ActionProof::Reserve { row, result, .. }
        | ActionProof::Replace { row, result, .. }
        | ActionProof::ReplaceWithinExtent { row, result, .. }
        | ActionProof::AppendElement { row, result, .. } => {
            Some((site, Some(row.row), result.row, None))
        }
        _ => None,
    });
    let byte_writes = effects.iter().filter_map(|effect| {
        let result = effect.result?;
        let payload = match effect.kind {
            EffectKind::AppendSpan { source, .. } => Some(source.row.row),
            _ => None,
        };
        Some((effect.site, Some(effect.current.row), result.row, payload))
    });
    let calls = shape.facts.unsigned_buffer_calls();
    plain
        .chain(byte_writes)
        .chain(additional)
        .map(|(site, source, result, payload)| {
            let call = calls
                .get(site as usize)
                .and_then(Option::as_ref)
                .filter(|call| {
                    call.site() == site
                        && call.source() == source.map(|row| row.value)
                        && call.sublist() == payload.map(|row| row.value)
                })
                .ok_or((
                    site,
                    "stored/literal buffer call has an uncovered owner request",
                ))?;
            Ok((
                site,
                Backing {
                    scope: shape.scope(site),
                    source,
                    result,
                    payload,
                    retirement_candidates: call.owned_source_slots().to_vec(),
                },
            ))
        })
        .collect()
}

pub(super) fn empty_tokens(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    outer: &Tail,
    token: &Tail,
    id: u32,
    guard: Value,
) -> Result<EmptyTokens, Missing> {
    let bad = (
        token.initialize(),
        "token terminal requires a zero rank and count on the current empty row",
    );
    let &[_, _, _, _, _, _, _, row, _, initial_rank, count] =
        shape.pack(token.seed(), token.initialize()).ok_or(bad)?
    else {
        return Err(bad);
    };
    let (rank, bound) = shape.rank_guard(id, token).ok_or(bad)?;
    let (count_site, [counted]) =
        operands_for(shape, count, Primitive::SequenceLength, token.initialize()).ok_or(bad)?;
    if shape.u64(initial_rank) != Some(0)
        || shape.lane(token.carrier(), rank) != Some(9)
        || shape.lane(token.carrier(), bound) != Some(10)
        || row != counted
    {
        return Err(bad);
    }
    let seeded = outer_seed(shape, outer, row, count_site).ok_or(bad)?;
    let (site, [element, capacity]) = operands_for(
        shape,
        seeded,
        Primitive::SequenceWithCapacity,
        outer.initialize(),
    )
    .ok_or(bad)?;
    if shape.scope(site).is_some()
        || shape.kind(element) != Some(super::Kind::U64)
        || row_kind(shape, seeded) != Some(CompactPortKind::U64Row)
    {
        return Err(bad);
    }
    let inactive_edges: Vec<_> = header_runs::branches(shape, id)
        .filter(|&(site, test)| {
            test == guard && binary(shape, test, Op::U64Lt, site) == Some([rank, bound])
        })
        .map(|(site, _)| site)
        .collect();
    if !inactive_edges
        .iter()
        .any(|&site| shape.true_edge_precedes(site, token.latch()))
    {
        return Err(bad);
    }
    let capacity = dag.constant(shape.u64(capacity).ok_or(bad)?);
    let zero = dag.constant(0);
    Ok(EmptyTokens {
        initial: row_fact(
            seeded,
            site,
            CompactPortKind::U64Row,
            exact(zero, 0, Some(capacity)),
        ),
        current: row_fact(
            row,
            count_site,
            CompactPortKind::U64Row,
            exact(zero, 0, None),
        ),
        count: version(count, count_site),
        rank,
        iteration: id,
        guard,
        inactive_edges,
    })
}

fn outer_seed(shape: &Shape<'_, '_>, outer: &Tail, row: Value, use_site: Site) -> Option<Value> {
    let lane = shape.lane(outer.carrier(), row)?;
    if !shape.invariant_lane(outer, lane) || !shape.definition_precedes(shape.site(row)?, use_site)
    {
        return None;
    }
    shape
        .pack(outer.seed(), outer.initialize())?
        .get(lane as usize)
        .copied()
}

fn static_reserve(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    seeded: Value,
    use_site: Site,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<(), Missing> {
    let bad = (
        use_site,
        "fixed codebook seed requires its actual static row and a constant reservation",
    );
    let (site, [source, additional]) =
        operands_for(shape, seeded, Primitive::SequenceReserve, use_site).ok_or(bad)?;
    if shape.scope(site).is_some() || row_kind(shape, source) != Some(CompactPortKind::U32Row) {
        return Err(bad);
    }
    let ValueData::Matrix(matrix) = shape
        .plan()
        .constants()
        .iter()
        .find(|entry| entry.value() == source)
        .ok_or(bad)?
        .constant()
        .data()
    else {
        return Err(bad);
    };
    let count = match matrix.elements() {
        SequenceView::U32(words) => words.len(),
        SequenceView::Values(words)
            if words.iter().all(|word| matches!(word, ValueData::U32(_))) =>
        {
            words.len()
        }
        _ => return Err(bad),
    };
    let count = u64::try_from(count).map_err(|_| bad)?;
    let bytes = count.checked_mul(4).ok_or(bad)?;
    let requested = count
        .checked_add(shape.u64(additional).ok_or(bad)?)
        .ok_or(bad)?;
    let requested = dag.constant(requested);
    let size = dag.constant(count);
    record(
        actions,
        site,
        ActionProof::Reserve {
            row: row_fact(
                source,
                site,
                CompactPortKind::U32Row,
                exact(size, count, None),
            ),
            result: row_fact(
                seeded,
                site,
                CompactPortKind::U32Row,
                exact(size, count, Some(requested)),
            ),
            copy_bytes: dag.constant(bytes),
        },
    )
}

fn sampler_proof(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    scopes: &mut Vec<WriterScope>,
    actions: &mut BTreeMap<Site, ActionProof>,
    id: u32,
    scope: &Tail,
    sampler: &Proof,
    input: Value,
    input_extent: RowExtent,
) -> Result<(), Missing> {
    let bad = (
        sampler.header,
        "sampler resource proof requires the borrowed public input and initialized zero table",
    );
    if sampler.input != input {
        return Err(bad);
    }
    let read = one_operation(shape, id, Primitive::MatrixScalarAccess).ok_or(bad)?;
    let ([row, selector], result) =
        operation(shape, read, Primitive::MatrixScalarAccess).ok_or(bad)?;
    if shape.borrowed_row(row, read) != Some(input) {
        return Err(bad);
    }
    let guard = length_read(shape, read, row, selector, input_extent, actions)?.ok_or(bad)?;
    record(
        actions,
        read,
        read_proof(row, result, selector, read, input_extent, Some(guard)),
    )?;
    let init = &sampler.initializer;
    let size = dag.constant(init.yields);
    let extent = exact(size, init.yields, None);
    let ([row, _, selector], changed) =
        operation(shape, sampler.write, Primitive::MatrixIndexedReplace).ok_or(bad)?;
    if row != sampler.row || sampler.selector_upper_bound > init.yields {
        return Err(bad);
    }
    let site = sampler.write;
    record(
        actions,
        site,
        ActionProof::Replace {
            row: row_fact(row, site, CompactPortKind::U8, extent),
            result: row_fact(changed, site, CompactPortKind::U8, extent),
            selector,
            maximum_selector: sampler.selector_upper_bound,
            copy_bytes: size,
        },
    )?;
    scopes.push(local_scope(
        dag,
        id,
        scope.header(),
        scope.latch(),
        scope.parent(),
        sampler.work.active_visits,
    ));
    cover_initializer(shape, dag, scopes, actions, init, CompactPortKind::U8)?;
    Ok(())
}

pub(super) fn cover_initializer(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    scopes: &mut Vec<WriterScope>,
    actions: &mut BTreeMap<Site, ActionProof>,
    init: &super::Initializer,
    kind: CompactPortKind,
) -> Result<RowFact, Missing> {
    let elements = dag.constant(init.yields);
    let budget = InitializerBudget {
        extent: exact(elements, init.yields, None),
        copy_bytes: dag.constant(init.maximum_copy_bytes_per_push),
        visits: dag.constant(init.visits),
    };
    cover_counted_initializer(shape, dag, scopes, actions, init, kind, budget)
}

pub(super) struct InitializerBudget {
    pub(super) extent: RowExtent,
    pub(super) visits: Expr,
    pub(super) copy_bytes: Expr,
}

pub(super) fn cover_counted_initializer(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    scopes: &mut Vec<WriterScope>,
    actions: &mut BTreeMap<Site, ActionProof>,
    init: &super::Initializer,
    kind: CompactPortKind,
    budget: InitializerBudget,
) -> Result<RowFact, Missing> {
    let bad = (
        init.begin,
        "row initializer requires its certified range and collection",
    );
    let Loop::Collection(generator) = &shape.plan().iterations()[init.cursor as usize] else {
        return Err(bad);
    };
    let NativeCollectionSource::U64Range(range) = generator.source() else {
        return Err(bad);
    };
    let output = shape.plan().collections()[init.collection as usize].output();
    let finished = row_fact(output, init.finish, kind, budget.extent);
    for (site, stage) in [
        (range.prepare(), Stage::Prepare),
        (init.begin, Stage::Begin),
        (generator.body(), Stage::Element),
        (init.push, Stage::Push),
        (init.finish, Stage::Finish),
    ] {
        record(
            actions,
            site,
            ActionProof::Collection {
                cursor: init.cursor,
                collection: init.collection,
                stage,
                finished,
                copy_bytes: matches!(stage, Stage::Push).then_some(budget.copy_bytes),
            },
        )?;
    }
    scopes.push(WriterScope {
        source: init.cursor,
        header: init.header,
        latch: generator.latch(),
        parent: generator.parent(),
        active: budget.visits,
        terminal: dag.constant(1),
        domain: VisitDomain::PerActivation,
    });
    Ok(finished)
}

fn length_read(
    shape: &Shape<'_, '_>,
    read: Site,
    row: Value,
    selector: Value,
    extent: RowExtent,
    actions: &mut BTreeMap<Site, ActionProof>,
) -> Result<Option<Site>, Missing> {
    let bad = (
        read,
        "indexed read selector is not the current guarded one-based position",
    );
    let (add, args) = shape
        .primitive(selector, Op::U64WrappingAdd)
        .or_else(|| shape.primitive(selector, Op::U64Add))
        .filter(|(add, _)| shape.definition_precedes(*add, read))
        .ok_or(bad)?;
    let scope = shape.scope(read).ok_or(bad)?;
    for (guard, test) in header_runs::branches(shape, scope) {
        let Some([ordinal, measured]) = binary(shape, test, Op::U64Lt, guard) else {
            continue;
        };
        if !shape.plus_one(args, ordinal) || !shape.true_edge_precedes(guard, add) {
            continue;
        }
        let Some((site, [source])) =
            operands_for(shape, measured, Primitive::SequenceLength, guard)
        else {
            continue;
        };
        if source == row {
            record(
                actions,
                site,
                length(row, measured, site, CompactPortKind::U8, extent),
            )?;
            return Ok(Some(guard));
        }
    }
    Ok(None)
}

pub(super) fn loop_action(shape: &Shape<'_, '_>, site: Site, iteration: u32) -> Option<ActionProof> {
    let iteration_plan = shape.plan().iterations().get(iteration as usize)?;
    let refs = iteration_plan.as_ref();
    let (at, seed) = match shape.action(site) {
        Action::Initialize { iteration: id } if *id == iteration => (refs.initialize(), true),
        Action::Latch { iteration: id } if *id == iteration => (refs.latch(), false),
        _ => return None,
    };
    let carry = match iteration_plan {
        Loop::Tail(tail) => {
            let from = if seed { tail.seed() } else { tail.next() };
            Some([version(from, site), version(tail.carrier(), tail.header())])
        }
        Loop::Collection(_) => None,
        Loop::Iteration(_) => return None,
    };
    (site == at).then_some(ActionProof::Loop { iteration, carry })
}

pub(super) fn frame_or_scalar(shape: &Shape<'_, '_>, site: Site) -> Option<ActionProof> {
    let action = shape.action(site);
    match action {
        Action::Scalar(Scalar::None | Scalar::Primitive { .. }) => Some(ActionProof::Scalar),
        Action::Scalar(Scalar::Copy { source, output })
            if shape.kind(*source).is_some() && shape.kind(*source) == shape.kind(*output) =>
        {
            Some(ActionProof::Scalar)
        }
        Action::Scalar(Scalar::Copy { source, output })
            if row_kind(shape, *source).is_some()
                && row_kind(shape, *source) == row_kind(shape, *output) =>
        {
            Some(ActionProof::RowAlias {
                from: version(*source, site),
                into: version(*output, site),
            })
        }
        Action::LibraryCall { template, output, .. }
            if template.primitive() == Primitive::EnumPack =>
        {
            shape.scalar_pack_width(site, *output).map(|_| ActionProof::ScalarFrame)
        }
        Action::LibraryCall { template, .. }
            if !matches!(
                template.primitive(),
                Primitive::CompositePack(_) | Primitive::RecordFieldAccess
            ) =>
        {
            None
        }
        Action::Scalar(Scalar::Copy { .. })
        | Action::Structural { .. }
        | Action::LibraryCall { .. } => {
            if let Some(recipe) = shape.frames.and_then(|frames| frames.action(site as usize)) {
                Some(ActionProof::ManagedFrame(recipe.clone()))
            } else if shape
                .facts
                .scalar_aggregates()
                .action(site as usize)
                .is_some()
            {
                Some(ActionProof::ScalarFrame)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn row_kind(shape: &Shape<'_, '_>, value: Value) -> Option<CompactPortKind> {
    admission::LayoutDomain::UnsignedRows.row(
        shape.plan().values()[value.get() as usize]
            .definition()
            .body(),
    )
}

fn exact(length: Expr, minimum: u64, reservation: Option<Expr>) -> RowExtent {
    RowExtent {
        exact: Some(length),
        minimum,
        upper: length,
        reservation,
    }
}

fn version(value: Value, at: Site) -> RowVersion {
    RowVersion { value, at }
}

fn row_fact(value: Value, at: Site, kind: CompactPortKind, extent: RowExtent) -> RowFact {
    RowFact {
        row: version(value, at),
        kind,
        extent,
    }
}

fn length(
    row: Value,
    output: Value,
    site: Site,
    kind: CompactPortKind,
    extent: RowExtent,
) -> ActionProof {
    ActionProof::Length {
        row: row_fact(row, site, kind, extent),
        result: version(output, site),
    }
}

fn read_proof(
    row: Value,
    result: Value,
    selector: Value,
    site: Site,
    extent: RowExtent,
    guard: Option<Site>,
) -> ActionProof {
    ActionProof::Read {
        row: row_fact(row, site, CompactPortKind::U8, extent),
        result: version(result, site),
        selector,
        length_guard: guard,
    }
}

fn operation<const N: usize>(
    shape: &Shape<'_, '_>,
    at: Site,
    primitive: Primitive,
) -> Option<([Value; N], Value)> {
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(at)
    else {
        return None;
    };
    (template.primitive() == primitive).then_some((operands.as_ref().try_into().ok()?, *output))
}

fn one_operation(shape: &Shape<'_, '_>, iteration: u32, primitive: Primitive) -> Option<Site> {
    let mut sites = shape.plan().blocks().iter().enumerate().filter_map(|(site, block)| {
        (block.iteration() == Some(iteration)
            && matches!(block.action(), Action::LibraryCall { template, .. } if template.primitive() == primitive))
        .then_some(site as Site)
    });
    let site = sites.next()?;
    sites.next().is_none().then_some(site)
}

fn tail<'p>(shape: &Shape<'_, 'p>, id: u32) -> Option<&'p Tail> {
    let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
        return None;
    };
    shape.tail_geometry(id, tail)?;
    Some(tail)
}

fn local_scope(
    dag: &mut WorkDag,
    source: u32,
    header: Site,
    latch: Site,
    parent: Option<u32>,
    active: u64,
) -> WriterScope {
    WriterScope {
        source,
        header,
        latch,
        parent,
        domain: VisitDomain::PerActivation,
        active: dag.constant(active),
        terminal: dag.constant(1),
    }
}

fn record(
    actions: &mut BTreeMap<Site, ActionProof>,
    site: Site,
    proof: ActionProof,
) -> Result<(), Missing> {
    if actions.insert(site, proof).is_some() {
        return Err((
            site,
            "stored/literal source action has multiple resource certificates",
        ));
    }
    Ok(())
}
