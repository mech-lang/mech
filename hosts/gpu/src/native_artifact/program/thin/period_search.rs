//! Prove an increasing period search whose optional probes reject only
//! contradictions that would also reject the complete residue check.
use super::{Action, End, Id, Loop, Matcher, Op, P, Scalar, Source, T, after, generator};
use mech_engine::native_artifact::{NativeStructuralStep, NativeTailLoop};

#[derive(Clone, Copy)]
pub(super) struct Query {
    pub start: u32,
    pub(super) next: u32,
    pub(super) codes: Id,
    pub(super) result: Id,
    pub(super) colors: u64,
}

#[derive(Clone, Copy)]
pub(super) struct Walk<'m, 'p> {
    pub(super) proof: &'m Matcher<'m, 'p>,
    pub(super) site: u32,
}

impl<'p> Walk<'_, 'p> {
    pub(super) fn advance(&mut self) -> Option<()> {
        self.site = after(self.proof.plan, self.site)?;
        Some(())
    }

    pub(super) fn library(&mut self, operation: P, args: &[Id]) -> Option<Id> {
        let (actual, result) = self.proof.library(self.site, operation)?;
        if actual != args {
            return None;
        }
        self.advance()?;
        Some(result)
    }

    pub(super) fn scalar(&mut self, operation: Op, args: &[Id]) -> Option<Id> {
        let (actual, result) = self.proof.primitive(self.site, operation)?;
        if actual != args {
            return None;
        }
        self.advance()?;
        Some(result)
    }

    pub(super) fn tuple(&mut self, args: &[Id]) -> Option<Id> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.proof.plan.blocks().get(self.site as usize)?.action()
        else {
            return None;
        };
        if !matches!(template.primitive(), P::CompositePack(_)) || operands.as_ref() != args {
            return None;
        }
        self.advance()?;
        Some(*output)
    }

    fn field(&mut self, tuple: Id, field: u32) -> Option<Id> {
        let Action::Structural {
            source,
            path,
            output,
            ..
        } = self.proof.plan.blocks().get(self.site as usize)?.action()
        else {
            return None;
        };
        if *source != tuple
            || !matches!(path.as_ref(),
            [NativeStructuralStep::TupleItem { ordinal }] if *ordinal == field)
        {
            return None;
        }
        self.advance()?;
        Some(*output)
    }

    pub(super) fn fields<const N: usize>(&mut self, tuple: Id) -> Option<[Id; N]> {
        let mut fields = Vec::with_capacity(N);
        for field in 0..N {
            fields.push(self.field(tuple, field as u32)?);
        }
        fields.try_into().ok()
    }

    fn split(&self, predicate: Id) -> Option<(Self, Self)> {
        let branch = |site| {
            let block = self.proof.plan.blocks().get(site as usize)?;
            match (block.action(), block.terminator()) {
                (
                    Action::Scalar(Scalar::None),
                    T::Scalar(End::LiteralBranch {
                        left,
                        right,
                        yes,
                        no,
                    }),
                ) if left == predicate => Some((right, yes, no)),
                _ => None,
            }
        };
        let (literal, yes, next) = branch(self.site)?;
        let (otherwise, no, impossible) = branch(next)?;
        if !matches!(
            self.proof.constant(literal),
            Some(mech_core::ValueData::Bool(true))
        ) || !matches!(
            self.proof.constant(otherwise),
            Some(mech_core::ValueData::Bool(false))
        ) || self
            .proof
            .plan
            .blocks()
            .get(impossible as usize)?
            .terminator()
            != T::Scalar(End::Reject)
        {
            return None;
        }
        let arm = |site| {
            Some(Self {
                proof: self.proof,
                site: after(self.proof.plan, site)?,
            })
        };
        Some((arm(yes)?, arm(no)?))
    }

    pub(super) fn assign(&mut self, expected: impl FnOnce(Id) -> bool) -> Option<Id> {
        let Action::Scalar(Scalar::Copy { source, output }) =
            self.proof.plan.blocks().get(self.site as usize)?.action()
        else {
            return None;
        };
        if !expected(*source) {
            return None;
        }
        self.advance()?;
        Some(*output)
    }

    pub(super) fn tail(&mut self, seed: Id) -> Option<&'p NativeTailLoop> {
        let Action::Initialize { iteration } =
            self.proof.plan.blocks().get(self.site as usize)?.action()
        else {
            return None;
        };
        let Loop::Tail(loop_) = self.proof.plan.iterations().get(*iteration as usize)? else {
            return None;
        };
        let header = self.proof.plan.blocks().get(loop_.header() as usize)?;
        let body = self.proof.plan.blocks().get(loop_.body() as usize)?;
        if !matches!(header.action(), Action::Scalar(Scalar::None))
            || !matches!(body.action(), Action::Scalar(Scalar::None))
            || header.terminator()
                != (T::TailHeader {
                    iteration: *iteration,
                    body: loop_.body(),
                })
            || loop_.seed() != seed
            || loop_.initialize() != self.site
            || after(self.proof.plan, loop_.initialize())? != loop_.header()
            || after(self.proof.plan, loop_.latch())? != loop_.header()
        {
            return None;
        }
        self.site = after(self.proof.plan, loop_.body())?;
        Some(loop_)
    }

    pub(super) fn returned(&mut self, tail: &NativeTailLoop, value: Id) -> Option<Id> {
        if self.assign(|word| word == value)? != tail.returned()
            || self.site != tail.exit()
            || self.assign(|word| word == tail.returned())? != tail.result()
        {
            return None;
        }
        Some(tail.result())
    }
}

