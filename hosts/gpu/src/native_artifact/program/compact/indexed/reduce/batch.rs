//! A single pass over an index vector or row range can feed stable filters
//! and ordered argmin/argmax folds. Verify the effect of each comparison
//! on every field for every outcome before generating a combined scan.
use super::*;
use cranelift_codegen::ir::{StackSlotData, StackSlotKind};

const MAX_TESTS: usize = 4;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Limit {
    Fixed(usize),
    Top(usize),
}

#[derive(Clone, Copy, PartialEq)]
struct Test {
    op: Op,
    score: usize,
    limit: Limit,
}

#[derive(Default)]
pub(super) struct Trace {
    mask: usize,
    tests: Vec<Test>,
    pub(super) writes: BTreeMap<usize, IndexWidth>,
    pub(super) narrows: bool,
}

impl Trace {
    pub(super) fn test(&mut self, op: Op, score: usize, limit: Limit) -> Option<Word> {
        // Bound compilation work to sixteen paths per loop.
        if self.tests.len() == MAX_TESTS {
            return None;
        }
        let bit = (self.mask >> self.tests.len()) & 1;
        self.tests.push(Test { op, score, limit });
        Some(Word::Bits(bit as u64))
    }
}

struct Output {
    pos: usize,
    filter: Option<IndexWidth>,
    control: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Stream {
    Indices(usize, IndexWidth),
    Rows(usize),
}

pub(super) struct Scan {
    formula: Formula,
    source: Stream,
    narrows: bool,
    outputs: Vec<Output>,
    inactive: Vec<usize>,
    tests: Vec<Test>,
}

impl Scan {
    pub(super) fn prove(input: &Input, tail: &NativeTailLoop) -> Option<Self> {
        use Word::*;
        let ty = input.layout.ty(tail.carrier().get());
        let LayoutKind::Tagged(tags) = &ty.kind else {
            return None;
        };
        let active = tags.first()?;
        let payload = active.ty.as_ref()?;
        let (cursor, fields) = payload.fields().ok()?.split_first()?;
        if ty.words > 256 || active.offset != 1 || cursor.ty.kind != INDEX || cursor.offset != 0 {
            return None;
        }
        let mut fields = fields.iter();
        let mut outputs = vec![];
        while let Some(field) = fields.next() {
            let filter = match &field.ty.kind {
                LayoutKind::Array { element } if field.ty.words == 6 => {
                    Some(IndexWidth::of(element)?)
                }
                k if *k == INDEX => {
                    let score = fields.next()?;
                    if score.offset != field.offset + 1 || score.ty.kind != DOUBLE {
                        return None;
                    }
                    None
                }
                _ => return None,
            };
            outputs.push(Output {
                pos: 1 + field.offset,
                filter,
                control: None,
            });
        }
        if outputs.len() > MAX_TESTS || !outputs.iter().any(|o| o.filter.is_some()) {
            return None;
        }
        let mut initial = vec![Bits(0); ty.words];
        initial[1] = Cursor;
        for (i, v) in initial
            .iter_mut()
            .enumerate()
            .take(payload.words + 1)
            .skip(2)
        {
            *v = State(i);
        }

        let mut owners = BTreeSet::new();
        let mut sites = BTreeSet::new();
        let mut tests = vec![];
        let mut formula = Formula::default();
        let mut source = None;
        let mut narrows = false;
        for mask in 0usize..(1 << outputs.len()) {
            let mut visit = Visit {
                batch: Some(Trace {
                    mask,
                    ..Trace::default()
                }),
                ..Visit::default()
            };
            visit.follow(input, tail, &initial)?;
            if !visit.guarded || visit.item.is_none() {
                return None;
            }
            let (stream, item) = match (visit.source, visit.direct_limit) {
                (Some(ids), None) => {
                    let element = input.layout.ty(ids.get()).element().ok()?;
                    let width = IndexWidth::of(element)?;
                    if IndexWidth::of(input.layout.ty(visit.item?.get()))? != width {
                        return None;
                    }
                    (Stream::Indices(input.layout.slot(ids.get()), width), Id)
                }
                (None, Some(limit)) => (Stream::Rows(limit), Cursor),
                _ => return None,
            };
            let next = visit.value(input, tail.next())?;
            let trace = visit.batch?;
            narrows |= trace.narrows;
            if mask == 0 {
                if trace.tests.len() != outputs.len()
                    || !visit
                        .formula
                        .steps
                        .iter()
                        .any(|s| matches!(s, Step::Cell { row: None, .. }))
                {
                    return None;
                }
                tests = trace.tests;
                formula = visit.formula;
                source = Some(stream);
            } else if trace.tests != tests || formula != visit.formula || source != Some(stream) {
                return None;
            }
            let mut expected = initial.clone();
            expected[1] = Next;
            let mut written = BTreeMap::new();
            for output in &mut outputs {
                let p = output.pos;
                // Single-bit paths identify the field controlled by each
                // comparison. Joint paths must compose without interaction.
                if mask.is_power_of_two()
                    && *next.get(p)? != State(p)
                    && output
                        .control
                        .replace(mask.trailing_zeros() as usize)
                        .is_some()
                {
                    return None;
                }
                let Some(k) = output.control else { continue };
                if mask & (1 << k) == 0 {
                    continue;
                }
                match (output.filter, tests[k].limit) {
                    (Some(width), Limit::Fixed(_)) => {
                        written.insert(p, width);
                        for j in p..p + 6 {
                            expected[j] = Pushed(j);
                        }
                    }
                    (None, Limit::Top(t)) if t == p + 1 => {
                        expected[p] = item;
                        expected[t] = Score(tests[k].score);
                    }
                    _ => return None,
                }
            }
            if next != expected || written != trace.writes {
                return None;
            }
            // Only transient aliases of our own append buffers can occur
            // on a skipped path. No incoming owner is acquired or discarded.
            for (&id, vals) in &visit.values {
                for &off in &input.layout.ty(id).owners {
                    match *vals.get(off)? {
                        Bits(0) => (),
                        State(p) | Pushed(p)
                            if outputs.iter().any(|o| o.filter.is_some() && o.pos + 5 == p) =>
                        {
                            ()
                        }
                        _ => return None,
                    }
                    owners.insert(input.layout.slot(id) + off);
                }
            }
            sites.extend(visit.sites);
        }
        if outputs
            .iter()
            .filter_map(|o| o.control)
            .collect::<BTreeSet<_>>()
            .len()
            != outputs.len()
            || !input.closed(&sites, tail.latch() as usize, &owners)
        {
            return None;
        }
        Some(Self {
            inactive: ty
                .owners
                .iter()
                .copied()
                .filter(|&off| off > payload.words)
                .collect(),
            source: source?,
            narrows,
            formula,
            outputs,
            tests,
        })
    }
}

impl Scan {
    pub(super) fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder,
        words: &Words,
        base: usize,
    ) -> Result<(), NativeCompileError> {
        let fallback = b.create_block();
        let tag = words.read(b, base);
        let scan = b.ins().icmp_imm(I::Equal, tag, 0);
        check(b, scan, fallback);
        for &off in &self.inactive {
            let owner = words.read(b, base + off);
            let zero = b.ins().icmp_imm(I::Equal, owner, 0);
            check(b, zero, fallback);
        }
        let (src, count) = match self.source {
            Stream::Indices(slot, _) => {
                let rows = words.read(b, slot + 3);
                let cols = words.read(b, slot + 4);
                let a = b.ins().icmp_imm(I::Equal, rows, 1);
                let z = b.ins().icmp_imm(I::Equal, cols, 1);
                let flat = b.ins().bor(a, z);
                check(b, flat, fallback);
                (words.read(b, slot), words.read(b, slot + 1))
            }
            Stream::Rows(limit) => (b.ins().iconst(types::I64, 0), words.read(b, limit)),
        };
        let index = words.read(b, base + 1);
        let first = b.ins().iadd_imm(index, -1);
        let nonempty = b.ins().icmp(I::UnsignedLessThan, first, count);
        check(b, nonempty, fallback);
        let finite = b.ins().icmp_imm(I::NotEqual, count, -1);
        check(b, finite, fallback);
        let bound = self.formula.bind(b, words, fallback);
        // Checked narrowing is an identity only for IDs in u32 range.
        // Cursor IDs are bounded by count. Gathered IDs are zero-extended
        // from packed u32 or checked against bound.rows before use. If we
        // can't prove this for all rows, let the original paths decide
        // which casts execute and where an arithmetic error is reported.
        if self.narrows {
            let upper = match self.source {
                Stream::Rows(_) => Some(count),
                Stream::Indices(_, IndexWidth::U64) => Some(bound.rows),
                Stream::Indices(_, IndexWidth::U32) => None,
            };
            if let Some(upper) = upper {
                let fits = b
                    .ins()
                    .icmp_imm(I::UnsignedLessThanOrEqual, upper, i64::from(u32::MAX));
                check(b, fits, fallback);
            }
        }

        // Pass a small stack frame to the leaf. Each output holds either
        // (pointer, length, capacity) or (index, score). Growth and shared
        // buffers stay on the normal path with all owner operations intact.
        let slot = b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            24 * self.outputs.len() as u32,
            3,
        ));
        let frame = b.ins().stack_addr(types::I64, slot, 0);
        let mut pointers = vec![src, bound.ptr];
        for (i, o) in self.outputs.iter().enumerate() {
            let at = base + o.pos;
            let offset = 24 * i as i32;
            let x = words.read(b, at);
            let y = words.read(b, at + 1);
            b.ins().stack_store(x, slot, offset);
            b.ins().stack_store(y, slot, offset + 8);
            if o.filter.is_some() {
                let cap = words.read(b, at + 2);
                let rows = words.read(b, at + 3);
                let cols = words.read(b, at + 4);
                let owner = words.read(b, at + 5);
                let row = b.ins().icmp_imm(I::Equal, rows, 1);
                check(b, row, fallback);
                let full = b.ins().icmp(I::Equal, cols, y);
                check(b, full, fallback);
                let space = b.ins().icmp(I::UnsignedLessThan, y, cap);
                check(b, space, fallback);
                check(b, owner, fallback);
                let refs = b.ins().load(types::I64, MemFlags::new(), owner, 0);
                let unique = b.ins().icmp_imm(I::Equal, refs, 1);
                check(b, unique, fallback);
                for &ptr in &pointers {
                    let distinct = b.ins().icmp(I::NotEqual, x, ptr);
                    check(b, distinct, fallback);
                }
                pointers.push(x);
                b.ins().stack_store(cap, slot, offset + 16);
            }
        }
        let little = module.isa().endianness() == cranelift_codegen::ir::Endianness::Little;
        let [next, ok] = bound.call(module, b, [src, first, count, frame], |b, bound, args| {
            self.kernel(b, &bound, args, little)
        })?;
        check(b, ok, fallback);
        let start = b.ins().iadd_imm(next, 1);
        words.write(b, base + 1, start);
        for (i, o) in self.outputs.iter().enumerate() {
            let at = base + o.pos;
            let offset = 24 * i as i32;
            let y = b.ins().stack_load(types::I64, slot, offset + 8);
            words.write(b, at + 1, y);
            if o.filter.is_some() {
                words.write(b, at + 4, y);
            } else {
                let x = b.ins().stack_load(types::I64, slot, offset);
                words.write(b, at, x);
            }
        }
        b.ins().jump(fallback, &[]);
        b.switch_to_block(fallback);
        Ok(())
    }

    fn kernel(
        &self,
        b: &mut FunctionBuilder,
        bound: &Bound,
        [src, first, count, frame]: [Value; 4],
        little: bool,
    ) {
        let miss = b.create_block();
        b.set_cold_block(miss);
        if matches!(self.source, Stream::Rows(_)) {
            // first = cursor - 1 was checked below count at admission.
            // bound.rows covers both logical rows and initialized storage.
            let fits = b.ins().icmp(I::UnsignedLessThanOrEqual, count, bound.rows);
            check(b, fits, miss);
        }
        let mut state = vec![first];
        let mut buffers = vec![];
        let mut positions = vec![];
        for (i, o) in self.outputs.iter().enumerate() {
            let offset = 24 * i as i32;
            let x = b.ins().load(types::I64, MemFlags::new(), frame, offset);
            positions.push(state.len());
            if o.filter.is_some() {
                let cap = b
                    .ins()
                    .load(types::I64, MemFlags::new(), frame, offset + 16);
                buffers.push((x, cap, state.len()));
            } else {
                state.push(x);
            }
            let ty = if o.filter.is_some() {
                types::I64
            } else {
                types::F64
            };
            state.push(b.ins().load(ty, MemFlags::new(), frame, offset + 8));
        }
        let fixed: Vec<_> = bound
            .fixed
            .iter()
            .map(|v| v.map(|x| b.ins().splat(types::F64X2, x)))
            .collect();
        for group in [4, 1] {
            // A filter publishes at most one element per row. Check
            // capacity once for the whole guaranteed prefix, then renew
            // that prefix from the actual lengths at its boundary.
            let refill = b.create_block();
            let test = b.create_block();
            let body = b.create_block();
            let done = b.create_block();
            let incoming: Vec<_> = state
                .iter()
                .map(|&x| b.append_block_param(refill, b.func.dfg.value_type(x)))
                .collect();
            b.ins().jump(
                refill,
                &state.iter().copied().map(Into::into).collect::<Vec<_>>(),
            );
            b.switch_to_block(refill);
            let mut avail = b.ins().isub(count, incoming[0]);
            for &(_, cap, p) in &buffers {
                let space = b.ins().isub(cap, incoming[p]);
                avail = b.ins().umin(avail, space);
            }
            let limit = b.ins().iadd(incoming[0], avail);
            let mut entry = incoming.clone();
            entry.push(limit);
            let current: Vec<_> = entry
                .iter()
                .map(|&x| b.append_block_param(test, b.func.dfg.value_type(x)))
                .collect();
            let enough = b
                .ins()
                .icmp_imm(I::UnsignedGreaterThanOrEqual, avail, group);
            b.ins().brif(
                enough,
                test,
                &entry.into_iter().map(Into::into).collect::<Vec<_>>(),
                done,
                &[],
            );
            b.switch_to_block(test);
            let index = current[0];
            let left = b.ins().isub(*current.last().unwrap(), index);
            let again = b.ins().icmp_imm(I::UnsignedGreaterThanOrEqual, left, group);
            b.ins().brif(
                again,
                body,
                &[],
                refill,
                &current[..state.len()]
                    .iter()
                    .copied()
                    .map(Into::into)
                    .collect::<Vec<_>>(),
            );
            b.switch_to_block(body);
            let rest = b.ins().isub(count, index);
            let mut rows = vec![];
            match self.source {
                Stream::Indices(_, width) => {
                    let addr = width.address(b, src, index);
                    for j in 0..group {
                        let id = width.load(b, addr, j);
                        let row =
                            row_address(b, bound.ptr, bound.rows, self.formula.stride(), id, miss);
                        rows.push((id, row));
                    }
                    if group == 4 {
                        self.formula
                            .prefetch(b, bound, (src, width), index, count, rest);
                    }
                }
                Stream::Rows(_) => {
                    let stride = self.formula.stride();
                    let offset = b.ins().imul_imm(index, stride);
                    let start = b.ins().iadd(bound.ptr, offset);
                    for j in 0..group {
                        let id = b.ins().iadd_imm(index, j + 1);
                        let addr = b.ins().iadd_imm(start, j * stride);
                        rows.push((id, addr));
                    }
                }
            }
            let lanes = if group == 1 { 1 } else { 2 };
            let scores: Vec<_> = rows
                .chunks_exact(lanes)
                .map(|chunk| {
                    if lanes == 1 {
                        self.formula.eval_at(b, bound, chunk[0].1, miss)
                    } else {
                        self.formula
                            .pair(b, &fixed, chunk[0].1, chunk[1].1, little, miss)
                    }
                })
                .collect();
            let mut next = current.clone();
            let mut targets = buffers.iter();
            for (o, &p) in self.outputs.iter().zip(&positions) {
                let test = self.tests[o.control.unwrap()];
                if let Some(width) = o.filter {
                    let ptr = targets.next().unwrap().0;
                    let Limit::Fixed(k) = test.limit else {
                        unreachable!()
                    };
                    for (chunk, values) in rows.chunks_exact(lanes).zip(&scores) {
                        let keep = f64_comparison(b, test.op, values[test.score], values[k]);
                        for (lane, &(id, _)) in chunk.iter().enumerate() {
                            if lanes == 1 {
                                next[p] = put_index(b, (ptr, width), next[p], id, keep);
                            } else {
                                // Each true SIMD lane is all ones. Subtracting
                                // it advances the length by exactly one.
                                let mask = b.ins().extractlane(keep, lane as u8);
                                width.store(b, ptr, next[p], id);
                                next[p] = b.ins().isub(next[p], mask);
                            }
                        }
                    }
                }
            }
            next[0] = b.ins().iadd_imm(index, group);
            let winners = self
                .outputs
                .iter()
                .zip(&positions)
                .filter(|(o, _)| o.filter.is_none());
            // A group can skip the ordered fold only if no score can
            // change any incoming winner. Otherwise replay all predicates
            // in source order, including equal and unordered comparisons.
            if group > 1 {
                let mut changed = None;
                for (o, &p) in winners.clone() {
                    let cmp = self.tests[o.control.unwrap()];
                    let prev = b.ins().splat(types::F64X2, current[p + 1]);
                    for values in &scores {
                        let take = f64_comparison(b, cmp.op, values[cmp.score], prev);
                        changed = Some(match changed {
                            None => take,
                            Some(any) => b.ins().bor(any, take),
                        });
                    }
                }
                if let Some(any) = changed {
                    let update = b.create_block();
                    let any = b.ins().vany_true(any);
                    b.ins().brif(
                        any,
                        update,
                        &[],
                        test,
                        &next.iter().copied().map(Into::into).collect::<Vec<_>>(),
                    );
                    b.switch_to_block(update);
                }
            }
            for (o, &p) in winners {
                let cmp = self.tests[o.control.unwrap()];
                for (j, (id, _)) in rows.iter().enumerate() {
                    let value = scores[j / lanes][cmp.score];
                    let score = if lanes == 1 {
                        value
                    } else {
                        b.ins().extractlane(value, (j % lanes) as u8)
                    };
                    let take = f64_comparison(b, cmp.op, score, next[p + 1]);
                    next[p] = b.ins().select(take, *id, next[p]);
                    next[p + 1] = b.ins().select(take, score, next[p + 1]);
                }
            }
            b.ins()
                .jump(test, &next.into_iter().map(Into::into).collect::<Vec<_>>());
            b.switch_to_block(done);
            state = incoming;
        }
        for (i, (o, &p)) in self.outputs.iter().zip(&positions).enumerate() {
            let offset = 24 * i as i32;
            if o.filter.is_none() {
                b.ins().store(MemFlags::new(), state[p], frame, offset);
            }
            b.ins().store(
                MemFlags::new(),
                state[p + usize::from(o.filter.is_none())],
                frame,
                offset + 8,
            );
        }
        let ok = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[state[0], ok]);
        // Stores preceding a failed read are confined to unpublished
        // capacity. Replay from the original cursor to preserve errors.
        b.switch_to_block(miss);
        let fail = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[first, fail]);
    }
}

