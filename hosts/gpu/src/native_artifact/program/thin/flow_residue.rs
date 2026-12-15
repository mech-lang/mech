//! Fuse a private first-period query over unequal known words.
//! Two known words conflict for a period exactly when it divides their gap.
use super::{Action, End, Flow, Id, IntCC, Loop, P, Plan, Result, Scalar, Source, types};
use crate::native_artifact::program::prepare::collection_reductions::{after, generator};
use crate::native_artifact::program::thin::Helper;
use cranelift_codegen::ir::{Block, InstBuilder, Value};
use cranelift_frontend::Variable;
use mech_engine::native_artifact::{
    NativeCollectionLoop, NativeCollectionResult, NativeIterationTerminator as T,
    NativeProgramCollection, NativeProgramFacts, NativeProgramReadRole as Read,
    NativeScalarOp as Op,
};
use mech_engine::resident::collection_reductions::{CountKeyKind, unrestricted_row};

#[path = "emit_packed_join.rs"]
mod emit_packed_join;
#[path = "emit_period_search.rs"]
mod emit_period_search;
#[path = "emit_row_period.rs"]
mod emit_row_period;
#[path = "emit_short_rows.rs"]
mod emit_short_rows;
#[path = "packed_conflict.rs"]
mod packed_conflict;
#[path = "period_search.rs"]
mod period_search;
#[path = "row_period.rs"]
mod row_period;
#[path = "slot_period.rs"]
mod slot_period;

const SMALL_WORDS: i64 = u64::BITS as i64;

#[derive(Clone, Copy)]
pub(super) struct Query {
    pub start: u32,
    next: u32,
    codes: Id,
    length: Id,
    missing: u64,
    result: Id,
}

struct Matcher<'f, 'p> {
    plan: &'p Plan,
    facts: &'f NativeProgramFacts<'p>,
}

fn ordinal(value: &mech_core::ValueData) -> Option<u64> {
    u64::try_from(mech_core::selector::signed_positional_ordinal(value).ok()?).ok()
}

