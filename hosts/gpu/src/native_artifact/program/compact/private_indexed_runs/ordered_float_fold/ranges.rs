//! Compose an outer, checked range producer with an ordered floating fold.
//! Neither transition may publish anything except its next scalar carrier.
mod clipped;
mod schedule;

use super::super::ARRAY_OWNER;
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq)]
enum Step {
    Scalar(Op, [Word; 2]),
    Total(Op, [Word; 2]),
    Read(SourceValue, Word),
}

#[derive(Default)]
pub(super) struct Control {
    pub(super) returning: bool,
    advance: Option<usize>,
    steps: Vec<Step>,
    branch: Option<Branch>,
}

fn operand(word: Word) -> bool {
    matches!(
        word,
        Word::Cursor | Word::Bits(_) | Word::FoldExternal(_) | Word::FoldExpression(_)
    )
}

impl Control {
    fn record(&mut self, step: Step) -> Word {
        let id = self.steps.len();
        self.steps.push(step);
        Word::FoldExpression(id)
    }

    pub(super) fn primitive(&mut self, op: Op, args: &[Word]) -> Option<Word> {
        if self.returning {
            use Word::*;
            let (Op::U64Add, [Carrier(lane), Bits(1)] | [Bits(1), Carrier(lane)]) = (op, args)
            else {
                return None;
            };
            self.advance.replace(*lane).is_none().then_some(())?;
            return Some(FoldAdvance(*lane));
        }
        if !matches!(
            op,
            Op::U64Add
                | Op::U64Sub
                | Op::U64Mul
                | Op::U64Div
                | Op::U64Rem
                | Op::U64Eq
                | Op::U64Ne
                | Op::U64Lt
                | Op::U64Le
                | Op::U64Gt
                | Op::U64Ge
                | Op::BoolAnd
                | Op::BoolOr
        ) || !args.iter().copied().all(operand)
        {
            return None;
        }
        Some(self.record(Step::Scalar(op, args.try_into().ok()?)))
    }

    pub(super) fn read(&mut self, source: SourceValue, index: Word) -> Option<Word> {
        (!self.returning && operand(index)).then_some(())?;
        Some(self.record(Step::Read(source, index)))
    }

    pub(super) fn branch(&mut self, expression: usize, choice: bool) -> Option<bool> {
        let Step::Scalar(op, _) = self.steps.get(expression)? else {
            return None;
        };
        if !matches!(
            op,
            Op::U64Eq
                | Op::U64Ne
                | Op::U64Lt
                | Op::U64Le
                | Op::U64Gt
                | Op::U64Ge
                | Op::BoolAnd
                | Op::BoolOr
        ) {
            return None;
        }
        let prefix = self.steps.len();
        let split = self.branch.get_or_insert(Branch { expression, prefix });
        (split.expression == expression).then_some(choice)
    }
}

struct Arm {
    steps: Vec<Step>,
    bounds: [Word; 2],
}

pub(super) struct Plan {
    pub(super) entry: usize,
    pub(super) guard: usize,
    pub(super) tag: u64,
    pub(super) cursor: usize,
    pub(super) end: u64,
    lanes: Vec<usize>,
    tables: BTreeMap<u32, usize>,
    captures: BTreeMap<u32, usize>,
    branch: Option<Branch>,
    prefix: Vec<Step>,
    arms: Vec<Arm>,
    grid: Option<clipped::Grid>,
    schedule: Option<schedule::Plan>,
}

fn control(returning: bool) -> Option<Visit> {
    Some(Visit {
        control: Some(Control {
            returning,
            ..Control::default()
        }),
        ..Visit::default()
    })
}

