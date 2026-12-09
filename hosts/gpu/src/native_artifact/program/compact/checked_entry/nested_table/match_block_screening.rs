//! Bind repeated screening children to the match caller's current block.

use super::super::{
    Kind,
    huffman_tree::scalar,
    match_blocks::{Geometry, project},
};
use super::{
    Loop, Missing, Op, Planning, RowFact, RowVersion, Shape, Site, Value, WorkDag, binary,
    header_runs::branches, match_history_seed, screening_anchors, screening_repeat,
    screening_samples, tail, version,
};
use crate::native_artifact::program::compact_invocation::production_work::Expr;
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
pub(in super::super) struct Span {
    pub(super) owner: u32,
    pub(super) input: RowFact,
    pub(super) length: RowVersion,
    pub(super) begin: Value,
    pub(super) end: Value,
    pub(super) maximum_bytes: Expr,
}

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    span: Span,
    stored_decision: RowVersion,
    sparse_producer: RowVersion,
    pub(in super::super) sparse_repeats: screening_repeat::Certificate,
    pub(in super::super) sparse_activation: Activation,
    pub(in super::super) activations: [Activation; 3],
    pub(in super::super) samples: screening_samples::Certificate,
    pub(in super::super) anchors: [screening_anchors::Certificate; 2],
}

#[derive(Clone, Copy, Serialize)]
pub(in super::super) struct Activation {
    pub(in super::super) scope: u32,
    pub(in super::super) parent: u32,
    pub(in super::super) initialize: Site,
    pub(in super::super) guard: Site,
    pub(in super::super) predicate: Value,
    pub(in super::super) minimum_bytes: u64,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    plan: &Planning,
    geometry: &Geometry,
    history: &match_history_seed::Certificate,
) -> Result<Certificate, Missing> {
    let entry = (
        geometry.header,
        "match screening needs the current clipped block and its own input seed",
    );
    let owner = geometry.iteration;
    if history.caller != owner {
        return Err(entry);
    }
    let span = Span {
        owner,
        input: geometry.input,
        length: history.input_length,
        begin: geometry.begin,
        end: geometry.end,
        maximum_bytes: geometry.block_bytes,
    };
    let frame = geometry.large_span.frame;
    let uniform_minimum = geometry.large_span.minimum_bytes;
    let (start, uniform, sampler) = branches(shape, owner)
        .find_map(|(guard, test)| {
            (project(shape, test)? == (frame, 1)).then_some(())?;
            let sampler = activated(shape, owner, guard, test, 3, uniform_minimum)?;
            Some((guard, test, sampler))
        })
        .ok_or(entry)?;
    let samples = screening_samples::derive_in_block(shape, dag, plan, span, sampler)?;
    let sampler_tail = tail(shape, sampler.scope).ok_or(entry)?;
    let sample_result = sampler_tail.result();
    let first = (
        sampler_tail.exit(),
        "match screening must use the current sample result to enter its anchor scan",
    );
    let uniform_anchor = branches(shape, owner)
        .find_map(|(guard, test)| {
            if test != sample_result || !shape.definition_precedes(sampler_tail.exit(), guard) {
                return None;
            }
            activated(shape, owner, guard, test, 6, uniform_minimum)
        })
        .ok_or(first)?;
    let uniform_scan = screening_anchors::derive_in_block(shape, dag, span, uniform_anchor)?;
    let uniform_tail = tail(shape, uniform_anchor.scope).ok_or(first)?;

    let route = (
        uniform_tail.exit(),
        "match screening needs the proved uniform result and the checked sparse activation",
    );
    let (stored, sparse_activation) = branches(shape, owner)
        .find_map(|(guard, test)| {
            let [not_stored, wide] = binary(shape, test, Op::BoolAnd, guard)?;
            let &[stored] = scalar(shape, not_stored, Op::BoolNot, guard)? else {
                return None;
            };
            let [count, minimum] = binary(shape, wide, Op::U64Ge, guard)?;
            let minimum = shape.u64(minimum)?;
            if binary(shape, count, Op::U64Sub, guard)? != [span.end, span.begin] || minimum == 0 {
                return None;
            }
            let (outer, [(screened, screened_at), (other, _)]) =
                shape.values_selected_by(stored, uniform, guard)?;
            let (inner, [(anchored, used), (inactive, _)]) =
                shape.values_selected_by(screened, sample_result, screened_at)?;
            if outer != start
                || inner != uniform_anchor.guard
                || anchored != uniform_tail.result()
                || !shape.definition_precedes(uniform_tail.exit(), used)
                || [other, inactive].map(|value| shape.boolean(value)) != [Some(false); 2]
            {
                return None;
            }
            let activate = activated(shape, owner, guard, test, 3, minimum)?;
            Some((version(stored, shape.site(not_stored)?), activate))
        })
        .ok_or(route)?;
    let sparse = tail(shape, sparse_activation.scope).ok_or(route)?;
    let check = sparse_activation.predicate;
    let sparse_at = sparse_activation.guard;
    let sparse_anchor = branches(shape, owner)
        .find_map(|(guard, test)| {
            let (entry, [(current, at), (inactive, _)]) =
                shape.values_selected_by(test, check, guard)?;
            if entry != sparse_at
                || current != sparse.result()
                || shape.boolean(inactive) != Some(false)
                || !shape.definition_precedes(sparse.exit(), at)
            {
                return None;
            }
            activated(
                shape,
                owner,
                guard,
                test,
                6,
                sparse_activation.minimum_bytes,
            )
        })
        .ok_or(route)?;
    let sparse_scan = screening_anchors::derive_in_block(shape, dag, span, sparse_anchor)?;
    let sparse_repeats = screening_repeat::derive_in_block(
        shape,
        dag,
        span,
        sparse_activation,
        version(sparse_anchor.predicate, sparse_anchor.guard),
    )?;
    Ok(Certificate {
        span,
        stored_decision: stored,
        sparse_producer: sparse_repeats.returned,
        sparse_repeats,
        sparse_activation,
        activations: [sampler, uniform_anchor, sparse_anchor],
        samples,
        anchors: [uniform_scan, sparse_scan],
    })
}

fn activated(
    shape: &Shape<'_, '_>,
    owner: u32,
    guard: Site,
    predicate: Value,
    arity: usize,
    minimum_bytes: u64,
) -> Option<Activation> {
    let mut choices = shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, cycle)| {
            let Loop::Tail(child) = cycle else {
                return None;
            };
            let id = id as u32;
            let initialize = child.initialize();
            if child.parent() != Some(owner)
                || shape.kind(child.result()) != Some(Kind::Bool)
                || !shape.true_edge_precedes(guard, initialize)
                || shape.pack(child.seed(), initialize)?.len() != arity
            {
                return None;
            }
            shape.tail_geometry(id, child)?;
            Some(Activation {
                scope: id,
                parent: owner,
                initialize,
                guard,
                predicate,
                minimum_bytes,
            })
        });
    let activate = choices.next()?;
    choices.next().is_none().then_some(activate)
}
