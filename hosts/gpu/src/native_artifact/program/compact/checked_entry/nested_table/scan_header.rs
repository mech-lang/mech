//! Link dynamic precode length emission to the current packed plan.

use super::super::super::super::header_runs::{
    precode::writer::{self as lengths, Flush},
    tuple_projection,
    writer::visit_source,
};
use super::{
    CollectedBlock, Loop, Place, Production, Resolver, ResourceMembers, Shape, Site,
    SourceValue as Value, Tail, binds, parse_passes, scan_stored_block::prefix_origin,
    scan_values::Transport,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(super) struct Proof {
    backedge: [Site; 2],
    pub(super) pass: u32,
    pub(super) alphabet: u32,
    trim: u32,
    codewords: Value,
    permutation: Value,
    explicit_count: Value,
    explicit_bounds: [u64; 2],
    pub(super) maximum_code_width: u64,
    maximum_active_visits: u64,
    pub(super) maximum_visits: u64,
    pub(super) width_reads: [Site; 2],
    maximum_row_reads: u64,
    pub(super) initial_prefix: Value,
    output_lane: u32,
    pub(super) first_append: Site,
    pub(super) second_append: Site,
    pub(super) second_output: Value,
    maximum_added_bits: u64,
    pub(super) maximum_second_flush_bytes: u64,
    pub(super) header_items: u32,
}

impl Proof {
    pub(super) fn explicit_maximum(&self) -> u64 {
        self.explicit_bounds[1]
    }
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    scan: u32,
    production: &Production,
    passes: &BTreeMap<u32, parse_passes::Proof>,
    members: &ResourceMembers<'_>,
) -> Option<Proof> {
    let init = tail.initialize();
    let &[codewords, permutation, explicit_count, rank, bits, count] =
        shape.pack(tail.seed(), init)?
    else {
        return None;
    };
    if shape.u64(rank) != Some(1) || members.precode.is_empty() {
        return None;
    }
    let carry = production.block_carry.as_ref()?;
    let caller = production.caller.as_ref()?;
    let interval = CollectedBlock::derive(shape, tail, scan, caller, carry.block_end_field())?;
    let resolver = Resolver::new(shape);
    let source = resolver.resolve(Place::value(codewords, init));
    let &(pass_id, pass_tail) = resolver.tails.get(&source.value.get())?;
    let pass = passes.get(&pass_id)?;
    if pass_tail.parent() != tail.parent()
        || !shape.definition_precedes(pass_tail.exit(), source.at)
    {
        return None;
    }
    let values = Transport::new(shape);
    let alphabet = pass.rows.code_scope;
    let Loop::Tail(builder) = shape.plan().iterations().get(alphabet as usize)? else {
        return None;
    };
    let phase = members.phases.get(&alphabet)?.as_ref().ok()?;
    if phase.body_visits != 3 || builder.parent() != Some(pass_id) {
        return None;
    }
    let builder_member = |value: Value, field: usize, at: Site| {
        if !binds(&values, value, at, pass.rows.precode, field) {
            return None;
        }
        let fresh = resolver.resolve(pass.precode_member(shape, pass_tail, field)?);
        if fresh.value != builder.result() || !shape.definition_precedes(builder.exit(), fresh.at) {
            return None;
        }
        visit_source(
            shape,
            &resolver,
            phase,
            2,
            fresh.copy_from(builder.returned(), builder.finish()),
        )
    };
    let code = builder_member(codewords, 1, init)?;
    let explicit = builder_member(explicit_count, 6, init)?;
    let &(trim, trim_tail) = resolver.tails.get(&explicit.value.get())?;
    let trim_proof = members.precode.get(&trim)?;
    let (order, explicit_bounds, maximum_code_width) = trim_proof.writer_domain();
    let trim_init = trim_tail.initialize();
    let trimmed = *shape.pack(trim_tail.seed(), trim_init)?.first()?;
    if code.value != shape.packed_source(trimmed, trim_init)
        || !code.fields.is_empty()
        || !explicit.fields.is_empty()
        || trim_tail.parent() != Some(alphabet)
        || !phase.reaches(2, trim_tail.exit())
        || !shape.definition_precedes(trim_tail.exit(), explicit.at)
        || shape.row_origin(permutation, init, |row, _| row == order) != Some(order)
        || explicit_bounds[0] == 0
        || explicit_bounds[0] > explicit_bounds[1]
        || maximum_code_width > 7
    {
        return None;
    }
    let width_reads = lengths::prove_body(shape, id, tail)?;
    let maximum_visits = explicit_bounds[1];
    let maximum_active_visits = maximum_visits.checked_sub(1)?;
    let maximum_added_bits = maximum_active_visits.checked_mul(3)?;
    let (frame, 1) = shape.frame_projection(bits)? else {
        return None;
    };
    if shape.frame_projection(count) != Some((frame, 2)) {
        return None;
    }
    let first = lengths::flush(shape, frame, init)?;
    let input = shape.plan().inputs().get(caller.public_input)?.value();
    let (output_lane, _) = prefix_origin(shape, interval.outer, first.prefix, input)?;
    if shape.scope(first.site) != tail.parent() {
        return None;
    }
    let (header_items, second, second_output) = following_output(shape, &values, tail, frame)?;
    Some(Proof {
        backedge: [tail.latch(), tail.header()],
        pass: pass_id,
        alphabet,
        trim,
        codewords,
        permutation: order,
        explicit_count,
        explicit_bounds,
        maximum_code_width,
        maximum_active_visits,
        maximum_visits,
        width_reads,
        maximum_row_reads: 2 * maximum_active_visits,
        initial_prefix: first.prefix,
        output_lane,
        first_append: first.site,
        second_append: second.site,
        second_output,
        maximum_added_bits,
        maximum_second_flush_bytes: (7 + maximum_added_bits) / 8,
        header_items,
    })
}

fn following_output(
    shape: &Shape<'_, '_>,
    values: &Transport<'_, '_>,
    lengths_tail: &Tail,
    first_frame: Value,
) -> Option<(u32, Flush, Value)> {
    shape
        .plan()
        .iterations()
        .iter()
        .enumerate()
        .find_map(|(id, cycle)| {
            let Loop::Tail(consumer) = cycle else {
                return None;
            };
            if lengths_tail.parent() != consumer.parent()
                || !shape.definition_precedes(lengths_tail.exit(), consumer.initialize())
            {
                return None;
            }
            let at = consumer.initialize();
            let &[prefix, bits, count, ..] = shape.pack(consumer.seed(), at)? else {
                return None;
            };
            let second_frame = lengths::state_frame(shape, [prefix, bits, count])?;
            let second = lengths::flush(shape, second_frame, at)?;
            if !binds(values, second.prefix, second.site, first_frame, 0)
                || shape.scope(second.site) != lengths_tail.parent()
            {
                return None;
            }
            let (buffer_frame, 0, buffer_read) = tuple_projection(shape, second.word)? else {
                return None;
            };
            let (count_frame, 1, count_read) = tuple_projection(shape, second.count)? else {
                return None;
            };
            if buffer_frame != lengths_tail.result()
                || count_frame != buffer_frame
                || !shape.definition_precedes(lengths_tail.exit(), buffer_read)
                || !shape.definition_precedes(lengths_tail.exit(), count_read)
            {
                return None;
            }
            Some((id as u32, second, prefix))
        })
}
