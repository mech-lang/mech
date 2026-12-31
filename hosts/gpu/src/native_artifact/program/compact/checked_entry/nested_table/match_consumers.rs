//! Follow the certified match token row through the ordinary and precomputed
//! code writers, including their literal gaps and checked terminal flush.
use super::super::{
    Action, Kind, Loop, Missing, Op, Primitive, Scalar, Value, header_runs,
    huffman_tree::binary,
    latest_write::{Place, Resolver},
    literal_quad, literal_terminal,
    shapes::{Shape, Site},
    stored_writer::operands_for,
};
use super::{Geometry, RowVersion, branches};
use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;
use header_runs::precode::writer::{flush, state_frame};
use mech_engine::native_artifact::NativeCollectionSource as Source;
use crate::native_artifact::compact_runtime::RelativeFields;
use serde::Serialize;
use std::collections::BTreeMap;

#[path = "indexed_writer.rs"]
pub(in super::super) mod indexed;
#[path = "written_slots.rs"]
pub(in super::super) mod slots;
#[path = "relative_writers.rs"]
pub(in super::super) mod relative;

#[derive(Serialize)]
pub(in super::super) struct Writer {
    pub(in super::super) iteration: u32,
    pub(in super::super) header: Site,
    pub(in super::super) latch: Site,
    pub(in super::super) seed: RowVersion,
    pub(in super::super) carried: RowVersion,
    pub(in super::super) output: RowVersion,
    pub(in super::super) final_prefix: RowVersion,
    pub(in super::super) token_row: RowVersion,
    pub(in super::super) token_read: Site,
    pub(in super::super) token_bound: super::super::writer_resources::ReadBound,
    pub(in super::super) token_count: RowVersion,
    pub(in super::super) start: Value,
    pub(in super::super) next_match: Value,
    pub(in super::super) end: Value,
    pub(in super::super) literal_run: u32,
    pub(in super::super) run_effects: literal_quad::RunEffects,
    pub(in super::super) append: Site,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(in super::super) split: Option<literal_quad::split::Split>,
    pub(in super::super) terminal_symbol: Site,
    pub(in super::super) terminal_selector: u64,
    pub(in super::super) terminal_flush: Site,
    pub(in super::super) coded_reads: Vec<CodedRead>,
    pub(in super::super) ordinary_reads: Vec<OrdinaryRead>,
}

#[derive(Serialize)]
pub(in super::super) struct CodedRead {
    pub(in super::super) current: RowVersion,
    pub(in super::super) index: Value,
    pub(in super::super) collection: u32,
    pub(in super::super) initialized: u64,
}

#[derive(Serialize)]
pub(in super::super) struct OrdinaryRead {
    pub(in super::super) current: RowVersion,
    pub(in super::super) selector: Value,
    pub(in super::super) maximum_selector: u64,
    pub(in super::super) initialized: Option<u64>,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    blocks: &Geometry,
) -> BTreeMap<u32, Result<Writer, Missing>> {
    let budget = blocks.token_budget.as_ref();
    shape.plan().iterations().iter().enumerate().filter_map(|(id, candidate)| {
        let id = id as u32;
        let Loop::Tail(tail) = candidate else { return None };
        if tail.parent() != Some(blocks.iteration) {
            return None;
        }
        let (rank, count) = shape.rank_guard(id, tail)?;
        let seed = shape.pack(tail.seed(), tail.initialize())?;
        if !matches!(seed.len(), 11 | 13) || shape.lane(tail.carrier(), count) != Some(seed.len() as u32 - 1) {
            return None;
        }
        let (_, [tokens]) = operands_for(shape, *seed.last()?, Primitive::SequenceLength, tail.initialize())?;
        let proof = (|| {
            let budget = budget?;
            let row = resolve.resolve(Place::value(tokens, tail.initialize()));
            if row.value != budget.row.value || row.fields != [budget.field] {
                return None;
            }
            prove(shape, resolve, Encoding::Packed(blocks, budget), id, tail, rank, count, tokens)
        })().ok_or((tail.header(), "match writer requires the current counted token row, literal intervals, and complete output transport"));
        Some((id, proof))
    }).collect()
}

