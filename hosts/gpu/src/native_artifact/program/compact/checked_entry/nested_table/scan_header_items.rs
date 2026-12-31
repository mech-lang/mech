//! Bound the current packed precode tokens and pass the header row to payload emission.

use super::super::super::super::header_runs::{precode::writer as lengths, writer};
use super::{
    Action, CollectedBlock, Loop, Op, Place, Primitive, Production, Resolver, ResourceMembers,
    Shape, Site, SourceValue as Value, Tail, binary, binds, parse_passes, scan_header,
    scan_values::Transport,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    backedge: [Site; 2],
    run_producer: u32,
    #[serde(skip)]
    pass: u32,
    items: Value,
    count: Value,
    words: Value,
    extras: Value,
    pub(super) initialized_items: u64,
    pub(super) initialized_codes: u64,
    pub(super) maximum_items: u64,
    pub(super) maximum_visits: u64,
    pub(super) reads: [Site; 3],
    maximum_item_reads: u64,
    pub(super) append: Site,
    pub(super) starting_prefix: Value,
    returned: Value,
    maximum_bits_per_item: u64,
    pub(super) maximum_append_bytes: u64,
    pub(super) maximum_growth: u64,
    payload: Payload,
}

impl Proof {
    pub(super) fn parse_plan(&self) -> u32 {
        self.pass
    }

    pub(super) fn payload_iteration(&self) -> u32 {
        self.payload.iteration
    }

    pub(super) fn run_producer(&self) -> u32 {
        self.run_producer
    }

    pub(super) fn static_append(&self) -> Site {
        self.payload.static_append
    }

    pub(super) fn payload_selection(&self) -> Site {
        self.payload.header_selection
    }
}

#[derive(Serialize)]
struct Payload {
    iteration: u32,
    initialize: Site,
    header_selection: Site,
    static_append: Site,
    selected_header: Value,
    returned_prefix: Value,
    input: Value,
    block_begin: Value,
    exact_length: Site,
    maximum_pending_bits: u64,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    scan: u32,
    production: &Production,
    members: &ResourceMembers<'_>,
    pass: &parse_passes::Proof,
    precode: &scan_header::Proof,
) -> Option<Proof> {
    let init = tail.initialize();
    let &[prefix, bits, count, items, number, words, extras, rank] =
        shape.pack(tail.seed(), init)?
    else {
        return None;
    };
    if precode.header_items != id || prefix != precode.second_output || shape.u64(rank) != Some(0) {
        return None;
    }
    lengths::state_frame(shape, [prefix, bits, count])?;
    let Loop::Tail(pass_tail) = shape.plan().iterations().get(precode.pass as usize)? else {
        return None;
    };
    let values = Transport::new(shape);
    let resolver = Resolver::new(shape);
    let built_from = |value, field| {
        if !binds(&values, value, init, pass.rows.precode, field) {
            return None;
        }
        Some(resolver.resolve(pass.precode_member(shape, pass_tail, field)?))
    };
    let [alphabet, run_producer] = writer::producer_from_build(
        shape,
        &resolver,
        members.phases,
        members.header_runs,
        [
            built_from(items, 2)?,
            built_from(number, 3)?,
            built_from(words, 1)?,
        ],
    )?;
    if alphabet != precode.alphabet {
        return None;
    }
    let runs = members.header_runs.get(&run_producer)?.as_ref().ok()?;
    let maximum_items = runs.logical_width_bounds[1];
    let initialized_items = runs.initializers[1].yields;
    let initialized_codes = precode.explicit_maximum();
    let extra_bits = writer::verify_extras(shape, tail, extras, initialized_codes)?;
    if maximum_items > initialized_items || runs.initializers[0].yields != initialized_codes {
        return None;
    }
    let (append, operands) = find_append(shape, id)?;
    let reads = writer::body(shape, id, tail, append, operands)?;
    let caller = production.caller.as_ref()?;
    let carry = production.block_carry.as_ref()?;
    let input = shape.plan().inputs().get(caller.public_input)?.value();
    let payload = shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .find_map(|(next, candidate)| {
            let Loop::Tail(candidate) = candidate else {
                return None;
            };
            if candidate.parent() != tail.parent() {
                return None;
            }
            let interval =
                CollectedBlock::derive(shape, candidate, scan, caller, carry.block_end_field())?;
            payload_entry(
                shape,
                &values,
                &resolver,
                tail,
                next as u32,
                candidate,
                interval,
                input,
                precode.initial_prefix,
            )
        })?;
    let maximum_bits_per_item = precode.maximum_code_width.checked_add(extra_bits)?;
    Some(Proof {
        backedge: [tail.latch(), tail.header()],
        run_producer,
        pass: precode.pass,
        items,
        count: number,
        words,
        extras,
        initialized_items,
        initialized_codes,
        maximum_items,
        maximum_visits: maximum_items.checked_add(1)?,
        reads,
        maximum_item_reads: maximum_items.checked_mul(3)?,
        append,
        starting_prefix: prefix,
        returned: tail.result(),
        maximum_bits_per_item,
        maximum_append_bytes: maximum_bits_per_item.checked_add(7)? / 8,
        maximum_growth: maximum_bits_per_item
            .checked_mul(maximum_items)?
            .checked_add(7)?
            / 8,
        payload,
    })
}

