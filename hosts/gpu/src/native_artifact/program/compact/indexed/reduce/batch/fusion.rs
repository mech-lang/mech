//! Fuse a stable filter with an ordered extremum of its output. Adjacent
//! producers on the same immutable index stream can share a single gather.
//! A successful scan supplies the ordinary collection headers and carries
//! the optional winning index and *original* score to the later fold.
use super::*;
use crate::native_artifact::program::compact::{arrays::Arrays, indexed::filter::Filter};
use cranelift_codegen::ir::StackSlot;

#[derive(Default)]
pub(in crate::native_artifact::program::compact) struct Fusion(Vec<Group>);

struct Group {
    scan: Scan,
    members: Vec<Member>,
    packet: StackSlot,
}
struct Member {
    producer: u32,
    collection: u32,
    consumer: u32,
    threshold: u64,
    owner: i32,
    winner: i32,
}
struct Pair {
    producer: u32,
    consumer: u32,
    filter: Filter,
    order: Op,
    threshold: u64,
}

impl Input<'_> {
    // A slot used as a capture in two separate loops must denote exactly
    // one immutable value throughout this activation. Exclude loop-carried
    // bindings, join assignments and every re-enterable definition.
    fn invariant(&self, slot: usize) -> bool {
        let mut defined = false;
        for (site, defs) in self.flow.defs.iter().enumerate() {
            if self.flow.reachable[site] && defs.iter().any(|&v| self.layout.slot(v) == slot) {
                if defined || self.flow.can_revisit(site) {
                    return false;
                }
                defined = true;
            }
        }
        true
    }

    fn pair(&self, producer: u32, consumer: u32, visit: &Visit) -> Option<Pair> {
        use Op::*;
        let Loop::Collection(cursor) = &self.plan.iterations()[producer as usize] else {
            return None;
        };
        match cursor.source() {
            Source::Value(id) if self.invariant(self.layout.slot(id.get())) => {}
            Source::U64Range(range) if self.bits(range.operands()[0]) == Some(1) => {}
            _ => return None,
        }
        let def = &self.plan.collections()[cursor.collection() as usize];
        if !self.flow.reachable[cursor.header() as usize]
            || cursor.parent().is_some()
            || self.flow.can_revisit(cursor.initialize() as usize)
            || Some(def.output()) != visit.source
            || !self.invariant(self.layout.slot(def.output().get()))
        {
            return None;
        }

        let filter = self.filter(producer)?;
        let (op, score, limit) = filter.predicate;
        let (order, key) = visit.compare?;
        let f = &filter.formula;
        // All admitted rows beat the initial threshold or tie it. All
        // discarded rows are worse. With a strict filter a rejected tie
        // can win only on an empty stream, which keeps the source seed.
        if !matches!(
            (op, order),
            (F64Gt | F64Ge, F64Gt | F64Ge) | (F64Lt | F64Le, F64Lt | F64Le)
        ) || score != key
            || f.kind != visit.formula.kind
            || f.matrix != visit.formula.matrix
            || f.width != visit.formula.width
            || f.steps.len() != limit + 1
            || f.steps[..limit] != visit.formula.steps
        {
            return None;
        }
        let Step::Capture(slot) = f.steps[limit] else {
            return None;
        };
        let Initial::Bits(threshold) = self.initial.get(&slot)? else {
            return None;
        };
        if !f64::from_bits(*threshold).is_finite()
            || !self.invariant(f.matrix?)
            || f.steps.iter().any(|step| match step {
                Step::Cell { row: Some(v), .. } | Step::Capture(v) => !self.invariant(*v),
                _ => false,
            })
        {
            return None;
        }
        Some(Pair {
            producer,
            consumer,
            filter,
            order,
            threshold: *threshold,
        })
    }

    // Only straight-line collection bookkeeping may separate the two
    // headers. In particular the second builder is freshly initialized,
    // and no binding of the second expression is produced by the first.
    fn adjacent(&self, a: &Pair, b: &Pair) -> bool {
        let (Loop::Collection(first), Loop::Collection(second)) = (
            &self.plan.iterations()[a.producer as usize],
            &self.plan.iterations()[b.producer as usize],
        ) else {
            return false;
        };
        let x = &self.plan.collections()[first.collection() as usize];
        let y = &self.plan.collections()[second.collection() as usize];
        if a.filter.source != b.filter.source
            || a.filter.formula.matrix != b.filter.formula.matrix
            || a.filter.formula.kind != b.filter.formula.kind
            || b.filter.formula.matrix == Some(self.layout.slot(x.output().get()))
        {
            return false;
        }
        let mut site = first.exit();
        let mut bridge = vec![x.finish()];
        match (first.source(), second.source()) {
            (Source::Value(l), Source::Value(r)) if l == r => bridge.push(y.begin()),
            (Source::U64Range(l), Source::U64Range(r))
                if l.operands() == r.operands()
                    && l.template().primitive() == r.template().primitive()
                    && self.invariant(self.layout.slot(l.operands()[1].get())) =>
            {
                if r.before_collection_begin() {
                    bridge.extend([r.prepare(), y.begin()]);
                } else {
                    bridge.extend([y.begin(), r.prepare()]);
                }
            }
            _ => return false,
        }
        bridge.push(second.initialize());
        let mut expected = bridge.into_iter();
        let mut seen = BTreeSet::new();
        while site != second.header() {
            if !seen.insert(site) {
                return false;
            }
            let block = &self.plan.blocks()[site as usize];
            if !matches!(block.action(), Action::Scalar(Scalar::None))
                && Some(site) != expected.next()
            {
                return false;
            }
            let Term::Scalar(Branch::Jump(next)) = block.terminator() else {
                return false;
            };
            site = next;
        }
        expected.next().is_none()
    }
}

