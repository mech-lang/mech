//! Close the empty-token exit and compose the literal caller's output extent.
use super::{
    Action, Loop, Op, Primitive, Scalar, Tail, Value, header_runs,
    huffman_tree::{binary, scalar},
    literal_quad,
    shapes::{Shape, Site},
    stored_writer::{self, operands_for},
};
use header_runs::precode::writer::{self as header_lengths, flush, state_frame};
use mech_engine::native_artifact::{NativeStructuralObservation, NativeStructuralStep};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(super) struct Terminal {
    pub(super) header: Site,
    pub(super) literal_quad: u32,
    pub(super) end_symbol: Site,
    pub(super) end_selector: u64,
    pub(super) end_symbol_append: Site,
    pub(super) final_flush: Site,
    prefix_after_literals: Value,
    final_prefix: Value,
    pub(super) returned: Value,
    maximum_visits: u64,
    pub(super) maximum_byte_growth: u64,
}

#[derive(Serialize)]
pub(super) struct Prefix {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) initial_prefix_port: usize,
    pub(super) input_port: usize,
    pub(super) stored_writer: u32,
    pub(super) token_terminal: u32,
    pub(super) inactive_coded_branch: Option<Site>,
    pub(super) fixed_header_append: Option<Site>,
    pub(super) dynamic_header_writer: Option<u32>,
    compressed_state: Value,
    #[serde(skip)]
    pub(super) block_result: Value,
    pub(super) carried_prefix: Value,
    pub(super) returned: Value,
    stored_maximum_overhead: u64,
    pub(super) fixed_maximum_header_growth: u64,
    pub(super) dynamic_maximum_header_growth: Option<u64>,
    pub(super) maximum_growth_per_input_byte: u64,
    pub(super) maximum_growth_per_block: u64,
    pub(super) minimum_nonterminal_advance: u64,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    quads: &BTreeMap<u32, literal_quad::Proof>,
    stored: &BTreeMap<u32, stored_writer::Proof>,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
) -> (BTreeMap<u32, Terminal>, BTreeMap<u32, Prefix>) {
    let mut terminals = BTreeMap::new();
    let mut prefixes = BTreeMap::new();
    for (&quad_id, quad) in quads {
        let Some(token) = tail(shape, quad.parent) else {
            continue;
        };
        let Some(terminal) = terminal(shape, quad_id, quad, token) else {
            continue;
        };
        let span = shape
            .pack(token.seed(), token.initialize())
            .and_then(|args| {
                stored.iter().find(|(_, store)| {
                    store.parent == quad.outer
                        && args.get(4) == Some(&store.start)
                        && args.get(5) == Some(&store.end)
                })
            });
        if let Some((&id, store)) = span
            && let Some(prefix) = prefix(shape, quad, token, id, store, &terminal, lengths)
        {
            prefixes.insert(quad.outer, prefix);
        }
        terminals.insert(quad.parent, terminal);
    }
    (terminals, prefixes)
}

fn tail<'p>(shape: &Shape<'_, 'p>, id: u32) -> Option<&'p Tail> {
    let Loop::Tail(tail) = shape.plan().iterations().get(id as usize)? else {
        return None;
    };
    Some(tail)
}

fn terminal(
    shape: &Shape<'_, '_>,
    quad_id: u32,
    quad: &literal_quad::Proof,
    token: &Tail,
) -> Option<Terminal> {
    let id = quad.parent;
    let guard = quad.terminal_guard;
    let finish = token.finish();
    let final_flush = flush(shape, token.returned(), finish)?;
    if shape.scope(final_flush.site) != Some(id)
        || !on_edge(shape, id, guard, false, final_flush.site)
        || !matches!(shape.action(token.exit()), Action::Scalar(Scalar::Copy { source, output }) if (*source, *output) == (token.returned(), token.result()))
    {
        return None;
    }
    let accumulated = state_frame(
        shape,
        [final_flush.prefix, final_flush.word, final_flush.count],
    )?;
    let (frame, use_site) = match &quad.split {
        Some(split) if split.result == accumulated => (split.run_frame, split.run_use),
        Some(_) => return None,
        None => (accumulated, shape.site(final_flush.prefix)?),
    };
    let writing = literal_quad::accumulation(shape, id, quad.next_prefix_append, frame, use_site)?;
    state_frame(shape, [writing.prefix, writing.bits, writing.count])?;
    let (word, end_selector) = end_symbol(shape, token, writing.code, writing.width, id, guard)?;
    if end_selector > quad.codebook_minimum_elements {
        return None;
    }
    if !terminal_effects(
        shape,
        id,
        guard,
        quad_id,
        word,
        [quad.next_prefix_append, final_flush.site],
        quad.split.as_ref(),
    ) {
        return None;
    }
    let &[final_prefix, _, _] = shape.pack(token.returned(), finish)? else {
        return None;
    };
    Some(Terminal {
        header: token.header(),
        literal_quad: quad_id,
        end_symbol: word,
        end_selector,
        end_symbol_append: quad.next_prefix_append,
        final_flush: final_flush.site,
        prefix_after_literals: writing.prefix,
        final_prefix,
        returned: token.result(),
        maximum_visits: 1,
        maximum_byte_growth: 16,
    })
}

