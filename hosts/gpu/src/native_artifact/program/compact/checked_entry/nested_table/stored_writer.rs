//! Local source proof for a single stored-block activation in a clipped
//! block traversal. Whole-entry ownership and prefix-copy cost are separate.
use super::{
    Action, Branch, Loop, Op, Primitive, Scalar, Shape, Tail, Term, Value,
    huffman_tree::{binary, scalar},
    shapes::{Site, paths},
};
use serde::Serialize;
use std::collections::BTreeMap;

pub(super) const MAXIMUM_HEADER_BYTES: u64 = 6;
const BLOCK_BYTES: u64 = u16::MAX as u64;
const PATH: &str = "stored block must append a header and payload along the current row";

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) parent: u32,
    pub(super) input: Value,
    pub(super) start: Value,
    pub(super) end: Value,
    pub(super) prefix: Value,
    pub(super) initial_prefix: Value,
    pub(super) parent_prefix_lane: usize,
    parent_prefix_projection: Site,
    pub(super) parent_nonterminal_minimum_advance: u64,
    pub(super) result: Value,
    pub(super) visits: u64,
    pub(super) header_appends: [Site; 4],
    pub(super) payload: Site,
    pub(super) maximum_header_bytes: u64,
    pub(super) maximum_payload_bytes: u64,
}

impl Proof {
    pub(super) fn outstanding(&self) -> (Site, &'static str) {
        (
            self.header_appends[0],
            "checked stored block needs an initialized prefix bound for copies and publication",
        )
    }
}

pub(super) fn derive(shape: &Shape<'_, '_>) -> BTreeMap<u32, Proof> {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(site, block)| {
            let span = site as Site;
            let id = block.iteration()?;
            let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            let (operands, payload) =
                buffer_operation(shape, span, Primitive::SequenceAppendSublist)?;
            if shape.facts.is_reachable(span) != Ok(true) {
                return None;
            }
            prove(shape, id, tail, span, payload, operands.try_into().ok()?)
                .map(|proof| (id, proof))
        })
        .collect()
}

fn prove(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    span: Site,
    payload: Value,
    operands: [Value; 4],
) -> Option<Proof> {
    let parent = tail.parent()?;
    let step = write_step(shape, id, tail, span, payload, operands)?;
    let call = caller_interval(
        shape,
        parent,
        tail,
        [step.input, step.begin, step.end, step.final_flag],
        [step.initial_prefix, step.bits, step.count],
    )?;
    Some(Proof {
        header: tail.header(),
        backedge: [tail.latch(), tail.header()],
        parent,
        input: call.input,
        start: step.begin,
        end: step.end,
        prefix: step.initial_prefix,
        initial_prefix: call.initial_prefix,
        parent_prefix_lane: call.prefix_lane,
        parent_prefix_projection: call.prefix_projection,
        parent_nonterminal_minimum_advance: call.nonterminal_minimum_advance,
        result: tail.result(),
        visits: 1,
        header_appends: step.headers,
        payload: span,
        maximum_header_bytes: MAXIMUM_HEADER_BYTES,
        maximum_payload_bytes: step.chunk,
    })
}

pub(super) struct WriteStep {
    // Preserve the projections at the call. A resolved field can refer
    // to the inner value of an activation which has already ended.
    pub(super) state_seed: [Value; 3],
    pub(super) input_seed: Value,
    pub(super) initial_prefix: Value,
    pub(super) headers: [Site; 4],
    pub(super) chunk: u64,
    pub(super) result: Value,
    pub(super) exit: Site,
    pub(super) input: Value,
    pub(super) begin: Value,
    pub(super) end: Value,
    pub(super) bits: Value,
    pub(super) count: Value,
    pub(super) final_flag: Value,
}

pub(super) fn nested_step(shape: &Shape<'_, '_>, id: u32, span: Site) -> Option<WriteStep> {
    step(shape, id, span, true)
}

