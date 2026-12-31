//! Prove the advancing branch of an indexed argmin/argmax recurrence.
//! Run both selection paths symbolically. All other variants, termination,
//! malformed reads and overflow remain at the source header.
use super::*;
use mech_engine::native_artifact::{
    NativeAggregateWord as Lane, NativeScalarAggregateAction as Aggregate, NativeTailLoop,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Word {
    Bits(u64),
    // Components of a lexicographic ordering of two columns.
    Key(u8, u32),
    KeyLess(u8, u32),
    KeyEqual(u8, u32),
    Tie(u8, u32, u32),
    Cursor,
    Id,
    // A packed u32 row ID, or a checked narrowing of the current row.
    Id32,
    Best,
    Top,
    Length,
    Next,
    Score(usize),
    State(usize),
    Pushed(usize),
}

#[derive(Default)]
struct Visit {
    batch: Option<batch::Trace>,
    order: Option<Order>,
    values: BTreeMap<u32, Vec<Word>>,
    source: Option<Id>,
    direct_limit: Option<usize>,
    item: Option<Id>,
    formula: Formula,
    take: bool,
    compare: Option<(Op, usize)>,
    guarded: bool,
    sites: BTreeSet<usize>,
}

impl Visit {
    fn row(&self) -> Word {
        if self.direct_limit.is_some() {
            Word::Cursor
        } else {
            Word::Id
        }
    }

    fn value(&self, input: &Input, v: Id) -> Option<Vec<Word>> {
        if let Some(x) = self.values.get(&v.get()) {
            return Some(x.clone());
        }
        Some(vec![Word::Bits(input.bits(v)?)])
    }
    fn word(&self, input: &Input, v: Id) -> Option<Word> {
        let [x] = self.value(input, v)?[..] else {
            return None;
        };
        Some(x)
    }
    fn test(&self, input: &Input, v: Id) -> Option<u64> {
        let Word::Bits(x) = self.word(input, v)? else {
            return None;
        };
        Some(x)
    }
    fn step(&mut self, input: &Input, at: usize) -> Option<()> {
        use Word::*;
        let action = input.plan.blocks()[at].action();
        let (id, value) = match &input.actions[at] {
            Recipe::Aggregate(Aggregate::Observe {
                source,
                offset,
                ordinal: Some(tag),
                guards,
                output,
            }) if guards.is_empty() => {
                let Bits(x) = *self.value(input, *source)?.get(*offset)? else {
                    return None;
                };
                (*output, vec![Bits(u64::from(x == u64::from(*tag)))])
            }
            Recipe::Aggregate(Aggregate::Project {
                source,
                offset,
                guards,
                output,
            }) => {
                let vals = self.value(input, *source)?;
                for &(i, tag) in guards.iter() {
                    if vals.get(i) != Some(&Bits(u64::from(tag))) {
                        return None;
                    }
                }
                let n = input.layout.ty(output.get()).words;
                (*output, vals.get(*offset..*offset + n)?.to_vec())
            }
            Recipe::Aggregate(Aggregate::Copy { source, output }) => {
                (*output, self.value(input, *source)?)
            }
            Recipe::Aggregate(Aggregate::Pack { output, words }) => (
                *output,
                words
                    .iter()
                    .map(|lane| match *lane {
                        Lane::Constant(n) => Some(Bits(n)),
                        Lane::Field(v, i) => self.value(input, v)?.get(i).copied(),
                        Lane::Scalar(v) => self.word(input, v),
                    })
                    .collect::<Option<Vec<_>>>()?,
            ),
            Recipe::Buffer {
                operation: mech_engine::native_artifact::NativeCollectionPrimitive::SequenceAppend,
                operands,
                output,
            } if self.batch.is_some() => {
                let &[view, item] = operands.as_ref() else {
                    return None;
                };
                let width = IndexWidth::of(input.layout.ty(item.get()))?;
                let value = match width {
                    IndexWidth::U32 => Id32,
                    IndexWidth::U64 => self.row(),
                };
                if self.word(input, item)? != value {
                    return None;
                }
                let fields = self.value(input, view)?;
                let State(start) = *fields.first()? else {
                    return None;
                };
                if fields != (start..start + 6).map(State).collect::<Vec<_>>()
                    || self.batch.as_mut()?.writes.insert(start, width).is_some()
                {
                    return None;
                }
                (*output, (start..start + 6).map(Pushed).collect())
            }
            Recipe::Length { source, output }
                if self.order.is_none() && self.source.is_none() && self.direct_limit.is_none() =>
            {
                if self.values.contains_key(&source.get()) {
                    return None;
                }
                self.source = Some(*source);
                (*output, vec![Length])
            }
            Recipe::Read {
                source,
                index,
                column: None,
                output,
            } if self.item.is_none()
                && Some(*source) == self.source
                && self.word(input, *index)? == Cursor =>
            {
                self.item = Some(*output);
                let id = match IndexWidth::of(input.layout.ty(output.get()))? {
                    IndexWidth::U64 => Id,
                    IndexWidth::U32 => Id32,
                };
                (*output, vec![id])
            }
            Recipe::Read {
                source,
                index,
                column: Some(col),
                output,
            } if self.order.is_some() => {
                let row = match self.word(input, *index)? {
                    Cursor => 0,
                    Best => 1,
                    Top => 2,
                    _ => return None,
                };
                let kind = CellKind::of(input.layout.ty(source.get()).element().ok()?)?;
                let table = (input.layout.slot(source.get()), kind);
                let column = u32::try_from(input.bits(*col)?).ok()?.checked_sub(1)?;
                let order = self.order.as_mut()?;
                if *order.table.get_or_insert(table) != table
                    || i64::from(column) * kind.bytes() > i64::from(i32::MAX)
                {
                    return None;
                }
                // Guard every read on every traced path, even if its result
                // does not contribute to the final choice of index.
                order.required = order.required.max(column + 1);
                (*output, vec![Key(row, column)])
            }
            Recipe::Read {
                source,
                index,
                column: Some(_),
                output,
            } => {
                // Never bind a matrix projected from the changing state.
                if self.values.contains_key(&source.get()) {
                    return None;
                }
                let mut item = self.item?;
                if self.values.contains_key(&index.get()) && *index != item {
                    // A repeated projection or a widened packed ID can
                    // name the current row. Other locals are not fixed.
                    if self.word(input, *index)? != self.row() {
                        return None;
                    }
                    item = *index;
                }
                self.formula.extend(input, at, item)?;
                (
                    *output,
                    vec![Score(*self.formula.slots.get(&output.get())?)],
                )
            }
            Recipe::None => match action {
                Action::Scalar(Scalar::None) => return Some(()),
                Action::Scalar(Scalar::Primitive {
                    op: Op::U32ToU64 | Op::U64ToF64 | Op::F64RequireFinite,
                    operands,
                    output,
                }) if operands.len() == 1
                    && self.formula.slots.contains_key(&operands[0].get()) =>
                {
                    self.formula.extend(input, at, self.item?)?;
                    (
                        *output,
                        vec![Score(*self.formula.slots.get(&output.get())?)],
                    )
                }
                Action::Scalar(Scalar::Primitive {
                    op: op @ (Op::U32ToU64 | Op::U64ToU32),
                    operands,
                    output,
                }) if self.batch.is_some() || *op == Op::U32ToU64 => {
                    let &[arg] = operands.as_ref() else {
                        return None;
                    };
                    let row = self.row();
                    let value = match (*op, self.word(input, arg)?) {
                        (Op::U32ToU64, Id32) => row,
                        (Op::U64ToU32, x) if x == row => {
                            // This cast can fail even when its result is
                            // discarded. Record the obligation for every path.
                            self.batch.as_mut()?.narrows = true;
                            Id32
                        }
                        _ => return None,
                    };
                    (*output, vec![value])
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let &[a, b] = operands.as_ref() else {
                        return None;
                    };
                    let result = match op {
                        Op::U64Le
                            if self.order.is_some()
                                && self.word(input, a)? == Cursor
                                && input.flow.inputs.contains(&b.get()) =>
                        {
                            let slot = input.layout.slot(b.get());
                            if self.order.as_mut()?.limit.replace(slot).is_some() {
                                return None;
                            }
                            Bits(1)
                        }
                        Op::BoolAnd
                        | Op::BoolOr
                        | Op::F64Lt
                        | Op::F64Eq
                        | Op::U32Lt
                        | Op::U32Eq
                            if self.order.is_some() =>
                        {
                            let (x, y) = (self.word(input, a)?, self.word(input, b)?);
                            self.order.as_mut()?.compare(*op, x, y)?
                        }
                        Op::U64Le
                            if self.batch.is_some()
                                && self.source.is_none()
                                && self.item.is_none()
                                && self.word(input, a)? == Cursor
                                && input.layout.ty(b.get()).kind == INDEX
                                && !self.values.contains_key(&b.get())
                                && (input.flow.inputs.contains(&b.get())
                                    || input.bits(b).is_some()) =>
                        {
                            // A unit-stride scan may use the cursor itself
                            // instead of fetching an ID from an index vector.
                            self.direct_limit = Some(input.layout.slot(b.get()));
                            self.item = Some(a);
                            self.guarded = true;
                            Bits(1)
                        }
                        Op::U64Le
                            if self.word(input, a)? == Cursor && self.word(input, b)? == Length =>
                        {
                            self.guarded = true;
                            Bits(1)
                        }
                        Op::U64Add
                            if self.word(input, a)? == Cursor
                                && self.word(input, b)? == Bits(1) =>
                        {
                            Next
                        }
                        Op::F64Add | Op::F64Mul | Op::F64Sub | Op::F64Div => {
                            for arg in [a, b] {
                                if self.values.contains_key(&arg.get())
                                    && !self.formula.slots.contains_key(&arg.get())
                                {
                                    return None;
                                }
                            }
                            self.formula.extend(input, at, self.item?)?;
                            Score(*self.formula.slots.get(&output.get())?)
                        }
                        Op::F64Gt | Op::F64Ge | Op::F64Lt | Op::F64Le if self.batch.is_some() => {
                            let Score(score) = self.word(input, a)? else {
                                return None;
                            };
                            let bound = if self.values.contains_key(&b.get()) {
                                let State(pos) = self.word(input, b)? else {
                                    return None;
                                };
                                batch::Limit::Top(pos)
                            } else {
                                batch::Limit::Fixed(self.formula.operand(input, b)?)
                            };
                            self.batch.as_mut()?.test(*op, score, bound)?
                        }
                        Op::F64Gt | Op::F64Ge | Op::F64Lt | Op::F64Le
                            if self.compare.is_none() && self.word(input, b)? == Top =>
                        {
                            let Score(score) = self.word(input, a)? else {
                                return None;
                            };
                            self.compare = Some((*op, score));
                            Bits(u64::from(self.take))
                        }
                        _ => return None,
                    };
                    (*output, vec![result])
                }
                _ => return None,
            },
            _ => return None,
        };
        self.values.insert(id.get(), value);
        Some(())
    }
    fn follow(&mut self, input: &Input, tail: &NativeTailLoop, current: &[Word]) -> Option<()> {
        self.values.insert(tail.carrier().get(), current.to_vec());
        let mut site = tail.body();
        while site != tail.latch() {
            let at = site as usize;
            if self.sites.len() >= 192 || !self.sites.insert(at) {
                return None;
            }
            self.step(input, at)?;
            site = match input.plan.blocks()[at].terminator() {
                Term::Scalar(Branch::Jump(s)) => s,
                Term::Scalar(Branch::Branch { condition, yes, no }) => {
                    if self.test(input, condition)? != 0 {
                        yes
                    } else {
                        no
                    }
                }
                Term::Scalar(Branch::LiteralBranch {
                    left,
                    right,
                    yes,
                    no,
                }) => {
                    if self.test(input, left)? == self.test(input, right)? {
                        yes
                    } else {
                        no
                    }
                }
                _ => return None,
            };
        }
        Some(())
    }
    fn trace(
        input: &Input,
        tail: &NativeTailLoop,
        take: bool,
        order: Option<Order>,
    ) -> Option<Self> {
        use Word::*;
        let mut visit = Self {
            take,
            order,
            ..Self::default()
        };
        let mut current = vec![Bits(0), Cursor, Best, Top];
        current.resize(input.layout.ty(tail.carrier().get()).words, Bits(0));
        visit.follow(input, tail, &current)?;
        if let Some(order) = &visit.order {
            order.table?;
            order.keys?;
            order.limit?;
            current[1] = Next;
            for (i, v) in current[2..4].iter_mut().enumerate() {
                if order.less[i] != (i == 0) {
                    *v = Cursor
                }
            }
            return (visit.value(input, tail.next())? == current).then_some(visit);
        }
        let (_, score) = visit.compare?;
        let expected = if take {
            [Bits(0), Next, Id, Score(score), Bits(0)]
        } else {
            [Bits(0), Next, Best, Top, Bits(0)]
        };
        (visit.guarded && visit.value(input, tail.next())? == expected).then_some(visit)
    }
}

impl Input<'_> {
    fn reduction(&self, tail: &NativeTailLoop) -> Option<Visit> {
        let ty = self.layout.ty(tail.carrier().get());
        if ty.words != 5 || !ty.owners.is_empty() {
            return None;
        }
        let LayoutKind::Tagged(variants) = &ty.kind else {
            return None;
        };
        let first = variants.first()?;
        let payload = first.ty.as_ref()?;
        let [index, selected, score] = payload.fields().ok()? else {
            return None;
        };
        if first.offset != 1
            || payload.words != 3
            || index.ty.kind != INDEX
            || selected.ty.kind != INDEX
            || score.ty.kind != DOUBLE
        {
            return None;
        }
        let mut update = Visit::trace(self, tail, true, None)?;
        let keep = Visit::trace(self, tail, false, None)?;
        if keep.compare != update.compare
            || keep.source != update.source
            || keep.item != update.item
            || keep.formula != update.formula
            || !update
                .formula
                .steps
                .iter()
                .any(|s| matches!(s, Step::Cell { row: None, .. }))
        {
            return None;
        }
        let source = self.layout.ty(update.source?.get()).element().ok()?;
        if IndexWidth::of(source)? != IndexWidth::of(self.layout.ty(update.item?.get()))? {
            return None;
        }
        update.sites.extend(keep.sites);
        if !self.closed(&update.sites, tail.latch() as usize, &BTreeSet::new()) {
            return None;
        }
        Some(update)
    }
    pub(in crate::native_artifact::program::compact) fn emit_reduction<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder,
        words: &Words,
        iteration: u32,
    ) -> Result<Option<&'static str>, NativeCompileError> {
        let Loop::Tail(tail) = &self.plan.iterations()[iteration as usize] else {
            return Ok(None);
        };
        if let Some(order) = self.order(tail) {
            order.emit(
                b,
                words,
                self.layout.slot(tail.carrier().get()),
                &self.layout.ty(tail.carrier().get()).owners,
            );
            return Ok(Some("lexicographic-extrema"));
        }
        if let Some(scan) = batch::Scan::prove(self, tail) {
            scan.emit(module, b, words, self.layout.slot(tail.carrier().get()))?;
            return Ok(Some("indexed-batch"));
        }
        let Some(visit) = self.reduction(tail).filter(|v| {
            // The standalone kernel reads u64. Batches also support u32.
            self.array(v.source.unwrap(), INDEX).is_some()
        }) else {
            return Ok(None);
        };
        let fallback = b.create_block();
        let base = self.layout.slot(tail.carrier().get());
        let tag = words.read(b, base);
        let scan = b.ins().icmp_imm(I::Equal, tag, 0);
        check(b, scan, fallback);
        let start = words.read(b, base + 1);
        let best = words.read(b, base + 2);
        let top = words.read(b, base + 3);
        let source = self.layout.slot(visit.source.unwrap().get());
        let ptr = words.read(b, source);
        let count = words.read(b, source + 1);
        let rows = words.read(b, source + 3);
        let cols = words.read(b, source + 4);
        let single = b.ins().icmp_imm(I::Equal, rows, 1);
        let column = b.ins().icmp_imm(I::Equal, cols, 1);
        let flat = b.ins().bor(single, column);
        check(b, flat, fallback);
        let first = b.ins().iadd_imm(start, -1);
        let nonempty = b.ins().icmp(I::UnsignedLessThan, first, count);
        check(b, nonempty, fallback);
        let valid = b.ins().icmp_imm(I::UnsignedLessThan, count, -1);
        check(b, valid, fallback);
        let bound = visit.formula.bind(b, words, fallback);
        let [winner, bits] = bound.call(
            module,
            b,
            [ptr, first, count, best, top],
            |b, bound, args| visit.kernel(b, &bound, args),
        )?;
        // A replay request is encoded by a zero index. If this was also
        // the initial index and no item won, replay is harmless.
        check(b, winner, fallback);
        let end = b.ins().iadd_imm(count, 1);
        let zero = b.ins().iconst(types::I64, 0);
        for (i, x) in [end, winner, bits, zero].into_iter().enumerate() {
            words.write(b, base + 1 + i, x);
        }
        b.ins().jump(fallback, &[]);
        b.switch_to_block(fallback);
        Ok(Some("indexed-extremum"))
    }
}

