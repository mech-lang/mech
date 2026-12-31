//! Generate the complete schedule as native loops. Only the generic team
//! barrier crosses into the host. All offsets here are bytes, buffers are
//! disjoint, and the caller provides zeroed scratch (including tail lanes).
use super::*;
use crate::batched::{BatchedExecutionError, aot};
use cranelift_codegen::ir::{
    AbiParam, FuncRef, InstBuilder, MemFlags, Type, Value, condcodes::IntCC, types::*,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{Linkage, Module, ModuleError};

mod pairs;
mod panel;

fn error(e: ModuleError) -> BatchedExecutionError {
    BatchedExecutionError::Native(e.to_string())
}

struct Code<'a> {
    f: FunctionBuilder<'a>,
    functions: BTreeMap<String, FuncRef>,
    input: Value,
    output: Value,
    scratch: Value,
    worker: Value,
    barrier: Value,
    workers: usize,
}
impl Code<'_> {
    fn constant(&mut self, n: usize) -> Value {
        self.f.ins().iconst(I64, n as i64)
    }
    fn offset(&mut self, x: Value, offset: usize) -> Value {
        self.f.ins().iadd_imm(x, offset as i64)
    }
    fn scaled(&mut self, x: Value, stride: usize) -> Value {
        self.f.ins().imul_imm(x, stride as i64)
    }
    fn at(&mut self, x: Value, i: Value, stride: usize) -> Value {
        let delta = self.scaled(i, stride);
        self.f.ins().iadd(x, delta)
    }
    fn load(&mut self, ty: Type, src: Value, offset: usize) -> Value {
        self.f
            .ins()
            .load(ty, MemFlags::new(), src, i32::try_from(offset).unwrap())
    }
    fn store(&mut self, v: Value, dst: Value, offset: usize) {
        self.f
            .ins()
            .store(MemFlags::new(), v, dst, i32::try_from(offset).unwrap());
    }
    fn call(&mut self, name: &str, args: &[Value]) -> Option<Value> {
        let call = self.f.ins().call(self.functions[name], args);
        self.f.inst_results(call).first().copied()
    }
    fn sync(&mut self) {
        if self.workers > 1 {
            self.call("mech_array_barrier", &[self.barrier]);
        }
    }
    fn guard(&mut self, x: Value, condition: IntCC, expected: usize) {
        let ok = self.f.ins().icmp_imm(condition, x, expected as i64);
        let pass = self.f.create_block();
        let fail = self.f.create_block();
        self.f.ins().brif(ok, pass, &[], fail, &[]);
        self.f.switch_to_block(fail);
        let code = self.f.ins().iconst(I32, 1);
        self.f.ins().return_(&[code]);
        self.f.switch_to_block(pass);
    }
    fn range(&mut self, begin: Value, end: Value, body: impl FnOnce(&mut Self, Value)) {
        let head = self.f.create_block();
        let step = self.f.create_block();
        let exit = self.f.create_block();
        self.f.append_block_param(head, I64);
        self.f.ins().jump(head, &[begin.into()]);
        self.f.switch_to_block(head);
        let i = self.f.block_params(head)[0];
        let more = self.f.ins().icmp(IntCC::UnsignedLessThan, i, end);
        self.f.ins().brif(more, step, &[], exit, &[]);
        self.f.switch_to_block(step);
        body(self, i);
        let next = self.offset(i, 1);
        self.f.ins().jump(head, &[next.into()]);
        self.f.switch_to_block(exit);
    }
    fn repeat(&mut self, n: usize, body: impl FnOnce(&mut Self, Value)) {
        let zero = self.constant(0);
        let end = self.constant(n);
        self.range(zero, end, body)
    }
    fn partition(&mut self, n: usize) -> (Value, Value) {
        let span = n.div_ceil(self.workers);
        let start = self.scaled(self.worker, span);
        let limit = self.offset(start, span);
        let n = self.constant(n);
        let end = self.f.ins().umin(limit, n);
        (start, end)
    }
    fn active(&mut self, block: Value, extent: usize) -> Value {
        let first = self.scaled(block, TILE);
        let n = self.constant(extent);
        let remaining = self.f.ins().isub(n, first);
        let tile = self.constant(TILE);
        self.f.ins().umin(remaining, tile)
    }
}