impl Plan {
    pub(super) fn prove(
        analysis: &Analysis<'_>,
        tail: &Tail,
        inner: State,
        paths: &[&Path],
        arrays: &[SourceValue],
        captures: &[SourceValue],
    ) -> Option<Self> {
        let carrier = analysis.layout.ty(tail.carrier().get());
        let LayoutKind::Tagged(variants) = &carrier.kind else {
            return None;
        };
        if !carrier.owners.is_empty() {
            return None;
        }
        let member = paths.first()?.fold.as_ref()?;
        let Limit::Carried(limit) = member.limit? else {
            return None;
        };
        if paths.iter().any(|p| {
            p.fold.as_ref().is_none_or(|v| {
                v.reads
                    .iter()
                    .any(|r| matches!(r.fixed(), Some(Limit::Carried(_))))
            })
        }) {
            return None;
        }
        // At exhaustion (including an empty range) the exact successor
        // increments the enclosing cursor and returns every sum unchanged.
        let exit = analysis.walk(tail, inner, false, None, control(true))?;
        let returned = exit.trace.words(tail.next())?;
        let Word::Bits(tag) = returned[0] else {
            return None;
        };
        let variant = variants.get(usize::try_from(tag).ok()?)?;
        let payload = variant.ty.as_ref()?;
        let fields = payload.fields().ok()?;
        let cursor = variant.offset + fields.iter().find(|f| f.ty.kind == INDEX)?.offset;
        let outer = State {
            tag: Some(tag),
            cursor,
            payload: variant.offset,
            payload_words: payload.words,
            buffers: None,
            pattern: Pattern::FloatFold,
        };
        let lanes = accumulator_lanes(carrier, outer)?;
        if fields.len() != 1 + lanes.len()
            || lanes.len() != member.accumulators.len()
            || tag == inner.tag?
            || exit.trace.guard? != paths.first()?.guard
        {
            return None;
        }
        let visit = exit.trace.fold.as_ref()?;
        if visit.limit != member.limit {
            return None;
        }
        let saved = visit.control.as_ref()?.advance?;
        if saved == inner.cursor || saved == limit || member.accumulators.contains(&saved) {
            return None;
        }
        let mut back = outer.basis(carrier.words);
        back[cursor] = Word::FoldAdvance(saved);
        for (&slot, &source) in lanes.iter().zip(&member.accumulators) {
            back[slot] = Word::Carrier(source);
        }
        if returned != back {
            return None;
        }

        let first = analysis.walk(tail, outer, false, None, control(false))?;
        let entry = first.sites[first.cursor_entry];
        let guard = first.trace.guard?;
        let head = first.trace.fold.as_ref()?;
        let Limit::Constant(end) = head.limit? else {
            return None;
        };
        let decision = head.control.as_ref()?;
        let branch = decision.branch;
        let prefix = branch.map_or(0, |s| s.prefix);
        let second = if branch.is_some() {
            Some(analysis.walk(tail, outer, true, None, control(false))?)
        } else {
            None
        };
        let mut arms = Vec::new();
        let mut inputs = Vec::new();
        let mut tables = Vec::new();
        for path in std::iter::once(&first).chain(second.as_ref()) {
            let fold = path.trace.fold.as_ref()?;
            let c = fold.control.as_ref()?;
            if path.sites[path.cursor_entry] != entry
                || path.trace.guard? != guard
                || fold.limit != head.limit
                || c.branch != branch
                || c.steps.get(..prefix)? != &decision.steps[..prefix]
            {
                return None;
            }
            let reached = path.trace.words(tail.next())?;
            let bounds = [*reached.get(inner.cursor)?, *reached.get(limit)?];
            let mut seed = inner.basis(carrier.words);
            seed[saved] = Word::Cursor;
            seed[inner.cursor] = bounds[0];
            seed[limit] = bounds[1];
            for (&slot, &source) in member.accumulators.iter().zip(&lanes) {
                seed[slot] = Word::Carrier(source);
            }
            if !bounds.iter().copied().all(operand) || reached != seed {
                return None;
            }
            let mut capture = |word| {
                if let Word::FoldExternal(value) = word {
                    inputs.push(value);
                }
            };
            for step in &c.steps {
                match *step {
                    Step::Scalar(_, args) | Step::Total(_, args) => {
                        args.into_iter().for_each(&mut capture)
                    }
                    Step::Read(source, index) => {
                        capture(index);
                        tables.push(source);
                    }
                }
            }
            bounds.into_iter().for_each(capture);
            arms.push(Arm {
                steps: c.steps[prefix..].to_vec(),
                bounds,
            });
        }
        // Every executed edge in the repeated cycle must be ownership-neutral.
        // The guard and its projections run once again at the ordinary exit.
        let mut seen = BTreeSet::new();
        for sites in paths.iter().map(|p| p.sites.as_slice()) {
            check_edges(analysis, sites, &mut seen)?;
        }
        for walk in [&exit, &first].into_iter().chain(second.as_ref()) {
            let mut sites = walk.sites.clone();
            sites.push(tail.latch() as usize);
            check_edges(analysis, &sites, &mut seen)?;
        }
        let test = first.sites.iter().position(|&site| site == guard)?;
        if test < first.cursor_entry {
            return None;
        }
        let replay = &first.sites[first.cursor_entry..=test];
        if !analysis.no_escape(&seen, replay, tail.carrier().get()) {
            return None;
        }
        let facts = analysis.plan.facts();
        let iteration = analysis.plan.blocks()[tail.header() as usize].iteration();
        for &value in arrays.iter().chain(captures).chain(&inputs).chain(&tables) {
            if !immutable_before(&facts, value, entry as u32, iteration).ok()?
                || seen
                    .iter()
                    .any(|&site| analysis.flow.defs[site].contains(&value.get()))
            {
                return None;
            }
        }
        for value in arrays.iter().chain(&tables) {
            let owner = analysis.layout.slot(value.get()) + ARRAY_OWNER;
            if !analysis.owners.live_at_entry(entry, owner) {
                return None;
            }
        }
        let slots = |values: Vec<SourceValue>| {
            values
                .into_iter()
                .map(|value| (value.get(), analysis.layout.slot(value.get())))
                .collect()
        };
        let grid = clipped::Grid::prove(&decision.steps[..prefix], branch, &arms, end);
        let schedule = grid
            .as_ref()
            .and_then(|grid| schedule::Plan::prove(analysis, tail, grid, arrays, &tables));
        Some(Self {
            grid,
            schedule,
            entry,
            guard,
            tag,
            cursor,
            end,
            lanes,
            branch,
            arms,
            tables: slots(tables),
            captures: slots(inputs),
            prefix: decision.steps[..prefix].to_vec(),
        })
    }
}

