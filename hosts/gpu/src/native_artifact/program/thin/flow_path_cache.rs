//! Emit a checked sparse linear projection for repeated weight updates.
//!
//! Each reachable vertex has a parent in a breadth-first tree. For every
//! other edge we require two children of the same parent. Their common path
//! cancels, so the two shortest-path inequalities reduce to |a-b| <= c on
//! just three input weights. Tree edges satisfy the inequalities by construction.
//! Thus all root paths are optimal, including with zero weights and ties.
//! Disconnected targets remain at the cap. Clipping nonnegative path costs
//! at the cap preserves the result. A failed guard returns to serial execution.
//!
//! The bounded trace contains only input offsets, constant terms, and triangle
//! inequalities. No previous distances are reused. It is private to a worker
//! and an invocation. No pointers to host memory survive a dispatch.
use super::relaxation::certificate::Projection;
use super::{Block, Flow, Helper, IntCC, MemFlags, Result, Value, Variable, types};
use cranelift_codegen::ir::InstBuilder;

const CAPACITY: i64 = 8192;
const FINISH: u64 = 1 << 63;
const TRIANGLE: u64 = 1 << 62;
const SHIFT: i64 = 20;
const FIELD: i64 = (1 << SHIFT) - 1;
const HEADER: i64 = 5;

pub(super) struct Cache {
    proof: Projection,
    record: Value,
    temp: Value,
    input: Variable,
    count: Variable,
    cursor: Variable,
    evaluate: Block,
}

#[derive(Clone, Copy)]
struct Network {
    heads: Value,

    seen: Value,
    parent: Value,
    cost: Value,
    queue: Value,
    selected: Value,
    size: Value,
}

impl Flow<'_, '_, '_> {
    fn require_path(&mut self, ok: Value) {
        self.graph_guard(ok, self.body.failure);
    }
    fn path_bound(&mut self, index: Value, len: Value) {
        let valid = self.body.b.ins().icmp(IntCC::UnsignedLessThan, index, len);
        self.require_path(valid)
    }
    fn path_equal(&mut self, x: Value, y: Value) {
        let valid = self.body.b.ins().icmp(IntCC::Equal, x, y);
        self.require_path(valid);
    }
    fn path_offset(&mut self, base: Value, n: Value) -> Value {
        let bytes = self.body.b.ins().ishl_imm(n, 3);
        self.body.b.ins().iadd(base, bytes)
    }
    fn path_append(&mut self, data: Value, pos: Value, value: Value) -> Value {
        let fits = self
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, pos, CAPACITY);
        self.require_path(fits);
        self.graph_store(data, pos, value);
        self.body.b.ins().iadd_imm(pos, 1)
    }
}

impl Cache {
    pub(super) fn allocate(
        f: &mut Flow<'_, '_, '_>,
        proof: Projection,
        record: Value,
    ) -> Result<Self> {
        let zero = f.iconst(0);
        Ok(Self {
            proof,
            record,
            temp: f.body.handle(Helper::Zeroed, &[zero])?,
            input: f.body.b.declare_var(types::I64),
            count: f.body.b.declare_var(types::I64),
            cursor: f.body.b.declare_var(types::I64),
            evaluate: f.graph_block(0),
        })
    }

