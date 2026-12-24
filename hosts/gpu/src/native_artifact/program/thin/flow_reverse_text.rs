//! Fuse a reversed slice consumed by concatenation, including private tail updates.
use super::{
    Action, End, Flow, Id, IntCC, MemFlags, P, Plan, Read, Result, S, Scalar, Term, Value,
    Variable, backend, strings, types,
};
use crate::native_artifact::program::prepare::collection_reductions::after;
use cranelift_codegen::ir::{ConstantData, InstBuilder};
use cranelift_module::Module;
use mech_engine::native_artifact::{
    NativeProgramFacts, NativeScalarKind, NativeStructuralObservation, NativeStructuralStep,
    NativeTailLoop,
};

#[path = "flow_reverse_loop.rs"]
mod bounded;

pub(super) struct Concats {
    ranges: Vec<Option<Id>>,
    elides: Vec<bool>,
    in_place: Vec<Option<AppendBuffer>>,
    owners: Vec<bool>,
    tail_buffers: Vec<Option<Id>>,
    deferred_ranges: Vec<bool>,
    borrowed_returns: Vec<bool>,
    finishes: Vec<Option<Id>>,
    positions: Vec<Option<(i64, i64)>>,
    range_bounds: Vec<RangeBounds>,
}

#[derive(Clone, Copy, Default)]
struct RangeBounds {
    last_positive: bool,
    ordered: bool,
}

#[derive(Clone, Copy)]
struct AppendBuffer {
    data: Variable,
    capacity: Variable,
    slot: usize,
}