pub(super) fn schedule(plan: &Plan, layout: &Layout) -> Result<Vec<u8>> {
    aot::emit_native_object("array_schedule", |module| {
        let mut context = module.make_context();
        let mut sig = module.make_signature();
        sig.params.extend([I64; 9].map(AbiParam::new));
        sig.returns.push(AbiParam::new(I32));
        let entry = module
            .declare_function("mech_array", Linkage::Export, &sig)
            .map_err(error)?;
        context.func.signature = sig;
        let mut builder = FunctionBuilderContext::new();
        let mut f = FunctionBuilder::new(&mut context.func, &mut builder);
        let start = f.create_block();
        f.append_block_params_for_function_params(start);
        f.switch_to_block(start);
        let mut functions = BTreeMap::new();
        let mut import = |name: &str, params: &[Type], returns: &[Type]| {
            let mut sig = module.make_signature();
            sig.params.extend(params.iter().copied().map(AbiParam::new));
            sig.returns
                .extend(returns.iter().copied().map(AbiParam::new));
            let id = module
                .declare_function(name, Linkage::Import, &sig)
                .map_err(error)?;
            functions.insert(name.to_string(), module.declare_func_in_func(id, f.func));
            Ok::<_, BatchedExecutionError>(())
        };
        if layout.workers > 1 {
            import("mech_array_barrier", &[I64], &[])?;
        }
        match plan {
            Plan::Stream(_) => {
                import("mech_stream", &[I64; 4], &[I32])?;
                import("mech_observe", &[I64; 2], &[I32])?;
            }
            Plan::Products(p) => {
                for depth in [p.inner, p.depth] {
                    import(&symbol(depth), &[I64; 3], &[])?;
                }
                for step in &p.steps {
                    if let products::Step::Map(name) = step {
                        import(name, &[I64, I64, F32, I64], &[F32])?;
                    }
                }
            }
        }
        let &[input, n, output, m, scratch, s, worker, workers, barrier] = f.block_params(start)
        else {
            unreachable!()
        };
        let mut c = Code {
            f,
            functions,
            input,
            output,
            scratch,
            worker,
            barrier,
            workers: layout.workers,
        };
        // Every worker checks the identical shape contract before any
        // scratch write, synchronization or publication.
        for (x, expected) in [
            (n, layout.input_bytes),
            (m, layout.output_bytes),
            (s, layout.scratch_bytes),
            (workers, layout.workers),
        ] {
            c.guard(x, IntCC::Equal, expected);
        }
        c.guard(worker, IntCC::UnsignedLessThan, layout.workers);
        match plan {
            Plan::Stream(p) => c.stream(p),
            Plan::Products(p) => c.products(p),
        }
        let zero = c.f.ins().iconst(I32, 0);
        c.f.ins().return_(&[zero]);
        c.f.seal_all_blocks();
        c.f.finalize();
        module.define_function(entry, &mut context).map_err(error)?;
        Ok(())
    })
    .map_err(|e| format!("{e:?}"))
}

fn symbol(depth: usize) -> String {
    format!("mech_product_{TILE}_{depth}_{TILE}")
}

