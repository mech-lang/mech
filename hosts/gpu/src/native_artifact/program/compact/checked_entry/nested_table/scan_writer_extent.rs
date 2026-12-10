//! Compose the current payload row, append sizes, and replacement copy costs.

use super::{
    Action, Bounds, CompactPortKind, Expr, Loop, Primitive, RowFact, RowVersion, Shape, Site,
    SourceValue as Value, Visits, WorkDag, WorkOp, append_elements, bound_scalar, parse_passes,
    scan_effects::{BufferChange, Change, Span},
    scan_header, scan_header_items, scan_payload, scan_rows, scan_stored_block, upper_row,
};
use serde::Serialize;
use std::collections::BTreeMap;

const U8: CompactPortKind = CompactPortKind::U8;
// The little-endian append checks this limit before changing backing.
const LE_BYTES: u64 = 8;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) initial_prefix: RowFact,
    input_elements: Expr,
    collected_blocks: Expr,
    outer_backedge: [Site; 2],
    stream_result: RowVersion,
    stream_upper: Expr,
    flushed_stream_upper: Expr,
    maximum_bulk_bytes_per_input_byte: u64,
    maximum_header_bytes_per_block: u64,
    maximum_append_copies: Expr,
    maximum_total_copy_bytes: Expr,
    writes: Vec<Write>,
}

#[derive(Serialize)]
struct Write {
    site: Site,
    maximum_calls: Expr,
    maximum_appended_bytes: Expr,
    maximum_total_copy_bytes: Expr,
}