fn check_edges(analysis: &Analysis<'_>, sites: &[usize], seen: &mut BTreeSet<usize>) -> Option<()> {
    for (&site, &next) in sites.iter().zip(sites.iter().cycle().skip(1)) {
        if !analysis.transfers[site].is_empty()
            || !analysis.prechange[site].is_empty()
            || !analysis.owners.retire_after(site).is_empty()
            || !analysis.owners.retire_on_edge(site, next).is_empty()
            || analysis.projected.acquisitions.contains_key(&(site, next))
            || analysis.flow.defs[site].iter().any(|&v| {
                !analysis.layout.ty(v).owners.is_empty() || analysis.flow.inputs.contains(&v)
            })
        {
            return None;
        }
        seen.insert(site);
    }
    Some(())
}

struct Environment {
    cursor: Value,
    params: BTreeMap<u32, Value>,
    tables: BTreeMap<u32, (Value, Value)>,
}

impl Environment {
    fn value(&self, b: &mut FunctionBuilder<'_>, values: &[Value], word: Word) -> Value {
        match word {
            Word::Bits(n) => b.ins().iconst(types::I64, n as i64),
            Word::Cursor => self.cursor,
            Word::FoldExternal(v) => self.params[&v.get()],
            Word::FoldExpression(i) => values[i],
            _ => unreachable!("proved range operand"),
        }
    }

    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        steps: &[Step],
        values: &mut Vec<Value>,
        error: Block,
        ordinary: Block,
    ) {
        for step in steps {
            let value = match *step {
                Step::Total(op, args) => {
                    let [x, y] = args.map(|word| self.value(b, values, word));
                    match op {
                        Op::U64Add => b.ins().iadd(x, y),
                        Op::U64Sub => b.ins().isub(x, y),
                        Op::U64Mul => b.ins().imul(x, y),
                        _ => unreachable!("proved integer range operation"),
                    }
                }
                Step::Scalar(op, args) => {
                    let args = args.map(|word| self.value(b, values, word));
                    primitive(b, op, &args, error)
                }
                Step::Read(source, index) => {
                    let (ptr, length) = self.tables[&source.get()];
                    let index = self.value(b, values, index);
                    let at = b.ins().iadd_imm(index, -1);
                    let ok = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
                    require(b, ok, ordinary);
                    let address = cell_pointer(b, ptr, index);
                    b.ins().load(types::I64, MemFlags::new(), address, 0)
                }
            };
            values.push(value);
        }
    }
}