impl Concats {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>, selectors: &[Option<strings::Endpoints>]) -> Self {
        let plan = facts.plan();
        let mut ranges = vec![None; plan.values().len()];
        let mut elides = vec![false; plan.values().len()];
        for (site, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            let &[left, right] = operands.as_ref() else {
                continue;
            };
            if template.primitive() != P::StringConcat
                || !matches!(facts.read_roles(right), Ok([Read::Action(reader)]) if *reader as usize == site)
            {
                continue;
            }
            let Ok([definition]) = facts.definition_sites(right.get()) else {
                continue;
            };
            let Some(selection) = definition.site() else {
                continue;
            };
            let Action::LibraryCall {
                template, operands, ..
            } = plan.blocks()[selection as usize].action()
            else {
                continue;
            };
            let &[source, range] = operands.as_ref() else {
                continue;
            };
            if template.primitive() == P::StringRangeAccess
                && source == left
                && matches!(
                    selectors[range.get() as usize],
                    Some(strings::Endpoints::Reverse)
                )
                && block.iteration() == plan.blocks()[selection as usize].iteration()
                && after(plan, selection) == Some(site as u32)
            {
                ranges[output.get() as usize] = Some(range);
                elides[right.get() as usize] = true;
            }
        }
        Self {
            ranges,
            elides,
            in_place: vec![None; plan.values().len()],
            owners: vec![false; plan.values().len()],
            tail_buffers: vec![None; plan.iterations().len()],
            deferred_ranges: vec![false; plan.values().len()],
            borrowed_returns: vec![false; plan.iterations().len()],
            finishes: vec![None; plan.iterations().len()],
            positions: vec![None; plan.values().len()],
            range_bounds: vec![RangeBounds::default(); plan.values().len()],
        }
    }

    pub(super) fn concat(&self, output: Id) -> Option<Id> {
        self.ranges[output.get() as usize]
    }

    pub(super) fn elides(&self, value: Id) -> bool {
        self.elides[value.get() as usize]
    }

    pub(super) fn identify_tail_buffers(&mut self, facts: &NativeProgramFacts<'_>) {
        for (index, iteration) in facts.plan().iterations().iter().enumerate() {
            if let super::Loop::Tail(tail) = iteration
                && let Some(output) = self.tail_append(facts, tail)
            {
                self.tail_buffers[index] = Some(output);
                self.borrowed_returns[index] = returns_carrier_text(facts, tail);
                self.owners[output.get() as usize] = true;
                if let Some(range) = self.concat(output) {
                    if reverse_range_is_private(facts, range) {
                        self.deferred_ranges[range.get() as usize] = true;
                    }
                    if let Some(position) = stepped_position(facts, tail, output, range) {
                        self.positions[position.value.get() as usize] = Some((position.low, position.high));
                        self.range_bounds[output.get() as usize] = position.range;
                    }
                }
            }
        }
    }

    pub(super) fn tail_buffer(&self, iteration: usize) -> Option<Id> {
        self.tail_buffers[iteration]
    }

    pub(super) fn positions(&self) -> &[Option<(i64, i64)>] {
        &self.positions
    }

    pub(super) fn can_borrow_ascii(&self) -> bool {
        self.borrowed_returns.iter().any(|&borrowed| borrowed)
    }

    pub(super) fn defers_range(&self, range: Id) -> bool {
        self.deferred_ranges[range.get() as usize]
    }

    pub(super) fn owns_output(&self, output: Id) -> bool {
        self.owners[output.get() as usize]
    }

    /// The carrier owns the whole String, and only scalar computations and
    /// packing the next state can follow the append on this backedge.
    pub(super) fn tail_append(
        &self,
        facts: &NativeProgramFacts<'_>,
        tail: &NativeTailLoop,
    ) -> Option<Id> {
        let plan = facts.plan();
        let body = |id: Id| plan.values()[id.get() as usize].definition().body();
        let scalar = |id| NativeScalarKind::from_schema_body(body(id)).is_some();
        let S::Tuple(fields) = body(tail.carrier()) else {
            return None;
        };
        let [S::String, rest @ ..] = fields.as_ref() else {
            return None;
        };
        if tail.parent().is_some()
            || !rest
                .iter()
                .all(|kind| NativeScalarKind::from_schema_body(kind).is_some())
        {
            return None;
        }

        let site_for = |value: Id| {
            let [definition] = facts.definition_sites(value.get()).ok()? else {
                return None;
            };
            definition.site()
        };
        let pack = site_for(super::carriers::uncopy(facts, tail.next())?)?;
        let Action::LibraryCall {
            template, operands, ..
        } = plan.blocks()[pack as usize].action()
        else {
            return None;
        };
        if !matches!(template.primitive(), P::CompositePack(_)) {
            return None;
        }
        let &[first, ref rest @ ..] = operands.as_ref() else {
            return None;
        };
        if !rest.iter().copied().all(scalar) {
            return None;
        }
        let result = super::carriers::uncopy(facts, first)?;
        self.concat(result)?;
        let append = site_for(result)?;
        let Action::LibraryCall { operands, .. } = plan.blocks()[append as usize].action() else {
            return None;
        };
        let field = super::carriers::uncopy(facts, operands[0])?;
        let Action::Structural {
            source,
            path,
            observation: NativeStructuralObservation::CanonicalValue,
            ..
        } = plan.blocks()[site_for(field)? as usize].action()
        else {
            return None;
        };
        if *source != tail.carrier()
            || path.as_ref() != [NativeStructuralStep::TupleItem { ordinal: 0 }]
        {
            return None;
        }

        let mut site = append;
        for _ in 0..plan.blocks().len() {
            let Term::Scalar(End::Jump(next)) = plan.blocks()[site as usize].terminator() else {
                return None;
            };
            site = next;
            if site == tail.latch() {
                return private_text_reads(facts, tail, result, self).then_some(result);
            }
            match plan.blocks()[site as usize].action() {
                Action::Scalar(Scalar::None | Scalar::Primitive { .. }) => {}
                Action::Scalar(Scalar::Copy { source, .. })
                    if scalar(*source)
                        || super::carriers::uncopy(facts, *source).and_then(site_for)
                            == Some(pack) => {}
                Action::Structural { output, .. } if scalar(*output) => {}
                Action::LibraryCall { .. } if site == pack => {}
                _ => return None,
            }
        }
        None
    }
}

// Every backedge of this private append has already accepted the supplied
// position. Starting with a positive seed and adding a positive constant
// keeps it positive and bounds it by the selector limit plus one update.
struct SteppedPosition {
    value: Id,
    field: usize,
    initial: i64,
    increment: i64,
    low: i64,
    high: i64,
    range: RangeBounds,
}

