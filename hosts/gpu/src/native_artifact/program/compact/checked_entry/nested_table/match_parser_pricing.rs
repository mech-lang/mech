//! Bound the current token row consumed by fixed-code savings.

use super::super::{
    match_blocks::{Geometry, project},
    repeat_scan::offset,
};
use super::{
    Action, ActionProof, CompactPortKind, Missing, Op, Primitive, Region, RowFact, RowVersion,
    Shape, Site, Value, WorkDag, WriterScope, binary, cover_actions, frame_or_scalar,
    header_runs::branches, length, match_parser_dispatch, one_operation, operands_for, operation,
    record, row_fact, tail, version,
};
use serde::Serialize;
use std::collections::BTreeMap;

const ROW: &str = "fixed savings must count and read the joined current token row";
const STEP: &str = "fixed savings must advance one token and carry the exact bounded price";

#[derive(Serialize)]
pub(in super::super) struct Certificate {
    current: RowFact,
    count: RowVersion,
    covered: RowVersion,
    literal_bytes: RowVersion,
    rank_guard: Site,
    read: Site,
    result: RowVersion,
    maximum_bits_per_token: u64,
    pub(in super::super) scopes: [WriterScope; 1],
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    blocks: &Geometry,
    dispatch: &match_parser_dispatch::Certificate,
) -> Result<Certificate, Missing> {
    let bad = (blocks.header, ROW);
    let frame = blocks.reset.block.value;
    let row = dispatch.clear.before;
    let budget = blocks.token_budget.as_ref().ok_or(bad)?;
    if row.row != blocks.reset.source
        || row.kind != CompactPortKind::U64Row
        || row.extent.upper != budget.per_block_tokens
    {
        return Err(bad);
    }
    let candidates = shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .filter_map(|(id, _)| {
            let id = id as u32;
            let child = tail(shape, id)?;
            let init = child.initialize();
            if child.parent() != Some(blocks.iteration) {
                return None;
            }
            let &[rank, count, saved] = shape.pack(child.seed(), init)? else {
                return None;
            };
            let count = shape.packed_source(count, init);
            let (measure, [tokens]) = operands_for(shape, count, Primitive::SequenceLength, init)?;
            (shape.u64(shape.packed_source(rank, init)) == Some(0)
                && shape.u64(shape.packed_source(saved, init)) == Some(0)
                && project(shape, tokens) == Some((frame, 1)))
            .then_some((id, child, measure, tokens, count))
        });
    let mut candidates = candidates;
    let (id, child, measure, tokens, count) = candidates.next().ok_or(bad)?;
    if candidates.next().is_some() {
        return Err(bad);
    }

    let bad = (child.latch(), STEP);
    shape.tail_geometry(id, child).ok_or(bad)?;
    let &[advance, carried_count, next_saved] =
        shape.pack(child.next(), child.latch()).ok_or(bad)?
    else {
        return Err(bad);
    };
    let (rank, current_count) = shape.rank_guard(id, child).ok_or(bad)?;
    let [position, one] = binary(shape, advance, Op::U64Add, child.latch()).ok_or(bad)?;
    let [saved, contribution] = binary(shape, next_saved, Op::U64Add, child.latch()).ok_or(bad)?;
    if rank != position
        || shape.u64(one) != Some(1)
        || shape.lane(child.carrier(), rank) != Some(0)
        || shape.lane(child.carrier(), saved) != Some(2)
        || current_count != carried_count
        || !shape.invariant_lane(child, 1)
        || shape.packed_source(child.returned(), child.finish()) != saved
    {
        return Err(bad);
    }

    let read = one_operation(shape, id, Primitive::MatrixScalarAccess).ok_or(bad)?;
    let ([read_row, selector], value) =
        operation(shape, read, Primitive::MatrixScalarAccess).ok_or(bad)?;
    let gate = branches(shape, id)
        .find_map(|(site, test)| {
            (binary(shape, test, Op::U64Lt, site) == Some([rank, current_count])
                && shape.true_edge_precedes(site, read))
            .then_some(test)
        })
        .ok_or((read, ROW))?;
    let [full, stop] = [true, false].map(|taken| {
        branches(shape, id).any(|(site, test)| {
            test == gate
                && shape.branch_edge_precedes(
                    site,
                    taken,
                    if taken { child.latch() } else { child.finish() },
                )
        })
    });
    let [literal_price, bits] =
        binary(shape, contribution, Op::U64Sub, child.latch()).ok_or(bad)?;
    let [nine, length_bits] = binary(shape, literal_price, Op::U64Mul, child.latch()).ok_or(bad)?;
    let [word, mask] = binary(shape, length_bits, Op::U64BitAnd, child.latch()).ok_or(bad)?;
    let (read_guard, [yes, no]) = shape
        .values_selected_by(word, gate, child.latch())
        .ok_or(bad)?;
    let price_at = shape.site(contribution).ok_or(bad)?;
    let active_price = branches(shape, id)
        .any(|(site, test)| test == gate && shape.true_edge_precedes(site, price_at));
    if !full
        || !stop
        || read_row != tokens
        || yes.0 != value
        || shape.u64(no.0) != Some(0)
        || offset(shape, selector, rank, read) != Some(1)
        || !shape.true_edge_precedes(read_guard, read)
        || [nine, mask].map(|v| shape.u64(v)) != [Some(9), Some(511)]
        || budget.minimum_match < 4
        || Some(budget.maximum_match) > shape.u64(mask)
        || !active_price
        || !bounded_price(shape, id, bits, word, child.latch())
    {
        return Err((read, STEP));
    }
    let cover = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(blocks.iteration) {
                return None;
            }
            let Action::Scalar(super::Scalar::Primitive {
                op: Op::U64Sub,
                operands,
                output,
            }) = block.action()
            else {
                return None;
            };
            let &[span, covered] = operands.as_ref() else {
                return None;
            };
            (project(shape, covered) == Some((frame, 2))
                && binary(shape, span, Op::U64Sub, site)? == [blocks.end, blocks.begin]
                && shape.definition_precedes(measure, site))
            .then_some((site, covered, *output))
        })
        .ok_or((measure, ROW))?;
    let (literal_at, covered, literal_bytes) = cover;

    let mut actions = BTreeMap::new();
    record(
        &mut actions,
        measure,
        length(tokens, count, measure, CompactPortKind::U64Row, row.extent),
    )?;
    record(
        &mut actions,
        read,
        ActionProof::Read {
            row: row_fact(tokens, read, CompactPortKind::U64Row, row.extent),
            result: version(value, read),
            selector,
            length_guard: Some(read_guard),
        },
    )?;
    let covered_at = shape.site(covered).ok_or((literal_at, ROW))?;
    let tokens_at = shape.site(tokens).ok_or((measure, ROW))?;
    for site in [tokens_at, covered_at, literal_at] {
        record(
            &mut actions,
            site,
            frame_or_scalar(shape, site).ok_or((site, ROW))?,
        )?;
    }
    let scopes = [WriterScope {
        source: id,
        header: child.header(),
        latch: child.latch(),
        parent: child.parent(),
        active: budget.per_block_tokens,
        terminal: dag.constant(1),
        domain: super::VisitDomain::PerActivation,
    }];
    cover_actions(
        shape,
        &scopes,
        &[],
        Some(Region::loops(&[id])),
        &mut actions,
    )?;
    Ok(Certificate {
        current: row_fact(tokens, measure, CompactPortKind::U64Row, row.extent),
        count: version(count, measure),
        covered: version(covered, covered_at),
        literal_bytes: version(literal_bytes, literal_at),
        rank_guard: read_guard,
        read,
        result: version(child.result(), child.exit()),
        maximum_bits_per_token: 34,
        scopes,
        actions,
    })
}

