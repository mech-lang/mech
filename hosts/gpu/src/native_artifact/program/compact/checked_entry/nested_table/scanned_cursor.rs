//! Local transport facts used by checked scans with a packed skip lane.
use super::shapes::{Shape, Site};
use super::{Action, Kind, Op, Primitive, Scalar, Tail, Value};

fn outputs_in_scope<'a>(
    shape: &'a Shape<'_, '_>,
    scope: u32,
) -> impl Iterator<Item = (Site, Value)> + 'a {
    shape
        .facts
        .direct_action_outputs()
        .iter()
        .filter_map(move |&(_, value)| {
            let site = shape.site(value)?;
            (shape.scope(site) == Some(scope)).then_some((site, value))
        })
}

#[derive(serde::Serialize)]
pub(super) struct Step {
    header: Site,
    backedge: [Site; 2],
    cursor_lane: u32,
    step: Site,
    cursor: Value,
    next_cursor: Value,
    returned_cursor_fields: Vec<usize>,
    skip_lane: u32,
    skip_decode: Site,
    input_lane: u32,
    input_length: Value,
    remaining: Value,
    limit: Value,
    limit_cap: u64,
    limit_branch: Site,
    cache_read: Option<GuardedRead>,
    packing: Option<Packing>,
}

#[derive(serde::Serialize)]
struct GuardedRead {
    branch: Site,
    site: Site,
    returned_frame: Value,
    cache: Value,
    previous_pointer_lane: u32,
    read_pointer: Value,
    entry: Value,
    length: Value,
    length_mask: u64,
}

impl GuardedRead {
    fn extract(shape: &Shape<'_, '_>, id: u32, tail: &Tail, limit: Value) -> Option<Self> {
        outputs_in_scope(shape, id).find_map(|(_, result)| {
            let (_, &[length, bound]) = shape.primitive(result, Op::U64Ge)? else {
                return None;
            };
            if bound != limit {
                return None;
            }
            let (length_site, &[entry, mask]) = shape.primitive(length, Op::U64BitAnd)? else {
                return None;
            };
            let length_mask = shape.u64(mask)?;
            let (branch, condition, [selected, fallback]) =
                shape.boolean_selection(entry, length_site)?;
            if shape.u64(fallback) != Some(0) {
                return None;
            }
            let (_, &[read_pointer, previous]) = shape.primitive(condition, Op::U64Gt)? else {
                return None;
            };
            let previous_pointer_lane = shape.lane(tail.carrier(), previous)?;
            let (widen, &[word]) = shape.primitive(selected, Op::U32ToU64)? else {
                return None;
            };
            let site = shape.site(word)?;
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = shape.action(site)
            else {
                return None;
            };
            let &[cache, pointer] = operands.as_ref() else {
                return None;
            };
            let (returned_frame, cache_lane) = shape.frame_projection(cache)?;
            let (pointer_frame, pointer_lane) = shape.frame_projection(read_pointer)?;
            if template.primitive() != Primitive::MatrixScalarAccess
                || *output != word
                || pointer != read_pointer
                || pointer_frame != returned_frame
                || pointer_lane == cache_lane
                || !shape.true_edge_precedes(branch, site)
                || !shape.definition_precedes(site, widen)
            {
                return None;
            }
            Some(Self {
                branch,
                site,
                returned_frame,
                cache,
                previous_pointer_lane,
                read_pointer,
                entry,
                length,
                length_mask,
            })
        })
    }
}

#[derive(serde::Serialize)]
struct Packing {
    zero_branch: Site,
    packed_at: Site,
    count: Value,
    fresh_payload: Value,
    reused_payload: Value,
}