impl Matcher<'_, '_> {
    fn probes(&self, site: u32, known: Id) -> Option<(Id, u32)> {
        let (id, collection) = self.at_begin(site)?;
        let (_, generator) = generator(self.plan, id)?;
        let Source::U64Range(range) = generator.source() else {
            return None;
        };
        let limit = range.operands()[1];
        if !(1..=4096).contains(&self.u64_constant(limit)?) {
            return None;
        }
        let generator = self.range(id, limit)?;
        let position = generator.element()?;
        let mut walk = Walk {
            proof: self,
            site: after(self.plan, generator.body())?,
        };
        let length = walk.library(P::SequenceLength, &[known])?;
        let (args, included) = self.primitive(walk.site, Op::U64Le)?;
        if args != [position, length] {
            return None;
        }
        walk.site = self.guard(walk.site, included, generator.latch())?;
        let value = walk.library(P::MatrixScalarAccess, &[known, position])?;
        self.push(walk.site, id, value)?;
        Some((collection.output(), after(self.plan, collection.finish())?))
    }

    fn prefix_conflict(
        &self,
        walk: &mut Walk<'_, '_>,
        codes: Id,
        probes: Id,
        period: Id,
        sentinel: Id,
        one: Id,
    ) -> Option<Id> {
        let incoming = walk.tuple(&[codes, probes, period, one])?;
        let next_period = walk.field(incoming, 2)?;
        let start = walk.field(incoming, 3)?;
        let seed = walk.tuple(&[next_period, start])?;
        let inner = walk.tail(seed)?;
        let [p, index] = walk.fields(inner.carrier())?;
        let length = walk.library(P::SequenceLength, &[probes])?;
        let in_bounds = walk.scalar(Op::U64Le, &[index, length])?;
        let (mut get, mut absent) = walk.split(in_bounds)?;
        let index_word = get.library(P::MatrixScalarAccess, &[probes, index])?;
        let i = get.assign(|source| source == index_word)?;
        if absent.assign(|source| self.u64_constant(source) == Some(0))? != i
            || get.site != absent.site
        {
            return None;
        }
        *walk = get;
        let j = walk.scalar(Op::U64Add, &[i, p])?;
        let empty = walk.scalar(Op::U64Eq, &[i, sentinel])?;
        let extent = walk.library(P::SequenceLength, &[codes])?;
        let out = walk.scalar(Op::U64Gt, &[j, extent])?;
        let done = walk.scalar(Op::BoolOr, &[empty, out])?;
        let (mut exhausted, mut check) = walk.split(done)?;
        let flag = |id, expected| {
            matches!(self.constant(id),
            Some(mech_core::ValueData::Bool(value)) if *value == expected)
        };
        let returned = exhausted.assign(|id| flag(id, false))?;
        let right = check.library(P::MatrixScalarAccess, &[codes, j])?;
        let right_known = check.scalar(Op::U64Ne, &[right, sentinel])?;
        let right_again = check.library(P::MatrixScalarAccess, &[codes, j])?;
        let left = check.library(P::MatrixScalarAccess, &[codes, i])?;
        let different = check.scalar(Op::U64Ne, &[right_again, left])?;
        let conflict = check.scalar(Op::BoolAnd, &[right_known, different])?;
        let (mut found, mut repeat) = check.split(conflict)?;
        let flag = found.assign(|id| flag(id, true))?;
        if found.assign(|id| id == flag)? != returned || found.site != exhausted.site {
            return None;
        }
        let index = repeat.scalar(Op::U64Add, &[index, one])?;
        let next = repeat.tuple(&[p, index])?;
        if repeat.assign(|id| id == next)? != inner.next() || repeat.site != inner.latch() {
            return None;
        }
        let result = exhausted.returned(inner, returned)?;
        walk.site = exhausted.site;
        Some(result)
    }

    fn compatible(
        &self,
        walk: &mut Walk<'_, '_>,
        codes: Id,
        known: Id,
        period: Id,
        one: Id,
    ) -> Option<(Id, u64)> {
        let (id, collection) = self.at_begin(walk.site)?;
        let (_, g) = generator(self.plan, id)?;
        if !matches!(g.source(), Source::Value(value) if *value == known)
            || after(self.plan, collection.begin())? != g.initialize()
        {
            return None;
        }
        walk.site = after(self.plan, g.body())?;
        let position = g.element()?;
        let slot = walk.scalar(Op::U64Rem, &[position, period])?;
        let ([radix, operand], product) = self.primitive(walk.site, Op::U64Mul)? else {
            return None;
        };
        if *operand != slot {
            return None;
        }
        walk.advance()?;
        let value = walk.library(P::MatrixScalarAccess, &[codes, position])?;
        let with_color = walk.scalar(Op::U64Add, &[product, value])?;
        let key = walk.scalar(Op::U64Sub, &[with_color, one])?;
        self.push(walk.site, id, key)?;
        let sort = after(self.plan, collection.finish())?;
        let (operands, _) = self.library(sort, P::SequenceValueSortIndices)?;
        let conflict = self.sorted_conflict(sort)?;
        let colors = self.u64_constant(*radix)?;
        if operands.first() != Some(&collection.output())
            || colors != conflict.divisor()
            || !(1..=8).contains(&colors)
        {
            return None;
        }
        walk.site = conflict.next();
        Some((conflict.result(), colors))
    }

