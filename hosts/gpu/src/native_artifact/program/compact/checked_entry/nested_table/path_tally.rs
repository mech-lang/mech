//! Count current packed tokens without advancing beyond their collected block.
use super::{
    Action, Kind, Loop, Op, Primitive, ResourceMembers, Shape, Site, SourceValue as Value, Tail,
    binary, parse_model, parse_passes, parse_path, path_lengths,
    path_matches::{self, EnumCycle},
};
use mech_core::ValueData;
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    backedge: [Site; 2],
    position_lane: u32,
    guard: Site,
    advance: Site,
    pub(super) node_read: Site,
    terminal_write: Site,
    items: Items,
}

#[derive(Serialize)]
struct Items {
    length_mask: u64,
    model: parse_model::Proof,
    sentinel: u64,
    maximum_literal_path_cost: u64,
    maximum_candidate_cost: u64,
    literal_item: Site,
    match_item: Site,
    last_node: Site,
    match_node: Site,
    append: Site,
}

impl Proof {
    pub(super) fn length_mask(&self) -> u64 {
        self.items.length_mask
    }
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    id: u32,
    tally: &Tail,
    pass: &parse_passes::Proof,
    path: &parse_path::Proof,
    lengths: &path_lengths::Proof,
    members: &ResourceMembers<'_>,
) -> Option<Proof> {
    if pass.rows.count_scope != id {
        return None;
    }
    let Loop::Tail(path_loop) = shape.plan().iterations().get(pass.path_scope() as usize)? else {
        return None;
    };
    let items = items(shape, path_loop, pass, path, lengths, members)?;
    shape.tail_geometry(id, tally)?;
    let init = tally.initialize();
    let latch = tally.latch();
    let Loop::Tail(parent) = shape.plan().iterations().get(tally.parent()? as usize)? else {
        return None;
    };
    let &[_, top, start, end, _, _, _] = shape.pack(tally.seed(), init)? else {
        return None;
    };
    let [end_minus_one, prefix] = binary(shape, top, Op::U64WrappingAdd, init)?;
    let [same_end, one] = binary(shape, end_minus_one, Op::U64WrappingSub, init)?;
    if shape.u64(start) != Some(0)
        || shape.u64(one) != Some(1)
        || shape.u64(prefix) != Some(path.nodes.prefix_elements)
        || same_end != end
        || shape.lane(parent.carrier(), end) != Some(pass.length_lane)
        || ![0, 1, 3, 5, 6]
            .into_iter()
            .all(|lane| shape.invariant_lane(tally, lane))
    {
        return None;
    }
    let &[_, _, next, _, _, _, _] = shape.pack(tally.next(), latch)? else {
        return None;
    };
    let (state, 1) = shape.frame_projection(next)? else {
        return None;
    };
    let carrier = tally.carrier();
    let (guard, more, position, terminal) =
        super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
            let [position, terminal] = binary(shape, test, Op::U64Ne, site)?;
            (shape.lane(carrier, position) == Some(2)
                && shape.lane(carrier, terminal) == Some(3)
                && shape
                    .values_selected_by(state, test, shape.site(next)?)
                    .is_some())
            .then_some((site, test, position, terminal))
        })?;
    let (_, [(active, at), (idle, idle_at)]) =
        shape.values_selected_by(state, more, shape.site(next)?)?;
    let &[_, advanced] = shape.pack(active, at)? else {
        return None;
    };
    let &[_, unchanged] = shape.pack(idle, idle_at)? else {
        return None;
    };
    let (advance, &[current, length]) = shape.primitive(advanced, Op::U64WrappingAdd)? else {
        return None;
    };
    let [upper_bits, mask] = binary(shape, length, Op::U64BitAnd, advance)?;
    let packed = parse_model::widen(shape, upper_bits, advance)?;
    let [word, shift] = binary(
        shape,
        parse_model::narrow(shape, packed, advance)?,
        Op::U64ShrWrap,
        advance,
    )?;
    let (row, index, node_read) = shape.guarded_integer(word, shape.site(packed)?, Kind::U64)?;
    let [top, same_position] = binary(shape, index, Op::U64WrappingSub, shape.site(length)?)?;
    if unchanged != position
        || current != position
        || same_position != position
        || shape.u64(mask) != Some(items.length_mask)
        || shape.u64(shift) != Some(32)
        || shape.lane(carrier, row) != Some(0)
        || shape.lane(carrier, top) != Some(1)
        || !shape.true_edge_precedes(guard, node_read)
        || !shape.definition_precedes(advance, at)
        || !super::super::branches(shape, Some(id)).any(|(site, test, _, _)| {
            binary(shape, test, Op::U64Ne, site) == Some([position, terminal])
                && shape.true_edge_precedes(site, latch)
        })
        || !super::super::branches(shape, Some(id)).any(|(site, test, _, _)| {
            binary(shape, test, Op::U64Ne, site) == Some([position, terminal])
                && shape.branch_edge_precedes(site, false, tally.finish())
        })
    {
        return None;
    }
    // The parser's tally branch excludes both arms that keep an old path.
    // Each active read is therefore at the token for this byte of the just
    // solved block. Its decoded length is positive and fits the remainder.
    // The zero-seeded tally ends exactly at the same collected endpoint.
    Some(Proof {
        backedge: [latch, tally.header()],
        position_lane: 2,
        guard,
        advance,
        node_read,
        terminal_write: pass.rows.count_terminal_write,
        items,
    })
}