impl<'p> Matcher<'_, 'p> {
    fn collection(&self, id: u32) -> Option<&'p NativeProgramCollection> {
        let collection = self.plan.collections().get(id as usize)?;
        (collection.kind() == mech_engine::ComprehensionKind::Matrix
            && matches!(collection.result(), NativeCollectionResult::Materialized)
            && unrestricted_row(
                self.plan.values()[collection.output().get() as usize].definition(),
                CountKeyKind::U64,
            ))
        .then_some(collection)
    }

    fn at_begin(&self, site: u32) -> Option<(u32, &'p NativeProgramCollection)> {
        let Action::CollectionBegin { collection } =
            self.plan.blocks().get(site as usize)?.action()
        else {
            return None;
        };
        Some((*collection, self.collection(*collection)?))
    }

    fn primitive(&self, site: u32, op: Op) -> Option<(&'p [Id], Id)> {
        let Action::Scalar(Scalar::Primitive {
            op: actual,
            operands,
            output,
        }) = self.plan.blocks().get(site as usize)?.action()
        else {
            return None;
        };
        (*actual == op).then_some((operands, *output))
    }

    fn library(&self, site: u32, operation: P) -> Option<(&'p [Id], Id)> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.plan.blocks().get(site as usize)?.action()
        else {
            return None;
        };
        (template.primitive() == operation).then_some((operands, *output))
    }

    fn guard(&self, site: u32, condition: Id, rejected: u32) -> Option<u32> {
        let T::Scalar(End::Branch {
            condition: test,
            yes,
            no,
        }) = self.plan.blocks().get(site as usize)?.terminator()
        else {
            return None;
        };
        if test != condition || no != rejected {
            return None;
        }
        let block = self.plan.blocks().get(yes as usize)?;
        if matches!(block.action(), Action::Scalar(Scalar::None)) {
            after(self.plan, yes)
        } else {
            Some(yes)
        }
    }

    fn constant(&self, id: Id) -> Option<&'p mech_core::ValueData> {
        self.plan
            .constants()
            .iter()
            .find_map(|c| (c.value() == id).then(|| c.constant().data()))
    }

    fn u64_constant(&self, id: Id) -> Option<u64> {
        let mech_core::ValueData::U64(value) = self.constant(id)? else {
            return None;
        };
        Some(*value)
    }

    fn range(&self, id: u32, limit: Id) -> Option<&'p NativeCollectionLoop> {
        let (iteration, generator) = generator(self.plan, id)?;
        let Source::U64Range(range) = generator.source() else {
            return None;
        };
        let [first, last] = *range.operands();
        let initial = after(self.plan, self.collection(id)?.begin())?;
        let direct = initial == range.prepare();
        let length_then_range = self
            .library(initial, P::SequenceLength)
            .is_some_and(|(_, result)| result == limit)
            && after(self.plan, initial) == Some(range.prepare());
        if self.u64_constant(first) != Some(1)
            || last != limit
            || range.template().primitive() != P::RangeInclusive
            || range.before_collection_begin()
            || !(direct || length_then_range)
            || after(self.plan, range.prepare())? != generator.initialize()
            || !matches!(self.plan.blocks()[range.prepare() as usize].action(),
                Action::PrepareU64Range { iteration: owner } if *owner == iteration)
        {
            return None;
        }
        Some(generator)
    }

    fn loop_shape(
        &self,
        iteration: u32,
        collection: u32,
        parent: Option<u32>,
        source: Id,
        exit: u32,
    ) -> Option<&'p NativeCollectionLoop> {
        let Loop::Collection(g) = self.plan.iterations().get(iteration as usize)? else {
            return None;
        };
        (g.collection() == collection
            && g.parent() == parent
            && matches!(g.source(), Source::Value(value) if *value == source)
            && after(self.plan, g.exit())? == exit
            && after(self.plan, g.initialize())? == g.header()
            && after(self.plan, g.latch())? == g.header()
            && matches!(self.plan.blocks()[g.body() as usize].action(),
                Action::CollectionElement { iteration: owner } if *owner == iteration))
        .then_some(g)
    }

    fn push(&self, site: u32, id: u32, value: Id) -> Option<()> {
        let collection = self.collection(id)?;
        (site == collection.push()
            && matches!(self.plan.blocks()[site as usize].action(),
                Action::CollectionPush { collection, value: v } if *collection == id && *v == value))
        .then_some(())
    }

    fn known_positions(&self, id: u32) -> Option<(Id, Id, u64)> {
        let (_, generator) = generator(self.plan, id)?;
        let Source::U64Range(range) = generator.source() else {
            return None;
        };
        let length = range.operands()[1];
        let g = self.range(id, length)?;
        let position = g.element()?;

        let load = after(self.plan, g.body())?;
        let ([codes, index], word) = self.library(load, P::MatrixScalarAccess)? else {
            return None;
        };
        let [definition] = self.facts.definition_sites(length.get()).ok()? else {
            return None;
        };
        let (length_args, _) = self.library(definition.site()?, P::SequenceLength)?;
        if *index != position || length_args != [*codes] {
            return None;
        }
        let test = after(self.plan, load)?;
        let ([value, missing], selected) = self.primitive(test, Op::U64Ne)? else {
            return None;
        };
        if *value != word {
            return None;
        }
        let push = self.guard(test, selected, g.latch())?;
        self.push(push, id, position)?;
        Some((*codes, length, self.u64_constant(*missing)?))
    }

    fn unequal_gaps(&self, known: &NativeProgramCollection, codes: Id) -> Option<(Id, u32)> {
        let (id, gaps) = self.at_begin(after(self.plan, known.finish())?)?;
        let [outer, inner] = gaps.generators() else {
            return None;
        };
        let a = self.loop_shape(*outer, id, gaps.parent(), known.output(), gaps.finish())?;
        let b = self.loop_shape(*inner, id, Some(*outer), known.output(), a.latch())?;
        if after(self.plan, gaps.begin())? != a.initialize()
            || after(self.plan, a.body())? != b.initialize()
        {
            return None;
        }
        let (i, j) = (a.element()?, b.element()?);
        let order = after(self.plan, b.body())?;
        let (args, ordered) = self.primitive(order, Op::U64Gt)?;
        if args != [j, i] {
            return None;
        }
        let left = self.guard(order, ordered, b.latch())?;
        let (args, first) = self.library(left, P::MatrixScalarAccess)?;
        let right = after(self.plan, left)?;
        let (other, next) = self.library(right, P::MatrixScalarAccess)?;
        if args != [codes, i] || other != [codes, j] {
            return None;
        }
        let unequal = after(self.plan, right)?;
        let (args, different) = self.primitive(unequal, Op::U64Ne)?;
        if args != [first, next] {
            return None;
        }
        let sub = self.guard(unequal, different, b.latch())?;
        let (args, gap) = self.primitive(sub, Op::U64Sub)?;
        if args != [j, i] || after(self.plan, gaps.push())? != b.latch() {
            return None;
        }
        self.push(after(self.plan, sub)?, id, gap)?;
        Some((gaps.output(), after(self.plan, gaps.finish())?))
    }

    fn feasible_period(&self, gaps: Id, length: Id, site: u32) -> Option<(u32, Id)> {
        let (id, periods) = self.at_begin(site)?;
        let p = self.range(id, length)?;
        let period = p.element()?;
        let (c, conflicts) = self.at_begin(after(self.plan, p.body())?)?;
        let [check] = conflicts.generators() else {
            return None;
        };
        let g = self.loop_shape(
            *check,
            c,
            periods.generators().first().copied(),
            gaps,
            conflicts.finish(),
        )?;
        if after(self.plan, conflicts.begin())? != g.initialize()
            || after(self.plan, conflicts.push())? != g.latch()
        {
            return None;
        }
        let gap = g.element()?;
        let modulo = after(self.plan, g.body())?;
        let (args, remainder) = self.primitive(modulo, Op::U64Rem)?;
        if args != [gap, period] {
            return None;
        }
        let zero_test = after(self.plan, modulo)?;
        let ([value, zero], divisible) = self.primitive(zero_test, Op::U64Eq)? else {
            return None;
        };
        if *value != remainder || self.u64_constant(*zero) != Some(0) {
            return None;
        }
        self.push(self.guard(zero_test, divisible, g.latch())?, c, gap)?;

        let count = after(self.plan, conflicts.finish())?;
        let (args, checked) = self.library(count, P::SequenceLength)?;
        let test = after(self.plan, count)?;
        let ([value, zero], none) = self.primitive(test, Op::U64Eq)? else {
            return None;
        };
        if args != [conflicts.output()] || *value != checked || self.u64_constant(*zero) != Some(0)
        {
            return None;
        }
        self.push(self.guard(test, none, p.latch())?, id, period)?;

        let first = after(self.plan, periods.finish())?;
        let ([row, index], result) = self.library(first, P::MatrixScalarAccess)? else {
            return None;
        };
        (*row == periods.output() && ordinal(self.constant(*index)?) == Some(1))
            .then_some((first, result))
    }

    // No other consumer can depend on the private values skipped by the query.
    // Scope validation already forbids incoming branches into a live builder.
    fn private_region(&self, start: u32, end: u32) -> Option<()> {
        self.private_region_except(start, end, None, None)
    }

    fn private_region_except(
        &self,
        start: u32,
        end: u32,
        retained: Option<Id>,
        integrity_failure: Option<u32>,
    ) -> Option<()> {
        let mut region = vec![false; self.plan.blocks().len()];
        let mut pending = vec![start];
        while let Some(site) = pending.pop() {
            if site == end || std::mem::replace(region.get_mut(site as usize)?, true) {
                continue;
            }
            if self.plan.activation_boundary() == Some(site) {
                return None;
            }
            let [first, second] = self.facts.successors(site).ok()?;
            let terminator = self.plan.blocks()[site as usize].terminator();
            let allowed_exit = terminator == T::Scalar(End::Reject)
                || (integrity_failure == Some(site)
                    && terminator == T::Scalar(End::IntegrityFailure));
            if first.is_none() && second.is_none() && !allowed_exit {
                return None;
            }
            pending.extend(first);
            pending.extend(second);
        }
        for (site, block) in self.plan.blocks().iter().enumerate() {
            if !region[site] {
                continue;
            }
            let value = match block.action() {
                Action::Scalar(Scalar::Primitive { output, .. } | Scalar::Copy { output, .. })
                | Action::LibraryCall { output, .. }
                | Action::Structural { output, .. } => *output,
                Action::CollectionBegin { collection }
                | Action::CollectionFinish { collection } => {
                    self.plan.collections().get(*collection as usize)?.output()
                }
                Action::CollectionElement { iteration } => {
                    let Loop::Collection(g) = self.plan.iterations().get(*iteration as usize)?
                    else {
                        return None;
                    };
                    g.element()?
                }
                Action::PrepareU64Range { iteration } => {
                    let Loop::Collection(g) = self.plan.iterations().get(*iteration as usize)?
                    else {
                        return None;
                    };
                    g.source().semantic_value()
                }
                Action::Scalar(Scalar::None)
                | Action::CollectionPush { .. }
                | Action::Initialize { .. }
                | Action::Latch { .. } => continue,
                _ => return None,
            };
            if retained == Some(value) {
                continue;
            }
            if !self
                .facts
                .read_roles(value)
                .ok()?
                .iter()
                .all(|read| match *read {
                    Read::Action(site) | Read::Terminator(site) => {
                        site == end || region[site as usize]
                    }
                    Read::LoopSeed(iteration)
                    | Read::LoopNext(iteration)
                    | Read::LoopReturned(iteration) => {
                        match &self.plan.iterations()[iteration as usize] {
                            Loop::Tail(tail) => {
                                region[tail.initialize() as usize]
                                    && region[tail.latch() as usize]
                                    && region[tail.finish() as usize]
                            }
                            _ => false,
                        }
                    }
                    Read::CollectionSource(iteration) => {
                        match &self.plan.iterations()[iteration as usize] {
                            Loop::Collection(g) => region[g.initialize() as usize],
                            _ => false,
                        }
                    }
                    _ => false,
                })
            {
                return None;
            }
        }
        Some(())
    }

    fn query(&self, id: u32) -> Option<Query> {
        let known = self.collection(id)?;
        let (codes, length, missing) = self.known_positions(id)?;
        let (gaps, site) = self.unequal_gaps(known, codes)?;
        let (first, result) = self.feasible_period(gaps, length, site)?;
        self.private_region(known.begin(), first)?;
        Some(Query {
            start: known.begin(),
            next: after(self.plan, first)?,
            codes,
            length,
            missing,
            result,
        })
    }
}