pub(super) fn end_symbol(
    shape: &Shape<'_, '_>,
    token: &Tail,
    code: Value,
    width: Value,
    id: u32,
    guard: Value,
) -> Option<(Site, u64)> {
    let (pair, 0, used) = header_runs::tuple_projection(shape, code)? else {
        return None;
    };
    let (from, 1, _) = header_runs::tuple_projection(shape, width)? else {
        return None;
    };
    if pair != from {
        return None;
    }
    let (_, [_, (symbol, at)]) = shape.values_selected_by(pair, guard, used)?;
    let &[code, width] = shape.pack(symbol, at)? else {
        return None;
    };
    let [word, mask] = binary(shape, code, Op::U64BitAnd, at)?;
    let [wide, shift] = binary(shape, width, Op::U64ShrWrap, at)?;
    if word != wide || shape.u64(mask) != Some(65535) || shape.u64(shift) != Some(16) {
        return None;
    }
    let &[packed] = scalar(shape, word, Op::U32ToU64, at)? else {
        return None;
    };
    let (read, [words, selector]) = operands_for(shape, packed, Primitive::MatrixScalarAccess, at)?;
    let [symbol, one] = binary(shape, selector, Op::U64WrappingAdd, read)?;
    (shape.lane(token.carrier(), words) == Some(8)
        && shape.u64(symbol)? > u64::from(u8::MAX)
        && shape.u64(one) == Some(1)
        && on_edge(shape, id, guard, false, read))
    .then_some((read, shape.u64(symbol)?.checked_add(1)?))
}

fn terminal_effects(
    shape: &Shape<'_, '_>,
    id: u32,
    guard: Value,
    quad: u32,
    word: Site,
    appends: [Site; 2],
    split: Option<&literal_quad::split::Split>,
) -> bool {
    shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .all(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(id)
                || shape.facts.is_reachable(site) != Ok(true)
                || on_edge(shape, id, guard, true, site)
            {
                return true;
            }
            match block.action() {
                Action::Scalar(_) => true,
                Action::Initialize { iteration } => *iteration == quad,
                Action::Latch { iteration } => *iteration == id,
                Action::Structural {
                    path, observation, ..
                } => {
                    matches!(path.as_ref(), [NativeStructuralStep::TupleItem { .. }])
                        && matches!(
                            observation,
                            NativeStructuralObservation::CanonicalValue
                                | NativeStructuralObservation::U64
                        )
                }
                Action::LibraryCall {
                    template, output, ..
                } => match template.primitive() {
                    Primitive::CompositePack(2 | 3 | 11) | Primitive::RecordFieldAccess => true,
                    Primitive::CompositePack(7) => {
                        tail(shape, quad).is_some_and(|child| child.seed() == *output)
                    }
                    Primitive::MatrixScalarAccess => site == word || split.is_some_and(|arms| {
                        [arms.input_read, arms.code_read].contains(&site)
                    }),
                    Primitive::SequenceAppendLeBytes => appends.contains(&site) || split.is_some_and(|arms| {
                        [arms.single_append, arms.empty_append].contains(&site)
                    }),
                    _ => false,
                },
                _ => false,
            }
        })
}

fn on_edge(shape: &Shape<'_, '_>, id: u32, guard: Value, selected: bool, at: Site) -> bool {
    header_runs::branches(shape, id)
        .any(|(site, test)| test == guard && shape.branch_edge_precedes(site, selected, at))
}