impl Fusion {
    pub(in crate::native_artifact::program::compact) fn derive(
        input: &Input,
        b: &mut FunctionBuilder,
    ) -> Self {
        let mut producers = BTreeMap::new();
        for (i, lp) in input.plan.iterations().iter().enumerate() {
            if let Loop::Collection(c) = lp
                && input.flow.reachable[c.header() as usize]
                && c.parent().is_none()
            {
                let out = input.plan.collections()[c.collection() as usize].output();
                producers.insert(out.get(), i as u32);
            }
        }
        if producers.is_empty() {
            return Self::default();
        }
        let mut pairs = BTreeMap::new();
        for (i, lp) in input.plan.iterations().iter().enumerate() {
            if let Loop::Tail(tail) = lp
                && input.flow.reachable[tail.header() as usize]
                && tail.parent().is_none()
                && !input.flow.can_revisit(tail.initialize() as usize)
                && let Some(visit) = input.reduction(tail)
                && let Some(&id) = visit.source.and_then(|v| producers.get(&v.get()))
                && let Some(pair) = input.pair(id, i as u32, &visit)
            {
                pairs.entry(id).or_insert(pair);
            }
        }
        let mut groups = vec![];
        while let Some((_, first)) = pairs.pop_first() {
            let mut members = vec![first];
            if let Some((_, second)) = pairs.first_key_value()
                && input.adjacent(&members[0], second)
            {
                members.push(pairs.pop_first().unwrap().1);
            }
            groups.push(Group::new(b, members));
        }
        Self(groups)
    }

    pub(in crate::native_artifact::program::compact) fn filter<M: Module>(
        &self,
        input: &Input,
        module: &mut M,
        b: &mut FunctionBuilder,
        words: &Words,
        arrays: &Arrays,
        collections: &Collections,
        iteration: u32,
        error: Block,
    ) -> Result<Option<usize>, NativeCompileError> {
        for group in &self.0 {
            if let Some(i) = group.members.iter().position(|m| m.producer == iteration) {
                if i == 0 {
                    group.emit(input, module, b, words, arrays, collections, error)?;
                } else {
                    let used = b.ins().stack_load(types::I64, group.packet, 0);
                    let finish = b.create_block();
                    check(b, used, finish);
                    group.commit(b, arrays, collections, i, error)?;
                    // This builder consumes the only reference to its buffer.
                    let zero = b.ins().iconst(types::I64, 0);
                    b.ins().stack_store(zero, group.packet, 0);
                    b.ins().jump(finish, &[]);
                    b.switch_to_block(finish);
                }
                return Ok(Some(group.members.len()));
            }
        }
        Ok(None)
    }

