//! Append private scalar string selections without constructing a span per item.
#[path = "flow_join_batches.rs"]
mod batches;

use super::{
    Action, Flow, Id, IntCC, Loop, MemFlags, P, Plan, Producer, Read, Result, S, Scope, Source, U64,
    Value, ValueData, Variable, backend, types,
};
use crate::native_artifact::program::prepare::collection_reductions::after;
use cranelift_codegen::ir::InstBuilder;
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{NativeCollectionResult, NativeProgramFacts};

#[derive(Clone, Copy)]
pub(super) struct Projection {
    pub(super) selection: u32,
    source: Id,
    ordinal: Id,
    iteration: u32,
}

pub(super) fn projection(facts: &NativeProgramFacts<'_>, collection: usize) -> Option<Projection> {
    let plan = facts.plan();
    let data = plan.collections().get(collection)?;
    let NativeCollectionResult::TextJoin(sink) = data.result() else {
        return None;
    };
    if !plan.constants().iter().any(|entry| {
        entry.value() == sink.separator()
            && matches!(entry.constant().data(), ValueData::String(text) if text.is_empty())
    }) {
        return None;
    }
    let &[iteration] = data.generators() else {
        return None;
    };
    let Loop::Collection(generator) = plan.iterations().get(iteration as usize)? else {
        return None;
    };
    if generator.collection() as usize != collection
        || generator.parent() != data.parent()
        || !matches!(generator.source(), Source::U64Range(_))
    {
        return None;
    }
    let push = data.push();
    let Action::CollectionPush { value, .. } = plan.blocks()[push as usize].action() else {
        return None;
    };
    if facts.read_roles(*value).ok()? != [Read::Action(push)] {
        return None;
    }
    let [definition] = facts.definition_sites(value.get()).ok()? else {
        return None;
    };
    let selection = definition.site()?;
    let block = &plan.blocks()[selection as usize];
    let Action::LibraryCall {
        template, operands, ..
    } = block.action()
    else {
        return None;
    };
    let &[source, ordinal] = operands.as_ref() else {
        return None;
    };
    if block.iteration() != Some(iteration)
        || plan.blocks()[push as usize].iteration() != Some(iteration)
        || after(plan, selection) != Some(push)
        || template.primitive() != P::StringScalarAccess
        || template.output().body() != &S::String
        || plan.values()[ordinal.get() as usize].definition().body() != &U64
        || plan.value_scopes()[source.get() as usize] != (Scope::Immutable { iteration: None })
    {
        return None;
    }

    // The borrowed bytes must already exist at loop entry. The original
    // selection keeps the immutable text owner live throughout the loop.
    let [definition] = facts.definition_sites(source.get()).ok()? else {
        return None;
    };
    let initialize = generator.initialize();
    let available = match definition.role() {
        Producer::Constant => true,
        Producer::Input => {
            let activation = plan.activation_boundary().unwrap_or_else(|| plan.entry());
            activation == initialize || facts.strictly_dominates(activation, initialize).ok()?
        }
        _ => facts
            .strictly_dominates(definition.site()?, initialize)
            .ok()?,
    };
    available.then_some(Projection {
        selection,
        source,
        ordinal,
        iteration,
    })
}

/// Reuse one buffer for a nested join whose only consumer copies its output
/// into the parent collection before another iteration can clear the buffer.
pub(super) fn copied_before_reuse(facts: &NativeProgramFacts<'_>, collection: usize) -> Option<()> {
    let plan = facts.plan();
    let inner = plan.collections().get(collection)?;
    let NativeCollectionResult::TextJoin(sink) = inner.result() else { return None };
    let parent_iteration = inner.parent()?;
    let Loop::Collection(parent) = plan.iterations().get(parent_iteration as usize)? else { return None };
    let outer = plan.collections().get(parent.collection() as usize)?;
    if !matches!(outer.result(), NativeCollectionResult::TextJoin(_))
        && !(matches!(outer.result(), NativeCollectionResult::Materialized)
            && super::lines(plan.values()[outer.output().get() as usize].definition().body()))
    {
        return None;
    }
    let [Read::Action(push)] = facts.read_roles(sink.output()).ok()? else { return None };
    let block = &plan.blocks()[*push as usize];
    (block.iteration() == Some(parent_iteration)
        && *push == outer.push()
        && after(plan, sink.consumer()) == Some(*push)
        && matches!(block.action(), Action::CollectionPush { collection, value }
            if *collection == parent.collection() && *value == sink.output()))
        .then_some(())
}