pub(super) fn standalone(shape: &Shape<'_, '_>, id: u32, span: Site) -> Option<WriteStep> {
    step(shape, id, span, false)
}

fn step(shape: &Shape<'_, '_>, id: u32, span: Site, nested: bool) -> Option<WriteStep> {
    let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
        return None;
    };
    if tail.parent().is_some() != nested {
        return None;
    }
    let (operands, payload) = buffer_operation(shape, span, Primitive::SequenceAppendSublist)?;
    write_step(shape, id, tail, span, payload, operands.try_into().ok()?)
}

fn write_step(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    span: Site,
    payload: Value,
    [prefix, input, start, length]: [Value; 4],
) -> Option<WriteStep> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let finish = tail.finish();
    let (remaining, chunk, _) = shape.clipped_limit(length, Some(id), span)?;
    let [end, origin] = binary(shape, remaining, Op::U64Sub, span)?;
    if chunk != BLOCK_BYTES || origin != start {
        return None;
    }

    let (inverse_at, [length_word, inverse, inverse_width]) =
        operands_for(shape, prefix, Primitive::SequenceAppendLeBytes, span)?;
    let (length_at, [maybe_pad, stored_length, length_width]) = operands_for(
        shape,
        length_word,
        Primitive::SequenceAppendLeBytes,
        inverse_at,
    )?;
    if byte_literal(shape, inverse_width) != Some(2)
        || byte_literal(shape, length_width) != Some(2)
        || stored_length != length
        || scalar(shape, inverse, Op::U64BitNot, inverse_at) != Some(&[length])
    {
        return None;
    }
    let (_, pad_condition, [padded, first_header]) =
        shape.boolean_selection(maybe_pad, length_at)?;
    let pad_at = shape.site(padded)?;
    let (pad, [before_pad, zero]) = operands_for(shape, padded, Primitive::SequenceAppend, pad_at)?;
    let (header, [prefix, header_byte]) =
        operands_for(shape, first_header, Primitive::SequenceAppend, pad_at)?;
    let [bitcount, five] = binary(shape, pad_condition, Op::U64Gt, pad)?;
    if before_pad != first_header || !shape.is_zero_u8(zero) || shape.u64(five) != Some(5) {
        return None;
    }
    let [masked] = scalar(shape, header_byte, Op::U64ToU8, header)?
        .try_into()
        .ok()?;
    let [first_bits, byte_mask] = binary(shape, masked, Op::U64BitAnd, header)?;
    let [shifted_flag, bitbuf] = binary(shape, first_bits, Op::U64BitOr, header)?;
    let [block_flag, masked_count] = binary(shape, shifted_flag, Op::U64ShlWrap, header)?;
    let [count, shift_mask] = binary(shape, masked_count, Op::U64BitAnd, header)?;
    let (_, flag_test, [final_flag, not_final]) = shape.boolean_selection(block_flag, header)?;
    let [flag_remaining, flag_limit] = binary(shape, flag_test, Op::U64Le, header)?;
    if count != bitcount
        || shape.u64(byte_mask) != Some(255)
        || shape.u64(shift_mask) != Some(255)
        || flag_remaining != remaining
        || shape.u64(flag_limit) != Some(chunk)
        || shape.u64(not_final) != Some(0)
    {
        return None;
    }

    let seed = shape.pack(tail.seed(), tail.initialize())?;
    let carrier = tail.carrier();
    let lanes = [prefix, input, start, end, bitbuf, bitcount, final_flag]
        .map(|value| shape.lane(carrier, value).map(|lane| lane as usize));
    let [
        Some(prefix_lane),
        Some(input_lane),
        Some(start_lane),
        Some(end_lane),
        Some(bitbuf_lane),
        Some(count_lane),
        Some(flag_lane),
    ] = lanes
    else {
        return None;
    };
    let next = shape.pack(tail.next(), latch)?;
    let lane = |p: usize| shape.packed_source(next[p], latch);
    if seed.len() != 7
        || next.len() != seed.len()
        || lanes.into_iter().flatten().any(|lane| lane >= seed.len())
        || lanes
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != seed.len()
        || lane(prefix_lane) != payload
        || lane(input_lane) != input
        || lane(end_lane) != end
        || lane(flag_lane) != final_flag
        || shape.u64(lane(bitbuf_lane)) != Some(0)
        || shape.u64(lane(count_lane)) != Some(0)
    {
        return None;
    }
    let cursor = lane(start_lane);
    if binary(shape, cursor, Op::U64Add, latch)? != [start, length] {
        return None;
    }
    let stop = equality(shape, id, cursor, end, finish, true)?;
    if equality(shape, id, cursor, end, latch, false)? != stop {
        return None;
    }
    let returned = shape.pack(tail.returned(), finish)?;
    let [row, saved, count] = *returned else {
        return None;
    };
    if shape.packed_source(row, finish) != payload
        || shape.u64(saved) != Some(0)
        || shape.u64(count) != Some(0)
        || !matches!(shape.action(tail.exit()), Action::Scalar(Scalar::Copy { source, output })
            if (*source, *output) == (tail.returned(), tail.result()))
    {
        return None;
    }

    // Enumerate both control outcomes, with the equality fixed to the
    // corresponding edge. Every normal exit and backedge must have one span.
    let headers = [header, pad, length_at, inverse_at];
    for (truth, destination) in [(true, finish), (false, latch)] {
        let paths = paths(
            shape,
            id,
            tail,
            BTreeMap::from([(stop.get(), truth)]),
            destination,
            PATH,
        )
        .ok()?;
        for path in paths {
            let mut writes = Vec::new();
            for site in path {
                match shape.action(site) {
                    Action::Scalar(_) => (),
                    Action::Structural {
                        path, observation, ..
                    } if matches!(
                        path.as_ref(),
                        [mech_engine::native_artifact::NativeStructuralStep::TupleItem { .. }]
                    ) && !matches!(
                        observation,
                        mech_engine::native_artifact::NativeStructuralObservation::StringEqual { .. }
                    ) =>
                    {
                        ()
                    }
                    Action::LibraryCall { template, .. }
                        if matches!(template.primitive(), Primitive::CompositePack(3 | 7)) =>
                    {
                        ()
                    }
                    Action::LibraryCall { .. } => writes.push(site),
                    _ => return None,
                }
            }
            if writes != [header, length_at, inverse_at, span]
                && writes != [header, pad, length_at, inverse_at, span]
            {
                return None;
            }
        }
    }

    let init = tail.initialize();
    let from = |lane: usize| shape.packed_source(seed[lane], init);
    Some(WriteStep {
        state_seed: [seed[prefix_lane], seed[bitbuf_lane], seed[count_lane]],
        input_seed: seed[input_lane],
        initial_prefix: from(prefix_lane),
        headers,
        chunk,
        result: tail.result(),
        exit: tail.exit(),
        input: from(input_lane),
        begin: from(start_lane),
        end: from(end_lane),
        bits: from(bitbuf_lane),
        count: from(count_lane),
        final_flag: from(flag_lane),
    })
}