impl Packing {
    fn extract(
        shape: &Shape<'_, '_>,
        word: Value,
        use_site: Site,
        prior_count: Value,
        read: &GuardedRead,
    ) -> Option<Self> {
        let (zero_branch, nonzero, [packed, empty]) = shape.boolean_selection(word, use_site)?;
        if shape.u64(empty) != Some(0) {
            return None;
        }
        let (_, &[count, zero]) = shape.primitive(nonzero, Op::U64Ne)? else {
            return None;
        };
        let (packed_at, &[high, payload]) = shape.primitive(packed, Op::U64BitOr)? else {
            return None;
        };
        let (_, &[shifted, amount]) = shape.primitive(high, Op::U64ShlWrap)? else {
            return None;
        };
        if shifted != count
            || shape.u64(zero) != Some(0)
            || shape.u64(amount) != Some(u64::from(u32::BITS))
        {
            return None;
        }
        let (_, searching, [fresh_payload, reused_payload]) =
            shape.boolean_selection(payload, packed_at)?;
        let (_, &[decoded, zero]) = shape.primitive(searching, Op::U64Eq)? else {
            return None;
        };
        if decoded != prior_count || shape.u64(zero) != Some(0) {
            return None;
        }
        let (_, &[length, distance]) = shape.primitive(fresh_payload, Op::U64BitOr)? else {
            return None;
        };
        let (_, &[masked, left_shift]) = shape.primitive(length, Op::U64ShlWrap)? else {
            return None;
        };
        let (_, &[entry, right_shift]) = shape.primitive(distance, Op::U64ShrWrap)? else {
            return None;
        };
        if read.length != masked
            || read.entry != entry
            || read.length_mask > u64::from(u16::MAX)
            || shape.u64(left_shift) != Some(u64::from(u16::BITS))
            || shape.u64(right_shift) != Some(u64::from(u16::BITS))
        {
            return None;
        }
        Some(Self {
            zero_branch,
            packed_at,
            count,
            fresh_payload,
            reused_payload,
        })
    }
}

impl Step {
    pub(super) fn extract(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<Self> {
        let fields = shape.pack(tail.next(), tail.latch())?;
        let (cursor_lane, cursor, next_cursor, step) =
            fields.iter().enumerate().find_map(|(lane, &field)| {
                let value = shape.packed_source(field, tail.latch());
                let (site, args) = shape.primitive(value, Op::U64WrappingAdd)?;
                let cursor = args
                    .iter()
                    .copied()
                    .find(|&operand| shape.lane(tail.carrier(), operand) == Some(lane as u32))?;
                (shape.scope(site) == Some(id) && shape.plus_one(args, cursor)).then_some((
                    lane as u32,
                    cursor,
                    value,
                    site,
                ))
            })?;
        let scope = Some(id);
        let (skip_lane, skip_decode, prior_count) =
            outputs_in_scope(shape, id).find_map(|(site, value)| {
                let (_, args) = shape.primitive(value, Op::U64ShrWrap)?;
                let &[word, amount] = args else { return None };
                if shape.u64(amount) != Some(u64::from(u32::BITS)) {
                    return None;
                }
                let lane = shape.lane(tail.carrier(), word)?;
                (lane != cursor_lane && shape.kind(fields[lane as usize]) == Some(Kind::U64))
                    .then_some((lane, site, value))
            })?;
        let (input_lane, input_length, remaining, limit, limit_cap, limit_branch) =
            outputs_in_scope(shape, id).find_map(|(site, _)| {
                let Action::Scalar(Scalar::Primitive {
                    op: Op::U64Ge | Op::U64Lt | Op::U64Le,
                    operands,
                    ..
                }) = shape.action(site)
                else {
                    return None;
                };
                operands.iter().copied().find_map(|limit| {
                    let (remaining, cap, branch) = shape.clipped_limit(limit, scope, site)?;
                    let (_, &[length, position]) =
                        shape.primitive(remaining, Op::U64WrappingSub)?
                    else {
                        return None;
                    };
                    if position != cursor {
                        return None;
                    }
                    let definition = shape.site(length)?;
                    let Action::LibraryCall {
                        template,
                        operands,
                        output,
                    } = shape.action(definition)
                    else {
                        return None;
                    };
                    let &[input] = operands.as_ref() else {
                        return None;
                    };
                    if template.primitive() != Primitive::SequenceLength || *output != length {
                        return None;
                    }
                    let lane = shape.lane(tail.carrier(), input)?;
                    shape
                        .invariant_lane(tail, lane)
                        .then_some((lane, length, remaining, limit, cap, branch))
                })
            })?;
        let returned_cursor_fields = shape
            .pack(tail.returned(), tail.finish())
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(field, &value)| {
                (shape.packed_source(value, tail.finish()) == next_cursor).then_some(field)
            })
            .collect();
        let cache_read = GuardedRead::extract(shape, id, tail, limit);
        let next_word = shape.packed_source(fields[skip_lane as usize], tail.latch());
        let packing = cache_read
            .as_ref()
            .and_then(|read| Packing::extract(shape, next_word, tail.latch(), prior_count, read));
        Some(Self {
            header: tail.header(),
            backedge: [tail.latch(), tail.header()],
            cursor_lane,
            step,
            cursor,
            next_cursor,
            returned_cursor_fields,
            skip_lane,
            skip_decode,
            input_lane,
            input_length,
            remaining,
            limit,
            limit_cap,
            limit_branch,
            cache_read,
            packing,
        })
    }
}