fn stepped_position(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    append: Id,
    range: Id,
) -> Option<SteppedPosition> {
    let plan = facts.plan();
    let source = |id: Id| {
        let [definition] = facts.definition_sites(id.get()).ok()? else {
            return None;
        };
        definition.site()
    };
    let mut site = tail.latch();
    let append = source(append)?;
    for _ in 0..plan.blocks().len() {
        if site == append {
            break;
        }
        let &[parent] = facts.predecessors(site).ok()? else {
            return None;
        };
        site = parent;
    }
    if site != append {
        return None;
    }
    let pack = |id| {
        let site = source(super::carriers::uncopy(facts, id)?)?;
        match plan.blocks()[site as usize].action() {
            Action::LibraryCall {
                template, operands, ..
            } if matches!(template.primitive(), P::CompositePack(_)) => Some(operands),
            _ => None,
        }
    };
    let signed_literal = |id| {
        let id = super::carriers::uncopy(facts, id)?;
        let literal = plan
            .constants()
            .iter()
            .find(|constant| constant.value() == id)?;
        match literal.constant().data() {
            super::ValueData::I64(value) => Some(*value),
            _ => None,
        }
    };
    let Action::LibraryCall {
        template, operands, ..
    } = plan.blocks()[source(range)? as usize].action()
    else {
        return None;
    };
    if template.primitive() != P::RangeIncrementInclusive {
        return None;
    }
    let &[first, _, last] = operands.as_ref() else {
        return None;
    };
    let initial = pack(tail.seed())?;
    let next = pack(tail.next())?;
    [first, last].into_iter().find_map(|value| {
        let position = super::carriers::uncopy(facts, value)?;
        let Action::Structural {
            source: owner,
            path,
            observation: NativeStructuralObservation::CanonicalValue,
            ..
        } = plan.blocks()[source(position)? as usize].action()
        else {
            return None;
        };
        let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
            return None;
        };
        if *owner != tail.carrier() {
            return None;
        }
        let slot = *ordinal as usize;
        let seed = signed_literal(*initial.get(slot)?)?;
        let update = super::carriers::uncopy(facts, *next.get(slot)?)?;
        let Action::Scalar(Scalar::Primitive {
            op: super::NativeScalarOp::I64Add,
            operands,
            ..
        }) = plan.blocks()[source(update)? as usize].action()
        else {
            return None;
        };
        let &[a, b] = operands.as_ref() else {
            return None;
        };
        let step = if super::carriers::uncopy(facts, a) == Some(position) {
            signed_literal(b)?
        } else if super::carriers::uncopy(facts, b) == Some(position) {
            signed_literal(a)?
        } else {
            return None;
        };
        if seed <= 0 || step <= 0 {
            return None;
        }
        let maximum =
            (mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX as i64).checked_add(step)?;
        let low = seed.min(1 + step);
        let high = seed.max(maximum);
        let first = affine_position(facts, first, position, 8);
        let last = affine_position(facts, last, position, 8);
        let minimum = |(scale, offset): (i128, i128)| {
            let at = if scale < 0 { high } else { low };
            scale.checked_mul(i128::from(at))?.checked_add(offset)
        };
        let ordered = first
            .zip(last)
            .and_then(|((fa, fb), (la, lb))| minimum((fa.checked_sub(la)?, fb.checked_sub(lb)?)))
            .is_some_and(|minimum| minimum >= 0);
        let last_positive = last.and_then(minimum).is_some_and(|minimum| minimum > 0);
        Some(SteppedPosition {
            value: position,
            field: slot,
            initial: seed,
            increment: step,
            low,
            high,
            range: RangeBounds { last_positive, ordered },
        })
    })
}