pub(super) fn compose(
    bounds: &mut Bounds,
    shape: &Shape<'_, '_>,
    outer_id: u32,
    stored: &scan_stored_block::Proof,
    lengths: &scan_header::Proof,
    items: &scan_header_items::Proof,
    payload: &scan_payload::Proof,
) -> Option<Proof> {
    let Loop::Tail(outer) = shape.plan().iterations().get(outer_id as usize)? else {
        return None;
    };
    let init = outer.initialize();
    let lane = stored.output.lanes[0] as usize;
    let reserved = *shape.pack(outer.seed(), init)?.get(lane)?;
    let (reserve_site, [borrowed, amount]) =
        parse_passes::call(shape, reserved, Primitive::SequenceReserve, init)?;
    if shape.borrowed_row(borrowed, reserve_site)? != stored.output.initial_prefix
        || shape.lane(outer.carrier(), stored.prefix)? as usize != lane
        || lengths.initial_prefix != stored.prefix
        || items.starting_prefix != lengths.second_output
        || stored.output_join().0 != payload.output.selected
        || bounds.publication_stream.is_some()
    {
        return None;
    }
    let prefix_port = shape
        .plan()
        .inputs()
        .iter()
        .position(|port| port.value() == stored.output.initial_prefix)?;
    let Visits::WholeCall { expression: blocks } = *bounds.loops.get(&outer_id)? else {
        return None;
    };
    let graph = &mut bounds.graph;
    let input = bounds.extents.input_elements;
    let prefix = graph.row_length(prefix_port, U8)?;
    let reservation = bound_scalar(graph, shape, amount, reserve_site, 0)?;
    let capacity = graph.binary(WorkOp::Add, prefix, reservation)?;
    let mut initial = upper_row(reserved, reserve_site, U8, prefix);
    initial.extent.exact = Some(prefix);
    initial.extent.reservation = Some(capacity);
    let mut loan = initial;
    loan.row.value = borrowed;
    loan.extent.reservation = None;

    // Both branches consume disjoint intervals of the collected input. A
    // stored byte accounts for itself and at most one six-byte header. A
    // compressed payload append consumes at least one byte, even when it
    // emits no bytes. Share the larger per-byte bound across both routes.
    let bytes_per_input = stored
        .maximum_header_per_visit
        .checked_add(1)?
        .max(payload.widths.maximum_append_bytes);
    let input_bytes = scaled(graph, input, bytes_per_input)?;
    let dynamic_header = LE_BYTES
        .checked_add(lengths.maximum_second_flush_bytes)?
        .checked_add(items.maximum_growth)?;
    let per_block = dynamic_header
        .max(LE_BYTES)
        .checked_add(payload.output.maximum_block_flush_bytes)?;
    let header_bytes = scaled(graph, blocks, per_block)?;
    let growth = graph.binary(WorkOp::Add, input_bytes, header_bytes)?;
    let stream_upper = graph.binary(WorkOp::Add, prefix, growth)?;
    let final_byte = graph.constant(payload.output.maximum_public_flush_bytes);
    let flushed_stream_upper = graph.binary(WorkOp::Add, stream_upper, final_byte)?;
    let stream_result = RowVersion {
        value: outer.result(),
        at: outer.exit(),
    };

    let one = graph.constant(1);
    let zero = graph.constant(0);
    let mut ledger = Ledger {
        shape,
        graph,
        effects: BTreeMap::new(),
        writes: vec![Write {
            site: reserve_site,
            maximum_calls: one,
            maximum_appended_bytes: zero,
            maximum_total_copy_bytes: prefix,
        }],
        stream_upper,
    };
    ledger.effects.insert(
        reserve_site,
        BufferChange {
            before: Some(loan),
            after: initial,
            copied: prefix,
            change: Change::Reserve {
                amount: RowVersion {
                    value: amount,
                    at: reserve_site,
                },
            },
        },
    );
    for site in stored.header_appends {
        let Action::LibraryCall {
            template, operands, ..
        } = shape.action(site)
        else {
            return None;
        };
        let bytes = append_elements(shape, template.primitive(), operands, U8)?;
        ledger.append(site, bytes, input, None, None)?;
    }
    ledger.span(stored.append_span, input, stored.maximum_payload_per_visit)?;
    for (site, maximum) in [
        (items.static_append(), LE_BYTES),
        (lengths.first_append, LE_BYTES),
        (lengths.second_append, lengths.maximum_second_flush_bytes),
        (
            payload.output.block_append,
            payload.output.maximum_block_flush_bytes,
        ),
    ] {
        ledger.append(site, maximum, blocks, None, None)?;
    }
    let items_per_call = scaled(ledger.graph, blocks, items.maximum_items)?;
    let dynamic_items = scaled(ledger.graph, blocks, items.maximum_growth)?;
    ledger.append(
        items.append,
        items.maximum_append_bytes,
        items_per_call,
        Some(dynamic_items),
        None,
    )?;
    ledger.append(
        payload.append,
        payload.widths.maximum_append_bytes,
        input,
        None,
        None,
    )?;
    ledger.append(
        payload.output.public_append,
        payload.output.maximum_public_flush_bytes,
        one,
        None,
        Some(flushed_stream_upper),
    )?;

    // At most five replacements per stored chunk, versus one per active
    // compressed input visit. Dynamic and static header writes are mutually
    // exclusive. The initial reserve can separately copy the borrowed prefix.
    let input_copies = scaled(ledger.graph, input, 1 + stored.header_appends.len() as u64)?;
    let block_copies = scaled(ledger.graph, blocks, items.maximum_items.checked_add(3)?)?;
    let regular = ledger
        .graph
        .binary(WorkOp::Add, input_copies, block_copies)?;
    let maximum_append_copies = ledger.graph.binary(WorkOp::Add, regular, one)?;
    let appended_copies =
        ledger
            .graph
            .binary(WorkOp::Multiply, stream_upper, maximum_append_copies)?;
    let maximum_total_copy_bytes = ledger.graph.binary(WorkOp::Add, prefix, appended_copies)?;
    if ledger
        .effects
        .keys()
        .any(|site| bounds.prefix_effects.contains_key(site))
    {
        return None;
    }
    bounds.known_rows.extend(
        ledger
            .effects
            .values()
            .map(|effect| (effect.after.row.value.get(), effect.after)),
    );
    bounds.prefix_effects.extend(ledger.effects);
    bounds
        .bounded_results
        .insert(stream_result.value.get(), (stream_result.at, stream_upper));
    bounds.publication_stream = Some(stream_result);
    Some(Proof {
        initial_prefix: initial,
        input_elements: input,
        collected_blocks: blocks,
        outer_backedge: [outer.latch(), outer.header()],
        stream_result,
        stream_upper,
        flushed_stream_upper,
        maximum_bulk_bytes_per_input_byte: bytes_per_input,
        maximum_header_bytes_per_block: per_block,
        maximum_append_copies,
        maximum_total_copy_bytes,
        writes: ledger.writes,
    })
}

