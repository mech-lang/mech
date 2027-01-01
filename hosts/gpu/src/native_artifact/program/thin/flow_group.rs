//! Partition a pure comprehension enclosing expensive iterative work.
//! Each chunk runs the ordinary emitted body on private buffers. Only the
//! collection result crosses the join. A failed speculation runs the original
//! loop serially so the first observable failure stays in source order.
use super::{
    Action, End, Flow, Helper, Id, IntCC, Loop, MemFlags, NativeCollectionResult, P, Result, S,
    Scope, Source, StackSlotData, StackSlotKind, Term, U64, Value, relaxation::Schedules, shapes,
    types,
};
use cranelift_codegen::ir::InstBuilder;

struct Region {
    iteration: u32,
    start: u32,
    exit: u32,
    result: Id,
    batch: Option<super::row_banks::Batch>,
    history: Option<Value>,
    source: Option<Id>,
    lanes: usize,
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

// A captured tuple may contain flat records. Each immutable row gets a local
// handle in the worker, so no arena-relative handle crosses contexts.
fn capture_shape(body: &S, lanes: &mut usize, mask: &mut u64) -> Option<()> {
    match body {
        S::Tuple(fields) if !fields.is_empty() => {
            for field in fields.iter() {
                capture_shape(field, lanes, mask)?;
            }
            return Some(());
        }
        &U64 | S::Bool => {}
        row if word_records(row) && *lanes < 32 => *mask |= 1u64 << *lanes,
        _ => return None,
    }
    *lanes += 1;
    (*lanes <= 32).then_some(())
}

fn region(
    flow: &Flow<'_, '_, '_>,
    schedules: &Schedules,
    direct: bool,
    ci: usize,
) -> Option<Region> {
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
    let source = match g.source() {
        Source::U64Range(_)
            if direct && matches!(plan.iterations().get(g.parent()? as usize)?, Loop::Tail(_)) =>
        {
            None
        }
        Source::Value(row)
            if g.parent().is_none()
                && c.generators().len() == 1
                && word_records(flow.schema(*row).body())
                && flow.constant(*row).is_none()
                && flow.pair_indices.view(*row).is_none()
                && flow.singleton_cells[row.get() as usize].is_none()
                && flow.buffers[row.get() as usize].is_some()
                && g.initialize() > plan.activation_boundary().unwrap_or(plan.entry()) =>
        {
            Some(*row)
        }
        _ => return None,
    };
    if !matches!(c.result(), NativeCollectionResult::Materialized)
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
    let mut inputs: Vec<_> = source.into_iter().collect();
    let mut iterative = false;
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
        // Include implicit reads of seeds, latches and return values.
        // The fact query rejects templates with external interactions.
        facts
            .parallel_action_reads(site, &mut |v| {
                inputs.push(v);
                Ok(())
            })
            .ok()?;
        match block.action() {
            Action::Initialize { iteration: inner } => {
                if let Some(value) = schedules.history(*inner) {
                    // Only the range scheduler transports replay history.
                    if source.is_some() || history.replace(value).is_some() {
                        return None;
                    }
                }
                match plan.iterations().get(*inner as usize)? {
                    Loop::Collection(_) => {}
                    Loop::Tail(_) => iterative = true,
                    _ => return None,
                }
            }
            Action::Scalar(_)
            | Action::Structural { .. }
            | Action::Latch { .. }
            | Action::PrepareU64Range { .. }
            | Action::CollectionPush { .. }
            | Action::CollectionBegin { .. }
            | Action::CollectionFinish { .. }
            | Action::CollectionElement { .. } => {}
            Action::LibraryCall {
                template, operands, ..
            } => match template.primitive() {
                P::MatrixScalarAccess
                | P::MatrixHorizontal(_)
                | P::CompositePack(_)
                | P::SequenceLength
                | P::MatrixIndexedReplace => {}
                P::Sum
                    if source.is_some()
                        || matches!(operands.as_ref(), [row]
                        if super::wide::is_flat_word_matrix(flow.schema(*row).body(), &U64)) => {}
                P::RangeInclusive | P::SetContains | P::SetPack(_) if source.is_some() => {}
                P::SetUnion
                | P::SetDifference
                | P::SetIntersection
                | P::SetSize
                | P::MatrixConversion
                    if source.is_some()
                        || (!operands.is_empty()
                            && operands
                                .iter()
                                .all(|v| super::word_set(flow.schema(*v).body()))) => {}
                _ => return None,
            },
            _ => return None,
        }
        if let Term::Scalar(term) = block.terminator() {
            match term {
                End::Branch { condition, .. } => inputs.push(condition),
                End::LiteralBranch { left, right, .. } => inputs.extend([left, right]),
                End::Jump(_) | End::Reject => {}
                End::IntegrityFailure if source.is_some() => {}
                _ => return None,
            }
        }
    }
    // Small per-element arithmetic is cheaper to execute inline. Only
    // speculate on a row body with an actual data-dependent loop.
    if (source.is_some() && !iterative) || (source.is_none() && history.is_none()) {
        return None;
    }
    let mut lanes = 0;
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
        let id = v.get() as usize;
        if flow.private_rows.has_view(v)
            || flow.lengths[id]
            || flow.sum_overflow[id].is_some()
            || flow.ascii_byte_rows[id]
            || flow.first_elements[id].is_some()
        {
            return None;
        }
        if source.is_some() && plan.value_scopes()[id] != (Scope::Immutable { iteration: None }) {
            return None;
        }
        let old = mask;
        let base = lanes;
        capture_shape(flow.schema(v).body(), &mut lanes, &mut mask)?;
        if source.is_none() && lanes - base != 1 {
            return None;
        }
        if plan.value_scopes()[id] == (Scope::Immutable { iteration: None }) {
            mask |= (mask ^ old) << 32;
        }
        if super::width(flow.schema(v).body()).ok()? != lanes - base {
            return None;
        }
        captures.push(v);
    }
    Some(Region {
        iteration,
        start,
        exit,
        result,
        history,
        source,
        lanes,
        batch: flow.row_batches[ci],
        captures,
        mask,
    })
}