#[derive(Clone, Copy)]
enum Encoding<'a> {
    Packed(&'a Geometry, &'a super::TokenBudget),
    Relative([Value; 2], u64, RelativeFields),
    Slots([Value; 2], slots::Cache),
    Indexed([Value; 2], u64, indexed::Index),
}

fn prove(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    encoding: Encoding<'_>,
    id: u32,
    tail: &super::Tail,
    rank: Value,
    count: Value,
    seed_tokens: Value,
) -> Option<Writer> {
    shape.tail_geometry(id, tail)?;
    let init = tail.initialize();
    let latch = tail.latch();
    let finish = tail.finish();
    let seed = shape.pack(tail.seed(), init)?;
    let next = shape.pack(tail.next(), latch)?;
    let width = seed.len();
    let (start, stop) = match encoding {
        Encoding::Packed(blocks, _) => (blocks.begin, blocks.end),
        Encoding::Indexed([begin, end], ..) | Encoding::Relative([begin, end], ..) | Encoding::Slots([begin, end], _) => (begin, end),
    };
    let relative = match encoding {
        Encoding::Relative(_, _, fields) => Some(fields),
        _ => None,
    };
    let length_mask = match encoding {
        Encoding::Packed(_, budget) => budget.layout.lower.length_mask(),
        Encoding::Relative(_, _, fields) => fields.length_mask(),
        Encoding::Slots(_, cache) => cache.layout.lower.length_mask(),
        Encoding::Indexed(_, _, index) => index.lower.length_mask(),
    };
    if next.len() != width
        || seed.get(4..=6)? != [start, stop, start]
        || shape.u64(seed[width - 2]) != Some(0)
        || seed[7] != seed_tokens
        || [3, 4, 5, 7, 8]
            .into_iter()
            .chain(9..width - 2)
            .chain([width - 1])
            .any(|lane| !shape.invariant_lane(tail, lane as u32))
    {
        return None;
    }
    let (loaded, more, token_read, tokens) = token_value(shape, id, tail, rank, count, next[7], 7, length_mask)?;
    let guard = branches(shape, id).find_map(|(site, test)| {
        (test == more && shape.true_edge_precedes(site, token_read)).then_some(site)
    })?;
    let length = RowVersion { value: count, at: shape.site(count)? };
    let token_bound = if matches!(encoding, Encoding::Indexed(..)) {
        super::super::writer_resources::ReadBound::PopulatedPrefix { count: length, guard }
    } else if matches!(encoding, Encoding::Slots(..)) {
        let Action::LibraryCall { operands, .. } = shape.action(token_read) else { return None };
        super::super::writer_resources::current_length_guard(shape, token_read, tokens, *operands.get(1)?)?
    } else {
        super::super::writer_resources::ReadBound::CurrentLength { length, guard }
    };
    if !edge(shape, id, more, true, latch) || !edge(shape, id, more, false, finish) {
        return None;
    }
    let [begin, end] = [next[4], next[5]];
    let [match_at, decoded] = binary(shape, next[6], Op::U64Add, latch)?;
    if !masked_token(shape, decoded, loaded, 0, length_mask, latch)
        || !binary(shape, next[width - 2], Op::U64Add, latch)
            .is_some_and(|[before, one]| before == rank && shape.u64(one) == Some(1))
    {
        return None;
    }
    let (_, [(offset, used), (to, _)]) = shape.values_selected_by(match_at, more, latch)?;
    let position_ok = match encoding {
        Encoding::Indexed(_, _, index) => {
            let [base, amount] = binary(shape, offset, Op::U64Add, used)?;
            base == begin && masked_token(shape, amount, loaded, index.lower.shifts()[1], index.position_mask, used)
        }
        Encoding::Slots(_, cache) => masked_token(
            shape, offset, loaded, cache.layout.lower.shifts()[1], cache.layout.position_mask(), used,
        ),
        Encoding::Relative(..) | Encoding::Packed(..) => {
            let [base, amount] = binary(shape, offset, Op::U64Add, used)?;
            base == begin && match encoding {
                Encoding::Relative(_, _, fields) => binary(shape, amount, Op::U64ShrWrap, used)
                    .is_some_and(|[value, by]| value == loaded && shape.u64(by) == Some(fields.shifts()[1])),
                Encoding::Packed(_, budget) => masked_token(
                    shape, amount, loaded, budget.layout.lower.shifts()[1], budget.layout.position_mask(), used,
                ),
                _ => return None,
            }
        }
    };
    if to != end || !position_ok {
        return None;
    }
    let state = state_frame(shape, next[..3].try_into().ok()?)?;
    let flush = flush(shape, tail.returned(), finish)?;
    if state_frame(shape, [flush.prefix, flush.word, flush.count])? != state
        || !edge(shape, id, more, false, flush.site)
        || !same_exit(shape, tail)
    {
        return None;
    }
    let (append, body, literal_run, position, split) = if !matches!(encoding, Encoding::Packed(..)) {
        let gap = if relative.is_some() { relative::gap } else { literal_quad::pair::gap };
        let (run, position, split) = gap(shape, id, tail, next[3], next[8], match_at)?;
        if split.result != state { return None }
        let body = literal_quad::accumulation(shape, id, split.run_append, split.run_frame, split.run_use)?;
        (split.run_append, body, run, position, Some(split))
    } else {
        let write_at = shape.site(next[0])?;
        let (append, body) = shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .find_map(|(site, block)| {
                let site = site as Site;
                if block.iteration() != Some(id) || site == flush.site {
                    return None;
                }
                Some((
                    site,
                    literal_quad::accumulation(shape, id, site, state, write_at)?,
                ))
            })?;
        let literals = state_frame(shape, [body.prefix, body.bits, body.count])?;
        let (literal_run, position) = literal_gap(
            shape,
            resolve,
            tail,
            id,
            next[3],
            next[8],
            match_at,
            literals,
            shape.site(body.prefix)?,
        )?;
        (append, body, literal_run, position, None)
    };
    let Loop::Tail(run) = &shape.plan().iterations()[literal_run as usize] else {
        return None;
    };
    let run_effects = literal_quad::checked_run(shape, literal_run, run)?;
    let (terminal_symbol, terminal_selector) =
        literal_terminal::end_symbol(shape, tail, body.code, body.width, id, more)?;
    let coded_reads = if width == 13 {
        coded(
            shape,
            id,
            more,
            loaded,
            decoded,
            [next[9], next[10]],
            [seed[9], seed[10]],
            init,
            encoding,
        )?
    } else {
        Vec::new()
    };
    let ordinary_reads = match (width, encoding) {
        (11, Encoding::Packed(_, legacy)) => ordinary(shape, id, more, loaded, next[8], legacy)?,
        (11, Encoding::Slots(_, cache)) => slots::ordinary(shape, id, more, loaded, next[8], cache)?,
        (11, Encoding::Relative(..) | Encoding::Indexed(..)) => {
            relative::ordinary(shape, id, more, loaded, next[8], encoding)?
        }
        _ => Vec::new(),
    };
    // Empty, single and long gaps can each have their own accumulator.
    // No additional append may escape the common growth bound.
    if shape.plan().blocks().iter().enumerate().any(|(site, block)| {
        let site = site as Site;
        block.iteration() == Some(id) && shape.facts.is_reachable(site) == Ok(true)
            && matches!(block.action(), Action::LibraryCall { template, .. } if matches!(template.primitive(), Primitive::SequenceAppend | Primitive::SequenceAppendSublist | Primitive::SequenceAppendLeBytes))
            && ![append, flush.site].contains(&site)
            && !split.as_ref().is_some_and(|s| [s.empty_append, s.single_append].contains(&site)
                || s.pair.as_ref().is_some_and(|pair| pair.appends.contains(&site)))
    }) { return None }
    let [prefix, _, _] = shape.pack(tail.returned(), finish)?.try_into().ok()?;
    Some(Writer {
        iteration: id,
        header: tail.header(),
        latch,
        seed: RowVersion {
            value: seed[0],
            at: init,
        },
        carried: RowVersion {
            value: next[0],
            at: latch,
        },
        output: RowVersion {
            value: tail.result(),
            at: tail.exit(),
        },
        final_prefix: RowVersion {
            value: prefix,
            at: finish,
        },
        token_row: RowVersion {
            value: tokens,
            at: token_read,
        },
        token_read,
        token_bound,
        token_count: RowVersion {
            value: count,
            at: tail.header(),
        },
        start: position,
        next_match: match_at,
        end,
        literal_run,
        run_effects,
        append,
        split,
        terminal_symbol,
        terminal_selector,
        terminal_flush: flush.site,
        coded_reads,
        ordinary_reads,
    })
}