struct Caller {
    input: Value,
    initial_prefix: Value,
    prefix_lane: usize,
    prefix_projection: Site,
    nonterminal_minimum_advance: u64,
}

fn caller_interval(
    shape: &Shape<'_, '_>,
    parent_id: u32,
    child: &Tail,
    [input, start, end, flag]: [Value; 4],
    [prefix, bits, count]: [Value; 3],
) -> Option<Caller> {
    let child_init = child.initialize();
    let Loop::Tail(parent) = &shape.plan().iterations()[parent_id as usize] else {
        return None;
    };
    shape.tail_geometry(parent_id, parent)?;
    let carrier = parent.carrier();
    let start_lane = shape.lane(carrier, start)? as usize;
    let prefix_lane = shape.lane(carrier, prefix)? as usize;
    let bits_lane = shape.lane(carrier, bits)? as usize;
    let count_lane = shape.lane(carrier, count)? as usize;
    let seed = shape.pack(parent.seed(), parent.initialize())?;
    if [start_lane, bits_lane, count_lane]
        .into_iter()
        .any(|lane| seed.get(lane).and_then(|&value| shape.u64(value)) != Some(0))
    {
        return None;
    }
    let input_loan = shape.borrowed_row(input, child_init)?;
    let (_, [borrowed, _]) = operands_for(
        shape,
        *seed.get(prefix_lane)?,
        Primitive::SequenceReserve,
        parent.initialize(),
    )?;
    let initial_prefix = shape.borrowed_row(borrowed, parent.initialize())?;
    let (_, flag_test, [one, zero]) = shape.boolean_selection(flag, child_init)?;
    let [last, length] = binary(shape, flag_test, Op::U64Eq, child_init)?;
    if last != end || shape.u64(one) != Some(1) || shape.u64(zero) != Some(0) {
        return None;
    }
    let length_lane = shape.lane(carrier, length)?;
    if !shape.invariant_lane(parent, length_lane) {
        return None;
    }
    let seed_length = *seed.get(length_lane as usize)?;
    let (_, [source]) = operands_for(
        shape,
        seed_length,
        Primitive::SequenceLength,
        parent.initialize(),
    )?;
    if shape.borrowed_row(source, parent.initialize())? != input_loan {
        return None;
    }
    let continuation = *shape.pack(parent.next(), parent.latch())?.get(start_lane)?;
    if shape.packed_source(continuation, parent.latch()) != end
        || !control_edge(shape, parent_id, flag_test, parent.latch(), false)
        || !control_edge(shape, parent_id, flag_test, parent.finish(), true)
    {
        return None;
    }

    // The first arm samples the public input in nested loops before selecting
    // a midpoint. Identify the guarding comparison across those loops.
    let (split_site, limit, choice, split_use, threshold) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(parent_id) {
                return None;
            }
            let (test, _, _) = shape.branch(site)?;
            let [block_bytes, floor] = binary(shape, test, Op::U64Ge, site)?;
            let [limit, from] = binary(shape, block_bytes, Op::U64Sub, site)?;
            let threshold = shape.u64(floor)?;
            if from != start || threshold < 2 {
                return None;
            }
            let (guard, [(choice, use_site), (unchanged, _)]) =
                shape.values_selected_by(end, test, child_init)?;
            (limit == unchanged && guard == site)
                .then_some((site, limit, choice, use_site, threshold))
        })?;
    let (_, mid_test, [midpoint, natural]) = shape.boolean_selection(choice, split_use)?;
    let (_, [(_, midpoint_use), _]) = shape.values_selected_by(choice, mid_test, split_use)?;
    let midpoint_at = shape.site(midpoint)?;
    let [lo, amount] = binary(shape, midpoint, Op::U64Add, midpoint_use)?;
    let [distance, divisor] = binary(shape, amount, Op::U64Div, midpoint_at)?;
    if lo != start
        || natural != limit
        || shape.u64(divisor) != Some(2)
        || binary(shape, distance, Op::U64Sub, midpoint_at)? != [limit, start]
    {
        return None;
    }
    let limit_at = shape.site(limit)?;
    let [from, clipped] = binary(shape, limit, Op::U64Add, split_site)?;
    let (remaining, chunk, _) = shape.clipped_limit(clipped, Some(parent_id), limit_at)?;
    if from != start
        || binary(shape, remaining, Op::U64Sub, limit_at)? != [length, start]
        || chunk != BLOCK_BYTES
    {
        return None;
    }
    let carried = suffix(
        shape,
        parent_id,
        child.exit(),
        parent.latch(),
        flag_test,
        false,
    )?;
    let returned = suffix(
        shape,
        parent_id,
        child.exit(),
        parent.finish(),
        flag_test,
        true,
    )?;
    if shape.resolve(&returned, parent.returned()) != child.result() {
        return None;
    }
    let next = shape.path_pack(&carried, parent.next())?;
    let mut projections = [0; 3];
    for (ordinal, lane) in [prefix_lane, bits_lane, count_lane].into_iter().enumerate() {
        let field = shape.resolve(&carried, *next.get(lane)?);
        let (record, actual) = shape.frame_projection(field)?;
        let at = shape.site(field)?;
        if actual != ordinal
            || !carried.contains(&at)
            || shape.resolve(&carried, record) != child.result()
        {
            return None;
        }
        projections[ordinal] = at;
    }
    // A nonterminal unsplit visit must have clipped to the cap. A split
    // visit has at least half the threshold's bytes, rounded down.
    Some(Caller {
        input: input_loan,
        initial_prefix,
        prefix_lane,
        prefix_projection: projections[0],
        nonterminal_minimum_advance: chunk.min(threshold / 2),
    })
}

