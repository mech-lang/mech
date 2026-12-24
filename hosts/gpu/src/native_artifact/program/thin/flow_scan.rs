//! Elide two kinds of repeated work in filtered comprehensions.
use super::{
    Action, End, Flow, Helper, Id, IntCC, Loop, MemFlags, NativeScalarOp as Op, P, Read, Result, S,
    Scalar, Source, StackSlot, StackSlotData, StackSlotKind, Term, Value, ValueData, types,
    word_set,
};
use crate::native_artifact::program::prepare::collection_reductions::{after, generator};
use cranelift_codegen::ir::InstBuilder;

// An immutable set that is queried from a comprehension gets a small
// direct-address prefix. Larger keys still use the ordinary ordered search.
const PREFIX: i64 = 512;

impl Flow<'_, '_, '_> {
    pub(super) fn index_small_sets(&mut self, stack: u64) {
        let mut bytes = (stack / 64).min(512);
        for c in self.plan.collections() {
            let set = c.output();
            if bytes < (PREFIX / 8) as u64
                || !word_set(self.schema(set).body())
                || self.buffers[set.get() as usize].is_none()
                || self.lengths[set.get() as usize]
                || self.first_elements[set.get() as usize].is_some()
                || self.pair_indices.discarded(set)
                || self.pair_text.discards(set)
                || self.builds_canonical_set(c.generators())
                || !self.facts.definition_sites(set.get()).is_ok_and(|sites| {
                    sites
                        .iter()
                        .all(|d| d.site() == Some(c.begin()) || d.site() == Some(c.finish()))
                })
            {
                continue;
            }
            let Ok(reads) = self.facts.read_roles(set) else {
                continue;
            };
            let mut queried = false;
            for read in reads {
                let Read::Action(at) = read else { continue };
                let block = &self.plan.blocks()[*at as usize];
                if let Action::LibraryCall {
                    template, operands, ..
                } = block.action()
                    && matches!(template.primitive(), P::SetContains | P::SetNotContains)
                    && operands.get(1) == Some(&set)
                {
                    if self.facts.strictly_dominates(c.finish(), *at) != Ok(true) {
                        queried = false;
                        break;
                    }
                    queried |= block.iteration() != c.parent();
                }
            }
            if queried {
                let slot = self.body.b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    (PREFIX / 8) as u32,
                    3,
                ));
                self.set_prefixes[set.get() as usize] = Some(slot);
                bytes -= (PREFIX / 8) as u64;
            }
        }
    }

    fn bit_location(&mut self, base: Value, member: Value) -> (Value, Value) {
        let group = self.body.b.ins().ushr_imm(member, 6);
        let offset = self.body.b.ins().ishl_imm(group, 3);
        let ptr = self.body.b.ins().iadd(base, offset);
        let one = self.iconst(1);
        let mask = self.body.b.ins().ishl(one, member);
        (ptr, mask)
    }

    pub(super) fn build_set_prefix(&mut self, slot: StackSlot, handle: Value) -> Result<()> {
        let data = self.body.handle(Helper::Data, &[handle])?;
        let n = self.body.raw(Helper::Length, &[handle])?;
        let zero = self.iconst(0);
        let base = self.body.b.ins().stack_addr(types::I64, slot, 0);
        for i in 0..PREFIX / 64 {
            self.body
                .b
                .ins()
                .store(MemFlags::new(), zero, base, (8 * i) as i32);
        }
        self.graph_scan(zero, n, [], |f, i, []| {
            let v = f.native_word_at(data, i);
            let fits = f.body.b.ins().icmp_imm(IntCC::UnsignedLessThan, v, PREFIX);
            f.graph_if(
                fits,
                |f| {
                    let (addr, mask) = f.bit_location(base, v);
                    let old = f.body.b.ins().load(types::I64, MemFlags::new(), addr, 0);
                    let new = f.body.b.ins().bor(old, mask);
                    f.body.b.ins().store(MemFlags::new(), new, addr, 0);
                    Ok([])
                },
                |_| Ok([]),
            )
        })?;
        Ok(())
    }

    pub(super) fn query_words(&mut self, set: Id, member: Value) -> Result<Value> {
        let search = |f: &mut Self| {
            let handle = f.word(set)?;
            let length = f.buffer_length(set, handle)?;
            let data = f.body.handle(Helper::Data, &[handle])?;
            Ok([f.body.set_contains(data, length, member)])
        };
        let Some(slot) = self.set_prefixes[set.get() as usize] else {
            return Ok(search(self)?[0]);
        };
        let fits = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, member, PREFIX);
        Ok(self.graph_if(
            fits,
            |f| {
                let base = f.body.b.ins().stack_addr(types::I64, slot, 0);
                let (addr, mask) = f.bit_location(base, member);
                let word = f.body.b.ins().load(types::I64, MemFlags::new(), addr, 0);
                let bit = f.body.b.ins().band(word, mask);
                let yes = f.body.b.ins().icmp_imm(IntCC::NotEqual, bit, 0);
                Ok([f.body.b.ins().uextend(types::I64, yes)])
            },
            search,
        )?[0])
    }
}