    // Replace each admitted weight by its one-based column in the
    // worker's private copy. The proof restricts every use to a comparison
    // with the cap and the payload of an emitted weighted edge.
    pub(super) fn enter(&self, f: &mut Flow<'_, '_, '_>, first: Value, count: Value) -> Result<()> {
        let cap = f.word(self.proof.cap)?;
        let input = f.word(self.proof.input)?;
        let n = f.body.raw(Helper::Length, &[input])?;
        let data = f.body.handle(Helper::Data, &[input])?;
        let ok = f
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, n, CAPACITY / 2);
        f.require_path(ok);
        f.path_bound(n, cap);
        let bounded = f.body.b.ins().icmp_imm(IntCC::SignedGreaterThan, cap, 0);
        f.require_path(bounded);
        f.body.b.def_var(self.input, data);
        f.body.b.def_var(self.count, n);
        let len = f.body.raw(Helper::Length, &[self.record])?;
        let hit = f.graph_block(0);
        let build = f.graph_block(0);
        f.body.b.ins().brif(len, hit, &[], build, &[]);
        f.body.b.switch_to_block(hit);
        let capacity = f.iconst(CAPACITY as u64);
        f.path_equal(len, capacity);
        let record = f.body.handle(Helper::Data, &[self.record])?;
        for (i, value) in [first, count, n].into_iter().enumerate() {
            let old = f
                .body
                .b
                .ins()
                .load(types::I64, MemFlags::trusted(), record, (i * 8) as i32);
            f.path_equal(value, old);
        }
        let mask = f.body.b.ins().iadd_imm(record, HEADER * 8);
        let zero = f.iconst(0);
        f.graph_scan(zero, n, [], |f, i, []| {
            let w = f.native_word_at(data, i);
            let active = f.body.b.ins().icmp(IntCC::UnsignedLessThan, w, cap);
            let bit = f.body.b.ins().uextend(types::I64, active);
            let previous = f.native_word_at(mask, i);
            f.path_equal(bit, previous);
            Ok([])
        })?;
        f.graph_jump(self.evaluate, &[]);
        f.body.b.switch_to_block(build);
        let capacity = f.iconst(CAPACITY as u64);
        let record = f.graph_output(self.record, capacity)?;
        for (i, value) in [first, count, n].into_iter().enumerate() {
            f.body
                .b
                .ins()
                .store(MemFlags::trusted(), value, record, (i * 8) as i32);
        }
        let mask = f.body.b.ins().iadd_imm(record, HEADER * 8);
        let cursor = f.body.b.ins().iadd_imm(n, HEADER);
        f.body.b.def_var(self.cursor, cursor);
        // The capture remains immutable. A new worker-only allocation
        // holds the symbols and is disjoint from the reduction scratch.
        let symbolic = f.body.handle(Helper::Zeroed, &[n])?;
        let ptr = f.body.handle(Helper::DataMut, &[symbolic])?;
        let zero = f.iconst(0);
        f.graph_scan(zero, n, [], |f, i, []| {
            let w = f.native_word_at(data, i);
            let active = f.body.b.ins().icmp(IntCC::UnsignedLessThan, w, cap);
            let bit = f.body.b.ins().uextend(types::I64, active);
            let id = f.body.b.ins().iadd_imm(i, 1);
            let v = f.body.b.ins().select(active, id, cap);
            f.graph_store(mask, i, bit);
            f.graph_store(ptr, i, v);
            Ok([])
        })?;
        f.write(self.proof.input, &[symbolic])?;
        if let Some((base, len)) = f
            .invariant_word_views
            .view(self.proof.input)
            .or(f.stable_word_views[self.proof.input.get() as usize])
        {
            f.body.b.def_var(base, ptr);
            f.body.b.def_var(len, n);
        }
        Ok(())
    }

    pub(super) fn emit(&self, f: &mut Flow<'_, '_, '_>, site: u32, worker: Value) -> Result<()> {
        if site != self.proof.start {
            return Ok(());
        }
        let extract = f.graph_block(0);
        let ordinary = f.graph_block(0);
        f.body.b.ins().brif(worker, extract, &[], ordinary, &[]);
        f.body.b.switch_to_block(extract);
        let graph = self.index(f)?;
        let data = f.body.handle(Helper::DataMut, &[self.record])?;
        let cursor = f.body.b.use_var(self.cursor);
        let zero = f.iconst(0);
        let sources = f.iconst(self.proof.count - 1);
        let targets = f.iconst(self.proof.count);
        let cap = f.word(self.proof.cap)?;
        let [next] = f.graph_scan(zero, sources, [cursor], |f, i, [pos]| {
            let start = graph.vertex(f, i);
            let pos = graph.tree(f, start, data, pos)?;
            let begin = f.body.b.ins().iadd_imm(i, 1);
            f.graph_scan(begin, targets, [pos], |f, j, [pos]| {
                let finish = graph.vertex(f, j);
                Ok([graph.path(f, data, pos, start, finish, cap)?])
            })
        })?;
        f.body.b.def_var(self.cursor, next);
        f.graph_jump(f.blocks[self.proof.latch as usize], &[]);
        f.body.b.switch_to_block(ordinary);
        Ok(())
    }

    fn index(&self, f: &mut Flow<'_, '_, '_>) -> Result<Network> {
        let vertices = f.word(self.proof.vertices)?;
        let edges = f.word(self.proof.edges)?;
        let triples = f.body.handle(Helper::Data, &[edges])?;
        let n = f.buffer_length(self.proof.edges, edges)?;
        let prefix = f.word(self.proof.prefix)?;
        let live = f.buffer_length(self.proof.prefix, prefix)?;
        let row = f.word(self.proof.selected)?;
        let selected = f.body.handle(Helper::Data, &[row])?;
        let len = f.body.raw(Helper::Length, &[row])?;
        let count = f.iconst(self.proof.count);
        f.path_equal(len, count);
        let max = f.body.b.ins().umax(vertices, n);
        let bounded = f
            .body
            .b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, max, 16384);
        f.require_path(bounded);
        // Five words per vertex, two directed three-word arcs per edge.
        let a = f.body.b.ins().imul_imm(vertices, 5);
        let b = f.body.b.ins().imul_imm(n, 6);
        let cells = f.body.b.ins().iadd(a, b);
        let heads = f.graph_output(self.temp, cells)?;
        let seen = f.path_offset(heads, vertices);
        let parent = f.path_offset(seen, vertices);
        let cost = f.path_offset(parent, vertices);
        let queue = f.path_offset(cost, vertices);
        let arcs = f.path_offset(queue, vertices);
        let zero = f.iconst(0);
        let cols = f.body.b.use_var(self.count);
        let cap = f.word(self.proof.cap)?;
        f.graph_scan(zero, vertices, [], |f, i, []| {
            f.graph_store(heads, i, zero);
            Ok([])
        })?;
        f.graph_scan(zero, n, [], |f, i, []| {
            let offset = f.body.b.ins().imul_imm(i, 24);
            let ptr = f.body.b.ins().iadd(triples, offset);
            let [x, y, w] =
                [0, 8, 16].map(|k| f.body.b.ins().load(types::I64, MemFlags::trusted(), ptr, k));
            let x = f.body.b.ins().iadd_imm(x, -1);
            let y = f.body.b.ins().iadd_imm(y, -1);
            let high = f.body.b.ins().umax(x, y);
            f.path_bound(high, vertices);
            // A constant term is distinguished from a column by the top bit.
            let variable = f.body.b.ins().icmp(IntCC::UnsignedLessThan, i, live);
            let ordinal = f.body.b.ins().iadd_imm(w, -1);
            let valid = f.body.b.ins().icmp(IntCC::UnsignedLessThan, ordinal, cols);
            let invalid = f.body.b.ins().band_not(variable, valid);
            f.body.reject(invalid, f.body.failure);
            let constant = f.body.b.ins().umin(w, cap);
            let value = f.body.b.ins().bor_imm(constant, FINISH as i64);
            let label = f.body.b.ins().select(variable, ordinal, value);
            let doubled = f.body.b.ins().ishl_imm(offset, 1);
            let base = f.body.b.ins().iadd(arcs, doubled);
            for (j, (a, b)) in [(x, y), (y, x)].into_iter().enumerate() {
                let prev = f.native_word_at(heads, a);
                let edge = f.body.b.ins().iadd_imm(base, (24 * j) as i64);
                for (k, value) in [prev, b, label].into_iter().enumerate() {
                    f.body
                        .b
                        .ins()
                        .store(MemFlags::trusted(), value, edge, (8 * k) as i32);
                }
                f.graph_store(heads, a, edge);
            }
            Ok([])
        })?;
        Ok(Network {
            heads,
            seen,
            parent,
            cost,
            queue,
            selected,
            size: vertices,
        })
    }

    pub(super) fn finish(
        &self,
        f: &mut Flow<'_, '_, '_>,
        output: Value,
        limit: Value,
    ) -> Result<()> {
        let record = f.body.handle(Helper::DataMut, &[self.record])?;
        let total = f.body.b.use_var(self.cursor);
        let pairs = self.proof.count * (self.proof.count - 1) / 2;
        let bound = f.iconst(CAPACITY as u64 / pairs + 1);
        f.path_bound(limit, bound);
        let answers = f.body.b.ins().imul_imm(limit, pairs as i64);
        f.body.b.ins().store(MemFlags::trusted(), total, record, 24);
        f.body
            .b
            .ins()
            .store(MemFlags::trusted(), answers, record, 32);
        f.graph_jump(self.evaluate, &[]);
        f.body.b.switch_to_block(self.evaluate);
        let record = f.body.handle(Helper::Data, &[self.record])?;
        let total = f
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), record, 24);
        let answers = f
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), record, 32);
        let out = f.graph_output(output, answers)?;
        let weights = f.body.b.use_var(self.input);
        let n = f.body.b.use_var(self.count);
        let begin = f.body.b.ins().iadd_imm(n, HEADER);
        let zero = f.iconst(0);
        let cap = f.word(self.proof.cap)?;
        // All columns and record offsets below were checked at construction.
        // A hit requires identical bounds and the same immutable captures.
        let [_, used] = f.graph_scan(begin, total, [zero, zero], |f, i, [sum, used]| {
            let event = f.native_word_at(record, i);
            let read = f
                .body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, event, TRIANGLE as i64);
            f.graph_if(
                read,
                |f| {
                    let w = f.native_word_at(weights, event);
                    let add = f.body.b.ins().iadd(sum, w);
                    Ok([f.body.b.ins().umin(add, cap), used])
                },
                |f| {
                    let last = f.body.b.ins().icmp_imm(IntCC::SignedLessThan, event, 0);
                    f.graph_if(
                        last,
                        |f| {
                            let term = f.body.b.ins().band_imm(event, i64::MAX);
                            let add = f.body.b.ins().iadd(sum, term);
                            let answer = f.body.b.ins().umin(add, cap);
                            f.path_bound(used, answers);
                            f.graph_store(out, used, answer);
                            Ok([zero, f.body.b.ins().iadd_imm(used, 1)])
                        },
                        |f| {
                            let [a, b, c] = [0, SHIFT, 2 * SHIFT].map(|shift| {
                                let shifted = f.body.b.ins().ushr_imm(event, shift);
                                let index = f.body.b.ins().band_imm(shifted, FIELD);
                                f.native_word_at(weights, index)
                            });
                            let delta = f.body.b.ins().isub(a, b);
                            let abs = f.body.b.ins().iabs(delta);
                            let valid = f.body.b.ins().icmp(IntCC::UnsignedLessThanOrEqual, abs, c);
                            f.require_path(valid);
                            Ok([sum, used])
                        },
                    )
                },
            )
        })?;
        f.path_equal(used, answers);
        Ok(())
    }
}