// Affine bounds apply only to checked signed operations. Every operand
// reaches the range after those operations have successfully completed.
fn affine_position(
    facts: &NativeProgramFacts<'_>,
    id: Id,
    parameter: Id,
    depth: u8,
) -> Option<(i128, i128)> {
    use super::NativeScalarOp::{I64Add, I64Mul, I64Sub};
    let id = super::carriers::uncopy(facts, id)?;
    if id == parameter {
        return Some((1, 0));
    }
    let depth = depth.checked_sub(1)?;
    let plan = facts.plan();
    if let Some(entry) = plan.constants().iter().find(|entry| entry.value() == id)
        && let super::ValueData::I64(value) = entry.constant().data()
    {
        return Some((0, i128::from(*value)));
    }
    let [definition] = facts.definition_sites(id.get()).ok()? else {
        return None;
    };
    let Action::Scalar(Scalar::Primitive { op, operands, .. }) =
        plan.blocks()[definition.site()? as usize].action()
    else {
        return None;
    };
    let &[left, right] = operands.as_ref() else {
        return None;
    };
    let (a, b) = affine_position(facts, left, parameter, depth)?;
    let (c, d) = affine_position(facts, right, parameter, depth)?;
    match op {
        I64Add => Some((a.checked_add(c)?, b.checked_add(d)?)),
        I64Sub => Some((a.checked_sub(c)?, b.checked_sub(d)?)),
        I64Mul if a == 0 => Some((c.checked_mul(b)?, d.checked_mul(b)?)),
        I64Mul if c == 0 => Some((a.checked_mul(d)?, b.checked_mul(d)?)),
        _ => None,
    }
}

fn returns_carrier_text(facts: &NativeProgramFacts<'_>, tail: &NativeTailLoop) -> bool {
    let Some(value) = super::carriers::uncopy(facts, tail.returned()) else {
        return false;
    };
    let Ok([definition]) = facts.definition_sites(value.get()) else {
        return false;
    };
    let Some(site) = definition.site() else {
        return false;
    };
    matches!(facts.plan().blocks()[site as usize].action(),
        Action::Structural { source, path, observation: NativeStructuralObservation::CanonicalValue, .. }
        if *source == tail.carrier() && path.as_ref() == [NativeStructuralStep::TupleItem { ordinal: 0 }])
}

// The source range and its sole selection are adjacent. A slice with
// valid positive or negative endpoints also fits the portable index bound,
// so its length needs no separate matrix-size check.
fn reverse_range_is_private(facts: &NativeProgramFacts<'_>, range: Id) -> bool {
    let plan = facts.plan();
    let S::Matrix { dimensions, .. } = plan.values()[range.get() as usize].definition().body()
    else {
        return false;
    };
    if matches!(dimensions.as_ref(), [_, super::D::Constant(_)]) {
        return false;
    }
    let Ok([definition]) = facts.definition_sites(range.get()) else {
        return false;
    };
    let Some(site) = definition.site() else {
        return false;
    };
    let Ok([Read::Action(selection)]) = facts.read_roles(range) else {
        return false;
    };
    after(plan, site) == Some(*selection)
        && plan.blocks()[site as usize].iteration()
            == plan.blocks()[*selection as usize].iteration()
}

/// While the entry appends directly to spare capacity, the String length
/// in the host is stale. Only the append, byte-length observation and the
/// final return may see the string along the loop.
fn private_text_reads(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    append: Id,
    concats: &Concats,
) -> bool {
    let plan = facts.plan();
    let Ok(reads) = facts.read_roles(tail.carrier()) else {
        return false;
    };
    let mut pending = Vec::new();
    for &read in reads {
        let Read::Action(site) = read else {
            return false;
        };
        let Action::Structural {
            source,
            path,
            observation,
            output,
        } = plan.blocks()[site as usize].action()
        else {
            return false;
        };
        if *source != tail.carrier() {
            return false;
        }
        let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
            return false;
        };
        if *ordinal == 0 {
            if *observation != NativeStructuralObservation::CanonicalValue {
                return false;
            }
            pending.push(*output);
        }
    }
    let mut visited = vec![false; plan.values().len()];
    while let Some(text) = pending.pop() {
        if std::mem::replace(&mut visited[text.get() as usize], true) {
            continue;
        }
        let Ok(reads) = facts.read_roles(text) else {
            return false;
        };
        for &read in reads {
            let site = match read {
                Read::LoopReturned(_) if text == tail.returned() => continue,
                Read::Action(site) => site,
                _ => return false,
            };
            match plan.blocks()[site as usize].action() {
                Action::Scalar(Scalar::Copy { source, output }) if *source == text => {
                    if site != tail.exit() || text != tail.returned() || *output != tail.result() {
                        pending.push(*output);
                    }
                }
                Action::LibraryCall {
                    template,
                    operands,
                    output,
                } if operands.first() == Some(&text)
                    && match template.primitive() {
                        P::StringRangeAccess => concats.elides(*output),
                        P::StringConcat => *output == append,
                        P::TextByteLength => true,
                        _ => false,
                    } => {}
                _ => return false,
            }
        }
    }
    true
}

