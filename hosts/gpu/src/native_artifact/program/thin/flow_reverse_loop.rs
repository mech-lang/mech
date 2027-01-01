//! Version private reverse appends whose positive ordinal progression and
//! byte-length exit are both proved. The ordinary loop handles other input.
use super::super::{NativeScalarOp, carriers::uncopy, numeric_bounds, width};
use super::{
    Action, End, Flow, Id, IntCC, NativeProgramFacts, NativeStructuralObservation,
    NativeStructuralStep, NativeTailLoop, P, Plan, Result, S, Scalar, Term, Value, affine_position,
    stepped_position, types,
};
use cranelift_codegen::ir::{Endianness, InstBuilder, MemFlags};
use cranelift_module::Module;
use mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX;

#[derive(Clone, Copy)]
struct BoundedAppend {
    position: usize,
    limit: usize,
    initial: i64,
    increment: i64,
    first: (i64, i64),
    count: (i64, i64),
}

struct InitialAppends {
    copies: Vec<KnownAppend>,
    minimum_seed_bytes: i64,
    added_bytes: i64,
    next_position: i64,
    following: Vec<KnownAppend>,
}

struct KnownAppend {
    first: i64,
    count: i64,
    offset: i32,
    position: i64,
    next_position: i64,
}

fn definition(facts: &NativeProgramFacts<'_>, id: Id) -> Option<u32> {
    let id = uncopy(facts, id)?;
    let [source] = facts.definition_sites(id.get()).ok()? else {
        return None;
    };
    source.site()
}

fn carrier_field(facts: &NativeProgramFacts<'_>, carrier: Id, id: Id) -> Option<usize> {
    let Action::Structural {
        source,
        path,
        observation,
        ..
    } = facts.plan().blocks()[definition(facts, id)? as usize].action()
    else {
        return None;
    };
    let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
        return None;
    };
    (*source == carrier
        && matches!(
            observation,
            NativeStructuralObservation::U64 | NativeStructuralObservation::CanonicalValue
        ))
    .then_some(*ordinal as usize)
}

fn lane(fields: &[S], ordinal: usize) -> Option<usize> {
    fields.get(ordinal)?;
    fields[..ordinal]
        .iter()
        .try_fold(0usize, |count, field| count.checked_add(width(field).ok()?))
}

fn straight_path(plan: &Plan, mut site: u32, end: Option<u32>) -> Option<Vec<u32>> {
    let mut sites = Vec::new();
    for _ in 0..plan.blocks().len() {
        if end == Some(site) {
            return Some(sites);
        }
        sites.push(site);
        let Term::Scalar(End::Jump(next)) = plan.blocks()[site as usize].terminator() else {
            return end.is_none().then_some(sites);
        };
        site = next;
    }
    None
}