mod order;
use order::Order;

impl Visit {
    fn kernel(
        &self,
        b: &mut FunctionBuilder,
        bound: &Bound,
        [ptr, first, count, best, top]: [Value; 5],
    ) {
        let miss = b.create_block();
        b.set_cold_block(miss);
        let (op, k) = self.compare.unwrap();
        let top = b.ins().bitcast(types::F64, MemFlags::new(), top);
        let mut state = [first, best, top];
        for group in [4, 1] {
            let test = b.create_block();
            let body = b.create_block();
            let done = b.create_block();
            let i = b.append_block_param(test, types::I64);
            let selected = b.append_block_param(test, types::I64);
            let prev = b.append_block_param(test, types::F64);
            b.ins().jump(test, &state.map(Into::into));
            b.switch_to_block(test);
            let remaining = b.ins().isub(count, i);
            let more = b
                .ins()
                .icmp_imm(I::UnsignedGreaterThanOrEqual, remaining, group);
            b.ins().brif(more, body, &[], done, &[]);
            b.switch_to_block(body);
            let offset = b.ins().ishl_imm(i, 3);
            let addr = b.ins().iadd(ptr, offset);
            let mut items = Vec::new();
            for j in 0..group {
                let item = b
                    .ins()
                    .load(types::I64, MemFlags::new(), addr, (j * 8) as i32);
                let score = self.formula.eval(b, bound, item, miss)[k];
                items.push((item, score));
            }
            if group == 4 {
                self.formula
                    .prefetch(b, bound, (ptr, IndexWidth::U64), i, count, remaining);
            }
            let next = b.ins().iadd_imm(i, group);
            if group > 1 {
                // All scores can be compared with the incoming accumulator
                // in parallel. Only skip the ordered fold if every update
                // would be a no-op, using the exact source predicate.
                let mut any = f64_comparison(b, op, items[0].1, prev);
                for &(_, score) in &items[1..] {
                    let take = f64_comparison(b, op, score, prev);
                    any = b.ins().bor(any, take);
                }
                let update = b.create_block();
                b.ins().brif(
                    any,
                    update,
                    &[],
                    test,
                    &[next.into(), selected.into(), prev.into()],
                );
                b.switch_to_block(update);
            }
            let (mut winner, mut high) = (selected, prev);
            for (item, score) in items {
                let take = f64_comparison(b, op, score, high);
                winner = b.ins().select(take, item, winner);
                high = b.ins().select(take, score, high);
            }
            b.ins()
                .jump(test, &[next.into(), winner.into(), high.into()]);
            b.switch_to_block(done);
            state = [i, selected, prev];
        }
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), state[2]);
        b.ins().return_(&[state[1], bits]);
        b.switch_to_block(miss);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[zero, zero]);
    }
}

mod batch;

pub(in crate::native_artifact::program::compact) use batch::Fusion;
