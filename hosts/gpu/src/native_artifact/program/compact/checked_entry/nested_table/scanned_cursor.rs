//! Local transport facts used by checked scans with a packed skip lane.
#[path = "scan_induction.rs"]
pub(in crate::native_artifact::program::compact::checked_entry) mod induction;
use super::{Action, Branch, Kind, Op, Primitive, Scalar, Tail, Term, Value};
use super::{
    latest_write, scan_length,
    shapes::{Shape, Site},
};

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
    latest_write: Option<latest_write::Proof>,
    first_unproved_match_write: Option<Site>,
    match_lengths: Option<scan_length::Proof>,
    first_unproved_match_length: Option<Site>,
    packing: Option<Packing>,
    reused_payload: Option<scan_length::ReusedPayload>,
    first_unproved_reused_payload: Option<Site>,
    count_update: Option<CountUpdate>,
    header_write: Option<HeaderWrite>,
    nonzero_continuation: Option<[Site; 2]>,
    skip_transition: Option<SkipTransition>,
    production: Option<induction::Production>,
}

#[derive(serde::Serialize)]
struct SkipTransition {
    edge: [Site; 2],
    maximum_count: u64,
    count_shift: u32,
    zero_word: bool,
    requires_current_position_before_input_length: bool,
    requires_incoming_count_within_remaining_input: bool,
    requires_incoming_count_at_most: u64,
}

impl Step {
    pub(super) fn resource_facts(
        &self,
        facts: &super::Facts<'_>,
        frames: Option<&mech_engine::native_artifact::NativeBufferFrames>,
        scan: u32,
        members: &super::ResourceMembers<'_>,
    ) -> Option<induction::resources::scan_inventory::Inventory> {
        Some(self.production.as_ref()?.resource_facts(self, facts, frames, scan, members))
    }

    pub(super) fn resource_inventory(
        &self,
        facts: &super::Facts<'_>,
        frames: Option<&mech_engine::native_artifact::NativeBufferFrames>,
        scan: u32,
        members: &super::ResourceMembers<'_>,
    ) -> Option<serde_json::Value> {
        Some(self.resource_facts(facts, frames, scan, members)?.report())
    }

    pub(super) fn outstanding(&self) -> &'static str {
        if self.latest_write.is_some() && self.match_lengths.is_none() {
            "checked packed-skip scan lacks a bound on the latest match length"
        } else if self.match_lengths.is_some() && self.reused_payload.is_none() {
            "checked packed-skip scan lacks a width bound on the reconstructed match"
        } else if let Some(production) = &self.production {
            production.outstanding()
        } else if self.skip_transition.is_some() {
            "checked packed-skip scan requires entry, ordinary continuation, and cache capacity bounds"
        } else {
            "checked packed-skip scan requires the cache-to-skip and entry bounds"
        }
    }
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
    searching: Value,
    fresh_payload: Value,
    reused_payload: Value,
    reused_payload_use: Site,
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
        let (_, [_, (selected, reused_payload_use)]) =
            shape.values_selected_by(payload, searching, packed_at)?;
        if selected != reused_payload {
            return None;
        }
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
            searching,
            fresh_payload,
            reused_payload,
            reused_payload_use,
        })
    }
}

#[derive(serde::Serialize)]
struct CountUpdate {
    searching: Site,
    best_guard: Site,
    fresh_subtract: Site,
    reuse_subtract: Site,
    reused_field: usize,
}

impl CountUpdate {
    fn extract(
        shape: &Shape<'_, '_>,
        packing: &Packing,
        read: &GuardedRead,
        prior_count: Value,
        limit: Value,
    ) -> Option<Self> {
        let (searching, [(new, new_use), (old, old_use)]) =
            shape.values_selected_by(packing.count, packing.searching, packing.packed_at)?;
        let (compare, &[decoded, zero]) = shape.primitive(packing.searching, Op::U64Eq)? else {
            return None;
        };
        if decoded != prior_count || shape.u64(zero) != Some(0) {
            return None;
        }
        let (old_at, &[decoded, decrement]) = shape.primitive(old, Op::U64WrappingSub)? else {
            return None;
        };
        if decoded != prior_count
            || shape.u64(decrement) != Some(1)
            || !shape.definition_precedes(old_at, old_use)
        {
            return None;
        }
        let (best_guard, test, [new, empty]) = shape.boolean_selection(new, new_use)?;
        let (and, &[minimum, complete]) = shape.primitive(test, Op::BoolAnd)? else {
            return None;
        };
        let (minimum_at, &[best, floor]) = shape.primitive(minimum, Op::U64Ge)? else {
            return None;
        };
        let (complete_at, &[matched, upper]) = shape.primitive(complete, Op::U64Ge)? else {
            return None;
        };
        let (new_at, &[length, decrement]) = shape.primitive(new, Op::U64WrappingSub)? else {
            return None;
        };
        let (reused_frame, reused_field) = shape.frame_projection(packing.reused_payload)?;
        if shape.u64(empty) != Some(0)
            || best != read.length
            || matched != best
            || upper != limit
            || shape.u64(floor) != Some(3)
            || length != best
            || shape.u64(decrement) != Some(1)
            || reused_frame != read.returned_frame
            || !shape.definition_precedes(compare, searching)
            || !shape.definition_precedes(minimum_at, and)
            || !shape.definition_precedes(complete_at, and)
            || !shape.definition_precedes(and, best_guard)
            || !shape.true_edge_precedes(searching, best_guard)
            || !shape.true_edge_precedes(best_guard, new_at)
        {
            return None;
        }
        Some(Self {
            searching,
            best_guard,
            fresh_subtract: new_at,
            reuse_subtract: old_at,
            reused_field,
        })
    }
}

