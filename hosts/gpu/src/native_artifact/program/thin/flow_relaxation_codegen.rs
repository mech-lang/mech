//! Lower the proved row fixed point to checked Cranelift loops. The previous
//! visit contributes edge ordinals only. A replay uses this visit's seed,
//! endpoints and weights, and never reuses old distances.
//!
//! Each edge map R is monotone and R(x) <= x. If z is the fixed point from
//! the unmodified seed x, then z <= R(x) <= x, including for an arbitrary
//! subsequence. After replay, a full pass checks all inequalities. Further
//! decreases propagate to all their neighbors until no work remains.
//! At that point every edge fixes the result (no update can undo a decrease),
//! so the result is also <= z. This works for cycles, ties and changed graphs.
use super::super::{Action, Flow, Helper, IntCC, Loop, MemFlags, Result, Value, types};
use super::{Relaxation, prove};
use cranelift_codegen::ir::InstBuilder;
use cranelift_frontend::Variable;
use mech_engine::native_artifact::NativeTailLoop;

#[derive(Clone, Copy)]
struct History {
    handle: Value,
    cursor: Variable,
}

#[derive(Clone, Copy)]
struct Schedule {
    proof: Relaxation,
    output: Value,
    scratch: Value,
    history: Option<History>,
}

pub(in super::super) struct Schedules {
    calls: Vec<Option<Schedule>>,
    rewind: Vec<Vec<Variable>>,
}

impl Schedules {
    pub(in super::super) fn history(&self, iteration: u32) -> Option<Value> {
        self.calls
            .get(iteration as usize)?
            .as_ref()?
            .history
            .map(|h| h.handle)
    }
    pub(in super::super) fn reset_history(&self, flow: &mut Flow<'_, '_, '_>, handle: Value) {
        for h in self.calls.iter().flatten().filter_map(|s| s.history) {
            if h.handle == handle {
                let zero = flow.iconst(0);
                flow.body.b.def_var(h.cursor, zero);
            }
        }
    }

    pub(in super::super) fn reserve(flow: &mut Flow<'_, '_, '_>) -> Result<Self> {
        let plan = flow.plan;
        let mut calls = vec![None; plan.iterations().len()];
        let mut rewind = vec![Vec::new(); plan.blocks().len()];
        if cfg!(feature = "thin-general") {
            return Ok(Self { calls, rewind });
        }
        for (i, iteration) in plan.iterations().iter().enumerate() {
            let Loop::Tail(tail) = iteration else {
                continue;
            };
            let Some(proof) = prove(flow.facts, i as u32, tail) else {
                continue;
            };
            let zero = flow.iconst(0);
            let output = flow.body.handle(Helper::Zeroed, &[zero])?;
            // Reuse across visits to an enclosing tail, even through a nest
            // of comprehensions. Visit order is a hint, never a cache key.
            let mut parent = tail.parent();
            let mut history = None;
            while let Some(owner) = parent {
                let enclosing = &plan.iterations()[owner as usize];
                if let Loop::Tail(repeated) = enclosing {
                    let cursor = flow.body.b.declare_var(types::I64);
                    rewind[repeated.body() as usize].push(cursor);
                    let handle = flow.body.handle(Helper::Zeroed, &[zero])?;
                    history = Some(History { handle, cursor });
                    break;
                }
                parent = enclosing.as_ref().parent();
            }
            calls[i] = Some(Schedule {
                proof,
                output,
                scratch: flow.body.handle(Helper::Zeroed, &[zero])?,
                history,
            });
        }
        Ok(Self { calls, rewind })
    }

