//! Partition a pure range comprehension enclosing expensive iterative work.
//! Each chunk runs the ordinary emitted body on private buffers. Only the
//! collection result crosses the join. A failed speculation runs the original
//! loop serially so the first observable failure stays in source order.
use super::{
    Action, End, Flow, Helper, Id, IntCC, Loop, MemFlags, NativeCollectionResult, P, Result, S,
    Scalar, Scope, Source, StackSlotData, StackSlotKind, Term, U64, Value, relaxation::Schedules,
    shapes, types,
};
use cranelift_codegen::ir::InstBuilder;

struct Region {
    iteration: u32,
    start: u32,
    exit: u32,
    result: Id,
    batch: Option<super::row_banks::Batch>,
    history: Value,
    captures: Vec<Id>,
    mask: u64,
}

pub(super) struct Group {
    region: Region,
    worker: Value,
    cache: Option<super::path_cache::Cache>,
}

/// Workers concatenate complete records in subrange order. A homogeneous
/// tuple is stored as consecutive words, with no handles to a private arena.
fn word_records(body: &S) -> bool {
    matches!(body, S::Matrix { element, .. } if element.as_ref() == &U64
        || matches!(element.as_ref(), S::Tuple(fields) if !fields.is_empty()
            && fields.iter().all(|field| field == &U64)))
}