#[derive(serde::Serialize)]
struct HeaderWrite {
    site: Site,
    row: Value,
    returned_pointer: Value,
    pointer_advance: Site,
    returned_cache_lane: Option<usize>,
}

impl HeaderWrite {
    fn extract(
        shape: &Shape<'_, '_>,
        id: u32,
        tail: &Tail,
        fields: &[Value],
        read: &GuardedRead,
        latest: Option<&latest_write::Proof>,
    ) -> Option<Self> {
        let returned_pointer =
            shape.packed_source(fields[read.previous_pointer_lane as usize], tail.latch());
        let (pointer_advance, add) = shape.primitive(returned_pointer, Op::U64WrappingAdd)?;
        if !shape.plus_one(add, read.read_pointer) {
            return None;
        }
        outputs_in_scope(shape, id).find_map(|(site, row)| {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = shape.action(site)
            else {
                return None;
            };
            let &[before, entry, index] = operands.as_ref() else {
                return None;
            };
            let (index_at, args) = shape.primitive(index, Op::U64WrappingAdd)?;
            let (_, unchanged, _) = shape.branch(read.branch)?;
            let returned_cache_lane = latest.map(|certificate| certificate.cache_lane);
            if let Some(lane) = returned_cache_lane
                && (shape.packed_source(*fields.get(lane)?, tail.latch()) != row
                    || !shape.definition_precedes(read.branch, site)
                    || !shape.current_precedes(&[read.site, unchanged], site, Some(id)))
            {
                return None;
            }
            if template.primitive() != Primitive::MatrixIndexedReplace
                || before != read.cache
                || row != *output
                || shape.kind(entry) != Some(Kind::U32)
                || !shape.plus_one(args, read.read_pointer)
                || !shape.definition_precedes(index_at, site)
                || !shape.definition_precedes(site, pointer_advance)
                || !fields
                    .iter()
                    .any(|&field| shape.packed_source(field, tail.latch()) == row)
            {
                return None;
            }
            Some(Self {
                site,
                row,
                returned_pointer,
                pointer_advance,
                returned_cache_lane,
            })
        })
    }
}

fn nonzero_continuation(
    shape: &Shape<'_, '_>,
    step: Site,
    word: Value,
    id: u32,
) -> Option<[Site; 2]> {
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
            let (test, nonzero, zero) = shape.branch(site)?;
            let (compare, &[packed, literal]) = shape.primitive(test, Op::U64Eq)? else {
                return None;
            };
            if shape.u64(literal) != Some(0)
                || shape.packed_source(packed, compare) != word
                || shape.term(zero) != Term::Scalar(Branch::Reject)
                || !shape.definition_precedes(step, compare)
                || !shape.definition_precedes(compare, site)
            {
                return None;
            }
            Some([site, nonzero])
        })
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
        let (latest_write, first_unproved_match_write) = match &cache_read {
            Some(read) => match latest_write::prove(
                shape,
                tail,
                read.cache,
                read.read_pointer,
                read.previous_pointer_lane as usize,
                read.site,
            ) {
                Ok(proof) => (Some(proof), None),
                Err(site) => (None, Some(site)),
            },
            None => (None, None),
        };
        let (match_lengths, first_unproved_match_length) = match &latest_write {
            Some(writes) => match scan_length::prove(shape, id, limit, limit_cap, writes) {
                Ok(proof) => (Some(proof), None),
                Err(site) => (None, Some(site)),
            },
            None => (None, None),
        };
        let next_word = shape.packed_source(fields[skip_lane as usize], tail.latch());
        let packing = cache_read
            .as_ref()
            .and_then(|read| Packing::extract(shape, next_word, tail.latch(), prior_count, read));
        let (reused_payload, first_unproved_reused_payload) = match &packing {
            Some(packing) => match scan_length::reuse_payload(
                shape,
                id,
                limit,
                limit_cap,
                packing.reused_payload,
                packing.reused_payload_use,
            ) {
                Ok(proof) => (Some(proof), None),
                Err(site) => (None, Some(site)),
            },
            None => (None, None),
        };
        let count_update = packing
            .as_ref()
            .zip(cache_read.as_ref())
            .and_then(|(packed, read)| {
                CountUpdate::extract(shape, packed, read, prior_count, limit)
            });
        let header_write = cache_read.as_ref().and_then(|read| {
            HeaderWrite::extract(shape, id, tail, fields, read, latest_write.as_ref())
        });
        let nonzero_continuation = packing
            .as_ref()
            .and_then(|_| nonzero_continuation(shape, step, next_word, id));
        let skip_transition = nonzero_continuation
            .filter(|_| {
                match_lengths.is_some() && reused_payload.is_some() && count_update.is_some()
            })
            .and_then(|edge| {
                // Under p < N, L = min(N - p, cap) is at least one. The fresh
                // guard equates best with L, and reuse subtracts from a
                // positive count. Either case fits N - (p + 1).
                let maximum_count = limit_cap.checked_sub(1)?;
                (maximum_count <= u64::from(u32::MAX)).then_some(SkipTransition {
                    edge,
                    maximum_count,
                    count_shift: u32::BITS,
                    zero_word: true,
                    requires_current_position_before_input_length: true,
                    requires_incoming_count_within_remaining_input: true,
                    requires_incoming_count_at_most: maximum_count,
                })
            });
        let mut proof = Self {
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
            latest_write,
            first_unproved_match_write,
            match_lengths,
            first_unproved_match_length,
            packing,
            reused_payload,
            first_unproved_reused_payload,
            count_update,
            header_write,
            nonzero_continuation,
            skip_transition,
            production: None,
        };
        proof.production = induction::derive(shape, id, tail, &proof);
        Some(proof)
    }
}