fn bounded_price(shape: &Shape<'_, '_>, id: u32, price: Value, token: Value, at: Site) -> bool {
    let prove = || {
        let [with_distance, distance] = binary(shape, price, Op::U64Add, at)?;
        let [with_length, five] = binary(shape, with_distance, Op::U64Add, at)?;
        let [width, extra] = binary(shape, with_length, Op::U64Add, at)?;
        let [wide_extra, small_mask] = binary(shape, extra, Op::U64BitAnd, at)?;
        let [recipe, nine] = binary(shape, wide_extra, Op::U64ShrWrap, at)?;
        let [shifted, mask] = binary(shape, recipe, Op::U64BitAnd, at)?;
        let [raw, forty_two] = binary(shape, shifted, Op::U64ShrWrap, at)?;
        let (_, _, [short, long]) = shape.boolean_selection(width, at)?;
        branches(shape, id).find_map(|(site, test)| {
            let [slot, three] = binary(shape, test, Op::U64Le, site)?;
            let (guard, [zero, later]) = shape.values_selected_by(distance, test, at)?;
            let [half, one] = binary(shape, later.0, Op::U64Sub, later.1)?;
            let [source, shift] = binary(shape, half, Op::U64ShrWrap, later.1)?;
            let [entry, high] = binary(shape, slot, Op::U64ShrWrap, site)?;
            (source == slot
                && entry == token
                && shape.branch_edge_precedes(guard, false, shape.site(later.0)?)
                && [three, zero.0, one, shift, high].map(|v| shape.u64(v))
                    == [Some(3), Some(0), Some(1), Some(1), Some(59)])
            .then_some(())
        })?;
        // Five distance bits give at most 14 extra bits. Together with
        // the length code this is at most 34, below 9*4. The sum of
        // contributions is bounded by the literal price times the packed width times the token count.
        (raw == token
            && [five, small_mask, nine, mask, forty_two, short, long].map(|v| shape.u64(v))
                == [
                    Some(5),
                    Some(7),
                    Some(9),
                    Some(131071),
                    Some(42),
                    Some(7),
                    Some(8),
                ])
        .then_some(())
    };
    prove().is_some()
}