pub(super) fn unused_separator(
    plan: &Plan,
    value: Id,
    roles: &[Read],
    indexed: &[Option<Projection>],
) -> bool {
    roles.iter().all(|role| {
        let Read::Action(site) = *role else { return false };
        let collection = match plan.blocks()[site as usize].action() {
            Action::CollectionBegin { collection } | Action::TextJoinFinish { collection } => *collection,
            Action::CollectionPush { collection, value: item } if *item != value => *collection,
            _ => return false,
        } as usize;
        indexed[collection].is_some()
            && matches!(plan.collections()[collection].result(), NativeCollectionResult::TextJoin(sink)
                if sink.separator() == value)
    })
}

#[derive(Clone, Copy)]
pub(super) struct Join {
    pub(super) buffer: Variable,
    pub(super) has_items: Variable,
    pub(super) indexed: Option<Indexed>,
    pub(super) scratch: Option<Value>,
}

#[derive(Clone, Copy)]
pub(super) struct Indexed {
    projection: Projection,
    local: Option<cranelift_codegen::ir::StackSlot>,
    lookup: Option<Value>,
    source: Variable,
    destination: Variable,
    capacity: Variable,
    written: Variable,
}

impl Indexed {
    pub(super) fn new(builder: &mut FunctionBuilder<'_>, projection: Projection) -> Self {
        Self {
            projection,
            local: None,
            lookup: None,
            source: builder.declare_var(types::I64),
            destination: builder.declare_var(types::I64),
            capacity: builder.declare_var(types::I64),
            written: builder.declare_var(types::I64),
        }
    }

    pub(super) fn has_local_buffer(self) -> bool {
        self.local.is_some()
    }

    pub(super) fn reset(self, builder: &mut FunctionBuilder<'_>, zero: Value) {
        for variable in [self.destination, self.capacity, self.written] {
            builder.def_var(variable, zero);
        }
    }
}

const SHORT_JOIN: u64 = 64;