fn items(
    shape: &Shape<'_, '_>,
    walk: &Tail,
    pass: &parse_passes::Proof,
    path: &parse_path::Proof,
    lengths: &path_lengths::Proof,
    members: &ResourceMembers<'_>,
) -> Option<Items> {
    let model = parse_model::derive(shape, pass, walk, members)?;
    let sentinel = prefix_sentinel(shape, path)?;
    let maximum_literal_path_cost = path.block_cap.checked_mul(model.maximum_price)?;
    let maximum_candidate_cost = sentinel.checked_add(model.maximum_price.checked_mul(2)?)?;
    if maximum_literal_path_cost >= sentinel || maximum_candidate_cost > u64::from(u32::MAX) {
        return None;
    }
    let child = |id: u32| {
        let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
            return None;
        };
        Some(tail)
    };
    let matches = child(path.cache.match_scope)?;
    let init = matches.initialize();
    let state = EnumCycle::derive(shape, path.cache.match_scope, matches)?;
    let &[_, _, best, literal_item] = state.seed else {
        return None;
    };
    let [price, previous] = cost_sum(shape, best, init)?;
    let (model_row, _, _) = shape.guarded_u32(price, shape.site(best)?)?;
    let (row, last, last_node) = node_cost(shape, previous, shape.site(best)?)?;
    let [extent, one] = binary(shape, last, Op::U64WrappingSub, shape.site(previous)?)?;
    let (_, [same_row]) =
        parse_passes::call(shape, extent, Primitive::SequenceLength, shape.site(last)?)?;
    if row != path.nodes.current
        || same_row != row
        || shape.u64(one) != Some(1)
        || shape.lane(walk.carrier(), model_row) != Some(4)
    {
        return None;
    }
    let [literal_bits, literal_length] = binary(
        shape,
        parse_model::narrow(shape, literal_item, init)?,
        Op::U64BitOr,
        init,
    )?;
    let [_, literal_shift] = binary(shape, literal_bits, Op::U64ShlWrap, init)?;
    if shape.u64(literal_length) != Some(1) {
        return None;
    }

    let &path_lengths::Candidate {
        cost,
        item: candidate_item,
        cost_at,
        item_at,
    } = &lengths.candidate;
    let [partial, tail_cost] = cost_sum(shape, cost, cost_at)?;
    let [offset_price, length_price] = cost_sum(shape, partial, shape.site(cost)?)?;
    let (_, _, match_node) = node_cost(shape, tail_cost, shape.site(cost)?)?;
    let (length_model, _, _) = shape.guarded_u32(length_price, shape.site(partial)?)?;
    let length_walk = child(shape.scope(cost_at)?)?;
    let (offset_model, _, _) = shape.guarded_u32(offset_price, length_walk.initialize())?;
    if length_walk.parent() != Some(path.cache.match_scope)
        || match_node != lengths.window.read
        || length_model != model_row
        || offset_model != model_row
    {
        return None;
    }
    let [length_bits, offset] = binary(
        shape,
        parse_model::narrow(shape, candidate_item, item_at)?,
        Op::U64BitOr,
        item_at,
    )?;
    let [_, shift] = binary(shape, offset, Op::U64ShlWrap, item_at)?;
    // The packed item is narrowed to a word. The low field must survive
    // the conversion and admit every candidate as well as the unit step.
    let bits = shape.u64(shift)?;
    if shape.site(length_bits) != Some(lengths.window.match_length)
        || shape.u64(literal_shift)? != bits || !(1..u64::from(u32::BITS)).contains(&bits)
    {
        return None;
    }
    let length_mask = (1u64 << bits) - 1;
    if lengths.window.maximum_match_length > length_mask {
        return None;
    }

    let append = path.nodes.append;
    let Action::LibraryCall { operands, .. } = shape.action(append) else {
        return None;
    };
    let &[_, node] = operands.as_ref() else {
        return None;
    };
    let [low, high] = binary(shape, node, Op::U64BitOr, append)?;
    let [item, high_shift] = binary(shape, high, Op::U64ShlWrap, append)?;
    let (best, item) = (
        parse_model::widen(shape, low, append)?,
        parse_model::widen(shape, item, append)?,
    );
    let aggregates = shape.facts.scalar_aggregates();
    path_matches::child_field(shape, aggregates, matches, (best, 0), append)?;
    path_matches::child_field(shape, aggregates, matches, (item, 1), append)?;
    if shape.u64(high_shift) != Some(32) {
        return None;
    }

    // At each backward step the last node is the already solved suffix or
    // the terminal zero. The literal establishes a valid bound below the
    // sentinel. A longer-than-remaining match ends in a sentinel slot.
    // Unsigned candidate additions fit without wrapping, and strict
    // improvement can never select such a match. Every new node therefore
    // retains a positive width that fits from its own position to the end.
    Some(Items {
        length_mask,
        model,
        sentinel,
        maximum_literal_path_cost,
        maximum_candidate_cost,
        literal_item: shape.site(literal_item)?,
        match_item: shape.site(candidate_item)?,
        last_node,
        match_node,
        append,
    })
}