fn region(flow: &Flow<'_, '_, '_>, schedules: &Schedules, ci: usize) -> Option<Region> {
    let plan = flow.plan;
    let facts = flow.facts;
    let c = &plan.collections()[ci];
    let &[iteration, ..] = c.generators() else {
        return None;
    };
    let Loop::Collection(g) = &plan.iterations()[iteration as usize] else {
        return None;
    };
    let result = c.output();
    let index = result.get() as usize;
    if !matches!(g.source(), Source::U64Range(_))
        || !matches!(plan.iterations().get(g.parent()? as usize)?, Loop::Tail(_))
        || !matches!(c.result(), NativeCollectionResult::Materialized)
        || !shapes::single_dynamic_row(facts, ci as u32)
        || !word_records(flow.schema(result).body())
        || flow.full_row_writes[ci].is_some()
        || flow.lengths[index]
        || flow.first_elements[index].is_some()
        || flow.buffers[index].is_none()
        || flow.uniform_words[iteration as usize].is_some()
        || flow.private_rows.has_view(result)
    {
        return None;
    }
    let start = g.initialize();
    let exit = g.exit();
    let inside = |site: u32| site > start && site < exit;
    if !inside(c.push())
        || !matches!(plan.blocks()[c.push() as usize].action(),Action::CollectionPush{collection,..} if *collection as usize==ci)
    {
        return None;
    }
    let mut history = None;
    let mut inputs = Vec::new();
    // Require a closed, single-entry/single-exit subgraph. The operations
    // admitted here have no side effects except their private builders.
    for site in start + 1..exit {
        if facts
            .predecessors(site)
            .ok()?
            .iter()
            .any(|&p| p != start && !inside(p))
            || facts
                .successors(site)
                .ok()?
                .into_iter()
                .flatten()
                .any(|s| s != exit && !inside(s))
        {
            return None;
        }
        let block = &plan.blocks()[site as usize];
        match block.action() {
            Action::LibraryCall {
                template, operands, ..
            } if matches!(
                template.primitive(),
                P::MatrixScalarAccess
                    | P::MatrixHorizontal(_)
                    | P::CompositePack(_)
                    | P::SequenceLength
                    | P::MatrixIndexedReplace
            ) =>
            {
                inputs.extend_from_slice(operands)
            }
            // A sum of a word row has no side effects. Checked overflow
            // fails this speculation and resumes the ordinary serial loop.
            Action::LibraryCall { template, operands, .. }
                if template.primitive() == P::Sum
                    && matches!(operands.as_ref(), [row]
                        if super::wide::is_flat_word_matrix(flow.schema(*row).body(), &U64)) =>
            {
                inputs.extend_from_slice(operands)
            }
            // These set operations construct or read private word buffers.
            // The capture check below rejects outside sets and nested handles.
            Action::LibraryCall { template, operands, .. }
                if !operands.is_empty()
                    && operands.iter().all(|v| super::word_set(flow.schema(*v).body()))
                    && matches!(template.primitive(),
                        P::SetUnion | P::SetDifference | P::SetIntersection
                        | P::SetSize | P::MatrixConversion) =>
            {
                inputs.extend_from_slice(operands)
            }
            Action::Scalar(Scalar::Primitive { operands, .. }) => {
                inputs.extend_from_slice(operands)
            }
            Action::Scalar(Scalar::Copy { source, .. }) | Action::Structural { source, .. } => {
                inputs.push(*source)
            }
            Action::CollectionPush { value, .. } => inputs.push(*value),
            Action::Initialize { iteration: inner } => {
                if let Some(value) = schedules.history(*inner) {
                    if history.replace(value).is_some() {
                        return None;
                    }
                }
                match &plan.iterations()[*inner as usize] {
                    Loop::Collection(child) => match child.source() {
                        Source::Value(row) => inputs.push(*row),
                        Source::U64Range(range) => inputs.extend_from_slice(range.operands()),
                    },
                    Loop::Tail(tail) => inputs.push(tail.seed()),
                    _ => return None,
                }
            }
            Action::Scalar(Scalar::None)
            | Action::CollectionBegin { .. }
            | Action::CollectionFinish { .. }
            | Action::PrepareU64Range { .. }
            | Action::CollectionElement { .. }
            | Action::Latch { .. } => {}
            _ => return None,
        }
        if let Term::Scalar(term) = block.terminator() {
            match term {
                End::Branch { condition, .. } => inputs.push(condition),
                End::LiteralBranch { left, right, .. } => inputs.extend([left, right]),
                End::Jump(_) | End::Reject => {}
                _ => return None,
            }
        }
    }
    let history = history?;
    let mut mask = 0;
    let mut captures = Vec::new();
    inputs.sort_by_key(|v| v.get());
    inputs.dedup();
    for v in inputs {
        if flow.constant(v).is_some() {
            continue;
        }
        let defs = facts.definition_sites(v.get()).ok()?;
        if !defs.is_empty() && defs.iter().all(|d| d.site().is_some_and(inside)) {
            continue;
        }
        if captures.len() >= 32
            || v == result
            || defs.is_empty()
            || !defs.iter().all(|d| {
                d.site()
                    .is_some_and(|s| !inside(s) && facts.strictly_dominates(s, start) == Ok(true))
            })
        {
            return None;
        }
        match flow.schema(v).body() {
            &U64 | S::Bool => {}
            body if word_records(body) =>
            {
                let id = v.get() as usize;
                if flow.private_rows.has_view(v)
                    || flow.lengths[id]
                    || flow.sum_overflow[id].is_some()
                    || flow.ascii_byte_rows[id]
                    || flow.first_elements[id].is_some()
                {
                    return None;
                }
                mask |= 1u64 << captures.len();
                if plan.value_scopes()[id] == (Scope::Immutable { iteration: None }) {
                    mask |= 1u64 << (32 + captures.len());
                }
            }
            _ => return None,
        }
        captures.push(v);
    }
    Some(Region {
        iteration,
        start,
        exit,
        result,
        history,
        batch: flow.row_batches[ci],
        captures,
        mask,
    })
}