impl Network {
    fn vertex(&self, f: &mut Flow<'_, '_, '_>, index: Value) -> Value {
        let v = f.native_word_at(self.selected, index);
        let id = f.body.b.ins().iadd_imm(v, -1);
        f.path_bound(id, self.size);
        id
    }

    fn tree(
        &self,
        f: &mut Flow<'_, '_, '_>,
        root: Value,
        record: Value,
        pos: Value,
    ) -> Result<Value> {
        let zero = f.iconst(0);
        let one = f.iconst(1);
        f.graph_scan(zero, self.size, [], |f, i, []| {
            f.graph_store(self.seen, i, zero);
            Ok([])
        })?;
        f.graph_store(self.seen, root, one);
        f.graph_store(self.parent, root, root);
        f.graph_store(self.cost, root, zero);
        f.graph_store(self.queue, zero, root);
        let head = f.graph_block(3);
        let pop = f.graph_block(0);
        let arc = f.graph_block(3);
        let visit = f.graph_block(0);
        let done = f.graph_block(1);
        f.graph_jump(head, &[zero, one, pos]);
        f.body.b.switch_to_block(head);
        let [read, tail, pos] = f.graph_params(head);
        let empty = f.body.b.ins().icmp(IntCC::Equal, read, tail);
        f.body.b.ins().brif(empty, done, &[pos.into()], pop, &[]);
        f.body.b.switch_to_block(pop);
        let src = f.native_word_at(self.queue, read);
        let next = f.body.b.ins().iadd_imm(read, 1);
        let first = f.native_word_at(self.heads, src);
        let parent = f.native_word_at(self.parent, src);
        f.graph_jump(arc, &[first, tail, pos]);
        f.body.b.switch_to_block(arc);
        let [ptr, tail, pos] = f.graph_params(arc);
        f.body.b.ins().brif(
            ptr,
            visit,
            &[],
            head,
            &[next.into(), tail.into(), pos.into()],
        );
        f.body.b.switch_to_block(visit);
        let [following, dst, label] =
            [0, 8, 16].map(|k| f.body.b.ins().load(types::I64, MemFlags::trusted(), ptr, k));
        let known = f.native_word_at(self.seen, dst);
        let [tail, pos] = f.graph_if(
            known,
            |f| {
                // Check every non-tree edge once. Parent links are unique
                // only for simple graphs, so parallel arcs must match labels.
                let prev = f.native_word_at(self.parent, dst);
                let forward = f.body.b.ins().icmp(IntCC::Equal, prev, src);
                let back = f.body.b.ins().icmp(IntCC::Equal, parent, dst);
                let tree = f.body.b.ins().bor(forward, back);
                let [pos] = f.graph_if(
                    tree,
                    |f| {
                        let child = f.body.b.ins().select(forward, dst, src);
                        let old = f.native_word_at(self.cost, child);
                        f.path_equal(old, label);
                        Ok([pos])
                    },
                    |f| {
                        f.path_equal(parent, prev);
                        let check = f.body.b.ins().icmp(IntCC::UnsignedLessThan, src, dst);
                        f.graph_if(
                            check,
                            |f| {
                                let a = f.native_word_at(self.cost, src);
                                let b = f.native_word_at(self.cost, dst);
                                let any = f.body.b.ins().bor(a, b);
                                let any = f.body.b.ins().bor(any, label);
                                let variable = f.body.b.ins().icmp_imm(
                                    IntCC::SignedGreaterThanOrEqual,
                                    any,
                                    0,
                                );
                                f.require_path(variable);
                                let mid = f.body.b.ins().ishl_imm(b, SHIFT);
                                let hi = f.body.b.ins().ishl_imm(label, 2 * SHIFT);
                                let fields = f.body.b.ins().bor(a, mid);
                                let packed = f.body.b.ins().bor(fields, hi);
                                let event = f.body.b.ins().bor_imm(packed, TRIANGLE as i64);
                                Ok([f.path_append(record, pos, event)])
                            },
                            |_| Ok([pos]),
                        )
                    },
                )?;
                Ok([tail, pos])
            },
            |f| {
                // Each vertex can enter only once, so the queue is bounded by V.
                f.graph_store(self.seen, dst, one);
                f.graph_store(self.parent, dst, src);
                f.graph_store(self.cost, dst, label);
                f.graph_store(self.queue, tail, dst);
                Ok([f.body.b.ins().iadd_imm(tail, 1), pos])
            },
        )?;
        f.graph_jump(arc, &[following, tail, pos]);
        f.body.b.switch_to_block(done);
        Ok(f.graph_params::<1>(done)[0])
    }