impl BoundedAppend {
    fn prove(
        facts: &NativeProgramFacts<'_>,
        tail: &NativeTailLoop,
        append: Id,
        range: Id,
        proven: &[numeric_bounds::Proof],
    ) -> Option<Self> {
        let plan = facts.plan();
        let position = stepped_position(facts, tail, append, range)?;
        if !position.range.ordered || !position.range.last_positive {
            return None;
        }
        let S::Tuple(fields) = plan.values()[tail.carrier().get() as usize]
            .definition()
            .body()
        else {
            return None;
        };

        let prefix = straight_path(plan, tail.body(), None)?;
        let branch = *prefix.last()?;
        let condition = match plan.blocks()[branch as usize].terminator() {
            Term::Scalar(End::Branch { condition, .. }) => condition,
            Term::Scalar(End::LiteralBranch { left, right, .. }) => [left, right]
                .into_iter()
                .find(|id| facts.boolean_branch_edges(branch, *id).is_some())?,
            _ => return None,
        };
        let (no, yes) = facts.boolean_branch_edges(branch, condition)?;
        let test = definition(facts, condition)?;
        let Action::Scalar(Scalar::Primitive { op, operands, .. }) =
            plan.blocks()[test as usize].action()
        else {
            return None;
        };
        let (length, limit, continuing) = match (op, operands.as_ref()) {
            (NativeScalarOp::U64Ge, &[length, limit])
            | (NativeScalarOp::U64Le, &[limit, length]) => (length, limit, no),
            (NativeScalarOp::U64Lt, &[length, limit])
            | (NativeScalarOp::U64Gt, &[limit, length]) => (length, limit, yes),
            _ => return None,
        };
        let limit = carrier_field(facts, tail.carrier(), limit)?;
        let length_site = definition(facts, length)?;
        let Action::LibraryCall {
            template, operands, ..
        } = plan.blocks()[length_site as usize].action()
        else {
            return None;
        };
        let &[text] = operands.as_ref() else {
            return None;
        };
        if template.primitive() != P::TextByteLength
            || carrier_field(facts, tail.carrier(), text) != Some(0)
            || !prefix.contains(&test)
            || !prefix.contains(&length_site)
        {
            return None;
        }

        let range_site = definition(facts, range)?;
        let Action::LibraryCall { operands, .. } = plan.blocks()[range_site as usize].action()
        else {
            return None;
        };
        let &[first, _, last] = operands.as_ref() else {
            return None;
        };
        let (a, b) = affine_position(facts, first, position.value, 8)?;
        let (c, d) = affine_position(facts, last, position.value, 8)?;
        let first = (i64::try_from(a).ok()?, i64::try_from(b).ok()?);
        let count = (
            i64::try_from(a.checked_sub(c)?).ok()?,
            i64::try_from(b.checked_sub(d)?.checked_add(1)?).ok()?,
        );

        let next = definition(facts, tail.next())?;
        let Action::LibraryCall {
            template, operands, ..
        } = plan.blocks()[next as usize].action()
        else {
            return None;
        };
        if !matches!(template.primitive(), P::CompositePack(_))
            || operands.len() != fields.len()
            || uncopy(facts, *operands.first()?)? != append
            || !operands.iter().enumerate().all(|(slot, &id)| {
                slot == 0
                    || slot == position.field
                    || carrier_field(facts, tail.carrier(), id) == Some(slot)
            })
        {
            return None;
        }

        let append_site = definition(facts, append)?;
        let Action::LibraryCall { operands, .. } = plan.blocks()[append_site as usize].action()
        else {
            return None;
        };
        let selection = definition(facts, *operands.get(1)?)?;
        let backedge = straight_path(plan, continuing, Some(tail.latch()))?;
        if ![range_site, selection, append_site, next]
            .iter()
            .all(|site| backedge.contains(site))
        {
            return None;
        }
        // Other actions on these paths are just word copies, in-range checked
        // arithmetic, and observations of the admitted carrier. The exit
        // path still executes in the original plan after the bounded loop.
        let harmless = |site: u32| match plan.blocks()[site as usize].action() {
            Action::Scalar(Scalar::None) => true,
            Action::Scalar(Scalar::Copy { output, .. }) => {
                plan.values()[output.get() as usize].scalar_kind().is_some()
                    || *output == tail.next()
            }
            Action::Structural { source, output, .. } => {
                *source == tail.carrier() && carrier_field(facts, *source, *output).is_some()
            }
            Action::Scalar(Scalar::Primitive {
                op: NativeScalarOp::I64Add | NativeScalarOp::I64Sub | NativeScalarOp::I64Mul,
                ..
            }) => proven.get(site as usize).is_some_and(|proof| proof.arithmetic),
            _ => false,
        };
        if !prefix
            .iter()
            .copied()
            .all(|site| site == test || site == length_site || harmless(site))
            || !backedge.iter().copied().all(|site| {
                [range_site, selection, append_site, next].contains(&site) || harmless(site)
            })
        {
            return None;
        }
        Some(Self {
            position: lane(fields, position.field)?,
            limit: lane(fields, limit)?,
            initial: position.initial,
            increment: position.increment,
            first,
            count,
        })
    }