impl Code<'_> {
    fn buffer(&mut self, words: usize) -> Value {
        use cranelift_codegen::ir::{StackSlotData, StackSlotKind};
        let slot = self.f.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            (words * 8) as u32,
            4,
        ));
        self.f.ins().stack_addr(I64, slot, 0)
    }

    // A worker cannot return early across a team barrier. Keep failures
    // local to the invocation and reject publication after the last sync.
    fn remember_failure(&mut self, fault: Value, status: Value) {
        let previous = self.load(I32, fault, 0);
        let failed = self.f.ins().bor(previous, status);
        self.store(failed, fault, 0);
    }

    fn stream(&mut self, p: &stream::Stream) {
        let (n, w) = (p.n, p.width);
        let count = self.load(I64, self.input, p.count);
        self.guard(count, IntCC::Equal, n);
        let turns = self.load(I64, self.input, p.turns);
        // Bound scalar pair visits before entering a potentially long loop.
        self.guard(
            turns,
            IntCC::UnsignedLessThanOrEqual,
            1_000_000_000_000_000 / (n * n * w),
        );
        let scale = self.load(F64, self.input, p.scale);
        let first = self.scratch;
        let bytes = n.next_multiple_of(TILE) * (w + 1) * 8;
        let second = self.offset(first, bytes);
        let local = self.offset(second, bytes);
        let (begin, end) = self.partition(n.div_ceil(TILE));
        let lo = self.scaled(begin, TILE);
        let hi = self.scaled(end, TILE);
        let size = self.constant(n);
        let hi = self.f.ins().umin(hi, size);
        let fault = self.buffer(1);
        let clear = self.f.ins().iconst(I32, 0);
        self.store(clear, fault, 0);
        let factor = self.f.ins().f64const(p.initial.factor());
        self.range(lo, hi, |c, i| {
            let src = c.at(c.input, i, 8 * w);
            let dst = c.at(first, i, 8 * (w + 1));
            let other = c.at(local, i, 8 * w);
            for j in 0..w {
                let x = c.load(F64, src, p.source + 8 * j);
                c.store(x, dst, 8 * j);
                let y = c.f.ins().fmul(factor, x);
                let bits = c.f.ins().bitcast(I64, MemFlags::new(), y);
                let magnitude = c.f.ins().band_imm(bits, i64::MAX);
                let bad = c.f.ins().icmp_imm(
                    IntCC::UnsignedGreaterThanOrEqual,
                    magnitude,
                    f64::INFINITY.to_bits() as i64,
                );
                let bad = c.f.ins().uextend(I32, bad);
                c.remember_failure(fault, bad);
                c.store(y, other, 8 * j);
            }
            let col = c.at(c.input, i, 8);
            let v = c.load(F64, col, p.column);
            c.store(v, dst, 8 * w);
        });
        let group = w * TILE;
        let frame = self.buffer(2 * group + w + 1);
        let args = self.buffer(3 * group + 1);
        let result = self.buffer(2 * group);
        self.store(scale, args, 24 * group);
        let zero = self.constant(0);
        let words = self.constant(n * (w + 1));
        // Source rows are immutable for one visit. The barrier is outside
        // the tile loop. A single worker has no synchronization overhead.
        self.range(zero, turns, |c, t| {
            c.sync();
            let odd = c.f.ins().band_imm(t, 1);
            let src = c.f.ins().select(odd, second, first);
            let dst = c.f.ins().select(odd, first, second);
            let update = |c: &mut Self, b: Value, partials: Option<Value>| {
                let read = c.at(src, b, 8 * TILE * (w + 1));
                let write = c.at(dst, b, 8 * TILE * (w + 1));
                let carrier = c.at(local, b, 8 * group);
                for lane in 0..TILE {
                    for j in 0..w {
                        let i = j * TILE + lane;
                        let mut x = c.load(F64, read, 8 * (lane * (w + 1) + j));
                        let mut y = c.load(F64, carrier, 8 * (lane * w + j));
                        // Duplicate a real destination in unused SIMD lanes.
                        // Dummy zeros can cause spurious domain errors.
                        if n % TILE != 0 && lane >= n % TILE {
                            let tail = c.f.ins().icmp_imm(IntCC::Equal, b, (n / TILE) as i64);
                            let first_x = c.load(F64, read, 8 * j);
                            let first_y = c.load(F64, carrier, 8 * j);
                            x = c.f.ins().select(tail, first_x, x);
                            y = c.f.ins().select(tail, first_y, y);
                        }
                        if partials.is_none() {
                            c.store(zero, frame, 8 * i);
                            c.store(x, frame, 8 * (group + w + 1 + i));
                        }
                        c.store(x, args, 8 * i);
                        c.store(y, args, 8 * (group + i));
                    }
                }
                // The checked stream stride is exactly w+1. The tail
                // contains extra destinations only, never extra sources.
                if let Some(sums) = partials {
                    let sums = c.at(sums, b, 8 * group);
                    let clear = c.f.ins().splat(I64X2, zero);
                    for j in 0..w {
                        for pair in 0..TILE / 2 {
                            let at = 16 * (pair * w + j);
                            let z = c.load(F64X2, sums, at);
                            c.store(z, args, 8 * (2 * group + j * TILE + 2 * pair));
                            c.store(clear, sums, at);
                        }
                    }
                } else {
                    let status = c.call("mech_stream", &[frame, size, src, words]).unwrap();
                    c.remember_failure(fault, status);
                    for i in (0..group).step_by(2) {
                        let z = c.load(F64X2, frame, 8 * i);
                        c.store(z, args, 8 * (2 * group + i));
                    }
                }
                let status = c.call("mech_observe", &[args, result]).unwrap();
                c.remember_failure(fault, status);
                // The observer makes no writes on failure. Supply a defined
                // private carrier so all workers can finish the remaining turns.
                let failed = c.f.create_block();
                let resume = c.f.create_block();
                c.f.ins().brif(status, failed, &[], resume, &[]);
                c.f.switch_to_block(failed);
                for i in 0..2 * group {
                    c.store(zero, result, 8 * i);
                }
                c.f.ins().jump(resume, &[]);
                c.f.switch_to_block(resume);
                for lane in 0..TILE {
                    for j in 0..w {
                        let i = j * TILE + lane;
                        let x = c.load(F64, result, 8 * i);
                        let y = c.load(F64, result, 8 * (group + i));
                        c.store(x, write, 8 * (lane * (w + 1) + j));
                        c.store(y, carrier, 8 * (lane * w + j));
                    }
                    let offset = 8 * (lane * (w + 1) + w);
                    let invariant = c.load(F64, read, offset);
                    c.store(invariant, write, offset);
                }
            };
            if let Some(pairs) = &p.pairs {
                let ordinary = c.f.create_block();
                let done = c.f.create_block();
                let sums = c.offset(local, n * w * 8);
                let weight = c.checked_weight(p, src, ordinary);
                c.paired_stream(p, pairs, t, src, sums, weight, |c, tile| {
                    update(c, tile, Some(sums))
                });
                c.f.ins().jump(done, &[]);
                c.f.switch_to_block(ordinary);
                c.range(begin, end, |c, b| update(c, b, None));
                c.f.ins().jump(done, &[]);
                c.f.switch_to_block(done);
            } else {
                c.range(begin, end, |c, b| update(c, b, None));
            }
        });
        if p.pairs.is_some() {
            // Pair blocks use cyclic ownership, publication uses contiguous rows.
            self.sync();
        }
        let failed = self.load(I32, fault, 0);
        self.guard(failed, IntCC::Equal, 0);
        // Each worker publishes only its own rows. This also handles an
        // empty iteration domain, in which case the initial carrier wins.
        let odd = self.f.ins().band_imm(turns, 1);
        let final_rows = self.f.ins().select(odd, second, first);
        self.range(lo, hi, |c, i| {
            let src = c.at(final_rows, i, 8 * (w + 1));
            let dst = c.at(c.output, i, 8 * w);
            for j in 0..w {
                let x = c.load(F64, src, 8 * j);
                c.store(x, dst, 8 * j);
            }
        });
    }
}
impl Code<'_> {
    // Two butterfly stages transpose a 4x4 f32 block without scalar
    // extraction. The same copy works for row packing and tile publication.
    fn zip(&mut self, a: Value, b: Value, bytes: u8, high: bool) -> Value {
        use cranelift_codegen::ir::ConstantData;
        let base = if high { 8 } else { 0 };
        let mut mask = Vec::with_capacity(16);
        for i in 0..8 / bytes {
            for input in [0, 16] {
                let first = base + input + i * bytes;
                mask.extend(first..first + bytes);
            }
        }
        let mask = self.f.func.dfg.immediates.push(ConstantData::from(mask));
        self.f.ins().shuffle(a, b, mask)
    }

    fn transpose4(&mut self, from: Value, src_stride: usize, to: Value, dst_stride: usize) {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| self.load(I8X16, from, 4 * i * src_stride));
        for (pair, high) in [false, true].into_iter().enumerate() {
            let x = self.zip(a, b, 4, high);
            let y = self.zip(c, d, 4, high);
            for (i, upper) in [false, true].into_iter().enumerate() {
                let row = self.zip(x, y, 8, upper);
                self.store(row, to, 4 * (2 * pair + i) * dst_stride);
            }
        }
    }

    fn pack_block(&mut self, from: Value, to: Value, depth: usize) {
        self.repeat(depth / 4, |c, k| {
            let src = c.at(from, k, 16);
            let dst = c.at(to, k, 16 * TILE);
            for lane in (0..TILE).step_by(4) {
                let x = c.offset(src, 4 * lane * depth);
                let y = c.offset(dst, 4 * lane);
                c.transpose4(x, depth, y, TILE);
            }
        });
    }

    // Both operands of a register product are packed as [block,k,lane].
    // Transposed views change the source strides, not the input matrices.
    fn pack(&mut self, base: Value, dst: Value, outer: usize, depth: usize, transposed: bool) {
        let (begin, end) = self.partition(outer.div_ceil(TILE));
        let (outer_stride, k_stride) = if transposed {
            (4, 4 * outer)
        } else {
            (4 * depth, 4)
        };
        let zero = self.constant(0);
        self.range(begin, end, |c, b| {
            let from = c.at(base, b, TILE * outer_stride);
            let to = c.at(dst, b, 4 * TILE * depth);
            if outer % TILE == 0 && transposed {
                c.repeat(depth, |c, k| {
                    let src = c.at(from, k, k_stride);
                    let dst = c.at(to, k, 4 * TILE);
                    for lane in (0..TILE).step_by(4) {
                        let v = c.load(I8X16, src, 4 * lane);
                        c.store(v, dst, 4 * lane);
                    }
                });
                return;
            }
            if outer % TILE == 0 && depth % 4 == 0 && !transposed {
                c.pack_block(from, to, depth);
                return;
            }
            let active = c.active(b, outer);
            c.range(zero, active, |c, lane| {
                let src = c.at(from, lane, outer_stride);
                let dst = c.at(to, lane, 4);
                c.repeat(depth, |c, k| {
                    let x = c.at(src, k, k_stride);
                    let y = c.at(dst, k, TILE * 4);
                    let v = c.load(F32, x, 0);
                    c.store(v, y, 0);
                });
            });
        });
    }

    fn contract(
        &mut self,
        panels: [Value; 2],
        shape: [usize; 3],
        active: Value,
        tile: Value,
        dest: Value,
    ) {
        let [rows, depth, columns] = shape;
        let zero = self.constant(0);
        self.repeat(columns.div_ceil(TILE), |c, j| {
            let right = c.at(panels[1], j, 4 * TILE * depth);
            c.call(&symbol(depth), &[panels[0], right, tile]);
            let out = c.at(dest, j, 4 * TILE);
            if columns % TILE == 0 && rows % TILE == 0 {
                for row in (0..TILE).step_by(4) {
                    for col in (0..TILE).step_by(4) {
                        let src = c.offset(tile, 4 * (col * TILE + row));
                        let dst = c.offset(out, 4 * (row * columns + col));
                        c.transpose4(src, TILE, dst, columns);
                    }
                }
                return;
            }
            let valid = c.active(j, columns);
            c.range(zero, valid, |c, col| {
                let x = c.at(tile, col, 4 * TILE);
                let y = c.at(out, col, 4);
                c.range(zero, active, |c, r| {
                    let src = c.at(x, r, 4);
                    let dst = c.at(y, r, 4 * columns);
                    let v = c.load(F32, src, 0);
                    c.store(v, dst, 0);
                });
            });
        });
    }
    fn products(&mut self, p: &products::Products) {
        let count = self.load(I64, self.input, p.count);
        self.guard(count, IntCC::Equal, p.rows);
        let left = self.scratch;
        let right = self.offset(left, 4 * p.rows.next_multiple_of(TILE) * p.inner);
        let last = self.offset(right, 4 * p.depth.next_multiple_of(TILE) * p.inner);
        for (offset, panel, rows, depth, transpose) in [
            (p.left, left, p.rows, p.inner, false),
            (p.right, right, p.depth, p.inner, false),
            (p.last, last, p.columns, p.depth, true),
        ] {
            let base = self.offset(self.input, offset);
            self.pack(base, panel, rows, depth, transpose);
        }
        self.sync();
        // Both packed inputs are immutable after the team barrier. All
        // padded lanes are zero. A failed bound selects the checked code.
        let bounded = p.bounded.then(|| {
            self.bounded_panels(
                left,
                (p.rows.next_multiple_of(TILE) + p.depth.next_multiple_of(TILE)) * p.inner,
            )
        });
        let private = self.offset(self.scratch, p.shared);
        let rows = self.at(private, self.worker, p.private);
        let packed = if p.packed {
            rows
        } else {
            self.offset(rows, 4 * TILE * p.depth)
        };
        let tile = self.offset(packed, 4 * TILE * p.depth);
        let (begin, end) = self.partition(p.rows.div_ceil(TILE));
        self.range(begin, end, |c, b| {
            let block = c.at(left, b, 4 * TILE * p.inner);
            let active = c.active(b, p.rows);
            if p.packed {
                c.repeat(p.depth / TILE, |c, j| {
                    let source = c.at(right, j, 4 * TILE * p.inner);
                    let dest = c.at(packed, j, 4 * TILE * TILE);
                    c.call(&symbol(p.inner), &[block, source, dest]);
                });
                c.transform::<2>(p, packed, F32X4, bounded);
            } else {
                let zero = c.constant(0);
                c.contract(
                    [block, right],
                    [p.rows, p.inner, p.depth],
                    active,
                    tile,
                    rows,
                );
                c.range(zero, active, |c, r| {
                    let row = c.at(rows, r, 4 * p.depth);
                    c.transform::<1>(p, row, F32, bounded);
                    if p.depth % 4 == 0 {
                        return;
                    }
                    let to = c.at(packed, r, 4);
                    c.repeat(p.depth, |c, k| {
                        let x = c.at(row, k, 4);
                        let y = c.at(to, k, 4 * TILE);
                        let v = c.load(F32, x, 0);
                        c.store(v, y, 0);
                    });
                });
                if p.depth % 4 == 0 {
                    c.pack_block(rows, packed, p.depth);
                }
            }
            let result = c.at(c.output, b, 4 * TILE * p.columns);
            c.contract(
                [packed, last],
                [p.rows, p.depth, p.columns],
                active,
                tile,
                result,
            );
            let start = c.constant(0);
            c.range(start, active, |c, r| {
                let row = c.at(result, r, 4 * p.columns);
                c.check_words(row, p.columns);
            });
        });
    }
}