fn require(b: &mut FunctionBuilder<'_>, ok: Value, ordinary: Block) {
    let accepted = b.create_block();
    b.ins().brif(ok, accepted, &[], ordinary, &[]);
    b.switch_to_block(accepted);
    b.seal_block(accepted);
}

fn checked_stream(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    slot: usize,
    ordinary: Block,
) -> (Value, Value) {
    let (data, length, valid) = stream_validation(b, words, slot);
    require(b, valid, ordinary);
    (data, length)
}

fn stream_validation(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    slot: usize,
) -> (Value, Value, Value) {
    let length = words.read(b, slot + 1);
    let bounded = b.ins().icmp_imm(
        IntCC::UnsignedLessThanOrEqual,
        length,
        (isize::MAX / 8) as i64,
    );
    let bytes = b.ins().ishl_imm(length, 3);
    let zero = b.ins().iconst(types::I64, 0);
    let view = span(b, words, slot, zero, bytes, length);
    let valid = b.ins().band(bounded, view.valid);
    (view.data, length, valid)
}

impl Plan {
    pub(super) fn clipped_rank(&self) -> Option<usize> {
        self.grid.as_ref().map(clipped::Grid::rank)
    }

    pub(super) fn admit_schedule(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        streams: &BTreeMap<u32, usize>,
        reads: &[Read],
        rebase_cursor: bool,
        origins: Option<(usize, bool)>,
    ) {
        if let Some(plan) = &mut self.schedule {
            let grid = self.grid.as_ref().expect("counted schedule");
            plan.admit(
                b,
                words,
                grid,
                &self.tables,
                streams,
                reads,
                rebase_cursor,
                origins,
            );
        }
    }

    pub(super) fn schedule_capacity(&self) -> Option<u32> {
        self.schedule.as_ref().map(schedule::Plan::capacity)
    }

    // A full-domain schedule never had a separate member span to
    // stage. Keep its shared address expressions available to the
    // backend. Restrict local placement to the clipped subspan path.
    pub(super) fn subspan_schedule(&self) -> bool {
        self.schedule_capacity()
            .and_then(|capacity| self.grid.as_ref()?.subspan_members(capacity))
            .is_some()
    }

    pub(super) fn packed_span_bytes(&self) -> Option<u32> {
        self.schedule.as_ref()?.packed_span_bytes()
    }

    pub(super) fn emit(
        &self,
        fold: &Kernel,
        run: &Run,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
    ) {
        if let Some(plan) = &self.schedule {
            return plan.emit(self, fold, run, b, words);
        }
        let flags = MemFlags::new();
        let ordinary = b.create_block();
        let failure = b.create_block();
        b.append_block_param(failure, types::I64);
        let first = words.read(b, run.cursor);
        let last = b.ins().iconst(types::I64, self.end as i64);
        let tag = words.read(b, fold.base);
        let matches = b.ins().icmp_imm(IntCC::Equal, tag, self.tag as i64);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, first, last);
        let valid = b.ins().band(matches, more);
        require(b, valid, ordinary);