    /// Select consecutive initial copies that fit in one reversed word each.
    /// Compute the shortest valid seed for the entire group at once.
    fn initial_appends(self) -> Option<InitialAppends> {
        let mut copies = Vec::new();
        let mut minimum_seed_bytes = 0i64;
        let mut added_bytes = 0i64;
        let mut next_position = self.initial;
        let at_position = |(scale, bias): (i64, i64), position| {
            i64::try_from(i128::from(scale) * i128::from(position) + i128::from(bias)).ok()
        };
        for _ in 0..8 {
            let (Some(first), Some(count), Some(next)) = (
                at_position(self.first, next_position),
                at_position(self.count, next_position),
                next_position.checked_add(self.increment),
            ) else {
                break;
            };
            if !(1..=8).contains(&count)
                || first < count
                || first > PORTABLE_SELECTOR_INDEX_MAX as i64
            {
                break;
            }
            minimum_seed_bytes = minimum_seed_bytes.max(first - added_bytes);
            copies.push(KnownAppend {
                first, count, offset: added_bytes as i32, position: next_position, next_position: next,
            });
            added_bytes += count;
            next_position = next;
        }
        if copies.len() < 4 {
            return None;
        }

        // Later small copies can use their constant addresses too. Admit
        // only copies whose source already fits the group's seed bound.
        let mut following = Vec::new();
        let mut position = next_position;
        let mut offset = added_bytes;
        for _ in 0..4 {
            let (Some(first), Some(count), Some(next)) = (
                at_position(self.first, position),
                at_position(self.count, position),
                position.checked_add(self.increment),
            ) else {
                break;
            };
            if !(9..=16).contains(&count)
                || first < count
                || first > PORTABLE_SELECTOR_INDEX_MAX as i64
                || first - offset > minimum_seed_bytes
            {
                break;
            }
            following.push(KnownAppend {
                first,
                count,
                offset: offset as i32,
                position,
                next_position: next,
            });
            offset += count;
            position = next;
        }
        Some(InitialAppends {
            copies,
            minimum_seed_bytes,
            added_bytes,
            next_position,
            following,
        })
    }
}