    pub(super) fn period_search(&self, id: u32) -> Option<Query> {
        let known = self.collection(id)?;
        let (codes, _, missing) = self.known_positions(id)?;
        if missing != 0 {
            return None;
        }
        let (probes, next) = self.probes(after(self.plan, known.finish())?, known.output())?;
        let Action::LibraryCall { operands, .. } = self.plan.blocks().get(next as usize)?.action()
        else {
            return None;
        };
        let [_, _, _, one] = operands.as_ref() else {
            return None;
        };
        if self.u64_constant(*one) != Some(1) {
            return None;
        }
        let mut walk = Walk {
            proof: self,
            site: next,
        };
        let seed = walk.tuple(&[codes, known.output(), probes, *one])?;
        let search = walk.tail(seed)?;
        let [code_row, known_row, test_positions, period] = walk.fields(search.carrier())?;
        let sentinel = self
            .plan
            .constants()
            .iter()
            .find(|c| matches!(c.constant().data(), mech_core::ValueData::U64(0)))?
            .value();
        let rejected =
            self.prefix_conflict(&mut walk, code_row, test_positions, period, sentinel, *one)?;
        let (mut reject, mut compute) = walk.split(rejected)?;
        let (fits, colors) = self.compatible(&mut compute, code_row, known_row, period, *one)?;
        let fits = compute.assign(|id| id == fits)?;
        if reject
            .assign(|id| matches!(self.constant(id), Some(mech_core::ValueData::Bool(false))))?
            != fits
            || reject.site != compute.site
        {
            return None;
        }
        let (mut finish, mut retry) = compute.split(fits)?;
        let returned = finish.assign(|id| id == period)?;
        let incremented = retry.scalar(Op::U64Add, &[period, *one])?;
        let next = retry.tuple(&[code_row, known_row, test_positions, incremented])?;
        if retry.assign(|id| id == next)? != search.next() || retry.site != search.latch() {
            return None;
        }
        let result = finish.returned(search, returned)?;
        self.private_region(known.begin(), search.exit())?;
        Some(Query {
            start: known.begin(),
            next: finish.site,
            codes,
            result,
            colors,
        })
    }
    pub(super) fn joined_period_search(&self, search: Query) -> Option<super::row_period::Query> {
        use crate::native_artifact::program::prepare::collection_reductions::string_word_lookup;
        use mech_core::ValueData;
        let (id, projection) = self
            .plan
            .collections()
            .iter()
            .enumerate()
            .find(|(_, collection)| collection.output() == search.codes)?;
        let (_, g) = generator(self.plan, id as u32)?;
        if after(self.plan, projection.begin())? != g.initialize() {
            return None;
        }
        let (joined, palette) = string_word_lookup(self.plan, id as u32, g)?;
        let [definition] = self.facts.definition_sites(joined.get()).ok()? else {
            return None;
        };
        let start = definition.site()?;
        let ([text, separator], value) = self.library(start, P::TextJoinLines)? else {
            return None;
        };
        if value != joined
            || !matches!(self.constant(*separator), Some(ValueData::String(value)) if value.is_empty())
            || after(self.plan, start)? != projection.begin()
        {
            return None;
        }
        let masks = self.constraint_masks(palette, start, search.colors)?;
        let mut after_project = Walk {
            proof: self,
            site: after(self.plan, projection.finish())?,
        };
        let width = after_project.library(P::SequenceLength, &[search.codes])?;
        let ([input, zero], empty) = self.primitive(after_project.site, Op::U64Eq)? else {
            return None;
        };
        if *input != width || self.u64_constant(*zero) != Some(0) {
            return None;
        }
        after_project.advance()?;
        let (mut empty_answer, nonempty) = after_project.split(empty)?;
        if nonempty.site != search.start {
            return None;
        }
        let result = empty_answer.assign(|source| self.u64_constant(source) == Some(0))?;
        let mut nonempty = Walk {
            proof: self,
            site: search.next,
        };
        if nonempty.assign(|source| source == search.result)? != result
            || nonempty.site != empty_answer.site
        {
            return None;
        }
        self.private_region_except(start, empty_answer.site, Some(result), None)?;
        Some(super::row_period::Query {
            start,
            next: empty_answer.site,
            text: *text,
            result,
            masks,
            join: true,
            requires_nonempty: false,
        })
    }
}