fn cost_sum(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<[Value; 2]> {
    let sum = parse_model::narrow(shape, value, at)?;
    let [a, b] = binary(shape, sum, Op::U64WrappingAdd, at)?;
    let add = shape.site(sum)?;
    Some([
        parse_model::widen(shape, a, add)?,
        parse_model::widen(shape, b, add)?,
    ])
}

fn node_cost(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, Value, Site)> {
    let raw = parse_model::narrow(shape, value, at)?;
    shape.guarded_integer(raw, shape.site(value)?, Kind::U64)
}

fn prefix_sentinel(shape: &Shape<'_, '_>, path: &parse_path::Proof) -> Option<u64> {
    let Action::LibraryCall { operands, .. } = shape.action(path.nodes.prefix) else {
        return None;
    };
    let payload = *operands.get(1)?;
    let constant = shape
        .plan()
        .constants()
        .iter()
        .find(|entry| entry.value() == payload)?;
    let ValueData::Matrix(matrix) = constant.constant().data() else {
        return None;
    };
    let elements = matrix.elements();
    let terminal = elements.len().checked_sub(1)?;
    let sentinel = 1_u64 << 31;
    (elements.len() as u64 == path.nodes.prefix_elements
        && matches!(elements.value_at(terminal), Some(ValueData::U64(0)))
        && (0..terminal).all(
            |index| matches!(elements.value_at(index), Some(ValueData::U64(n)) if n == sentinel),
        ))
    .then_some(sentinel)
}