impl Formula {
    fn pair(
        &self,
        b: &mut FunctionBuilder,
        fixed: &[Option<Value>],
        a: Value,
        c: Value,
        little: bool,
        miss: Block,
    ) -> Vec<Value> {
        use crate::native_artifact::program::codegen::numeric_transpose::interleave;
        let mut values = Vec::new();
        for (&step, &constant) in self.steps.iter().zip(fixed) {
            let v = constant.unwrap_or_else(|| match step {
                Step::Cell { column, .. }
                    if self.kind == Some(CellKind::U32) && (column | 1) < self.width && little =>
                {
                    // A pair of adjacent initialized u32 cells fits in one
                    // unaligned word. Keep the same row in each SIMD lane.
                    let off = ((column & !1) * 4) as i32;
                    let x = b.ins().load(types::I64, MemFlags::new(), a, off);
                    let y = b.ins().load(types::I64, MemFlags::new(), c, off);
                    let xx = b.ins().splat(types::I64X2, x);
                    let both = b.ins().insertlane(xx, y, 1);
                    let xy = if column % 2 == 0 {
                        let mask = b.ins().iconst(types::I64, i64::from(u32::MAX));
                        let low = b.ins().splat(types::I64X2, mask);
                        b.ins().band(both, low)
                    } else {
                        b.ins().ushr_imm(both, 32)
                    };
                    b.ins().fcvt_from_uint(types::F64X2, xy)
                }
                Step::Cell { column, .. } if self.kind == Some(CellKind::U32) => {
                    let offset = (column * 4) as i32;
                    let x = b.ins().uload32(MemFlags::new(), a, offset);
                    let y = b.ins().uload32(MemFlags::new(), c, offset);
                    let xx = b.ins().splat(types::I64X2, x);
                    let xy = b.ins().insertlane(xx, y, 1);
                    b.ins().fcvt_from_uint(types::F64X2, xy)
                }
                Step::Cell { column, .. } if (column | 1) < self.width => {
                    let off = ((column & !1) * 8) as i32;
                    let x = b.ins().load(types::F64X2, MemFlags::new(), a, off);
                    let y = b.ins().load(types::F64X2, MemFlags::new(), c, off);
                    interleave(b, x, y)[(column & 1) as usize]
                }
                Step::Cell { column, .. } => {
                    let x = b
                        .ins()
                        .load(types::F64, MemFlags::new(), a, (column * 8) as i32);
                    let y = b
                        .ins()
                        .load(types::F64, MemFlags::new(), c, (column * 8) as i32);
                    let xx = b.ins().splat(types::F64X2, x);
                    b.ins().insertlane(xx, y, 1)
                }
                Step::Binary(op, l, r) => f64_arithmetic(b, op, values[l], values[r]),
                Step::Finite(k) => finite(b, values[k], miss),
                Step::Capture(_) => unreachable!(),
            });
            values.push(v);
        }
        values
    }
}

mod fusion;
pub(in crate::native_artifact::program::compact) use fusion::Fusion;
