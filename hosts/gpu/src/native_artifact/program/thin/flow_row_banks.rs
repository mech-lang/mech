//! Keep a private, changing row as a pointer and an extent across a fold.
//! An update must be a full map of the old row followed by a short append.
//! Only direct generators can observe the row, including after loop exit.
//! The inactive bank is write-only, so growth never has to copy live data.
use super::{
    Action, Flow, Helper, Id, IntCC, Loop, MemFlags, NativeStructuralStep as Field, P, Read, Result, S,
    Scalar, Source, Value, Variable, carriers, inline_suffix, types, width,
};
use crate::native_artifact::program::prepare::collection_reductions::after;
use cranelift_codegen::ir::{InstBuilder, StackSlot, StackSlotData, StackSlotKind};

#[derive(Clone, Copy)]
struct Row {
    data: Variable,
    count: Variable,
    capacity: Variable,
    spare: Variable,
    spare_capacity: Variable,
    slots: [StackSlot; 2],
    output: Id,
    lanes: i64,
    extra: i64,
}

#[derive(Default)]
pub(super) struct Banks {
    roots: Vec<Option<(usize, Row)>>,
    readers: Vec<Option<Row>>,
    writers: Vec<Option<Row>>,
    appends: Vec<Option<Row>>,
}

struct Proof {
    field: usize,
    output: Id,
    readers: Vec<u32>,
    maps: Vec<u32>,
    lanes: i64,
    extra: i64,
}