fn scaled(graph: &mut WorkDag, expression: Expr, factor: u64) -> Option<Expr> {
    let constant = graph.constant(factor);
    graph.binary(WorkOp::Multiply, expression, constant)
}

struct Ledger<'a, 'p> {
    shape: &'a Shape<'a, 'p>,
    graph: &'a mut WorkDag,
    effects: BTreeMap<Site, BufferChange>,
    writes: Vec<Write>,
    stream_upper: Expr,
}

impl Ledger<'_, '_> {
    fn append(
        &mut self,
        site: Site,
        bytes: u64,
        visits: Expr,
        total: Option<Expr>,
        published: Option<Expr>,
    ) -> Option<()> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.shape.action(site)
        else {
            return None;
        };
        let &previous = operands.first()?;
        match (template.primitive(), operands.as_ref()) {
            (Primitive::SequenceAppend, [_, byte])
                if bytes == 1 && self.shape.kind(*byte) == Some(super::Kind::U8) =>
            {
                ()
            }
            (Primitive::SequenceAppendLeBytes, [_, word, size])
                if bytes <= LE_BYTES
                    && self.shape.kind(*word) == Some(super::Kind::U64)
                    && self.shape.kind(*size) == Some(super::Kind::U8) =>
            {
                ()
            }
            _ => return None,
        }
        let total = total.map_or_else(|| scaled(self.graph, visits, bytes), Some)?;
        self.write(
            site,
            previous,
            *output,
            visits,
            total,
            published,
            Change::Append {
                elements: bytes,
                total: Some(total),
                returned: None,
            },
        )
    }

    fn span(&mut self, site: Site, input: Expr, maximum: u64) -> Option<()> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.shape.action(site)
        else {
            return None;
        };
        let &[previous, row, start, count] = operands.as_ref() else {
            return None;
        };
        if template.primitive() != Primitive::SequenceAppendSublist
            || scan_rows::kind(self.shape, row) != Some(U8)
        {
            return None;
        }
        let limit = self.graph.constant(maximum);
        let maximum_bytes = self.graph.binary(WorkOp::Minimum, input, limit)?;
        self.write(
            site,
            previous,
            *output,
            input,
            input,
            None,
            Change::Span(Span {
                row: RowVersion {
                    value: row,
                    at: site,
                },
                start: RowVersion {
                    value: start,
                    at: site,
                },
                length: RowVersion {
                    value: count,
                    at: site,
                },
                maximum_bytes,
                total_bytes: input,
            }),
        )
    }

    fn write(
        &mut self,
        site: Site,
        previous: Value,
        result: Value,
        visits: Expr,
        total: Expr,
        published: Option<Expr>,
        change: Change,
    ) -> Option<()> {
        if [previous, result]
            .into_iter()
            .any(|row| scan_rows::kind(self.shape, row) != Some(U8))
        {
            return None;
        }
        let before = upper_row(previous, site, U8, self.stream_upper);
        let after = upper_row(result, site, U8, published.unwrap_or(self.stream_upper));
        let copied = self.stream_upper;
        let maximum_total_copy_bytes = self.graph.binary(WorkOp::Multiply, copied, visits)?;
        if self
            .effects
            .insert(
                site,
                BufferChange {
                    before: Some(before),
                    after,
                    copied,
                    change,
                },
            )
            .is_some()
        {
            return None;
        }
        self.writes.push(Write {
            site,
            maximum_calls: visits,
            maximum_appended_bytes: total,
            maximum_total_copy_bytes,
        });
        Some(())
    }
}