pub(super) fn prepare(flow: &mut Flow<'_, '_, '_>, schedules: &Schedules) -> Result<Option<Group>> {
    let Some(r) = (0..flow.plan.collections().len()).find_map(|ci| region(flow, schedules, ci))
    else {
        return Ok(None);
    };
    // Each worker uses the same arena layout plus one handle for each
    // captured row. Its task record starts with the checked subrange.
    flow.body.value_slots += (r.mask as u32).count_ones() as usize;
    let out = flow.buffer(r.result)?;
    let scalar_row = matches!(flow.schema(r.result).body(), S::Matrix { element, .. }
        if element.as_ref() == &U64);
    let cache = scalar_row
        .then(|| super::relaxation::certificate::project(flow.facts, r.iteration, &r.captures))
        .flatten()
        .map(|p| super::path_cache::Cache::allocate(flow, p, r.history))
        .transpose()?;
    let descriptor = flow.call("mech_thin_flow_task", &[out, r.history])?;
    let worker = flow.body.b.ins().icmp_imm(IntCC::NotEqual, descriptor, 0);
    let main = flow.graph_block(0);
    let start = flow.graph_block(0);
    flow.body.b.ins().brif(worker, start, &[], main, &[]);
    flow.body.b.switch_to_block(start);
    let frame = flow.iterations[r.iteration as usize];
    for (i, var) in [frame.first, frame.limit].into_iter().enumerate() {
        let value =
            flow.body
                .b
                .ins()
                .load(types::I64, MemFlags::trusted(), descriptor, (i * 8) as i32);
        flow.body.b.def_var(var, value);
    }
    for (i, &v) in r.captures.iter().enumerate() {
        let value = flow.body.b.ins().load(
            types::I64,
            MemFlags::trusted(),
            descriptor,
            (16 + i * 8) as i32,
        );
        flow.write(v, &[value])?;
        if let Some((pointer, length)) = flow
            .invariant_word_views
            .view(v)
            .or(flow.stable_word_views[v.get() as usize])
        {
            let data = flow.body.handle(Helper::Data, &[value])?;
            let count = flow.body.raw(Helper::Length, &[value])?;
            flow.body.b.def_var(pointer, data);
            flow.body.b.def_var(length, count);
        }
    }
    if let Some(cache) = &cache {
        let first = flow.body.b.use_var(frame.first);
        let count = flow.body.b.use_var(frame.limit);
        cache.enter(flow, first, count)?;
    }
    // The worker jumps directly to the first generator after the
    // collection builder. Its staging cursor belongs to this chunk.
    if let Some(batch) = r.batch {
        let zero = flow.iconst(0);
        flow.body.b.def_var(batch.used, zero);
    }
    schedules.reset_history(flow, r.history);
    flow.graph_jump(flow.blocks[r.start as usize], &[]);
    flow.body.b.switch_to_block(main);
    Ok(Some(Group {
        region: r,
        worker,
        cache,
    }))
}

impl Group {
    pub(super) fn emit(&self, flow: &mut Flow<'_, '_, '_>, site: u32) -> Result<()> {
        let r = &self.region;
        if let Some(cache) = &self.cache {
            cache.emit(flow, site, self.worker)?;
        }
        if site == r.start {
            let serial = flow.graph_block(0);
            let send = flow.graph_block(0);
            flow.body.b.ins().brif(self.worker, serial, &[], send, &[]);
            flow.body.b.switch_to_block(send);
            let slot = flow.body.b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                8 * r.captures.len().max(1) as u32,
                3,
            ));
            let args = flow.body.b.ins().stack_addr(types::I64, slot, 0);
            for (i, &v) in r.captures.iter().enumerate() {
                let word = flow.word(v)?;
                flow.body
                    .b
                    .ins()
                    .store(MemFlags::new(), word, args, 8 * i as i32);
            }
            let frame = flow.iterations[r.iteration as usize];
            let first = flow.body.b.use_var(frame.first);
            let count = flow.body.b.use_var(frame.limit);
            let output = flow.buffer(r.result)?;
            let mask = flow.iconst(r.mask);
            let n = flow.iconst(r.captures.len() as u64);
            let ok = flow.call(
                "mech_thin_flow_distribute",
                &[output, first, count, mask, args, n],
            )?;
            flow.body
                .b
                .ins()
                .brif(ok, flow.blocks[r.exit as usize], &[], serial, &[]);
            flow.body.b.switch_to_block(serial);
        }
        if site == r.exit {
            let join = flow.graph_block(0);
            let finish = flow.graph_block(0);
            flow.body.b.ins().brif(self.worker, finish, &[], join, &[]);
            flow.body.b.switch_to_block(finish);
            // Only the parent enters CollectionFinish. A worker must
            // publish its final incomplete batch before it returns.
            if let Some(batch) = r.batch {
                flow.flush_batch(batch, r.result)?;
            }
            if let Some(cache) = &self.cache {
                let frame = flow.iterations[r.iteration as usize];
                let count = flow.body.b.use_var(frame.limit);
                let output = flow.buffer(r.result)?;
                cache.finish(flow, output, count)?;
            }
            let ok = flow.body.b.ins().iconst(types::I32, 0);
            flow.body.b.ins().return_(&[ok]);
            flow.body.b.switch_to_block(join);
        }
        Ok(())
    }
}