impl Proof {
    fn derive(
        flow: &Flow<'_, '_, '_>,
        suffixes: &inline_suffix::Suffixes,
        owner: u32,
        published: Option<Id>,
    ) -> Option<Self> {
        let facts = flow.facts;
        let plan = flow.plan;
        let Loop::Tail(tail) = &plan.iterations()[owner as usize] else { return None };
        if tail.parent().is_some() {
            return None;
        }
        let (field, output) = carriers::rotating_sources(facts, owner)
            .into_iter()
            .enumerate()
            .find_map(|(i, id)| id.map(|id| (i, id)))?;
        flow.rotating_buffers[output.get() as usize]?;
        let handle = flow.buffers[output.get() as usize]?;
        if flow.buffers.iter().filter(|&&h| h == Some(handle)).count() != 1 {
            return None;
        }
        let [def] = facts.definition_sites(output.get()).ok()? else { return None };
        let concat = def.site()?;
        let action = |site: u32| plan.blocks()[site as usize].action();
        let Action::LibraryCall { template, operands, .. } = action(concat) else { return None };
        if !matches!(template.primitive(), P::MatrixHorizontal(_)) {
            return None;
        }
        let &[prefix, ref suffix @ ..] = operands.as_ref() else { return None };
        let maps = flow.can_take_prefix(prefix, output)?;
        let lanes = flow.buffer_lanes(output).ok()?;
        let extra = if let Some(words) = suffixes.words(concat) {
            words
        } else {
            let mut words = 0usize;
            for &item in suffix {
                if matches!(flow.schema(item).body(), S::Matrix { .. }) {
                    return None;
                }
                words = words.checked_add(width(flow.schema(item).body()).ok()?)?;
            }
            words
        };
        let extra = i64::try_from(extra).ok()?;
        if !(1..=16).contains(&extra) || extra % lanes != 0 || maps.is_empty() {
            return None;
        }
        // Every write reaches the same append without entering another
        // map. The only nested loop allowed here is the elided suffix.
        for &m in &maps {
            let c = &plan.collections()[m as usize];
            let &[i] = c.generators() else { return None };
            let Loop::Collection(g) = &plan.iterations()[i as usize] else { return None };
            let Source::Value(row) = g.source() else { return None };
            if !super::shapes::single_dynamic_row(facts, m)
                || !carriers::unchanged_field(facts, tail.carrier(), field, *row)
                || g.parent() != Some(owner)
                || flow.buffer_lanes(c.output()).ok()? != lanes
                || flow.stable_word_views[c.output().get() as usize].is_some()
            {
                return None;
            }
            let mut at = after(plan, c.finish())?;
            for _ in 0..32 {
                if at == concat {
                    break;
                }
                match action(at) {
                    Action::Scalar(_)
                    | Action::LibraryCall { .. }
                    | Action::CollectionBegin { .. }
                    | Action::CollectionFinish { .. } => at = after(plan, at)?,
                    Action::Initialize { iteration } if suffixes.skipped(*iteration) => {
                        let Loop::Collection(skip) = &plan.iterations()[*iteration as usize] else {
                            return None;
                        };
                        at = after(plan, skip.exit())?;
                    }
                    _ => return None,
                }
            }
            if at != concat {
                return None;
            }
        }
        // The active bank changes exactly once on a changing backedge.
        // An unchanged backedge leaves both the phase and the extent alone.
        let packed = |site: u32, value: Id| -> Option<()> {
            let Action::LibraryCall { template, operands, output: pack } = action(site) else { return None };
            let copy = after(plan, site)?;
            if !matches!(template.primitive(), P::CompositePack(_))
                || operands.get(field) != Some(&value)
                || operands.iter().filter(|&&id| id == value).count() != 1
                || facts.read_roles(*pack).ok()? != [Read::Action(copy)]
                || !matches!(action(copy),Action::Scalar(Scalar::Copy{source,output}) if source==pack && *output==tail.next())
                || after(plan, copy)? != tail.latch()
            {
                return None;
            }
            Some(())
        };
        let [Read::Action(pack)] = facts.read_roles(output).ok()? else { return None };
        packed(*pack, output)?;
        let mut at = after(plan, concat)?;
        for _ in 0..16 {
            if at == *pack {
                break;
            }
            if !matches!(action(at), Action::Scalar(Scalar::Primitive { .. })) {
                return None;
            }
            at = after(plan, at)?;
        }
        if at != *pack || facts.read_roles(tail.next()).ok()? != [Read::LoopNext(owner)] {
            return None;
        }
        let mut readers = Vec::new();
        let mut returns_row = false;
        for &read in facts.read_roles(tail.carrier()).ok()? {
            let Read::Action(site) = read else { return None };
            let Action::Structural { source, path, output: row, .. } = action(site) else { return None };
            let [Field::TupleItem { ordinal }] = path.as_ref() else { return None };
            if *source != tail.carrier() {
                return None;
            }
            if *ordinal as usize != field {
                continue;
            }
            let [_] = facts.definition_sites(row.get()).ok()? else { return None };
            for &use_ in facts.read_roles(*row).ok()? {
                match use_ {
                    Read::CollectionSource(i) => readers.push(i),
                    Read::Action(s) if matches!(action(s),Action::Scalar(Scalar::Copy{source,output}) if source==row && *output==tail.returned()) =>
                    {
                        if plan.blocks()[s as usize].terminator()
                            != super::Term::Scalar(super::End::Jump(tail.finish()))
                        {
                            return None;
                        }
                        returns_row = true;
                    }
                    Read::Action(s) => packed(s, *row)?,
                    _ => return None,
                }
            }
        }
        if returns_row {
            let [_] = facts.definition_sites(tail.returned().get()).ok()? else { return None };
            let [_] = facts.definition_sites(tail.result().get()).ok()? else { return None };
            if !matches!(action(tail.exit()), Action::Scalar(Scalar::Copy{source,output}) if *source==tail.returned() && *output==tail.result())
                || facts
                    .read_roles(tail.returned())
                    .ok()?
                    .iter()
                    .any(|r| *r != Read::LoopReturned(owner) && *r != Read::Action(tail.exit()))
            {
                return None;
            }
            // Named outputs in a plan are not all published by the thin
            // entry. Only its selected return and the effect ports escape.
            for &use_ in facts.read_roles(tail.result()).ok()? {
                if matches!(use_, Read::Output(_)) && published != Some(tail.result()) {
                    continue;
                }
                let Read::CollectionSource(i) = use_ else { return None };
                readers.push(i);
            }
        }
        for &i in &readers {
            let Loop::Collection(g) = &plan.iterations()[i as usize] else { return None };
            let Source::Value(row) = g.source() else { return None };
            if !flow.direct_row_source(i)
                || !flow.has_stable_word_source(i, *row)
                || flow.buffer_lanes(*row).ok()? != lanes
                || g.parent() != if *row == tail.result() { None } else { Some(owner) }
            {
                return None;
            }
        }
        if maps.iter().any(|&m| !readers.contains(&plan.collections()[m as usize].generators()[0])) {
            return None;
        }
        Some(Self { field, output, readers, maps, lanes, extra })
    }
}