impl Flow<'_, '_, '_> {
    pub(in super::super) fn advance_bounded_reverse_append(
        &mut self,
        iteration: u32,
        tail: &NativeTailLoop,
    ) -> Result<()> {
        let Some(append) = self.reverse_text.tail_buffer(iteration as usize) else {
            return Ok(());
        };
        let Some(range) = self.reverse_text.concat(append) else {
            return Ok(());
        };
        let Some(buffer) = self.reverse_text.in_place[append.get() as usize] else {
            return Ok(());
        };
        if !self.reverse_text.defers_range(range)
            || !self.reverse_text.borrowed_returns[iteration as usize]
        {
            return Ok(());
        }
        let Some(batch) =
            BoundedAppend::prove(self.facts, tail, append, range, &self.scalar_proofs)
        else {
            return Ok(());
        };

        let mut carrier = self.get(tail.carrier());
        let (length, position, limit) = (carrier[2], carrier[batch.position], carrier[batch.limit]);
        let data = self.body.b.use_var(buffer.data);
        let capacity = self.body.b.use_var(buffer.capacity);
        let half = self.body.b.ins().ushr_imm(capacity, 1);
        let fits = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, limit, half);
        let enough = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, limit, 8);
        let portable = self.body.b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            limit,
            PORTABLE_SELECTOR_INDEX_MAX as i64,
        );
        let available = self.body.b.ins().icmp_imm(IntCC::NotEqual, data, 0);
        let fitting = self.body.b.ins().band(fits, enough);
        let flat = self.body.b.ins().band(portable, available);
        let admitted = self.body.b.ins().band(fitting, flat);
        let head = self.body.b.create_block();
        let append = self.body.b.create_block();
        let done = self.body.b.create_block();
        for block in [head, done] {
            self.body.b.append_block_param(block, types::I64);
            self.body.b.append_block_param(block, types::I64);
        }
        let start = [length.into(), position.into()];
        if let Some(initial) = batch.initial_appends() {
            let check = self.body.b.create_block();
            let copy = self.body.b.create_block();
            self.body.b.ins().brif(admitted, check, &[], done, &start);
            self.body.b.switch_to_block(check);
            let final_copy = initial.copies.last().expect("at least four appends");
            // The seed length fits isize, and the offset adds at most 56
            // bytes. The ordinary loop runs if any initial copy could be
            // skipped by the exit test or could read beyond the seed.
            let before_last = self.body.b.ins().iadd_imm(length, i64::from(final_copy.offset));
            let all_needed = self
                .body
                .b
                .ins()
                .icmp(IntCC::UnsignedLessThan, before_last, limit);
            let source_fits = self.body.b.ins().icmp_imm(
                IntCC::UnsignedGreaterThanOrEqual,
                length,
                initial.minimum_seed_bytes,
            );
            let all_valid = self.body.b.ins().band(all_needed, source_fits);
            self.body.b.ins().brif(all_valid, copy, &[], head, &start);
            self.body.b.switch_to_block(copy);
            let (length, position) = self.emit_initial_appends(initial, data, length, limit, done);
            self.body
                .b
                .ins()
                .jump(head, &[length.into(), position.into()]);
        } else {
            self.body.b.ins().brif(admitted, head, &start, done, &start);
        }

        self.body.b.switch_to_block(head);
        let pair = self.body.b.block_params(head);
        let (length, position) = (pair[0], pair[1]);
        let finished = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, length, limit);
        self.body.b.ins().brif(
            finished,
            done,
            &[length.into(), position.into()],
            append,
            &[],
        );

        self.body.b.switch_to_block(append);
        let first = self.emit_affine_position(position, batch.first);
        let count = self.emit_affine_position(position, batch.count);
        let outside = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThan, first, length);
        self.body.reject(outside, self.body.failure);
        // Throughout the loop length < limit. The proved range has
        // 1 <= count <= first <= length, so both the append and its short
        // eight-byte store fit even when the last append crosses limit.
        let short = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, count, 8);
        self.copy_reverse_ascii(data, length, first, count, short);
        let length = self.body.b.ins().iadd(length, count);
        let position = self.body.b.ins().iadd_imm(position, batch.increment);
        self.body
            .b
            .ins()
            .jump(head, &[length.into(), position.into()]);

        self.body.b.switch_to_block(done);
        let pair = self.body.b.block_params(done);
        carrier[2] = pair[0];
        carrier[batch.position] = pair[1];
        self.write(tail.carrier(), &carrier)
    }

    fn emit_initial_appends(
        &mut self,
        initial: InitialAppends,
        data: Value,
        length: Value,
        limit: Value,
        done: cranelift_codegen::ir::Block,
    ) -> (Value, Value) {
        let endianness = self.body.module.isa().endianness();
        let b = &mut self.body.b;
        let destination = b.ins().iadd(data, length);
        let flags = MemFlags::new().with_notrap();
        for copy in initial.copies {
            // Use the narrowest native word that covers the appended bytes.
            // A wider read can overlap an earlier store outside the selected span.
            let (kind, bytes) = match copy.count {
                1 => (types::I8, 1),
                2 => (types::I16, 2),
                3..=4 => (types::I32, 4),
                5..=8 => (types::I64, 8),
                _ => unreachable!("admitted short reverse append"),
            };
            let source = b.ins().iadd_imm(data, (copy.first - bytes).max(0));
            let word = b.ins().load(kind, flags, source, 0);
            let reversed = if bytes == 1 { word } else { b.ins().bswap(word) };
            let shift = 8 * (bytes - copy.first).max(0);
            let word = if shift == 0 {
                reversed
            } else if endianness == Endianness::Little {
                b.ins().ushr_imm(reversed, shift)
            } else {
                b.ins().ishl_imm(reversed, shift)
            };
            b.ins().store(flags, word, destination, copy.offset);
        }
        let mut added = initial.added_bytes;
        let mut next_position = initial.next_position;
        for append in initial.following {
            let at_length = b.ins().iadd_imm(length, i64::from(append.offset));
            let finished = b
                .ins()
                .icmp(IntCC::UnsignedGreaterThanOrEqual, at_length, limit);
            let position = b.ins().iconst(types::I64, append.position);
            let copy = b.create_block();
            b.ins().brif(
                finished,
                done,
                &[at_length.into(), position.into()],
                copy,
                &[],
            );
            b.switch_to_block(copy);
            // Count is 9..=16; the overlapping stores agree on every byte.
            for (source, offset) in [
                (append.first - 8, append.offset),
                (
                    append.first - append.count,
                    append.offset + append.count as i32 - 8,
                ),
            ] {
                let address = b.ins().iadd_imm(data, source);
                let word = b.ins().load(types::I64, flags, address, 0);
                let word = b.ins().bswap(word);
                b.ins().store(flags, word, destination, offset);
            }
            added += append.count;
            next_position = append.next_position;
        }
        let length = b.ins().iadd_imm(length, added);
        let position = b.ins().iconst(types::I64, next_position);
        (length, position)
    }

    fn emit_affine_position(&mut self, position: Value, (scale, bias): (i64, i64)) -> Value {
        let scaled = self.body.b.ins().imul_imm(position, scale);
        self.body.b.ins().iadd_imm(scaled, bias)
    }
}