pub(in super::super) fn token_value(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &super::Tail,
    rank: Value,
    count: Value,
    expected: Value,
    lane: u32,
    length_mask: u64,
) -> Option<(Value, Value, Site, Value)> {
    if shape.lane(tail.carrier(), expected) != Some(lane) {
        return None;
    }
    let more = branches(shape, id).find_map(|(site, test)| {
        (binary(shape, test, Op::U64Lt, site) == Some([rank, count])).then_some(test)
    })?;
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let used = site as Site;
            if block.iteration() != Some(id) {
                return None;
            }
            let Action::Scalar(Scalar::Primitive {
                op: Op::U64BitAnd,
                operands,
                ..
            }) = block.action()
            else {
                return None;
            };
            let &[token, mask] = operands.as_ref() else {
                return None;
            };
            if shape.u64(mask) != Some(length_mask) {
                return None;
            }
            let (_, [(actual, preceding), (zero, _)]) =
                shape.values_selected_by(token, more, used)?;
            if shape.u64(zero) != Some(0) {
                return None;
            }
            let binding = if let Some((row, ordinal, at)) =
                shape.guarded_integer(actual, preceding, Kind::U64)
            {
                if row != expected || ordinal != rank {
                    return None;
                }
                let Action::LibraryCall { operands, .. } = shape.action(at) else {
                    return None;
                };
                (at, *operands.first()?)
            } else {
                let produced = shape.packed_source(actual, preceding);
                let (at, [row, selector]) =
                    operands_for(shape, produced, Primitive::MatrixScalarAccess, preceding)?;
                let ordinal = add_one(shape, selector, at)?;
                if shape.packed_source(row, at) != expected
                    || shape.packed_source(ordinal, at) != rank
                {
                    return None;
                }
                (at, row)
            };
            let (at, row) = binding;
            edge(shape, id, more, true, at).then_some((token, more, at, row))
        })
}

