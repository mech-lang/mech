//! A single pass over an index vector can feed independent stable filters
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
    pub(super) writes: BTreeSet<usize>,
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
    filter: bool,
    control: Option<usize>,
}

pub(super) struct Scan {
    formula: Formula,
    source: usize,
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
                LayoutKind::Array { element }
                    if element.kind == INDEX
                        && field.ty.words == 6
                        && element.packed_bytes == Some(8) =>
                {
                    true
                }
                k if *k == INDEX => {
                    let score = fields.next()?;
                    if score.offset != field.offset + 1 || score.ty.kind != DOUBLE {
                        return None;
                    }
                    false
                }
                _ => return None,
            };
            outputs.push(Output {
                pos: 1 + field.offset,
                filter,
                control: None,
            });
        }
        if outputs.len() > MAX_TESTS || !outputs.iter().any(|o| o.filter) {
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
            let next = visit.value(input, tail.next())?;
            let trace = visit.batch?;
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
                source = visit.source;
            } else if trace.tests != tests || formula != visit.formula || source != visit.source {
                return None;
            }
            let mut expected = initial.clone();
            expected[1] = Next;
            let mut written = BTreeSet::new();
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
                    (true, Limit::Fixed(_)) => {
                        written.insert(p);
                        for j in p..p + 6 {
                            expected[j] = Pushed(j);
                        }
                    }
                    (false, Limit::Top(t)) if t == p + 1 => {
                        expected[p] = Id;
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
                            if outputs.iter().any(|o| o.filter && o.pos + 5 == p) =>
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
            source: input.array(source?, INDEX)?,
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
        let src = words.read(b, self.source);
        let count = words.read(b, self.source + 1);
        let rows = words.read(b, self.source + 3);
        let cols = words.read(b, self.source + 4);
        let a = b.ins().icmp_imm(I::Equal, rows, 1);
        let z = b.ins().icmp_imm(I::Equal, cols, 1);
        let flat = b.ins().bor(a, z);
        check(b, flat, fallback);
        let index = words.read(b, base + 1);
        let first = b.ins().iadd_imm(index, -1);
        let nonempty = b.ins().icmp(I::UnsignedLessThan, first, count);
        check(b, nonempty, fallback);
        let finite = b.ins().icmp_imm(I::NotEqual, count, -1);
        check(b, finite, fallback);
        let bound = self.formula.bind(b, words, fallback);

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
            if o.filter {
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
        let [next, ok] = bound.call(module, b, [src, first, count, frame], |b, bound, args| {
            self.kernel(b, &bound, args)
        })?;
        check(b, ok, fallback);
        let start = b.ins().iadd_imm(next, 1);
        words.write(b, base + 1, start);
        for (i, o) in self.outputs.iter().enumerate() {
            let at = base + o.pos;
            let offset = 24 * i as i32;
            let y = b.ins().stack_load(types::I64, slot, offset + 8);
            words.write(b, at + 1, y);
            if o.filter {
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
    ) {
        let miss = b.create_block();
        b.set_cold_block(miss);
        let mut state = vec![first];
        let mut buffers = vec![];
        let mut positions = vec![];
        for (i, o) in self.outputs.iter().enumerate() {
            let offset = 24 * i as i32;
            let x = b.ins().load(types::I64, MemFlags::new(), frame, offset);
            positions.push(state.len());
            if o.filter {
                let cap = b
                    .ins()
                    .load(types::I64, MemFlags::new(), frame, offset + 16);
                buffers.push((x, cap, state.len()));
            } else {
                state.push(x);
            }
            let ty = if o.filter { types::I64 } else { types::F64 };
            state.push(b.ins().load(ty, MemFlags::new(), frame, offset + 8));
        }
        for group in [4, 1] {
            let test = b.create_block();
            let body = b.create_block();
            let done = b.create_block();
            let current: Vec<_> = state
                .iter()
                .map(|&x| b.append_block_param(test, b.func.dfg.value_type(x)))
                .collect();
            b.ins().jump(
                test,
                &state.iter().copied().map(Into::into).collect::<Vec<_>>(),
            );
            b.switch_to_block(test);
            let index = current[0];
            let rest = b.ins().isub(count, index);
            let mut avail = rest;
            for &(_, cap, p) in &buffers {
                let space = b.ins().isub(cap, current[p]);
                avail = b.ins().umin(avail, space);
            }
            let again = b
                .ins()
                .icmp_imm(I::UnsignedGreaterThanOrEqual, avail, group);
            b.ins().brif(again, body, &[], done, &[]);
            b.switch_to_block(body);
            let addr = b.ins().ishl_imm(index, 3);
            let addr = b.ins().iadd(src, addr);
            let mut rows = vec![];
            for j in 0..group {
                let id = b
                    .ins()
                    .load(types::I64, MemFlags::new(), addr, (j * 8) as i32);
                rows.push((id, self.formula.eval(b, bound, id, miss)));
            }
            if group == 4 {
                self.formula.prefetch(b, bound, src, index, count, rest);
            }
            let mut next = current.clone();
            let mut targets = buffers.iter();
            for (o, &p) in self.outputs.iter().zip(&positions) {
                let test = self.tests[o.control.unwrap()];
                if o.filter {
                    let ptr = targets.next().unwrap().0;
                    let Limit::Fixed(k) = test.limit else {
                        unreachable!()
                    };
                    for (id, values) in &rows {
                        let keep = f64_comparison(b, test.op, values[test.score], values[k]);
                        next[p] = put_index(b, ptr, next[p], *id, keep);
                    }
                } else {
                    for (id, values) in &rows {
                        let score = values[test.score];
                        let take = f64_comparison(b, test.op, score, next[p + 1]);
                        next[p] = b.ins().select(take, *id, next[p]);
                        next[p + 1] = b.ins().select(take, score, next[p + 1]);
                    }
                }
            }
            next[0] = b.ins().iadd_imm(index, group);
            b.ins()
                .jump(test, &next.into_iter().map(Into::into).collect::<Vec<_>>());
            b.switch_to_block(done);
            state = current;
        }
        for (i, (o, &p)) in self.outputs.iter().zip(&positions).enumerate() {
            let offset = 24 * i as i32;
            if !o.filter {
                b.ins().store(MemFlags::new(), state[p], frame, offset);
            }
            b.ins().store(
                MemFlags::new(),
                state[p + usize::from(!o.filter)],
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