// Recognize a grapheme identity row followed by enumerate and a literal
// equality filter. A successful ASCII check proves byte and grapheme
// positions agree. The ordinary loop still handles Unicode and CRLF.
pub(super) struct Positions {
    input: Id,
    ordinal: Id,
    byte: u8,
    body: Vec<u32>,
    exit: u32,
}

fn positions(f: &Flow<'_, '_, '_>, ci: u32) -> Option<Positions> {
    let p = f.plan;
    let c = &p.collections()[ci as usize];
    let (_, chars) = generator(p, ci)?;
    let Source::Value(input) = *chars.source() else {
        return None;
    };
    let at = |s: u32| p.blocks()[s as usize].action();
    if f.schema(input).body() != &S::String
        || after(p, c.begin())? != chars.initialize()
        || after(p, chars.body())? != c.push()
        || !matches!(at(c.push()),Action::CollectionPush{value,..} if *value==chars.element()?)
    {
        return None;
    }
    let len = after(p, c.finish())?;
    let Action::LibraryCall {
        template,
        operands,
        output: n,
    } = at(len)
    else {
        return None;
    };
    if template.primitive() != P::SequenceLength || operands.as_ref() != [c.output()] {
        return None;
    }
    let range = after(p, len)?;
    let Action::LibraryCall {
        template,
        operands,
        output: indices,
    } = at(range)
    else {
        return None;
    };
    let &[zero, limit] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != P::RangeInclusive
        || limit != *n
        || !matches!(f.constant(zero), Some(ValueData::U64(0)))
    {
        return None;
    }
    let Action::Initialize { iteration: id } = at(after(p, range)?) else {
        return None;
    };
    let Loop::Collection(g) = &p.iterations()[*id as usize] else {
        return None;
    };
    let ordinal = g.element()?;
    let filter = after(p, g.body())?;
    let Action::Scalar(Scalar::Primitive {
        op: Op::U64Gt,
        operands,
        output: ok,
    }) = at(filter)
    else {
        return None;
    };
    let branch = |s: u32, flag: Id| match p.blocks()[s as usize].terminator() {
        Term::Scalar(End::Branch { condition, yes, no })
            if condition == flag && no == g.latch() =>
        {
            Some(yes)
        }
        _ => None,
    };
    if !matches!(g.source(),Source::Value(v) if v==indices)
        || operands.as_ref() != [ordinal, zero]
        || f.facts.read_roles(*indices).ok()? != [Read::CollectionSource(*id)]
        || f.facts.read_roles(*n).ok()? != [Read::Action(range)]
    {
        return None;
    }
    let yes = branch(filter, *ok)?;
    if !matches!(at(yes), Action::Scalar(Scalar::None)) {
        return None;
    }
    let access = after(p, yes)?;
    let Action::LibraryCall {
        template,
        operands,
        output: glyph,
    } = at(access)
    else {
        return None;
    };
    if template.primitive() != P::MatrixScalarAccess
        || operands.as_ref() != [c.output(), ordinal]
        || !matches!(f.facts.read_roles(c.output()).ok()?, [Read::Action(a),Read::Action(b)]
            if (*a==len && *b==access)||(*a==access && *b==len))
    {
        return None;
    }
    let test = after(p, access)?;
    let Action::LibraryCall {
        template,
        operands,
        output: eq,
    } = at(test)
    else {
        return None;
    };
    if template.primitive() != P::StringEqual
        || operands[0] != *glyph
        || f.facts.read_roles(*glyph).ok()? != [Read::Action(test)]
    {
        return None;
    }
    let ValueData::String(literal) = f.constant(operands[1])? else {
        return None;
    };
    let &[byte] = literal.as_bytes() else {
        return None;
    };
    let mut site = branch(test, *eq)?;
    let mut body = vec![];
    let parent = &p.collections()[g.collection() as usize];
    if !word_set(f.schema(parent.output()).body())
        || f.seen_sets.collecting(parent.output()).is_some()
        || f.full_row_writes[g.collection() as usize].is_some()
        || f.lengths[parent.output().get() as usize]
    {
        return None;
    }
    loop {
        if body.len() >= 16 || p.blocks()[site as usize].iteration() != Some(*id) {
            return None;
        }
        body.push(site);
        match at(site) {
            Action::CollectionPush { collection, .. }
                if *collection == g.collection() && after(p, site)? == g.latch() =>
            {
                break;
            }
            Action::Scalar(Scalar::None | Scalar::Primitive { .. }) => site = after(p, site)?,
            _ => return None,
        }
    }
    Some(Positions {
        input,
        ordinal,
        byte,
        body,
        exit: g.exit(),
    })
}