#[derive(Clone)]
pub(super) struct Optimization(Kind);

#[derive(Clone)]
enum Kind {
    FirstPeriod(Query),
    SortedConflict(packed_conflict::Query),
    PeriodSearch(period_search::Query),
    TextPeriod(Box<row_period::Query>),
}

pub(super) fn queries(facts: &NativeProgramFacts<'_>, max_stack_bytes: u64) -> Vec<Option<Optimization>> {
    let plan = facts.plan();
    let matcher = Matcher {
        plan,
        facts,
    };
    let mut queries = vec![None; plan.blocks().len()];
    if cfg!(feature = "thin-general") {
        return queries;
    }
    for id in 0..plan.collections().len() as u32 {
        if let Some(query) = matcher.query(id) {
            queries[query.start as usize] = Some(Optimization(Kind::FirstPeriod(query)));
            if let Some(lines) = matcher.line_period_sum(query) {
                queries[lines.start as usize] =
                    Some(Optimization(Kind::TextPeriod(Box::new(lines))));
            }
        } else if max_stack_bytes >= 48 * 1024
            && let Some(query) = matcher.period_search(id)
        {
            queries[query.start as usize] = Some(Optimization(Kind::PeriodSearch(query)));
            if let Some(text) = matcher.joined_period_search(query) {
                queries[text.start as usize] = Some(Optimization(Kind::TextPeriod(Box::new(text))));
            }
        }
    }
    if max_stack_bytes >= 48 * 1024 {
        for site in 0..plan.blocks().len() as u32 {
            if queries[site as usize].is_some() {
                continue;
            }
            if let Some(search) = matcher.strided_period(site) {
                queries[site as usize] = Some(Optimization(Kind::PeriodSearch(search)));
                if let Some(text) = matcher.sum_text_rows(search, None)
                    .or_else(|| matcher.joined_guarded_period(search))
                {
                    queries[text.start as usize] =
                        Some(Optimization(Kind::TextPeriod(Box::new(text))));
                }
            }
        }
    }
    if max_stack_bytes >= 8192 {
        for (site, query) in queries.iter_mut().enumerate() {
            if query.is_none()
                && let Some(conflict) = matcher.sorted_conflict(site as u32)
            {
                *query = Some(Optimization(Kind::SortedConflict(conflict)));
            }
        }
    }
    queries
}