    pub(in super::super) fn emit(&self, flow: &mut Flow<'_, '_, '_>, site: usize) -> Result<()> {
        for &cursor in &self.rewind[site] {
            let zero = flow.iconst(0);
            flow.body.b.def_var(cursor, zero);
        }
        if let Action::Initialize { iteration } = flow.plan.blocks()[site].action()
            && let Some(schedule) = self.calls[*iteration as usize]
            && let Loop::Tail(tail) = &flow.plan.iterations()[*iteration as usize]
        {
            flow.relax_fixed_point(schedule, tail)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Trace {
    count: Value,
    slots: Value,
    capacity: Value,
}

#[derive(Clone, Copy)]
struct Sweep {
    count: Value,
    vertices: Value,
    fallback: cranelift_codegen::ir::Block,
    bounded_seed: bool,
    triples: Value,
    distance: Value,
    cap: Value,
}

impl Flow<'_, '_, '_> {
    fn relaxation_trace(&mut self, history: History, edges: Value) -> Result<Trace> {
        // Bound optional history to two MiB per site. The last word is
        // a zero-capacity header shared by any excess visits.
        const LAST: u64 = (2 << 20) / 8 - 1;
        let start = self.body.b.use_var(history.cursor);
        let last = self.iconst(LAST);
        let first = self.body.b.ins().iadd_imm(start, 1);
        let required = self.body.b.ins().iadd(first, edges);
        let end = self.body.b.ins().umin(required, last);
        self.body.b.def_var(history.cursor, end);
        let wanted = self.body.b.ins().iadd_imm(end, 1);
        let len = self.body.raw(Helper::Length, &[history.handle])?;
        let grow = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedGreaterThan, wanted, len);
        self.graph_if(
            grow,
            |f| {
                let status = f.call("mech_thin_flow_resize_words", &[history.handle, wanted])?;
                f.check_status(status);
                Ok([])
            },
            |_| Ok([]),
        )?;
        let data = self.body.handle(Helper::DataMut, &[history.handle])?;
        let offset = self.body.b.ins().ishl_imm(start, 3);
        let count = self.body.b.ins().iadd(data, offset);
        let slots = self.body.b.ins().iadd_imm(count, 8);
        let available = self.body.b.ins().isub(end, start);
        let one = self.iconst(1);
        let nonzero = self.body.b.ins().umax(available, one);
        let capacity = self.body.b.ins().iadd_imm(nonzero, -1);
        Ok(Trace {
            count,
            slots,
            capacity,
        })
    }

    fn edge_address(&mut self, triples: Value, i: Value) -> Value {
        let offset = self.body.b.ins().imul_imm(i, 24);
        self.body.b.ins().iadd(triples, offset)
    }

    fn relaxation_endpoints(&mut self, ptr: Value) -> (Value, Value) {
        let a = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), ptr, 0);
        let b = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), ptr, 8);
        let x = self.body.b.ins().iadd_imm(a, -1);
        let y = self.body.b.ins().iadd_imm(b, -1);
        (x, y)
    }

    fn proposal(&mut self, sweep: Sweep, ptr: Value) -> (Value, [Value; 5]) {
        let (x, y) = self.relaxation_endpoints(ptr);
        // Validate before every speculative read, including replay. Only a
        // successful complete pass can reach the incidence-list builder.
        let maximum = self.body.b.ins().umax(x, y);
        let fits = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, maximum, sweep.vertices);
        self.graph_guard(fits, sweep.fallback);
        let raw = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), ptr, 16);
        let w = self.body.b.ins().umin(raw, sweep.cap);
        let a = self.native_word_at(sweep.distance, x);
        let b = self.native_word_at(sweep.distance, y);
        let changed = if sweep.bounded_seed {
            // The uniform seed proof and checked cap imply 0 <= a,b <=
            // cap <= i64::MAX. Thus subtraction and absolute value are
            // exact, and clipping a larger weight cannot alter the test.
            let delta = self.body.b.ins().isub(a, b);
            let magnitude = self.body.b.ins().iabs(delta);
            self.body
                .b
                .ins()
                .icmp(IntCC::UnsignedGreaterThan, magnitude, raw)
        } else {
            let via_b = self.body.b.ins().iadd(b, w);
            let via_a = self.body.b.ins().iadd(a, w);
            let lower_a = self.body.b.ins().icmp(IntCC::UnsignedLessThan, via_b, a);
            let lower_b = self.body.b.ins().icmp(IntCC::UnsignedLessThan, via_a, b);
            self.body.b.ins().bor(lower_a, lower_b)
        };
        (changed, [x, a, y, b, w])
    }

    fn apply_minima(&mut self, distance: Value, [x, a, y, b, w]: [Value; 5]) {
        let via_b = self.body.b.ins().iadd(b, w);
        let via_a = self.body.b.ins().iadd(a, w);
        let new_a = self.body.b.ins().umin(a, via_b);
        let new_b = self.body.b.ins().umin(b, via_a);
        self.graph_store(distance, x, new_a);
        self.graph_store(distance, y, new_b);
    }

    fn replay_updates(&mut self, sweep: Sweep, trace: Trace, edges: Value) -> Result<Value> {
        // Segment boundaries can move when an earlier graph changes size.
        // Even a stale header is safe: cap both the scan and every ordinal.
        let zero = self.iconst(0);
        let old = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), trace.count, 0);
        let len = self.body.b.ins().umin(old, trace.capacity);
        let [written] = self.graph_scan(zero, len, [zero], |f, i, [used]| {
            let index = f.native_word_at(trace.slots, i);
            let valid = f.body.b.ins().icmp(IntCC::UnsignedLessThan, index, edges);
            f.graph_if(
                valid,
                |f| {
                    let ptr = f.edge_address(sweep.triples, index);
                    let (changed, proposals) = f.proposal(sweep, ptr);
                    f.apply_minima(sweep.distance, proposals);
                    // Compact the trace in place. At most one write per read.
                    f.graph_store(trace.slots, used, index);
                    let bit = f.body.b.ins().uextend(types::I64, changed);
                    Ok([f.body.b.ins().iadd(used, bit)])
                },
                |_| Ok([used]),
            )
        })?;
        Ok(written)
    }

    fn record(&mut self, trace: Option<Trace>, used: Value, index: Value) -> Result<Value> {
        let Some(t) = trace else {
            return Ok(used);
        };
        let fits = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, used, t.capacity);
        Ok(self.graph_if(
            fits,
            |f| {
                f.graph_store(t.slots, used, index);
                Ok([f.body.b.ins().iadd_imm(used, 1)])
            },
            |_| Ok([used]),
        )?[0])
    }

    // Only use the sparse schedule if a full pass still found work.
    // The scratch consists of two words per vertex (first incident edge,
    // pending link) and one link per directed incidence. Zero ends the
    // incidence lists. Pending links use 0 for absent and MAX for end.
    fn propagate(
        &mut self,
        sweep: Sweep,
        scratch: Value,
        size: Value,
        highest: Value,
        trace: Option<Trace>,
        used: Value,
    ) -> Result<Value> {
        let zero = self.iconst(0);
        let end = self.iconst(u64::MAX);
        let words = self.body.b.ins().ishl_imm(size, 1);
        let heads = self.graph_output(scratch, words)?;
        let span = self.body.b.ins().ishl_imm(sweep.vertices, 3);
        let pending = self.body.b.ins().iadd(heads, span);
        let links = self.body.b.ins().iadd(pending, span);
        // A cell equal to the initial maximum cannot lower another cell.
        // Every subsequent decrease will schedule the cell again if needed.
        let [initial] = self.graph_scan(zero, sweep.vertices, [end], |f, v, [list]| {
            f.graph_store(heads, v, zero);
            let d = f.native_word_at(sweep.distance, v);
            let active = f.body.b.ins().icmp(IntCC::UnsignedLessThan, d, highest);
            let next = f.body.b.ins().select(active, list, zero);
            f.graph_store(pending, v, next);
            let id = f.body.b.ins().iadd_imm(v, 1);
            Ok([f.body.b.ins().select(active, id, list)])
        })?;
        self.graph_scan(zero, sweep.count, [], |f, i, []| {
            let ptr = f.edge_address(sweep.triples, i);
            let (a, b) = f.relaxation_endpoints(ptr);
            let pair = f.body.b.ins().ishl_imm(i, 1);
            for (direction, v) in [a, b].into_iter().enumerate() {
                let slot = f.body.b.ins().iadd_imm(pair, direction as i64);
                let prev = f.native_word_at(heads, v);
                f.graph_store(links, slot, prev);
                let id = f.body.b.ins().iadd_imm(slot, 1);
                f.graph_store(heads, v, id);
            }
            Ok([])
        })?;

        // Two frontiers share the per-vertex links. A pending vertex reads
        // its latest distance when visited, even if several neighbors lower it.
        let visit = self.graph_block(3);
        let pop = self.graph_block(0);
        let edge = self.graph_block(3);
        let apply = self.graph_block(0);
        let done = self.graph_block(1);
        self.graph_jump(visit, &[initial, end, used]);
        self.body.b.switch_to_block(visit);
        let [list, next, used] = self.graph_params(visit);
        let empty = self.body.b.ins().icmp(IntCC::Equal, list, end);
        let current = self.body.b.ins().select(empty, next, list);
        let next = self.body.b.ins().select(empty, end, next);
        let finished = self.body.b.ins().icmp(IntCC::Equal, current, end);
        self.body
            .b
            .ins()
            .brif(finished, done, &[used.into()], pop, &[]);
        self.body.b.switch_to_block(pop);
        let src = self.body.b.ins().iadd_imm(current, -1);
        let rest = self.native_word_at(pending, src);
        self.graph_store(pending, src, zero);
        let first = self.native_word_at(heads, src);
        let cost = self.native_word_at(sweep.distance, src);
        self.graph_jump(edge, &[first, next, used]);
        self.body.b.switch_to_block(edge);
        let [link, next, used] = self.graph_params(edge);
        self.body.b.ins().brif(
            link,
            apply,
            &[],
            visit,
            &[rest.into(), next.into(), used.into()],
        );
        self.body.b.switch_to_block(apply);
        let slot = self.body.b.ins().iadd_imm(link, -1);
        let ordinal = self.body.b.ins().ushr_imm(slot, 1);
        let reverse = self.body.b.ins().band_imm(slot, 1);
        let ptr = self.edge_address(sweep.triples, ordinal);
        let (x, y) = self.relaxation_endpoints(ptr);
        let dst = self.body.b.ins().select(reverse, x, y);
        let w = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), ptr, 16);
        let w = self.body.b.ins().umin(w, sweep.cap);
        let proposal = self.body.b.ins().iadd(cost, w);
        let old = self.native_word_at(sweep.distance, dst);
        let lower = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThan, proposal, old);
        let [next, used] = self.graph_if(
            lower,
            |f| {
                f.graph_store(sweep.distance, dst, proposal);
                let written = f.record(trace, used, ordinal)?;
                let link = f.native_word_at(pending, dst);
                let absent = f.body.b.ins().icmp_imm(IntCC::Equal, link, 0);
                let previous = f.body.b.ins().select(absent, next, link);
                f.graph_store(pending, dst, previous);
                let id = f.body.b.ins().iadd_imm(dst, 1);
                Ok([f.body.b.ins().select(absent, id, next), written])
            },
            |_| Ok([next, used]),
        )?;
        let following = self.native_word_at(links, slot);
        self.graph_jump(edge, &[following, next, used]);
        self.body.b.switch_to_block(done);
        Ok(self.graph_params::<1>(done)[0])
    }

    fn relax_fixed_point(&mut self, schedule: Schedule, tail: &NativeTailLoop) -> Result<()> {
        let Relaxation {
            edges,
            seed,
            cap,
            bounded_seed,
        } = schedule.proof;
        let fallback = self.graph_block(0);
        let zero = self.iconst(0);
        let one = self.iconst(1);
        let cap = self.word(cap)?;
        let graph = self.word(edges)?;
        let triples = self.body.handle(Helper::Data, &[graph])?;
        let count = self.buffer_length(edges, graph)?;
        let source = self.word(seed)?;
        let vertices = self.body.raw(Helper::Length, &[source])?;
        let portable = self.iconst(mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX);
        let max_index = self.body.b.ins().umax(count, vertices);
        let valid = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, max_index, portable);
        self.graph_guard(valid, fallback);

        // Keep the seed intact for the original checked loop. Bulk copy
        // if the producer already proves an upper bound on every element.
        let (distance, highest) = if bounded_seed {
            let status = self.call("mech_thin_flow_copy_words", &[schedule.output, source])?;
            self.check_status(status);
            (self.body.handle(Helper::DataMut, &[schedule.output])?, cap)
        } else {
            let distance = self.graph_output(schedule.output, vertices)?;
            let initial = self.body.handle(Helper::Data, &[source])?;
            let [highest] = self.graph_scan(zero, vertices, [zero], |f, i, [max]| {
                let value = f.native_word_at(initial, i);
                f.graph_store(distance, i, value);
                Ok([f.body.b.ins().umax(max, value)])
            })?;
            (distance, highest)
        };
        let room = self.body.b.ins().bnot(cap);
        let safe = self
            .body
            .b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, highest, room);
        self.graph_guard(safe, fallback);
        let sweep = Sweep {
            bounded_seed,
            fallback,
            count,
            vertices,
            triples,
            distance,
            cap,
        };
        let trace = schedule
            .history
            .map(|h| self.relaxation_trace(h, count))
            .transpose()?;
        let used = if let Some(t) = trace {
            self.replay_updates(sweep, t, count)?
        } else {
            zero
        };
        let pass = self.graph_block(1);
        let done = self.graph_block(1);
        self.graph_jump(pass, &[used]);
        self.body.b.switch_to_block(pass);
        let [used] = self.graph_params(pass);
        // Stream through the contiguous triples in the validation pass.
        let [_, dirty, written] = self.graph_scan(
            zero,
            count,
            [triples, zero, used],
            |f, index, [ptr, dirty, used]| {
                let (changed, proposals) = f.proposal(sweep, ptr);
                let next = f.body.b.ins().iadd_imm(ptr, 24);
                f.graph_if(
                    changed,
                    |f| {
                        f.apply_minima(distance, proposals);
                        let written = f.record(trace, used, index)?;
                        Ok([next, one, written])
                    },
                    |_| Ok([next, dirty, used]),
                )
            },
        )?;
        let more = self.graph_block(0);
        self.body
            .b
            .ins()
            .brif(dirty, more, &[], done, &[written.into()]);
        self.body.b.switch_to_block(more);
        // The scratch is optional. Keep streaming full passes for graphs
        // that would require more than two MiB of extra indexing storage.
        let size = self.body.b.ins().iadd(vertices, count);
        let bounded =
            self.body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, size, (2 << 20) / 16);
        let sparse = self.graph_block(0);
        self.body
            .b
            .ins()
            .brif(bounded, sparse, &[], pass, &[written.into()]);
        self.body.b.switch_to_block(sparse);
        let written = self.propagate(sweep, schedule.scratch, size, highest, trace, written)?;
        self.graph_jump(done, &[written]);
        self.body.b.switch_to_block(done);
        let [written] = self.graph_params(done);
        if let Some(t) = trace {
            self.body
                .b
                .ins()
                .store(MemFlags::trusted(), written, t.count, 0);
        }
        self.write(tail.returned(), &[schedule.output])?;
        self.graph_jump(self.blocks[tail.exit() as usize], &[]);
        self.body.b.switch_to_block(fallback);
        Ok(())
    }
}