        // Check immutable descriptors and fixed indices once. Delay all
        // element loads until the corresponding range is actually entered.
        let mut pointers = BTreeMap::new();
        let mut fixed = vec![None; fold.reads.len()];
        let mut bound = None;
        for (&source, &slot) in &fold.streams {
            let (data, length) = checked_stream(b, words, slot, ordinary);
            pointers.insert(source, data);
            for (i, read) in fold
                .reads
                .iter()
                .enumerate()
                .filter(|(_, r)| r.source.get() == source)
            {
                if let Some(index) = read.fixed() {
                    let index = index.emit(b, words, fold);
                    let at = b.ins().iadd_imm(index, -1);
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
                    require(b, valid, ordinary);
                    fixed[i] = Some(cell_pointer(b, data, index));
                } else {
                    bound = Some(match bound {
                        None => length,
                        Some(other) => b.ins().umin(other, length),
                    });
                }
            }
        }
        let tables = self
            .tables
            .iter()
            .map(|(&v, &slot)| (v, checked_stream(b, words, slot, ordinary)))
            .collect();
        let params = self
            .captures
            .iter()
            .map(|(&v, &slot)| (v, words.read(b, slot)))
            .collect();
        let external = fold
            .captures
            .iter()
            .map(|(&v, &slot)| (v, words.read(b, slot)))
            .collect();
        let spans = match &self.grid {
            Some(grid) => grid.intervals(b, &params, first, ordinary, false),
            None => vec![(first, last)],
        };
        let bound = bound.expect("cursor stream");
        if let Some(grid) = &self.grid {
            grid.admit_counts(b, &tables, bound, ordinary);
        }
        let head = b.create_block();
        let advance = b.create_block();
        let packed = paired::PackedRange::prove(b, fold);
        let mut seed = Vec::new();
        for &(start, _) in &spans {
            seed.push(BlockArg::Value(start));
            b.append_block_param(head, types::I64);
        }
        if let Some(packed) = &packed {
            let scalars = self
                .lanes
                .iter()
                .map(|&slot| {
                    let bits = words.read(b, fold.base + slot);
                    b.ins().bitcast(types::F64, flags, bits)
                })
                .collect::<Vec<_>>();
            for value in packed.pack(b, &scalars) {
                seed.push(value.into());
                let ty = b.func.dfg.value_type(value);
                b.append_block_param(head, ty);
                b.append_block_param(advance, ty);
            }
        } else {
            for &slot in &self.lanes {
                let bits = words.read(b, fold.base + slot);
                seed.push(b.ins().bitcast(types::F64, flags, bits).into());
                b.append_block_param(head, types::F64);
                b.append_block_param(advance, types::F64);
            }
        }
        b.ins().jump(head, &seed);
        b.switch_to_block(head);
        let args = b.block_params(head).to_vec();
        let (coordinates, carried) = args.split_at(spans.len());
        let env = Environment {
            cursor: coordinates[0],
            params,
            tables,
        };
        let ([start, end], admitted) = if let Some(grid) = &self.grid {
            grid.produce(b, &env, coordinates, bound, failure, ordinary)
        } else {
            let mut prefix = Vec::new();
            env.emit(b, &self.prefix, &mut prefix, failure, ordinary);
            let join = b.create_block();
            b.append_block_param(join, types::I64);
            b.append_block_param(join, types::I64);
            let branches = self
                .arms
                .iter()
                .map(|_| b.create_block())
                .collect::<Vec<_>>();
            if let Some(split) = self.branch {
                b.ins()
                    .brif(prefix[split.expression], branches[1], &[], branches[0], &[]);
            } else {
                b.ins().jump(branches[0], &[]);
            }
            for (block, arm) in branches.into_iter().zip(&self.arms) {
                b.switch_to_block(block);
                b.seal_block(block);
                let mut values = prefix.clone();
                env.emit(b, &arm.steps, &mut values, failure, ordinary);
                let bounds = arm
                    .bounds
                    .map(|word| BlockArg::Value(env.value(b, &values, word)));
                b.ins().jump(join, &bounds);
            }
            b.switch_to_block(join);
            b.seal_block(join);
            let start = b.block_params(join)[0];
            let end = b.block_params(join)[1];
            ([start, end], None)
        };
        let nonempty =
            admitted.unwrap_or_else(|| b.ins().icmp(IntCC::UnsignedLessThan, start, end));
        let check = b.create_block();
        let pass = carried
            .iter()
            .copied()
            .map(BlockArg::Value)
            .collect::<Vec<_>>();
        b.ins().brif(nonempty, check, &[], advance, &pass);
        b.switch_to_block(check);
        b.seal_block(check);
        if admitted.is_none() {
            let nonzero = b.ins().icmp_imm(IntCC::NotEqual, start, 0);
            let through = b.ins().iadd_imm(end, -1);
            let fits = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, through, bound);
            let valid = b.ins().band(nonzero, fits);
            require(b, valid, ordinary);
        }
        let stable = fixed
            .into_iter()
            .map(|address| {
                address.map(|ptr| {
                    let value = b.ins().load(types::F64, flags, ptr, 0);
                    b.ins().bitcast(types::I64, flags, value)
                })
            })
            .collect();
        let inputs = Inputs {
            pointers,
            stable,
            external,
            keys: None,
            key_limit: None,
        };
        let sums = match &packed {
            Some(packed) => packed.reduce(fold, b, start..end, carried, &inputs),
            None => fold.reduce_range(b, start, end, carried, &inputs, ordinary),
        };
        let sums = sums.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        b.ins().jump(advance, &sums);
        b.switch_to_block(advance);
        b.seal_block(advance);
        let sums = b.block_params(advance).to_vec();
        advance_coordinates(b, head, self.grid.as_ref(), &spans, coordinates, &sums);
        self.publish(b, words, fold, run, &packed, sums, last);
        b.ins().jump(ordinary, &[]);
        // Replay checked scalar failures at their precise source origin.
        b.switch_to_block(failure);
        b.seal_block(failure);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }

    fn publish(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        fold: &Kernel,
        run: &Run,
        packed: &Option<paired::PackedRange>,
        sums: Vec<Value>,
        last: Value,
    ) {
        let flags = MemFlags::new();
        let sums = match packed {
            Some(packed) => packed.unpack(b, &sums),
            None => sums,
        };
        for (&slot, sum) in self.lanes.iter().zip(sums) {
            let bits = b.ins().bitcast(types::I64, flags, sum);
            words.write(b, fold.base + slot, bits);
        }
        words.write(b, run.cursor, last);
    }
}

fn advance_coordinates(
    b: &mut FunctionBuilder<'_>,
    head: Block,
    grid: Option<&clipped::Grid>,
    spans: &[(Value, Value)],
    coordinates: &[Value],
    sums: &[Value],
) {
    // Every interval is either a unit-step coordinate or an exact
    // multiple of its proved increment, including the exclusive end.
    for i in (0..spans.len()).rev() {
        let increment = grid.map_or(1, |grid| grid.increment(i));
        let next = b.ins().iadd_imm(coordinates[i], increment as i64);
        let mut resumed = coordinates[..i]
            .iter()
            .copied()
            .map(BlockArg::Value)
            .collect::<Vec<_>>();
        resumed.push(BlockArg::Value(next));
        resumed.extend(
            spans[i + 1..]
                .iter()
                .map(|&(start, _)| BlockArg::Value(start)),
        );
        resumed.extend(sums.iter().copied().map(BlockArg::Value));
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, spans[i].1);
        let carry = b.create_block();
        b.ins().brif(more, head, &resumed, carry, &[]);
        b.switch_to_block(carry);
        b.seal_block(carry);
    }
    b.seal_block(head);
}
