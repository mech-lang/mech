//! Thread the exact token row and cursor between a parser's two phases and
//! the enclosing block. This proof carries identities, not match bounds.
use super::super::super::{
    Loop, Missing,
    latest_write::{Place, Resolver},
    shapes::Shape,
};
use super::super::{Geometry, project};
use super::RowVersion;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize)]
pub(in super::super::super) struct ParserPaths {
    pub(in super::super::super) block: RowVersion,
    pub(in super::super::super) token_field: usize,
    pub(in super::super::super) alternatives: Vec<ParserPath>,
}

#[derive(Serialize)]
pub(in super::super::super) struct ParserPath {
    pub(in super::super::super) first: Vec<u32>,
    pub(in super::super::super) last: Option<u32>,
    pub(in super::super::super) tokens: RowVersion,
    pub(in super::super::super) covered: RowVersion,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    blocks: &Geometry,
) -> Result<ParserPaths, Missing> {
    let at = blocks.reset.block.at;
    let bad = (
        at,
        "match block must clear and publish the same token row returned by its parser phases",
    );
    let block = blocks.reset.block;
    let token_field = blocks.reset.block_field;
    let Loop::Tail(outer) = &shape.plan().iterations()[blocks.iteration as usize] else {
        return Err(bad);
    };
    let mut paths = ParserPaths {
        block,
        token_field,
        alternatives: Vec::new(),
    };
    let unresolved = leaves(shape, resolve, Place::value(block.value, at)).ok_or(bad)?;
    let mut parser_results = BTreeMap::<u32, Vec<u32>>::new();
    for place in unresolved {
        let packet = shape.pack(place.value, place.at).ok_or(bad)?;
        let &[_, tokens, covered] = packet else {
            return Err(bad);
        };
        if packet.get(token_field) != Some(&tokens) {
            return Err(bad);
        }
        let last = if shape.lane(outer.carrier(), tokens) == Some(blocks.reset.next_lane as u32) {
            if shape.u64(covered) != Some(0) {
                return Err(bad);
            }
            None
        } else {
            let (token_frame, tokens_field) = project(shape, tokens).ok_or(bad)?;
            if tokens_field != 1 || project(shape, covered) != Some((token_frame, 2)) {
                return Err(bad);
            }
            let returned =
                resolve.resolve(Place::value(token_frame, shape.site(tokens).ok_or(bad)?));
            let &(scope, body) = resolve.tails.get(&returned.value.get()).ok_or(bad)?;
            let proof = blocks
                .dense
                .get(&scope)
                .ok_or(bad)?
                .as_ref()
                .map_err(|reason| *reason)?;
            if body.parent() != Some(blocks.iteration)
                || !returned.fields.is_empty()
                || !shape.definition_precedes(body.exit(), returned.at)
            {
                return Err(bad);
            }
            let first = if let Some(known) = parser_results.get(&scope) {
                known.clone()
            } else {
                let stages = previous(shape, resolve, blocks, scope, proof, bad)?;
                parser_results.insert(scope, stages.clone());
                stages
            };
            Some((scope, first))
        };
        let (last, first) = last.map_or((None, Vec::new()), |(scope, first)| (Some(scope), first));
        paths.alternatives.push(ParserPath {
            first,
            last,
            tokens: RowVersion {
                value: tokens,
                at: place.at,
            },
            covered: RowVersion {
                value: covered,
                at: place.at,
            },
        });
    }
    if parser_results.is_empty() {
        return Err(bad);
    }
    Ok(paths)
}

fn previous(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    blocks: &Geometry,
    id: u32,
    proof: &super::dense::DenseWindow,
    bad: Missing,
) -> Result<Vec<u32>, Missing> {
    let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
        return Err(bad);
    };
    let init = tail.initialize();
    let seed = shape.pack(tail.seed(), init).ok_or(bad)?;
    let lane = |v| shape.lane(tail.carrier(), v).map(|lane| lane as usize);
    let token_lane = lane(proof.current_tokens.value).ok_or(bad)?;
    let cursor_lane = lane(proof.cursor).ok_or(bad)?;
    let stop_lane = lane(proof.stop).ok_or(bad)?;
    if seed.get(stop_lane) != Some(&blocks.end) {
        return Err(bad);
    }
    let seed_tokens = *seed.get(token_lane).ok_or(bad)?;
    let seed_cursor = *seed.get(cursor_lane).ok_or(bad)?;
    let seed_covered = *seed.get(3).ok_or(bad)?;
    let (frame, 1) = project(shape, seed_tokens).ok_or(bad)? else {
        return Err(bad);
    };
    if project(shape, seed_covered) != Some((frame, 2))
        || project(shape, seed_cursor) != Some((frame, 3))
    {
        return Err(bad);
    }
    let used = shape.site(seed_tokens).ok_or(bad)?;
    let mut pending = vec![Place::value(frame, used)];
    let mut earlier = BTreeSet::new();
    let mut seen = BTreeSet::new();
    while let Some(value) = pending.pop() {
        let value = resolve.resolve(value);
        if !seen.insert((value.value.get(), value.at)) {
            continue;
        }
        if let Some(&(previous, before)) = resolve.tails.get(&value.value.get()) {
            let good = blocks
                .sampled_backwards
                .get(&previous)
                .is_some_and(Result::is_ok)
                || blocks.wide.get(&previous).is_some_and(Result::is_ok)
                || blocks
                    .dense
                    .get(&previous)
                    .and_then(|entry| entry.as_ref().ok())
                    .is_some_and(|dense| dense_start(shape, blocks, before, dense));
            if !good
                || !value.fields.is_empty()
                || previous == id
                || before.parent() != Some(blocks.iteration)
                || !shape.definition_precedes(before.exit(), value.at)
            {
                return Err(bad);
            }
            earlier.insert(previous);
        } else {
            pending.extend(resolve.copies(&value).ok_or(bad)?);
        }
    }
    if earlier.is_empty() {
        return Err(bad);
    }
    Ok(earlier.into_iter().collect())
}

fn leaves(shape: &Shape<'_, '_>, resolve: &Resolver<'_, '_>, root: Place) -> Option<Vec<Place>> {
    let mut pending = vec![root];
    let mut leaves = Vec::new();
    let mut seen = BTreeSet::new();
    while let Some(value) = pending.pop() {
        let value = resolve.resolve(value);
        if !seen.insert((value.value.get(), value.at)) {
            continue;
        }
        if shape.pack(value.value, value.at).is_some() && value.fields.is_empty() {
            leaves.push(value);
        } else {
            pending.extend(resolve.copies(&value)?);
        }
    }
    Some(leaves)
}

fn dense_start(
    shape: &Shape<'_, '_>,
    blocks: &Geometry,
    tail: &super::Tail,
    dense: &super::dense::DenseWindow,
) -> bool {
    let first = || {
        let Loop::Tail(outer) = &shape.plan().iterations()[blocks.iteration as usize] else {
            return None;
        };
        let seeds = shape.pack(tail.seed(), tail.initialize())?;
        let lane = |value| shape.lane(tail.carrier(), value).map(|lane| lane as usize);
        let tokens = *seeds.get(lane(dense.current_tokens.value)?)?;
        let cursor = *seeds.get(lane(dense.cursor)?)?;
        let covered = *seeds.get(3)?;
        let interior = *seeds.get(10)?;
        (shape.lane(outer.carrier(), tokens) == Some(blocks.reset.next_lane as u32)
            && cursor == blocks.begin
            && shape.u64(covered) == Some(0)
            && shape.boolean(interior) == Some(true))
        .then_some(())
    };
    first().is_some()
}