const INITIAL: i64 = 64;
impl Banks {
    pub(super) fn reserve(
        flow: &mut Flow<'_, '_, '_>,
        suffixes: &inline_suffix::Suffixes,
        budget: u64,
        published: Option<Id>,
    ) -> Self {
        let plan = flow.plan;
        let mut banks = Self {
            roots: vec![None; plan.iterations().len()],
            readers: vec![None; plan.iterations().len()],
            writers: vec![None; plan.collections().len()],
            appends: vec![None; plan.values().len()],
        };
        let mut remaining = (budget / 8).min(4096);
        for i in 0..plan.iterations().len() {
            if remaining < (INITIAL * 16) as u64 {
                break;
            }
            let Some(p) = Proof::derive(flow, suffixes, i as u32, published) else { continue };
            if p.readers.iter().any(|&r| banks.readers[r as usize].is_some()) {
                continue;
            }
            let b = &mut flow.body.b;
            let slots = std::array::from_fn(|_| {
                b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    (INITIAL * 8) as u32,
                    3,
                ))
            });
            remaining -= (INITIAL * 16) as u64;
            let mut var = || b.declare_var(types::I64);
            let row = Row {
                data: var(),
                count: var(),
                capacity: var(),
                spare: var(),
                spare_capacity: var(),
                slots,
                output: p.output,
                lanes: p.lanes,
                extra: p.extra,
            };
            banks.roots[i] = Some((p.field, row));
            for read in p.readers {
                banks.readers[read as usize] = Some(row)
            }
            for map in p.maps {
                banks.writers[map as usize] = Some(row)
            }
            banks.appends[p.output.get() as usize] = Some(row);
        }
        banks
    }
}

impl Flow<'_, '_, '_> {
    pub(super) fn start_banks(&mut self, iteration: u32, carrier: Id) -> Result<()> {
        let Some((field, row)) = self.row_banks.roots[iteration as usize] else { return Ok(()) };
        let handle = self.get(carrier)[field];
        let words = self.body.raw(Helper::Length, &[handle])?;
        let seed = self.body.handle(Helper::Data, &[handle])?;
        let b = &mut self.body.b;
        let length = b.ins().udiv_imm(words, row.lanes);
        let empty = b.ins().icmp_imm(IntCC::Equal, words, 0);
        let [a, spare] = row.slots.map(|s| b.ins().stack_addr(types::I64, s, 0));
        let data = b.ins().select(empty, a, seed);
        let initial = b.ins().iconst(types::I64, INITIAL);
        let capacity = b.ins().select(empty, initial, words);
        b.def_var(row.data, data);
        b.def_var(row.count, length);
        b.def_var(row.capacity, capacity);
        b.def_var(row.spare, spare);
        b.def_var(row.spare_capacity, initial);
        Ok(())
    }

    pub(super) fn bank_source(&mut self, i: u32) -> Option<(Value, Value)> {
        let row = self.row_banks.readers[i as usize]?;
        Some((self.body.b.use_var(row.data), self.body.b.use_var(row.count)))
    }

    pub(super) fn bank_target(&mut self, c: u32, count: Value) -> Result<Option<Value>> {
        let Some(row) = self.row_banks.writers[c as usize] else { return Ok(None) };
        let b = &mut self.body.b;
        let old = b.use_var(row.spare_capacity);
        let size = b.ins().imul_imm(count, row.lanes);
        let needed = b.ins().iadd_imm(size, row.extra);
        let grow = b.ins().icmp(IntCC::UnsignedGreaterThan, needed, old);
        let resize = b.create_block();
        let ready = b.create_block();
        b.ins().brif(grow, resize, &[], ready, &[]);
        b.switch_to_block(resize);
        let doubled = b.ins().iadd(old, old);
        let larger = b.ins().umax(needed, doubled);
        let fits = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, larger, isize::MAX as i64 / 8);
        let target = b.ins().select(fits, larger, needed);
        // Host storage owns any allocation exceeding the inline capacity.
        // Only the other, currently inactive, private handle can be resized.
        let handle = self.buffer(row.output)?;
        let status = self.call("mech_thin_flow_resize_words", &[handle, target])?;
        self.check_status(status);
        let ptr = self.body.handle(Helper::DataMut, &[handle])?;
        let b = &mut self.body.b;
        b.def_var(row.spare, ptr);
        b.def_var(row.spare_capacity, target);
        b.ins().jump(ready, &[]);
        b.switch_to_block(ready);
        Ok(Some(b.use_var(row.spare)))
    }

    pub(super) fn bank_append(&mut self, output: Id, cells: &[Value], guard: Option<Value>) -> Result<bool> {
        let Some(row) = self.row_banks.appends[output.get() as usize] else { return Ok(false) };
        if cells.len() as i64 != row.extra {
            return Err(super::backend("thin append width differs"));
        }
        let handle = self.buffer(output)?;
        let b = &mut self.body.b;
        let old = b.use_var(row.data);
        let spare = b.use_var(row.spare);
        let cap = b.use_var(row.capacity);
        let room = b.use_var(row.spare_capacity);
        let count = b.use_var(row.count);
        let offset = b.ins().imul_imm(count, row.lanes * 8);
        let dst = b.ins().iadd(spare, offset);
        // Space for the entire suffix was reserved before the map. A false
        // guard leaves these words beyond the new logical end of the row.
        for (i, &cell) in cells.iter().enumerate() {
            b.ins().store(MemFlags::new(), cell, dst, (i * 8) as i32);
        }
        let end = b.ins().iadd_imm(count, row.extra / row.lanes);
        let end = guard.map_or(end, |test| b.ins().select(test, end, count));
        b.def_var(row.count, end);
        b.def_var(row.data, spare);
        b.def_var(row.capacity, room);
        b.def_var(row.spare, old);
        b.def_var(row.spare_capacity, cap);
        self.write(output, &[handle])?;
        Ok(true)
    }
}