fn prefix(
    shape: &Shape<'_, '_>,
    quad: &literal_quad::Proof,
    token: &Tail,
    stored_id: u32,
    store: &stored_writer::Proof,
    terminal: &Terminal,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
) -> Option<Prefix> {
    let id = quad.outer;
    let outer = tail(shape, id)?;
    let init = token.initialize();
    let seeds = shape.pack(token.seed(), init)?;
    let &[row, bits, count, ..] = seeds else {
        return None;
    };
    let [fixed, dynamic] = headers(shape, Some(id), [row, bits, count], store.prefix, init, lengths)?;
    let carried = *shape
        .pack(outer.next(), outer.latch())?
        .get(store.parent_prefix_lane)?;
    let (state, 0) = shape.frame_projection(carried)? else {
        return None;
    };
    let projection = shape.site(carried)?;
    if shape.packed_source(outer.returned(), outer.finish()) != state
        || !matches!(shape.action(outer.exit()), Action::Scalar(Scalar::Copy { source, output }) if (*source, *output) == (outer.returned(), outer.result()))
    {
        return None;
    }
    let stored_tail = tail(shape, stored_id)?;
    let (compressed, use_site) = header_runs::branches(shape, id).find_map(|(_, test)| {
        let (_, [(stored, at), compressed]) = shape.values_selected_by(state, test, projection)?;
        (stored == store.result && shape.definition_precedes(stored_tail.exit(), at))
            .then_some(compressed)
    })?;
    let coded = if compressed == token.result() && shape.definition_precedes(token.exit(), use_site)
    {
        None
    } else {
        let count = *seeds.get(10)?;
        Some(header_runs::branches(shape, id).find_map(|(site, test)| {
            let [size, cutoff] = binary(shape, test, Op::U64Ge, site)?;
            if size != count || shape.u64(cutoff)? == 0 {
                return None;
            }
            let (_, [_, (empty, used)]) =
                shape.values_selected_by(compressed, test, use_site)?;
            (empty == token.result() && shape.definition_precedes(token.exit(), used))
                .then_some(site)
        })?)
    };
    let port = |value| {
        shape
            .plan()
            .inputs()
            .iter()
            .position(|port| port.value() == value)
    };
    let fixed_growth = fixed.map_or(0, |(_, bytes)| bytes);
    let dynamic_growth = dynamic.map(|(_, bytes)| bytes);
    if quad.maximum_bytes_per_visit % quad.stride != 0 {
        return None;
    }
    let per_byte = quad.maximum_bytes_per_visit / quad.stride;
    let rounding = per_byte * (quad.stride - 1);
    let compressed_growth =
        dynamic_growth.unwrap_or(0).max(fixed_growth) + terminal.maximum_byte_growth + rounding;
    Some(Prefix {
        header: outer.header(),
        backedge: [outer.latch(), outer.header()],
        initial_prefix_port: port(store.initial_prefix)?,
        input_port: port(store.input)?,
        stored_writer: stored_id,
        token_terminal: quad.parent,
        inactive_coded_branch: coded,
        fixed_header_append: fixed.map(|(site, _)| site),
        dynamic_header_writer: dynamic.map(|(id, _)| id),
        compressed_state: compressed,
        block_result: state,
        carried_prefix: carried,
        returned: outer.result(),
        stored_maximum_overhead: store.maximum_header_bytes,
        fixed_maximum_header_growth: fixed_growth,
        dynamic_maximum_header_growth: dynamic_growth,
        maximum_growth_per_input_byte: per_byte.max(1),
        maximum_growth_per_block: compressed_growth.max(store.maximum_header_bytes),
        minimum_nonterminal_advance: store.parent_nonterminal_minimum_advance,
    })
}

/// Both real header arms start from the same row carried by the outer
/// literal loop. The reduced witness passes that row straight through.
pub(super) fn headers(
    shape: &Shape<'_, '_>,
    parent: Option<u32>,
    [row, bits, count]: [Value; 3],
    prefix: Value,
    init: Site,
    lengths: &BTreeMap<u32, header_lengths::Proof>,
) -> Option<[Option<(u32, u64)>; 2]> {
    select_headers(shape, parent, [row, bits, count], prefix, init, |dynamic, dynamic_at| {
        let (&length_id, length) = lengths.iter().find(|(_, proof)| {
            proof.entry_prefix == prefix
                && tail(shape, proof.item_writer).is_some_and(|tail| {
                    tail.result() == dynamic && shape.definition_precedes(tail.exit(), dynamic_at)
                })
        })?;
        Some((length_id, length.maximum_output_growth))
    })
}

pub(super) fn select_headers(
    shape: &Shape<'_, '_>, parent: Option<u32>, [row, bits, count]: [Value; 3],
    prefix: Value, init: Site,
    dynamic_header: impl Fn(Value, Site) -> Option<(u32, u64)>,
) -> Option<[Option<(u32, u64)>; 2]> {
    if row == prefix {
        return Some([None, None]);
    }
    let frame = state_frame(shape, [row, bits, count])?;
    header_runs::scoped_branches(shape, parent).find_map(|(_, test)| {
        let (_, [(fixed, fixed_at), (dynamic, dynamic_at)]) =
            shape.values_selected_by(frame, test, init)?;
        let first = flush(shape, fixed, fixed_at)?;
        if first.prefix != prefix {
            return None;
        }
        Some([Some((first.site, 8)), Some(dynamic_header(dynamic, dynamic_at)?)])
    })
}