// Follow each stored-arm result through the caller's final/continue branch.
// Starting at the actual child exit makes the other writer arms irrelevant
// even when their record copies join the same caller result.
fn suffix(
    shape: &Shape<'_, '_>,
    scope: u32,
    from: Site,
    end: Site,
    predicate: Value,
    final_block: bool,
) -> Option<Vec<Site>> {
    let Term::Scalar(Branch::Jump(mut site)) = shape.term(from) else {
        return None;
    };
    let mut path = Vec::new();
    while site != end {
        if shape.scope(site) != Some(scope) || path.contains(&site) {
            return None;
        }
        match shape.action(site) {
            Action::Scalar(Scalar::None | Scalar::Copy { .. }) => (),
            Action::LibraryCall { template, .. }
                if matches!(
                    template.primitive(),
                    Primitive::CompositePack(_) | Primitive::RecordFieldAccess
                ) =>
            {
                ()
            }
            _ => return None,
        }
        path.push(site);
        site = if let Term::Scalar(Branch::Jump(next)) = shape.term(site) {
            next
        } else {
            let (test, no, yes) = shape.branch(site)?;
            if test != predicate {
                return None;
            }
            if final_block { yes } else { no }
        };
    }
    Some(path)
}

pub(super) fn byte_literal(shape: &Shape<'_, '_>, value: Value) -> Option<u8> {
    shape.plan().constants().iter().find_map(|c| {
        if c.value() != value {
            return None;
        }
        let mech_core::ValueData::U8(byte) = c.constant().data() else {
            return None;
        };
        Some(*byte)
    })
}