#[derive(Clone, Copy)]
pub(super) struct JoinedPrefix {
    pub(super) cursor: Variable,
    pub(super) length: Variable,
}

/// The same immutable text and palette may feed the two period reductions.
/// Between them, follow only a straight-line path that cannot use period scratch.
pub(super) fn paired_text_periods(
    facts: &NativeProgramFacts<'_>,
    queries: &[Option<Optimization>],
) -> Option<(usize, usize)> {
    let plan = facts.plan();
    if !cfg!(target_arch = "aarch64") {
        return None;
    }
    queries.iter().enumerate().find_map(|(start, query)| {
        let Some(Optimization(Kind::TextPeriod(rows))) = query else {
            return None;
        };
        if rows.join || plan.blocks()[start].iteration().is_some() {
            return None;
        }
        let [definition] = facts.definition_sites(rows.text.get()).ok()? else {
            return None;
        };
        if !facts.strictly_dominates(definition.site()?, rows.start).ok()? {
            return None;
        }
        let mut site = rows.next;
        for _ in 0..queries.len() {
            if plan.activation_boundary() == Some(site)
                || plan.blocks().get(site as usize)?.iteration().is_some()
            {
                return None;
            }
            if let Some(optimization) = queries.get(site as usize)?.as_ref() {
                let Kind::TextPeriod(joined) = &optimization.0 else {
                    return None;
                };
                return (joined.join
                    && joined.text == rows.text
                    && joined.masks == rows.masks
                    && facts.strictly_dominates(rows.start, site).ok()?)
                    .then_some((start, site as usize));
            }
            let [Some(next), None] = facts.successors(site).ok()? else {
                return None;
            };
            site = next;
        }
        None
    })
}