    fn path(
        &self,
        f: &mut Flow<'_, '_, '_>,
        data: Value,
        pos: Value,
        root: Value,
        end: Value,
        cap: Value,
    ) -> Result<Value> {
        let known = f.native_word_at(self.seen, end);
        let node = f.body.b.ins().select(known, end, root);
        let zero = f.iconst(0);
        let base = f.body.b.ins().select(known, zero, cap);
        let head = f.graph_block(3);
        let step = f.graph_block(0);
        let done = f.graph_block(0);
        f.graph_jump(head, &[node, base, pos]);
        f.body.b.switch_to_block(head);
        let [v, base, cursor] = f.graph_params(head);
        let at_root = f.body.b.ins().icmp(IntCC::Equal, v, root);
        f.body.b.ins().brif(at_root, done, &[], step, &[]);
        f.body.b.switch_to_block(step);
        let value = f.native_word_at(self.cost, v);
        let fixed = f.body.b.ins().icmp_imm(IntCC::SignedLessThan, value, 0);
        let [sum, next] = f.graph_if(
            fixed,
            |f| {
                let k = f.body.b.ins().band_imm(value, i64::MAX);
                let add = f.body.b.ins().iadd(base, k);
                Ok([f.body.b.ins().umin(add, cap), cursor])
            },
            |f| Ok([base, f.path_append(data, cursor, value)]),
        )?;
        let up = f.native_word_at(self.parent, v);
        f.graph_jump(head, &[up, sum, next]);
        f.body.b.switch_to_block(done);
        let finish = f.body.b.ins().bor_imm(base, FINISH as i64);
        Ok(f.path_append(data, cursor, finish))
    }
}