fn literal_gap(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    tail: &super::Tail,
    id: u32,
    input: Value,
    words: Value,
    end: Value,
    frame: Value,
    used: Site,
) -> Option<(u32, Value)> {
    branches(shape, id).find_map(|(site, test)| {
        let [position, bound] = binary(shape, test, Op::U64Lt, site)?;
        if shape.lane(tail.carrier(), position) != Some(6) || bound != end {
            return None;
        }
        let (_, [(replaced, use_site), (same, same_at)]) =
            shape.values_selected_by(frame, test, used)?;
        let actual = resolve.resolve(Place::value(replaced, use_site));
        let &(child, run) = resolve.tails.get(&actual.value.get())?;
        let seed = shape.pack(run.seed(), run.initialize())?;
        let before = shape.pack(same, same_at)?;
        if !actual.fields.is_empty()
            || run.parent() != Some(id)
            || !shape.definition_precedes(run.exit(), actual.at)
            || !edge(shape, id, test, true, run.initialize())
            || seed.get(..3)? != before
            || seed.get(3..)? != [input, position, end, words]
            || before
                .iter()
                .copied()
                .enumerate()
                .any(|(i, v)| shape.lane(tail.carrier(), v) != Some(i as u32))
        {
            return None;
        }
        Some((child, position))
    })
}