// Stage small tuples in a bounded stack block. Collecting a filtered row
// of records from lines has no exact trip count, so flush whole blocks to
// the ordinary growing row and publish the partial block at the end.
#[derive(Clone, Copy)]
pub(super) struct Batch {
    slot: StackSlot,
    pub(super) used: Variable,
    words: i64,
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_row_batches(&mut self, budget: u64) {
        let mut remaining = (budget / 16).min(2048);
        for (m, c) in self.plan.collections().iter().enumerate() {
            if remaining < 256 {
                break;
            }
            let [i, rest @ ..] = c.generators() else { continue };
            let Loop::Collection(g) = &self.plan.iterations()[*i as usize] else { continue };
            let row = c.output();
            let line_records = rest.is_empty() && g.parent().is_none()
                && matches!(g.source(), Source::Value(input) if super::lines(self.schema(*input).body()));
            // One lexical builder spans every inner generator. A filtered
            // product of ranges or word rows can use the same staging buffer
            // as a line parser. Flush once at the outer collection finish.
            let product = !rest.is_empty() && matches!(g.source(), Source::U64Range(_))
                && matches!(self.schema(row).body(), S::Matrix { element, .. }
                    if matches!(element.as_ref(), S::Tuple(fields) if fields.iter().all(|field| field == &super::U64)))
                && matches!(c.result(), super::NativeCollectionResult::Materialized)
                && rest.iter().all(|&id| matches!(&self.plan.iterations()[id as usize],
                    Loop::Collection(inner) if inner.collection() as usize == m
                        && match inner.source() {
                            Source::U64Range(_) => true,
                            Source::Value(v) => super::aggregate_buffer(self.schema(*v).body()),
                        }));
            // A filtered scalar range also benefits from a bounded batch:
            // its final length is not known before the guard runs.
            let scalar_range = rest.is_empty() && g.parent().is_none()
                && matches!(g.source(), Source::U64Range(_))
                && super::wide::is_flat_word_matrix(self.schema(row).body(), &super::U64)
                && matches!(c.result(), super::NativeCollectionResult::Materialized)
                && self.uniform_words[*i as usize].is_none()
                && !self.lengths[row.get() as usize]
                && self.first_elements[row.get() as usize].is_none()
                && self.sum_overflow[row.get() as usize].is_none();
            if !(line_records || product || scalar_range)
                || c.kind() != mech_engine::ComprehensionKind::Matrix
                || !super::shapes::single_dynamic_row(self.facts, m as u32)
                || (!scalar_range && !super::aggregate_buffer(self.schema(row).body()))
                || self.buffers[row.get() as usize].is_none()
                || self.full_row_writes[m].is_some()
                || self.seen_sets.collecting(row).is_some()
                || self.pair_text.inputs[*i as usize].is_some()
                || self.pair_indices.view(row).is_some()
                || self.pair_text.discards(row)
                || self.pair_text.prebuilds(row)
                || !matches!(self.plan.blocks()[c.push() as usize].action(), Action::CollectionPush{collection,..} if *collection as usize==m)
            {
                continue;
            }
            let Ok(lanes @ 1..=8) = self.buffer_lanes(row) else { continue };
            if lanes == 1 && !scalar_range { continue; }
            // Leave room for inner products even when earlier builders
            // also qualify. Never exceed the shared stack allowance.
            let bytes = remaining.min(if product || scalar_range { 320 } else { 1024 });
            let words = (bytes / 8) as i64 / lanes * lanes;
            let slot = self.body.b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                (words * 8) as u32,
                3,
            ));
            let used = self.body.b.declare_var(types::I64);
            self.row_batches[m] = Some(Batch { slot, used, words });
            remaining -= bytes;
        }
    }

    /// A final guard on the generator's own ordinal can advance the batch
    /// cursor conditionally. A rejected ordinal occupies only the unused
    /// slot and is overwritten by the next iteration. Never speculate a
    /// subscript, a checked operation or another effect across the guard.
    pub(super) fn predicated_push(&mut self, condition: Value, yes: u32, no: u32) -> Result<bool> {
        let block = &self.plan.blocks()[yes as usize];
        let Some(iteration) = block.iteration() else { return Ok(false) };
        let Loop::Collection(g) = &self.plan.iterations()[iteration as usize] else { return Ok(false) };
        let c = &self.plan.collections()[g.collection() as usize];
        let Some(batch) = self.row_batches[g.collection() as usize] else { return Ok(false) };
        let Some(ordinal) = g.element() else { return Ok(false) };
        if !matches!(g.source(), Source::U64Range(_))
            || !matches!(block.action(), Action::Scalar(Scalar::None))
            || after(self.plan, yes) != Some(c.push())
            || after(self.plan, c.push()) != Some(no)
            || no != g.latch()
            || !matches!(self.plan.blocks()[c.push() as usize].action(),
                Action::CollectionPush { collection, value }
                    if *collection == g.collection() && *value == ordinal)
            || !super::wide::is_flat_word_matrix(self.schema(c.output()).body(), &super::U64)
        {
            return Ok(false);
        }
        let word = self.word(ordinal)?;
        self.batch_cell(batch, c.output(), &[word], Some(condition))?;
        self.body.b.ins().jump(self.blocks[no as usize], &[]);
        Ok(true)
    }

    pub(super) fn batch_cell(
        &mut self, batch: Batch, row: Id, lanes: &[Value], condition: Option<Value>,
    ) -> Result<()> {
        let b = &mut self.body.b;
        let used = b.use_var(batch.used);
        let offset = b.ins().ishl_imm(used, 3);
        let start = b.ins().stack_addr(types::I64, batch.slot, 0);
        let ptr = b.ins().iadd(start, offset);
        for (i, &value) in lanes.iter().enumerate() {
            b.ins().store(MemFlags::new(), value, ptr, (i * 8) as i32);
        }
        let next = b.ins().iadd_imm(used, lanes.len() as i64);
        let next = if let Some(flag) = condition {
            b.ins().select(flag, next, used)
        } else {
            next
        };
        b.def_var(batch.used, next);
        let full = b.ins().icmp_imm(IntCC::Equal, next, batch.words);
        let send = b.create_block();
        let done = b.create_block();
        b.ins().brif(full, send, &[], done, &[]);
        b.switch_to_block(send);
        self.flush_batch(batch, row)?;
        let zero = self.iconst(0);
        self.body.b.def_var(batch.used, zero);
        self.body.b.ins().jump(done, &[]);
        self.body.b.switch_to_block(done);
        Ok(())
    }

    pub(super) fn flush_batch(&mut self, batch: Batch, row: Id) -> Result<()> {
        let data = self.body.b.ins().stack_addr(types::I64, batch.slot, 0);
        let len = self.body.b.use_var(batch.used);
        let status = self.push_span(row, data, len)?;
        self.check_status(status);
        Ok(())
    }
}