impl Flow<'_, '_, '_> {
    pub(super) fn residue_query(
        &mut self,
        optimization: &Optimization,
        prefix: Option<JoinedPrefix>,
    ) -> Result<()> {
        match &optimization.0 {
            Kind::FirstPeriod(query) => self.small_residue_query(*query),
            Kind::SortedConflict(query) => self.sorted_conflict(*query),
            Kind::PeriodSearch(query) => self.bounded_period_search(*query),
            Kind::TextPeriod(query) => self.packed_text_period(**query, prefix),
        }
    }

    fn small_residue_query(&mut self, query: Query) -> Result<()> {
        let length = self.word(query.length)?;
        let codes = self.word(query.codes)?;
        let original = self.body.b.create_block();
        let small = self.body.b.create_block();
        let in_small_range = self.body.b.ins().iadd_imm(length, -1);
        let in_small_range =
            self.body
                .b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, in_small_range, SMALL_WORDS);
        self.body
            .b
            .ins()
            .brif(in_small_range, small, &[], original, &[]);

        self.body.b.switch_to_block(small);
        let data = self.body.pointer(Helper::Data, codes, length)?;
        let missing = self.iconst(query.missing);
        let gaps = self.small_unequal_gaps(data, length, missing);
        let period = self.first_nondivisor(gaps)?;
        self.write(query.result, &[period])?;
        self.body
            .b
            .ins()
            .jump(self.blocks[query.next as usize], &[]);

        self.body.b.switch_to_block(original);
        Ok(())
    }

    fn small_unequal_gaps(&mut self, data: Value, length: Value, missing: Value) -> Value {
        let first = self.body.b.create_block();
        let left = self.body.b.create_block();
        let right = self.body.b.create_block();
        let pair = self.body.b.create_block();
        let next_left = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.word_params(first, 2);
        self.word_params(right, 2);
        self.word_params(next_left, 1);
        self.word_params(done, 1);
        let zero = self.iconst(0);
        self.body.b.ins().jump(first, &[zero.into(), zero.into()]);

        self.body.b.switch_to_block(first);
        let i = self.body.b.block_params(first)[0];
        let gaps = self.body.b.block_params(first)[1];
        let j = self.body.b.ins().iadd_imm(i, 1);
        let more = self.body.b.ins().icmp(IntCC::UnsignedLessThan, j, length);
        self.body
            .b
            .ins()
            .brif(more, left, &[], done, &[gaps.into()]);

        self.body.b.switch_to_block(left);
        let lhs = self.native_word_at(data, i);
        let known = self.body.b.ins().icmp(IntCC::NotEqual, lhs, missing);
        self.body.b.ins().brif(
            known,
            right,
            &[j.into(), gaps.into()],
            next_left,
            &[gaps.into()],
        );

        self.body.b.switch_to_block(right);
        let k = self.body.b.block_params(right)[0];
        let gaps = self.body.b.block_params(right)[1];
        let more = self.body.b.ins().icmp(IntCC::UnsignedLessThan, k, length);
        self.body
            .b
            .ins()
            .brif(more, pair, &[], next_left, &[gaps.into()]);

        self.body.b.switch_to_block(pair);
        let rhs = self.native_word_at(data, k);
        let known = self.body.b.ins().icmp(IntCC::NotEqual, rhs, missing);
        let different = self.body.b.ins().icmp(IntCC::NotEqual, rhs, lhs);
        let invalid = self.body.b.ins().band(known, different);
        let invalid = self.body.b.ins().uextend(types::I64, invalid);
        let gap = self.body.b.ins().isub(k, i);
        let bit = self.body.b.ins().ishl(invalid, gap);
        let accumulated = self.body.b.ins().bor(gaps, bit);
        let next = self.body.b.ins().iadd_imm(k, 1);
        self.body
            .b
            .ins()
            .jump(right, &[next.into(), accumulated.into()]);

        self.body.b.switch_to_block(next_left);
        let gaps_next = self.body.b.block_params(next_left)[0];
        self.body.b.ins().jump(first, &[j.into(), gaps_next.into()]);
        self.body.b.switch_to_block(done);
        self.body.b.block_params(done)[0]
    }

    fn first_nondivisor(&mut self, gaps: Value) -> Result<Value> {
        let masks = (1..=SMALL_WORDS as usize)
            .map(|p| {
                (p..SMALL_WORDS as usize)
                    .step_by(p)
                    .fold(0u64, |mask, gap| mask | (1 << gap))
            })
            .flat_map(u64::to_ne_bytes)
            .collect();
        let masks = self.body.static_data(masks, 8)?;
        let test = self.body.b.create_block();
        let done = self.body.b.create_block();
        self.word_params(test, 1);
        let zero = self.iconst(0);
        self.body.b.ins().jump(test, &[zero.into()]);
        self.body.b.switch_to_block(test);
        let index = self.body.b.block_params(test)[0];
        let multiples = self.native_word_at(masks, index);
        let invalid = self.body.b.ins().band(gaps, multiples);
        let period = self.body.b.ins().iadd_imm(index, 1);
        self.body
            .b
            .ins()
            .brif(invalid, test, &[period.into()], done, &[]);

        self.body.b.switch_to_block(done);
        Ok(period)
    }

    fn word_params(&mut self, block: Block, count: usize) {
        for _ in 0..count {
            self.body.b.append_block_param(block, types::I64);
        }
    }
}