fn find_append(shape: &Shape<'_, '_>, id: u32) -> Option<(Site, [Value; 4])> {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, body)| {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = body.action()
            else {
                return None;
            };
            let &[row, word, width] = operands.as_ref() else {
                return None;
            };
            (body.iteration() == Some(id)
                && template.primitive() == Primitive::SequenceAppendLeBytes
                && shape.facts.is_reachable(site as Site) == Ok(true))
            .then_some((site as Site, [row, word, width, *output]))
        })
}

fn payload_entry(
    shape: &Shape<'_, '_>,
    values: &Transport<'_, '_>,
    resolver: &Resolver<'_, '_>,
    items: &Tail,
    id: u32,
    tail: &Tail,
    interval: CollectedBlock<'_>,
    input: Value,
    initial_prefix: Value,
) -> Option<Payload> {
    let init = tail.initialize();
    let &[row, bits, count, borrowed, begin, length, _, _, rank, ..] =
        shape.pack(tail.seed(), init)?
    else {
        return None;
    };
    if shape.u64(rank) != Some(0) {
        return None;
    }
    let selected_header = lengths::state_frame(shape, [row, bits, count])?;
    let row_use = shape.site(row)?;
    let (header_selection, static_append) =
        super::super::branches(shape, tail.parent()).find_map(|(scope, predicate, _, _)| {
            let [_, one] = binary(shape, predicate, Op::U64Eq, scope)?;
            if shape.u64(one) != Some(1) {
                return None;
            }
            let (guard, [(static_frame, static_at), (dynamic_frame, dynamic_at)]) =
                shape.values_selected_by(selected_header, predicate, row_use)?;
            let dynamic = resolver.resolve(Place::value(dynamic_frame, dynamic_at));
            if !dynamic.fields.is_empty()
                || dynamic.value != items.result()
                || !shape.definition_precedes(items.exit(), dynamic.at)
            {
                return None;
            }
            let fixed = lengths::flush(shape, static_frame, static_at)?;
            (fixed.prefix == initial_prefix).then_some((guard, fixed.site))
        })?;
    if shape.borrowed_row(borrowed, init)? != input
        || !binds(
            values,
            begin,
            init,
            interval.outer.carrier(),
            interval.begin_lane,
        )
    {
        return None;
    }
    let exact_length = interval.length(shape, length, init)?;
    Some(Payload {
        iteration: id,
        initialize: init,
        header_selection,
        static_append,
        selected_header,
        returned_prefix: row,
        input,
        block_begin: begin,
        exact_length,
        maximum_pending_bits: 7,
    })
}