fn coded(
    shape: &Shape<'_, '_>,
    id: u32,
    more: Value,
    token: Value,
    length: Value,
    rows: [Value; 2],
    sources: [Value; 2],
    init: Site,
    encoding: Encoding<'_>,
) -> Option<Vec<CodedRead>> {
    let maximum = match encoding {
        Encoding::Packed(_, budget) => budget.maximum_match,
        Encoding::Relative(_, n, _) | Encoding::Indexed(_, n, _) => n,
        Encoding::Slots(..) => return None,
    };
    let (lengths, initialized_lengths) = exact_collection(shape, sources[0], init)?;
    let (distances, initialized_distances) = exact_collection(shape, sources[1], init)?;
    if initialized_lengths <= maximum {
        return None;
    }
    let collection_ids = [lengths, distances];
    let mut reads = [None, None];
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration() != Some(id) {
            continue;
        }
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = block.action()
        else {
            continue;
        };
        let &[row, selector] = operands.as_ref() else {
            continue;
        };
        if template.primitive() != Primitive::MatrixScalarAccess {
            continue;
        }
        let Some(slot) = rows.iter().position(|&candidate| candidate == row) else {
            continue;
        };
        let ordinal = add_one(shape, selector, site)?;
        let exact = if slot == 0 {
            ordinal == length && shape.kind(*output) == Some(Kind::U32)
        } else if let Encoding::Relative(_, _, fields) = encoding {
            relative::slot(shape, ordinal, token, site, fields)? < initialized_distances
                && shape.kind(*output) == Some(Kind::U64)
        } else {
            let [packed, shift] = binary(shape, ordinal, Op::U64ShrWrap, site)?;
            let (expected, bound) = match encoding {
                Encoding::Indexed(_, _, index) => (index.slot, index.maximum),
                Encoding::Packed(_, budget) => (budget.layout.slot,
                    budget.packing.values().map(|p| p.distance_slot_maximum).max()?),
                _ => return None,
            };
            bound < initialized_distances && packed == token
                && shape.u64(shift) == Some(expected)
                && shape.kind(*output) == Some(Kind::U64)
        };
        if !exact || !edge(shape, id, more, true, site) {
            return None;
        }
        let read = CodedRead {
            current: RowVersion {
                value: row,
                at: site,
            },
            index: selector,
            collection: collection_ids[slot],
            initialized: [initialized_lengths, initialized_distances][slot],
        };
        if reads[slot].replace(read).is_some() {
            return None;
        }
    }
    reads.into_iter().collect()
}

fn ordinary(
    shape: &Shape<'_, '_>,
    id: u32,
    more: Value,
    token: Value,
    words: Value,
    budget: &super::TokenBudget,
) -> Option<Vec<OrdinaryRead>> {
    let recipe = budget.packing.values().next()?;
    let mut reads = [None, None, None];
    if !budget.packing.values().all(|producer| {
        producer.recipe_table == recipe.recipe_table
            && producer.recipe_initialized == recipe.recipe_initialized
            && producer.layout == budget.layout
            && producer.distance_slot_maximum == recipe.distance_slot_maximum
    }) {
        return None;
    }
    for (site, block) in shape.plan().blocks().iter().enumerate() {
        let site = site as Site;
        if block.iteration() != Some(id) {
            continue;
        }
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = block.action()
        else {
            continue;
        };
        let &[row, selector] = operands.as_ref() else {
            continue;
        };
        if template.primitive() != Primitive::MatrixScalarAccess
            || shape.kind(*output) != Some(Kind::U32)
        {
            continue;
        }
        let distance_slot = |ordinal| {
            let [current, shift] = binary(shape, ordinal, Op::U64ShrWrap, site)?;
            (token == current && shape.u64(shift) == Some(budget.layout.slot)).then_some(())
        };
        let (route, maximum_selector, initialized) = if row == words {
            if !edge(shape, id, more, true, site) {
                continue;
            }
            let ordinal = add_one(shape, selector, site)?;
            if let Some([code, mask]) = binary(shape, ordinal, Op::U64BitAnd, site) {
                if !masked_token(shape, code, token, budget.layout.recipe, budget.layout.recipe_mask(), site) {
                    return None;
                }
                let [_, symbol, _] = super::packing::masked_extent(
                    shape, recipe.recipe_table, budget.maximum_match, shape.u64(mask)?,
                )?;
                (0, symbol.checked_add(1)?, None)
            } else {
                let [base, slot] = binary(shape, ordinal, Op::U64WrappingAdd, site)?;
                distance_slot(slot)?;
                let end = shape.u64(base)?.checked_add(recipe.distance_slot_maximum)?;
                (1, end.checked_add(1)?, None)
            }
        } else if shape.packed_source(row, site) == recipe.recipe_table
            && edge(shape, id, more, true, site)
        {
            let [base, slot] = binary(shape, selector, Op::U64WrappingAdd, site)?;
            distance_slot(slot)?;
            let base = shape.u64(base)?;
            if base == 0 { return None; }
            let maximum = base.checked_add(recipe.distance_slot_maximum)?;
            if maximum > recipe.recipe_initialized {
                return None;
            }
            (2, maximum, Some(recipe.recipe_initialized))
        } else {
            continue;
        };
        let effect = OrdinaryRead {
            current: RowVersion {
                value: row,
                at: site,
            },
            selector,
            maximum_selector,
            initialized,
        };
        if reads[route].replace(effect).is_some() {
            return None;
        }
    }
    reads.into_iter().collect()
}