impl Flow<'_, '_, '_> {
    pub(super) fn try_inline_reverse_line(
        &mut self,
        output: Id,
        source: &[Value],
        first: Value,
        last: Value,
    ) -> Option<cranelift_codegen::ir::Block> {
        let (result, line) = self.inline_reverse_line?;
        if result != output {
            return None;
        }
        let &[owner, start, bytes] = source else { return None };
        let b = &mut self.body.b;
        let ascii = b.ins().icmp_imm(IntCC::Equal, owner, strings::ASCII_SPAN_OWNER as i64);
        let positive = b.ins().icmp_imm(IntCC::SignedGreaterThan, last, 0);
        let fits = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, first, bytes);
        let portable = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual, first, mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX as i64,
        );
        let delta = b.ins().isub(first, last);
        let beyond_word = b.ins().iadd_imm(delta, -7);
        let short = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, beyond_word, 8);
        let span = b.ins().band(ascii, fits);
        let ordinals = b.ins().band(positive, portable);
        let bounded = b.ins().band(span, ordinals);
        let direct = b.ins().band(bounded, short);
        let (copy, fallback, join) = (b.create_block(), b.create_block(), b.create_block());
        for _ in 0..3 {
            b.append_block_param(join, types::I64);
        }
        b.ins().brif(direct, copy, &[], fallback, &[]);

        b.switch_to_block(copy);
        // The host supplies 16 scratch bytes after the three result words.
        // Two reversed words cover the selected 8..=16 bytes and their
        // overlap writes identical bytes.
        let target = b.ins().iadd_imm(line, 24);
        let end = b.ins().iadd(start, first);
        let low_index = b.ins().iadd_imm(last, -1);
        let begin = b.ins().iadd(start, low_index);
        let tail = b.ins().iadd(target, beyond_word);
        let count = b.ins().iadd_imm(delta, 1);
        let flags = MemFlags::new().with_notrap();
        let first_word = b.ins().load(types::I64, flags, end, -8);
        let last_word = b.ins().load(types::I64, flags, begin, 0);
        let first_word = b.ins().bswap(first_word);
        let last_word = b.ins().bswap(last_word);
        b.ins().store(flags, first_word, target, 0);
        b.ins().store(flags, last_word, tail, 0);
        let byte_span = b.ins().iconst(types::I64, -1);
        b.ins().jump(join, &[byte_span.into(), target.into(), count.into()]);

        b.switch_to_block(fallback);
        Some(join)
    }

    pub(super) fn prepare_reverse_append(&mut self, iteration: u32, output: Id) {
        let data = self.body.b.declare_var(types::I64);
        let capacity = self.body.b.declare_var(types::I64);
        let slot = self.body.text_builders;
        self.body.text_builders += 1;
        self.reverse_text.in_place[output.get() as usize] = Some(AppendBuffer {
            data,
            capacity,
            slot,
        });
        self.reverse_text.finishes[iteration as usize] = Some(output);
    }

    pub(super) fn seed_reverse_append(&mut self, append: Id, source: &[Value]) -> Result<Value> {
        let buffer = self.reverse_text.in_place[append.get() as usize]
            .ok_or_else(|| backend("thin reverse append needs storage"))?;
        let slot = self.iconst(buffer.slot as u64);
        let target = self.call(
            "mech_thin_flow_seed_reverse_text",
            &[source[0], source[1], source[2], slot, self.scratch],
        )?;
        let failed = self.body.b.ins().icmp_imm(IntCC::Equal, target, 0);
        self.body.reject(failed, self.body.failure);
        self.body.value_slots += 1;
        self.read_append_buffer(buffer);
        Ok(target)
    }

    pub(super) fn finish_reverse_append(
        &mut self,
        iteration: u32,
        tail: &NativeTailLoop,
    ) -> Result<()> {
        let Some(output) = self.reverse_text.finishes[iteration as usize] else {
            return Ok(());
        };
        let Some(buffer) = self.reverse_text.in_place[output.get() as usize] else {
            return Ok(());
        };
        let carrier = self.get(tail.carrier());
        let [target, _, length, ..] = carrier.as_slice() else {
            return Err(backend("thin reverse append needs a string carrier"));
        };
        if self.reverse_text.borrowed_returns[iteration as usize] {
            let address = self.body.b.use_var(buffer.data);
            let ascii = self.body.b.ins().icmp_imm(IntCC::NotEqual, address, 0);
            let [owner, start, length] = self
                .get(tail.returned())
                .try_into()
                .map_err(|_| backend("thin reverse append return must be text"))?;
            let tag = self.iconst(strings::ASCII_SPAN_OWNER);
            let owner = self.body.b.ins().select(ascii, tag, owner);
            let start = self.body.b.ins().select(ascii, address, start);
            // The carrier is private and stays alive through publication.
            // Its flat bytes need no observable host String length.
            self.write(tail.returned(), &[owner, start, length])
        } else {
            self.commit_reverse_append(buffer, *target, *length)
        }
    }

    fn commit_reverse_append(
        &mut self,
        buffer: AppendBuffer,
        target: Value,
        length: Value,
    ) -> Result<()> {
        let address = self.body.b.use_var(buffer.data);
        let written = self.body.b.ins().icmp_imm(IntCC::NotEqual, address, 0);
        let commit = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.body.b.ins().brif(written, commit, &[], done, &[]);
        self.body.b.switch_to_block(commit);
        let status = self.call("mech_thin_flow_finish_reverse_text", &[target, length])?;
        self.check_status(status);
        self.body.b.ins().jump(done, &[]);
        self.body.b.switch_to_block(done);
        Ok(())
    }

    fn read_append_buffer(&mut self, buffer: AppendBuffer) {
        for (offset, variable) in [(0, buffer.data), (8, buffer.capacity)] {
            let word =
                self.body
                    .b
                    .ins()
                    .load(types::I64, MemFlags::trusted(), self.scratch, offset);
            self.body.b.def_var(variable, word);
        }
    }

    fn append_reverse_ascii(
        &mut self,
        buffer: AppendBuffer,
        target: Value,
        length: Value,
        first: Value,
        last: Value,
        ordered: bool,
    ) -> Result<Value> {
        let too_far = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThan, first, length);
        let too_high = self.body.b.ins().icmp_imm(
            IntCC::UnsignedGreaterThan,
            first,
            mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX as i64,
        );
        self.body.reject(too_far, self.body.failure);
        self.body.reject(too_high, self.body.failure);
        if !ordered {
            let bad_order = self.body.b.ins().icmp(IntCC::UnsignedLessThan, first, last);
            self.body.reject(bad_order, self.body.failure);
        }
        let distance = self.body.b.ins().isub(first, last);
        let count = self.body.b.ins().iadd_imm(distance, 1);
        // count <= first <= length, and this host buffer cannot exceed isize::MAX.
        let end = self.body.b.ins().iadd(length, count);
        let capacity = self.body.b.use_var(buffer.capacity);
        let short = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, count, 8);
        let eight = self.iconst(8);
        let needed = self.body.b.ins().select(short, eight, count);
        let available = self.body.b.ins().isub(capacity, length);
        let needs_space = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThan, needed, available);
        let grow = self.body.b.create_block();
        self.body.b.set_cold_block(grow);
        let copy = self.body.b.create_block();
        self.body.b.ins().brif(needs_space, grow, &[], copy, &[]);
        self.body.b.switch_to_block(grow);
        let status = self.call(
            "mech_thin_flow_grow_reverse_text",
            &[target, length, count, self.scratch],
        )?;
        self.check_status(status);
        self.read_append_buffer(buffer);
        self.body.b.ins().jump(copy, &[]);
        self.body.b.switch_to_block(copy);

        let address = self.body.b.use_var(buffer.data);
        self.copy_reverse_ascii(address, length, first, count, short);
        Ok(end)
    }

    /// Both source positions and destination capacity have already been checked.
    fn copy_reverse_ascii(
        &mut self,
        address: Value,
        length: Value,
        first: Value,
        count: Value,
        short: Value,
    ) {
        let eight = self.iconst(8);
        let from = self.body.b.ins().iadd(address, first);
        let to = self.body.b.ins().iadd(address, length);
        // The seed initializes the first eight bytes. A short append
        // can write a complete word to spare capacity and publish only
        // the requested prefix of it.
        let short_copy = self.body.b.create_block();
        let large_copy = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.body
            .b
            .ins()
            .brif(short, short_copy, &[], large_copy, &[]);
        self.body.b.switch_to_block(short_copy);
        let flags = MemFlags::new().with_notrap();
        let first_word = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, first, 8);
        let seed_word = self.body.b.create_block();
        let whole_word = self.body.b.create_block();
        self.body.b.ins().brif(first_word, seed_word, &[], whole_word, &[]);
        self.body.b.switch_to_block(whole_word);
        let word = self.body.b.ins().load(types::I64, flags, from, -8);
        let word = self.body.b.ins().bswap(word);
        self.body.b.ins().store(flags, word, to, 0);
        self.body.b.ins().jump(done, &[]);

        self.body.b.switch_to_block(seed_word);
        let word = self.body.b.ins().load(types::I64, flags, address, 0);
        let word = self.body.b.ins().bswap(word);
        let unused = self.body.b.ins().isub(eight, first);
        let skipped = self.body.b.ins().ishl_imm(unused, 3);
        let word = match self.body.module.isa().endianness() {
            cranelift_codegen::ir::Endianness::Little => self.body.b.ins().ushr(word, skipped),
            cranelift_codegen::ir::Endianness::Big => self.body.b.ins().ishl(word, skipped),
        };
        self.body.b.ins().store(flags, word, to, 0);
        self.body.b.ins().jump(done, &[]);

        self.body.b.switch_to_block(large_copy);
        let vectors = self.body.b.create_block();
        for _ in 0..3 {
            self.body.b.append_block_param(vectors, types::I64);
        }
        let pair = self.body.b.create_block();
        let wide = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 16);
        self.body.b.ins().brif(
            wide,
            vectors,
            &[from.into(), to.into(), count.into()],
            pair,
            &[],
        );
        self.body.b.switch_to_block(pair);
        let low = self.body.b.ins().isub(from, count);
        let high = self.body.b.ins().iadd(to, count);
        let head = self.body.b.ins().load(types::I64, flags, from, -8);
        let tail = self.body.b.ins().load(types::I64, flags, low, 0);
        let head = self.body.b.ins().bswap(head);
        let tail = self.body.b.ins().bswap(tail);
        self.body.b.ins().store(flags, head, to, 0);
        self.body.b.ins().store(flags, tail, high, -8);
        self.body.b.ins().jump(done, &[]);

        // The final vector may overlap the previous store, but both write
        // the same bytes. All vector loads stay within the selected span.
        let mask = self
            .body
            .b
            .func
            .dfg
            .constants
            .insert(ConstantData::from((0u8..16).rev().collect::<Vec<_>>()));
        self.body.b.switch_to_block(vectors);
        let params = self.body.b.block_params(vectors);
        let (from, to, remaining) = (params[0], params[1], params[2]);
        let middle = self.body.b.create_block();
        let tail = self.body.b.create_block();
        let mask = self.body.b.ins().vconst(types::I8X16, mask);
        let full = self.body.b.ins().icmp_imm(IntCC::UnsignedGreaterThan, remaining, 32);
        self.body.b.ins().brif(full, middle, &[], tail, &[]);
        self.body.b.switch_to_block(middle);
        for (input, output) in [(-16, 0), (-32, 16)] {
            let raw = self.body.b.ins().load(types::I8X16, flags, from, input);
            let reversed = self.body.b.ins().swizzle(raw, mask);
            self.body.b.ins().store(flags, reversed, to, output);
        }
        let source = self.body.b.ins().iadd_imm(from, -32);
        let destination = self.body.b.ins().iadd_imm(to, 32);
        let rest = self.body.b.ins().iadd_imm(remaining, -32);
        self.body.b.ins().jump(vectors, &[source.into(), destination.into(), rest.into()]);

        self.body.b.switch_to_block(tail);
        let pair = self.body.b.create_block();
        let last = self.body.b.create_block();
        let pair_needed = self.body.b.ins().icmp_imm(IntCC::UnsignedGreaterThan, remaining, 16);
        self.body.b.ins().brif(pair_needed, pair, &[], last, &[]);
        self.body.b.switch_to_block(pair);
        let raw = self.body.b.ins().load(types::I8X16, flags, from, -16);
        let reversed = self.body.b.ins().swizzle(raw, mask);
        self.body.b.ins().store(flags, reversed, to, 0);
        self.body.b.ins().jump(last, &[]);

        self.body.b.switch_to_block(last);
        let low = self.body.b.ins().isub(from, remaining);
        let high = self.body.b.ins().iadd(to, remaining);
        let raw = self.body.b.ins().load(types::I8X16, flags, low, 0);
        let reversed = self.body.b.ins().swizzle(raw, mask);
        self.body.b.ins().store(flags, reversed, high, -16);
        self.body.b.ins().jump(done, &[]);
        self.body.b.switch_to_block(done);
    }

    pub(super) fn reverse_concat(
        &mut self,
        source: Id,
        range: Id,
        output: Id,
        root: bool,
    ) -> Result<()> {
        let [owner, start, length] = self
            .get(source)
            .try_into()
            .map_err(|_| backend("invalid thin reverse append text"))?;
        let [first, last] = self
            .get(range)
            .try_into()
            .map_err(|_| backend("invalid thin reverse append range"))?;
        let figure = output.get() as usize;
        let direct = self.reverse_text.in_place[figure];
        let target = if direct.is_some() {
            owner
        } else if let Some(handle) = self.text_buffers[figure] {
            handle
        } else if root {
            self.reserve_text_buffer()?
        } else {
            return Err(backend("thin reverse append lacks an output buffer"));
        };
        let length = if let Some(buffer) = direct {
            let address = self.body.b.use_var(buffer.data);
            let flat = self.body.b.ins().icmp_imm(IntCC::NotEqual, address, 0);
            let append = self.body.b.create_block();
            let fallback = self.body.b.create_block();
            let done = self.body.b.create_block();
            self.body.b.append_block_param(done, types::I64);
            self.body.b.set_cold_block(fallback);
            let range = self.reverse_text.range_bounds[figure];
            let inline = if range.last_positive {
                flat
            } else {
                let positive = self
                    .body
                    .b
                    .ins()
                    .icmp_imm(IntCC::SignedGreaterThan, last, 0);
                self.body.b.ins().band(flat, positive)
            };
            self.body.b.ins().brif(inline, append, &[], fallback, &[]);
            self.body.b.switch_to_block(append);
            let end =
                self.append_reverse_ascii(buffer, target, length, first, last, range.ordered)?;
            self.body.b.ins().jump(done, &[end.into()]);
            self.body.b.switch_to_block(fallback);
            self.commit_reverse_append(buffer, target, length)?;
            // A Unicode-aware append can change the buffer address. Leave
            // subsequent visits on the handle-based path.
            let zero = self.iconst(0);
            self.body.b.def_var(buffer.data, zero);
            self.body.b.def_var(buffer.capacity, zero);
            let end = self.reverse_concat_call(target, &[owner, start, length, first, last])?;
            self.body.b.ins().jump(done, &[end.into()]);
            self.body.b.switch_to_block(done);
            self.body.b.block_params(done)[0]
        } else {
            self.reverse_concat_call(target, &[owner, start, length, first, last])?
        };
        let zero = self.iconst(0);
        self.write(output, &[target, zero, length])
    }

    fn reverse_concat_call(&mut self, target: Value, args: &[Value; 5]) -> Result<Value> {
        let [owner, start, length, first, last] = *args;
        let end = self.call(
            "mech_thin_flow_reverse_concat",
            &[target, owner, start, length, first, last],
        )?;
        let failed = self.body.b.ins().icmp_imm(IntCC::Equal, end, -1);
        self.body.reject(failed, self.body.failure);
        Ok(end)
    }
}