pub(super) fn prepare(
    flow: &mut Flow<'_, '_, '_>,
    schedules: &Schedules,
    direct: bool,
) -> Result<Option<Group>> {
    let Some(r) =
        (0..flow.plan.collections().len()).find_map(|ci| region(flow, schedules, direct, ci))
    else {
        return Ok(None);
    };
    // Each worker uses the same arena layout plus one handle for each
    // captured row. Its task record starts with the checked subrange.
    flow.body.value_slots += (r.mask as u32).count_ones() as usize;
    let out = flow.buffer(r.result)?;
    let scalar_row = matches!(flow.schema(r.result).body(), S::Matrix { element, .. }
        if element.as_ref() == &U64);
    let cache = if let Some(history) = r.history.filter(|_| scalar_row) {
        super::relaxation::certificate::project(flow.facts, r.iteration, &r.captures)
            .map(|p| super::path_cache::Cache::allocate(flow, p, history))
            .transpose()?
    } else {
        None
    };
    let history = r.history.unwrap_or_else(|| flow.iconst(0));
    let descriptor = flow.call("mech_thin_flow_task", &[out, history])?;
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
    let mut offset = 16;
    for &v in &r.captures {
        let mut fields = Vec::new();
        for _ in 0..super::width(flow.schema(v).body())? {
            fields.push(flow.body.b.ins().load(
                types::I64,
                MemFlags::trusted(),
                descriptor,
                offset,
            ));
            offset += 8;
        }
        flow.write(v, &fields)?;
        let value = fields[0];
        if let Some((pointer, length)) = flow
            .invariant_word_views
            .view(v)
            .or(flow.stable_word_views[v.get() as usize])
        {
            let data = flow.body.handle(Helper::Data, &[value])?;
            let count = flow.body.raw(Helper::Length, &[value])?;
            let count = if flow.stable_word_views[v.get() as usize].is_some() {
                let lanes = flow.buffer_lanes(v)?;
                flow.body.b.ins().udiv_imm(count, lanes)
            } else {
                count
            };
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
    if let Some(source) = r.source {
        // Parent and workers use the same full immutable source. Limit
        // just the cursor range so absolute indices keep their meaning.
        let first = flow.body.b.use_var(frame.first);
        let count = flow.body.b.use_var(frame.limit);
        let end = flow.body.b.ins().iadd(first, count);
        let handle = flow.word(source)?;
        flow.body.b.def_var(frame.owner, handle);
        if flow.has_stable_word_source(r.iteration, source) {
            let pointer = flow.body.handle(Helper::Data, &[handle])?;
            flow.body.b.def_var(frame.first, pointer);
        }
        flow.body.b.def_var(frame.cursor, first);
        flow.body.b.def_var(frame.limit, end);
        let header = flow.plan.iterations()[r.iteration as usize]
            .as_ref()
            .header();
        flow.graph_jump(flow.blocks[header as usize], &[]);
    } else {
        schedules.reset_history(flow, history);
        flow.graph_jump(flow.blocks[r.start as usize], &[]);
    }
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
                8 * r.lanes.max(1) as u32,
                3,
            ));
            let args = flow.body.b.ins().stack_addr(types::I64, slot, 0);
            let mut offset = 0;
            for &v in &r.captures {
                for word in flow.get(v) {
                    flow.body.b.ins().store(MemFlags::new(), word, args, offset);
                    offset += 8;
                }
            }
            let frame = flow.iterations[r.iteration as usize];
            let (first, count) = if let Some(source) = r.source {
                let row = flow.word(source)?;
                (flow.iconst(0), flow.buffer_length(source, row)?)
            } else {
                (
                    flow.body.b.use_var(frame.first),
                    flow.body.b.use_var(frame.limit),
                )
            };
            let minimum = if r.source.is_some() { 2 } else { 8 };
            let small = flow
                .body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, count, minimum);
            let submit = flow.graph_block(0);
            flow.body.b.ins().brif(small, serial, &[], submit, &[]);
            flow.body.b.switch_to_block(submit);
            let output = flow.buffer(r.result)?;
            let mask = flow.iconst(r.mask);
            let n = flow.iconst(r.lanes as u64);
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