    pub(in crate::native_artifact::program::compact) fn reduce(
        &self,
        input: &Input,
        b: &mut FunctionBuilder,
        words: &Words,
        iteration: u32,
    ) -> bool {
        for group in &self.0 {
            if let Some(m) = group.members.iter().find(|m| m.consumer == iteration) {
                let Loop::Tail(tail) = &input.plan.iterations()[iteration as usize] else {
                    unreachable!()
                };
                let base = input.layout.slot(tail.carrier().get());
                let fallback = b.create_block();
                let count = b.ins().stack_load(types::I64, group.packet, m.winner + 16);
                check(b, count, fallback);
                // Only an initial, complete reduction with exactly the
                // certified threshold can consume this result.
                let zero = b.ins().iconst(types::I64, 0);
                b.ins().stack_store(zero, group.packet, m.winner + 16);
                for (offset, bits) in [(0, 0), (1, 1), (3, m.threshold)] {
                    let value = words.read(b, base + offset);
                    let same = b.ins().icmp_imm(I::Equal, value, bits as i64);
                    check(b, same, fallback);
                }
                let index = b.ins().iadd_imm(count, 1);
                let winner = b.ins().stack_load(types::I64, group.packet, m.winner);
                let score = b.ins().stack_load(types::I64, group.packet, m.winner + 8);
                for (i, v) in [index, winner, score, zero].into_iter().enumerate() {
                    words.write(b, base + 1 + i, v);
                }
                b.ins().jump(fallback, &[]);
                b.switch_to_block(fallback);
                return true;
            }
        }
        false
    }
}