fn exact_collection(shape: &Shape<'_, '_>, row: Value, use_site: Site) -> Option<(u32, u64)> {
    let source = shape.packed_source(row, use_site);
    let (id, collection) = shape
        .plan()
        .collections()
        .iter()
        .enumerate()
        .find(|(_, collection)| collection.output() == source)?;
    let id = id as u32;
    let [cursor] = *collection.generators() else {
        return None;
    };
    let Loop::Collection(generator) = &shape.plan().iterations()[cursor as usize] else {
        return None;
    };
    let Source::U64Range(range) = generator.source() else {
        return None;
    };
    let progress = CollectionProgress::derive(shape.facts, cursor).ok()?;
    let [begin, end] = *range.operands();
    let length = shape.u64(end)?.checked_add(1)?;
    if range.template().primitive() != Primitive::RangeInclusive
        || shape.u64(begin) != Some(0)
        || shape.facts.predecessors(progress.exit).ok()? != [progress.header]
    {
        return None;
    }
    let mut pushes = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            matches!(block.action(), Action::CollectionPush { collection, .. } if *collection == id)
                .then_some(site as Site)
        });
    let push = pushes.next()?;
    let ready = collection.finish();
    let scope = shape.scope(use_site);
    if collection.parent() != scope
        || generator.parent() != scope
        || !shape.current_precedes(&[collection.begin()], progress.initialize, scope)
        || !shape.current_precedes(&[progress.exit], ready, scope)
    {
        return None;
    }
    (pushes.next().is_none()
        && shape.scope(push) == Some(cursor)
        && shape.current_precedes(&[push], progress.latch, Some(cursor))
        && shape.definition_precedes(ready, use_site))
    .then_some((id, length))
}

fn masked_token(
    shape: &Shape<'_, '_>,
    value: Value,
    token: Value,
    shift: u64,
    mask: u64,
    at: Site,
) -> bool {
    let Some([bits, selected]) = binary(shape, value, Op::U64BitAnd, at) else {
        return false;
    };
    shape.u64(selected) == Some(mask)
        && if shift == 0 {
            bits == token
        } else {
            binary(shape, bits, Op::U64ShrWrap, at)
                .is_some_and(|[value, width]| value == token && shape.u64(width) == Some(shift))
        }
}

fn same_exit(shape: &Shape<'_, '_>, tail: &super::Tail) -> bool {
    matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output }) if *source == tail.returned() && *output == tail.result())
}

fn edge(shape: &Shape<'_, '_>, id: u32, test: Value, selected: bool, into: Site) -> bool {
    branches(shape, id).any(|(site, candidate)| {
        candidate == test && shape.branch_edge_precedes(site, selected, into)
    })
}

fn add_one(shape: &Shape<'_, '_>, out: Value, at: Site) -> Option<Value> {
    let [value, one] = binary(shape, out, Op::U64WrappingAdd, at)
        .or_else(|| binary(shape, out, Op::U64Add, at))?;
    (shape.u64(one) == Some(1)).then_some(value)
}