pub(super) fn prepare(f: &Flow<'_, '_, '_>) -> Vec<Option<Positions>> {
    let mut sites: Vec<_> = f.plan.blocks().iter().map(|_| None).collect();
    if cfg!(feature = "thin-general") {
        return sites;
    }
    for (ci, c) in f.plan.collections().iter().enumerate() {
        sites[c.begin() as usize] = positions(f, ci as u32);
    }
    sites
}

impl Positions {
    pub(super) fn emit(&self, f: &mut Flow<'_, '_, '_>) -> Result<()> {
        let source = f.get(self.input);
        let data = f.call("mech_thin_flow_ascii_graphemes", &source)?;
        let fallback = f.graph_block(0);
        let supported = f.body.b.ins().icmp_imm(IntCC::NotEqual, data, 0);
        f.graph_guard(supported, fallback);
        let zero = f.iconst(0);
        f.graph_scan(zero, source[2], [], |f, i, []| {
            let addr = f.body.b.ins().iadd(data, i);
            let byte = f.body.b.ins().load(types::I8, MemFlags::trusted(), addr, 0);
            let hit = f
                .body
                .b
                .ins()
                .icmp_imm(IntCC::Equal, byte, self.byte as i64);
            f.graph_if(
                hit,
                |f| {
                    let pos = f.body.b.ins().iadd_imm(i, 1);
                    f.write(self.ordinal, &[pos])?;
                    for &site in &self.body {
                        let block = &f.plan.blocks()[site as usize];
                        f.action(
                            block.action(),
                            block.iteration(),
                            None,
                            f.scalar_proofs[site as usize],
                        )?;
                    }
                    Ok([])
                },
                |_| Ok([]),
            )
        })?;
        f.graph_jump(f.blocks[self.exit as usize], &[]);
        f.body.b.switch_to_block(fallback);
        Ok(())
    }
}

impl Flow<'_, '_, '_> {
    // In a flat map the last generator can contribute its entire row.
    // Require the exact element -> push -> latch path. An intervening
    // guard, conversion or checked operation must still run per element.
    pub(super) fn appends_row(&self, iteration: u32, source: Id) -> bool {
        let p = self.plan;
        let Loop::Collection(g) = &p.iterations()[iteration as usize] else {
            return false;
        };
        let ci = g.collection();
        let c = &p.collections()[ci as usize];
        let row = c.output();
        let i = row.get() as usize;
        let src = source.get() as usize;
        c.generators().len() > 1
            && c.generators().last() == Some(&iteration)
            && matches!(c.result(), super::NativeCollectionResult::Materialized)
            && matches!(p.blocks()[g.body() as usize].action(),
                Action::CollectionElement { iteration: id } if *id == iteration)
            && after(p, g.body()) == Some(c.push())
            && matches!(p.blocks()[c.push() as usize].action(),
                Action::CollectionPush { collection, value }
                    if *collection == ci && Some(*value) == g.element())
            && after(p, c.push()) == Some(g.latch())
            && super::wide::is_flat_word_matrix(self.schema(source).body(), &super::U64)
            && super::unrestricted_row(self.schema(row), super::CountKeyKind::U64)
            && self.stable_word_views[src].is_none()
            && !self.ascii_byte_rows[src]
            && !self.private_rows.has_view(source)
            && self.buffers[i].is_some()
            && !self.lengths[i]
            && self.first_elements[i].is_none()
            && self.sum_overflow[i].is_none()
            && self.full_row_writes[ci as usize].is_none()
            && self.row_batches[ci as usize].is_none()
            && self.matrix_blocks[ci as usize].is_none()
            && self.seen_sets.collecting(row).is_none()
            && !self.pair_indices.discarded(row)
            && !self.pair_text.discards(row)
    }

    // A scalar lookup and yield at the innermost level of a product can
    // append a whole string at once, without clearing the earlier rows.
    pub(super) fn mapped_text(&self, iteration: u32) -> Option<Id> {
        let p = self.plan;
        let Loop::Collection(g) = &p.iterations()[iteration as usize] else {
            return None;
        };
        let ci = g.collection();
        let c = &p.collections()[ci as usize];
        let (source, map) = super::string_word_lookup(p, ci, g)?;
        let row = c.output();
        let index = row.get() as usize;
        (c.generators().last() == Some(&iteration)
            && matches!(c.result(), super::NativeCollectionResult::Materialized)
            && after(p, c.push())? == g.latch()
            && self.schema(source).body() == &S::String
            && matches!(
                super::maps::payload(self.schema(map).body()),
                Some(super::maps::Payload::Words(1))
            )
            && super::unrestricted_row(self.schema(row), super::CountKeyKind::U64)
            && self.buffers[index].is_some()
            && !self.lengths[index]
            && self.first_elements[index].is_none()
            && self.sum_overflow[index].is_none()
            && self.full_row_writes[ci as usize].is_none()
            && self.row_batches[ci as usize].is_none()
            && self.matrix_blocks[ci as usize].is_none()
            && self.seen_sets.collecting(row).is_none()
            && !self.pair_indices.discarded(row)
            && !self.pair_text.discards(row))
        .then_some(map)
    }
}