impl Group {
    fn new(b: &mut FunctionBuilder, pairs: Vec<Pair>) -> Self {
        // Two source columns per output in the existing kernel packet:
        // (data,len,cap) followed by (winner,score,valid length). Keep the
        // private owners and a pending-builder flag outside that packet.
        let n = pairs.len();
        let packet = b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            (8 + 56 * n) as u32,
            3,
        ));
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().stack_store(zero, packet, 0);
        let first = &pairs[0].filter;
        let mut scan = Scan {
            formula: Formula {
                kind: first.formula.kind,
                matrix: first.formula.matrix,
                ..Default::default()
            },
            source: match first.source {
                Some(slot) => Stream::Indices(slot, first.width),
                None => Stream::Rows(0),
            },
            narrows: false,
            outputs: vec![],
            inactive: vec![],
            tests: vec![],
        };
        let mut members = vec![];
        let mut folds = vec![];
        for (k, pair) in pairs.into_iter().enumerate() {
            let f = pair.filter;
            let (op, score, limit) = f.predicate;
            let base = scan.formula.steps.len();
            scan.formula.width = scan.formula.width.max(f.formula.width);
            for step in f.formula.steps {
                scan.formula.steps.push(match step {
                    Step::Binary(op, l, r) => Step::Binary(op, l + base, r + base),
                    Step::Finite(i) => Step::Finite(i + base),
                    s => s,
                });
            }
            scan.tests.push(Test {
                op,
                score: base + score,
                limit: Limit::Fixed(base + limit),
            });
            folds.push(Test {
                op: pair.order,
                score: base + score,
                limit: Limit::Top(0),
            });
            scan.outputs.push(Output {
                pos: 0,
                filter: Some(f.width),
                control: Some(k),
            });
            let winner = 8 + 24 * (k + n) as i32;
            b.ins().stack_store(zero, packet, winner + 16);
            members.push(Member {
                producer: pair.producer,
                consumer: pair.consumer,
                collection: f.collection,
                threshold: pair.threshold,
                owner: 8 + 48 * n as i32 + 8 * k as i32,
                winner,
            });
        }
        for fold in folds {
            scan.outputs.push(Output {
                pos: 0,
                filter: None,
                control: Some(scan.tests.len()),
            });
            scan.tests.push(fold);
        }
        Self {
            scan,
            members,
            packet,
        }
    }

    fn commit(
        &self,
        b: &mut FunctionBuilder,
        arrays: &Arrays,
        collections: &Collections,
        k: usize,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let m = &self.members[k];
        let at = 8 + 24 * k as i32;
        let [ptr, len, cap, owner] = [at, at + 8, at + 16, m.owner]
            .map(|off| b.ins().stack_load(types::I64, self.packet, off));
        let one = b.ins().iconst(types::I64, 1);
        // Fresh buffers start unpublished. Install one owned reference
        // in the ordinary builder before the collection finish action.
        collections.install_result(
            b,
            arrays,
            m.collection,
            m.producer,
            &[ptr, len, cap, one, len, owner],
            cap,
            error,
        )
    }

    fn emit<M: Module>(
        &self,
        input: &Input,
        module: &mut M,
        b: &mut FunctionBuilder,
        words: &Words,
        arrays: &Arrays,
        collections: &Collections,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let first = &self.members[0];
        let Some((index, count, _)) = collections.scan_cursor(b, first.producer, false) else {
            return Ok(());
        };
        let fallback = b.create_block();
        let zero = b.ins().iconst(types::I64, 0);
        let view = collections.view(b, first.collection);
        for x in [index, view[1], view[2], view[5]] {
            let fresh = b.ins().icmp_imm(I::Equal, x, 0);
            check(b, fresh, fallback);
        }
        check(b, count, fallback);
        let fits = b
            .ins()
            .icmp_imm(I::UnsignedLessThanOrEqual, count, (isize::MAX / 8) as i64);
        check(b, fits, fallback);
        let src = match self.scan.source {
            Stream::Indices(source, _) => {
                let len = words.read(b, source + 1);
                let same = b.ins().icmp(I::Equal, len, count);
                check(b, same, fallback);
                words.read(b, source)
            }
            Stream::Rows(_) => {
                // Rows start at one. An output narrowing must be safe even
                // if every row passes the predicate.
                if self
                    .scan
                    .outputs
                    .iter()
                    .any(|o| o.filter == Some(IndexWidth::U32))
                {
                    let fits =
                        b.ins()
                            .icmp_imm(I::UnsignedLessThanOrEqual, count, i64::from(u32::MAX));
                    check(b, fits, fallback);
                }
                zero
            }
        };
        let mode = collections.read_source_order(module, b, arrays)?;
        let private = b.ins().icmp_imm(I::Equal, mode, 0);
        check(b, private, fallback);
        let bound = self.scan.formula.bind(b, words, fallback);
        let packet = b.ins().stack_addr(types::I64, self.packet, 8);
        let mut allocated = vec![];
        for (k, m) in self.members.iter().enumerate() {
            let out = input.plan.collections()[m.collection as usize].output();
            let element = input.layout.ty(out.get()).element()?;
            let decline = b.create_block();
            b.append_block_param(decline, types::I64);
            let view = arrays.allocate(b, count, element, false, decline)?;
            let resume = b.create_block();
            b.ins().jump(resume, &[]);
            b.switch_to_block(decline);
            for &owner in &allocated {
                arrays.free_private(b, owner, error);
            }
            b.ins().jump(fallback, &[]);
            b.switch_to_block(resume);
            allocated.push(view[5]);
            let at = 8 + 24 * k as i32;
            b.ins().stack_store(view[0], self.packet, at);
            b.ins().stack_store(zero, self.packet, at + 8);
            b.ins().stack_store(count, self.packet, at + 16);
            b.ins().stack_store(view[5], self.packet, m.owner);
            b.ins().stack_store(zero, self.packet, m.winner);
            let limit = b.ins().iconst(types::I64, m.threshold as i64);
            b.ins().stack_store(limit, self.packet, m.winner + 8);
        }
        let little = module.isa().endianness() == cranelift_codegen::ir::Endianness::Little;
        let [next, success] =
            bound.call(module, b, [src, zero, count, packet], |b, bound, args| {
                self.scan.kernel(b, &bound, args, little)
            })?;
        let full = b.ins().icmp(I::Equal, next, count);
        let valid = b.ins().icmp_imm(I::NotEqual, success, 0);
        let ok = b.ins().band(valid, full);
        let finish = b.create_block();
        let miss = b.create_block();
        b.ins().brif(ok, finish, &[], miss, &[]);
        b.switch_to_block(miss);
        for owner in allocated {
            arrays.free_private(b, owner, error);
        }
        b.ins().jump(fallback, &[]);
        b.switch_to_block(finish);
        for (k, m) in self.members.iter().enumerate() {
            let len = b
                .ins()
                .stack_load(types::I64, self.packet, 16 + 24 * k as i32);
            let winner = b.ins().stack_load(types::I64, self.packet, m.winner);
            // An inclusive filter and strict fold can retain only ties.
            // With no change of winner the original seed must survive.
            let valid = b.ins().select(winner, len, zero);
            b.ins().stack_store(valid, self.packet, m.winner + 16);
        }
        self.commit(b, arrays, collections, 0, error)?;
        if self.members.len() > 1 {
            b.ins().stack_store(success, self.packet, 0);
        }
        b.ins().jump(fallback, &[]);
        b.switch_to_block(fallback);
        Ok(())
    }
}
