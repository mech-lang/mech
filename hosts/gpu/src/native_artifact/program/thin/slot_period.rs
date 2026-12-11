//! Recognize a tail loop that checks each residue's nonzero words for equality.
use super::period_search::{Query, Walk};
use super::{Action, End, Id, Matcher, Op, P, Scalar, Source, T, after, generator, ordinal};
use mech_core::ValueData;
use mech_engine::native_artifact::{NativeCollectionLoop, NativeStructuralStep, NativeTailLoop};

impl<'p> Matcher<'_, 'p> {
    pub(super) fn strided_period(&self, start: u32) -> Option<Query> {
        let Action::LibraryCall { operands, .. } = self.plan.blocks().get(start as usize)?.action()
        else {
            return None;
        };
        let &[codes, one, first] = operands.as_ref() else {
            return None;
        };
        if self.u64_constant(one) != Some(1) || self.u64_constant(first) != Some(1) {
            return None;
        }
        let mut walk = Walk {
            proof: self,
            site: start,
        };
        let seed = walk.tuple(&[codes, one, first])?;
        let Action::Initialize { iteration } = self.plan.blocks().get(walk.site as usize)?.action()
        else {
            return None;
        };
        let tail = walk.tail(seed)?;
        let [words, period, slot] = walk.fields(tail.carrier())?;
        let colors = self.residue_words(&mut walk, *iteration, words, period, slot)?;
        let conflict = self.disagreement(&mut walk, *iteration, colors)?;
        let finished = walk.scalar(Op::U64Eq, &[slot, period])?;
        let condition = walk.tuple(&[conflict, finished])?;
        let mut retry = self.tuple_arm(walk, condition, [true, false])?;
        if retry.site != self.tuple_arm(walk, condition, [true, true])?.site {
            return None;
        }
        let incremented = retry.scalar(Op::U64Add, &[period, one])?;
        let next = retry.tuple(&[words, incremented, one])?;
        self.verify_next(retry, tail, next)?;

        let mut stop = self.tuple_arm(walk, condition, [false, true])?;
        let mut advance = self.tuple_arm(walk, condition, [false, false])?;
        let incremented = advance.scalar(Op::U64Add, &[slot, one])?;
        let next = advance.tuple(&[words, period, incremented])?;
        self.verify_next(advance, tail, next)?;

        let returned = stop.assign(|word| word == period)?;
        let result = stop.returned(tail, returned)?;
        self.private_region(start, tail.exit())?;
        Some(Query {
            start,
            next: stop.site,
            codes,
            result,
            colors: 8,
        })
    }

    fn verify_next(&self, mut walk: Walk<'_, 'p>, tail: &NativeTailLoop, next: Id) -> Option<()> {
        (walk.assign(|word| word == next)? == tail.next() && walk.site == tail.latch())
            .then_some(())
    }

    fn residue_words(
        &self,
        walk: &mut Walk<'_, 'p>,
        parent: u32,
        words: Id,
        period: Id,
        slot: Id,
    ) -> Option<Id> {
        let (id, collection) = self.at_begin(walk.site)?;
        walk.advance()?;
        let length = walk.library(P::SequenceLength, &[words])?;
        let positions = walk.library(P::RangeIncrementInclusive, &[slot, period, length])?;
        let g = self.private_generator(id, parent, positions, walk.site)?;
        walk.site = after(self.plan, g.body())?;
        let value = walk.library(P::MatrixScalarAccess, &[words, g.element()?])?;
        let ([tested, missing], present) = self.primitive(walk.site, Op::U64Ne)? else {
            return None;
        };
        if *tested != value || self.u64_constant(*missing) != Some(0) {
            return None;
        }
        self.push(self.guard(walk.site, present, g.latch())?, id, value)?;
        walk.site = after(self.plan, collection.finish())?;
        Some(collection.output())
    }

    fn disagreement(&self, walk: &mut Walk<'_, 'p>, parent: u32, colors: Id) -> Option<Id> {
        let Action::CollectionBegin { collection: id } =
            self.plan.blocks().get(walk.site as usize)?.action()
        else {
            return None;
        };
        let candidates = self.plan.collections().get(*id as usize)?;
        walk.advance()?;
        let g = self.private_generator(*id, parent, colors, walk.site)?;
        let element = g.element()?;
        walk.site = after(self.plan, g.body())?;
        let ([row, index], first) = self.library(walk.site, P::MatrixScalarAccess)? else {
            return None;
        };
        if *row != colors || ordinal(self.constant(*index)?) != Some(1) {
            return None;
        }
        walk.advance()?;
        let (args, different) = self.primitive(walk.site, Op::U64Ne)?;
        if args != [element, first] {
            return None;
        }
        let push = self.guard(walk.site, different, g.latch())?;
        let Action::CollectionPush { collection, value } =
            self.plan.blocks().get(push as usize)?.action()
        else {
            return None;
        };
        if *collection != *id || push != candidates.push() || self.constant(*value).is_none() {
            return None;
        }
        walk.site = after(self.plan, candidates.finish())?;
        let count = walk.library(P::SequenceLength, &[candidates.output()])?;
        let ([tested, zero], conflict) = self.primitive(walk.site, Op::U64Gt)? else {
            return None;
        };
        if *tested != count || self.u64_constant(*zero) != Some(0) {
            return None;
        }
        walk.advance()?;
        Some(conflict)
    }

    fn private_generator(
        &self,
        collection: u32,
        parent: u32,
        source: Id,
        initialize: u32,
    ) -> Option<&'p NativeCollectionLoop> {
        let (_, generator) = generator(self.plan, collection)?;
        (generator.parent() == Some(parent)
            && generator.initialize() == initialize
            && matches!(generator.source(), Source::Value(value) if *value == source))
        .then_some(generator)
    }

    fn tuple_arm<'m>(
        &self,
        mut walk: Walk<'m, 'p>,
        tuple: Id,
        fields: [bool; 2],
    ) -> Option<Walk<'m, 'p>> {
        // Evaluate the lowered tuple patterns with the known Boolean fields.
        // Stop at the first action of the selected arm.
        for _ in 0..=6 {
            let block = self.plan.blocks().get(walk.site as usize)?;
            let Action::Structural {
                source,
                path,
                output,
                ..
            } = block.action()
            else {
                return Some(walk);
            };
            let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
                return None;
            };
            let T::Scalar(End::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) = block.terminator()
            else {
                return None;
            };
            let ValueData::Bool(expected) = self.constant(right)? else {
                return None;
            };
            if *source != tuple || left != *output {
                return None;
            }
            let target = if fields.get(*ordinal as usize)? == expected {
                yes
            } else {
                no
            };
            let block = self.plan.blocks().get(target as usize)?;
            walk.site = if matches!(block.action(), Action::Scalar(Scalar::None))
                && matches!(block.terminator(), T::Scalar(End::Jump(_)))
            {
                after(self.plan, target)?
            } else {
                target
            };
        }
        None
    }
}