// A stack span may reach a copying concatenation through a match or alias,
// but must never become a returned value, effect, or loop carrier.
fn copied_locally(facts: &NativeProgramFacts<'_>, source: Id, result: Option<Id>) -> bool {
    let mut pending = vec![source];
    let mut visited = std::collections::BTreeSet::new();
    let mut consumed = false;
    while let Some(id) = pending.pop() {
        if result == Some(id) { return false; }
        if !visited.insert(id.get()) { continue; }
        let Ok(reads) = facts.read_roles(id) else { return false };
        for &read in reads {
            // A named plan output only escapes through the selected return
            // (rejected above) or a separate Effect read. Track both for
            // every alias, including the last local binding before stdout.
            if matches!(read, Read::Output(_)) { continue; }
            let Read::Action(at) = read else { return false };
            let block = &facts.plan().blocks()[at as usize];
            if block.iteration().is_some() { return false; }
            match block.action() {
                Action::Scalar(super::Scalar::Copy { source, output }) if *source == id => {
                    pending.push(*output);
                }
                Action::LibraryCall { template, .. } if template.primitive() == P::StringConcat => {
                    consumed = true;
                }
                _ => return false,
            }
        }
    }
    consumed
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_local_joins(&mut self, max_stack_bytes: u64, result: Option<Id>) -> Result<()> {
        use cranelift_codegen::ir::{StackSlotData, StackSlotKind};
        let mut remaining = (max_stack_bytes / 16).min(512);
        for (index, join) in self.text_joins.iter_mut().enumerate() {
            let Some(Join { scratch: None, indexed: Some(indexed), .. }) = join else { continue };
            let NativeCollectionResult::TextJoin(sink) = self.plan.collections()[index].result()
                else { continue };
            if remaining < SHORT_JOIN || !copied_locally(self.facts, sink.output(), result) { continue; }
            indexed.local = Some(self.body.b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot, SHORT_JOIN as u32, 0,
            )));
            remaining -= SHORT_JOIN;
        }
        // Intern identical read-only tables at the entry. One base address
        // dominates all users, including joins on different match arms.
        let mut tables = std::collections::BTreeMap::new();
        for index in 0..self.text_joins.len() {
            let Some(Join { indexed: Some(mut indexed), .. }) = self.text_joins[index] else { continue };
            if indexed.local.is_none() { continue; }
            let Some(cells) = batches::Batch::derive(self, indexed.projection)
                .and_then(|batch| batch.small_domain(self)) else { continue };
            let address = if let Some(&address) = tables.get(&cells) {
                address
            } else {
                let address = self.body.static_data(cells.clone(), 1)?;
                tables.insert(cells, address);
                address
            };
            indexed.lookup = Some(address);
            if let Some(join) = &mut self.text_joins[index] { join.indexed = Some(indexed); }
        }
        Ok(())
    }

    pub(super) fn prepare_indexed_join(&mut self, collection: u32) -> Result<()> {
        let Some(Join {
            buffer,
            indexed: Some(join),
            ..
        }) = self.text_joins[collection as usize]
        else {
            return Ok(());
        };
        let source = self.get(join.projection.source);
        let data = if self.word_views.can_borrow_ascii() {
            let known = self.body.b.ins().icmp_imm(IntCC::Equal, source[0], super::strings::ASCII_SPAN_OWNER as i64);
            let scan = self.body.b.create_block();
            let ready = self.body.b.create_block();
            self.body.b.append_block_param(ready, types::I64);
            self.body.b.ins().brif(known, ready, &[source[1].into()], scan, &[]);
            self.body.b.switch_to_block(scan);
            let data = self.call("mech_thin_flow_ascii_graphemes", &source)?;
            self.body.b.ins().jump(ready, &[data.into()]);
            self.body.b.switch_to_block(ready);
            self.body.b.block_params(ready)[0]
        } else {
            self.call("mech_thin_flow_ascii_graphemes", &source)?
        };
        self.body.b.def_var(join.source, data);
        if let Some(slot) = join.local {
            let limit = self.body.b.use_var(self.iterations[join.projection.iteration as usize].limit);
            let short = self.body.b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, limit, SHORT_JOIN as i64);
            let ascii = self.body.b.ins().icmp_imm(IntCC::NotEqual, data, 0);
            let local = self.body.b.ins().band(short, ascii);
            let small = self.body.b.create_block();
            let owned = self.body.b.create_block();
            let done = self.body.b.create_block();
            self.body.b.ins().brif(local, small, &[], owned, &[]);
            self.body.b.switch_to_block(small);
            // At most one byte per range element. Keep the ordinary push
            // bounds checks even on this path.
            let destination = self.body.b.ins().stack_addr(types::I64, slot, 0);
            self.body.b.def_var(join.destination, destination);
            self.body.b.def_var(join.capacity, limit);
            self.body.b.ins().jump(done, &[]);
            self.body.b.switch_to_block(owned);
            let owner = self.reserve_text_buffer()?;
            self.body.b.def_var(buffer, owner);
            self.body.b.ins().jump(done, &[]);
            self.body.b.switch_to_block(done);
        }
        Ok(())
    }

    pub(super) fn join_prefix(&mut self, collection: u32) -> Result<Value> {
        if let Some(Join { indexed: Some(indexed), buffer, .. }) = self.text_joins[collection as usize]
            && indexed.local.is_some()
            && let Some(batch) = batches::Batch::derive(self, indexed.projection)
        {
            return batch.emit(self, indexed, buffer);
        }
        Ok(self.iconst(0))
    }

    fn grow_indexed_join(
        &mut self, join: Indexed, target: Value, written: Value, limit: Value,
    ) -> Result<Value> {
        let status = self.call(
            "mech_thin_flow_grow_ascii_join",
            &[target, written, limit, self.scratch],
        )?;
        self.check_status(status);
        let data = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), self.scratch, 0);
        let capacity = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), self.scratch, 8);
        self.body.b.def_var(join.destination, data);
        self.body.b.def_var(join.capacity, capacity);
        Ok(capacity)
    }

    pub(super) fn append_indexed_join(&mut self, target: Value, join: Indexed) -> Result<()> {
        let [owner, start, length] = self
            .get(join.projection.source)
            .try_into()
            .map_err(|_| backend("invalid thin indexed join source"))?;
        let ordinal = self.string_position(join.projection.ordinal)?;
        let source = self.body.b.use_var(join.source);
        let offset = self.body.b.ins().iadd_imm(ordinal, -1);
        let in_bounds = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, offset, length);
        let is_ascii = self.body.b.ins().icmp_imm(IntCC::NotEqual, source, 0);
        let fast = self.body.b.ins().band(in_bounds, is_ascii);
        let append = self.body.b.create_block();
        let fallback = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.body.b.ins().brif(fast, append, &[], fallback, &[]);

        self.body.b.switch_to_block(fallback);
        let status = self.call(
            "mech_thin_flow_text_join_indexed",
            &[target, owner, start, length, ordinal],
        )?;
        self.check_status(status);
        self.body.b.ins().jump(done, &[]);

        self.body.b.switch_to_block(append);
        let written = self.body.b.use_var(join.written);
        let capacity = self.body.b.use_var(join.capacity);
        let needs_space = self.body.b.ins().icmp(IntCC::Equal, written, capacity);
        let grow = self.body.b.create_block();
        let store = self.body.b.create_block();
        self.body.b.ins().brif(needs_space, grow, &[], store, &[]);

        self.body.b.switch_to_block(grow);
        let limit = self
            .body
            .b
            .use_var(self.iterations[join.projection.iteration as usize].limit);
        self.grow_indexed_join(join, target, written, limit)?;
        self.body.b.ins().jump(store, &[]);

        self.body.b.switch_to_block(store);
        let destination = self.body.b.use_var(join.destination);
        let address = self.body.b.ins().iadd(source, offset);
        let byte = self
            .body
            .b
            .ins()
            .load(types::I8, MemFlags::trusted(), address, 0);
        let address = self.body.b.ins().iadd(destination, written);
        self.body
            .b
            .ins()
            .store(MemFlags::trusted(), byte, address, 0);
        let written = self.body.b.ins().iadd_imm(written, 1);
        self.body.b.def_var(join.written, written);
        self.body.b.ins().jump(done, &[]);
        self.body.b.switch_to_block(done);
        Ok(())
    }

    pub(super) fn finish_indexed_join(&mut self, target: Value, join: Indexed) -> Result<[Value; 3]> {
        let written = self.body.b.use_var(join.written);
        let merge = if let Some(slot) = join.local {
            let local = self.body.b.ins().icmp_imm(IntCC::Equal, target, 0);
            let owned = self.body.b.create_block();
            let ready = self.body.b.create_block();
            for _ in 0..3 { self.body.b.append_block_param(ready, types::I64); }
            let pointer = self.body.b.ins().stack_addr(types::I64, slot, 0);
            let tag = self.iconst(u64::MAX);
            self.body.b.ins().brif(local, ready, &[tag.into(), pointer.into(), written.into()], owned, &[]);
            self.body.b.switch_to_block(owned);
            Some(ready)
        } else {
            None
        };
        let empty = self.body.b.ins().icmp_imm(IntCC::Equal, written, 0);
        let commit = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.body.b.ins().brif(empty, done, &[], commit, &[]);
        self.body.b.switch_to_block(commit);
        let status = self.call("mech_thin_flow_finish_ascii_join", &[target, written])?;
        self.check_status(status);
        self.body.b.ins().jump(done, &[]);
        self.body.b.switch_to_block(done);
        let text = self.full_text(target)?;
        if let Some(ready) = merge {
            self.body.b.ins().jump(ready, &text.map(Into::into));
            self.body.b.switch_to_block(ready);
            return Ok(self.body.b.block_params(ready).try_into().unwrap());
        }
        Ok(text)
    }
}