fn buffer_operation<'p>(
    shape: &Shape<'_, 'p>,
    site: Site,
    operation: Primitive,
) -> Option<(&'p [Value], Value)> {
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    (template.primitive() == operation).then_some((operands.as_ref(), *output))
}

pub(super) fn operands_for<const N: usize>(
    shape: &Shape<'_, '_>,
    value: Value,
    operation: Primitive,
    at: Site,
) -> Option<(Site, [Value; N])> {
    let site = shape.site(value)?;
    let (ops, dest) = buffer_operation(shape, site, operation)?;
    (dest == value && shape.definition_precedes(site, at)).then_some((site, ops.try_into().ok()?))
}

fn equality(
    shape: &Shape<'_, '_>,
    id: u32,
    a: Value,
    b: Value,
    target: Site,
    truth: bool,
) -> Option<Value> {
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
            (binary(shape, test, Op::U64Eq, site) == Some([a, b])
                && shape.branch_edge_precedes(site, truth, target))
            .then_some(test)
        })
}

fn control_edge(
    shape: &Shape<'_, '_>,
    id: u32,
    predicate: Value,
    target: Site,
    truth: bool,
) -> bool {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .any(|(site, block)| {
            let site = site as Site;
            block.iteration() == Some(id)
                && shape
                    .branch(site)
                    .is_some_and(|(test, _, _)| test == predicate)
                && shape.branch_edge_precedes(site, truth, target)
        })
}
